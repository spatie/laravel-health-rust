//! Built-in checks and application-owned probes. Probe errors become crashed results in the runner.
use crate::{Check, CheckResult, Context, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

pub struct CallbackCheck<F> {
    name: &'static str,
    callback: F,
}

impl<F> CallbackCheck<F> {
    pub fn new(name: &'static str, callback: F) -> Self {
        Self { name, callback }
    }
}

impl<F> Check for CallbackCheck<F>
where
    F: Fn(&Context<'_>) -> Result<CheckResult> + Send + Sync,
{
    fn default_name(&self) -> &'static str {
        self.name
    }
    fn run(&self, context: &Context<'_>) -> Result<CheckResult> {
        (self.callback)(context)
    }
}

#[derive(Default)]
pub struct DebugModeCheck {
    expected: bool,
}

impl DebugModeCheck {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn expected_to_be(mut self, expected: bool) -> Self {
        self.expected = expected;
        self
    }
}

impl Check for DebugModeCheck {
    fn default_name(&self) -> &'static str {
        "DebugMode"
    }
    fn run(&self, ctx: &Context<'_>) -> Result<CheckResult> {
        let actual = ctx.config.app.debug;
        let result = CheckResult::make()
            .meta(json!({"actual":actual, "expected":self.expected}))
            .short_summary(actual.to_string());
        Ok(if actual == self.expected {
            result
        } else {
            result.failed(format!(
                "Debug mode was expected to be {}, but was {actual}",
                self.expected
            ))
        })
    }
}

pub struct EnvironmentCheck {
    expected: String,
}

impl Default for EnvironmentCheck {
    fn default() -> Self {
        Self {
            expected: "production".into(),
        }
    }
}
impl EnvironmentCheck {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn expect_environment(mut self, expected: impl Into<String>) -> Self {
        self.expected = expected.into();
        self
    }
}
impl Check for EnvironmentCheck {
    fn default_name(&self) -> &'static str {
        "Environment"
    }
    fn run(&self, ctx: &Context<'_>) -> Result<CheckResult> {
        let actual = ctx.config.app.env.to_string();
        let result = CheckResult::make()
            .meta(json!({"actual": actual, "expected":self.expected}))
            .short_summary(&actual);
        Ok(if actual == self.expected {
            result
        } else {
            result.failed(format!(
                "Environment was expected to be {}, but was {actual}",
                self.expected
            ))
        })
    }
}

#[derive(Default)]
pub struct OptimizedAppCheck {
    checks: Vec<&'static str>,
}

impl OptimizedAppCheck {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn check_config(mut self) -> Self {
        self.checks.push("config");
        self
    }
    pub fn check_routes(mut self) -> Self {
        self.checks.push("routes");
        self
    }
    pub fn check_events(mut self) -> Self {
        self.checks.push("events");
        self
    }
}
impl Check for OptimizedAppCheck {
    fn default_name(&self) -> &'static str {
        "OptimizedApp"
    }
    fn run(&self, _ctx: &Context<'_>) -> Result<CheckResult> {
        Err(Error::Invalid(
            "Laravel 0.1.0 does not expose PHP-style config, route or event cache status".into(),
        ))
    }
}

#[derive(Default)]
pub struct CacheCheck;
impl CacheCheck {
    pub fn new() -> Self {
        Self
    }
}
impl Check for CacheCheck {
    fn default_name(&self) -> &'static str {
        "Cache"
    }
    fn run(&self, ctx: &Context<'_>) -> Result<CheckResult> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let key = format!(
            "health:probe:{}:{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let expected = json!(format!("{}:{key}", ctx.now()));
        let probe = || -> Result<bool> {
            ctx.cache
                .put(&key, expected.clone(), Duration::from_secs(10))?;
            Ok(ctx.cache.get(&key)? == Some(expected))
        };
        let result = probe();
        let cleanup = ctx.cache.forget(&key);
        Ok(match (result, cleanup) {
            (Ok(true), Ok(())) => CheckResult::make(),
            _ => CheckResult::make()
                .failed("Could not write, read and remove an application cache value"),
        })
    }
}

/// Supply your application's actual pool. Sizes are decimal MB, matching the PHP diagnostics.
pub trait DatabaseDiagnostics: Send + Sync {
    fn ping(&self, connection: &str) -> Result<()>;
    fn database_size_mb(&self, connection: &str) -> Result<f64>;
    fn table_size_mb(&self, connection: &str, table: &str) -> Result<f64>;
    fn connection_count(&self, connection: &str) -> Result<u64>;
}

/// Diagnostics using the application's Laravel database manager.
#[derive(Default)]
pub struct LaravelDatabase;

impl LaravelDatabase {
    fn connection(name: &str) -> Result<laravel::db::AnyConnection> {
        Ok(if name == "default" {
            laravel::db::default_connection()?
        } else {
            laravel::db::connection(name)?
        })
    }
}

impl DatabaseDiagnostics for LaravelDatabase {
    fn ping(&self, connection: &str) -> Result<()> {
        tokio::runtime::Handle::current()
            .block_on(Self::connection(connection)?.query("SELECT 1").select())?;
        Ok(())
    }
    fn database_size_mb(&self, connection: &str) -> Result<f64> {
        let connection = Self::connection(connection)?;
        if connection.driver() != laravel::db::Driver::Sqlite {
            return Err(Error::Invalid(
                "LaravelDatabase size diagnostics currently require SQLite".into(),
            ));
        }
        let bytes = tokio::runtime::Handle::current().block_on(connection.query("SELECT page_count * page_size AS bytes FROM pragma_page_count(), pragma_page_size()").select_one())?
            .ok_or_else(|| Error::Invalid("SQLite did not return its size".into()))?.try_get::<i64>("bytes")?;
        Ok(bytes as f64 / 1024.0 / 1024.0)
    }
    fn table_size_mb(&self, _: &str, _: &str) -> Result<f64> {
        Err(Error::Invalid("LaravelDatabase does not expose portable per-table sizes; supply database-specific diagnostics".into()))
    }
    fn connection_count(&self, _: &str) -> Result<u64> {
        Err(Error::Invalid("LaravelDatabase does not expose server connection counts; supply database-specific diagnostics".into()))
    }
}

pub struct DatabaseCheck {
    probe: Arc<dyn DatabaseDiagnostics>,
    connection: String,
}
impl DatabaseCheck {
    pub fn new(probe: Arc<dyn DatabaseDiagnostics>) -> Self {
        Self {
            probe,
            connection: "default".into(),
        }
    }
    pub fn connection_name(mut self, connection: impl Into<String>) -> Self {
        self.connection = connection.into();
        self
    }
}
impl Check for DatabaseCheck {
    fn default_name(&self) -> &'static str {
        "Database"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let result = CheckResult::make().meta(json!({"connection_name":self.connection}));
        Ok(match self.probe.ping(&self.connection) {
            Ok(()) => result,
            Err(_) => result.failed("Could not connect to the database"),
        })
    }
}

pub struct DatabaseSizeCheck {
    probe: Arc<dyn DatabaseDiagnostics>,
    connection: String,
    maximum_gb: f64,
}
impl DatabaseSizeCheck {
    pub fn new(probe: Arc<dyn DatabaseDiagnostics>) -> Self {
        Self {
            probe,
            connection: "default".into(),
            maximum_gb: 1.0,
        }
    }
    pub fn connection_name(mut self, connection: impl Into<String>) -> Self {
        self.connection = connection.into();
        self
    }
    pub fn fail_when_size_above_gb(mut self, maximum: f64) -> Self {
        self.maximum_gb = maximum;
        self
    }
}
impl Check for DatabaseSizeCheck {
    fn default_name(&self) -> &'static str {
        "DatabaseSize"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let gb = (self.probe.database_size_mb(&self.connection)? / 1000.0 * 100.0).round() / 100.0;
        let result = CheckResult::make()
            .meta(json!({"database_size":gb}))
            .short_summary(format!("{gb} GB"));
        Ok(if gb >= self.maximum_gb {
            result.failed(format!(
                "Database size is {gb} GB, threshold {} GB",
                self.maximum_gb
            ))
        } else {
            result
        })
    }
}

pub struct DatabaseTableSizeCheck {
    probe: Arc<dyn DatabaseDiagnostics>,
    connection: String,
    tables: BTreeMap<String, f64>,
}
impl DatabaseTableSizeCheck {
    pub fn new(probe: Arc<dyn DatabaseDiagnostics>) -> Self {
        Self {
            probe,
            connection: "default".into(),
            tables: BTreeMap::new(),
        }
    }
    pub fn connection_name(mut self, connection: impl Into<String>) -> Self {
        self.connection = connection.into();
        self
    }
    pub fn table(mut self, table: impl Into<String>, maximum_mb: f64) -> Self {
        self.tables.insert(table.into(), maximum_mb);
        self
    }
}
impl Check for DatabaseTableSizeCheck {
    fn default_name(&self) -> &'static str {
        "DatabaseTableSize"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let mut sizes = vec![];
        let mut large = vec![];
        for (name, max) in &self.tables {
            let actual = self.probe.table_size_mb(&self.connection, name)?;
            sizes.push(json!({"name":name,"actualSize":actual,"maxSize":max}));
            if actual > *max {
                large.push(format!("{name} ({actual} MB)"));
            }
        }
        let result = CheckResult::make().meta(json!(sizes));
        Ok(if large.is_empty() {
            result.short_summary("Table sizes are ok")
        } else {
            result.failed(format!("Tables too big: {}", large.join(", ")))
        })
    }
}

pub struct DatabaseConnectionCountCheck {
    probe: Arc<dyn DatabaseDiagnostics>,
    connection: String,
    warning: Option<u64>,
    failure: u64,
}
impl DatabaseConnectionCountCheck {
    pub fn new(probe: Arc<dyn DatabaseDiagnostics>) -> Self {
        Self {
            probe,
            connection: "default".into(),
            warning: None,
            failure: 50,
        }
    }
    pub fn connection_name(mut self, connection: impl Into<String>) -> Self {
        self.connection = connection.into();
        self
    }
    pub fn warn_when_more_connections_than(mut self, count: u64) -> Self {
        self.warning = Some(count);
        self
    }
    pub fn fail_when_more_connections_than(mut self, count: u64) -> Self {
        self.failure = count;
        self
    }
}
impl Check for DatabaseConnectionCountCheck {
    fn default_name(&self) -> &'static str {
        "DatabaseConnectionCount"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let count = self.probe.connection_count(&self.connection)?;
        let result = CheckResult::make()
            .meta(json!({"connection_count":count}))
            .short_summary(format!("{count} connections"));
        Ok(if count > self.failure {
            result.failed(format!("Too many database connections ({count})"))
        } else if self.warning.is_some_and(|warning| count > warning) {
            result.warning(format!("{count} connections"))
        } else {
            result
        })
    }
}

pub struct PingCheck {
    pub url: String,
    pub method: reqwest::Method,
    pub headers: reqwest::header::HeaderMap,
    pub timeout: Duration,
    pub retry_times: u32,
    pub failure_message: Option<String>,
    pub client: reqwest::blocking::Client,
}
impl PingCheck {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            method: reqwest::Method::GET,
            headers: Default::default(),
            timeout: Duration::from_secs(1),
            retry_times: 1,
            failure_message: None,
            client: reqwest::blocking::Client::new(),
        }
    }
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    pub fn retry_times(mut self, count: u32) -> Self {
        self.retry_times = count;
        self
    }
    pub fn method(mut self, method: reqwest::Method) -> Self {
        self.method = method;
        self
    }
    pub fn headers(mut self, headers: reqwest::header::HeaderMap) -> Self {
        self.headers = headers;
        self
    }
    pub fn failure_message(mut self, message: impl Into<String>) -> Self {
        self.failure_message = Some(message.into());
        self
    }
}
impl Check for PingCheck {
    fn default_name(&self) -> &'static str {
        "Ping"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        for _ in 0..self.retry_times.max(1) {
            if self
                .client
                .request(self.method.clone(), &self.url)
                .headers(self.headers.clone())
                .timeout(self.timeout)
                .send()
                .is_ok_and(|response| response.status().is_success())
            {
                return Ok(CheckResult::make().short_summary("Reachable"));
            }
        }
        Ok(CheckResult::make()
            .failed(
                self.failure_message
                    .as_deref()
                    .unwrap_or("Pinging the service failed"),
            )
            .short_summary("Unreachable"))
    }
}

pub struct MeilisearchCheck {
    pub url: String,
    pub token: Option<String>,
    pub timeout: Duration,
    pub client: reqwest::blocking::Client,
}
impl Default for MeilisearchCheck {
    fn default() -> Self {
        Self {
            url: "http://127.0.0.1:7700/health".into(),
            token: None,
            timeout: Duration::from_secs(1),
            client: reqwest::blocking::Client::new(),
        }
    }
}
impl MeilisearchCheck {
    pub fn new() -> Self {
        Self::default()
    }
}
impl Check for MeilisearchCheck {
    fn default_name(&self) -> &'static str {
        "Meilisearch"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let mut request = self.client.get(&self.url).timeout(self.timeout);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let response = match request.send() {
            Ok(response) => response,
            Err(_) => {
                return Ok(CheckResult::make()
                    .failed("Could not reach Meilisearch")
                    .short_summary("Unreachable"));
            }
        };
        if !response.status().is_success() {
            return Ok(CheckResult::make().failed("Meilisearch returned an HTTP error"));
        }
        let body: Value = response.json()?;
        let status = body["status"].as_str().unwrap_or("missing status");
        let result = CheckResult::make().short_summary(status);
        Ok(if matches!(status, "available" | "running") {
            result
        } else {
            result.failed(format!("Meilisearch returned {status}"))
        })
    }
}

pub trait RedisDiagnostics: Send + Sync {
    fn ping(&self, connection: &str) -> Result<bool>;
    fn used_memory_bytes(&self, connection: &str) -> Result<u64>;
}
pub struct RedisCheck {
    pub probe: Arc<dyn RedisDiagnostics>,
    pub connection_name: String,
}
impl RedisCheck {
    pub fn new(probe: Arc<dyn RedisDiagnostics>) -> Self {
        Self {
            probe,
            connection_name: "default".into(),
        }
    }
}
impl Check for RedisCheck {
    fn default_name(&self) -> &'static str {
        "Redis"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let result = CheckResult::make().meta(json!({"connection_name":self.connection_name}));
        Ok(if self.probe.ping(&self.connection_name).unwrap_or(false) {
            result
        } else {
            result.failed("Could not connect to Redis")
        })
    }
}
pub struct RedisMemoryUsageCheck {
    pub probe: Arc<dyn RedisDiagnostics>,
    pub connection_name: String,
    pub warn_when_above_mb: Option<f64>,
    pub fail_when_above_mb: f64,
}
impl RedisMemoryUsageCheck {
    pub fn new(probe: Arc<dyn RedisDiagnostics>) -> Self {
        Self {
            probe,
            connection_name: "default".into(),
            warn_when_above_mb: None,
            fail_when_above_mb: 500.0,
        }
    }
}
impl Check for RedisMemoryUsageCheck {
    fn default_name(&self) -> &'static str {
        "RedisMemoryUsage"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let mb = (self.probe.used_memory_bytes(&self.connection_name)? as f64 / 1024.0 / 1024.0
            * 100.0)
            .round()
            / 100.0;
        let result = CheckResult::make()
            .meta(json!({"memory_usage":mb,"connection_name":self.connection_name}))
            .short_summary(format!("{mb} MB used"));
        Ok(if mb >= self.fail_when_above_mb {
            result.failed(format!("Redis memory usage is {mb} MB"))
        } else if self.warn_when_above_mb.is_some_and(|w| mb >= w) {
            result.warning(format!("Redis memory usage is {mb} MB"))
        } else {
            result
        })
    }
}

pub const SCHEDULE_HEARTBEAT: &str = "health:checks:schedule:latestHeartbeatAt";
pub const QUEUE_HEARTBEAT: &str = "health:checks:queue:latestHeartbeatAt";

pub struct ScheduleCheck {
    pub cache_key: String,
    pub heartbeat_max_age: Duration,
    pub heartbeat_url: Option<String>,
    pub ping_timeout: Duration,
    pub ping_retry_times: u32,
}
impl Default for ScheduleCheck {
    fn default() -> Self {
        Self {
            cache_key: SCHEDULE_HEARTBEAT.into(),
            heartbeat_max_age: Duration::from_secs(60),
            heartbeat_url: None,
            ping_timeout: Duration::from_secs(3),
            ping_retry_times: 1,
        }
    }
}
impl ScheduleCheck {
    pub fn new() -> Self {
        Self::default()
    }
}
impl Check for ScheduleCheck {
    fn default_name(&self) -> &'static str {
        "Schedule"
    }
    fn schedule_heartbeat_keys(&self) -> Vec<String> {
        vec![self.cache_key.clone()]
    }
    fn run(&self, ctx: &Context<'_>) -> Result<CheckResult> {
        let last = ctx.cache.get(&self.cache_key)?.and_then(|v| v.as_u64());
        if last.is_none_or(|last| ctx.now().saturating_sub(last) > self.heartbeat_max_age.as_secs())
        {
            return Ok(CheckResult::make().failed("The schedule did not run recently"));
        }
        let mut result = CheckResult::make();
        if let Some(url) = &self.heartbeat_url {
            result = result.meta(json!({"heartbeat_delivered":ping_heartbeat(url, self.ping_timeout, self.ping_retry_times)}));
        }
        Ok(result)
    }
}

pub struct QueueCheck {
    pub queues: Vec<String>,
    pub cache_key: String,
    pub maximum_age: Duration,
}
impl Default for QueueCheck {
    fn default() -> Self {
        Self {
            queues: vec!["default".into()],
            cache_key: QUEUE_HEARTBEAT.into(),
            maximum_age: Duration::from_secs(300),
        }
    }
}
impl QueueCheck {
    pub fn new() -> Self {
        Self::default()
    }
}
impl Check for QueueCheck {
    fn default_name(&self) -> &'static str {
        "Queue"
    }
    fn queue_heartbeat_keys(&self) -> Vec<(String, String)> {
        self.queues
            .iter()
            .map(|q| (q.clone(), format!("{}.{q}", self.cache_key)))
            .collect()
    }
    fn run(&self, ctx: &Context<'_>) -> Result<CheckResult> {
        let mut failed = vec![];
        for queue in &self.queues {
            let last = ctx
                .cache
                .get(&format!("{}.{queue}", self.cache_key))?
                .and_then(|v| v.as_u64());
            if last.is_none_or(|last| ctx.now().saturating_sub(last) > self.maximum_age.as_secs()) {
                failed.push(queue);
            }
        }
        Ok(if failed.is_empty() {
            CheckResult::make()
        } else {
            CheckResult::make()
                .failed("Queue jobs are not running recently")
                .meta(json!({"queues":failed}))
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupervisorStatus {
    Running,
    Paused,
    Stopped,
}
pub trait Supervisor: Send + Sync {
    fn status(&self) -> Result<SupervisorStatus>;
}
pub struct HorizonCheck {
    pub supervisor: Arc<dyn Supervisor>,
    pub heartbeat_url: Option<String>,
    pub ping_timeout: Duration,
    pub ping_retry_times: u32,
}
impl HorizonCheck {
    pub fn new(supervisor: Arc<dyn Supervisor>) -> Self {
        Self {
            supervisor,
            heartbeat_url: None,
            ping_timeout: Duration::from_secs(3),
            ping_retry_times: 1,
        }
    }
}
impl Check for HorizonCheck {
    fn default_name(&self) -> &'static str {
        "Horizon"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        Ok(match self.supervisor.status()? {
            SupervisorStatus::Stopped => CheckResult::make()
                .failed("Horizon is not running")
                .short_summary("Not running"),
            SupervisorStatus::Paused => CheckResult::make()
                .warning("Horizon is paused")
                .short_summary("Paused"),
            SupervisorStatus::Running => {
                let mut result = CheckResult::make().short_summary("Running");
                if let Some(url) = &self.heartbeat_url {
                    result = result.meta(json!({"heartbeat_delivered":ping_heartbeat(url, self.ping_timeout, self.ping_retry_times)}));
                }
                result
            }
        })
    }
}

fn ping_heartbeat(url: &str, timeout: Duration, attempts: u32) -> bool {
    if timeout.is_zero() {
        return false;
    }
    let client = reqwest::blocking::Client::new();
    (0..attempts.max(1)).any(|_| {
        client
            .get(url)
            .timeout(timeout)
            .send()
            .is_ok_and(|r| r.status().is_success())
    })
}

/// Implement with the application's authenticated broadcasting client, not an unauthenticated ping.
pub trait Broadcaster: Send + Sync {
    fn channels(&self, connection: &str, timeout: Duration) -> Result<Value>;
}
pub struct ReverbCheck {
    pub broadcaster: Arc<dyn Broadcaster>,
    pub connection_name: String,
    pub timeout: Duration,
}
impl ReverbCheck {
    pub fn new(broadcaster: Arc<dyn Broadcaster>) -> Self {
        Self {
            broadcaster,
            connection_name: "reverb".into(),
            timeout: Duration::from_secs(1),
        }
    }
}
impl Check for ReverbCheck {
    fn default_name(&self) -> &'static str {
        "Reverb"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        if self.timeout < Duration::from_secs(1) {
            return Err(Error::Invalid(
                "Reverb timeout must be at least one second".into(),
            ));
        }
        let result = CheckResult::make().meta(json!({"connection_name":self.connection_name}));
        Ok(
            match self
                .broadcaster
                .channels(&self.connection_name, self.timeout)
            {
                Ok(body) if body["channels"].is_object() || body["channels"].is_array() => {
                    result.short_summary("Connected")
                }
                Ok(_) => result
                    .failed("Reverb did not return a channel listing")
                    .short_summary("Unexpected response"),
                Err(_) => result
                    .failed("Could not query Reverb channels")
                    .short_summary("Unreachable"),
            },
        )
    }
}

pub struct FlareErrorOccurrenceCountCheck {
    pub project_id: u64,
    pub api_token: String,
    pub period: Duration,
    pub warning_threshold: u64,
    pub error_threshold: u64,
    pub base_url: String,
    pub client: reqwest::blocking::Client,
}
impl FlareErrorOccurrenceCountCheck {
    pub fn new(project_id: u64, api_token: impl Into<String>) -> Self {
        Self {
            project_id,
            api_token: api_token.into(),
            period: Duration::from_secs(3600),
            warning_threshold: 500,
            error_threshold: 1000,
            base_url: "https://flareapp.io/api".into(),
            client: reqwest::blocking::Client::new(),
        }
    }
}
impl Check for FlareErrorOccurrenceCountCheck {
    fn default_name(&self) -> &'static str {
        "FlareErrorOccurrenceCount"
    }
    fn run(&self, ctx: &Context<'_>) -> Result<CheckResult> {
        let date = |seconds: u64| -> Result<String> {
            Ok(jiff::Timestamp::from_second(
                i64::try_from(seconds).map_err(|e| Error::Invalid(e.to_string()))?,
            )
            .map_err(|e| Error::Invalid(e.to_string()))?
            .to_zoned(jiff::tz::TimeZone::UTC)
            .strftime("%Y-%m-%d %H:%M:%S")
            .to_string())
        };
        let body: Value = self
            .client
            .get(format!(
                "{}/projects/{}/error-occurrence-count",
                self.base_url, self.project_id
            ))
            .timeout(Duration::from_secs(10))
            .query(&[
                (
                    "start_date",
                    date(ctx.now().saturating_sub(self.period.as_secs()))?,
                ),
                ("end_date", date(ctx.now())?),
                ("api_token", self.api_token.clone()),
            ])
            .send()?
            .error_for_status()?
            .json()?;
        let count = body["count"]
            .as_u64()
            .ok_or_else(|| Error::Invalid("Flare response lacks count".into()))?;
        let summary = format!(
            "{count} errors in past {} minutes",
            self.period.as_secs() / 60
        );
        let result = CheckResult::make()
            .meta(json!({"count":count}))
            .short_summary(&summary);
        Ok(if count > self.error_threshold {
            result.failed(summary)
        } else if count > self.warning_threshold {
            result.warning(summary)
        } else {
            result
        })
    }
}

pub struct UsedDiskSpaceCheck {
    pub filesystem_name: PathBuf,
    pub warning_threshold: u8,
    pub error_threshold: u8,
}
impl Default for UsedDiskSpaceCheck {
    fn default() -> Self {
        Self {
            filesystem_name: ".".into(),
            warning_threshold: 70,
            error_threshold: 90,
        }
    }
}
impl UsedDiskSpaceCheck {
    pub fn new() -> Self {
        Self::default()
    }
}
impl Check for UsedDiskSpaceCheck {
    fn default_name(&self) -> &'static str {
        "UsedDiskSpace"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let total = fs2::total_space(&self.filesystem_name)?;
        let free = fs2::available_space(&self.filesystem_name)?;
        if total == 0 {
            return Err(Error::Invalid("filesystem reports zero capacity".into()));
        }
        let percentage = ((total.saturating_sub(free)) as f64 / total as f64 * 100.0).ceil() as u8;
        let result = CheckResult::make()
            .meta(json!({"disk_space_used_percentage":percentage}))
            .short_summary(format!("{percentage}%"));
        Ok(if percentage > self.error_threshold {
            result.failed(format!("The disk is almost full ({percentage}% used)"))
        } else if percentage > self.warning_threshold {
            result.warning(format!("The disk is almost full ({percentage}% used)"))
        } else {
            result
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFile {
    pub path: String,
    pub size: u64,
    pub modified_at: u64,
}
pub trait BackupSource: Send + Sync {
    fn files(&self) -> Result<Vec<BackupFile>>;
}

pub struct GlobBackups {
    pub pattern: String,
    /// strftime format, e.g. `%Y-%m-%d_%H-%M-%S`, rather than PHP's format tokens.
    pub modified_format: Option<String>,
    pub timezone: String,
}

impl GlobBackups {
    pub fn new(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            modified_format: None,
            timezone: "UTC".into(),
        }
    }
}

impl BackupSource for GlobBackups {
    fn files(&self) -> Result<Vec<BackupFile>> {
        let timezone =
            jiff::tz::TimeZone::get(&self.timezone).map_err(|e| Error::Invalid(e.to_string()))?;
        let mut files = vec![];
        for entry in glob::glob(&self.pattern).map_err(|e| Error::Invalid(e.to_string()))? {
            let path = entry.map_err(|e| Error::Invalid(e.to_string()))?;
            let metadata = path.metadata()?;
            if !metadata.is_file() {
                continue;
            }
            let modified_at = if let Some(format) = &self.modified_format {
                let filename = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .and_then(|s| s.split('.').next())
                    .ok_or_else(|| Error::Invalid("backup filename is not UTF-8".into()))?;
                let date = jiff::civil::DateTime::strptime(format, filename)
                    .and_then(|date| date.to_zoned(timezone.clone()))
                    .map_err(|_| {
                        Error::Invalid("backup filename does not match timestamp format".into())
                    })?;
                u64::try_from(date.timestamp().as_second())
                    .map_err(|e| Error::Invalid(e.to_string()))?
            } else {
                metadata
                    .modified()?
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|e| Error::Invalid(e.to_string()))?
                    .as_secs()
            };
            files.push(BackupFile {
                path: path.display().to_string(),
                size: metadata.len(),
                modified_at,
            });
        }
        Ok(files)
    }
}

pub struct DirectoryBackups(pub PathBuf);
impl BackupSource for DirectoryBackups {
    fn files(&self) -> Result<Vec<BackupFile>> {
        let mut files = vec![];
        for entry in std::fs::read_dir(&self.0)? {
            let entry = entry?;
            let meta = entry.metadata()?;
            if meta.is_file() {
                files.push(BackupFile {
                    path: entry.path().display().to_string(),
                    size: meta.len(),
                    modified_at: meta
                        .modified()?
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_err(|e| Error::Invalid(e.to_string()))?
                        .as_secs(),
                });
            }
        }
        Ok(files)
    }
}
pub struct BackupsCheck {
    pub source: Arc<dyn BackupSource>,
    pub minimum_size_mb: u64,
    pub minimum_number: Option<usize>,
    pub maximum_number: Option<usize>,
    pub youngest_newer_than: Option<u64>,
    pub oldest_older_than: Option<u64>,
    pub only_check_size_on_first_and_last: bool,
}
impl BackupsCheck {
    pub fn new(source: Arc<dyn BackupSource>) -> Self {
        Self {
            source,
            minimum_size_mb: 0,
            minimum_number: None,
            maximum_number: None,
            youngest_newer_than: None,
            oldest_older_than: None,
            only_check_size_on_first_and_last: false,
        }
    }
}
impl Check for BackupsCheck {
    fn default_name(&self) -> &'static str {
        "Backups"
    }
    fn run(&self, _: &Context<'_>) -> Result<CheckResult> {
        let mut files = self.source.files()?;
        files.sort_by_key(|f| f.modified_at);
        let count = files.len();
        let result=CheckResult::make().meta(json!({"backup_count":count,"minimum_size":format!("{}MB",self.minimum_size_mb),"youngest_backup":files.last().map(|f|f.modified_at),"oldest_backup":files.first().map(|f|f.modified_at)}));
        let failure = if files.is_empty() {
            Some("No backups found")
        } else if self.minimum_number.is_some_and(|min| count < min) {
            Some("Not enough backups found")
        } else if self.maximum_number.is_some_and(|max| count > max) {
            Some("Too many backups found")
        } else if self
            .youngest_newer_than
            .is_some_and(|t| files.last().is_none_or(|f| f.modified_at <= t))
        {
            Some("The youngest backup was too old")
        } else if self
            .oldest_older_than
            .is_some_and(|t| files.first().is_none_or(|f| f.modified_at >= t))
        {
            Some("The oldest backup was too young")
        } else {
            let enough =
                |file: &&BackupFile| file.size >= self.minimum_size_mb.saturating_mul(1024 * 1024);
            let eligible: Vec<_> = if self.only_check_size_on_first_and_last {
                files.first().into_iter().chain(files.last()).collect()
            } else {
                files.iter().collect()
            };
            if eligible.iter().any(enough) {
                None
            } else {
                Some("Backups are not large enough")
            }
        };
        Ok(if let Some(failure) = failure {
            result.failed(failure)
        } else {
            result
        })
    }
}
