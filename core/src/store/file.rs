use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use super::error::StoreError;

const MAX_FILE_BYTES: u64 = 64 << 20;

pub fn read_capped(path: &Path) -> Result<Vec<u8>, StoreError> {
    let file = File::open(path).map_err(open_error)?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(StoreError::TooLarge);
    }
    Ok(bytes)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    TempCreated,
    TempWritten,
    Renamed,
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    write_atomic_with(path, bytes, |_| Ok(()))
}

fn write_atomic_with(
    path: &Path,
    bytes: &[u8],
    checkpoint: impl Fn(Step) -> io::Result<()>,
) -> Result<(), StoreError> {
    let temp = temp_path(path);
    let result = write_and_replace(&temp, path, bytes, &checkpoint);
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

pub fn rename_if_present(from: &Path, to: &Path) -> Result<(), StoreError> {
    match fs::rename(from, to) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

fn write_and_replace(
    temp: &Path,
    path: &Path,
    bytes: &[u8],
    checkpoint: &impl Fn(Step) -> io::Result<()>,
) -> Result<(), StoreError> {
    write_synced(temp, bytes, checkpoint)?;
    fs::rename(temp, path)?;
    checkpoint(Step::Renamed)?;
    let parent = path.parent().unwrap_or(Path::new("."));
    File::open(parent)?.sync_all()?;
    Ok(())
}

fn write_synced(
    path: &Path,
    bytes: &[u8],
    checkpoint: &impl Fn(Step) -> io::Result<()>,
) -> io::Result<()> {
    let mut file = File::create(path)?;
    checkpoint(Step::TempCreated)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    checkpoint(Step::TempWritten)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".tmp");
    PathBuf::from(name)
}

fn open_error(error: io::Error) -> StoreError {
    match error.kind() {
        ErrorKind::NotFound => StoreError::NotFound,
        _ => StoreError::Io(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_replace_never_exposes_a_partial_file() {
        let dir = std::env::temp_dir().join(format!("framewell-atomic-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("create scratch dir");
        let path = dir.join("project.json");
        let cases: [(Step, &[u8]); 3] = [
            (Step::TempCreated, b"old"),
            (Step::TempWritten, b"old"),
            (Step::Renamed, b"new"),
        ];

        for (interrupted_at, expected) in cases {
            fs::write(&path, b"old").expect("seed the previous file");
            let result = write_atomic_with(&path, b"new", |step| {
                if step == interrupted_at {
                    Err(io::Error::other("power lost"))
                } else {
                    Ok(())
                }
            });
            assert!(result.is_err());
            assert_eq!(fs::read(&path).expect("read project"), expected);
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
