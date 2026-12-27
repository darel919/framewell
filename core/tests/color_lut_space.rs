use framewell_core::color::hdr::Hdr;
use framewell_core::color::master::{Contributor, SDR_WHITE_NITS, convert_in_space, look_in_space};
use framewell_core::color::reference::{self as reference};
use framewell_core::model::LutColourSpace;
use framewell_core::render::gles::shaders::{self, Shader};
use framewell_core::render::working_space::working_spaces;
use framewell_core::render::{Lut3d, LutDomain};

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected} within {tolerance}"
    );
}

fn assert_rgb_close(actual: [f64; 3], expected: [f64; 3], tolerance: f64) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert_close(actual, expected, tolerance);
    }
}

fn widen(rgb: [f32; 3]) -> [f64; 3] {
    rgb.map(f64::from)
}

#[test]
fn lut_sampling_clamps_declared_boundaries_and_contains_non_finite_input() {
    let identity = identity_lut(LutDomain::UNIT);
    assert_eq!(identity.apply([-0.25, 0.5, 1.25]), [0.0, 0.5, 1.0]);
    assert_eq!(
        identity.apply([f32::NAN, f32::INFINITY, f32::NEG_INFINITY]),
        [0.0, 1.0, 0.0]
    );

    let ranged = identity_lut(LutDomain {
        min: [0.25; 3],
        max: [0.75; 3],
    });
    assert_eq!(ranged.apply([0.25, 0.5, 0.75]), [0.0, 0.5, 1.0]);
}

#[test]
fn sdr_lut_lookup_uses_the_clip_declared_transfer_function() {
    let rec709 = working_spaces(None, LutColourSpace::Rec709);
    let hlg = working_spaces(None, LutColourSpace::Hlg);
    let pq = working_spaces(None, LutColourSpace::Pq);
    assert!(rec709.sdr.contains("vec3 lutDomain(vec3 c) { return c; }"));
    assert!(hlg.sdr.contains("sdrToLinear2020"));
    assert!(hlg.sdr.contains("TO_2020 * decode709(c) * workingSdrWhite"));
    assert!(hlg.sdr.contains("lutHlgEncode"));
    assert!(pq.sdr.contains("sdrToLinear2020"));
    assert!(pq.sdr.contains("TO_2020 * decode709(c) * workingSdrWhite"));
    assert!(pq.sdr.contains("linear2020ToSdr"));
    assert!(pq.sdr.contains("encode709(TO_709 * c / workingSdrWhite)"));
    assert!(pq.sdr.contains("lutPqEncode"));
    assert_eq!(hlg.sdr, hlg.hdr);
    assert_eq!(pq.sdr, pq.hdr);

    let grade_shader = shaders::fragment(Shader::Grade);
    assert!(grade_shader.contains("saturateRec709V1"));
    assert!(grade_shader.contains("hueRotateRec709V1"));
    let key_shader = shaders::fragment(Shader::Key);
    assert!(key_shader.contains("0.2126, 0.7152, 0.0722"));

    let lut = scaled_lut(0.5);
    let rec709_output = look_in_space([0.5; 3], &lut, LutColourSpace::Rec709, SDR_WHITE_NITS);
    assert_eq!(rec709_output, [0.25; 3]);

    let input_nits = reference::reference_rec709_eotf(0.5) * 100.0;
    let pq_signal = reference::pq_oetf(input_nits) * 0.5;
    let pq_expected = reference::reference_rec709_oetf(reference::pq_eotf(pq_signal) / 100.0);
    let pq_output = look_in_space([0.5; 3], &lut, LutColourSpace::Pq, SDR_WHITE_NITS);
    assert_rgb_close(widen(pq_output), [pq_expected; 3], 1e-5);

    let hlg_scene = reference::hlg_inverse_ootf([input_nits; 3], 1000.0, 1.2);
    let hlg_signal = hlg_scene.map(reference::hlg_oetf).map(|value| value * 0.5);
    let hlg_nits = reference::hlg_ootf(hlg_signal.map(reference::hlg_eotf), 1000.0, 1.2);
    let hlg_expected = reference::reference_rec709_oetf(hlg_nits[0] / 100.0);
    let hlg_output = look_in_space([0.5; 3], &lut, LutColourSpace::Hlg, SDR_WHITE_NITS);
    assert_rgb_close(widen(hlg_output), [hlg_expected; 3], 1e-5);
}

#[test]
fn creative_grade_luma_follows_the_signal_domain() {
    assert!(
        shaders::fragment(Shader::Grade)
            .contains("const vec3 CREATIVE_LUMA_709 = vec3(0.2126, 0.7152, 0.0722);")
    );
    assert!(
        working_spaces(None, LutColourSpace::Rec709)
            .sdr
            .contains("const vec3 LUMA = vec3(0.2126, 0.7152, 0.0722);")
    );
    for hdr in [Hdr::Pq, Hdr::Hlg] {
        assert!(
            working_spaces(Some(hdr), LutColourSpace::Rec709)
                .hdr
                .contains("const vec3 LUMA = vec3(0.2627, 0.6780, 0.0593);")
        );
    }
}

#[test]
fn sdr_lut_gamut_conversion_matches_linear_bt2020_reference_vectors() {
    let input = [0.5, 0.25, 0.75];
    let lut = scaled_lut(0.5);

    for space in [LutColourSpace::Hlg, LutColourSpace::Pq] {
        let expected = reference_sdr_lut_output(input, space, 0.5);
        let actual = look_in_space(input.map(|value| value as f32), &lut, space, SDR_WHITE_NITS);
        assert_rgb_close(widen(actual), expected, 2e-5);
    }
}

fn reference_sdr_lut_output(code: [f64; 3], space: LutColourSpace, scale: f64) -> [f64; 3] {
    let linear_709_nits = code.map(|value| reference::reference_rec709_eotf(value) * 100.0);
    let linear_2020_nits = reference::linear_bt709_to_bt2020(linear_709_nits);
    let signal = match space {
        LutColourSpace::Rec709 => return code.map(|value| value * scale),
        LutColourSpace::Pq => linear_2020_nits.map(reference::pq_oetf),
        LutColourSpace::Hlg => {
            reference::hlg_inverse_ootf(linear_2020_nits, 1000.0, 1.2).map(reference::hlg_oetf)
        }
    };
    let output_signal = signal.map(|value| (value * scale).clamp(0.0, 1.0));
    let output_2020_nits = match space {
        LutColourSpace::Rec709 => return code.map(|value| value * scale),
        LutColourSpace::Pq => output_signal.map(reference::pq_eotf),
        LutColourSpace::Hlg => {
            reference::hlg_ootf(output_signal.map(reference::hlg_eotf), 1000.0, 1.2)
        }
    };
    reference::linear_bt2020_to_bt709(output_2020_nits)
        .map(|value| reference::reference_rec709_oetf((value / 100.0).clamp(0.0, 1.0)))
}

fn identity_lut(domain: LutDomain) -> Lut3d {
    let mut rgb = Vec::with_capacity(24);
    for blue in 0..2 {
        for green in 0..2 {
            for red in 0..2 {
                rgb.extend([red as f32, green as f32, blue as f32]);
            }
        }
    }
    Lut3d {
        size: 2,
        rgb,
        domain,
    }
}

fn scaled_lut(scale: f32) -> Lut3d {
    let mut rgb = Vec::with_capacity(24);
    for blue in 0..2 {
        for green in 0..2 {
            for red in 0..2 {
                rgb.extend([
                    red as f32 * scale,
                    green as f32 * scale,
                    blue as f32 * scale,
                ]);
            }
        }
    }
    Lut3d {
        size: 2,
        rgb,
        domain: LutDomain::UNIT,
    }
}

#[test]
fn an_identity_look_round_trips_every_code_through_the_pq_and_hlg_domains() {
    let identity = identity_lut(LutDomain::UNIT);
    for space in [LutColourSpace::Pq, LutColourSpace::Hlg] {
        for step in 1..20 {
            let code = step as f32 / 20.0;
            let input = [code, code * 0.5 + 0.1, 0.9 - code * 0.5];
            let output = look_in_space(input, &identity, space, SDR_WHITE_NITS);
            assert_rgb_close(widen(output), widen(input), 1e-4);
        }
    }
}

#[test]
fn a_declared_domain_conversion_samples_an_encoded_source_in_that_domain() {
    let input = [0.5, 0.25, 0.75];
    let lut = scaled_lut(0.5);
    for space in [LutColourSpace::Hlg, LutColourSpace::Pq] {
        let expected = reference_sdr_lut_output(input, space, 0.5);
        let actual = convert_in_space(
            input.map(|value| value as f32),
            &lut,
            Contributor::Sdr,
            space,
            SDR_WHITE_NITS,
        );
        assert_rgb_close(widen(actual), expected, 2e-5);
    }
}

#[test]
fn a_pq_source_stays_pq_coded_through_a_declared_pq_conversion() {
    let code = [0.2_f32, 0.6, 0.9];
    let actual = convert_in_space(
        code,
        &scaled_lut(0.5),
        Contributor::Pq,
        LutColourSpace::Pq,
        SDR_WHITE_NITS,
    );
    assert_rgb_close(
        widen(actual),
        code.map(|value| f64::from(value) * 0.5),
        1e-5,
    );
}

#[test]
fn rec709_domains_and_unencoded_sources_apply_the_lut_to_raw_codes() {
    let lut = scaled_lut(0.5);
    let code = [0.5_f32; 3];
    assert_eq!(
        convert_in_space(
            code,
            &lut,
            Contributor::Sdr,
            LutColourSpace::Rec709,
            SDR_WHITE_NITS
        ),
        [0.25; 3]
    );
    assert_eq!(
        convert_in_space(
            code,
            &lut,
            Contributor::Composite,
            LutColourSpace::Pq,
            SDR_WHITE_NITS
        ),
        [0.25; 3]
    );
}

#[test]
fn hdr_look_boundaries_preserve_signed_headroom_and_apply_a_linear_light_delta() {
    let identity = identity_lut(LutDomain::UNIT);
    for space in [LutColourSpace::Pq, LutColourSpace::Hlg] {
        let input = [-0.25, 2.0, 12.0];
        let output = look_in_space(input, &identity, space, SDR_WHITE_NITS);
        assert_rgb_close(widen(output), widen(input), 1e-4);
    }
    let input = [12.0_f32; 3];
    let input_nits = reference::reference_rec709_eotf(12.0) * SDR_WHITE_NITS;
    let expected_nits = input_nits + reference::pq_eotf(0.5) - 10_000.0;
    let expected_code = reference::reference_rec709_oetf(expected_nits / SDR_WHITE_NITS);
    let output = look_in_space(input, &scaled_lut(0.5), LutColourSpace::Pq, SDR_WHITE_NITS);
    assert_rgb_close(widen(output), [expected_code; 3], 1e-4);
    let mut extended = identity_lut(LutDomain::UNIT);
    extended
        .rgb
        .iter_mut()
        .for_each(|value| *value = *value * 1.5 - 0.25);
    let pq = convert_in_space(
        [0.0, 0.5, 1.0],
        &extended,
        Contributor::Pq,
        LutColourSpace::Pq,
        SDR_WHITE_NITS,
    );
    assert_rgb_close(widen(pq), [-0.25, 0.5, 1.25], 1e-4);
}
