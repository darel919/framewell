use super::ebml::{Header, data_vint, header};
use super::mp4::window::Window;
use super::sample::{frames_in_block, inspect_sample};
use crate::export::bitstream::{Codec, Observations};
use std::ops::Range;

const CLUSTER: u32 = 0x1F43_B675;
const SIMPLE_BLOCK: u32 = 0xA3;
const BLOCK_GROUP: u32 = 0xA0;
const BLOCK: u32 = 0xA1;
const MAX_TOP_LEVEL_ELEMENTS: usize = 4_096;
const MAX_CLUSTER_ELEMENTS: usize = 16_384;
const MAX_BLOCK_GROUP_ELEMENTS: usize = 64;
const MAX_HEADER_BYTES: u64 = 12;
const MAX_BLOCK_BYTES: u64 = 32 * 1024 * 1024;
const MAX_PROBE_FRAMES: usize = 4;

pub fn probe(
    window: &mut Window,
    segment: Range<u64>,
    track_number: u64,
    codec: Codec,
    length: Option<usize>,
) -> Option<Observations> {
    let mut observations = Observations::default();
    let mut frames = 0;
    let mut element_budget = MAX_CLUSTER_ELEMENTS;
    let mut at = segment.start;
    for _ in 0..MAX_TOP_LEVEL_ELEMENTS {
        if at >= segment.end || frames == MAX_PROBE_FRAMES {
            return Some(observations);
        }
        let element = read_header(window, at, segment.end)?;
        let body = at.checked_add(header_len(element))?;
        match element.size {
            Some(size) => {
                let end = body.checked_add(size)?;
                if end > segment.end {
                    return None;
                }
                if element.id == CLUSTER {
                    scan_cluster(
                        window,
                        body,
                        end,
                        false,
                        track_number,
                        codec,
                        length,
                        &mut observations,
                        &mut frames,
                        &mut element_budget,
                    )?;
                }
                at = end;
            }
            None if element.id == CLUSTER => {
                at = scan_cluster(
                    window,
                    body,
                    segment.end,
                    true,
                    track_number,
                    codec,
                    length,
                    &mut observations,
                    &mut frames,
                    &mut element_budget,
                )?;
            }
            None => return Some(observations),
        }
    }
    Some(observations)
}

fn scan_cluster(
    window: &mut Window,
    mut at: u64,
    end: u64,
    unknown_size: bool,
    track_number: u64,
    codec: Codec,
    length: Option<usize>,
    observations: &mut Observations,
    frames: &mut usize,
    element_budget: &mut usize,
) -> Option<u64> {
    for _ in 0..MAX_CLUSTER_ELEMENTS {
        if at >= end || *frames == MAX_PROBE_FRAMES || *element_budget == 0 {
            return Some(end);
        }
        *element_budget -= 1;
        let element = read_header(window, at, end)?;
        if unknown_size && segment_level(element.id) {
            return Some(at);
        }
        let body = at.checked_add(header_len(element))?;
        let size = element.size?;
        let next = body.checked_add(size)?;
        if next > end {
            return None;
        }
        match element.id {
            SIMPLE_BLOCK => inspect_block(
                window,
                body..next,
                track_number,
                codec,
                length,
                observations,
                frames,
            )?,
            BLOCK_GROUP => inspect_group(
                window,
                body..next,
                track_number,
                codec,
                length,
                observations,
                frames,
                element_budget,
            )?,
            _ => {}
        }
        at = next;
    }
    Some(end)
}

fn inspect_group(
    window: &mut Window,
    group: Range<u64>,
    track_number: u64,
    codec: Codec,
    length: Option<usize>,
    observations: &mut Observations,
    frames: &mut usize,
    element_budget: &mut usize,
) -> Option<()> {
    let mut at = group.start;
    let mut found = false;
    for _ in 0..MAX_BLOCK_GROUP_ELEMENTS {
        if at >= group.end {
            return Some(());
        }
        if *element_budget == 0 {
            return None;
        }
        *element_budget -= 1;
        let element = read_header(window, at, group.end)?;
        let body = at.checked_add(header_len(element))?;
        let size = element.size?;
        let end = body.checked_add(size)?;
        if end > group.end {
            return None;
        }
        if element.id == BLOCK {
            if found {
                return None;
            }
            found = true;
            inspect_block(
                window,
                body..end,
                track_number,
                codec,
                length,
                observations,
                frames,
            )?;
        }
        at = end;
    }
    (at == group.end).then_some(())
}

fn inspect_block(
    window: &mut Window,
    block: Range<u64>,
    track_number: u64,
    codec: Codec,
    length: Option<usize>,
    observations: &mut Observations,
    frames: &mut usize,
) -> Option<()> {
    let size = block.end.checked_sub(block.start)?;
    let prefix_end = block.start.checked_add(size.min(MAX_HEADER_BYTES))?;
    let prefix = window.read(block.start..prefix_end)?;
    let (number, _) = data_vint(&prefix)?;
    if number != track_number {
        return Some(());
    }
    if size > MAX_BLOCK_BYTES {
        return None;
    }
    let bytes = window.read(block)?;
    let (number, samples) = frames_in_block(&bytes)?;
    if number != track_number {
        return None;
    }
    for sample in samples {
        if *frames == MAX_PROBE_FRAMES {
            break;
        }
        if sample.is_empty() {
            return None;
        }
        inspect_sample(codec, length, sample, observations)?;
        *frames += 1;
    }
    Some(())
}

fn segment_level(id: u32) -> bool {
    matches!(
        id,
        0x114D_9B74
            | 0x1549_A966
            | 0x1654_AE6B
            | CLUSTER
            | 0x1C53_BB6B
            | 0x1941_A469
            | 0x1043_A770
            | 0x1254_C367
    )
}

fn read_header(window: &mut Window, at: u64, limit: u64) -> Option<Header> {
    let end = at
        .checked_add(MAX_HEADER_BYTES)?
        .min(window.length())
        .min(limit);
    header(&window.read(at..end)?)
}

fn header_len(element: Header) -> u64 {
    u64::try_from(element.len).unwrap_or(u64::MAX)
}
