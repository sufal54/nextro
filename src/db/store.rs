use std::collections::{ BinaryHeap, HashMap };
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{ Instant, Duration };

use crate::db::expiry::ExpiryItem;

#[derive(Debug)]
pub struct Entry {
    pub value: Arc<Vec<u8>>,
    pub create_at: Instant,
    pub expires_at: Option<Instant>,
}

#[derive(Clone, Debug)]
pub struct Store {
    pub map: Arc<RwLock<HashMap<Vec<u8>, Entry>>>,
    pub expiries: Arc<RwLock<BinaryHeap<ExpiryItem>>>,
}
impl Store {
    pub fn new() -> Self {
        Self {
            map: Arc::new(RwLock::new(HashMap::new())),
            expiries: Arc::new(RwLock::new(BinaryHeap::new())),
        }
    }

    pub async fn set(&self, k: Vec<u8>, v: Vec<u8>) {
        self.map.write().await.insert(k, Entry {
            value: Arc::new(v),
            create_at: Instant::now(),
            expires_at: None,
        });
    }

    pub async fn set_with_ttl(&self, k: Vec<u8>, v: Vec<u8>, ttl: Duration) {
        let when = Instant::now() + ttl;
        self.map.write().await.insert(k.clone(), Entry {
            value: Arc::new(v),
            create_at: Instant::now(),

            expires_at: Some(when),
        });

        self.expiries.write().await.push(ExpiryItem { when, key: k });
    }

    pub async fn get(&self, k: &[u8]) -> Option<Arc<Vec<u8>>> {
        if let Some(entry) = self.map.read().await.get(k) {
            if let Some(exp) = entry.expires_at {
                if Instant::now() >= exp {
                    self.map.write().await.remove(k);
                    return None;
                }
            }
            return Some(entry.value.clone());
        }
        None
    }

    pub async fn delete(&self, k: &[u8]) {
        self.map.write().await.remove(k);
    }
}
