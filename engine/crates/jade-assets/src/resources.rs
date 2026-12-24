//! On-demand access to the measured PC GOG resource families.
//! No prepared scene, global registry, reference guessing or caching.

use jade_archive::{BigArchive, PopArchive};
use std::io::{Read, Seek};
use std::ops::Range;

/// Caller-verified SHA-256 of a stable archive. The reader does not hash it.
pub type Digest = [u8; 32];

/// A local selector only has meaning together with its archive digest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    Big { archive: Digest, key: u32 },
    PopData { archive: Digest, ordinal: usize },
}

/// A reader bound to its declared source for its entire lifetime.
pub struct Source<A> {
    archive: Digest,
    reader: A,
}

impl<A> Source<A> {
    pub fn new(archive: Digest, reader: A) -> Self {
        Self { archive, reader }
    }
}

/// An owned read. Stored ranges are absolute, half-open and exclude BIG size words.
pub struct Content {
    origin: Origin,
    stored: Range<u64>,
    bytes: Vec<u8>,
}

impl<R: Read + Seek> Source<BigArchive<R>> {
    /// Require a full key and a complete envelope. Only a missing key yields None.
    pub fn framed(&mut self, key: u32) -> jade_archive::Result<Option<Content>> {
        let Some(e) = self.reader.entry(key) else {
            return Ok(None);
        };
        let stored = e.offset..e.offset + u64::from(e.stored_len);
        Ok(Some(Content {
            origin: Origin::Big {
                archive: self.archive,
                key,
            },
            stored,
            bytes: self.reader.read_framed(key)?,
        }))
    }
}

impl<R: Read + Seek> Source<PopArchive<R>> {
    /// Read the exact range by local ordinal, without interpreting a name or header.
    pub fn pop(&mut self, ordinal: usize) -> jade_archive::Result<Option<Content>> {
        let Some(e) = self.reader.index().entries.get(ordinal) else {
            return Ok(None);
        };
        let stored = e.start..e.start + u64::from(e.length);
        Ok(Some(Content {
            origin: Origin::PopData {
                archive: self.archive,
                ordinal,
            },
            stored,
            bytes: self.reader.read_stored(ordinal)?,
        }))
    }
}

/// Failure to construct a complete index. No partial records escape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexError {
    Unsupported,
    Invalid,
    Limit,
}

/// One validated occurrence. Its header offset distinguishes duplicate keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Record {
    key: u32,
    start: usize,
    end: usize,
}

/// Payload and identity borrowed together from a single indexed stream.
#[derive(Debug, Clone, Copy)]
pub struct Object<'a> {
    pub parent: Origin,
    pub key: u32,
    pub header: usize,
    pub bytes: &'a [u8],
}

/// Complete stream index in file order. No order-based tie breaking.
pub struct Bundle {
    content: Content,
    records: Vec<Record>,
}

/// A decision for one exact local key. Ambiguous counts all occurrences.
#[derive(Debug)]
pub enum Resolution<'a> {
    Unique(Object<'a>),
    Missing,
    Ambiguous(usize),
    MissingContext,
}

impl Content {
    pub fn origin(&self) -> Origin {
        self.origin
    }
    pub fn stored_range(&self) -> Range<u64> {
        self.stored.clone()
    }
    /// Decoded bytes for BIG, stored bytes for POPData.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Parse only the measured little-endian 12-byte record variant.
    /// The caller sets the maximum record count per stream.
    pub fn index(self, max_records: usize) -> Result<Bundle, IndexError> {
        if !matches!(self.origin, Origin::Big { .. }) {
            return Err(IndexError::Unsupported);
        }
        if self.bytes.is_empty() {
            return Err(IndexError::Invalid);
        }
        let mut records = Vec::new();
        let mut rest = self.bytes.as_slice();
        while !rest.is_empty() {
            let (header, tail) = rest.split_at_checked(12).ok_or(IndexError::Invalid)?;
            let word = |i: usize| {
                u32::from_le_bytes([header[i], header[i + 1], header[i + 2], header[i + 3]])
            };
            if word(4) != 0xeeff_c099 {
                return Err(IndexError::Unsupported);
            }
            let len = usize::try_from(word(0)).map_err(|_| IndexError::Invalid)?;
            rest = tail.get(len..).ok_or(IndexError::Invalid)?;
            if records.len() >= max_records {
                return Err(IndexError::Limit);
            }
            records.try_reserve(1).map_err(|_| IndexError::Limit)?;
            records.push(Record {
                key: word(8),
                start: self.bytes.len() - tail.len(),
                end: self.bytes.len() - rest.len(),
            });
        }
        Ok(Bundle {
            content: self,
            records,
        })
    }
}

impl Bundle {
    /// All occurrences, including empty ones. Offsets refer to decoded bytes.
    pub fn objects(&self) -> impl ExactSizeIterator<Item = Object<'_>> {
        self.records.iter().map(|r| Object {
            parent: self.content.origin,
            key: r.key,
            header: r.start - 12,
            bytes: &self.content.bytes[r.start..r.end],
        })
    }

    /// The caller must supply the intended parent. There is no cross-stream fallback.
    pub fn resolve(context: Option<&Self>, key: u32) -> Resolution<'_> {
        let Some(bundle) = context else {
            return Resolution::MissingContext;
        };
        let mut matches = bundle.objects().filter(|o| o.key == key);
        let Some(first) = matches.next() else {
            return Resolution::Missing;
        };
        match matches.count() {
            0 => Resolution::Unique(first),
            more => Resolution::Ambiguous(1 + more),
        }
    }
}

/// Failures specific to a request for the ordinary PC GOG WOW variant.
#[derive(Debug)]
pub enum WowError {
    Archive(jade_archive::Error),
    Index(IndexError),
    Unsupported,
    /// The projected BIG key exists but its first record has a different identity.
    RootMismatch {
        candidate: u32,
        actual: u32,
    },
    Ambiguous(usize),
}

impl std::fmt::Display for WowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Archive(e) => write!(f, "WOW archive read: {e}"),
            Self::Index(e) => write!(f, "WOW index: {e:?}"),
            Self::Unsupported => f.write_str("unsupported WOW variant"),
            Self::RootMismatch { candidate, actual } => {
                write!(f, "BIG {candidate:08X} has root {actual:08X}")
            }
            Self::Ambiguous(n) => write!(f, "WOW root occurs {n} times"),
        }
    }
}
impl std::error::Error for WowError {}

fn wow_candidate(root: u32) -> Result<u32, WowError> {
    if matches!(root, 0 | u32::MAX | 0xff40_0000 | 0xff80_0000) || matches!(root >> 24, 0xfd | 0xfe)
    {
        return Err(WowError::Unsupported);
    }
    Ok(0xff00_0000 | ((root >> 8) & 0x000f_0000) | (root & 0xffff))
}

impl<R: Read + Seek> Source<BigArchive<R>> {
    /// Request a full internal WOW root using the measured ordinary branch only.
    /// The projected external key is lossy. Never accept it without checking
    /// the first record, its tag and uniqueness in the decoded bundle.
    /// None means the external candidate was absent. No replacement search.
    pub fn wow(&mut self, root: u32, max_records: usize) -> Result<Option<Bundle>, WowError> {
        let key = wow_candidate(root)?;
        self.framed(key)
            .map_err(WowError::Archive)?
            .map(|c| {
                c.index(max_records)
                    .map_err(WowError::Index)?
                    .verify_root(root)
            })
            .transpose()
    }
}

impl Bundle {
    /// Retain the complete outer identity and archive range after indexing.
    pub fn content(&self) -> &Content {
        &self.content
    }

    fn verify_root(self, root: u32) -> Result<Self, WowError> {
        let first = self
            .objects()
            .next()
            .ok_or(WowError::Index(IndexError::Invalid))?;
        let Origin::Big { key, .. } = first.parent else {
            return Err(WowError::Unsupported);
        };
        if first.key != root {
            return Err(WowError::RootMismatch {
                candidate: key,
                actual: first.key,
            });
        }
        if !first.bytes.starts_with(b".wow") {
            return Err(WowError::Unsupported);
        }
        if let Resolution::Ambiguous(n) = Self::resolve(Some(&self), root) {
            return Err(WowError::Ambiguous(n));
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    fn content(key: u32, bytes: Vec<u8>) -> Content {
        Content {
            origin: Origin::Big {
                archive: [1; 32],
                key,
            },
            stored: 4..8,
            bytes,
        }
    }
    fn row(key: u32, body: &[u8]) -> Vec<u8> {
        let mut b = (body.len() as u32).to_le_bytes().to_vec();
        b.extend(0xeeff_c099u32.to_le_bytes());
        b.extend(key.to_le_bytes());
        b.extend(body);
        b
    }
    #[test]
    fn exact_key_requires_context() {
        let a = content(1, row(0xff000cb9, b"")).index(1).unwrap();
        let b = content(2, row(0xff000cb9, b"x")).index(1).unwrap();
        assert!(matches!(
            Bundle::resolve(None, 0xff000cb9),
            Resolution::MissingContext
        ));
        assert!(matches!(
            Bundle::resolve(Some(&a), 0xff020cb9),
            Resolution::Missing
        ));
        let Resolution::Unique(x) = Bundle::resolve(Some(&a), 0xff000cb9) else {
            panic!()
        };
        let Resolution::Unique(y) = Bundle::resolve(Some(&b), 0xff000cb9) else {
            panic!()
        };
        assert_ne!(x.parent, y.parent);
        assert!(x.bytes.is_empty());
        assert_eq!(y.bytes, b"x");
    }
    #[test]
    fn keeps_all_occurrences() {
        let bytes = [row(7, b"a"), row(7, b"a"), row(7, b"b")].concat();
        assert!(matches!(
            content(1, bytes.clone()).index(2),
            Err(IndexError::Limit)
        ));
        let b = content(1, bytes).index(3).unwrap();
        assert!(matches!(
            Bundle::resolve(Some(&b), 7),
            Resolution::Ambiguous(3)
        ));
        assert_eq!(
            b.objects().map(|x| x.header).collect::<Vec<_>>(),
            [0, 13, 26]
        );
    }
    #[test]
    fn rejects_incomplete_and_unknown_layouts() {
        let mut b = row(1, b"abc");
        for end in 0..b.len() {
            assert!(matches!(
                content(0, b[..end].to_vec()).index(1),
                Err(IndexError::Invalid)
            ));
        }
        b[..4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(matches!(
            content(0, b.clone()).index(1),
            Err(IndexError::Invalid)
        ));
        b[4] = 0;
        assert!(matches!(
            content(0, b).index(1),
            Err(IndexError::Unsupported)
        ));
        assert!(matches!(
            content(0, [row(1, b""), vec![0]].concat()).index(2),
            Err(IndexError::Invalid)
        ));
    }
    #[test]
    fn local_ordinal_and_reader_errors() {
        let mut bytes = Vec::new();
        for n in [22u32, 0, 0, 1, 0, 2] {
            bytes.extend(n.to_le_bytes());
        }
        bytes.extend(b"a\0z");
        let open = |limit| {
            Source::new(
                [2; 32],
                PopArchive::with_limits(
                    Cursor::new(&bytes),
                    jade_archive::Limits {
                        stored_bytes: limit,
                        ..Default::default()
                    },
                )
                .unwrap(),
            )
        };
        let mut source = open(1);
        assert!(source.pop(usize::MAX).unwrap().is_none());
        let c = source.pop(0).unwrap().unwrap();
        assert_eq!(c.stored_range(), 26..27);
        assert_eq!(c.bytes(), b"z");
        assert!(matches!(c.index(1), Err(IndexError::Unsupported)));
        assert!(matches!(open(0).pop(0), Err(jade_archive::Error::Limit(_))));
    }

    #[test]
    fn projection_is_only_a_candidate() {
        let root = 0x30000cb9;
        let key = wow_candidate(root).unwrap();
        assert_eq!(key, 0xff000cb9);
        assert_eq!(wow_candidate(0x32010cb9).unwrap(), 0xff020cb9);
        assert_eq!(wow_candidate(0x3c000cb9).unwrap(), 0xff0c0cb9);
        let alias = 0x30010cb9;
        assert_eq!(wow_candidate(alias).unwrap(), key);
        let open = |bytes| content(key, bytes).index(3).unwrap();
        assert!(open(row(root, b".wow")).verify_root(root).is_ok());
        assert!(matches!(
            open(row(root, b".wow")).verify_root(alias),
            Err(WowError::RootMismatch { .. })
        ));
        assert!(matches!(
            open(row(root, b".gao")).verify_root(root),
            Err(WowError::Unsupported)
        ));
        assert!(matches!(
            open([row(root, b".wow"), row(root, b"")].concat()).verify_root(root),
            Err(WowError::Ambiguous(2))
        ));
        for value in [0, u32::MAX, 0xff400000, 0xff800000, 0xfd000001, 0xfe000001] {
            assert!(matches!(wow_candidate(value), Err(WowError::Unsupported)));
        }
    }
}
