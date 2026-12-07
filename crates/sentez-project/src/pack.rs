//! Single-file executables: `[player exe][payload][payload length: u64 LE][MAGIC]`.
//!
//! No installer, no Roblox: the player reads its own trailer at startup. The same layout is
//! what Steam / itch.io builds ship (see docs/DISTRIBUTION.md).

use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

const MAGIC: &[u8; 8] = b"SNPACK01";

/// Copies `player_exe` to `out` and appends `payload` (a `.snplace` JSON document).
pub fn build_executable(player_exe: &Path, payload: &[u8], out: &Path) -> io::Result<()> {
    let mut data = fs::read(player_exe)?;
    // Re-packing an already packed player replaces its payload.
    if let Some(len) = trailer_len(&data) {
        data.truncate(data.len() - len - 16);
    }
    data.extend_from_slice(payload);
    data.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    data.extend_from_slice(MAGIC);
    fs::write(out, &data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(out, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn trailer_len(data: &[u8]) -> Option<usize> {
    if data.len() < 16 || &data[data.len() - 8..] != MAGIC {
        return None;
    }
    let len = u64::from_le_bytes(data[data.len() - 16..data.len() - 8].try_into().ok()?) as usize;
    (len + 16 <= data.len()).then_some(len)
}

/// Payload appended to `exe`, if any. Reads only the tail, so startup stays instant.
pub fn read_payload(exe: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut f = fs::File::open(exe)?;
    let size = f.metadata()?.len();
    if size < 16 {
        return Ok(None);
    }
    let mut tail = [0u8; 16];
    f.seek(SeekFrom::Start(size - 16))?;
    f.read_exact(&mut tail)?;
    if &tail[8..] != MAGIC {
        return Ok(None);
    }
    let len = u64::from_le_bytes(tail[..8].try_into().expect("8 bytes"));
    if len + 16 > size {
        return Ok(None);
    }
    f.seek(SeekFrom::Start(size - 16 - len))?;
    let mut buf = vec![0u8; len as usize];
    f.read_exact(&mut buf)?;
    Ok(Some(buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_roundtrips_and_repacks() {
        let dir = std::env::temp_dir().join(format!("sentez-pack-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("player");
        fs::write(&exe, b"fake-exe-bytes").unwrap();
        let out = dir.join("game");
        build_executable(&exe, b"hello", &out).unwrap();
        assert_eq!(read_payload(&out).unwrap().unwrap(), b"hello");
        assert!(read_payload(&exe).unwrap().is_none());
        let out2 = dir.join("game2");
        build_executable(&out, b"second", &out2).unwrap();
        assert_eq!(read_payload(&out2).unwrap().unwrap(), b"second");
        assert_eq!(fs::metadata(&out2).unwrap().len(), 14 + 6 + 16);
    }
}
