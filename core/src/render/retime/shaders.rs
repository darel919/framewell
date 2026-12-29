use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct MotionShaders {
    pub copy: &'static str,
    pub luma: &'static str,
    pub search: &'static str,
    pub median: &'static str,
    pub warp: &'static str,
}

pub fn motion_shaders() -> MotionShaders {
    MotionShaders {
        copy: include_str!("shaders/copy.glsl"),
        luma: include_str!("shaders/luma.glsl"),
        search: include_str!("shaders/search.glsl"),
        median: include_str!("shaders/median.glsl"),
        warp: include_str!("shaders/warp.glsl"),
    }
}
