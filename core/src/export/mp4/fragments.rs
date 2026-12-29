use super::boxes::{Atom, be32, read, tail, walk};
use super::samples::read_sample;
use super::window::Window;
use std::collections::BTreeMap;
use std::ops::Range;

const BASE_DATA_OFFSET: u32 = 0x000001;
const SAMPLE_DESCRIPTION_INDEX: u32 = 0x000002;
const DEFAULT_SAMPLE_DURATION: u32 = 0x000008;
const DEFAULT_SAMPLE_SIZE: u32 = 0x000010;
const DEFAULT_SAMPLE_FLAGS: u32 = 0x000020;
const DURATION_IS_EMPTY: u32 = 0x010000;
const DEFAULT_BASE_IS_MOOF: u32 = 0x020000;
const TRUN_DATA_OFFSET: u32 = 0x000001;
const TRUN_FIRST_SAMPLE_FLAGS: u32 = 0x000004;
const TRUN_SAMPLE_DURATION: u32 = 0x000100;
const TRUN_SAMPLE_SIZE: u32 = 0x000200;
const TRUN_SAMPLE_FLAGS: u32 = 0x000400;
const TRUN_SAMPLE_COMPOSITION_OFFSET: u32 = 0x000800;
const MAX_RUN_SAMPLES: u32 = 65_536;

pub(super) struct Fragment {
    pub start: u64,
    pub payload: Range<u64>,
}

#[derive(Clone, Copy)]
pub(super) struct TrackDefaults {
    sample_description_index: u32,
    sample_size: Option<u32>,
}

pub(super) struct FragmentScan<'a> {
    pub(super) fragments: &'a [Fragment],
    pub(super) media_data: &'a [Range<u64>],
    pub(super) track_id: u32,
    pub(super) defaults: &'a BTreeMap<u32, TrackDefaults>,
    pub(super) limit: Option<u32>,
}

struct TrackHeader {
    track_id: u32,
    base_data_offset: Option<u64>,
    sample_description_index: Option<u32>,
    sample_size: Option<u32>,
    default_base_is_moof: bool,
    duration_is_empty: bool,
}

struct FragmentTrack {
    data_end: Option<u64>,
}

pub(super) fn read_defaults(
    window: &mut Window,
    movie: Range<u64>,
) -> Option<BTreeMap<u32, TrackDefaults>> {
    let mut defaults = BTreeMap::new();
    let mut found_movie_extends = false;
    walk(window, movie, |window, atom| {
        if &atom.kind != b"mvex" {
            return Some(());
        }
        if found_movie_extends {
            return None;
        }
        found_movie_extends = true;
        walk(window, atom.payload, |window, child| {
            if &child.kind != b"trex" {
                return Some(());
            }
            let (track_id, track_defaults) = track_defaults(window, child)?;
            defaults
                .insert(track_id, track_defaults)
                .is_none()
                .then_some(())
        })?;
        Some(())
    })?;
    Some(defaults)
}

fn track_defaults(window: &mut Window, atom: Atom) -> Option<(u32, TrackDefaults)> {
    let data = read(window, atom.payload)?;
    if data.len() != 24 || data.get(..4)? != [0, 0, 0, 0] {
        return None;
    }
    let track_id = be32(tail(&data, 4)?)?;
    let sample_description_index = be32(tail(&data, 8)?)?;
    let sample_size = be32(tail(&data, 16)?)?;
    if track_id == 0 || sample_description_index == 0 {
        return None;
    }
    Some((
        track_id,
        TrackDefaults {
            sample_description_index,
            sample_size: (sample_size > 0).then_some(sample_size),
        },
    ))
}

pub(super) fn inspect(
    window: &mut Window,
    scan: FragmentScan<'_>,
    mut validate_description: impl FnMut(usize) -> Option<()>,
    mut visit: impl FnMut(usize, &[u8]) -> Option<()>,
) -> Option<u32> {
    if scan.track_id == 0 || scan.limit == Some(0) {
        return None;
    }
    let mut inspection = InspectionState {
        media_data: scan.media_data,
        selected_track: scan.track_id,
        defaults: scan.defaults,
        limit: scan.limit,
        inspected: 0,
        validate_description,
        visit,
    };
    for fragment in scan.fragments {
        if inspection
            .limit
            .is_some_and(|limit| inspection.inspected >= limit)
        {
            break;
        }
        let mut first_traf = true;
        let mut previous_traf_data_end = None;
        walk(window, fragment.payload.clone(), |window, atom| {
            if &atom.kind != b"traf" {
                return Some(());
            }
            let implicit_base = if first_traf {
                Some(fragment.start)
            } else {
                previous_traf_data_end
            };
            first_traf = false;
            let result = inspect_track_fragment(
                window,
                atom.payload,
                TrackFragmentContext {
                    moof_start: fragment.start,
                    implicit_base,
                    inspection: &mut inspection,
                },
            )?;
            previous_traf_data_end = result.data_end;
            Some(())
        })?;
        if inspection
            .limit
            .is_some_and(|limit| inspection.inspected >= limit)
        {
            break;
        }
    }
    Some(inspection.inspected)
}

struct InspectionState<'a, ValidateDescription, Visit> {
    media_data: &'a [Range<u64>],
    selected_track: u32,
    defaults: &'a BTreeMap<u32, TrackDefaults>,
    limit: Option<u32>,
    inspected: u32,
    validate_description: ValidateDescription,
    visit: Visit,
}

struct TrackFragmentContext<'inspection, 'data, ValidateDescription, Visit> {
    moof_start: u64,
    implicit_base: Option<u64>,
    inspection: &'inspection mut InspectionState<'data, ValidateDescription, Visit>,
}

fn inspect_track_fragment<'inspection, 'data, ValidateDescription, Visit>(
    window: &mut Window,
    traf: Range<u64>,
    context: TrackFragmentContext<'inspection, 'data, ValidateDescription, Visit>,
) -> Option<FragmentTrack>
where
    ValidateDescription: FnMut(usize) -> Option<()>,
    Visit: FnMut(usize, &[u8]) -> Option<()>,
{
    let mut header = None;
    let mut saw_run = false;
    let mut selected = false;
    let mut previous_run_end = None;
    let mut data_end = None;
    let mut base = None;
    walk(window, traf, |window, atom| {
        match &atom.kind {
            b"tfhd" => {
                if header.is_some() || saw_run {
                    return None;
                }
                let parsed = track_header(window, atom.payload.clone())?;
                selected = parsed.track_id == context.inspection.selected_track;
                base = parsed
                    .base_data_offset
                    .or_else(|| parsed.default_base_is_moof.then_some(context.moof_start))
                    .or(context.implicit_base);
                header = Some(parsed);
            }
            b"trun" => {
                saw_run = true;
                let header = header.as_ref()?;
                let track_defaults = context.inspection.defaults.get(&header.track_id).copied();
                let sample_description_index = if selected {
                    let index = header
                        .sample_description_index
                        .or_else(|| track_defaults.map(|value| value.sample_description_index))?;
                    (context.inspection.validate_description)(index.checked_sub(1)? as usize)?;
                    Some(index)
                } else {
                    None
                };
                let sample_size = header
                    .sample_size
                    .or_else(|| track_defaults.and_then(|value| value.sample_size));
                let run_end = inspect_run(
                    window,
                    atom.payload.clone(),
                    RunContext {
                        media_data: context.inspection.media_data,
                        base: base?,
                        previous_run_end,
                        sample_description_index,
                        default_sample_size: sample_size,
                        selected,
                        duration_is_empty: header.duration_is_empty,
                        limit: context.inspection.limit,
                        inspected: &mut context.inspection.inspected,
                        visit: &mut context.inspection.visit,
                    },
                )?;
                previous_run_end = Some(run_end);
                data_end = Some(run_end);
            }
            _ => {}
        }
        Some(())
    })?;
    header?;
    Some(FragmentTrack {
        data_end: data_end.or(base),
    })
}

fn track_header(window: &mut Window, payload: Range<u64>) -> Option<TrackHeader> {
    let data = read(window, payload)?;
    if data.first() != Some(&0) {
        return None;
    }
    let flags = full_box_flags(&data)?;
    let known_flags = BASE_DATA_OFFSET
        | SAMPLE_DESCRIPTION_INDEX
        | DEFAULT_SAMPLE_DURATION
        | DEFAULT_SAMPLE_SIZE
        | DEFAULT_SAMPLE_FLAGS
        | DURATION_IS_EMPTY
        | DEFAULT_BASE_IS_MOOF;
    if flags & !known_flags != 0 {
        return None;
    }
    let mut fields = tail(&data, 4)?;
    let track_id = take_u32(&mut fields)?;
    if track_id == 0 {
        return None;
    }
    let base_data_offset = if flags & BASE_DATA_OFFSET != 0 {
        Some(take_u64(&mut fields)?)
    } else {
        None
    };
    let sample_description_index = if flags & SAMPLE_DESCRIPTION_INDEX != 0 {
        let index = take_u32(&mut fields)?;
        (index > 0).then_some(index)?;
        Some(index)
    } else {
        None
    };
    if flags & DEFAULT_SAMPLE_DURATION != 0 {
        take_u32(&mut fields)?;
    }
    let sample_size = if flags & DEFAULT_SAMPLE_SIZE != 0 {
        Some(take_u32(&mut fields)?)
    } else {
        None
    };
    if flags & DEFAULT_SAMPLE_FLAGS != 0 {
        take_u32(&mut fields)?;
    }
    if !fields.is_empty() {
        return None;
    }
    Some(TrackHeader {
        track_id,
        base_data_offset,
        sample_description_index,
        sample_size,
        default_base_is_moof: flags & DEFAULT_BASE_IS_MOOF != 0,
        duration_is_empty: flags & DURATION_IS_EMPTY != 0,
    })
}

struct RunContext<'a, Visit> {
    media_data: &'a [Range<u64>],
    base: u64,
    previous_run_end: Option<u64>,
    sample_description_index: Option<u32>,
    default_sample_size: Option<u32>,
    selected: bool,
    duration_is_empty: bool,
    limit: Option<u32>,
    inspected: &'a mut u32,
    visit: &'a mut Visit,
}

fn inspect_run<Visit>(
    window: &mut Window,
    payload: Range<u64>,
    context: RunContext<'_, Visit>,
) -> Option<u64>
where
    Visit: FnMut(usize, &[u8]) -> Option<()>,
{
    let data = read(window, payload)?;
    let version = *data.first()?;
    if version > 1 {
        return None;
    }
    let flags = full_box_flags(&data)?;
    let known_flags = TRUN_DATA_OFFSET
        | TRUN_FIRST_SAMPLE_FLAGS
        | TRUN_SAMPLE_DURATION
        | TRUN_SAMPLE_SIZE
        | TRUN_SAMPLE_FLAGS
        | TRUN_SAMPLE_COMPOSITION_OFFSET;
    if flags & !known_flags != 0
        || flags & TRUN_FIRST_SAMPLE_FLAGS != 0 && flags & TRUN_SAMPLE_FLAGS != 0
    {
        return None;
    }
    let mut fields = tail(&data, 4)?;
    let count = take_u32(&mut fields)?;
    if count > MAX_RUN_SAMPLES || context.duration_is_empty && count > 0 {
        return None;
    }
    let start = if flags & TRUN_DATA_OFFSET != 0 {
        let offset = i64::from(take_i32(&mut fields)?);
        context.base.checked_add_signed(offset)?
    } else {
        context.previous_run_end.unwrap_or(context.base)
    };
    if flags & TRUN_FIRST_SAMPLE_FLAGS != 0 {
        take_u32(&mut fields)?;
    }
    let mut offset = start;
    for _ in 0..count {
        if flags & TRUN_SAMPLE_DURATION != 0 {
            take_u32(&mut fields)?;
        }
        let sample_size = if flags & TRUN_SAMPLE_SIZE != 0 {
            take_u32(&mut fields)?
        } else {
            context.default_sample_size?
        };
        if flags & TRUN_SAMPLE_FLAGS != 0 {
            take_u32(&mut fields)?;
        }
        if flags & TRUN_SAMPLE_COMPOSITION_OFFSET != 0 {
            take_u32(&mut fields)?;
        }
        if context.selected && context.limit.is_none_or(|limit| *context.inspected < limit) {
            let size = usize::try_from(sample_size).ok()?;
            let end = read_sample(
                window,
                context.media_data,
                offset,
                size,
                &mut *context.visit,
                context.sample_description_index?,
            )?;
            *context.inspected = (*context.inspected).checked_add(1)?;
            offset = end;
        } else {
            offset = offset.checked_add(u64::from(sample_size))?;
        }
    }
    if count > 0
        && !context
            .media_data
            .iter()
            .any(|range| start >= range.start && offset <= range.end)
    {
        return None;
    }
    fields.is_empty().then_some(offset)
}

fn full_box_flags(data: &[u8]) -> Option<u32> {
    let flags = data.get(1..4)?;
    Some(u32::from_be_bytes([0, flags[0], flags[1], flags[2]]))
}

fn take_u32(data: &mut &[u8]) -> Option<u32> {
    let value = be32(data)?;
    *data = tail(data, 4)?;
    Some(value)
}

fn take_i32(data: &mut &[u8]) -> Option<i32> {
    let value = i32::from_be_bytes(data.get(..4)?.try_into().ok()?);
    *data = tail(data, 4)?;
    Some(value)
}

fn take_u64(data: &mut &[u8]) -> Option<u64> {
    let value = u64::from_be_bytes(data.get(..8)?.try_into().ok()?);
    *data = tail(data, 8)?;
    Some(value)
}
