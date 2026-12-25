use serde::Serialize;

use super::Failure;
use super::manifest::{MANIFEST_NAME, is_known};

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_entries: usize,
    pub max_entry_bytes: u64,
    pub max_total_bytes: u64,
    pub max_manifest_bytes: u64,
    pub reserve_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_entries: 1024,
            max_entry_bytes: 16 << 30,
            max_total_bytes: 128 << 30,
            max_manifest_bytes: 1 << 20,
            reserve_bytes: 256 << 20,
        }
    }
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Ceiling {
    pub max_bytes: u64,
    pub failure: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Allowance {
    pub ceilings: Vec<Ceiling>,
    pub min_free_bytes: u64,
}

pub fn allow_entry(
    limits: &Limits,
    name: &str,
    seen: &[String],
    copied_bytes: u64,
) -> Result<Allowance, Failure> {
    let repeated = seen.iter().any(|earlier| earlier == name);
    if name == MANIFEST_NAME {
        if repeated {
            return Err(Failure::NotAnArchive);
        }
        return Ok(Allowance {
            ceilings: vec![Ceiling {
                max_bytes: limits.max_manifest_bytes,
                failure: Failure::InvalidManifest.code(),
            }],
            min_free_bytes: 0,
        });
    }
    if !is_known(name) {
        return Err(Failure::UnsafeEntry);
    }
    if repeated {
        return Err(Failure::NotAnArchive);
    }
    let files = seen.iter().filter(|earlier| *earlier != MANIFEST_NAME);
    if files.count() >= limits.max_entries {
        return Err(Failure::TooManyEntries);
    }
    Ok(Allowance {
        ceilings: size_ceilings(limits, copied_bytes),
        min_free_bytes: limits.reserve_bytes,
    })
}

pub fn allow_source(
    limits: &Limits,
    count: usize,
    copied_bytes: u64,
) -> Result<Allowance, Failure> {
    if count > limits.max_entries {
        return Err(Failure::TooManyEntries);
    }
    Ok(Allowance {
        ceilings: size_ceilings(limits, copied_bytes),
        min_free_bytes: 0,
    })
}

fn size_ceilings(limits: &Limits, copied_bytes: u64) -> Vec<Ceiling> {
    vec![
        Ceiling {
            max_bytes: limits.max_entry_bytes,
            failure: "entryTooLarge",
        },
        Ceiling {
            max_bytes: limits.max_total_bytes.saturating_sub(copied_bytes),
            failure: "archiveTooLarge",
        },
    ]
}
