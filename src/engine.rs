use crate::integration::{Cache, Clock};
use crate::{Error, Result, notifications::Notifications, stores::ResultStore};
use jiff::{Timestamp, tz::TimeZone};
use laravel::config::Config;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashSet, str::FromStr, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    Warning,
    Failed,
    Crashed,
    Skipped,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warning => "warning",
            Self::Failed => "failed",
            Self::Crashed => "crashed",
            Self::Skipped => "skipped",
        }
    }

    pub fn slack_color(self) -> &'static str {
        match self {
            Self::Ok => "#2EB67D",
            Self::Warning => "#ECB22E",
            Self::Failed | Self::Crashed => "#E01E5A",
            Self::Skipped => "",
        }
    }

    pub fn teams_color(self) -> &'static str {
        match self {
            Self::Ok => "Good",
            Self::Warning => "Warning",
            Self::Failed | Self::Crashed => "Attention",
            Self::Skipped => "Default",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub name: String,
    pub label: String,
    pub notification_message: String,
    pub short_summary: String,
    pub status: Status,
    pub meta: Value,
}

impl Default for CheckResult {
    fn default() -> Self {
        Self::make()
    }
}

impl CheckResult {
    pub fn make() -> Self {
        Self {
            name: String::new(),
            label: String::new(),
            notification_message: String::new(),
            short_summary: String::new(),
            status: Status::Ok,
            meta: json!({}),
        }
    }

    pub fn ok(mut self, message: impl Into<String>) -> Self {
        self.status = Status::Ok;
        self.notification_message = message.into();
        self
    }

    pub fn warning(mut self, message: impl Into<String>) -> Self {
        self.status = Status::Warning;
        self.notification_message = message.into();
        self
    }

    pub fn failed(mut self, message: impl Into<String>) -> Self {
        self.status = Status::Failed;
        self.notification_message = message.into();
        self
    }

    pub fn short_summary(mut self, summary: impl Into<String>) -> Self {
        self.short_summary = summary.into();
        self
    }

    pub fn meta(mut self, meta: Value) -> Self {
        self.meta = meta;
        self
    }

    pub fn summary(&self) -> &str {
        if self.short_summary.is_empty() {
            self.status.as_str()
        } else {
            &self.short_summary
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub finished_at: u64,
    pub check_results: Vec<CheckResult>,
}

impl Snapshot {
    pub fn all_checks_ok(&self, treat_skipped_as_failure: bool) -> bool {
        self.check_results.iter().all(|r| {
            r.status == Status::Ok || (!treat_skipped_as_failure && r.status == Status::Skipped)
        })
    }

    pub fn contains_status(&self, status: Status) -> bool {
        self.check_results.iter().any(|r| r.status == status)
    }

    pub fn command_failed(&self) -> bool {
        self.check_results
            .iter()
            .any(|r| matches!(r.status, Status::Warning | Status::Failed | Status::Crashed))
    }
}

/// The clock returns time since the Unix epoch. Cache TTLs may use a separate clock.
pub struct Context<'a> {
    pub config: &'a Config,
    pub cache: &'a Cache,
    pub clock: &'a dyn Clock,
}

impl Context<'_> {
    pub fn now(&self) -> u64 {
        self.clock.now().as_secs()
    }

    pub fn heartbeat(&self, key: &str) -> Result<()> {
        self.cache
            .put(key, json!(self.now()), Duration::from_secs(86400 * 365))?;
        Ok(())
    }
}

pub trait Check: Send + Sync {
    fn default_name(&self) -> &'static str;
    fn run(&self, context: &Context<'_>) -> Result<CheckResult>;
    fn on_terminate(&self, _request: &Value, _response: &Value) -> Result<()> {
        Ok(())
    }
    fn schedule_heartbeat_keys(&self) -> Vec<String> {
        vec![]
    }
    fn queue_heartbeat_keys(&self, _config: &Config) -> Vec<(String, String)> {
        vec![]
    }
    fn heartbeat_cache_store(&self) -> Option<String> {
        None
    }
    fn registered(self) -> RegisteredCheck
    where
        Self: Sized + 'static,
    {
        RegisteredCheck::new(self)
    }
}

type Condition = Box<dyn Fn(&Context<'_>) -> bool + Send + Sync>;

pub struct RegisteredCheck {
    pub name: String,
    pub label: String,
    custom_label: bool,
    check: Box<dyn Check>,
    schedule: croner::Cron,
    timezone: TimeZone,
    conditions: Vec<Condition>,
    grace: Duration,
}

impl RegisteredCheck {
    pub fn new(check: impl Check + 'static) -> Self {
        let name = check.default_name().to_owned();
        let label = default_label(&name);
        Self {
            name,
            label,
            custom_label: false,
            check: Box::new(check),
            schedule: croner::Cron::from_str("* * * * *").expect("valid built-in cron"),
            timezone: TimeZone::UTC,
            conditions: vec![],
            grace: Duration::ZERO,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        if !self.custom_label {
            self.label = default_label(&self.name);
        }
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self.custom_label = true;
        self
    }

    pub fn cron(mut self, expression: &str, timezone: &str) -> Result<Self> {
        if expression.split_whitespace().count() != 5 {
            return Err(Error::Invalid("cron requires five fields".into()));
        }
        self.schedule =
            croner::Cron::from_str(expression).map_err(|e| Error::Invalid(e.to_string()))?;
        self.timezone = TimeZone::get(timezone).map_err(|e| Error::Invalid(e.to_string()))?;
        Ok(self)
    }

    pub fn only_if(
        mut self,
        condition: impl Fn(&Context<'_>) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.conditions.push(Box::new(condition));
        self
    }

    pub fn unless(self, condition: impl Fn(&Context<'_>) -> bool + Send + Sync + 'static) -> Self {
        self.only_if(move |ctx| !condition(ctx))
    }

    pub fn fail_after(mut self, grace: Duration) -> Self {
        self.grace = grace;
        self
    }

    fn due(&self, ctx: &Context<'_>) -> Result<bool> {
        let seconds = i64::try_from(ctx.now()).map_err(|e| Error::Invalid(e.to_string()))?;
        let now = Timestamp::from_second(seconds - seconds % 60)
            .map_err(|e| Error::Invalid(e.to_string()))?;
        Ok(self
            .schedule
            .is_time_matching(&now.to_zoned(self.timezone.clone()))
            .map_err(|e| Error::Invalid(e.to_string()))?
            && self.conditions.iter().all(|condition| condition(ctx)))
    }
}

fn default_label(name: &str) -> String {
    name.chars()
        .enumerate()
        .fold(String::new(), |mut label, (i, c)| {
            if i > 0 && c.is_uppercase() {
                label.push(' ');
            }
            label.push(c);
            label
        })
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RunOptions {
    pub do_not_store_results: bool,
    pub no_notification: bool,
    pub fail_command_on_failing_check: bool,
}

#[derive(Default)]
pub struct Health {
    checks: Vec<RegisteredCheck>,
    pub stores: Vec<Box<dyn ResultStore>>,
    pub notifications: Notifications,
}

impl Health {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn checks(
        &mut self,
        checks: impl IntoIterator<Item = RegisteredCheck>,
    ) -> Result<&mut Self> {
        let incoming: Vec<_> = checks.into_iter().collect();
        let mut names: HashSet<_> = self.checks.iter().map(|c| c.name.as_str()).collect();
        for check in &incoming {
            if check.name.trim().is_empty() || !names.insert(&check.name) {
                return Err(Error::Invalid(format!(
                    "empty or duplicate check name: {}",
                    check.name
                )));
            }
        }
        self.checks.extend(incoming);
        Ok(self)
    }

    pub fn clear_checks(&mut self) {
        self.checks.clear();
    }

    /// Replace only the probe, retaining its name, label, schedule and conditions.
    pub fn fake(&mut self, name: &str, replacement: impl Check + 'static) -> Result<()> {
        let registered = self
            .checks
            .iter_mut()
            .find(|check| check.name == name)
            .ok_or_else(|| Error::Invalid(format!("check {name} is not registered")))?;
        registered.check = Box::new(replacement);
        Ok(())
    }

    /// Invoke from the host's request-termination middleware, after sending its response.
    pub fn terminate(&self, request: &Value, response: &Value) -> Result<()> {
        for check in &self.checks {
            check.check.on_terminate(request, response)?;
        }
        Ok(())
    }

    pub fn registered_checks(&self) -> &[RegisteredCheck] {
        &self.checks
    }

    pub fn schedule_heartbeat_keys(&self) -> Vec<String> {
        self.checks
            .iter()
            .flat_map(|c| c.check.schedule_heartbeat_keys())
            .collect()
    }

    pub fn queue_heartbeat_keys(&self, config: &Config) -> Vec<(String, String)> {
        self.checks
            .iter()
            .flat_map(|c| c.check.queue_heartbeat_keys(config))
            .collect()
    }

    pub fn schedule_heartbeats(&self) -> Vec<(String, Option<String>)> {
        self.checks
            .iter()
            .flat_map(|c| {
                c.check
                    .schedule_heartbeat_keys()
                    .into_iter()
                    .map(|key| (key, c.check.heartbeat_cache_store()))
            })
            .collect()
    }

    pub fn queue_heartbeats(&self, config: &Config) -> Vec<(String, String, Option<String>)> {
        self.checks
            .iter()
            .flat_map(|c| {
                c.check
                    .queue_heartbeat_keys(config)
                    .into_iter()
                    .map(|(queue, key)| (queue, key, c.check.heartbeat_cache_store()))
            })
            .collect()
    }

    pub fn pause(ctx: &Context<'_>, duration: Duration) -> Result<()> {
        ctx.cache.put("health:paused", json!(true), duration)?;
        Ok(())
    }

    pub fn resume(ctx: &Context<'_>) -> Result<()> {
        ctx.cache.forget("health:paused")?;
        Ok(())
    }

    /// Returns `None` when paused; the previous stored results remain unchanged.
    pub fn run(&mut self, ctx: &Context<'_>, options: RunOptions) -> Result<Option<Snapshot>> {
        if ctx.cache.get("health:paused")?.is_some() {
            return Ok(None);
        }
        let mut results = Vec::with_capacity(self.checks.len());
        for check in &self.checks {
            let due = check.due(ctx)?;
            let mut result = if !due {
                let mut result = CheckResult::make();
                result.status = Status::Skipped;
                result
            } else {
                ctx.cache
                    .wait(laravel::event::dispatch(crate::events::CheckStarting {
                        name: check.name.clone(),
                        label: check.label.clone(),
                    }))?;
                let mut result = match check.check.run(ctx) {
                    Ok(result) => result,
                    Err(error) => {
                        laravel::report(error);
                        let mut result =
                            CheckResult::make().short_summary("Check did not complete");
                        result.status = Status::Crashed;
                        result
                    }
                };
                let key = format!("health:first-failure:{}", check.name);
                if result.status == Status::Failed && !check.grace.is_zero() {
                    let first = ctx.cache.get(&key)?.and_then(|v| v.as_u64());
                    if first.is_none() {
                        ctx.cache
                            .put(&key, json!(ctx.now()), Duration::from_secs(86400 * 365))?;
                    }
                    if first
                        .is_none_or(|first| ctx.now().saturating_sub(first) < check.grace.as_secs())
                    {
                        result.status = Status::Warning;
                    }
                } else if result.status == Status::Ok {
                    ctx.cache.forget(&key)?;
                }
                result
            };
            result.name.clone_from(&check.name);
            result.label.clone_from(&check.label);
            if result.short_summary.is_empty() {
                result.short_summary = result.status.as_str().into();
            }
            if due {
                ctx.cache
                    .wait(laravel::event::dispatch(crate::events::CheckEnded {
                        result: result.clone(),
                    }))?;
            }
            results.push(result);
        }
        let snapshot = Snapshot {
            finished_at: ctx.now(),
            check_results: results,
        };
        if !options.do_not_store_results {
            for store in &mut self.stores {
                store.save(&snapshot)?;
            }
        }
        if !options.no_notification {
            self.notifications.send(ctx, &snapshot)?;
        }
        ctx.cache
            .wait(laravel::event::dispatch(crate::integration::HealthChecked(
                snapshot.clone(),
            )))?;
        Ok(Some(snapshot))
    }

    pub fn latest(&self) -> Result<Option<Snapshot>> {
        self.stores.first().map_or(Ok(None), |store| store.latest())
    }
}
