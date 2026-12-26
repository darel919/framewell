use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

const BUFFER_BYTES: usize = 256 * 1024;
pub const MODEL_NAME: &str = "whisper_tiny_30s_i8.tflite";
pub const VOCAB_NAME: &str = "vocab.json";

pub struct ModelFile {
    pub name: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
}

pub static FILES: [ModelFile; 2] = [
    ModelFile {
        name: MODEL_NAME,
        url: "https://huggingface.co/litert-community/whisper-tiny/resolve/9d0bc311c487b282cd37dc846a0a75624e0bcd74/whisper_tiny_30s_i8.tflite",
        sha256: "6748ac565a228c4a00b18d11ea1e2fd7cead3db6fba94e3f0bf35756b13ba4a9",
        bytes: 41_116_288,
    },
    ModelFile {
        name: VOCAB_NAME,
        url: "https://huggingface.co/openai/whisper-tiny/resolve/169d4a4341b33bc18d8881c4b69c2e104e1cc0af/vocab.json",
        sha256: "8f680bba319e01a653d2e8a5dbc17a9157179e0576e6ce74ce0c06356c6e24f9",
        bytes: 835_550,
    },
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileStatus {
    pub name: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    pub ready: bool,
}

pub fn status(directory: &Path) -> Vec<FileStatus> {
    FILES
        .iter()
        .map(|file| FileStatus {
            name: file.name,
            url: file.url,
            bytes: file.bytes,
            ready: is_ready(file, &directory.join(file.name)),
        })
        .collect()
}

pub fn verify_named(name: &str, path: &Path) -> Result<(), String> {
    let file = FILES
        .iter()
        .find(|file| file.name == name)
        .ok_or_else(|| format!("{name} is not a speech model file"))?;
    verify(file, path)
}

fn is_ready(file: &ModelFile, path: &Path) -> bool {
    let size_matches = std::fs::metadata(path).is_ok_and(|meta| meta.len() == file.bytes);
    size_matches && verify(file, path).is_ok()
}

fn verify(file: &ModelFile, path: &Path) -> Result<(), String> {
    let digest = sha256_of(path)?;
    if digest == file.sha256 {
        Ok(())
    } else {
        Err(format!(
            "{} failed its checksum: expected {}, got {digest}",
            file.name, file.sha256
        ))
    }
}

fn sha256_of(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; BUFFER_BYTES];
    loop {
        let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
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
