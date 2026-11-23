#![cfg(feature = "standalone")]

use serde_json::{Value, json};
#[cfg(feature = "service-clients")]
use spatie_health::contracts::Clock;
use spatie_health::{checks::*, integration::SystemClock, notifications::*, *};
use spatie_laravel_standin::{JsonConfig, adapters::MemoryCache};
#[cfg(feature = "service-clients")]
use std::sync::Arc;
use std::time::Duration;

fn with_context<T>(run: impl FnOnce(&Context<'_>) -> T) -> T {
    let config = JsonConfig::default();
    let cache = MemoryCache::default();
    run(&Context {
        config: &config,
        cache: &cache,
        clock: &SystemClock,
    })
}

type RecordedRequest = (String, String, String);

/// Each fixture has a deadline: a missing request fails rather than hanging the suite.
fn server(
    responses: Vec<(u16, &'static str)>,
) -> (String, std::thread::JoinHandle<Vec<RecordedRequest>>) {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", server.server_addr());
    let worker = std::thread::spawn(move || {
        responses
            .into_iter()
            .map(|(status, body)| {
                let mut request = server
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap()
                    .expect("expected HTTP request");
                let mut input = String::new();
                request.as_reader().read_to_string(&mut input).unwrap();
                let observed = (
                    request.method().to_string(),
                    request.url().to_owned(),
                    input,
                );
                request
                    .respond(tiny_http::Response::from_string(body).with_status_code(status))
                    .unwrap();
                observed
            })
            .collect()
    });
    (origin, worker)
}

#[test]
fn optional_monitoring_heartbeat_outages_do_not_fail_healthy_services() -> Result<()> {
    struct Running;
    impl Supervisor for Running {
        fn status(&self) -> Result<SupervisorStatus> {
            Ok(SupervisorStatus::Running)
        }
    }
    let (url, worker) = server(vec![(503, "down"), (503, "down")]);
    with_context(|ctx| -> Result<()> {
        ctx.heartbeat(SCHEDULE_HEARTBEAT)?;
        let schedule = ScheduleCheck {
            heartbeat_url: Some(url.clone()),
            ..ScheduleCheck::new()
        };
        let result = schedule.run(ctx)?;
        assert_eq!(result.status, Status::Ok);
        assert_eq!(result.meta["heartbeat_delivered"], false);
        let mut horizon = HorizonCheck::new(std::sync::Arc::new(Running));
        horizon.heartbeat_url = Some(url);
        let result = horizon.run(ctx)?;
        assert_eq!(result.status, Status::Ok);
        assert_eq!(result.meta["heartbeat_delivered"], false);
        Ok(())
    })?;
    assert_eq!(worker.join().unwrap().len(), 2);
    Ok(())
}

#[test]
fn ping_retries_and_meilisearch_rejects_unhealthy_or_missing_status() -> Result<()> {
    let (url, worker) = server(vec![
        (503, "down"),
        (204, ""),
        (200, r#"{"status":"running"}"#),
        (200, r#"{"status":"maintenance"}"#),
        (200, "{}"),
    ]);
    with_context(|ctx| -> Result<()> {
        assert_eq!(
            PingCheck::new(&url)
                .method(reqwest::Method::HEAD)
                .retry_times(2)
                .run(ctx)?
                .status,
            Status::Ok
        );
        let check = MeilisearchCheck {
            url,
            ..MeilisearchCheck::new()
        };
        assert_eq!(check.run(ctx)?.status, Status::Ok);
        assert_eq!(check.run(ctx)?.status, Status::Failed);
        assert_eq!(check.run(ctx)?.status, Status::Failed);
        Ok(())
    })?;
    let requests = worker.join().unwrap();
    assert_eq!(requests[0].0, "HEAD");
    assert_eq!(requests[1].0, "HEAD");
    Ok(())
}

#[test]
fn webhooks_send_real_slack_and_teams_payloads_and_return_http_failure() -> Result<()> {
    let (url, worker) = server(vec![(200, "ok"), (200, "ok"), (503, "down")]);
    let snapshot = Snapshot {
        finished_at: 100,
        check_results: vec![CheckResult {
            label: "Orders".into(),
            ..CheckResult::make()
                .failed("Queue stalled")
                .short_summary("Late")
        }],
    };
    for kind in [WebhookKind::Slack, WebhookKind::Teams] {
        WebhookChannel {
            kind,
            url: url.clone(),
            client: reqwest::blocking::Client::new(),
        }
        .send("Billing", &snapshot)?;
    }
    assert!(
        WebhookChannel {
            kind: WebhookKind::Slack,
            url,
            client: reqwest::blocking::Client::new()
        }
        .send("Billing", &snapshot)
        .is_err()
    );
    let requests = worker.join().unwrap();
    let slack: Value = serde_json::from_str(&requests[0].2)?;
    let teams: Value = serde_json::from_str(&requests[1].2)?;
    assert_eq!(slack["attachments"][0]["color"], "#E01E5A");
    assert_eq!(slack["attachments"][0]["text"], "Queue stalled");
    assert_eq!(
        teams["attachments"][0]["content"]["body"][1]["items"][0]["text"],
        "Orders: Late"
    );
    Ok(())
}

#[test]
fn flare_validates_count_and_sends_project_and_period() -> Result<()> {
    let (url, worker) = server(vec![
        (200, r#"{"count":501}"#),
        (200, r#"{"count":1001}"#),
        (200, "{}"),
    ]);
    with_context(|ctx| -> Result<()> {
        let mut check = FlareErrorOccurrenceCountCheck::new(42, "fixture-token");
        check.base_url = url;
        assert_eq!(check.run(ctx)?.status, Status::Warning);
        assert_eq!(check.run(ctx)?.status, Status::Failed);
        assert!(check.run(ctx).is_err());
        Ok(())
    })?;
    let requests = worker.join().unwrap();
    assert!(
        requests[0]
            .1
            .starts_with("/projects/42/error-occurrence-count?")
    );
    assert!(requests[0].1.contains("start_date="));
    assert!(requests[0].1.contains("api_token=fixture-token"));
    Ok(())
}

#[cfg(feature = "service-clients")]
#[test]
fn reverb_authentication_matches_known_hmac_signature() -> Result<()> {
    use spatie_health::adapters::{ReverbClient, ReverbConnection};
    struct FixedClock;
    impl Clock for FixedClock {
        fn now(&self) -> Duration {
            Duration::from_secs(1_700_000_000)
        }
    }
    let (origin, worker) = server(vec![(200, r#"{"channels":{}}"#)]);
    let client = ReverbClient {
        connections: [(
            "reverb".into(),
            ReverbConnection {
                origin,
                app_id: "42".into(),
                key: "fixture-key".into(),
                secret: "fixture-secret".into(),
            },
        )]
        .into(),
        clock: Arc::new(FixedClock),
        client: reqwest::blocking::Client::new(),
    };
    assert_eq!(
        with_context(|ctx| ReverbCheck::new(Arc::new(client)).run(ctx))?.status,
        Status::Ok
    );
    let requests = worker.join().unwrap();
    // Independently computed with Python's hmac module, not the client under test.
    assert_eq!(
        requests[0].1,
        "/apps/42/channels?auth_key=fixture-key&auth_timestamp=1700000000&auth_version=1.0&auth_signature=d3799c0a8eed4ad188eb746a8b251596eae938332f161c4434406eb0ee304bcb"
    );
    Ok(())
}

#[test]
fn cli_processes_share_durable_results_and_pause_state() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("config.json");
    std::fs::write(
        &path,
        serde_json::to_vec(
            &json!({"app":{"debug":true,"env":"staging"},"health":{"state_dir":dir.path().join("state"),"checks":["debug","environment"]}}),
        )?,
    )?;
    let run = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_rust-health"))
            .arg("--config")
            .arg(&path)
            .args(args)
            .output()
            .unwrap()
    };
    let failed = run(&["health:check", "--json", "--fail-command-on-failing-check"]);
    assert_eq!(failed.status.code(), Some(1));
    let body: Value = serde_json::from_slice(&failed.stdout)?;
    assert_eq!(body["checkResults"][0]["status"], "failed");
    assert!(String::from_utf8_lossy(&run(&["health:list"]).stdout).contains("failed"));
    assert!(run(&["health:pause"]).status.success());
    assert_eq!(run(&["health:check", "--json"]).stdout, b"null\n");
    assert!(run(&["health:resume"]).status.success());
    assert_ne!(run(&["health:check", "--json"]).stdout, b"null\n");
    assert_eq!(run(&["health:check", "--unknown"]).status.code(), Some(2));
    Ok(())
}

#[cfg(feature = "service-clients")]
#[test]
fn smtp_client_delivers_message_to_loopback_transport() -> Result<()> {
    use spatie_health::adapters::SmtpMailer;
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        stream.write_all(b"220 fixture ESMTP\r\n").unwrap();
        let mut message = String::new();
        let mut data = false;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap() == 0 {
                break;
            }
            if data {
                if line == ".\r\n" {
                    data = false;
                    stream.write_all(b"250 queued\r\n").unwrap();
                } else {
                    message.push_str(&line);
                }
            } else if line.starts_with("DATA") {
                data = true;
                stream.write_all(b"354 send content\r\n").unwrap();
            } else if line.starts_with("QUIT") {
                stream.write_all(b"221 bye\r\n").unwrap();
                break;
            } else {
                stream.write_all(b"250 fixture\r\n").unwrap();
            }
        }
        message
    });
    let mailer = SmtpMailer(
        lettre::SmtpTransport::builder_dangerous("127.0.0.1")
            .port(port)
            .timeout(Some(Duration::from_secs(5)))
            .build(),
    );
    mailer.send(
        "health@example.com",
        &["ops@example.com".into()],
        "Billing health",
        "Queue stalled",
    )?;
    drop(mailer);
    let message = worker.join().unwrap();
    assert!(message.contains("To: ops@example.com"));
    assert!(message.contains("Subject: Billing health"));
    assert!(message.contains("Queue stalled"));
    Ok(())
}

#[cfg(feature = "service-clients")]
#[test]
#[ignore = "requires disposable Redis, MySQL and PostgreSQL; see PARITY.md"]
fn real_database_and_redis_clients() -> Result<()> {
    use spatie_health::adapters::{RedisClient, SqlDiagnostics};
    let redis = RedisClient::new([(
        "default".into(),
        std::env::var("HEALTH_TEST_REDIS").expect("Redis URL"),
    )])?;
    assert!(redis.ping("default")?);
    assert!(redis.used_memory_bytes("default")? > 0);
    let sql = SqlDiagnostics::connect([
        (
            "mysql".into(),
            std::env::var("HEALTH_TEST_MYSQL").expect("MySQL URL"),
        ),
        (
            "postgres".into(),
            std::env::var("HEALTH_TEST_POSTGRES").expect("Postgres URL"),
        ),
    ])?;
    for name in ["mysql", "postgres"] {
        sql.ping(name)?;
        assert!(sql.connection_count(name)? >= 1);
        assert!(sql.database_size_mb(name)? >= 0.0);
        assert!(sql.table_size_mb(name, "health_fixture")? > 0.0);
        assert!(
            sql.table_size_mb(name, "health_fixture'; DROP TABLE health_fixture; --")
                .is_err()
        );
        assert!(sql.table_size_mb(name, "health_fixture")? > 0.0);
    }
    Ok(())
}
