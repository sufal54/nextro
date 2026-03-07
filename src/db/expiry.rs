use std::cmp::Ordering;

use tokio::time::Instant;

#[derive(Clone, Debug)]
pub struct ExpiryItem {
    pub when: Instant,
    pub key: Vec<u8>,
}

impl Ord for ExpiryItem {
    fn cmp(&self, other: &Self) -> Ordering {
        other.when.cmp(&self.when)
    }
}

impl PartialOrd for ExpiryItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for ExpiryItem {
    fn eq(&self, other: &Self) -> bool {
        self.when == other.when && self.key == other.key
    }
}

impl Eq for ExpiryItem {}
