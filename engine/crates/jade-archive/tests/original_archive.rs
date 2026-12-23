//! Checks against an original archive, which is not part of the repository.
use jade_archive::{envelope, BigArchive};
use std::{fs::File, io::BufReader};

/// Expected numbers: PC GOG `prince.bf`, SHA-256
/// 733c12c4896231b28302f9d257aa92bca033760b0d80679d6876d0fa580628c2.
#[test]
#[ignore = "Requires REJADE_PRINCE_BF with the path of the PC GOG prince.bf"]
fn decodes_every_entry() {
    let path = std::env::var_os("REJADE_PRINCE_BF").expect("REJADE_PRINCE_BF is not set");
    let mut archive = BigArchive::new(BufReader::new(File::open(path).unwrap())).unwrap();
    assert_eq!(
        (archive.entries().len(), archive.directories().len()),
        (3308, 24)
    );

    let ids: Vec<u32> = archive.entries().iter().map(|e| e.id).collect();
    let (mut resources, mut compressed, mut verbatim, mut decoded) = (0, 0, 0, 0);
    for id in ids {
        let stored = archive.read_stored(id).unwrap();
        let Some(blocks) = envelope::blocks(&stored) else {
            continue;
        };
        resources += 1;
        compressed += blocks.iter().filter(|b| b.is_compressed()).count();
        verbatim += blocks.iter().filter(|b| !b.is_compressed()).count();
        decoded += envelope::decode(&stored, &blocks)
            .unwrap_or_else(|e| panic!("{id:08x}: {e}"))
            .len();
    }
    assert_eq!(
        (resources, compressed, verbatim, decoded),
        (3302, 7442, 19, 604_645_164)
    );
}
