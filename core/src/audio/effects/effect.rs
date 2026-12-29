pub(super) trait Effect: Send {
    fn process(&mut self, buf: &mut [f32]);

    fn latency_frames(&self) -> usize {
        0
    }
}
