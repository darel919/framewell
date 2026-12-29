use super::probe::Colour;
use crate::model::ColourSignal;

const PRIMARIES_UNSPECIFIED: u16 = 2;
const PRIMARIES_BT709: u16 = 1;
const PRIMARIES_BT470BG: u16 = 5;
const PRIMARIES_SMPTE170M: u16 = 6;
const PRIMARIES_BT2020: u16 = 9;
const TRANSFER_UNSPECIFIED: u16 = 2;
const TRANSFER_LINEAR: u16 = 8;
const TRANSFER_SRGB: u16 = 13;
const TRANSFER_PQ: u16 = 16;
const TRANSFER_HLG: u16 = 18;

const STANDARD_BT709: i32 = 1;
const STANDARD_BT601_PAL: i32 = 2;
const STANDARD_BT601_NTSC: i32 = 4;
const STANDARD_BT2020: i32 = 6;
const TRANSFER_LINEAR_CODE: i32 = 1;
const TRANSFER_SRGB_CODE: i32 = 2;
const TRANSFER_SDR_CODE: i32 = 3;
const TRANSFER_PQ_CODE: i32 = 6;
const TRANSFER_HLG_CODE: i32 = 7;
const RANGE_FULL: i32 = 1;
const RANGE_LIMITED: i32 = 2;
const UNMAPPED: i32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reconciled {
    pub colour: Colour,
    pub conflict: bool,
    pub complete: bool,
}

pub fn reconcile(platform: Colour, bitstream: Option<&ColourSignal>) -> Reconciled {
    let platform = Colour {
        standard: positive(platform.standard),
        transfer: positive(platform.transfer),
        range: positive(platform.range),
        matrix: platform.matrix,
    };
    let Some(signal) = bitstream else {
        return Reconciled {
            colour: platform,
            conflict: false,
            complete: false,
        };
    };
    let standard = signal.primaries.and_then(standard_of);
    let transfer = signal.transfer.and_then(transfer_of);
    let range = signal.full_range.map(range_of);
    let conflict = [
        (platform.standard, standard),
        (platform.transfer, transfer),
        (platform.range, range),
    ]
    .into_iter()
    .any(|(observed, coded)| matches!((observed, coded), (Some(a), Some(b)) if a != b));
    Reconciled {
        colour: Colour {
            standard: standard.or(platform.standard),
            transfer: transfer.or(platform.transfer),
            range: range.or(platform.range),
            matrix: platform.matrix.or(signal.matrix.map(i32::from)),
        },
        conflict,
        complete: standard.is_some() && transfer.is_some() && range.is_some(),
    }
}

fn positive(value: Option<i32>) -> Option<i32> {
    value.filter(|value| *value > 0)
}

fn standard_of(primaries: u16) -> Option<i32> {
    Some(match primaries {
        PRIMARIES_UNSPECIFIED => return None,
        PRIMARIES_BT709 => STANDARD_BT709,
        PRIMARIES_BT470BG => STANDARD_BT601_PAL,
        PRIMARIES_SMPTE170M => STANDARD_BT601_NTSC,
        PRIMARIES_BT2020 => STANDARD_BT2020,
        _ => UNMAPPED,
    })
}

fn transfer_of(transfer: u16) -> Option<i32> {
    Some(match transfer {
        TRANSFER_UNSPECIFIED => return None,
        1 | 6 | 14 | 15 => TRANSFER_SDR_CODE,
        TRANSFER_LINEAR => TRANSFER_LINEAR_CODE,
        TRANSFER_SRGB => TRANSFER_SRGB_CODE,
        TRANSFER_PQ => TRANSFER_PQ_CODE,
        TRANSFER_HLG => TRANSFER_HLG_CODE,
        _ => UNMAPPED,
    })
}

fn range_of(full_range: bool) -> i32 {
    if full_range {
        RANGE_FULL
    } else {
        RANGE_LIMITED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal(primaries: u16, transfer: u16, full_range: bool) -> ColourSignal {
        ColourSignal {
            primaries: Some(primaries),
            transfer: Some(transfer),
            matrix: Some(1),
            full_range: Some(full_range),
        }
    }

    fn platform(standard: i32, transfer: i32, range: i32) -> Colour {
        Colour {
            standard: Some(standard),
            transfer: Some(transfer),
            range: Some(range),
            matrix: None,
        }
    }

    #[test]
    fn a_complete_bitstream_signal_supplies_the_colour_and_verifies_it() {
        let reconciled = reconcile(
            platform(STANDARD_BT709, TRANSFER_SDR_CODE, RANGE_LIMITED),
            Some(&signal(PRIMARIES_BT709, 1, false)),
        );
        assert!(reconciled.complete);
        assert!(!reconciled.conflict);
        assert_eq!(
            reconciled.colour,
            Colour {
                standard: Some(STANDARD_BT709),
                transfer: Some(TRANSFER_SDR_CODE),
                range: Some(RANGE_LIMITED),
                matrix: Some(1),
            }
        );
    }

    #[test]
    fn a_bitstream_transfer_that_disagrees_with_the_platform_is_a_conflict() {
        let reconciled = reconcile(
            platform(STANDARD_BT2020, TRANSFER_PQ_CODE, RANGE_LIMITED),
            Some(&signal(PRIMARIES_BT2020, TRANSFER_HLG, false)),
        );
        assert!(reconciled.conflict);
        assert!(reconciled.complete);
    }

    #[test]
    fn a_range_that_disagrees_with_the_platform_is_a_conflict() {
        let reconciled = reconcile(
            platform(STANDARD_BT709, TRANSFER_SDR_CODE, RANGE_FULL),
            Some(&signal(PRIMARIES_BT709, 1, false)),
        );
        assert!(reconciled.conflict);
    }

    #[test]
    fn unspecified_bitstream_fields_are_not_evidence_and_do_not_conflict() {
        let reconciled = reconcile(
            platform(STANDARD_BT709, TRANSFER_SDR_CODE, RANGE_LIMITED),
            Some(&signal(PRIMARIES_UNSPECIFIED, TRANSFER_UNSPECIFIED, false)),
        );
        assert!(!reconciled.complete);
        assert!(!reconciled.conflict);
        assert_eq!(
            reconciled.colour.transfer,
            Some(TRANSFER_SDR_CODE),
            "the platform value stays when the bitstream is silent"
        );
    }

    #[test]
    fn platform_tags_without_a_bitstream_signal_are_not_verified() {
        let reconciled = reconcile(
            platform(STANDARD_BT709, TRANSFER_SDR_CODE, RANGE_LIMITED),
            None,
        );
        assert!(!reconciled.complete);
        assert!(!reconciled.conflict);
    }

    #[test]
    fn a_missing_platform_value_is_filled_from_the_bitstream_without_conflict() {
        let reconciled = reconcile(Colour::default(), Some(&signal(PRIMARIES_BT709, 1, false)));
        assert!(reconciled.complete);
        assert!(!reconciled.conflict);
        assert_eq!(reconciled.colour.standard, Some(STANDARD_BT709));
    }

    #[test]
    fn an_unmapped_bitstream_primaries_code_conflicts_with_a_tagged_platform_standard() {
        let reconciled = reconcile(
            platform(STANDARD_BT709, TRANSFER_SDR_CODE, RANGE_LIMITED),
            Some(&signal(4, 1, false)),
        );
        assert_eq!(reconciled.colour.standard, Some(UNMAPPED));
        assert!(reconciled.conflict);
    }
}
