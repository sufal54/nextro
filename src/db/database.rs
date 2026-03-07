use std::{ collections::{ HashMap }, sync::Arc };

use crate::db::{ store::Store, worker::expiry_worker };
use tokio::time::{ Duration };

#[derive(Debug)]
pub struct Database {
    pub stores: HashMap<Vec<u8>, Arc<Store>>,
}

impl Database {
    fn get_or_create_store(&mut self, db_name: Vec<u8>) -> Arc<Store> {
        self.stores
            .entry(db_name)
            .or_insert_with(|| {
                let store = Arc::new(Store::new());

                tokio::spawn(expiry_worker(store.clone()));

                store
            })
            .clone()
    }

    fn get_store(&self, db_name: &[u8]) -> Option<Arc<Store>> {
        self.stores.get(db_name).cloned()
    }

    pub async fn set(&mut self, db_name: Vec<u8>, k: Vec<u8>, v: Vec<u8>) {
        let store = self.get_or_create_store(db_name);
        store.set(k, v).await;
    }

    pub async fn set_with_ttl(&mut self, db_name: Vec<u8>, k: Vec<u8>, v: Vec<u8>, ttl: Duration) {
        let store = self.get_or_create_store(db_name);
        store.set_with_ttl(k, v, ttl).await;
    }

    pub async fn get(&self, db_name: Vec<u8>, k: Vec<u8>) -> Option<Arc<Vec<u8>>> {
        let store = match self.get_store(&db_name) {
            Some(s) => s,
            None => {
                return None;
            }
        };
        store.get(&k).await.clone()
    }

    pub async fn delete(&self, db_name: Vec<u8>, k: Vec<u8>) {
        let store = match self.get_store(&db_name) {
            Some(s) => s,
            None => {
                return;
            }
        };
        store.delete(&k).await;
    }
}
