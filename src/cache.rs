use crate::error::FdcError;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const FOOD_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60); // 30 days
const SEARCH_TTL: Duration = Duration::from_secs(60 * 60); // 1 hour

#[derive(Debug, Serialize, Deserialize)]
struct CacheEntry<T> {
    cached_at: u64,
    data: T,
}

pub struct Cache {
    dir: PathBuf,
    read_enabled: bool,
}

impl Cache {
    pub fn new(cache_dir: PathBuf, no_cache: bool) -> Self {
        Self {
            dir: cache_dir,
            read_enabled: !no_cache,
        }
    }

    fn hash_key(key: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        hex::encode(&hasher.finalize()[..8])
    }

    pub fn get_food<T: DeserializeOwned>(&self, fdc_id: u64) -> Option<(T, u64)> {
        if !self.read_enabled {
            return None;
        }
        let path = self.dir.join(format!("food_{}.json", fdc_id));
        self.read_entry(&path, FOOD_TTL)
    }

    pub fn set_food<T: Serialize>(&self, fdc_id: u64, data: &T) -> Result<(), FdcError> {
        let path = self.dir.join(format!("food_{}.json", fdc_id));
        self.write_entry(&path, data)
    }

    pub fn get_search<T: DeserializeOwned>(&self, cache_key: &str) -> Option<(T, u64)> {
        if !self.read_enabled {
            return None;
        }
        let hash = Self::hash_key(cache_key);
        let path = self.dir.join(format!("search_{}.json", hash));
        self.read_entry(&path, SEARCH_TTL)
    }

    pub fn set_search<T: Serialize>(&self, cache_key: &str, data: &T) -> Result<(), FdcError> {
        let hash = Self::hash_key(cache_key);
        let path = self.dir.join(format!("search_{}.json", hash));
        self.write_entry(&path, data)
    }

    fn read_entry<T: DeserializeOwned>(&self, path: &PathBuf, ttl: Duration) -> Option<(T, u64)> {
        let content = std::fs::read_to_string(path).ok()?;
        let entry: CacheEntry<T> = serde_json::from_str(&content).ok()?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        if now - entry.cached_at > ttl.as_secs() {
            tracing::debug!("Cache expired for {}", path.display());
            return None;
        }
        tracing::debug!("Cache hit for {}", path.display());
        Some((entry.data, entry.cached_at))
    }

    fn write_entry<T: Serialize>(&self, path: &PathBuf, data: &T) -> Result<(), FdcError> {
        std::fs::create_dir_all(&self.dir)
            .map_err(|e| FdcError::Cache(format!("Failed to create cache dir: {}", e)))?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| FdcError::Cache(format!("Time error: {}", e)))?
            .as_secs();
        let entry = CacheEntry {
            cached_at: now,
            data,
        };
        let json = serde_json::to_string_pretty(&entry)?;
        std::fs::write(path, json)
            .map_err(|e| FdcError::Cache(format!("Failed to write cache: {}", e)))?;
        tracing::debug!("Cached to {}", path.display());
        Ok(())
    }
}
