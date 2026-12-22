//! Reading a small file whole, bounded, into a buffer that is erased when dropped: share
//! files, key files, the registry, certificates.

use std::io::Read;
use std::path::Path;

use zeroize::Zeroizing;

/// Reads the file at `path` if it holds at most `max` bytes. `Ok(None)` if it holds more;
/// `Err` if it cannot be opened or read.
///
/// The buffer is reserved for `max + 1` bytes before reading, so it never reallocates and
/// leaves no copy of the content behind; the read stops at `max + 1` bytes even if the file
/// grows meanwhile.
///
/// # Errors
/// The [`std::io::Error`] of opening or reading the file.
pub fn read_bounded(path: &Path, max: usize) -> std::io::Result<Option<Zeroizing<Vec<u8>>>> {
    let limit = max.saturating_add(1);
    let mut bytes = Zeroizing::new(Vec::with_capacity(limit));
    std::fs::File::open(path)?
        .take(u64::try_from(limit).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)?;
    Ok((bytes.len() <= max).then_some(bytes))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn reads_up_to_the_bound_and_refuses_beyond() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        std::fs::write(&path, b"abcd").unwrap();
        let read = read_bounded(&path, 4).unwrap().unwrap();
        assert_eq!(read.as_slice(), b"abcd");
        assert!(read.capacity() >= 5);
        assert_eq!(read_bounded(&path, 3).unwrap(), None);
        assert_eq!(read_bounded(&path, 0).unwrap(), None);
        std::fs::write(&path, b"").unwrap();
        assert_eq!(read_bounded(&path, 0).unwrap().unwrap().as_slice(), b"");
        assert!(read_bounded(&dir.path().join("missing"), 4).is_err());
    }
}
