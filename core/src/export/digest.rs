use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;

const BUFFER_BYTES: usize = 256 * 1024;

pub fn of_text(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))
}

pub fn of_file(path: &str) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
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
