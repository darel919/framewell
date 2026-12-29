use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

const MAX_READ_BYTES: u64 = 64 * 1024 * 1024;

pub struct Window {
    file: File,
    start: u64,
    length: u64,
}

impl Window {
    pub fn open(path: &Path, start: u64, length: Option<u64>) -> Option<Self> {
        let file = File::open(path).ok()?;
        let size = file.metadata().ok()?.len();
        let length = match length {
            Some(length) => length,
            None => size.checked_sub(start)?,
        };
        (start.checked_add(length)? <= size).then_some(Self {
            file,
            start,
            length,
        })
    }

    pub fn length(&self) -> u64 {
        self.length
    }

    pub fn read(&mut self, range: Range<u64>) -> Option<Vec<u8>> {
        let size = range.end.checked_sub(range.start)?;
        if range.end > self.length || size > MAX_READ_BYTES {
            return None;
        }
        self.file
            .seek(SeekFrom::Start(self.start.checked_add(range.start)?))
            .ok()?;
        let mut bytes = vec![0; usize::try_from(size).ok()?];
        self.file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }
}
