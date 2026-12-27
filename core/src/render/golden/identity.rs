pub fn check(reference: &[[u16; 3]], sample: &[[u16; 3]], bit_depth: u8) -> Result<(), String> {
    let limit = match bit_depth {
        8 => 1,
        10 => 2,
        other => return Err(format!("there is no identity limit for {other}-bit codes")),
    };
    if reference.is_empty() || reference.len() != sample.len() {
        return Err(format!(
            "the identity check needs equal, non-empty sets; got {} and {}",
            reference.len(),
            sample.len()
        ));
    }
    (0..3).try_for_each(|channel| {
        let want: Vec<u16> = reference.iter().map(|pixel| pixel[channel]).collect();
        let got: Vec<u16> = sample.iter().map(|pixel| pixel[channel]).collect();
        check_channel(channel, &want, &got, limit)
    })
}

fn check_channel(channel: usize, want: &[u16], got: &[u16], limit: u16) -> Result<(), String> {
    for (index, (expected, actual)) in want.iter().zip(got).enumerate() {
        if expected.abs_diff(*actual) > limit {
            return Err(format!(
                "channel {channel} sample {index} is {actual}, expected {expected}, limit {limit}"
            ));
        }
    }
    check_extrema(channel, want, got, limit)?;
    let ramp = |values: &[u16]| values.windows(2).all(|pair| pair[0] <= pair[1]);
    if ramp(want) && !ramp(got) {
        return Err(format!("channel {channel} ramp is not monotonic"));
    }
    check_steps(channel, want, got)
}

fn check_steps(channel: usize, want: &[u16], got: &[u16]) -> Result<(), String> {
    for (index, (reference, sample)) in want.windows(2).zip(got.windows(2)).enumerate() {
        if reference[0] < reference[1] && sample[0] >= sample[1] {
            return Err(format!(
                "channel {channel} plateau at sample {index}: {} then {}",
                sample[0], sample[1]
            ));
        }
    }
    Ok(())
}

fn check_extrema(channel: usize, want: &[u16], got: &[u16], limit: u16) -> Result<(), String> {
    let (Some(want_min), Some(want_max), Some(got_min), Some(got_max)) = (
        want.iter().min(),
        want.iter().max(),
        got.iter().min(),
        got.iter().max(),
    ) else {
        return Err(format!("channel {channel} has no samples"));
    };
    if want_min.abs_diff(*got_min) > limit || want_max.abs_diff(*got_max) > limit {
        return Err(format!(
            "channel {channel} extrema {got_min}..={got_max} against {want_min}..={want_max}, limit {limit}"
        ));
    }
    Ok(())
}
