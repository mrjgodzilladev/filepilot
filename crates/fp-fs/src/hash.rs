use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use fp_domain::ContentHash;

/// Hash BLAKE3 do conteúdo de um arquivo, lendo do início e restaurando a posição.
pub fn hash_file(file: &mut File) -> std::io::Result<ContentHash> {
    file.seek(SeekFrom::Start(0))?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0_u8; 256 * 1024];
    let mut size = 0_u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        size += n as u64;
    }
    file.seek(SeekFrom::Start(0))?;
    Ok(ContentHash::blake3(
        hasher.finalize().to_hex().to_string(),
        size,
    ))
}
