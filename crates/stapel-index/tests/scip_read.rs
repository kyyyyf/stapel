//! The SCIP reader `stapel_index::scip::read` (STP-68 step 1).

use scip::types::{Document, Index, Metadata, Occurrence};

const DEF: i32 = 1;

fn occ(range: &[i32], symbol: &str, roles: i32) -> Occurrence {
    let mut o = Occurrence::new();
    o.range = range.to_vec();
    o.symbol = symbol.to_string();
    o.symbol_roles = roles;
    o
}

fn doc(path: &str, occurrences: Vec<Occurrence>) -> Document {
    let mut d = Document::new();
    d.relative_path = path.to_string();
    d.occurrences = occurrences;
    d
}

/// The bytes of an index, written with the library that defines the format.
fn bytes_of(index: Index, tag: &str) -> Vec<u8> {
    let path = std::env::temp_dir().join(format!("stp68-scip-read-{}-{tag}.scip", std::process::id()));
    scip::write_message_to_file(&path, index).expect("write the fixture");
    let bytes = std::fs::read(&path).expect("read the fixture");
    let _ = std::fs::remove_file(&path);
    bytes
}

#[test]
fn names_of_definitions() {
    let a = "rust-analyzer cargo demo 0.1.0 alpha/run().";
    let b = "rust-analyzer cargo demo 0.1.0 beta/run().";
    let ty = "rust-analyzer cargo demo 0.1.0 alpha/Widget#";
    let method = "rust-analyzer cargo demo 0.1.0 alpha/Widget#draw().";
    let mut index = Index::new();
    index.documents.push(doc(
        "src/alpha.rs",
        vec![
            occ(&[0, 4, 7], a, DEF),
            occ(&[4, 8, 11], a, 0),
            occ(&[6, 8, 6, 20], a, 0),
            occ(&[9, 4, 10], ty, DEF),
            occ(&[11, 4, 8], method, DEF),
            occ(&[12, 4, 5], "local 3", DEF),
            occ(&[13, 4], a, 0),
            occ(&[14, 0, 1, 2, 3], a, 0),
            occ(&[15, 0, 4], "not a symbol", 0),
        ],
    ));
    index
        .documents
        .push(doc("src/beta.rs", vec![occ(&[2, 4, 7], b, DEF), occ(&[5, 1, 4], a, 0)]));
    let precise = stapel_index::scip::read(&bytes_of(index, "names")).expect("a valid index");

    assert_eq!(precise.documents.len(), 2);
    let first = &precise.documents[0];
    assert_eq!(first.path, "src/alpha.rs");
    let rows: Vec<(u32, &str, Option<&str>, bool)> = first
        .occurrences
        .iter()
        .map(|o| (o.line, o.symbol.as_str(), o.name.as_deref(), o.definition))
        .collect();
    assert_eq!(
        rows,
        vec![
            (1, a, Some("run"), true),
            (5, a, Some("run"), false),
            (7, a, Some("run"), false),
            (10, ty, Some("Widget"), true),
            (12, method, Some("draw"), true),
            (13, "local 3", None, true),
            (16, "not a symbol", None, false),
        ]
    );

    let second = &precise.documents[1];
    assert_eq!(second.path, "src/beta.rs");
    assert_eq!(second.occurrences.len(), 2);
    assert_eq!(second.occurrences[0].line, 3);
    assert_eq!(second.occurrences[0].symbol, b);
    assert_eq!(second.occurrences[0].name.as_deref(), Some("run"));
    assert!(second.occurrences[0].definition);
    assert_eq!(second.occurrences[1].line, 6);
    assert_eq!(second.occurrences[1].symbol, a);
    assert!(!second.occurrences[1].definition);
}

#[test]
fn refuses_bytes_that_are_not_scip() {
    let garbage: Vec<u8> = (0..64u32).map(|i| (i * 37 + 11) as u8 | 0x80).collect();
    assert!(stapel_index::scip::read(&garbage).is_err(), "random bytes");
    assert!(stapel_index::scip::read(b"").is_err(), "an empty file");
    let empty = bytes_of(Index::new(), "empty");
    assert!(stapel_index::scip::read(&empty).is_err(), "an index with no document and no metadata");

    let mut with_metadata = Index::new();
    with_metadata.metadata = Some(Metadata::new()).into();
    let ok = stapel_index::scip::read(&bytes_of(with_metadata, "meta")).expect("metadata alone is an index");
    assert!(ok.documents.is_empty());
}
