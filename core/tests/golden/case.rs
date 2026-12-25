use framewell_core::compositor::Frame;

pub const TOLERANCE: u8 = 1;
const EPSILON: f32 = TOLERANCE as f32 / 255.0;

pub type Rgba = [f32; 4];

pub struct Case {
    pub name: &'static str,
    pub frame: Frame,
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

pub fn check_probes(case: &Case) -> Result<(), String> {
    for &Probe { x, y, expected } in &case.probes {
        if x >= case.frame.width() || y >= case.frame.height() {
            return Err(format!(
                "{}: probe ({x}, {y}) lies outside the frame",
                case.name
            ));
        }
        let actual = case.frame.pixel(x, y);
        if !within(actual, expected) {
            return Err(format!(
                "{}: pixel ({x}, {y}) is {actual:?}, expected {expected:?} within {EPSILON}",
                case.name
            ));
        }
    }
    Ok(())
}

fn within(actual: Rgba, expected: Rgba) -> bool {
    actual
        .into_iter()
        .zip(expected)
        .all(|(a, e)| (a - e).abs() <= EPSILON)
}
