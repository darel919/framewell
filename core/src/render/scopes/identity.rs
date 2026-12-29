use super::tap::Tap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identity {
    pub tap: Tap,
    pub sequence_id: String,
    pub revision: u64,
    pub time_us: i64,
    pub clip_id: Option<String>,
    pub plan_hash: u64,
    pub derived: Option<String>,
    pub context: String,
    pub route: String,
}

impl Identity {
    pub fn key(&self) -> String {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }
}
