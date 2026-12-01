use laravel::{Application, config::Env, testing::MakesConsoleRequests};
use spatie_health::{
    Check, Health,
    checks::DebugModeCheck,
    config::{HealthConfig, StoreConfig},
    integration::{HealthFactory, service_provider},
};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(service_provider(HealthFactory(Arc::new(|| {
                let mut health = Health::configured()?;
                health.checks([DebugModeCheck::new().registered()])?;
                Ok(health)
            }))));
        })
        .with_config(|config, _| {
            config.section_mut::<HealthConfig>().stores = vec![StoreConfig::Memory];
        })
        .create();
    app.command("health:check --json")
        .await
        .assert_successful()
        .assert_output_contains("DebugMode");
}
