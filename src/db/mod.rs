use once_cell::sync::Lazy;

use crate::db::store::Store;

pub mod store;

pub static STORE: Lazy<Store> = Lazy::new(Store::new);
