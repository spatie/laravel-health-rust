//! Laravel providers, commands and native queue jobs. Probes run on blocking threads.
use crate::{Context, Health, Result, RunOptions, Snapshot};
use laravel::{
    cache::Repository,
    config::Config,
    console::{Console, clap},
    container::Inject,
    foundation::ServiceProvider,
    queue::{self, Queueable},
    schedule::Schedule,
};
use serde_json::Value;
use spatie_package_tools::Package;
use std::{future::Future, sync::Arc, time::Duration};

/// Run synchronous probes without blocking the application's async runtime.
pub async fn blocking<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T> + Send + 'static,
) -> laravel::Result<T> {
    Ok(laravel::task::spawn_blocking(operation).await??)
}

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
    pub fn store(&self, name: &str) -> Result<Self> {
        let repository = self.wait(async { laravel::cache::manager().store(name) })?;
        Ok(Self {
            repository,
            runtime: self.runtime.clone(),
            context: self.context.clone(),
        })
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

/// Register endpoint defaults, the application-owned health factory and commands.
pub fn service_provider(factory: HealthFactory) -> impl ServiceProvider {
    Package::new("health")
        .config(|config, env| {
            config.set(crate::web::EndpointOptions::from_env(env));
            config.set(crate::config::HealthConfig::from_env(env));
        })
        .command::<CheckCommand>()
        .command::<ListCommand>()
        .command::<PauseCommand>()
        .command::<ResumeCommand>()
        .command::<QueueCommand>()
        .command::<ScheduleCommand>()
        .migrations(laravel::db::migrations!("database/migrations"))
        .register(move |app| {
            app.instance(factory.clone());
            app.instance(HeartbeatDispatcher::default());
        })
}

pub fn register_schedule(schedule: &mut Schedule) {
    for command in [
        "health:schedule-check-heartbeat",
        "health:queue-check-heartbeat",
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

/// Run completed, emitted through Laravel's event dispatcher after results are stored.
#[derive(Clone)]
pub struct HealthChecked(pub Snapshot);

pub async fn run(
    factory: &HealthFactory,
    options: RunOptions,
) -> laravel::Result<Option<Snapshot>> {
    let factory = factory.clone();
    let snapshot = blocking(move || {
        let cache = Cache::new(laravel::cache::manager().default_store()?)?;
        let config = laravel::config();
        let mut health = (factory.0)()?;
        health.run(&context(&config, &cache), options)
    })
    .await?;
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
            None => blocking(move || (factory.0)()?.latest()).await?,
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

#[derive(Queueable, serde::Serialize, serde::Deserialize)]
pub struct HeartbeatJob {
    pub cache_key: String,
    #[serde(default)]
    pub cache_store: Option<String>,
}
#[queue::job(name = "spatie.health.heartbeat")]
impl HeartbeatJob {
    async fn handle(self) -> laravel::Result<()> {
        self.record().await
    }
}

impl HeartbeatJob {
    /// Custom jobs can call this after applying their own queue options.
    pub async fn record(self) -> laravel::Result<()> {
        let manager = laravel::cache::manager();
        let store = match &self.cache_store {
            Some(name) => manager.store(name)?,
            None => manager.default_store()?,
        };
        store
            .put(
                &self.cache_key,
                SystemClock.now().as_secs(),
                Duration::from_secs(86400 * 365),
            )
            .await
    }
}

type DispatchHeartbeat = dyn Fn(HeartbeatJob, String) -> std::pin::Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>>
    + Send
    + Sync;

/// Override this container service to select a custom native job and dispatch options.
#[derive(Clone)]
pub struct HeartbeatDispatcher(Arc<DispatchHeartbeat>);

impl HeartbeatDispatcher {
    pub fn using<J: queue::Job + 'static>(
        dispatch: impl Fn(HeartbeatJob) -> queue::PendingDispatch<J> + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(move |heartbeat, queue| {
            let pending = dispatch(heartbeat).on_queue(queue);
            Box::pin(async move { pending.await.map(|_| ()) })
        }))
    }
}

impl Default for HeartbeatDispatcher {
    fn default() -> Self {
        Self::using(queue::dispatch)
    }
}

#[derive(clap::Parser)]
#[command(
    name = "health:queue-check-heartbeat",
    alias = "health:queue-check",
    about = "Dispatch heartbeat jobs"
)]
pub struct QueueCommand;
#[laravel::console::command]
impl QueueCommand {
    async fn handle(
        self,
        console: &mut Console,
        factory: Inject<HealthFactory>,
        dispatcher: Inject<HeartbeatDispatcher>,
    ) -> laravel::Result<()> {
        let keys =
            blocking(move || (factory.0)().map(|h| h.queue_heartbeats(&laravel::config()))).await?;
        for (queue, cache_key, cache_store) in keys {
            (dispatcher.0)(
                HeartbeatJob {
                    cache_key,
                    cache_store,
                },
                queue,
            )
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
        let keys = blocking(move || (factory.0)().map(|h| h.schedule_heartbeats())).await?;
        for (cache_key, cache_store) in keys {
            HeartbeatJob {
                cache_key,
                cache_store,
            }
            .record()
            .await?;
        }
        console.line("Schedule heartbeat recorded");
        Ok(())
    }
}
