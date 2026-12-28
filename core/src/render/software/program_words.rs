#[cfg(test)]
use super::FrameSource;
use crate::color::master::Master;
use crate::compositor::{Domain, Frame};
use crate::model::ColourTransfer;
#[cfg(test)]
use crate::model::{Project, Us};
#[cfg(test)]
use crate::render::fault::{Intent, Session};
#[cfg(test)]
use crate::render::mastering::delivery_domain;

#[cfg(test)]
pub fn program_words(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
    transfer: ColourTransfer,
) -> Result<Vec<i32>, String> {
    let domain = delivery_domain(project);
    let on_target = match transfer {
        ColourTransfer::Pq => matches!(domain, Domain::Mastered(Master::Pq)),
        ColourTransfer::Hlg => matches!(domain, Domain::Mastered(Master::Hlg)),
        ColourTransfer::Sdr | ColourTransfer::Other => false,
    };
    if !on_target {
        return Err("The Program composite does not match the requested HDR transfer".into());
    }
    let mut session = Session::new(Intent::Interactive);
    let frame = super::frame::composite_observed(
        project,
        time_us,
        size,
        source,
        &mut session,
        domain,
        None,
    )?;
    if !session.ledger().substitutions().is_empty() {
        return Err("A required stage was skipped in the HDR Program frame".into());
    }
    encode_words(&frame, domain, transfer)
        .ok_or("The Program composite does not match the requested HDR transfer".into())
}

#[cfg(test)]
pub(super) fn encode_words(
    frame: &Frame,
    domain: Domain,
    transfer: ColourTransfer,
) -> Option<Vec<i32>> {
    let size = frame.width().checked_mul(frame.height())?;
    let mut words = Vec::new();
    words.try_reserve_exact(size).ok()?;
    words.resize(size, 0);
    let written = encode_words_into(frame, domain, transfer, &mut words).ok()??;
    words.truncate(written);
    Some(words)
}

pub(super) fn encode_words_into(
    frame: &Frame,
    domain: Domain,
    transfer: ColourTransfer,
    output: &mut [i32],
) -> Result<Option<usize>, String> {
    let Domain::Mastered(master) = domain else {
        return Ok(None);
    };
    if !matches!(
        (master, transfer),
        (Master::Pq, ColourTransfer::Pq) | (Master::Hlg, ColourTransfer::Hlg)
    ) {
        return Ok(None);
    }
    let count = frame
        .width()
        .checked_mul(frame.height())
        .ok_or_else(|| "softwarePreview.frameSizeOverflow".to_owned())?;
    if output.len() < count {
        return Err(format!(
            "softwarePreview.bufferTooSmall: expected {count} HDR pixels, holds {}",
            output.len()
        ));
    }
    let mut index = 0;
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            let [red, green, blue, _] = frame.pixel(x, y);
            let code = crate::color::master::encode_composite(
                master,
                transfer,
                [red, green, blue].map(f64::from),
            );
            output[index] = pack_rgb10(code) as i32;
            index += 1;
        }
    }
    Ok(Some(count))
}

pub fn pack_rgb10([red, green, blue]: [f32; 3]) -> u32 {
    let [r, g, b] = [red, green, blue].map(|code| (code.clamp(0.0, 1.0) * 1023.0).round() as u32);
    r | (g << 10) | (b << 20) | (3 << 30)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Lut3d;
    use serde_json::json;

    struct Unused;

    impl FrameSource for Unused {
        fn frame(&self, _media: &crate::model::Media, _time: Us) -> Result<Frame, String> {
            Err("no source is decoded for this check".into())
        }

        fn lut(&self, path: &str) -> Result<Lut3d, String> {
            Err(format!("no LUT source for {path}"))
        }
    }

    #[test]
    fn red_occupies_the_low_ten_bits_and_full_scale_fills_every_channel() {
        assert_eq!(pack_rgb10([1.0, 0.0, 0.0]), 0xC000_03FF);
        assert_eq!(pack_rgb10([0.0, 1.0, 0.0]), 0xC00F_FC00);
        assert_eq!(pack_rgb10([1.0, 1.0, 1.0]), u32::MAX);
        assert_eq!(pack_rgb10([0.0, 0.0, 0.0]), 0xC000_0000);
    }

    #[test]
    fn codes_are_rounded_clamped_and_never_nan() {
        assert_eq!(pack_rgb10([0.5, 0.0, 0.0]) & 1023, 512);
        assert_eq!(pack_rgb10([2.0, -1.0, f32::NAN]), 0xC000_0000 | 1023);
        assert_eq!(pack_rgb10([f32::INFINITY, 0.0, 0.0]) & 1023, 1023);
    }

    #[test]
    fn a_sdr_or_unresolved_master_is_refused_for_an_hdr_program() {
        let project: Project = serde_json::from_value(json!({
            "activeSequenceId": "seq",
            "sequences": [{
                "id": "seq", "name": "Main", "fpsNum": 30, "fpsDen": 1,
                "width": 4, "height": 4, "tracks": []
            }]
        }))
        .expect("project fixture");
        let refused = program_words(&project, 0, (4, 4), &Unused, ColourTransfer::Pq);
        assert!(refused.is_err());
        assert!(program_words(&project, 0, (4, 4), &Unused, ColourTransfer::Sdr).is_err());
    }
}
