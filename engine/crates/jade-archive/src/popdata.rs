//! Structural identification and the PC GOG POPData index.
use crate::{Error, Limits, Result};
use std::io::{Read, Seek, SeekFrom};

/// A BIG version is a declaration, not a guarantee of table support or provenance.
#[derive(Debug, PartialEq, Eq)]
pub enum Container {
    Big(u32),
    PopData,
}

/// Probe from byte zero. BIG requires its signature and fixed header; open
/// with BigArchive to check its layout. POPData lacks a magic value, so the
/// probe validates the whole index. The final stream position is unspecified.
pub fn identify<R: Read + Seek>(mut reader: R, limits: Limits) -> Result<Container> {
    reader.rewind()?;
    let mut tag = [0; 4];
    reader.read_exact(&mut tag)?;
    if tag == *b"BIG\0" {
        let mut version = [0; 4];
        reader.read_exact(&mut version)?;
        reader.read_exact(&mut [0; 60])?;
        return Ok(Container::Big(u32::from_le_bytes(version)));
    }
    PopIndex::with_limits(reader, limits)?;
    Ok(Container::PopData)
}

/// A display name is untrusted metadata, never a filesystem destination.
#[derive(Debug)]
pub struct PopEntry {
    pub entry_offset: u32,
    pub data_offset: u32,
    pub length: u32,
    pub unknown: u32,
    /// Includes the final NUL byte.
    pub name_bytes: u32,
    pub name: String,
    /// Absolute start of the stored range.
    pub start: u64,
}

/// Index only. There is no BIG key, folder table or payload decoder here.
#[derive(Debug)]
pub struct PopIndex {
    pub table_bytes: u32,
    pub entries: Vec<PopEntry>,
}

/// Read stored POPData ranges by zero-based table ordinal.
/// Keep the underlying bytes stable while the archive is open.
pub struct PopArchive<R> {
    reader: R,
    index: PopIndex,
    stored_bytes: usize,
}

impl<R: Read + Seek> PopArchive<R> {
    /// Validate the index once and retain the same stream for content reads.
    pub fn with_limits(mut reader: R, limits: Limits) -> Result<Self> {
        let index = PopIndex::with_limits(&mut reader, limits)?;
        Ok(Self {
            reader,
            index,
            stored_bytes: limits.stored_bytes,
        })
    }

    /// The table and absolute ranges used by this reader.
    pub fn index(&self) -> &PopIndex {
        &self.index
    }

    /// Return the entire indexed range without stripping a header or decoding it.
    /// The stored byte budget applies separately to each call.
    pub fn read_stored(&mut self, ordinal: usize) -> Result<Vec<u8>> {
        let entry = self
            .index
            .entries
            .get(ordinal)
            .ok_or(Error::Invalid("unknown POPData ordinal"))?;
        if entry.length as usize > self.stored_bytes {
            return Err(Error::Limit("stored bytes"));
        }
        self.reader.seek(SeekFrom::Start(entry.start))?;
        let mut bytes = crate::buffer(u64::from(entry.length))?;
        self.reader.read_exact(&mut bytes)?;
        Ok(bytes)
    }
}

fn number(reader: &mut impl Read) -> Result<u32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

impl PopIndex {
    /// Select the observed nonempty, ASCII, NUL-terminated POPData layout.
    pub fn with_limits(mut reader: impl Read + Seek, limits: Limits) -> Result<Self> {
        let size = reader.seek(SeekFrom::End(0))?;
        reader.rewind()?;
        let table_bytes = number(&mut reader)?;
        if table_bytes == u32::from_le_bytes(*b"BIG\0") {
            return Err(Error::Unsupported("BIG signature in POPData index".into()));
        }
        let base = 4 + u64::from(table_bytes);
        if table_bytes < 22 || base > size {
            return Err(Error::Invalid("invalid POPData table extent"));
        }
        if table_bytes as usize > limits.table_bytes {
            return Err(Error::Limit("POPData table bytes"));
        }
        let mut remaining = table_bytes;
        let mut entries = Vec::new();
        while remaining != 0 {
            if remaining < 20 {
                return Err(Error::Invalid("short POPData record"));
            }
            if entries.len() >= limits.entries {
                return Err(Error::Limit("POPData entry count"));
            }
            let entry_offset = number(&mut reader)?;
            let data_offset = number(&mut reader)?;
            let length = number(&mut reader)?;
            let unknown = number(&mut reader)?;
            let name_bytes = number(&mut reader)?;
            remaining -= 20;
            if name_bytes < 2 || name_bytes > remaining {
                return Err(Error::Invalid("invalid POPData name length"));
            }
            remaining -= name_bytes;
            // Each term is at most u32::MAX plus the four-byte table prefix.
            let start = base + u64::from(data_offset);
            if start + u64::from(length) > size {
                return Err(Error::Invalid("POPData range outside archive"));
            }
            let mut raw = Vec::new();
            raw.try_reserve_exact(name_bytes as usize)?;
            raw.resize(name_bytes as usize, 0);
            reader.read_exact(&mut raw)?;
            if raw.pop() != Some(0) || !raw.iter().all(|b| (32..=126).contains(b)) {
                return Err(Error::Invalid("invalid POPData name"));
            }
            let name = String::from_utf8(raw).map_err(|_| Error::Invalid("POPData encoding"))?;
            entries.try_reserve(1)?;
            entries.push(PopEntry {
                entry_offset,
                data_offset,
                length,
                unknown,
                name_bytes,
                name,
                start,
            });
        }
        Ok(Self {
            table_bytes,
            entries,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    fn sample() -> Vec<u8> {
        let mut a = Vec::new();
        for x in [22u32, 99, 0, 1, 7, 2] {
            a.extend(x.to_le_bytes());
        }
        a.extend(b"a\0x");
        a
    }
    fn open(a: &[u8]) -> Result<PopIndex> {
        PopIndex::with_limits(Cursor::new(a), Limits::default())
    }
    #[test]
    fn separates_signature_from_support() {
        let mut a = [0; 68];
        a[..4].copy_from_slice(b"BIG\0");
        for v in [34u32, 37, 38, 99] {
            a[4..8].copy_from_slice(&v.to_le_bytes());
            assert_eq!(
                identify(Cursor::new(a), Limits::default()).unwrap(),
                Container::Big(v)
            );
            assert!(open(&a).is_err());
            assert!(crate::BigArchive::new(Cursor::new(a)).is_err());
        }
        for i in 0..68 {
            assert!(identify(Cursor::new(&a[..i]), Limits::default()).is_err());
        }
        a[0] = 0;
        assert!(identify(Cursor::new(a), Limits::default()).is_err());
    }
    #[test]
    fn indexes_without_a_count_or_big_key() {
        let a = sample();
        assert_eq!(
            identify(Cursor::new(&a), Limits::default()).unwrap(),
            Container::PopData
        );
        assert!(crate::BigArchive::new(Cursor::new(&a)).is_err());
        let index = open(&a).unwrap();
        let e = &index.entries[0];
        assert_eq!(
            (e.start, e.entry_offset, e.unknown, e.name.as_str()),
            (26, 99, 7, "a")
        );
    }
    #[test]
    fn rejects_truncation_and_invalid_ranges() {
        let a = sample();
        for i in 0..a.len() {
            assert!(open(&a[..i]).is_err());
        }
        for (at, value) in [
            (0, 0),
            (0, 23),
            (0, u32::MAX),
            (8, u32::MAX),
            (12, u32::MAX),
            (20, 1),
            (20, u32::MAX),
        ] {
            let mut b = a.clone();
            b[at..at + 4].copy_from_slice(&value.to_le_bytes());
            assert!(open(&b).is_err());
        }
    }
    #[test]
    fn bounds_names_and_budgets() {
        for (at, x) in [(24, 0), (24, 255), (25, 1)] {
            let mut b = sample();
            b[at] = x;
            assert!(open(&b).is_err());
        }
        for (entries, table_bytes) in [(0, 22), (1, 21)] {
            assert!(matches!(
                identify(
                    Cursor::new(sample()),
                    Limits {
                        entries,
                        table_bytes,
                        ..Limits::default()
                    }
                ),
                Err(Error::Limit(_))
            ));
        }
    }

    #[test]
    fn reads_complete_ranges_by_local_ordinal() {
        let mut bytes = sample();
        bytes[12..16].copy_from_slice(&4u32.to_le_bytes());
        bytes.truncate(26);
        bytes.extend(b"DDS ");
        let mut archive = PopArchive::with_limits(
            Cursor::new(&bytes),
            Limits {
                stored_bytes: 4,
                ..Limits::default()
            },
        )
        .unwrap();
        assert_eq!(archive.index().entries[0].start, 26);
        assert!(archive.read_stored(usize::MAX).is_err());
        assert_eq!(archive.read_stored(0).unwrap(), b"DDS ");
        assert_eq!(archive.read_stored(0).unwrap(), b"DDS ");
        let mut limited = PopArchive::with_limits(
            Cursor::new(bytes),
            Limits {
                stored_bytes: 3,
                ..Limits::default()
            },
        )
        .unwrap();
        assert!(matches!(limited.read_stored(0), Err(Error::Limit(_))));
    }

    #[test]
    fn propagates_content_io_failures() {
        struct Stream(Cursor<Vec<u8>>);
        impl Read for Stream {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                self.0.read(buf)
            }
        }
        impl Seek for Stream {
            fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
                if pos == SeekFrom::Start(26) {
                    return Err(std::io::Error::other("seek failed"));
                }
                self.0.seek(pos)
            }
        }
        let mut blocked =
            PopArchive::with_limits(Stream(Cursor::new(sample())), Limits::default()).unwrap();
        assert!(matches!(blocked.read_stored(0), Err(Error::Io(_))));
        let mut short = PopArchive::with_limits(Cursor::new(sample()), Limits::default()).unwrap();
        short.reader.get_mut().pop();
        assert!(matches!(short.read_stored(0), Err(Error::Io(_))));
    }
}
