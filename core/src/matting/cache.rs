use super::MASK_PIXELS;
use crate::model::BackgroundMatte;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MAGIC: &[u8; 8] = b"FWMAT001";
const DIGEST_CHARS: usize = 64;
const HEADER_BYTES: usize = MAGIC.len() + DIGEST_CHARS;
const RECORD_BYTES: usize = MASK_PIXELS + size_of::<u32>();
static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();

#[cfg(target_os = "android")]
pub(crate) fn configure(root: &Path) -> Result<(), String> {
    let directory = root.join("background-mattes");
    if DIRECTORY.get_or_init(|| directory.clone()) != &directory {
        return Err("The background mask cache directory has already been configured".into());
    }
    Ok(())
}

fn root() -> Result<&'static Path, String> {
    DIRECTORY
        .get()
        .map(PathBuf::as_path)
        .ok_or_else(|| "Background mask cache is unavailable".into())
}

pub(super) fn is_digest(key: &str) -> bool {
    key.len() == DIGEST_CHARS
        && key
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn cache_path(digest: &str) -> Result<PathBuf, String> {
    if !is_digest(digest) {
        return Err("Invalid background mask checksum".into());
    }
    Ok(root()?.join(format!("{digest}.matte")))
}

pub(super) struct Reader {
    file: File,
    count: usize,
}

impl Reader {
    pub(super) fn open(matte: &BackgroundMatte, count: usize) -> Result<Self, String> {
        Self::from_file(
            File::open(cache_path(&matte.mask_digest)?).map_err(io_error)?,
            matte,
            count,
        )
    }

    fn from_file(mut file: File, matte: &BackgroundMatte, count: usize) -> Result<Self, String> {
        let mut header = [0_u8; HEADER_BYTES];
        file.read_exact(&mut header).map_err(io_error)?;
        if !header.starts_with(MAGIC)
            || header.get(MAGIC.len()..) != Some(matte.source_key.as_bytes())
            || file.metadata().map_err(io_error)?.len()
                != (HEADER_BYTES + count * RECORD_BYTES) as u64
        {
            return Err("Background masks are incomplete or incompatible".into());
        }
        Ok(Self { file, count })
    }

    pub(super) fn mask_at(
        &mut self,
        index: usize,
        weight: f32,
    ) -> Result<[f32; MASK_PIXELS], String> {
        let first = self.read(index)?;
        let next = if index + 1 < self.count && weight > 0.0 {
            self.read(index + 1)?
        } else {
            first
        };
        let mut mask = [0.0; MASK_PIXELS];
        for ((value, first), next) in mask.iter_mut().zip(first).zip(next) {
            *value = (f32::from(first) * (1.0 - weight) + f32::from(next) * weight) / 255.0;
        }
        Ok(mask)
    }

    fn read(&mut self, index: usize) -> Result<[u8; MASK_PIXELS], String> {
        if index >= self.count {
            return Err("Background mask timestamp is outside the prepared source".into());
        }
        let offset = (HEADER_BYTES + index * RECORD_BYTES) as u64;
        self.file.seek(SeekFrom::Start(offset)).map_err(io_error)?;
        let mut checksum = [0; size_of::<u32>()];
        let mut bytes = [0; MASK_PIXELS];
        self.file.read_exact(&mut checksum).map_err(io_error)?;
        self.file.read_exact(&mut bytes).map_err(io_error)?;
        if u32::from_le_bytes(checksum) != crc32fast::hash(&bytes) {
            return Err("Background masks failed verification".into());
        }
        Ok(bytes)
    }
}

fn io_error(error: std::io::Error) -> String {
    error.to_string()
}

#[cfg(target_os = "android")]
pub(crate) use writer::Writer;

#[cfg(target_os = "android")]
mod writer {
    use super::super::STEP_US;
    use super::*;
    use crate::model::{Media, Us};
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    pub(crate) struct Writer {
        partial: PathBuf,
        file: File,
        source_key: String,
        count: usize,
        written: usize,
        previous: Vec<u8>,
        edge_delta: u64,
        edge_pixels: u64,
    }

    impl Writer {
        pub(crate) fn start(media: &Media, count: usize) -> Result<Self, String> {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let root = root()?;
            std::fs::create_dir_all(root).map_err(io_error)?;
            let partial = root.join(format!(
                "{}-{}.part",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let file = File::options()
                .create_new(true)
                .write(true)
                .open(&partial)
                .map_err(io_error)?;
            let mut writer = Self {
                partial,
                file,
                source_key: super::super::source_key(media),
                count,
                written: 0,
                previous: Vec::new(),
                edge_delta: 0,
                edge_pixels: 0,
            };
            writer.file.write_all(MAGIC).map_err(io_error)?;
            writer
                .file
                .write_all(writer.source_key.as_bytes())
                .map_err(io_error)?;
            Ok(writer)
        }

        pub(crate) fn next_time(&self) -> Result<Us, String> {
            if self.written >= self.count {
                return Err("All background masks are already prepared".into());
            }
            Ok(self.written as Us * STEP_US)
        }

        pub(crate) fn append(&mut self, values: &[f32]) -> Result<(), String> {
            self.next_time()?;
            let mask = super::super::pixels::smooth(values, &self.previous)?;
            self.measure_edge(&mask);
            self.file
                .write_all(&crc32fast::hash(&mask).to_le_bytes())
                .map_err(io_error)?;
            self.file.write_all(&mask).map_err(io_error)?;
            self.previous = mask;
            self.written += 1;
            Ok(())
        }

        fn measure_edge(&mut self, mask: &[u8]) {
            let edge = 26..=229;
            for (&last, &next) in self.previous.iter().zip(mask) {
                if edge.contains(&last) || edge.contains(&next) {
                    self.edge_delta += u64::from(last.abs_diff(next));
                    self.edge_pixels += 1;
                }
            }
        }

        pub(crate) fn finish(&self) -> Result<(BackgroundMatte, Option<f64>), String> {
            if self.written != self.count {
                return Err("Background mask generation is incomplete".into());
            }
            self.file.sync_all().map_err(io_error)?;
            let digest = crate::export::digest::of_file_path(&self.partial)?;
            std::fs::rename(&self.partial, cache_path(&digest)?).map_err(io_error)?;
            let matte = BackgroundMatte {
                source_key: self.source_key.clone(),
                mask_digest: digest,
            };
            let flicker = (self.edge_pixels > 0)
                .then(|| self.edge_delta as f64 / (255.0 * self.edge_pixels as f64));
            Ok((matte, flicker))
        }
    }

    impl Drop for Writer {
        fn drop(&mut self) {
            std::fs::remove_file(&self.partial).ok();
        }
    }
}
