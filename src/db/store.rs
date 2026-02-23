use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{ Instant, Duration };

pub struct Entry {
    pub value: Arc<Vec<u8>>,
    pub expires_at: Option<Instant>,
}

#[derive(Clone)]
pub struct Store {
    map: Arc<RwLock<HashMap<Vec<u8>, Entry>>>,
}
impl Store {
    pub fn new() -> Self {
        Self {
            map: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn set(&self, k: Vec<u8>, v: Vec<u8>) {
        self.map.write().await.insert(k, Entry {
            value: Arc::new(v),
            expires_at: None,
        });
    }

    pub async fn set_with_ttl(&self, k: Vec<u8>, v: Vec<u8>, ttl: u64) {
        self.map.write().await.insert(k, Entry {
            value: Arc::new(v),
            expires_at: Some(Instant::now() + Duration::from_secs(ttl)),
        });
    }

    pub async fn get(&self, k: &[u8]) -> Option<Arc<Vec<u8>>> {
        if let Some(entry) = self.map.read().await.get(k) {
            return Some(entry.value.clone());
        }
        None
    }
}
