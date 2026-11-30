use laravel::{Application, config::Env, testing::MakesConsoleRequests};
use spatie_health::{
    Check, Health,
    checks::DebugModeCheck,
    integration::{HealthFactory, HealthServiceProvider},
};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(HealthServiceProvider {
                factory: HealthFactory(Arc::new(|| {
                    let mut health = Health::new();
                    health.checks([DebugModeCheck::new().registered()])?;
                    Ok(health)
                })),
            });
        })
        .create();
    app.command("health:check --json")
        .await
        .assert_successful()
        .assert_output_contains("DebugMode");
}
