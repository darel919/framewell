use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

const BUFFER_BYTES: usize = 256 * 1024;

pub fn of_text(text: &str) -> String {
    of_bytes(text.as_bytes())
}

pub fn of_bytes(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

pub fn of_file(path: &str) -> Result<String, String> {
    of_file_path(Path::new(path))
}

pub fn of_file_path(path: &Path) -> Result<String, String> {
    of_reader(File::open(path).map_err(|e| e.to_string())?)
}

pub fn of_reader(mut file: impl Read) -> Result<String, String> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; BUFFER_BYTES];
    loop {
        let read = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
