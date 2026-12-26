use super::RetimeError;
use crate::model::{Easing, Keyframe, Us};
use crate::render::keyframe_value;

#[derive(Debug, Clone, PartialEq)]
pub struct SpeedCurve {
    pub(super) keys: Vec<Keyframe>,
    pub(super) default_speed: f32,
}

impl SpeedCurve {
    pub fn new(keys: Vec<Keyframe>, default_speed: f32) -> Result<Self, RetimeError> {
        check_speed(default_speed)?;
        keys.iter().try_for_each(check_key)?;
        if keys
            .windows(2)
            .any(|pair| pair[1].time_us <= pair[0].time_us)
        {
            return Err(RetimeError::UnorderedKeyframes);
        }
        Ok(Self {
            keys,
            default_speed,
        })
    }

    pub fn speed_at(&self, timeline_us: Us) -> f32 {
        keyframe_value(&self.keys, timeline_us, self.default_speed)
    }

    pub fn is_ramping_at(&self, timeline_us: Us) -> bool {
        self.keys.windows(2).any(|pair| {
            let (left, right) = (&pair[0], &pair[1]);
            left.out_easing != Easing::Hold
                && (right.value - left.value).abs() > 0.0
                && (left.time_us..right.time_us).contains(&timeline_us)
        })
    }

    pub fn is_ramping(&self) -> bool {
        self.keys.windows(2).any(|pair| {
            pair[0].out_easing != Easing::Hold && (pair[1].value - pair[0].value).abs() > 0.0
        })
    }
}

fn check_key(key: &Keyframe) -> Result<(), RetimeError> {
    check_speed(key.value)?;
    if [key.out_y, key.in_y]
        .iter()
        .all(|handle| (0.0..=1.0).contains(handle))
    {
        Ok(())
    } else {
        Err(RetimeError::InvalidHandle)
    }
}

fn check_speed(speed: f32) -> Result<(), RetimeError> {
    if speed.is_finite() && speed > 0.0 {
        Ok(())
    } else {
        Err(RetimeError::InvalidSpeed)
    }
}
