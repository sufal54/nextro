use std::sync::Arc;

use tokio::time::{ sleep_until, Instant, Duration };

use crate::db::store::Store;

pub async fn expiry_worker(store: Arc<Store>) {
    loop {
        let next = {
            let heap = store.expiries.read().await;
            heap.peek().cloned()
        };

        let Some(item) = next else {
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        };

        let now = Instant::now();

        if item.when > now {
            sleep_until(item.when).await;
            continue;
        }

        // expire
        let mut heap = store.expiries.write().await;
        if let Some(exp) = heap.pop() {
            let mut map = store.map.write().await;

            if let Some(entry) = map.get(&exp.key) {
                if entry.expires_at == Some(exp.when) {
                    map.remove(&exp.key);
                }
            }
        }
    }
}
