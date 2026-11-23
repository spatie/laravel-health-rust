use serde_json::json;
use spatie_health::{
    Check, Health, Result,
    checks::DebugModeCheck,
    contracts::Config,
    integration::{HealthServiceProvider, SystemClock},
    stores::InMemoryStore,
};
use spatie_laravel_standin::{Application, JsonConfig, adapters::MemoryCache};
use std::sync::Arc;

fn main() -> Result<()> {
    let provider = HealthServiceProvider {
        factory: Arc::new(|_| {
            let mut health = Health::new();
            health.checks([DebugModeCheck::new().registered()])?;
            health.stores.push(Box::<InMemoryStore>::default());
            Ok(health)
        }),
        cache: Arc::new(MemoryCache::default()),
        clock: Arc::new(SystemClock),
        queue: None,
    };
    let mut config = JsonConfig::default();
    config.set("app.debug", json!(false))?;
    let mut application = Application::boot(config, &[&provider])?;
    let output = application.run("health:check", &["--json".into()])?;
    assert_eq!(output.exit_code, 0);
    println!("{}", output.stdout);
    Ok(())
}
