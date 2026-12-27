use super::FrameSource;
use super::frame::composite_observed;
use crate::color::gamut::Rgb;
use crate::color::hdr::{hlg_signal_to_display_nits, pq_eotf};
use crate::color::master::{
    Master, PEAK_NITS, encode_composite, hdr_shoulder_unfitted, luma_2020, sdr_linear,
    simulate_target,
};
use crate::color::transfer_constants::{
    HLG_KNEE_NITS, PQ_PEAK_NITS, SDR_WHITE_NITS, WORKING_WHITE_NITS,
};
use crate::compositor::{Domain, Frame, InputWarnings, outside};
use crate::model::{ColourTransfer, Project, Us};
use crate::render::fault::Session;
use crate::render::mastering::preview_domain;
use crate::render::reference_frame::{Diagnostic, DiagnosticRequest, diagnostics};

pub fn render_diagnostics(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
    session: &mut Session,
    overlay: Diagnostic,
) -> Result<Frame, String> {
    let active = diagnostics(DiagnosticRequest {
        intent: session.intent(),
        diagnostics: vec![overlay],
    });
    if active.is_empty() {
        return Err("Diagnostic overlays are unavailable for export".to_owned());
    }
    let count = size
        .0
        .checked_mul(size.1)
        .ok_or("Invalid diagnostic dimensions")?;
    let domain = preview_domain(project, time_us);
    let mut inputs = vec![InputWarnings::default(); count];
    let frame = composite_observed(
        project,
        time_us,
        size,
        source,
        session,
        domain,
        Some(&mut inputs),
    )?;
    let transfer = match domain {
        Domain::Mastered(Master::Pq) => ColourTransfer::Pq,
        Domain::Mastered(Master::Hlg) => ColourTransfer::Hlg,
        _ => ColourTransfer::Sdr,
    };
    Ok(Frame::from_fn(size.0, size.1, |x, y| {
        let [r, g, b, _] = frame.pixel(x, y);
        let rgb = [r, g, b].map(f64::from);
        let target = match domain {
            Domain::Display => [r, g, b],
            Domain::Mastered(master) => encode_composite(master, transfer, rgb),
        };
        let input = inputs.get(y * size.0 + x).copied().unwrap_or_default();
        let overlay = overlay_pixel(overlay, domain, transfer, rgb, target, input, (x, y));
        let [r, g, b] = overlay.unwrap_or_else(|| simulate_target(transfer, target));
        [r, g, b, 1.0]
    }))
}

fn overlay_pixel(
    overlay: Diagnostic,
    domain: Domain,
    transfer: ColourTransfer,
    rgb: Rgb,
    target: [f32; 3],
    input: InputWarnings,
    (x, y): (usize, usize),
) -> Option<[f32; 3]> {
    if overlay == Diagnostic::FalseColor {
        return Some(false_color(level(transfer, target)));
    }
    if overlay == Diagnostic::Zebras {
        return (level(transfer, target) >= 0.95 && (x + y) % 12 < 6).then_some({
            if (x + y) % 24 < 12 {
                [1.0; 3]
            } else {
                [0.0; 3]
            }
        });
    }
    let (clipped, mapped, gamut) = output_warnings(domain, rgb);
    match overlay {
        Diagnostic::Clipping if clipped => Some([1.0, 0.15, 0.1]),
        Diagnostic::Clipping if input.excursion => Some([0.1, 0.85, 1.0]),
        Diagnostic::Clipping if input.mapped || mapped => Some([1.0, 0.75, 0.0]),
        Diagnostic::GamutWarnings if input.gamut || gamut => Some([1.0, 0.15, 0.85]),
        _ => None,
    }
}

fn output_warnings(domain: Domain, rgb: Rgb) -> (bool, bool, bool) {
    match domain {
        Domain::Display => (outside(rgb, 1.0), false, rgb.into_iter().any(|v| v < -1e-5)),
        Domain::Mastered(Master::Sdr) => {
            let linear = sdr_linear(Master::Sdr, rgb);
            let clipped = outside(linear, 1.0);
            let y = luma_2020(rgb.map(|v| v * WORKING_WHITE_NITS / SDR_WHITE_NITS));
            (clipped, false, clipped && (0.0..=1.0).contains(&y))
        }
        Domain::Mastered(master) => {
            let (knee, limit) = if master == Master::Pq {
                (PEAK_NITS, PQ_PEAK_NITS)
            } else {
                (HLG_KNEE_NITS, PEAK_NITS)
            };
            let nits = rgb.map(|v| v * WORKING_WHITE_NITS);
            let clipped = rgb.into_iter().any(|v| !v.is_finite() || v < -1e-5);
            let (fitted_input, _) = hdr_shoulder_unfitted(nits, knee, limit);
            let mapped = luma_2020(nits.map(|v| v.max(0.0))) > knee;
            (clipped, mapped, clipped || outside(fitted_input, limit))
        }
    }
}

fn level(transfer: ColourTransfer, code: [f32; 3]) -> f64 {
    let [r, g, b] = code.map(f64::from);
    match transfer {
        ColourTransfer::Pq => luma_2020([r, g, b].map(pq_eotf)) / PEAK_NITS,
        ColourTransfer::Hlg => luma_2020(hlg_signal_to_display_nits([r, g, b])) / PEAK_NITS,
        _ => r * 0.2126 + g * 0.7152 + b * 0.0722,
    }
}

fn false_color(level: f64) -> [f32; 3] {
    if level < 0.05 {
        [0.3, 0.12, 0.55]
    } else if level < 0.25 {
        [0.05, 0.42, 1.0]
    } else if level < 0.70 {
        [0.1, 0.75, 0.35]
    } else if level < 0.95 {
        [1.0, 0.75, 0.0]
    } else {
        [1.0, 0.15, 0.1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipping_overlay_distinguishes_the_three_signal_stages() {
        let classify = |master, rgb, input| {
            overlay_pixel(
                Diagnostic::Clipping,
                Domain::Mastered(master),
                ColourTransfer::Sdr,
                rgb,
                [0.0; 3],
                input,
                (0, 0),
            )
        };
        let normal = InputWarnings::default();
        let excursion = InputWarnings {
            excursion: true,
            ..normal
        };
        assert_eq!(
            classify(Master::Sdr, [0.05; 3], excursion),
            Some([0.1, 0.85, 1.0])
        );
        assert_eq!(
            classify(Master::Pq, [1.218; 3], normal),
            Some([1.0, 0.75, 0.0])
        );
        assert_eq!(
            classify(Master::Sdr, [0.11; 3], normal),
            Some([1.0, 0.15, 0.1])
        );
        assert_eq!(classify(Master::Sdr, [0.1; 3], normal), None);
    }
}
