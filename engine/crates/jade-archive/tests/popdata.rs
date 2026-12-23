use jade_archive::{identify, Container, Limits, PopIndex};
use std::io::BufReader;
#[test]
#[ignore = "requires the original PC GOG POPData.BF"]
fn indexes_original_popdata() {
    let mut f =
        BufReader::new(std::fs::File::open(std::env::var_os("REJADE_POPDATA").unwrap()).unwrap());
    assert_eq!(
        identify(&mut f, Limits::default()).unwrap(),
        Container::PopData
    );
    let index = PopIndex::with_limits(f, Limits::default()).unwrap();
    assert_eq!((index.table_bytes, index.entries.len()), (4179, 80));
    assert_eq!(index.entries[0].start, 4183);
    assert_eq!(
        index
            .entries
            .iter()
            .filter(|e| e.name.to_ascii_lowercase().ends_with(".dds"))
            .count(),
        63
    );
}
