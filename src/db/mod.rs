use std::{ collections::{ HashMap }, sync::Arc };

use once_cell::sync::Lazy;
use tokio::sync::RwLock;
use crate::db::{ database::Database };

pub mod store;
pub mod expiry;
pub mod worker;
pub mod database;

pub static DB: Lazy<Arc<RwLock<Database>>> = Lazy::new(|| {
    Arc::new(
        RwLock::new(Database {
            stores: HashMap::new(),
        })
    )
});
