use framewell_core::model::Keyframe;
use framewell_core::pressure::{PressureInput, PressureLevel, PressureMonitor, SignalReading};
use framewell_core::render::{LutError, curve_lut, keyframe_value, parse_cube};

const IDENTITY_CUBE: &str = concat!(
    "TITLE \"identity\"\n",
    "DOMAIN_MIN 0 0 0\n",
    "DOMAIN_MAX 1 1 1\n",
    "LUT_3D_SIZE 2\n",
    "0 0 0\n",
    "1 0 0\n",
    "0 1 0\n",
    "1 1 0\n",
    "0 0 1\n",
    "1 0 1\n",
    "0 1 1\n",
    "1 1 1\n",
);

fn assert_close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-4, "{actual} != {expected}");
}

fn key(time_us: i64, value: f32) -> Keyframe {
    Keyframe {
        time_us,
        value,
        ..Keyframe::default()
    }
}

#[test]
fn keyframes_return_default_without_keys() {
    assert_eq!(keyframe_value(&[], 500, 7.0), 7.0);
}

#[test]
fn keyframes_clamp_outside_the_key_range() {
    let keys = [key(100, 2.0), key(300, 8.0)];
    assert_eq!(keyframe_value(&keys, 0, 0.0), 2.0);
    assert_eq!(keyframe_value(&keys, 1_000, 0.0), 8.0);
}

#[test]
fn zero_handles_interpolate_linearly() {
    let keys = [key(0, 10.0), key(1_000, 50.0)];
    assert_close(keyframe_value(&keys, 250, 0.0), 20.0);
    assert_close(keyframe_value(&keys, 1_000, 0.0), 50.0);
}

#[test]
fn bezier_handles_ease_in_out() {
    let keys = [
        Keyframe {
            time_us: 0,
            value: 0.0,
            out_x: 0.42,
            ..Keyframe::default()
        },
        Keyframe {
            time_us: 1_000,
            value: 1.0,
            in_x: 0.58,
            in_y: 1.0,
            ..Keyframe::default()
        },
    ];
    assert_close(keyframe_value(&keys, 250, 0.0), 0.129162);
    assert_close(keyframe_value(&keys, 500, 0.0), 0.5);
    assert_close(keyframe_value(&keys, 750, 0.0), 0.870838);
}

#[test]
fn keyframes_survive_non_finite_and_out_of_range_handles() {
    let keys = [
        key(0, 0.0),
        Keyframe {
            time_us: 1_000,
            value: 1.0,
            out_x: 9.0,
            out_y: f32::NAN,
            in_x: -3.0,
            in_y: f32::NAN,
            ..Keyframe::default()
        },
        key(2_000, 2.0),
    ];
    let value = keyframe_value(&keys, 1_500, 0.0);
    assert!(value.is_finite());
    assert!((1.0..=2.0).contains(&value));
}

#[test]
fn cube_parses_entries_with_red_varying_fastest() {
    let lut = parse_cube(IDENTITY_CUBE).expect("identity cube parses");
    assert_eq!(lut.size, 2);
    assert_eq!(lut.rgb.len(), 24);
    assert_eq!(&lut.rgb[3..6], &[1.0, 0.0, 0.0]);
    assert_eq!(&lut.rgb[6..9], &[0.0, 1.0, 0.0]);
}

#[test]
fn cube_rejects_non_unit_domain() {
    let text = IDENTITY_CUBE.replace("DOMAIN_MAX 1 1 1", "DOMAIN_MAX 2 2 2");
    assert!(matches!(
        parse_cube(&text),
        Err(LutError::UnsupportedDomain { .. })
    ));
}

#[test]
fn cube_rejects_sizes_outside_two_to_sixty_five() {
    for size in [1, 66] {
        let text = format!("LUT_3D_SIZE {size}\n");
        assert_eq!(parse_cube(&text), Err(LutError::SizeOutOfRange { size }));
    }
}

#[test]
fn cube_rejects_wrong_entry_counts() {
    let short = IDENTITY_CUBE
        .strip_suffix("1 1 1\n")
        .expect("fixture ends with an entry");
    assert_eq!(
        parse_cube(short),
        Err(LutError::EntryCount {
            expected: 8,
            found: 7
        })
    );
    let long = format!("{IDENTITY_CUBE}0 0 0\n");
    assert_eq!(
        parse_cube(&long),
        Err(LutError::EntryCount {
            expected: 8,
            found: 9
        })
    );
}

#[test]
fn cube_rejects_non_finite_values() {
    let infinite = IDENTITY_CUBE.replacen("1 0 0\n", "inf 0 0\n", 1);
    assert_eq!(parse_cube(&infinite), Err(LutError::Malformed { line: 6 }));
}

#[test]
fn cube_requires_size_before_data_and_known_keywords() {
    assert_eq!(parse_cube("0 0 0\n"), Err(LutError::MissingSize));
    assert_eq!(parse_cube(""), Err(LutError::MissingSize));
    assert!(matches!(
        parse_cube("LUT_1D_SIZE 4\n"),
        Err(LutError::UnsupportedKeyword { line: 1 })
    ));
}

#[test]
fn cube_rejects_input_over_sixteen_mib() {
    let text = "#".repeat(16 * 1024 * 1024 + 1);
    assert_eq!(
        parse_cube(&text),
        Err(LutError::TooLarge { bytes: text.len() })
    );
}

#[test]
fn lut_error_is_a_displayable_std_error() {
    let error = parse_cube("").unwrap_err();
    let _: &dyn std::error::Error = &error;
    assert!(!error.to_string().is_empty());
}

#[test]
fn curve_with_fewer_than_two_points_is_identity() {
    let inputs: [Vec<[f32; 2]>; 2] = [Vec::new(), vec![[0.5, 0.9]]];
    for points in inputs {
        let lut = curve_lut(&points);
        assert_close(lut[0], 0.0);
        assert_close(lut[128], 128.0 / 255.0);
        assert_close(lut[255], 1.0);
    }
}

#[test]
fn curve_passes_through_knots_and_stays_monotone() {
    let lut = curve_lut(&[[0.0, 0.0], [0.2, 0.9], [0.6, 0.95], [1.0, 1.0]]);
    assert_close(lut[51], 0.9);
    assert_close(lut[153], 0.95);
    assert_close(lut[255], 1.0);
    assert!(lut.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[test]
fn curve_ignores_non_finite_points_and_sorts_the_rest() {
    let lut = curve_lut(&[
        [1.0, 1.0],
        [0.5, 0.2],
        [f32::NAN, 0.0],
        [0.5, 0.3],
        [0.0, 0.0],
    ]);
    assert!(lut.iter().all(|value| value.is_finite()));
    assert!(lut.windows(2).all(|pair| pair[0] <= pair[1]));
    assert_close(lut[255], 1.0);
}

#[test]
fn curve_holds_end_values_outside_its_points() {
    let lut = curve_lut(&[[0.25, 0.2], [0.75, 0.8]]);
    assert_close(lut[0], 0.2);
    assert_close(lut[255], 0.8);
}

fn idle() -> PressureInput {
    PressureInput {
        thermal_status: 0,
        thermal_headroom: None,
        cpu_load: 0.0,
        mem_available_fraction: 1.0,
        low_memory: false,
        battery_drain_pct_per_hour: 0.0,
        battery_pct: 100.0,
        charging: true,
        gpu: SignalReading::default(),
        npu: SignalReading::default(),
    }
}

#[test]
fn idle_device_is_nominal_with_full_preview() {
    let pressure = PressureMonitor::default().update(idle());
    assert_eq!(pressure.level, PressureLevel::Nominal);
    assert_eq!(pressure.preview_scale, 1.0);
    assert_eq!(pressure.minutes_to_failure, None);
}

#[test]
fn critical_thermal_status_pauses_even_while_charging() {
    let input = PressureInput {
        thermal_status: 4,
        ..idle()
    };
    let pressure = PressureMonitor::default().update(input);
    assert_eq!(pressure.level, PressureLevel::Pause);
    assert_eq!(pressure.preview_scale, 0.25);
}

#[test]
fn critically_low_unplugged_battery_pauses() {
    let unplugged = PressureInput {
        battery_pct: 4.0,
        charging: false,
        ..idle()
    };
    assert_eq!(
        PressureMonitor::default().update(unplugged.clone()).level,
        PressureLevel::Pause
    );
    let plugged = PressureInput {
        charging: true,
        ..unplugged
    };
    assert_eq!(
        PressureMonitor::default().update(plugged).level,
        PressureLevel::Nominal
    );
}

#[test]
fn minutes_to_failure_follows_drain_only_when_unplugged() {
    let draining = PressureInput {
        battery_pct: 50.0,
        battery_drain_pct_per_hour: 25.0,
        charging: false,
        ..idle()
    };
    assert_eq!(
        PressureMonitor::default()
            .update(draining.clone())
            .minutes_to_failure,
        Some(120.0)
    );
    let plugged = PressureInput {
        charging: true,
        ..draining
    };
    assert_eq!(
        PressureMonitor::default()
            .update(plugged)
            .minutes_to_failure,
        None
    );
}

#[test]
fn levels_rise_immediately_and_fall_only_ten_points_below_threshold() {
    let hot = PressureInput {
        thermal_status: 3,
        mem_available_fraction: 0.0,
        cpu_load: 1.0,
        ..idle()
    };
    let cpu_idle = PressureInput {
        cpu_load: 0.0,
        ..hot.clone()
    };
    let half_memory = PressureInput {
        mem_available_fraction: 0.5,
        ..cpu_idle.clone()
    };

    assert_eq!(
        PressureMonitor::default().update(hot.clone()).level,
        PressureLevel::Reduce
    );

    let mut monitor = PressureMonitor::default();
    assert_eq!(
        monitor
            .update(PressureInput {
                thermal_status: 4,
                ..idle()
            })
            .level,
        PressureLevel::Pause
    );
    assert_eq!(monitor.update(hot).level, PressureLevel::Pause);
    assert_eq!(monitor.update(cpu_idle).level, PressureLevel::Reduce);
    assert_eq!(
        monitor.update(half_memory.clone()).level,
        PressureLevel::Reduce
    );

    let pressure = monitor.update(PressureInput {
        mem_available_fraction: 1.0,
        ..half_memory
    });
    assert_eq!(pressure.level, PressureLevel::Warn);
    assert_eq!(pressure.preview_scale, 0.75);
}

#[test]
fn camel_case_json_drives_the_monitor_and_serializes_back() {
    let input: PressureInput = serde_json::from_str(
        r#"{"thermalStatus":0,"thermalHeadroom":null,"cpuLoad":0.1,"memAvailableFraction":0.8,"lowMemory":false,"batteryDrainPctPerHour":10.0,"batteryPct":60.0,"charging":false}"#,
    )
    .expect("camelCase input parses");
    let pressure = PressureMonitor::default().update(input);
    let json = serde_json::to_value(pressure).expect("pressure serializes");
    assert_eq!(json["level"], "Nominal");
    assert_eq!(json["minutesToFailure"], 360.0);
    assert_eq!(json["previewScale"], 1.0);
}

#[test]
fn non_finite_sensor_readings_do_not_raise_pressure() {
    let input = PressureInput {
        thermal_headroom: Some(f32::NAN),
        cpu_load: f32::NAN,
        mem_available_fraction: f32::NAN,
        battery_drain_pct_per_hour: 10.0,
        battery_pct: f32::NAN,
        charging: false,
        ..idle()
    };
    let pressure = PressureMonitor::default().update(input);
    assert!(pressure.score.is_finite());
    assert_eq!(pressure.level, PressureLevel::Nominal);
    assert_eq!(pressure.minutes_to_failure, None);
}

#[test]
fn splitting_an_eased_segment_keeps_the_curve() {
    let keys = vec![
        Keyframe {
            time_us: 0,
            value: 0.0,
            out_x: 0.8,
            out_y: 0.1,
            ..Keyframe::default()
        },
        Keyframe {
            time_us: 1_000,
            value: 10.0,
            in_x: 0.2,
            in_y: 0.9,
            ..Keyframe::default()
        },
    ];
    let (early, late) = framewell_core::render::split_keys(&keys, 300);
    for time in [0, 100, 299, 301, 650, 1_000] {
        let expected = framewell_core::render::keyframe_value(&keys, time, 0.0);
        let half = if time < 300 {
            (&early, time)
        } else {
            (&late, time - 300)
        };
        let actual = framewell_core::render::keyframe_value(half.0, half.1, 0.0);
        assert!(
            (expected - actual).abs() < 0.02,
            "{time}: {expected} != {actual}"
        );
    }
}
