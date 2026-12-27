#[derive(Debug)]
pub(crate) struct Latest<T>(Option<T>);

impl<T> Latest<T> {
    pub const fn new() -> Self {
        Self(None)
    }

    pub fn replace(&mut self, value: T) -> Option<T> {
        self.0.replace(value)
    }

    pub fn take_if(&mut self, matches: impl FnOnce(&T) -> bool) -> Option<T> {
        self.0
            .as_ref()
            .is_some_and(matches)
            .then(|| self.0.take())
            .flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::Latest;

    #[test]
    fn slow_sink_holds_its_frame_while_the_pending_slot_keeps_only_the_latest() {
        let mut mailbox = Latest::new();
        assert_eq!(mailbox.replace(1), None);
        let displaying = mailbox.take_if(|&frame| frame == 1).expect("first frame");
        for next in 2..100 {
            mailbox.replace(next);
        }
        assert_eq!(displaying, 1);
        assert_eq!(mailbox.take_if(|&frame| frame == 2), None);
        assert_eq!(mailbox.take_if(|&frame| frame == 99), Some(99));
        assert_eq!(mailbox.take_if(|_| true), None);
    }
}
