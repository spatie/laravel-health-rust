use serde_json::Value;
use spatie_health::{
    Check, Context, Error, Health, Result,
    checks::*,
    contracts::{Cache, Clock, Config, Runtime},
    integration::{HealthServiceProvider, SystemClock},
    stores::{FileCache, JsonFileStore},
    web::{self, Endpoint, EndpointOptions, Theme},
};
use spatie_laravel_standin::{Application, JsonConfig};
use std::{path::PathBuf, sync::Arc};

fn main() {
    match run() {
        Ok(code) => std::process::exit(i32::from(code)),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}

fn run() -> Result<u8> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let path = if args.first().is_some_and(|s| s == "--config") {
        if args.len() < 2 {
            return Err(Error::Invalid("--config needs a path".into()));
        }
        args.remove(0);
        PathBuf::from(args.remove(0))
    } else {
        PathBuf::from("health.json")
    };
    let mut config = JsonConfig::default();
    config.set(
        "app",
        serde_json::json!({"debug":false,"env":"production","name":"Application"}),
    )?;
    config.set(
        "health",
        serde_json::json!({"state_dir":".health","checks":["debug","environment","cache"]}),
    )?;
    match std::fs::read(&path) {
        Ok(bytes) => {
            let values: Value = serde_json::from_slice(&bytes)?;
            for (key, value) in values
                .as_object()
                .ok_or_else(|| Error::Invalid("config must be an object".into()))?
            {
                config.set(key, value.clone())?;
            }
        }
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && path == std::path::Path::new("health.json") => {}
        Err(error) => return Err(error.into()),
    }
    let state = config
        .get("health.state_dir")
        .and_then(|v| v.as_str().map(PathBuf::from))
        .unwrap_or_else(|| ".health".into());
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let cache: Arc<dyn Cache> = Arc::new(FileCache::new(state.join("cache.json"), clock.clone()));
    let provider = HealthServiceProvider {
        factory: Arc::new(move |runtime| configured_health(runtime.config())),
        cache: cache.clone(),
        clock: clock.clone(),
        queue: None,
    };
    let mut app = Application::boot(config, &[&provider])?;
    let command = args.first().map(String::as_str).unwrap_or("help");
    if command == "help" || command == "--help" {
        println!(
            "rust-health [--config PATH] <command>\nCommands: health:check, health:list, health:pause [seconds], health:resume, health:schedule-check-heartbeat, serve [address]\nCheck options: --json --do-not-store-results --no-notification --fail-command-on-failing-check"
        );
        return Ok(0);
    }
    if command == "serve" {
        if args.len() > 2 {
            return Err(Error::Invalid("usage: serve [address]".into()));
        }
        let address = args
            .get(1)
            .cloned()
            .unwrap_or_else(|| "127.0.0.1:8080".into());
        let server =
            tiny_http::Server::http(&address).map_err(|e| Error::Invalid(e.to_string()))?;
        eprintln!("Health HTTP host listening on {address}");
        for request in server.incoming_requests() {
            let endpoint = match request.url().split('?').next().unwrap_or("") {
                "/health" => Some(Endpoint::Simple),
                "/health.json" => Some(Endpoint::Json),
                "/" => Some(Endpoint::Dashboard),
                "/oh-dear-health-check-results" => Some(Endpoint::OhDear),
                _ => None,
            };
            let Some(endpoint) = endpoint else {
                request
                    .respond(tiny_http::Response::from_string("Not found").with_status_code(404))?;
                continue;
            };
            if request.method() != &tiny_http::Method::Get {
                request.respond(
                    tiny_http::Response::from_string("Method not allowed").with_status_code(405),
                )?;
                continue;
            }
            let input = web::Request {
                headers: request
                    .headers()
                    .iter()
                    .map(|h| (h.field.to_string(), h.value.to_string()))
                    .collect(),
                fresh: request.url().split_once('?').is_some_and(|(_, query)| {
                    query
                        .split('&')
                        .any(|p| p.split('=').next() == Some("fresh"))
                }),
            };
            let options = EndpointOptions {
                secret_token: app
                    .config()
                    .get("health.secret_token")
                    .and_then(|v| v.as_str().map(str::to_owned)),
                oh_dear_secret: app
                    .config()
                    .get("health.oh_dear_secret")
                    .and_then(|v| v.as_str().map(str::to_owned)),
                application: app
                    .config()
                    .get("app.name")
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_else(|| "Application".into()),
                theme: if app.config().get("health.theme") == Some(serde_json::json!("dark")) {
                    Theme::Dark
                } else {
                    Theme::Light
                },
                ..EndpointOptions::default()
            };
            let ctx = Context {
                config: app.config(),
                cache: cache.as_ref(),
                clock: clock.as_ref(),
            };
            let result = web::handle(
                endpoint,
                &input,
                &options,
                &mut configured_health(app.config())?,
                &ctx,
            );
            match result {
                Ok(response) => {
                    let mut output = tiny_http::Response::from_string(response.body)
                        .with_status_code(response.status);
                    for (key, value) in response.headers {
                        output.add_header(
                            tiny_http::Header::from_bytes(key, value)
                                .map_err(|_| Error::Invalid("invalid response header".into()))?,
                        );
                    }
                    request.respond(output)?;
                }
                Err(error) => {
                    eprintln!("Health request failed: {error}");
                    request.respond(
                        tiny_http::Response::from_string("Health endpoint unavailable")
                            .with_status_code(500),
                    )?;
                }
            }
        }
        return Ok(0);
    }
    let output = app.run(command, &args[1..])?;
    print!("{}", output.stdout);
    Ok(output.exit_code)
}

fn configured_health(config: &dyn Config) -> Result<Health> {
    let mut health = Health::new();
    let kinds = config
        .get("health.checks")
        .unwrap_or_else(|| serde_json::json!(["debug", "environment", "cache"]));
    for kind in kinds
        .as_array()
        .ok_or_else(|| Error::Invalid("health.checks must be an array".into()))?
    {
        let check = match kind.as_str() {
            Some("debug") => DebugModeCheck::new().registered(),
            Some("environment") => EnvironmentCheck::new().registered(),
            Some("cache") => CacheCheck::new().registered(),
            Some("disk") => UsedDiskSpaceCheck::new().registered(),
            Some("schedule") => ScheduleCheck::new().registered(),
            Some("queue") => QueueCheck::new().registered(),
            Some("optimized") => OptimizedAppCheck::new().registered(),
            _ => {
                return Err(Error::Invalid(format!(
                    "unknown standalone check {kind}; register custom checks in your application provider"
                )));
            }
        };
        health.checks([check])?;
    }
    let state = config
        .get("health.state_dir")
        .and_then(|v| v.as_str().map(PathBuf::from))
        .unwrap_or_else(|| ".health".into());
    health
        .stores
        .push(Box::new(JsonFileStore(state.join("results.json"))));
    health.notifications.enabled = false;
    Ok(health)
}
