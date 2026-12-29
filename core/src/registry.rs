use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

struct Slots<T> {
    last: i64,
    values: Option<HashMap<i64, Arc<Mutex<T>>>>,
}

pub struct Registry<T> {
    entries: Mutex<Slots<T>>,
}

impl<T> Registry<T> {
    pub const fn new() -> Self {
        Self {
            entries: Mutex::new(Slots {
                last: 0,
                values: None,
            }),
        }
    }

    pub fn insert(&self, value: T) -> i64 {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.last += 1;
        let handle = entries.last;
        entries
            .values
            .get_or_insert_default()
            .insert(handle, Arc::new(Mutex::new(value)));
        handle
    }

    pub fn with<R>(&self, handle: i64, use_value: impl FnOnce(&mut T) -> R) -> Result<R, String> {
        let entry = {
            let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
            entries
                .values
                .as_ref()
                .and_then(|map| map.get(&handle))
                .cloned()
        };
        let entry = entry.ok_or_else(|| "Handle is closed".to_owned())?;
        let mut value = entry.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(use_value(&mut value))
    }

    pub fn remove(&self, handle: i64) {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(map) = entries.values.as_mut() {
            map.remove(&handle);
        }
    }
}
