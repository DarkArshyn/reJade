//! Reads POPData.BF and BIG v37 (prince.bf) from the PC GOG release of
//! *Prince of Persia: The Sands of Time*.
//!
//! ```no_run
//! # fn main() -> jade_archive::Result<()> {
//! let file = std::io::BufReader::new(std::fs::File::open("prince.bf")?);
//! let mut archive = jade_archive::BigArchive::new(file)?;
//! for entry in archive.entries() {
//!     println!("{:08x} {}", entry.id, archive.path(entry.id)?);
//! }
//! let bytes = archive.read(0xFF02_4957)?;
//! # Ok(()) }
//! ```
//!
//! The archive is only ever read. BIG entries are looked up by ID, the key the engine itself uses.
//! See [Limits] for resource budgets. Automatic framing is not an integrity check.
#![forbid(unsafe_code)]

mod big;
mod popdata;
pub use popdata::{identify, Container, PopArchive, PopEntry, PopIndex};
pub mod envelope;
pub mod lzo;

pub use big::{BigArchive, Directory, Entry};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    /// A different archive family, or a version or table layout this reader does not know.
    Unsupported(String),
    /// The archive contradicts itself.
    Invalid(&'static str),
    /// A compressed block does not decode.
    Lzo(&'static str),
    UnknownId(u32),
    /// A configured budget or a platform allocation limit was exceeded.
    Limit(&'static str),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "cannot read archive: {e}"),
            Self::Unsupported(what) => write!(f, "unsupported archive: {what}"),
            Self::Invalid(what) => write!(f, "invalid archive: {what}"),
            Self::Lzo(what) => write!(f, "invalid compressed block: {what}"),
            Self::Limit(what) => write!(f, "archive limit exceeded: {what}"),
            Self::UnknownId(id) => write!(f, "no entry with ID {id:08x}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// ReJade policy for an open archive and each individual read, not native format limits.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Combined active index, file and directory bytes, excluding the fixed header.
    pub table_bytes: usize,
    pub entries: usize,
    pub directories: usize,
    /// Stored payload bytes per resource, including any padding.
    pub stored_bytes: usize,
    /// Number of blocks per envelope.
    pub blocks: usize,
    /// Total output across all blocks of one envelope.
    pub decoded_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            table_bytes: 64 << 20,
            entries: 500_000,
            directories: 100_000,
            stored_bytes: 64 << 20,
            blocks: 2048,
            decoded_bytes: 256 << 20,
        }
    }
}

impl From<std::collections::TryReserveError> for Error {
    fn from(_: std::collections::TryReserveError) -> Self {
        Self::Limit("allocation failed")
    }
}

fn buffer(len: u64) -> Result<Vec<u8>> {
    let len = usize::try_from(len).map_err(|_| Error::Limit("buffer length"))?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(len)?;
    bytes.resize(len, 0);
    Ok(bytes)
}
