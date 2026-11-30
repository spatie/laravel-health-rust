//! Laravel integration. Blocking probes run inside `block_in_place` on a multithread runtime.
use crate::{Context, Health, Result, RunOptions, Snapshot};
use laravel::{
    cache::Repository,
    config::Config,
    console::{Console, clap},
    container::{Inject, Registrar},
    foundation::ServiceProvider,
    queue::{self, Queueable},
    schedule::Schedule,
};
use serde_json::Value;
use std::{future::Future, sync::Arc, time::Duration};

pub trait Clock: Send + Sync {
    fn now(&self) -> Duration;
}

pub struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> Duration {
        Duration::from_secs(laravel::now().timestamp().as_second().max(0) as u64)
    }
}

/// A synchronous bridge to a real Laravel repository, not a cache implementation.
/// Call synchronous health APIs on a blocking thread, with this runtime still alive.
pub struct Cache {
    pub repository: Repository,
    pub runtime: tokio::runtime::Handle,
    context: laravel::context::Context,
}

impl Cache {
    pub fn new(repository: Repository) -> Result<Self> {
        Ok(Self {
            repository,
            runtime: tokio::runtime::Handle::current(),
            context: laravel::context::Context::current().ok_or_else(|| {
                crate::Error::Invalid("construct Cache inside a Laravel application scope".into())
            })?,
        })
    }
    pub fn wait<T>(&self, future: impl Future<Output = T>) -> T {
        self.runtime.block_on(self.context.clone().scope(future))
    }
    pub fn get(&self, key: &str) -> Result<Option<Value>> {
        Ok(self.wait(self.repository.get(key))?)
    }
    pub fn put(&self, key: &str, value: Value, ttl: Duration) -> Result<()> {
        Ok(self.wait(self.repository.put(key, value, ttl))?)
    }
    pub fn add(&self, key: &str, value: Value, ttl: Duration) -> Result<bool> {
        Ok(self.wait(self.repository.add(key, value, ttl))?)
    }
    pub fn forget(&self, key: &str) -> Result<()> {
        self.wait(self.repository.forget(key))?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct HealthFactory(pub Arc<dyn Fn() -> Result<Health> + Send + Sync>);

pub struct HealthServiceProvider {
    pub factory: HealthFactory,
}

impl ServiceProvider for HealthServiceProvider {
    fn config(&self, config: &mut Config, _env: &laravel::config::Env) {
        config.set(crate::web::EndpointOptions::default());
    }
    fn register(&self, app: &mut Registrar) {
        app.instance(self.factory.clone());
        app.commands()
            .add::<CheckCommand>()
            .add::<ListCommand>()
            .add::<PauseCommand>()
            .add::<ResumeCommand>()
            .add::<QueueCommand>()
            .add::<ScheduleCommand>();
    }
}

pub fn register_schedule(schedule: &mut Schedule) {
    for command in [
        "health:schedule-check-heartbeat",
        "health:queue-check",
        "health:check",
    ] {
        schedule.command(command).every_minute().blocking();
    }
}

pub(crate) fn context<'a>(config: &'a Config, cache: &'a Cache) -> Context<'a> {
    Context {
        config,
        cache,
        clock: &SystemClock,
    }
}

pub(crate) async fn cache() -> laravel::Result<Cache> {
    Ok(Cache::new(laravel::cache::manager().default_store()?)?)
}

/// Run completed, emitted through Laravel's event dispatcher after results are stored.
#[derive(Clone)]
pub struct HealthChecked(pub Snapshot);

pub async fn run(
    factory: &HealthFactory,
    options: RunOptions,
) -> laravel::Result<Option<Snapshot>> {
    let cache = cache().await?;
    let config = laravel::config();
    let snapshot = tokio::task::block_in_place(|| {
        let mut health = (factory.0)()?;
        health.run(&context(&config, &cache), options)
    })?;
    if let Some(snapshot) = &snapshot {
        laravel::event::dispatch(HealthChecked(snapshot.clone())).await?;
    }
    Ok(snapshot)
}

#[derive(clap::Parser)]
#[command(name = "health:check", about = "Run application health checks")]
pub struct CheckCommand {
    #[arg(long)]
    json: bool,
    #[arg(long)]
    do_not_store_results: bool,
    #[arg(long)]
    no_notification: bool,
    #[arg(long)]
    fail_command_on_failing_check: bool,
}

#[laravel::console::command]
impl CheckCommand {
    async fn handle(
        self,
        console: &mut Console,
        factory: Inject<HealthFactory>,
    ) -> laravel::Result<u8> {
        let snapshot = run(
            &factory,
            RunOptions {
                do_not_store_results: self.do_not_store_results,
                no_notification: self.no_notification,
                fail_command_on_failing_check: self.fail_command_on_failing_check,
            },
        )
        .await?;
        if self.json {
            console.line(serde_json::to_string(&snapshot)?);
        } else if let Some(snapshot) = &snapshot {
            print_snapshot(console, snapshot);
        } else {
            console.line("Checks paused");
        }
        Ok(u8::from(
            self.fail_command_on_failing_check && snapshot.is_some_and(|s| s.command_failed()),
        ))
    }
}

fn print_snapshot(console: &mut Console, snapshot: &Snapshot) {
    for result in &snapshot.check_results {
        console.line(format!(
            "{}\t{}\t{}",
            result.label,
            result.status.as_str(),
            result.summary()
        ));
    }
}

#[derive(clap::Parser)]
#[command(name = "health:list", about = "List the latest health results")]
pub struct ListCommand {
    #[arg(long)]
    fresh: bool,
    #[arg(long)]
    do_not_store_results: bool,
    #[arg(long)]
    no_notification: bool,
    #[arg(long)]
    fail_command_on_failing_check: bool,
}
#[laravel::console::command]
impl ListCommand {
    async fn handle(
        self,
        console: &mut Console,
        factory: Inject<HealthFactory>,
    ) -> laravel::Result<u8> {
        let fresh = if self.fresh {
            run(
                &factory,
                RunOptions {
                    do_not_store_results: self.do_not_store_results,
                    no_notification: self.no_notification,
                    fail_command_on_failing_check: self.fail_command_on_failing_check,
                },
            )
            .await?
        } else {
            None
        };
        let snapshot = match fresh {
            Some(snapshot) => Some(snapshot),
            None => tokio::task::block_in_place(|| (factory.0)()?.latest())?,
        };
        let failed = self.fail_command_on_failing_check
            && snapshot.as_ref().is_some_and(Snapshot::command_failed);
        if let Some(snapshot) = snapshot {
            print_snapshot(console, &snapshot);
        } else {
            console.line("No health check results yet");
        }
        Ok(u8::from(failed))
    }
}

#[derive(clap::Parser)]
#[command(name = "health:pause", about = "Pause checks for a number of seconds")]
pub struct PauseCommand {
    #[arg(default_value_t = 300)]
    seconds: u64,
}
#[laravel::console::command]
impl PauseCommand {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        laravel::cache::put("health:paused", true, Duration::from_secs(self.seconds)).await?;
        console.line("Checks paused");
        Ok(())
    }
}

#[derive(clap::Parser)]
#[command(name = "health:resume", about = "Resume health checks")]
pub struct ResumeCommand;
#[laravel::console::command]
impl ResumeCommand {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        laravel::cache::forget("health:paused").await?;
        console.line("Checks resumed");
        Ok(())
    }
}

#[derive(Queueable)]
pub struct HeartbeatJob {
    pub cache_key: String,
}
#[queue::job(name = "spatie.health.heartbeat")]
impl HeartbeatJob {
    async fn handle(self) -> laravel::Result<()> {
        laravel::cache::put(
            &self.cache_key,
            SystemClock.now().as_secs(),
            Duration::from_secs(86400 * 365),
        )
        .await
    }
}

#[derive(clap::Parser)]
#[command(name = "health:queue-check", about = "Dispatch heartbeat jobs")]
pub struct QueueCommand;
#[laravel::console::command]
impl QueueCommand {
    async fn handle(
        self,
        console: &mut Console,
        factory: Inject<HealthFactory>,
    ) -> laravel::Result<()> {
        let keys = tokio::task::block_in_place(|| (factory.0)().map(|h| h.queue_heartbeat_keys()))?;
        for (queue, cache_key) in keys {
            queue::dispatch(HeartbeatJob { cache_key })
                .on_queue(queue)
                .await?;
        }
        console.line("Queue heartbeat jobs dispatched");
        Ok(())
    }
}

#[derive(clap::Parser)]
#[command(
    name = "health:schedule-check-heartbeat",
    about = "Record scheduler heartbeat"
)]
pub struct ScheduleCommand;
#[laravel::console::command]
impl ScheduleCommand {
    async fn handle(
        self,
        console: &mut Console,
        factory: Inject<HealthFactory>,
    ) -> laravel::Result<()> {
        let keys =
            tokio::task::block_in_place(|| (factory.0)().map(|h| h.schedule_heartbeat_keys()))?;
        for key in keys {
            laravel::cache::put(
                &key,
                SystemClock.now().as_secs(),
                Duration::from_secs(86400 * 365),
            )
            .await?;
        }
        console.line("Schedule heartbeat recorded");
        Ok(())
    }
}
