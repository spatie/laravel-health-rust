use crate::{Result, Snapshot, integration::Cache};
use laravel::{db::AnyConnection, storage::Disk};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

pub trait ResultStore: Send {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()>;
    fn latest(&self) -> Result<Option<Snapshot>>;
}

#[derive(Default)]
pub struct InMemoryStore(Option<Snapshot>);
impl ResultStore for InMemoryStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        self.0 = Some(snapshot.clone());
        Ok(())
    }
    fn latest(&self) -> Result<Option<Snapshot>> {
        Ok(self.0.clone())
    }
}

pub struct CacheStore {
    pub cache: Arc<Cache>,
    pub key: String,
    pub ttl: Duration,
}
impl ResultStore for CacheStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        self.cache
            .put(&self.key, serde_json::to_value(snapshot)?, self.ttl)
    }
    fn latest(&self) -> Result<Option<Snapshot>> {
        self.cache
            .get(&self.key)?
            .map(serde_json::from_value)
            .transpose()
            .map_err(Into::into)
    }
}

pub struct DiskStore {
    pub disk: Disk,
    pub path: String,
    pub runtime: tokio::runtime::Handle,
}
impl ResultStore for DiskStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        self.runtime
            .block_on(self.disk.put(&self.path, serde_json::to_vec(snapshot)?))?;
        Ok(())
    }
    fn latest(&self) -> Result<Option<Snapshot>> {
        self.runtime.block_on(async {
            if !self.disk.exists(&self.path).await? {
                return Ok(None);
            }
            Ok(Some(serde_json::from_slice(
                &self.disk.get(&self.path).await?,
            )?))
        })
    }
}

pub struct JsonFileStore(pub PathBuf);
impl ResultStore for JsonFileStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        let parent = self
            .0
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        file.write_all(&serde_json::to_vec(snapshot)?)?;
        file.as_file().sync_all()?;
        file.persist(&self.0).map_err(|error| error.error)?;
        Ok(())
    }
    fn latest(&self) -> Result<Option<Snapshot>> {
        match fs::read(&self.0) {
            Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

/// SQLite history on the application's real Laravel connection.
pub struct DatabaseStore {
    database: AnyConnection,
    runtime: tokio::runtime::Handle,
    pub keep_history: Duration,
}
impl DatabaseStore {
    pub fn new(database: AnyConnection, keep_history: Duration) -> Result<Self> {
        if database.driver() != laravel::db::Driver::Sqlite {
            return Err(crate::Error::Invalid(
                "DatabaseStore currently requires SQLite".into(),
            ));
        }
        let runtime = tokio::runtime::Handle::current();
        runtime.block_on(database.query("CREATE TABLE IF NOT EXISTS health_history (id INTEGER PRIMARY KEY AUTOINCREMENT, finished_at BIGINT NOT NULL, snapshot TEXT NOT NULL)").statement())?;
        Ok(Self {
            database,
            runtime,
            keep_history,
        })
    }

    /// Oldest first; inclusive time bounds, with pagination performed in SQLite.
    pub fn history(
        &self,
        from: u64,
        until: u64,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<Snapshot>> {
        let rows = self.runtime.block_on(self.database.query("SELECT snapshot FROM health_history WHERE finished_at >= ? AND finished_at <= ? ORDER BY finished_at, id LIMIT ? OFFSET ?")
            .bind(from as i64).bind(until as i64).bind(limit as i64).bind(offset as i64).select())?;
        rows.into_iter()
            .map(|row| Ok(serde_json::from_str(&row.try_get::<String>("snapshot")?)?))
            .collect()
    }
}
impl ResultStore for DatabaseStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        let cutoff = snapshot
            .finished_at
            .saturating_sub(self.keep_history.as_secs());
        self.runtime.block_on(async {
            let mut transaction = self.database.begin().await?;
            transaction
                .query("INSERT INTO health_history (finished_at, snapshot) VALUES (?, ?)")
                .bind(snapshot.finished_at as i64)
                .bind(serde_json::to_string(snapshot)?)
                .statement()
                .await?;
            transaction
                .query("DELETE FROM health_history WHERE finished_at < ?")
                .bind(cutoff as i64)
                .statement()
                .await?;
            transaction.commit().await?;
            Ok(())
        })
    }
    fn latest(&self) -> Result<Option<Snapshot>> {
        self.runtime.block_on(async {
            self.database.query("SELECT snapshot FROM health_history ORDER BY finished_at DESC, id DESC LIMIT 1").select_one().await?
                .map(|row| Ok(serde_json::from_str(&row.try_get::<String>("snapshot")?)?)).transpose()
        })
    }
}
