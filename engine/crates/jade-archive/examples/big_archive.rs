//! Lists a BIG archive, or writes one decoded entry to a new file.
//!
//! ```text
//! cargo run --release --example big_archive -- prince.bf
//! cargo run --release --example big_archive -- prince.bf ff024957 out.bin
//! ```
use jade_archive::BigArchive;
use std::{
    fs::File,
    io::{BufReader, ErrorKind, Write},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (path, extract) = match args.as_slice() {
        [path] => (path, None),
        [path, id, output] => (path, Some((id, output))),
        _ => return Err("usage: big_archive ARCHIVE [HEX_ID OUTPUT]".into()),
    };
    let mut archive = BigArchive::new(BufReader::new(File::open(path)?))?;
    if let Some((id, output)) = extract {
        let bytes = archive.read(u32::from_str_radix(id.trim_start_matches("0x"), 16)?)?;
        // create_new: never overwrite anything.
        File::options()
            .write(true)
            .create_new(true)
            .open(output)?
            .write_all(&bytes)?;
        return Ok(());
    }
    let mut listing = String::new();
    for e in archive.entries() {
        let path = archive.path(e);
        listing += &format!("{:08x} {:>9} {path}\n", e.id, e.stored_len);
    }
    match std::io::stdout().write_all(listing.as_bytes()) {
        // The reader, for example `head`, has seen enough.
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => Ok(result?),
    }
}
