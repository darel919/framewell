use super::compose::Scene;

pub type Rgba = [f32; 4];

pub struct Case {
    pub name: &'static str,
    pub frame: Scene,
    pub probes: Vec<Probe>,
}

pub struct Probe {
    pub x: usize,
    pub y: usize,
    pub expected: Rgba,
}

impl Probe {
    pub fn grid(width: usize, height: usize, expected: impl Fn(usize, usize) -> Rgba) -> Vec<Self> {
        let mut probes = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                probes.push(Self {
                    x,
                    y,
                    expected: expected(x, y),
                });
            }
        }
        probes
    }
}
