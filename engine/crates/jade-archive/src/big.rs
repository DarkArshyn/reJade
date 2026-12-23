//! Header, index, names and folders of a BIG archive.
//!
//! All values are little-endian. Offsets of the parts, with `capacity` from the header:
//!
//! | Offset | Contents |
//! | --- | --- |
//! | 0 | Header: 17 words |
//! | 68 | `capacity` index records of 8 bytes: payload offset, ID |
//! | 68 + 8 * `capacity` | `capacity` file records of 84 bytes |
//! | 68 + 92 * `capacity` | `capacity` folder records of 84 bytes |
//!
//! Both kinds of 84-byte record hold five words and a NUL-terminated 64-byte name. For files the
//! words are length, next file, previous file, folder and possible Unix time; for folders they are last
//! file, last subfolder, next folder, previous folder and parent folder. -1 means none.

use crate::{envelope, Error, Limits, Result};
use std::{
    collections::HashMap,
    io::{Read, Seek, SeekFrom},
};

const HEADER_WORDS: usize = 17;
const INDEX_RECORD: usize = 8;
const RECORD: usize = 84;
const NAME: usize = 20;
const NONE: u32 = u32::MAX;

#[derive(Clone, Debug)]
pub struct Entry {
    /// Key the engine uses to refer to this file.
    pub id: u32,
    /// Position of the payload in the archive, after its length prefix.
    pub offset: u64,
    /// Bytes reserved for the payload, including unused space at its end.
    pub stored_len: u32,
    /// Index into [`BigArchive::directories`].
    pub directory: Option<usize>,
    /// Raw word at +16, tentatively interpreted as Unix seconds.
    pub modified: u32,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct Directory {
    pub parent: Option<usize>,
    pub name: String,
}

pub struct BigArchive<R> {
    reader: R,
    limits: Limits,
    entries: Vec<Entry>,
    directories: Vec<Directory>,
    header: [u32; 17],
    file_links: Vec<[u32; 2]>,
    folder_links: Vec<[u32; 4]>,
    by_id: HashMap<u32, usize>,
}

fn word(bytes: &[u8], index: usize) -> u32 {
    let b = &bytes[index * 4..index * 4 + 4];
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn name(record: &[u8]) -> Result<String> {
    let field = &record[NAME..RECORD];
    let len = field
        .iter()
        .position(|&b| b == 0)
        .ok_or(Error::Invalid("name is not terminated"))?;
    let text = &field[..len];
    if text.is_empty() || !text.iter().all(|b| (b' '..=b'~').contains(b)) {
        return Err(Error::Invalid("name is not printable ASCII"));
    }
    let mut name = String::new();
    name.try_reserve_exact(text.len())?;
    name.extend(text.iter().copied().map(char::from));
    Ok(name)
}

/// Index of a folder, or `None` for -1.
fn link(value: u32, count: u32) -> Result<Option<usize>> {
    match value {
        NONE => Ok(None),
        v if v < count => Ok(Some(v as usize)),
        _ => Err(Error::Invalid("folder index is out of range")),
    }
}

fn buffer(len: u64) -> Result<Vec<u8>> {
    let len = usize::try_from(len).map_err(|_| Error::Limit("buffer length"))?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(len)?;
    bytes.resize(len, 0);
    Ok(bytes)
}

impl<R: Read + Seek> BigArchive<R> {
    /// Reads and checks the header and all tables. Payloads are read on demand.
    pub fn new(reader: R) -> Result<Self> {
        Self::with_limits(reader, Limits::default())
    }

    /// Check active table sizes at open. Payload budgets apply only when reading.
    pub fn with_limits(mut reader: R, limits: Limits) -> Result<Self> {
        let size = reader.seek(SeekFrom::End(0))?;
        let mut table = |offset: u64, len: u64| -> Result<Vec<u8>> {
            if offset.checked_add(len).is_none_or(|end| end > size) {
                return Err(Error::Invalid("table lies outside the file"));
            }
            reader.seek(SeekFrom::Start(offset))?;
            let mut bytes = buffer(len)?;
            reader.read_exact(&mut bytes)?;
            Ok(bytes)
        };

        let header = table(0, HEADER_WORDS as u64 * 4)?;
        if &header[..4] != b"BIG\0" {
            return Err(Error::Unsupported("no BIG signature".into()));
        }
        let version = word(&header, 1);
        if version != 37 {
            return Err(Error::Unsupported(format!(
                "BIG version {version}, expected 37"
            )));
        }
        let (files, folders, capacity) = (word(&header, 2), word(&header, 3), word(&header, 8));
        let (tables, index_offset) = (word(&header, 9), u64::from(word(&header, 13)));
        if tables != 1 {
            return Err(Error::Unsupported(format!(
                "{tables} file tables, expected 1"
            )));
        }
        if files > capacity || folders > capacity {
            return Err(Error::Invalid("more records than the tables can hold"));
        }

        let header_end = (HEADER_WORDS * 4) as u64;
        if index_offset != header_end {
            return Err(Error::Unsupported("expected index at byte 68".into()));
        }
        if files as usize > limits.entries || folders as usize > limits.directories {
            return Err(Error::Limit("record count"));
        }
        // Each factor is at most u32::MAX times 92, so these sums fit u64.
        let index_len = INDEX_RECORD as u64 * u64::from(files);
        let file_len = RECORD as u64 * u64::from(files);
        let folder_len = RECORD as u64 * u64::from(folders);
        if index_len + file_len + folder_len > limits.table_bytes as u64 {
            return Err(Error::Limit("active tables"));
        }
        let file_offset = index_offset + INDEX_RECORD as u64 * u64::from(capacity);
        let folder_offset = file_offset + RECORD as u64 * u64::from(capacity);
        let metadata = [
            0..header_end,
            index_offset..index_offset + index_len,
            file_offset..file_offset + file_len,
            folder_offset..folder_offset + folder_len,
        ];
        let index = table(index_offset, index_len)?;
        let file_table = table(file_offset, file_len)?;
        let folder_table = table(folder_offset, folder_len)?;

        let mut folder_links = Vec::new();
        folder_links.try_reserve_exact(folders as usize)?;
        let mut directories = Vec::new();
        directories.try_reserve_exact(folders as usize)?;
        for record in folder_table.as_chunks::<RECORD>().0 {
            folder_links.push(std::array::from_fn(|i| word(record, i)));
            directories.push(Directory {
                parent: link(word(record, 4), folders)?,
                name: name(record)?,
            });
        }
        // Every folder must lead to a root, so that building a path always ends.
        // A walk either reaches a root, joins an earlier walk or revisits its own mark.
        let mut marks = Vec::new();
        marks.try_reserve_exact(directories.len())?;
        marks.resize(directories.len(), None);
        for start in 0..directories.len() {
            let mut next = Some(start);
            while let Some(i) = next {
                if marks[i] == Some(start) {
                    return Err(Error::Invalid("folders contain each other"));
                }
                if marks[i].is_some() {
                    break;
                }
                marks[i] = Some(start);
                next = directories[i].parent;
            }
        }

        let mut file_links = Vec::new();
        file_links.try_reserve_exact(files as usize)?;
        let mut entries = Vec::new();
        entries.try_reserve_exact(files as usize)?;
        let mut by_id = HashMap::new();
        by_id.try_reserve(files as usize)?;
        for (record, slot) in file_table
            .as_chunks::<RECORD>()
            .0
            .iter()
            .zip(index.as_chunks::<INDEX_RECORD>().0)
        {
            let entry = Entry {
                id: word(slot, 1),
                offset: u64::from(word(slot, 0)) + 4,
                stored_len: word(record, 0),
                directory: link(word(record, 3), folders)?,
                modified: word(record, 4),
                name: name(record)?,
            };
            let start = entry.offset - 4;
            let end = entry.offset + u64::from(entry.stored_len);
            if metadata
                .iter()
                .any(|m| !m.is_empty() && start < m.end && m.start < end)
            {
                return Err(Error::Invalid("resource overlaps active metadata"));
            }
            if end > size {
                return Err(Error::Invalid("payload lies outside the file"));
            }
            if by_id.insert(entry.id, entries.len()).is_some() {
                return Err(Error::Invalid("two entries share an ID"));
            }
            file_links.push([word(record, 1), word(record, 2)]);
            entries.push(entry);
        }
        Ok(Self {
            reader,
            limits,
            entries,
            directories,
            header: std::array::from_fn(|i| word(&header, i)),
            file_links,
            folder_links,
            by_id,
        })
    }

    /// Returns the payload exactly as stored, including unused space at its end.
    pub fn read_stored(&mut self, id: u32) -> Result<Vec<u8>> {
        let entry = self.entry(id).ok_or(Error::UnknownId(id))?;
        let (offset, len) = (entry.offset, entry.stored_len);
        if len as usize > self.limits.stored_bytes {
            return Err(Error::Limit("stored bytes"));
        }
        self.reader.seek(SeekFrom::Start(offset - 4))?;
        let mut prefix = [0; 4];
        self.reader.read_exact(&mut prefix)?;
        if u32::from_le_bytes(prefix) != len {
            return Err(Error::Invalid(
                "payload length differs from its file record",
            ));
        }
        let mut bytes = buffer(u64::from(len))?;
        self.reader.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    /// Returns the file contents, decompressed if the payload is compressed.
    ///
    /// Unrecognized framing (including a truncated chain) returns stored bytes.
    /// Recognized LZO failures and budget errors propagate. For a known envelope
    /// use [Self::read_framed] to reject missing framing.
    pub fn read(&mut self, id: u32) -> Result<Vec<u8>> {
        let stored = self.read_stored(id)?;
        match envelope::try_blocks(&stored, self.limits)? {
            Some(blocks) => envelope::decode_chain(&stored, &blocks, self.limits),
            None => Ok(stored),
        }
    }
    /// Require a complete envelope even if the stored bytes could be raw.
    pub fn read_framed(&mut self, id: u32) -> Result<Vec<u8>> {
        envelope::decode_framed(&self.read_stored(id)?, self.limits)
    }
}

impl<R> BigArchive<R> {
    /// All 17 little-endian words, including uninterpreted fields.
    pub fn header_words(&self) -> &[u32; 17] {
        &self.header
    }

    /// Check the single-root lists observed in the PC GOG v37 profile.
    /// This is deliberately separate from opening an archive.
    pub fn validate_gog_index(&self) -> Result<()> {
        if self.header[2..4] != self.header[11..13] {
            return Err(Error::Invalid("inconsistent active counts"));
        }
        let root = self.header[5];
        let Some(&[_, _, NONE, NONE]) = self.folder_links.get(root as usize) else {
            return Err(Error::Invalid("invalid root or root siblings"));
        };
        if self.directories[root as usize].parent.is_some() {
            return Err(Error::Invalid("root has a parent"));
        }
        // A reciprocal chain cannot revisit a node. Each list has a
        // distinct owner. Total coverage therefore excludes orphans too.
        let mut files = 0;
        let mut folders = 1;
        for (owner, &[mut file, mut folder, _, _]) in self.folder_links.iter().enumerate() {
            let mut successor = NONE;
            while file != NONE {
                let Some(&[next, prev]) = self.file_links.get(file as usize) else {
                    return Err(Error::Invalid("invalid file link"));
                };
                if next != successor || self.entries[file as usize].directory != Some(owner) {
                    return Err(Error::Invalid("inconsistent file list"));
                }
                files += 1;
                successor = file;
                file = prev;
            }
            successor = NONE;
            while folder != NONE {
                let Some(&[_, _, next, prev]) = self.folder_links.get(folder as usize) else {
                    return Err(Error::Invalid("invalid directory link"));
                };
                if next != successor || self.directories[folder as usize].parent != Some(owner) {
                    return Err(Error::Invalid("inconsistent directory list"));
                }
                folders += 1;
                successor = folder;
                folder = prev;
            }
        }
        if files != self.entries.len() || folders != self.directories.len() {
            return Err(Error::Invalid("unlinked file or directory"));
        }
        Ok(())
    }
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn directories(&self) -> &[Directory] {
        &self.directories
    }

    pub fn entry(&self, id: u32) -> Option<&Entry> {
        self.by_id.get(&id).map(|&i| &self.entries[i])
    }

    /// Folder names and file name joined with `/`, for display.
    ///
    /// The parts come from the archive: do not use the result as a file system path unchecked.
    pub fn path(&self, id: u32) -> Result<String> {
        let entry = self.entry(id).ok_or(Error::UnknownId(id))?;
        let mut parts = Vec::new();
        parts.try_reserve(1)?;
        parts.push(entry.name.as_str());
        let mut at = entry.directory;
        while let Some(i) = at {
            parts.try_reserve(1)?;
            parts.push(&self.directories[i].name);
            at = self.directories[i].parent;
        }
        let mut path = String::new();
        for part in parts.into_iter().rev() {
            path.try_reserve(part.len() + 1)?;
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str(part);
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const CAPACITY: u32 = 5;
    const FILES: usize = 68 + 8 * CAPACITY as usize;
    const FOLDERS: usize = FILES + 84 * CAPACITY as usize;

    fn put(bytes: &mut [u8], at: usize, value: u32) {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn record(bytes: &mut [u8], at: usize, words: [u32; 5], name: &str) {
        for (i, w) in words.into_iter().enumerate() {
            put(bytes, at + 4 * i, w);
        }
        bytes[at + NAME..at + NAME + name.len()].copy_from_slice(name.as_bytes());
    }

    /// ROOT/Bin/one.bin (stored) and ROOT/two.bin (compressed, with unused space).
    fn sample() -> Vec<u8> {
        let mut compressed = Vec::new();
        compressed.extend(44u32.to_le_bytes());
        compressed.extend(12u32.to_le_bytes());
        compressed.extend(b"\x15ABCD\x20\x07\x00\x00\x11\x00\x00");
        compressed.extend([0; 30]);
        let payloads: [&[u8]; 2] = [b"plain data", &compressed];

        let mut b = vec![0; FOLDERS + 84 * CAPACITY as usize];
        b[..4].copy_from_slice(b"BIG\0");
        let header = [(1, 37), (2, 2), (3, 2), (8, CAPACITY), (9, 1), (13, 68)];
        for (i, v) in header {
            put(&mut b, i * 4, v);
        }
        record(&mut b, FILES, [10, NONE, NONE, 1, 1_068_542_280], "one.bin");
        record(
            &mut b,
            FILES + 84,
            [compressed.len() as u32, NONE, NONE, 0, 7],
            "two.bin",
        );
        record(&mut b, FOLDERS, [1, 1, NONE, NONE, NONE], "ROOT");
        record(&mut b, FOLDERS + 84, [0, NONE, NONE, NONE, 0], "Bin");
        for (i, payload) in payloads.into_iter().enumerate() {
            let at = b.len() as u32;
            put(&mut b, 68 + 8 * i, at);
            put(&mut b, 72 + 8 * i, 0xFF00_0001 + i as u32);
            b.extend((payload.len() as u32).to_le_bytes());
            b.extend_from_slice(payload);
        }
        b
    }

    fn open(bytes: Vec<u8>) -> Result<BigArchive<Cursor<Vec<u8>>>> {
        BigArchive::new(Cursor::new(bytes))
    }

    #[test]
    fn lists_entries_with_folders() {
        let a = open(sample()).unwrap();
        let paths: Vec<_> = a.entries().iter().map(|e| a.path(e.id).unwrap()).collect();
        assert_eq!(paths, ["ROOT/Bin/one.bin", "ROOT/two.bin"]);
        let one = a.entry(0xFF00_0001).unwrap();
        assert_eq!((one.stored_len, one.modified), (10, 1_068_542_280));
        assert_eq!(a.directories().len(), 2);
    }

    #[test]
    fn reads_payloads() {
        let mut a = open(sample()).unwrap();
        assert_eq!(a.read(0xFF00_0001).unwrap(), b"plain data");
        assert_eq!(
            a.read(0xFF00_0002).unwrap(),
            [b"ABC".as_slice(), &[b'D'; 41]].concat()
        );
        assert_eq!(a.read_stored(0xFF00_0002).unwrap().len(), 50);
        assert!(matches!(a.read(5), Err(Error::UnknownId(5))));
    }

    #[test]
    fn rejects_inconsistent_archives() {
        type Damage = fn(&mut Vec<u8>);
        let cases: [(&str, Damage); 12] = [
            ("signature", |b| b[0] = b'X'),
            ("version", |b| put(b, 4, 38)),
            ("file tables", |b| put(b, 36, 2)),
            ("file count", |b| put(b, 8, CAPACITY + 1)),
            ("huge capacity", |b| put(b, 32, u32::MAX)),
            ("table offset", |b| put(b, 52, u32::MAX)),
            ("payload offset", |b| put(b, 68, u32::MAX)),
            ("duplicate ID", |b| put(b, 80, 0xFF00_0001)),
            ("file folder", |b| put(b, FILES + 12, 2)),
            ("folder loop", |b| put(b, FOLDERS + 16, 1)),
            ("control character in name", |b| b[FILES + NAME] = 7),
            ("unterminated name", |b| {
                b[FILES + NAME..FILES + 84].fill(b'a')
            }),
        ];
        for (what, damage) in cases {
            let mut bytes = sample();
            damage(&mut bytes);
            assert!(open(bytes).is_err(), "{what}");
        }
        for len in 0..FOLDERS + 2 * 84 {
            assert!(open(sample()[..len].to_vec()).is_err(), "cut at {len}");
        }
    }

    #[test]
    fn checks_the_length_prefix() {
        let mut bytes = sample();
        let at = FOLDERS + 84 * CAPACITY as usize;
        put(&mut bytes, at, 11);
        assert!(open(bytes).unwrap().read(0xFF00_0001).is_err());
    }

    #[test]
    fn paths_resolve_only_local_ids() {
        let a = open(sample()).unwrap();
        let mut foreign = a.entries()[0].clone();
        foreign.directory = Some(usize::MAX);
        foreign.name.clear();
        assert_eq!(a.path(foreign.id).unwrap(), "ROOT/Bin/one.bin");
        assert!(matches!(a.path(9), Err(Error::UnknownId(9))));
    }

    #[test]
    fn active_tables_and_record_budgets() {
        let exact = Limits {
            entries: 2,
            directories: 2,
            table_bytes: 352,
            ..Limits::default()
        };
        for limits in [
            Limits {
                entries: 1,
                ..exact
            },
            Limits {
                directories: 1,
                ..exact
            },
            Limits {
                table_bytes: 351,
                ..exact
            },
        ] {
            assert!(matches!(
                BigArchive::with_limits(Cursor::new(sample()), limits),
                Err(Error::Limit(_))
            ));
        }
        BigArchive::with_limits(Cursor::new(sample()), exact).unwrap();
    }

    #[test]
    fn metadata_intersections_include_the_prefix() {
        for pos in [0, 68, FILES - 4, FILES, FOLDERS, FOLDERS + 168 - 1] {
            let mut b = sample();
            put(&mut b, 68, pos as u32);
            assert!(matches!(
                open(b),
                Err(Error::Invalid("resource overlaps active metadata"))
            ));
        }
        let mut b = sample();
        put(&mut b, 52, 64);
        assert!(matches!(open(b), Err(Error::Unsupported(_))));
        let mut b = sample();
        put(&mut b, 68, (FOLDERS + 168) as u32);
        put(&mut b, FILES, 0);
        // The zero prefix starts exactly after the last active directory.
        assert!(open(b)
            .unwrap()
            .read_stored(0xff00_0001)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn payload_aliases_and_partial_overlap_are_read_only() {
        let start = FOLDERS + 84 * CAPACITY as usize;
        for delta in [0, 4] {
            let mut b = sample();
            put(&mut b, 76, (start + delta) as u32);
            let len = if delta == 0 { 10 } else { 2 };
            put(&mut b, FILES + 84, len);
            put(&mut b, start + delta, len);
            let mut a = open(b).unwrap();
            let x = a.read_stored(0xff00_0001).unwrap();
            let y = a.read_stored(0xff00_0002).unwrap();
            assert_eq!(x[delta..delta + len as usize], y);
        }
    }

    #[test]
    fn strict_and_automatic_reads_respect_limits() {
        let mut a = open(sample()).unwrap();
        assert!(a.read_framed(0xff00_0001).is_err());
        assert_eq!(
            a.read_framed(0xff00_0002).unwrap(),
            a.read(0xff00_0002).unwrap()
        );
        let limits = Limits {
            stored_bytes: 10,
            ..Limits::default()
        };
        let mut a = BigArchive::with_limits(Cursor::new(sample()), limits).unwrap();
        assert_eq!(a.read_stored(0xff00_0001).unwrap().len(), 10);
        assert!(matches!(a.read(0xff00_0002), Err(Error::Limit(_))));
        for limits in [
            Limits {
                decoded_bytes: 43,
                ..Limits::default()
            },
            Limits {
                blocks: 0,
                ..Limits::default()
            },
        ] {
            let mut a = BigArchive::with_limits(Cursor::new(sample()), limits).unwrap();
            assert!(matches!(a.read(0xff00_0002), Err(Error::Limit(_))));
        }
    }
    fn profile_sample() -> Vec<u8> {
        let mut b = sample();
        put(&mut b, 44, 2);
        put(&mut b, 48, 2);
        b
    }
    #[test]
    fn profile_checks_root_and_counts() {
        let a = open(profile_sample()).unwrap();
        a.validate_gog_index().unwrap();
        assert_eq!(a.header_words()[1], 37);
        for (at, value) in [(44, 3), (48, 1), (20, NONE), (20, 1), (FOLDERS + 8, 1)] {
            let mut b = profile_sample();
            put(&mut b, at, value);
            assert!(open(b).unwrap().validate_gog_index().is_err());
        }
    }
    #[test]
    fn profile_checks_coverage_and_links() {
        for (at, value) in [
            (FOLDERS, 2),
            (FOLDERS, NONE),
            (FOLDERS + 4, NONE),
            (FOLDERS + 4, 2),
            (FILES + 8, 0),
            (FILES + 4, 1),
            (FILES + 12, 0),
            (FOLDERS + 84 + 12, 1),
            (FOLDERS + 84 + 8, 0),
        ] {
            let mut b = profile_sample();
            put(&mut b, at, value);
            assert!(open(b).unwrap().validate_gog_index().is_err());
        }
    }
    #[test]
    fn profile_accepts_reciprocal_file_chain() {
        let mut b = profile_sample();
        put(&mut b, FOLDERS + 84, NONE);
        put(&mut b, FILES + 12, 0);
        put(&mut b, FILES + 4, 1);
        put(&mut b, FILES + 84 + 8, 0);
        open(b.clone()).unwrap().validate_gog_index().unwrap();
        put(&mut b, FILES + 4, NONE);
        assert!(open(b).unwrap().validate_gog_index().is_err());
    }
}
