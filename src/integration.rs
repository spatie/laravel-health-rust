//! Framework wiring. Only this module deals with commands and service providers.
use crate::{Context, Error, Health, Result, RunOptions};
use serde_json::json;
use spatie_laravel_contracts::{
    Cache, Clock, Command, CommandOutput, Job, Queue, Runtime, ServiceProvider,
    scheduling::{ScheduledCommand, Scheduler},
};
use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> Duration {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before epoch")
    }
}

pub type HealthFactory = Arc<dyn Fn(&dyn Runtime) -> Result<Health> + Send + Sync>;
pub type QueueFactory = Arc<dyn Fn() -> Result<Box<dyn Queue>> + Send + Sync>;

pub struct HealthServiceProvider {
    pub factory: HealthFactory,
    pub cache: Arc<dyn Cache>,
    pub clock: Arc<dyn Clock>,
    pub queue: Option<QueueFactory>,
}

pub const COMMANDS: [&str; 6] = [
    "health:check",
    "health:list",
    "health:pause",
    "health:resume",
    "health:schedule-check-heartbeat",
    "health:queue-check",
];

impl ServiceProvider for HealthServiceProvider {
    fn register(&self, runtime: &mut dyn Runtime) -> spatie_laravel_contracts::Result<()> {
        runtime.config_mut().defaults("health", json!({"treat_skipped_as_failure":true,"json_results_failure_status":200,"theme":"light"}))?;
        for name in COMMANDS {
            runtime.commands_mut().register(Arc::new(HealthCommand {
                name,
                factory: self.factory.clone(),
                cache: self.cache.clone(),
                clock: self.clock.clone(),
                queue: self.queue.clone(),
            }))?;
        }
        Ok(())
    }
}

struct HealthCommand {
    name: &'static str,
    factory: HealthFactory,
    cache: Arc<dyn Cache>,
    clock: Arc<dyn Clock>,
    queue: Option<QueueFactory>,
}

impl Command for HealthCommand {
    fn name(&self) -> &'static str {
        self.name
    }
    fn run(
        &self,
        runtime: &dyn Runtime,
        args: &[String],
    ) -> spatie_laravel_contracts::Result<CommandOutput> {
        self.execute(runtime, args)
            .map_err(|error| spatie_laravel_contracts::Error::Backend(error.to_string()))
    }
}

impl HealthCommand {
    fn execute(&self, runtime: &dyn Runtime, args: &[String]) -> Result<CommandOutput> {
        let ctx = Context {
            config: runtime.config(),
            cache: self.cache.as_ref(),
            clock: self.clock.as_ref(),
        };
        let mut output = CommandOutput {
            exit_code: 0,
            stdout: String::new(),
        };
        match self.name {
            "health:pause" => {
                if args.len() > 1 {
                    return Err(Error::Invalid("usage: health:pause [seconds]".into()));
                }
                let seconds = args
                    .first()
                    .map(|s| s.parse::<u64>().map_err(|e| Error::Invalid(e.to_string())))
                    .transpose()?
                    .unwrap_or(300);
                Health::pause(&ctx, Duration::from_secs(seconds))?;
                output.stdout = "Checks paused\n".into();
            }
            "health:resume" => {
                no_args(args)?;
                Health::resume(&ctx)?;
                output.stdout = "Checks resumed\n".into();
            }
            "health:list" => {
                let mut health = (self.factory)(runtime)?;
                let mut options = RunOptions::default();
                let mut fresh = false;
                for argument in args {
                    match argument.as_str() {
                        "--fresh" => fresh = true,
                        "--do-not-store-results" => options.do_not_store_results = true,
                        "--no-notification" => options.no_notification = true,
                        "--fail-command-on-failing-check" => {
                            options.fail_command_on_failing_check = true
                        }
                        _ => {
                            return Err(Error::Invalid(format!(
                                "unknown health:list argument {argument}"
                            )));
                        }
                    }
                }
                let snapshot = if fresh {
                    health.run(&ctx, options)?
                } else {
                    None
                };
                let snapshot = match snapshot {
                    Some(snapshot) => Some(snapshot),
                    None => health.latest()?,
                };
                if let Some(snapshot) = snapshot {
                    output.exit_code = u8::from(
                        options.fail_command_on_failing_check && snapshot.command_failed(),
                    );
                    output.stdout = snapshot
                        .check_results
                        .iter()
                        .map(|r| format!("{}\t{}\t{}\n", r.label, r.status.as_str(), r.summary()))
                        .collect();
                } else {
                    output.stdout = "No health check results yet\n".into();
                }
            }
            "health:schedule-check-heartbeat" => {
                no_args(args)?;
                for key in (self.factory)(runtime)?.schedule_heartbeat_keys() {
                    ctx.heartbeat(&key)?;
                }
                output.stdout = "Schedule heartbeat recorded\n".into();
            }
            "health:queue-check" => {
                no_args(args)?;
                let heartbeats = (self.factory)(runtime)?.queue_heartbeat_keys();
                if !heartbeats.is_empty() {
                    let factory = self
                        .queue
                        .as_ref()
                        .ok_or_else(|| Error::Invalid("queue factory not configured".into()))?;
                    let mut queue = factory()?;
                    for (name, key) in heartbeats {
                        queue.push(
                            &name,
                            Job {
                                name: "health.heartbeat".into(),
                                payload: json!({"cache_key":key}),
                            },
                        )?;
                    }
                }
                output.stdout = "Queue heartbeat jobs dispatched\n".into();
            }
            "health:check" => {
                let mut options = RunOptions::default();
                let mut json = false;
                for arg in args {
                    match arg.as_str() {
                        "--do-not-store-results" => options.do_not_store_results = true,
                        "--no-notification" => options.no_notification = true,
                        "--fail-command-on-failing-check" => {
                            options.fail_command_on_failing_check = true
                        }
                        "--json" => json = true,
                        _ => {
                            return Err(Error::Invalid(format!(
                                "unknown health:check argument {arg}"
                            )));
                        }
                    }
                }
                let mut health = (self.factory)(runtime)?;
                if let Some(snapshot) = health.run(&ctx, options)? {
                    output.exit_code = u8::from(
                        options.fail_command_on_failing_check && snapshot.command_failed(),
                    );
                    output.stdout = if json {
                        format!("{}\n", serde_json::to_string(&snapshot)?)
                    } else {
                        snapshot
                            .check_results
                            .iter()
                            .map(|r| {
                                format!("{}\t{}\t{}\n", r.label, r.status.as_str(), r.summary())
                            })
                            .collect()
                    };
                } else {
                    output.stdout = if json {
                        "null\n".into()
                    } else {
                        "Checks paused\n".into()
                    };
                }
            }
            _ => unreachable!("only built-in commands registered"),
        }
        Ok(output)
    }
}

fn no_args(args: &[String]) -> Result<()> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(Error::Invalid("unexpected command arguments".into()))
    }
}

/// Called by the worker *after dequeue*, not by the dispatcher.
pub fn handle_heartbeat_job(context: &Context<'_>, job: &Job) -> Result<()> {
    if job.name != "health.heartbeat" {
        return Err(Error::Invalid("not a health heartbeat job".into()));
    }
    let key = job.payload["cache_key"]
        .as_str()
        .ok_or_else(|| Error::Invalid("heartbeat job lacks cache_key".into()))?;
    context.heartbeat(key)
}

pub fn register_schedule(scheduler: &mut dyn Scheduler) -> Result<()> {
    for command in [
        "health:schedule-check-heartbeat",
        "health:queue-check",
        "health:check",
    ] {
        scheduler.register(ScheduledCommand {
            command: command.into(),
            arguments: vec![],
            expression: "* * * * *".into(),
            timezone: "UTC".into(),
        })?;
    }
    Ok(())
}

/// Execute due command registrations once per minute in a host-owned scheduler loop.
/// The caller persists `last_minute` across ticks and provides overlap exclusion across hosts.
pub fn tick_schedule(
    scheduler: &dyn Scheduler,
    runtime: &dyn Runtime,
    now: Duration,
    last_minute: &mut Option<u64>,
) -> Result<Vec<CommandOutput>> {
    use std::str::FromStr;
    let minute = now.as_secs() / 60;
    if *last_minute == Some(minute) {
        return Ok(vec![]);
    }
    let at = jiff::Timestamp::from_second(
        i64::try_from(minute * 60).map_err(|e| Error::Invalid(e.to_string()))?,
    )
    .map_err(|e| Error::Invalid(e.to_string()))?;
    let mut due = vec![];
    for task in scheduler.tasks() {
        if task.expression.split_whitespace().count() != 5 {
            return Err(Error::Invalid("cron requires five fields".into()));
        }
        let cron =
            croner::Cron::from_str(&task.expression).map_err(|e| Error::Invalid(e.to_string()))?;
        let timezone =
            jiff::tz::TimeZone::get(&task.timezone).map_err(|e| Error::Invalid(e.to_string()))?;
        if cron
            .is_time_matching(&at.to_zoned(timezone))
            .map_err(|e| Error::Invalid(e.to_string()))?
        {
            due.push(task);
        }
    }
    *last_minute = Some(minute);
    due.into_iter()
        .map(|task| {
            Ok(runtime
                .commands()
                .find(&task.command)?
                .run(runtime, &task.arguments)?)
        })
        .collect()
}
