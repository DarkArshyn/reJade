//! Reads Jade Engine BIG archives, version 37: `prince.bf` from the PC release of
//! *Prince of Persia: The Sands of Time*.
//!
//! ```no_run
//! # fn main() -> jade_archive::Result<()> {
//! let file = std::io::BufReader::new(std::fs::File::open("prince.bf")?);
//! let mut archive = jade_archive::BigArchive::new(file)?;
//! for entry in archive.entries() {
//!     println!("{:08x} {}", entry.id, archive.path(entry));
//! }
//! let bytes = archive.read(0xFF02_4957)?;
//! # Ok(()) }
//! ```
//!
//! The archive is only ever read. Entries are looked up by ID, the key the engine itself uses.
//! Everything taken from the file is range-checked before use.
#![forbid(unsafe_code)]

mod big;
pub mod envelope;
pub mod lzo;

pub use big::{BigArchive, Directory, Entry};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    /// Not a BIG archive, or a version or table layout this reader does not know.
    Unsupported(String),
    /// The archive contradicts itself.
    Invalid(&'static str),
    /// A compressed block does not decode.
    Lzo(&'static str),
    UnknownId(u32),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "cannot read archive: {e}"),
            Self::Unsupported(what) => write!(f, "unsupported archive: {what}"),
            Self::Invalid(what) => write!(f, "invalid archive: {what}"),
            Self::Lzo(what) => write!(f, "invalid compressed block: {what}"),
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
