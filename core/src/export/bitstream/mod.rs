mod av1;
mod avc;
mod bits;
mod hevc;

pub use crate::model::ColourSignal as Signal;
use bits::{Bits, rbsp};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    pub profile: u8,
    pub depth: u8,
    pub subsampling: u8,
    pub signal: Signal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chroma_siting: Option<String>,
}

impl Header {
    pub fn yuv(profile: u8, subsampling: u32, depth: u32) -> Option<Self> {
        Some(Self {
            profile,
            depth: u8::try_from(depth).ok()?,
            subsampling: u8::try_from(subsampling).ok()?,
            signal: Signal::default(),
            chroma_siting: None,
        })
    }
}

pub fn apply_vui(header: &mut Header, bits: &mut Bits<'_>) -> Option<()> {
    let mut signal = Signal::default();
    if bits.flag()? && bits.take(8)? == 255 {
        bits.skip(32)?;
    }
    if bits.flag()? {
        bits.skip(1)?;
    }
    if bits.flag()? {
        bits.skip(3)?;
        signal.full_range = Some(bits.flag()?);
        if bits.flag()? {
            signal.primaries = Some(bits.take(8)? as u16);
            signal.transfer = Some(bits.take(8)? as u16);
            signal.matrix = Some(bits.take(8)? as u16);
        }
    }
    header.signal = signal;
    header.chroma_siting = chroma_siting(bits);
    Some(())
}

fn chroma_siting(bits: &mut Bits<'_>) -> Option<String> {
    if !bits.flag()? {
        return None;
    }
    let top = bits.ue()?;
    bits.ue()?;
    let name = match top {
        0 => "left",
        1 => "center",
        2 => "topLeft",
        3 => "top",
        4 => "bottomLeft",
        5 => "bottom",
        _ => return None,
    };
    Some(name.to_owned())
}

#[derive(Debug, Clone, Copy)]
pub enum Codec {
    Avc,
    Hevc,
    Av1,
}

#[derive(Default)]
pub struct Observations {
    pub headers: Vec<Header>,
    pub hdr_metadata: bool,
}

impl Observations {
    fn header(&mut self, header: Header) -> Option<()> {
        if !self.headers.contains(&header) {
            if self.headers.len() == 64 {
                return None;
            }
            self.headers.push(header);
        }
        Some(())
    }
}

impl Codec {
    pub fn mime(self) -> &'static str {
        match self {
            Self::Avc => "video/avc",
            Self::Hevc => "video/hevc",
            Self::Av1 => "video/av01",
        }
    }

    pub fn nal(self, bytes: &[u8], observations: &mut Observations) -> Option<()> {
        let first = *bytes.first()?;
        let (kind, sps, payload) = match self {
            Self::Avc => (first & 31, 7, bytes.get(1..)?),
            Self::Hevc => ((first >> 1) & 63, 33, bytes.get(2..)?),
            Self::Av1 => return None,
        };
        if kind == sps {
            let data = rbsp(payload);
            let header = match self {
                Self::Avc => avc::sps(&data),
                Self::Hevc => hevc::sps(&data),
                Self::Av1 => return None,
            }?;
            observations.header(header)?;
        } else if matches!((self, kind), (Self::Avc, 6) | (Self::Hevc, 39 | 40)) {
            observations.hdr_metadata |= sei(&rbsp(payload))?;
        }
        Some(())
    }

    pub fn obus(bytes: &[u8], observations: &mut Observations) -> Option<()> {
        av1::inspect(bytes, observations)
    }
}

fn sei(mut bytes: &[u8]) -> Option<bool> {
    let mut hdr = false;
    while !bytes
        .strip_prefix(&[0x80])
        .is_some_and(|tail| tail.iter().all(|&b| b == 0))
    {
        let kind = sei_number(&mut bytes)?;
        let size = sei_number(&mut bytes)?;
        let payload = bytes.get(..size)?;
        hdr |=
            matches!(kind, 137 | 144 | 147) || (kind == 4 && payload.starts_with(&[0xb5, 0, 0x3c]));
        bytes = bytes.get(size..)?;
    }
    Some(hdr)
}

fn sei_number(bytes: &mut &[u8]) -> Option<usize> {
    let mut number = 0usize;
    loop {
        let (&next, rest) = bytes.split_first()?;
        *bytes = rest;
        number = number.checked_add(usize::from(next))?;
        if next != 255 {
            return Some(number);
        }
    }
}
