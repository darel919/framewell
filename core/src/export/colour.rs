use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Standard {
    #[serde(rename = "BT709")]
    Bt709,
    #[serde(rename = "BT2020")]
    Bt2020,
    #[serde(rename = "OTHER")]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Transfer {
    #[serde(rename = "SDR")]
    Sdr,
    #[serde(rename = "HLG")]
    Hlg,
    #[serde(rename = "PQ")]
    Pq,
    #[serde(rename = "OTHER")]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColourTags {
    pub standard: Standard,
    pub transfer: Transfer,
}

impl ColourTags {
    fn is_hdr(self) -> bool {
        matches!(self.transfer, Transfer::Hlg | Transfer::Pq)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColourIssue {
    pub expected_hdr: bool,
    pub found: ColourTags,
}

pub fn first_issue(expected_hdr: bool, found: ColourTags) -> Option<ColourIssue> {
    let matches = if expected_hdr {
        found.transfer != Transfer::Sdr && found.standard != Standard::Bt709
    } else {
        !found.is_hdr()
    };
    (!matches).then_some(ColourIssue {
        expected_hdr,
        found,
    })
}
