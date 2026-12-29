mod layers;
mod model;
mod random;
mod raster;

pub use layers::frame_layers;
use random::GOLDEN_GAMMA;

pub const TILE: usize = 256;
pub const LEVELS: usize = 8;
pub const CHANNELS: usize = 3;

const BASE_SEED: u64 = 0x6672_616D_6577_656C;
const ZERO_BYTE: u8 = 128;
const BYTE_SCALE: f32 = 127.0;

pub struct GrainAtlas {
    bytes: Vec<u8>,
}

impl GrainAtlas {
    pub fn shared() -> &'static Self {
        static ATLAS: std::sync::OnceLock<GrainAtlas> = std::sync::OnceLock::new();
        ATLAS.get_or_init(Self::generate)
    }

    pub fn generate() -> Self {
        let mut bytes = vec![ZERO_BYTE; LEVELS * TILE * TILE * CHANNELS];
        for channel in 0..CHANNELS {
            let levels = model::fluctuation_levels(channel_seed(channel));
            for (level, field) in levels.iter().enumerate() {
                for (texel, &value) in field.iter().enumerate() {
                    bytes[offset(level, texel, channel)] = encode(value);
                }
            }
        }
        Self { bytes }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn fluctuation(&self, level: usize, x: usize, y: usize, channel: usize) -> f32 {
        decode(self.bytes[offset(level, y * TILE + x, channel)])
    }
}

fn channel_seed(channel: usize) -> u64 {
    BASE_SEED ^ (channel as u64 + 1).wrapping_mul(GOLDEN_GAMMA)
}

fn offset(level: usize, texel: usize, channel: usize) -> usize {
    (level * TILE * TILE + texel) * CHANNELS + channel
}

fn encode(fluctuation: f32) -> u8 {
    (f32::from(ZERO_BYTE) + BYTE_SCALE * fluctuation)
        .round()
        .clamp(0.0, 255.0) as u8
}

fn decode(byte: u8) -> f32 {
    (f32::from(byte) - f32::from(ZERO_BYTE)) / BYTE_SCALE
}
