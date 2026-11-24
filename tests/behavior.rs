use serde_json::{Value, json};
use spatie_health::{
    checks::*,
    contracts::{Cache, Clock, Config, Job, Queue, Runtime},
    integration::*,
    notifications::*,
    stores::*,
    web::*,
    *,
};
use spatie_laravel_standin::{
    Application, JsonConfig,
    adapters::{LocalEvents, LocalScheduler, MemoryCache, MemoryDisk, MemoryQueue, MemoryReporter},
    database::SqliteDatabase,
};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

struct TestClock(AtomicU64);
impl TestClock {
    fn set(&self, seconds: u64) {
        self.0.store(seconds, Ordering::SeqCst);
    }
}
impl Clock for TestClock {
    fn now(&self) -> Duration {
        Duration::from_secs(self.0.load(Ordering::SeqCst))
    }
}

struct Fixture {
    config: JsonConfig,
    cache: Arc<MemoryCache>,
    clock: Arc<TestClock>,
}
impl Fixture {
    fn new() -> Self {
        let clock = Arc::new(TestClock(AtomicU64::new(1_700_000_000)));
        let mut config = JsonConfig::default();
        config.set("app",json!({"debug":false,"env":"production","optimized":{"config":true,"routes":true,"events":true}})).unwrap();
        Self {
            config,
            cache: Arc::new(MemoryCache::new(clock.clone())),
            clock,
        }
    }
    fn ctx(&self) -> Context<'_> {
        Context {
            config: &self.config,
            cache: self.cache.as_ref(),
            clock: self.clock.as_ref(),
        }
    }
}

fn snapshot(status: Status, time: u64) -> Snapshot {
    let mut result = CheckResult::make().short_summary("Storage available");
    result.name = "Storage".into();
    result.label = "Storage".into();
    result.status = status;
    result.notification_message = if status == Status::Ok {
        ""
    } else {
        "Storage needs attention"
    }
    .into();
    Snapshot {
        finished_at: time,
        check_results: vec![result],
    }
}

struct Sequence(Mutex<VecDeque<CheckResult>>);
impl Check for Sequence {
    fn default_name(&self) -> &'static str {
        "Sequence"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .pop_front()
            .expect("sequence exhausted"))
    }
}

#[test]
fn registration_is_atomic_and_runs_keep_order_statuses_and_crash_isolation() -> Result<()> {
    let f = Fixture::new();
    let mut health = Health::new();
    health.checks([
        DebugModeCheck::new().registered(),
        EnvironmentCheck::new()
            .expect_environment("staging")
            .registered(),
        CallbackCheck::new("Broken", |_: &Context<'_>| {
            Err(Error::Invalid("private failure".into()))
        })
        .registered(),
        CacheCheck::new().registered().unless(|_| true),
        OptimizedAppCheck::new().registered(),
    ])?;
    assert!(
        health
            .checks([
                DebugModeCheck::new().registered().name("new"),
                DebugModeCheck::new().registered()
            ])
            .is_err()
    );
    assert_eq!(health.registered_checks().len(), 5);
    let mut reporter = MemoryReporter::default();
    let events = LocalEvents::default();
    let report = health
        .run_observed(
            &f.ctx(),
            RunOptions::default(),
            Some(&events),
            Some(&mut reporter),
        )?
        .unwrap();
    assert_eq!(
        report
            .check_results
            .iter()
            .map(|r| r.status)
            .collect::<Vec<_>>(),
        [
            Status::Ok,
            Status::Failed,
            Status::Crashed,
            Status::Skipped,
            Status::Ok
        ]
    );
    assert_eq!(report.check_results[2].name, "Broken");
    assert!(!serde_json::to_string(&report)?.contains("private failure"));
    assert!(report.command_failed());
    assert!(!report.all_checks_ok(false));
    assert_eq!(
        CacheCheck::new().registered().name("PrimaryCache").label,
        "Primary Cache"
    );
    assert_eq!(
        CacheCheck::new()
            .registered()
            .label("Explicit")
            .name("Primary")
            .label,
        "Explicit"
    );
    Ok(())
}

#[test]
fn grace_recovery_pause_and_no_store_boundaries() -> Result<()> {
    let f = Fixture::new();
    let mut health = Health::new();
    health.stores.push(Box::<InMemoryStore>::default());
    health.checks([Sequence(Mutex::new(VecDeque::from([
        CheckResult::make().failed("bad"),
        CheckResult::make().failed("bad"),
        CheckResult::make().failed("bad"),
        CheckResult::make(),
        CheckResult::make().failed("bad"),
    ])))
    .registered()
    .fail_after(Duration::from_secs(120))])?;
    let start = f.ctx().now();
    for (elapsed, status) in [
        (0, Status::Warning),
        (119, Status::Warning),
        (120, Status::Failed),
        (121, Status::Ok),
        (122, Status::Warning),
    ] {
        f.clock.set(start + elapsed);
        let report = health.run(&f.ctx(), RunOptions::default())?.unwrap();
        assert_eq!(report.check_results[0].status, status);
    }
    let latest = health.latest()?;
    Health::pause(&f.ctx(), Duration::from_secs(30))?;
    assert!(health.run(&f.ctx(), RunOptions::default())?.is_none());
    f.clock.set(start + 151);
    assert!(health.run(&f.ctx(), RunOptions::default())?.is_none());
    f.clock.set(start + 152);
    health.clear_checks();
    health.run(
        &f.ctx(),
        RunOptions {
            do_not_store_results: true,
            ..RunOptions::default()
        },
    )?;
    assert_eq!(health.latest()?, latest);
    Health::resume(&f.ctx())?;
    assert!(health.run(&f.ctx(), RunOptions::default())?.is_some());
    Ok(())
}

#[test]
fn cron_uses_php_weekdays_day_or_rules_timezone_and_minute_precision() -> Result<()> {
    let f = Fixture::new();
    let mut health = Health::new();
    health.checks([
        CacheCheck::new()
            .registered()
            .name("friday")
            .cron("0 9 * * 5", "Europe/Brussels")?,
        CacheCheck::new()
            .registered()
            .name("sunday")
            .cron("0 9 * * 0", "Europe/Brussels")?,
        CacheCheck::new()
            .registered()
            .name("day_or_friday")
            .cron("0 9 13 * 5", "Europe/Brussels")?,
    ])?;
    // Friday 20 November 2026, 09:00:43 in Brussels, not the 13th.
    f.clock.set(
        "2026-11-20T08:00:43Z"
            .parse::<jiff::Timestamp>()
            .unwrap()
            .as_second() as u64,
    );
    let result = health.run(&f.ctx(), RunOptions::default())?.unwrap();
    assert_eq!(
        result
            .check_results
            .iter()
            .map(|r| r.status)
            .collect::<Vec<_>>(),
        [Status::Ok, Status::Skipped, Status::Ok]
    );
    assert!(
        CacheCheck::new()
            .registered()
            .cron("not cron", "UTC")
            .is_err()
    );
    Ok(())
}

#[test]
fn every_store_roundtrips_and_database_history_prunes_whole_runs() -> Result<()> {
    let f = Fixture::new();
    let directory = tempfile::tempdir()?;
    let mut stores: Vec<Box<dyn ResultStore>> = vec![
        Box::<InMemoryStore>::default(),
        Box::new(JsonFileStore(directory.path().join("nested/results.json"))),
        Box::new(CacheStore {
            cache: f.cache.clone(),
            key: "results".into(),
            ttl: Duration::from_secs(100),
        }),
        Box::new(DiskStore {
            disk: Box::<MemoryDisk>::default(),
            path: "health.json".into(),
        }),
    ];
    for store in &mut stores {
        assert_eq!(store.latest()?, None);
        store.save(&snapshot(Status::Warning, 100))?;
        store.save(&snapshot(Status::Ok, 110))?;
        assert_eq!(store.latest()?, Some(snapshot(Status::Ok, 110)));
    }
    let path = directory.path().join("history.db");
    let mut db = DatabaseStore::new(
        Box::new(SqliteDatabase::open(&path)?),
        Duration::from_secs(10),
    )?;
    for time in [99, 100, 101, 110] {
        db.save(&snapshot(Status::Ok, time))?;
    }
    assert_eq!(
        db.history(0, 200, 0, 20)?
            .iter()
            .map(|s| s.finished_at)
            .collect::<Vec<_>>(),
        [100, 101, 110]
    );
    assert_eq!(db.history(101, 110, 1, 1)?, [snapshot(Status::Ok, 110)]);
    drop(db);
    let db = DatabaseStore::new(
        Box::new(SqliteDatabase::open(path)?),
        Duration::from_secs(10),
    )?;
    assert_eq!(db.latest()?, Some(snapshot(Status::Ok, 110)));
    Ok(())
}

#[test]
fn durable_cache_supports_a_lock_extension_without_overwriting_its_data() -> Result<()> {
    let f = Fixture::new();
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("cache.lock");
    let cache = FileCache::new(&path, f.clock.clone());
    cache.put("key", json!("value"), Duration::from_secs(10))?;
    assert_eq!(
        FileCache::new(&path, f.clock).get("key")?,
        Some(json!("value"))
    );
    Ok(())
}

#[test]
fn durable_cache_expires_at_deadline_and_atomic_add_has_one_winner() -> Result<()> {
    let f = Fixture::new();
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("cache.json");
    let cache = Arc::new(FileCache::new(&path, f.clock.clone()));
    let now = f.ctx().now();
    cache.put("key", json!("old"), Duration::from_secs(10))?;
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let c = cache.clone();
            std::thread::spawn(move || c.add("claim", json!(1), Duration::from_secs(10)).unwrap())
        })
        .collect();
    assert_eq!(
        handles
            .into_iter()
            .map(|h| u8::from(h.join().unwrap()))
            .sum::<u8>(),
        1
    );
    f.clock.set(now + 9);
    assert_eq!(
        FileCache::new(&path, f.clock.clone()).get("key")?,
        Some(json!("old"))
    );
    f.clock.set(now + 10);
    assert_eq!(cache.get("key")?, None);
    assert!(cache.add("claim", json!(2), Duration::from_secs(10))?);
    Ok(())
}

struct RecordingChannel {
    name: &'static str,
    sent: Arc<Mutex<Vec<Snapshot>>>,
    fail: bool,
}
impl NotificationChannel for RecordingChannel {
    fn name(&self) -> &str {
        self.name
    }
    fn send(&self, _: &str, results: &Snapshot) -> Result<()> {
        if self.fail {
            return Err(Error::Delivery("unavailable".into()));
        }
        self.sent.lock().unwrap().push(results.clone());
        Ok(())
    }
}

#[test]
fn notifications_filter_by_message_and_throttle_per_channel_with_retry_after_failure() -> Result<()>
{
    let f = Fixture::new();
    let sent = Arc::new(Mutex::new(vec![]));
    let mut notifications = Notifications {
        throttle: Duration::from_secs(60),
        ..Notifications::default()
    };
    for name in ["mail", "slack"] {
        notifications.channels.push(Box::new(RecordingChannel {
            name,
            sent: sent.clone(),
            fail: false,
        }));
    }
    let warning = snapshot(Status::Warning, f.ctx().now());
    notifications.only_on_failure = true;
    notifications.send(&f.ctx(), &warning)?;
    assert!(sent.lock().unwrap().is_empty());
    notifications.only_on_failure = false;
    notifications.send(&f.ctx(), &warning)?;
    notifications.send(&f.ctx(), &warning)?;
    assert_eq!(sent.lock().unwrap().len(), 2);
    f.clock.set(warning.finished_at + 60);
    notifications.send(&f.ctx(), &warning)?;
    assert_eq!(sent.lock().unwrap().len(), 4);
    notifications.channels = vec![Box::new(RecordingChannel {
        name: "broken",
        sent: sent.clone(),
        fail: true,
    })];
    assert!(notifications.send(&f.ctx(), &warning).is_err());
    notifications.channels = vec![Box::new(RecordingChannel {
        name: "broken",
        sent: sent.clone(),
        fail: false,
    })];
    notifications.send(&f.ctx(), &warning)?;
    assert_eq!(sent.lock().unwrap().len(), 5);
    notifications.channels = vec![Box::new(RecordingChannel {
        name: "outage",
        sent,
        fail: true,
    })];
    let mut health = Health::new();
    health.notifications = notifications;
    health.stores.push(Box::<InMemoryStore>::default());
    health.checks([CallbackCheck::new("Failure", |_: &Context<'_>| {
        Ok(CheckResult::make().failed("Down"))
    })
    .registered()])?;
    assert!(health.run(&f.ctx(), RunOptions::default()).is_err());
    assert_eq!(
        health.latest()?.unwrap().check_results[0].status,
        Status::Failed
    );
    Ok(())
}

#[test]
fn endpoints_authorize_before_running_and_simple_does_not_leak_details() -> Result<()> {
    let f = Fixture::new();
    let mut health = Health::new();
    health.checks([EnvironmentCheck::new()
        .expect_environment("staging")
        .registered()])?;
    health.stores.push(Box::<InMemoryStore>::default());
    let options = EndpointOptions {
        oh_dear_secret: Some("example-secret".into()),
        failure_status: 503,
        ..EndpointOptions::default()
    };
    let mut request = Request {
        fresh: true,
        ..Request::default()
    };
    assert_eq!(
        handle(Endpoint::OhDear, &request, &options, &mut health, &f.ctx())?.status,
        403
    );
    assert_eq!(health.latest()?, None);
    for secret in ["", "required-token"] {
        let protected = EndpointOptions {
            secret_token: Some(secret.into()),
            ..EndpointOptions::default()
        };
        assert_eq!(
            handle(Endpoint::Json, &request, &protected, &mut health, &f.ctx())?.status,
            403
        );
        assert_eq!(health.latest()?, None);
    }
    request.headers.insert(
        "OH-DEAR-HEALTH-CHECK-SECRET".into(),
        "example-secret".into(),
    );
    let response = handle(Endpoint::OhDear, &request, &options, &mut health, &f.ctx())?;
    assert_eq!(response.status, 503);
    let wire: Value = serde_json::from_str(&response.body)?;
    assert_eq!(wire["checkResults"][0]["status"], "failed");
    assert!(wire["finishedAt"].is_u64());
    let response = handle(
        Endpoint::Simple,
        &Request::default(),
        &options,
        &mut health,
        &f.ctx(),
    )?;
    assert_eq!(response.status, 503);
    assert_eq!(response.body, r#"{"healthy":false}"#);
    assert_eq!(
        response.headers["Cache-Control"],
        "no-store, no-cache, must-revalidate"
    );
    let mut skipped = snapshot(Status::Skipped, 100);
    assert!(!skipped.all_checks_ok(true));
    assert!(skipped.all_checks_ok(false));
    skipped.check_results[0].label = "<script>alert(1)</script>".into();
    let html = dashboard(Some(&skipped), &options);
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;"));
    Ok(())
}

#[derive(Clone)]
struct SharedQueue(Arc<Mutex<MemoryQueue>>);
impl Queue for SharedQueue {
    fn push(&mut self, name: &str, job: Job) -> contracts::Result<()> {
        self.0.lock().unwrap().push(name, job)
    }
    fn pop(&mut self, name: &str) -> contracts::Result<Option<Job>> {
        self.0.lock().unwrap().pop(name)
    }
}

#[test]
fn fresh_list_uses_unstored_results_and_keeps_the_previous_snapshot() -> Result<()> {
    let f = Fixture::new();
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("results.json");
    JsonFileStore(path.clone()).save(&snapshot(Status::Ok, 100))?;
    let stored_path = path.clone();
    let provider = HealthServiceProvider {
        factory: Arc::new(move |_| {
            let mut health = Health::new();
            health.checks([EnvironmentCheck::new()
                .expect_environment("staging")
                .registered()])?;
            health
                .stores
                .push(Box::new(JsonFileStore(stored_path.clone())));
            Ok(health)
        }),
        cache: f.cache.clone(),
        clock: f.clock.clone(),
        queue: None,
    };
    let mut app = Application::boot(f.config, &[&provider])?;
    let output = app.run(
        "health:list",
        &[
            "--fresh".into(),
            "--do-not-store-results".into(),
            "--no-notification".into(),
            "--fail-command-on-failing-check".into(),
        ],
    )?;
    assert_eq!(output.exit_code, 1);
    assert!(output.stdout.contains("Environment\tfailed"));
    assert_eq!(
        JsonFileStore(path).latest()?,
        Some(snapshot(Status::Ok, 100))
    );
    Ok(())
}

#[test]
fn provider_commands_schedule_and_worker_use_framework_contracts() -> Result<()> {
    let f = Fixture::new();
    let dir = tempfile::tempdir()?;
    let result_path = dir.path().join("results.json");
    let queue = SharedQueue(Arc::new(Mutex::new(MemoryQueue::default())));
    let queue_factory = queue.clone();
    let provider = HealthServiceProvider {
        factory: Arc::new(move |_| {
            let mut h = Health::new();
            h.checks([
                ScheduleCheck::new().registered(),
                QueueCheck::new().registered(),
            ])?;
            h.stores.push(Box::new(JsonFileStore(result_path.clone())));
            Ok(h)
        }),
        cache: f.cache.clone(),
        clock: f.clock.clone(),
        queue: Some(Arc::new(move || Ok(Box::new(queue_factory.clone())))),
    };
    let mut app = Application::boot(f.config, &[&provider])?;
    assert_eq!(app.commands().names().len(), 6);
    let failed = app.run(
        "health:check",
        &["--fail-command-on-failing-check".into(), "--json".into()],
    )?;
    assert_eq!(failed.exit_code, 1);
    app.run("health:queue-check", &[])?;
    assert_eq!(f.cache.get(&format!("{QUEUE_HEARTBEAT}.default"))?, None);
    let mut worker = queue;
    let job = worker.pop("default")?.unwrap();
    let ctx = Context {
        config: app.config(),
        cache: f.cache.as_ref(),
        clock: f.clock.as_ref(),
    };
    handle_heartbeat_job(&ctx, &job)?;
    app.run("health:schedule-check-heartbeat", &[])?;
    assert_eq!(
        app.run("health:check", &["--fail-command-on-failing-check".into()])?
            .exit_code,
        0
    );
    assert!(app.run("health:list", &[])?.stdout.contains("Schedule\tok"));
    app.run("health:pause", &[])?;
    assert_eq!(app.run("health:check", &[])?.stdout, "Checks paused\n");
    app.run("health:resume", &[])?;
    let mut scheduler = LocalScheduler::default();
    register_schedule(&mut scheduler)?;
    let mut last = None;
    assert_eq!(
        tick_schedule(&scheduler, &app, f.clock.now(), &mut last)?.len(),
        3
    );
    assert!(tick_schedule(&scheduler, &app, f.clock.now(), &mut last)?.is_empty());
    assert!(app.run("health:check", &["--unknown".into()]).is_err());
    let provider = HealthServiceProvider {
        factory: Arc::new(|_| Ok(Health::new())),
        cache: f.cache.clone(),
        clock: f.clock.clone(),
        queue: None,
    };
    let without_queues = Application::boot(JsonConfig::default(), &[&provider])?;
    assert_eq!(
        tick_schedule(&scheduler, &without_queues, f.clock.now(), &mut None)?.len(),
        3
    );
    Ok(())
}

struct Diagnostics {
    count: u64,
    db_mb: f64,
    table_mb: f64,
    redis_bytes: u64,
}
impl DatabaseDiagnostics for Diagnostics {
    fn ping(&self, _: &str) -> Result<()> {
        Ok(())
    }
    fn database_size_mb(&self, _: &str) -> Result<f64> {
        Ok(self.db_mb)
    }
    fn table_size_mb(&self, _: &str, _: &str) -> Result<f64> {
        Ok(self.table_mb)
    }
    fn connection_count(&self, _: &str) -> Result<u64> {
        Ok(self.count)
    }
}
impl RedisDiagnostics for Diagnostics {
    fn ping(&self, _: &str) -> Result<bool> {
        Ok(true)
    }
    fn used_memory_bytes(&self, _: &str) -> Result<u64> {
        Ok(self.redis_bytes)
    }
}

#[test]
fn numeric_checks_preserve_strict_and_inclusive_php_thresholds() -> Result<()> {
    let f = Fixture::new();
    for (count, expected) in [
        (49, Status::Ok),
        (50, Status::Ok),
        (51, Status::Warning),
        (61, Status::Failed),
    ] {
        let p = Arc::new(Diagnostics {
            count,
            db_mb: 1000.0,
            table_mb: 20.0,
            redis_bytes: 500 * 1024 * 1024,
        });
        assert_eq!(
            DatabaseConnectionCountCheck::new(p.clone())
                .warn_when_more_connections_than(50)
                .fail_when_more_connections_than(60)
                .run(&f.ctx())?
                .status,
            expected
        );
        assert_eq!(
            DatabaseSizeCheck::new(p.clone()).run(&f.ctx())?.status,
            Status::Failed
        );
        assert_eq!(
            DatabaseTableSizeCheck::new(p.clone())
                .table("items", 20.0)
                .run(&f.ctx())?
                .status,
            Status::Ok
        );
        assert_eq!(
            RedisMemoryUsageCheck::new(p.clone()).run(&f.ctx())?.status,
            Status::Failed
        );
        assert_eq!(RedisCheck::new(p.clone()).run(&f.ctx())?.status, Status::Ok);
        assert_eq!(DatabaseCheck::new(p).run(&f.ctx())?.status, Status::Ok);
    }
    Ok(())
}

struct Files(Vec<BackupFile>);
impl BackupSource for Files {
    fn files(&self) -> Result<Vec<BackupFile>> {
        Ok(self.0.clone())
    }
}

#[test]
fn backup_globs_filter_files_and_parse_filename_dates_in_the_selected_timezone() -> Result<()> {
    let directory = tempfile::tempdir()?;
    std::fs::write(directory.path().join("2026-11-20_09-30-00.zip"), b"backup")?;
    std::fs::write(directory.path().join("ignore.txt"), b"not a backup")?;
    std::fs::create_dir(directory.path().join("directory.zip"))?;
    let mut source = GlobBackups::new(format!("{}/*.zip", directory.path().display()));
    source.modified_format = Some("%Y-%m-%d_%H-%M-%S".into());
    source.timezone = "Europe/Brussels".into();
    let files = source.files()?;
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].size, 6);
    let expected: jiff::Timestamp = "2026-11-20T08:30:00Z".parse().unwrap();
    assert_eq!(files[0].modified_at, expected.as_second() as u64);
    std::fs::write(directory.path().join("invalid.zip"), b"bad date")?;
    assert!(source.files().is_err());
    source.pattern = format!("{}/*.missing", directory.path().display());
    assert!(source.files()?.is_empty());
    Ok(())
}

#[test]
fn backups_preserve_date_boundaries_and_php_any_large_file_rule() -> Result<()> {
    let f = Fixture::new();
    let files = Arc::new(Files(vec![
        BackupFile {
            path: "old".into(),
            size: 0,
            modified_at: 100,
        },
        BackupFile {
            path: "middle".into(),
            size: 2 * 1024 * 1024,
            modified_at: 150,
        },
        BackupFile {
            path: "new".into(),
            size: 0,
            modified_at: 200,
        },
    ]));
    let mut check = BackupsCheck::new(files);
    check.minimum_size_mb = 1;
    assert_eq!(check.run(&f.ctx())?.status, Status::Ok);
    check.only_check_size_on_first_and_last = true;
    assert_eq!(check.run(&f.ctx())?.status, Status::Failed);
    check.minimum_size_mb = 0;
    check.youngest_newer_than = Some(200);
    assert_eq!(
        check.run(&f.ctx())?.notification_message,
        "The youngest backup was too old"
    );
    check.youngest_newer_than = Some(199);
    check.oldest_older_than = Some(100);
    assert_eq!(
        check.run(&f.ctx())?.notification_message,
        "The oldest backup was too young"
    );
    check.oldest_older_than = Some(101);
    assert_eq!(check.run(&f.ctx())?.status, Status::Ok);
    Ok(())
}

#[test]
fn named_fakes_keep_conditions_and_termination_hooks_receive_host_context() -> Result<()> {
    struct RequestCheck(Arc<AtomicU64>);
    impl Check for RequestCheck {
        fn default_name(&self) -> &'static str {
            "Request"
        }
        fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
            Ok(CheckResult::make())
        }
        fn on_terminate(&self, request: &Value, response: &Value) -> Result<()> {
            assert_eq!(request["path"], "/orders");
            self.0
                .store(response["status"].as_u64().unwrap(), Ordering::SeqCst);
            Ok(())
        }
    }
    let f = Fixture::new();
    let terminated = Arc::new(AtomicU64::new(0));
    let mut health = Health::new();
    health.checks([
        CacheCheck::new()
            .registered()
            .name("Primary")
            .label("Primary cache"),
        CacheCheck::new()
            .registered()
            .name("Skipped")
            .unless(|_| true),
        RequestCheck(terminated.clone()).registered(),
    ])?;
    for name in ["Primary", "Skipped"] {
        health.fake(
            name,
            CallbackCheck::new("Fake", |_: &Context<'_>| {
                Ok(CheckResult::make().failed("Offline"))
            }),
        )?;
    }
    let snapshot = health.run(&f.ctx(), RunOptions::default())?.unwrap();
    assert_eq!(snapshot.check_results[0].name, "Primary");
    assert_eq!(snapshot.check_results[0].label, "Primary cache");
    assert_eq!(snapshot.check_results[0].status, Status::Failed);
    assert_eq!(snapshot.check_results[1].status, Status::Skipped);
    assert!(health.fake("missing", CacheCheck::new()).is_err());
    health.terminate(&json!({"path":"/orders"}), &json!({"status":201}))?;
    assert_eq!(terminated.load(Ordering::SeqCst), 201);
    Ok(())
}
