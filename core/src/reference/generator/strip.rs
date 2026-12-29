pub struct Strip {
    stops: Vec<(i32, u32)>,
}

impl Strip {
    pub fn new(segments: &[(i32, u32)]) -> Self {
        let mut end = 0;
        let stops = segments
            .iter()
            .map(|&(width, color)| {
                end += width;
                (end, color)
            })
            .collect();
        Self { stops }
    }

    pub fn color_at(&self, position: i32) -> u32 {
        let stop = self
            .stops
            .iter()
            .find(|(end, _)| position < *end)
            .or(self.stops.last());
        stop.map_or(0, |(_, color)| *color)
    }
}
