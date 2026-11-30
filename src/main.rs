use spatie_health::{
    Check, Health,
    checks::{CacheCheck, DebugModeCheck, EnvironmentCheck},
    integration::{HealthFactory, HealthServiceProvider, register_schedule},
    stores::JsonFileStore,
    web,
};
use std::{process::ExitCode, sync::Arc};

fn main() -> ExitCode {
    laravel::Application::configure()
        .with_providers(|providers| {
            providers.add(HealthServiceProvider {
                factory: HealthFactory(Arc::new(|| {
                    let mut health = Health::new();
                    health.checks([
                        DebugModeCheck::new().registered(),
                        EnvironmentCheck::new().registered(),
                        CacheCheck::new().registered(),
                    ])?;
                    health
                        .stores
                        .push(Box::new(JsonFileStore("storage/health.json".into())));
                    Ok(health)
                })),
            });
        })
        .with_schedule(|schedule, _| register_schedule(schedule))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/health", web::simple);
                route.get("/health.json", web::json);
                route.get("/health/dashboard", web::page);
                route.get("/oh-dear-health-check-results", web::oh_dear);
            });
        })
        .run()
}
