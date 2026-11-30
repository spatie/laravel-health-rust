//! Optional network clients. All operations are blocking; call from a blocking worker in async hosts.
use crate::{
    Error, Result,
    checks::{Broadcaster, DatabaseDiagnostics, RedisDiagnostics},
    integration::Clock,
    notifications::Mailer,
};
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use std::{collections::BTreeMap, sync::Arc, time::Duration};

pub struct RedisClient {
    pub connections: BTreeMap<String, redis::Client>,
    pub timeout: Duration,
}
impl RedisClient {
    pub fn new(connections: impl IntoIterator<Item = (String, String)>) -> Result<Self> {
        let mut clients = BTreeMap::new();
        for (name, url) in connections {
            clients.insert(
                name,
                redis::Client::open(url)
                    .map_err(|_| Error::Invalid("invalid Redis connection URL".into()))?,
            );
        }
        Ok(Self {
            connections: clients,
            timeout: Duration::from_secs(1),
        })
    }
    fn connection(&self, name: &str) -> Result<redis::Connection> {
        let client = self
            .connections
            .get(name)
            .ok_or_else(|| Error::Invalid(format!("Redis connection {name} not registered")))?;
        let connection = client
            .get_connection_with_timeout(self.timeout)
            .map_err(|_| Error::Delivery("Redis connection failed".into()))?;
        connection
            .set_read_timeout(Some(self.timeout))
            .map_err(|e| Error::Delivery(e.to_string()))?;
        connection
            .set_write_timeout(Some(self.timeout))
            .map_err(|e| Error::Delivery(e.to_string()))?;
        Ok(connection)
    }
}
impl RedisDiagnostics for RedisClient {
    fn ping(&self, connection: &str) -> Result<bool> {
        let value: String = redis::cmd("PING")
            .query(&mut self.connection(connection)?)
            .map_err(|_| Error::Delivery("Redis PING failed".into()))?;
        Ok(value == "PONG")
    }
    fn used_memory_bytes(&self, connection: &str) -> Result<u64> {
        let info: String = redis::cmd("INFO")
            .arg("memory")
            .query(&mut self.connection(connection)?)
            .map_err(|_| Error::Delivery("Redis INFO failed".into()))?;
        info.lines()
            .find_map(|line| line.strip_prefix("used_memory:"))
            .and_then(|value| value.parse().ok())
            .ok_or_else(|| Error::Invalid("Redis INFO lacks used_memory".into()))
    }
}

pub struct SmtpMailer(pub lettre::SmtpTransport);
impl Mailer for SmtpMailer {
    fn send(&self, from: &str, to: &[String], subject: &str, text: &str) -> Result<()> {
        use lettre::Transport;
        let mut message = lettre::Message::builder()
            .from(
                from.parse()
                    .map_err(|_| Error::Invalid("invalid sender address".into()))?,
            )
            .subject(subject);
        if to.is_empty() {
            return Err(Error::Invalid("no notification recipients".into()));
        }
        for recipient in to {
            message = message.to(recipient
                .parse()
                .map_err(|_| Error::Invalid("invalid recipient address".into()))?);
        }
        let message = message
            .body(text.to_owned())
            .map_err(|e| Error::Delivery(e.to_string()))?;
        self.0
            .send(&message)
            .map_err(|_| Error::Delivery("SMTP delivery failed".into()))?;
        Ok(())
    }
}

pub struct ReverbConnection {
    pub origin: String,
    pub app_id: String,
    pub key: String,
    pub secret: String,
}
pub struct ReverbClient {
    pub connections: BTreeMap<String, ReverbConnection>,
    pub clock: Arc<dyn Clock>,
    pub client: reqwest::blocking::Client,
}
impl Broadcaster for ReverbClient {
    fn channels(&self, connection: &str, timeout: Duration) -> Result<Value> {
        let config = self
            .connections
            .get(connection)
            .ok_or_else(|| Error::Invalid("broadcast connection not registered".into()))?;
        if config.app_id.is_empty()
            || !config
                .app_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            || config.key.is_empty()
            || config.secret.is_empty()
        {
            return Err(Error::Invalid(
                "broadcast credentials are not configured".into(),
            ));
        }
        let path = format!("/apps/{}/channels", config.app_id);
        let mut url =
            reqwest::Url::parse(&config.origin).map_err(|e| Error::Invalid(e.to_string()))?;
        url.set_path(&path);
        url.set_query(None);
        url.query_pairs_mut()
            .append_pair("auth_key", &config.key)
            .append_pair("auth_timestamp", &self.clock.now().as_secs().to_string())
            .append_pair("auth_version", "1.0");
        let canonical = format!("GET\n{path}\n{}", url.query().expect("query set"));
        let mut mac = Hmac::<Sha256>::new_from_slice(config.secret.as_bytes())
            .expect("HMAC accepts all key lengths");
        mac.update(canonical.as_bytes());
        let signature = mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        url.query_pairs_mut()
            .append_pair("auth_signature", &signature);
        Ok(self
            .client
            .get(url)
            .timeout(timeout)
            .send()?
            .error_for_status()?
            .json()?)
    }
}

#[derive(Clone, Copy)]
pub enum SqlDriver {
    MySql,
    Postgres,
}

enum SqlPool {
    MySql(mysql::Pool),
    Postgres(sqlx_core::pool::Pool<sqlx_postgres::Postgres>),
}

pub struct SqlDiagnostics {
    runtime: tokio::runtime::Runtime,
    pools: BTreeMap<String, (SqlDriver, SqlPool)>,
    pub timeout: Duration,
}

impl SqlDiagnostics {
    pub fn connect(connections: impl IntoIterator<Item = (String, String)>) -> Result<Self> {
        let runtime = tokio::runtime::Runtime::new()?;
        let mut pools = BTreeMap::new();
        for (name, url) in connections {
            let driver = if url.starts_with("postgres:") || url.starts_with("postgresql:") {
                SqlDriver::Postgres
            } else if url.starts_with("mysql:") {
                SqlDriver::MySql
            } else {
                return Err(Error::Invalid(
                    "supported SQL drivers are mysql and postgres".into(),
                ));
            };
            let pool = match driver {
                SqlDriver::MySql => {
                    let options = mysql::Opts::from_url(&url)
                        .map_err(|_| Error::Invalid("invalid MySQL URL".into()))?;
                    let options = mysql::OptsBuilder::from_opts(options)
                        .tcp_connect_timeout(Some(Duration::from_secs(5)))
                        .read_timeout(Some(Duration::from_secs(5)))
                        .write_timeout(Some(Duration::from_secs(5)));
                    mysql::Pool::new(options)
                        .map(SqlPool::MySql)
                        .map_err(|_| Error::Delivery(format!("SQL connection {name} failed")))?
                }
                SqlDriver::Postgres => runtime
                    .block_on(async {
                        sqlx_core::pool::PoolOptions::<sqlx_postgres::Postgres>::new()
                            .max_connections(5)
                            .acquire_timeout(Duration::from_secs(5))
                            .connect(&url)
                            .await
                            .map(SqlPool::Postgres)
                    })
                    .map_err(|_| Error::Delivery(format!("SQL connection {name} failed")))?,
            };
            pools.insert(name, (driver, pool));
        }
        Ok(Self {
            runtime,
            pools,
            timeout: Duration::from_secs(5),
        })
    }
    fn pool(&self, name: &str) -> Result<&(SqlDriver, SqlPool)> {
        self.pools
            .get(name)
            .ok_or_else(|| Error::Invalid(format!("SQL connection {name} not registered")))
    }
    fn scalar(&self, name: &str, sql: &str, parameter: Option<&str>) -> Result<f64> {
        let (_, pool) = self.pool(name)?;
        match pool {
            SqlPool::MySql(pool) => {
                use mysql::prelude::Queryable;
                let mut connection = pool
                    .try_get_conn(self.timeout)
                    .map_err(|_| Error::Delivery("MySQL pool unavailable".into()))?;
                let parameters: Vec<_> = parameter.into_iter().map(mysql::Value::from).collect();
                connection
                    .exec_first::<f64, _, _>(sql, parameters)
                    .map_err(|_| Error::Delivery("MySQL diagnostics query failed".into()))?
                    .ok_or_else(|| Error::Invalid("MySQL diagnostics returned no row".into()))
            }
            SqlPool::Postgres(pool) => self.runtime.block_on(async {
                let mut query =
                    sqlx_core::query_scalar::query_scalar::<sqlx_postgres::Postgres, f64>(sql);
                if let Some(parameter) = parameter {
                    query = query.bind(parameter);
                }
                tokio::time::timeout(self.timeout, query.fetch_one(pool))
                    .await
                    .map_err(|_| Error::Delivery("SQL diagnostics timed out".into()))?
                    .map_err(|_| Error::Delivery("SQL diagnostics query failed".into()))
            }),
        }
    }
}

impl DatabaseDiagnostics for SqlDiagnostics {
    fn ping(&self, connection: &str) -> Result<()> {
        let sql = match self.pool(connection)?.0 {
            SqlDriver::MySql => "SELECT CAST(1 AS DOUBLE)",
            SqlDriver::Postgres => "SELECT CAST(1 AS DOUBLE PRECISION)",
        };
        self.scalar(connection, sql, None)?;
        Ok(())
    }
    fn database_size_mb(&self, connection: &str) -> Result<f64> {
        let sql = match self.pool(connection)?.0 {
            SqlDriver::Postgres => {
                "SELECT CAST(pg_database_size(current_database()) / 1024 / 1024 AS DOUBLE PRECISION)"
            }
            SqlDriver::MySql => {
                "SELECT CAST(COALESCE(ROUND(SUM(data_length + index_length) / 1024 / 1024), 0) AS DOUBLE) FROM information_schema.tables WHERE table_schema = DATABASE()"
            }
        };
        self.scalar(connection, sql, None)
    }
    fn table_size_mb(&self, connection: &str, table: &str) -> Result<f64> {
        let sql = match self.pool(connection)?.0 {
            SqlDriver::Postgres => {
                "SELECT CAST(pg_total_relation_size($1) AS DOUBLE PRECISION) / 1024 / 1024"
            }
            SqlDriver::MySql => {
                "SELECT CAST(data_length + index_length AS DOUBLE) / 1024 / 1024 FROM information_schema.tables WHERE table_schema = DATABASE() AND table_name = ?"
            }
        };
        self.scalar(connection, sql, Some(table))
    }
    fn connection_count(&self, connection: &str) -> Result<u64> {
        let sql = match self.pool(connection)?.0 {
            SqlDriver::Postgres => {
                "SELECT CAST(COUNT(*) AS DOUBLE PRECISION) FROM pg_stat_activity"
            }
            SqlDriver::MySql => {
                "SELECT CAST(COUNT(*) AS DOUBLE) FROM information_schema.PROCESSLIST"
            }
        };
        Ok(self.scalar(connection, sql, None)? as u64)
    }
}
