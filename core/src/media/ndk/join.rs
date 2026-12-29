use super::extractor::Extractor;
use super::format::{Key, MediaFormat};
use super::mux::Mux;
use std::fs::File;
use std::os::fd::AsRawFd;

const KINDS: [&str; 2] = ["video/", "audio/"];

pub struct Group {
    pub offset_us: i64,
    pub files: Vec<String>,
}

pub fn join(output: &str, groups: &[Group]) -> Result<(), String> {
    let mut formats = Vec::with_capacity(KINDS.len());
    for prefix in KINDS {
        formats.push(first_format(groups, prefix)?);
    }
    let mut mux = Mux::create(output)?;
    let mut tracks = Vec::with_capacity(KINDS.len());
    for format in formats {
        tracks.push(format.map(|format| mux.track(&format)).transpose()?);
    }
    mux.start()?;
    for group in groups {
        copy_group(&mux, &tracks, group)?;
    }
    mux.finish()
}

fn first_format(groups: &[Group], prefix: &str) -> Result<Option<MediaFormat>, String> {
    for path in groups.iter().flat_map(|group| &group.files) {
        let part = Part::open(path)?;
        if let Some((_, format)) = find_track(&part.extractor, prefix)? {
            return Ok(Some(format));
        }
    }
    Ok(None)
}

fn copy_group(mux: &Mux, tracks: &[Option<usize>], group: &Group) -> Result<(), String> {
    let mut readers = Vec::new();
    for path in &group.files {
        for (prefix, track) in KINDS.iter().zip(tracks) {
            let Some(track) = *track else { continue };
            let part = Part::open(path)?;
            let Some((index, _)) = find_track(&part.extractor, prefix)? else {
                continue;
            };
            part.extractor.select_track(index)?;
            readers.push(Reader {
                part,
                track,
                offset_us: group.offset_us,
                buffer: Vec::new(),
            });
        }
    }
    while let Some(next) = earliest(&readers) {
        readers[next].copy(mux)?;
    }
    Ok(())
}

fn earliest(readers: &[Reader]) -> Option<usize> {
    readers
        .iter()
        .enumerate()
        .filter_map(|(index, reader)| reader.time().map(|time| (time, index)))
        .min()
        .map(|(_, index)| index)
}

fn find_track(extractor: &Extractor, prefix: &str) -> Result<Option<(usize, MediaFormat)>, String> {
    for index in 0..extractor.track_count() {
        let format = extractor.track_format(index)?;
        if format
            .get_string(Key::Mime)
            .is_some_and(|mime| mime.starts_with(prefix))
        {
            return Ok(Some((index, format)));
        }
    }
    Ok(None)
}

struct Part {
    extractor: Extractor,
    _file: File,
}

impl Part {
    fn open(path: &str) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| e.to_string())?;
        let length = file.metadata().map_err(|e| e.to_string())?.len();
        let extractor = Extractor::open(file.as_raw_fd(), 0, length as i64)?;
        Ok(Self {
            extractor,
            _file: file,
        })
    }
}

struct Reader {
    part: Part,
    track: usize,
    offset_us: i64,
    buffer: Vec<u8>,
}

impl Reader {
    fn time(&self) -> Option<i64> {
        let time = self.part.extractor.sample_time();
        (time >= 0).then_some(self.offset_us + time)
    }

    fn copy(&mut self, mux: &Mux) -> Result<(), String> {
        let extractor = &self.part.extractor;
        let time = self.time().ok_or("The joined sample has no time")?;
        let size = extractor.sample_size()?;
        self.buffer.resize(size, 0);
        if extractor.read_sample(&mut self.buffer) != size as isize {
            return Err(format!("Cannot read encoded sample at {time} us"));
        }
        mux.write(self.track, &self.buffer, time, extractor.sample_flags())?;
        extractor.advance();
        Ok(())
    }
}
