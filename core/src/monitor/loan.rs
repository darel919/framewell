use std::sync::Mutex;

pub(crate) struct Slot<T>(Mutex<State<T>>);

enum State<T> {
    Free,
    Held,
    Retired(Option<T>),
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Self(Mutex::new(State::Free))
    }
}

impl<T> Slot<T> {
    pub fn acquire(&self) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if matches!(*state, State::Free) {
            *state = State::Held;
            true
        } else {
            false
        }
    }

    pub fn retire(&self, value: Option<T>) -> Option<T> {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if matches!(*state, State::Held) {
            *state = State::Retired(value);
            None
        } else {
            *state = State::Retired(None);
            value
        }
    }

    pub fn release(&self) -> Option<T> {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        match &mut *state {
            State::Retired(value) => value.take(),
            _ => {
                *state = State::Free;
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Slot;

    #[test]
    fn closing_a_busy_slot_defers_deletion_until_release() {
        let slot = Slot::default();
        assert!(slot.acquire());
        assert!(!slot.acquire());
        assert_eq!(slot.retire(Some(7)), None);
        assert!(!slot.acquire());
        assert_eq!(slot.release(), Some(7));
        assert_eq!(slot.release(), None);
        assert!(!slot.acquire());
    }

    #[test]
    fn closing_a_returned_slot_deletes_immediately() {
        let slot = Slot::default();
        assert!(slot.acquire());
        assert_eq!(slot.release(), None);
        assert!(slot.acquire());
        assert_eq!(slot.release(), None);
        assert_eq!(slot.retire(Some(7)), Some(7));
        assert!(!slot.acquire());
    }
}
