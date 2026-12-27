use super::compressor::Compressor;
use super::denoise::Denoise;
use super::distortion::Distortion;
use super::effect::Effect;
use super::equalizer::Equalizer;
use super::limiter::Limiter;
use super::modulated_delay::ModulatedDelay;
use super::reverb::Reverb;
use super::stereo_width::StereoWidth;
use crate::model::AudioEffect;

type Builder = fn(&AudioEffect, f64) -> Box<dyn Effect>;

static BUILDERS: &[(&str, Builder)] = &[
    ("eq", equalizer),
    ("compressor", compressor),
    ("reverb", reverb),
    ("delay", delay),
    ("chorus", chorus),
    ("flanger", flanger),
    ("distortion", distortion),
    ("denoise", denoise),
    ("limiter", limiter),
    ("stereoWidth", stereo_width),
];

pub(super) fn build(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let builder = lookup(effect.id()).expect("every AudioEffect id is registered");
    builder(effect, sample_rate)
}

fn lookup(id: &str) -> Option<Builder> {
    BUILDERS
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, builder)| *builder)
}

fn equalizer(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Eq {
        low_db,
        mid_db,
        high_db,
    } = *effect
    else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(Equalizer::new(low_db, mid_db, high_db, sample_rate))
}

fn compressor(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Compressor {
        threshold_db,
        ratio,
        attack_ms,
        release_ms,
        makeup_db,
    } = *effect
    else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(Compressor::new(
        threshold_db,
        ratio,
        attack_ms,
        release_ms,
        makeup_db,
        sample_rate,
    ))
}

fn reverb(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Reverb { room, mix } = *effect else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(Reverb::new(room, mix, sample_rate))
}

fn delay(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Delay {
        time_ms,
        feedback,
        mix,
    } = *effect
    else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(ModulatedDelay::delay(time_ms, feedback, mix, sample_rate))
}

fn chorus(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Chorus {
        rate_hz,
        depth_ms,
        mix,
    } = *effect
    else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(ModulatedDelay::chorus(rate_hz, depth_ms, mix, sample_rate))
}

fn flanger(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Flanger {
        rate_hz,
        depth_ms,
        feedback,
        mix,
    } = *effect
    else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(ModulatedDelay::flanger(
        rate_hz,
        depth_ms,
        feedback,
        mix,
        sample_rate,
    ))
}

fn distortion(effect: &AudioEffect, _sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Distortion { drive, mix } = *effect else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(Distortion::new(drive, mix))
}

fn denoise(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Denoise {
        tonal_hz,
        rumble_cutoff_hz,
        broadband,
    } = *effect
    else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(Denoise::new(
        tonal_hz,
        rumble_cutoff_hz,
        broadband,
        sample_rate,
    ))
}

fn limiter(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::Limiter {
        ceiling_db,
        release_ms,
    } = *effect
    else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(Limiter::new(ceiling_db, release_ms, sample_rate))
}

fn stereo_width(effect: &AudioEffect, _sample_rate: f64) -> Box<dyn Effect> {
    let AudioEffect::StereoWidth { width } = *effect else {
        unreachable!("the registry routes effects by id")
    };
    Box::new(StereoWidth::new(width))
}

#[cfg(test)]
mod tests {
    use super::{build, lookup};
    use crate::model::AudioEffect;

    const SAMPLES: [AudioEffect; 10] = [
        AudioEffect::Eq {
            low_db: 2.0,
            mid_db: -1.0,
            high_db: 1.5,
        },
        AudioEffect::Compressor {
            threshold_db: -18.0,
            ratio: 3.0,
            attack_ms: 10.0,
            release_ms: 120.0,
            makeup_db: 2.0,
        },
        AudioEffect::Reverb {
            room: 0.4,
            mix: 0.2,
        },
        AudioEffect::Delay {
            time_ms: 180.0,
            feedback: 0.3,
            mix: 0.25,
        },
        AudioEffect::Chorus {
            rate_hz: 0.8,
            depth_ms: 3.0,
            mix: 0.5,
        },
        AudioEffect::Flanger {
            rate_hz: 0.4,
            depth_ms: 2.0,
            feedback: 0.5,
            mix: 0.5,
        },
        AudioEffect::Distortion {
            drive: 0.5,
            mix: 0.3,
        },
        AudioEffect::Denoise {
            tonal_hz: 50.0,
            rumble_cutoff_hz: 80.0,
            broadband: 0.0,
        },
        AudioEffect::Limiter {
            ceiling_db: -1.0,
            release_ms: 50.0,
        },
        AudioEffect::StereoWidth { width: 1.5 },
    ];

    #[test]
    fn every_variant_id_matches_serde_tag_and_resolves_in_registry() {
        for effect in SAMPLES {
            let json = serde_json::to_value(&effect).expect("effect serializes");
            assert_eq!(json["type"], effect.id());
            assert!(
                lookup(effect.id()).is_some(),
                "{} is not registered",
                effect.id()
            );
            build(&effect, 48_000.0);
        }
    }
}
