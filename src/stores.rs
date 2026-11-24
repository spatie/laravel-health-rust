use crate::{Result, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spatie_laravel_contracts::{Cache, Clock, Disk, database::*};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

pub trait ResultStore {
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
    pub cache: Arc<dyn Cache>,
    pub key: String,
    pub ttl: Duration,
}

impl ResultStore for CacheStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        self.cache
            .put(&self.key, serde_json::to_value(snapshot)?, self.ttl)?;
        Ok(())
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
    pub disk: Box<dyn Disk>,
    pub path: String,
}

impl ResultStore for DiskStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        self.disk.put(&self.path, &serde_json::to_vec(snapshot)?)?;
        Ok(())
    }
    fn latest(&self) -> Result<Option<Snapshot>> {
        match self.disk.get(&self.path) {
            Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            Err(spatie_laravel_contracts::Error::NotFound(_)) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

pub struct JsonFileStore(pub PathBuf);

impl ResultStore for JsonFileStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        atomic_write(&self.0, &serde_json::to_vec(snapshot)?)
    }
    fn latest(&self) -> Result<Option<Snapshot>> {
        match fs::read(&self.0) {
            Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

pub struct HistoryMigration;

impl Migration for HistoryMigration {
    fn name(&self) -> &'static str {
        "health_history_v1"
    }
    fn up(&self, db: &mut dyn Database) -> spatie_laravel_contracts::Result<()> {
        db.create_table(&Table {
            name: "health_history".into(),
            columns: vec![
                Column {
                    name: "finished_at".into(),
                    kind: ColumnType::Integer,
                    nullable: false,
                },
                Column {
                    name: "snapshot".into(),
                    kind: ColumnType::Json,
                    nullable: false,
                },
            ],
            unique: vec![],
        })
    }
}

pub struct DatabaseStore {
    database: Box<dyn Database>,
    pub keep_history: Duration,
}

impl DatabaseStore {
    pub fn new(mut database: Box<dyn Database>, keep_history: Duration) -> Result<Self> {
        database.migrate(&[&HistoryMigration])?;
        Ok(Self {
            database,
            keep_history,
        })
    }

    /// Oldest first, inclusive timestamp bounds. Pagination is over matching runs.
    pub fn history(
        &self,
        from: u64,
        until: u64,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<Snapshot>> {
        self.database
            .query("health_history", &Query::default())?
            .into_iter()
            .map(|row| Ok(serde_json::from_value::<Snapshot>(row["snapshot"].clone())?))
            .collect::<Result<Vec<_>>>()
            .map(|rows| {
                rows.into_iter()
                    .filter(|s| s.finished_at >= from && s.finished_at <= until)
                    .skip(offset)
                    .take(limit)
                    .collect()
            })
    }
}

impl ResultStore for DatabaseStore {
    fn save(&mut self, snapshot: &Snapshot) -> Result<()> {
        let attributes = json!({"finished_at": snapshot.finished_at, "snapshot": snapshot});
        let cutoff = snapshot
            .finished_at
            .saturating_sub(self.keep_history.as_secs());
        self.database.transaction(&mut |db| {
            db.insert("health_history", attributes.as_object().expect("object"))?;
            for row in db.query("health_history", &Query::default())? {
                if row["finished_at"]
                    .as_u64()
                    .is_some_and(|time| time < cutoff)
                {
                    db.delete("health_history", row["id"].as_i64().expect("database id"))?;
                }
            }
            Ok(())
        })?;
        Ok(())
    }

    fn latest(&self) -> Result<Option<Snapshot>> {
        self.database
            .query("health_history", &Query::default())?
            .last()
            .map(|row| serde_json::from_value(row["snapshot"].clone()).map_err(Into::into))
            .transpose()
    }
}

/// Durable CLI state. A single-file lock serializes read/modify/write operations.
/// Use a shared application cache for multi-host workers.
pub struct FileCache {
    path: PathBuf,
    clock: Arc<dyn Clock>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    expires_at: u64,
    value: Value,
}

impl FileCache {
    pub fn new(path: impl Into<PathBuf>, clock: Arc<dyn Clock>) -> Self {
        Self {
            path: path.into(),
            clock,
        }
    }

    fn access<T>(
        &self,
        work: impl FnOnce(&mut std::collections::BTreeMap<String, Entry>) -> T,
    ) -> spatie_laravel_contracts::Result<T> {
        use spatie_laravel_contracts::Error;
        let operate = || -> Result<T> {
            let parent = self
                .path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            fs::create_dir_all(parent)?;
            let mut lock_path = self.path.as_os_str().to_os_string();
            lock_path.push(".lock");
            let lock = fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(lock_path)?;
            fs2::FileExt::lock_exclusive(&lock)?;
            let mut entries: std::collections::BTreeMap<String, Entry> = match fs::read(&self.path)
            {
                Ok(bytes) => serde_json::from_slice(&bytes)?,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Default::default(),
                Err(e) => return Err(e.into()),
            };
            entries.retain(|_, entry| entry.expires_at > self.clock.now().as_secs());
            let result = work(&mut entries);
            atomic_write(&self.path, &serde_json::to_vec(&entries)?)?;
            Ok(result)
        };
        operate().map_err(|error| Error::Backend(error.to_string()))
    }
}

impl Cache for FileCache {
    fn get(&self, key: &str) -> spatie_laravel_contracts::Result<Option<Value>> {
        self.access(|entries| entries.get(key).map(|entry| entry.value.clone()))
    }
    fn put(&self, key: &str, value: Value, ttl: Duration) -> spatie_laravel_contracts::Result<()> {
        let expires_at = self.clock.now().as_secs().saturating_add(ttl.as_secs());
        self.access(|entries| {
            entries.insert(key.into(), Entry { expires_at, value });
        })
    }
    fn add(
        &self,
        key: &str,
        value: Value,
        ttl: Duration,
    ) -> spatie_laravel_contracts::Result<bool> {
        let expires_at = self.clock.now().as_secs().saturating_add(ttl.as_secs());
        self.access(|entries| {
            if entries.contains_key(key) {
                return false;
            }
            entries.insert(key.into(), Entry { expires_at, value });
            true
        })
    }
    fn forget(&self, key: &str) -> spatie_laravel_contracts::Result<()> {
        self.access(|entries| {
            entries.remove(key);
        })
    }
}
