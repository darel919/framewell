pub(super) trait Effect: Send {
    fn process(&mut self, buf: &mut [f32]);
}
