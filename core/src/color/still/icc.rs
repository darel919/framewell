#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IccKind {
    Missing,
    Unscanned,
    Srgb,
    DisplayP3,
    Unsupported(&'static str),
}

const TOLERANCE: f64 = 0.01;
const SRGB_D50: [[f64; 3]; 3] = [
    [0.4361, 0.2225, 0.0139],
    [0.3851, 0.7169, 0.0971],
    [0.1431, 0.0606, 0.7141],
];
const DISPLAY_P3_D50: [[f64; 3]; 3] = [
    [0.5151, 0.2412, -0.0011],
    [0.2919, 0.6922, 0.0419],
    [0.1572, 0.0666, 0.7841],
];
const TAG_TABLE: usize = 128;
const ENTRY_BYTES: usize = 12;

pub fn identify(profile: &[u8]) -> IccKind {
    if profile.is_empty() {
        return IccKind::Missing;
    }
    match colorants(profile) {
        Ok(colorants) => classify(colorants),
        Err(reason) => IccKind::Unsupported(reason),
    }
}

fn classify(colorants: [[f64; 3]; 3]) -> IccKind {
    if matches_within(&colorants, &SRGB_D50) {
        IccKind::Srgb
    } else if matches_within(&colorants, &DISPLAY_P3_D50) {
        IccKind::DisplayP3
    } else {
        IccKind::Unsupported("the ICC colorants are neither sRGB nor Display P3")
    }
}

fn matches_within(actual: &[[f64; 3]; 3], expected: &[[f64; 3]; 3]) -> bool {
    actual.iter().zip(expected).all(|(a, e)| {
        a.iter()
            .zip(e)
            .all(|(value, reference)| (value - reference).abs() <= TOLERANCE)
    })
}

fn colorants(profile: &[u8]) -> Result<[[f64; 3]; 3], &'static str> {
    if be_u32(profile, 12) != Some(u32::from_be_bytes(*b"mntr"))
        || profile.get(16..24) != Some(b"RGB XYZ ".as_slice())
    {
        return Err("the ICC profile is not an RGB display profile");
    }
    let declared = be_u32(profile, 0).ok_or("the ICC profile header is truncated")?;
    if declared as usize > profile.len() {
        return Err("the ICC profile is truncated");
    }
    let red = colorant(profile, b"rXYZ")?;
    let green = colorant(profile, b"gXYZ")?;
    let blue = colorant(profile, b"bXYZ")?;
    Ok([red, green, blue])
}

fn colorant(profile: &[u8], signature: &[u8; 4]) -> Result<[f64; 3], &'static str> {
    let data = tag_data(profile, signature).ok_or("the ICC profile has no colorant tags")?;
    xyz(data)
}

fn tag_data<'a>(profile: &'a [u8], signature: &[u8; 4]) -> Option<&'a [u8]> {
    let count = be_u32(profile, TAG_TABLE)? as usize;
    profile
        .get(TAG_TABLE + 4..)?
        .as_chunks::<ENTRY_BYTES>()
        .0
        .iter()
        .take(count)
        .filter(|entry| entry.get(..4) == Some(signature.as_slice()))
        .find_map(|entry| {
            let offset = be_u32(entry, 4)? as usize;
            let size = be_u32(entry, 8)? as usize;
            profile.get(offset..offset.checked_add(size)?)
        })
}

fn xyz(data: &[u8]) -> Result<[f64; 3], &'static str> {
    if data.get(0..4) != Some(b"XYZ ".as_slice()) {
        return Err("a colorant tag is not an XYZ value");
    }
    let mut values = [0.0; 3];
    for (index, value) in values.iter_mut().enumerate() {
        let raw = be_u32(data, 8 + index * 4).ok_or("a colorant tag is truncated")?;
        *value = f64::from(raw as i32) / 65_536.0;
    }
    Ok(values)
}

fn be_u32(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}
