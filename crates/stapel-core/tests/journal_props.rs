//! STP-65 AC-7: the jsonl journal reader gives a result for any bytes and reads generated lines back.

use proptest::prelude::*;
use stapel_core::journal::{read, Entry};

proptest! {
    #[test]
    fn reads_lone_cr_and_unknown_v(
        gaps in proptest::collection::vec(0usize..3, 1..6),
        unknown in 2u32..1000,
    ) {
        let mut text = String::new();
        let mut line = 0usize;
        let mut objects = Vec::new();
        for gap in &gaps {
            line += 1;
            text.push_str(&format!("{{\"n\":{line}}}\n"));
            objects.push(line);
            for _ in 0..*gap {
                line += 1;
                text.push_str("\r\n");
            }
        }
        line += 1;
        text.push_str(&format!("{{\"v\":{unknown}}}\n"));
        let bad = line;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.jsonl");
        std::fs::write(&path, &text).unwrap();
        let got = read(&path).unwrap();
        prop_assert_eq!(got.len(), objects.len() + 1);
        for ((n, entry), want) in got.iter().zip(objects.iter()) {
            prop_assert_eq!(n, want);
            prop_assert!(matches!(entry, Entry::Legacy(_)), "not legacy: {:?}", entry);
        }
        let (n, entry) = got.last().unwrap();
        prop_assert_eq!(*n, bad);
        prop_assert!(matches!(entry, Entry::Problem(_)), "not a problem: {:?}", entry);
    }

    #[test]
    fn reader_never_panics(
        bytes in prop_oneof![
            proptest::collection::vec(any::<u8>(), 0..=4096),
            ("[ \\t\\r\\n{}\\[\\]\":,a-z0-9\u{feff}\u{e9}]{0,600}", any::<bool>()).prop_map(|(text, with_v)| {
                let text = if with_v { format!("{{\"v\":1,\"a\":{text:?}}}\n{text}") } else { text };
                text.into_bytes()
            }),
        ]
    ) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.jsonl");
        std::fs::write(&path, &bytes).unwrap();
        prop_assert!(read(&path).is_ok());
    }

    #[test]
    fn reads_generated_lines(
        items in proptest::collection::vec(
            (
                proptest::collection::btree_map("[a-uw-z][a-z]{0,5}", prop_oneof![
                    any::<i32>().prop_map(|n| serde_json::json!(n)),
                    "[a-z \u{e9}]{0,10}".prop_map(|s| serde_json::json!(s)),
                    any::<bool>().prop_map(|b| serde_json::json!(b)),
                ], 0..5),
                proptest::collection::vec("[ \\t]{0,3}\r?", 0..3),
            ),
            0..8,
        )
    ) {
        let mut text = String::new();
        let mut expected = Vec::new();
        let mut line = 0usize;
        for (map, blanks) in &items {
            line += 1;
            let obj: serde_json::Map<String, serde_json::Value> =
                map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            text.push_str(&serde_json::to_string(&serde_json::Value::Object(obj.clone())).unwrap());
            text.push('\n');
            expected.push((line, obj));
            for b in blanks {
                line += 1;
                text.push_str(b);
                text.push('\n');
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.jsonl");
        std::fs::write(&path, &text).unwrap();
        let got = read(&path).unwrap();
        prop_assert_eq!(got.len(), expected.len());
        for ((n, entry), (en, emap)) in got.iter().zip(expected.iter()) {
            prop_assert_eq!(n, en);
            match entry {
                Entry::Legacy(m) => prop_assert_eq!(m, emap),
                other => prop_assert!(false, "not legacy: {:?}", other),
            }
        }
    }
}

proptest! {
    #[test]
    fn reads_bare_cr(
        before in 0usize..4,
        a in any::<i32>(),
        b in any::<i32>(),
    ) {
        let read_text = |text: &str| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("j.jsonl");
            std::fs::write(&path, text).unwrap();
            read(&path).unwrap()
        };
        let prefix = "\n".repeat(before);
        let line = before + 1;

        // A CR with no LF between two objects on one line.
        let got = read_text(&format!("{prefix}{{\"n\":{a}}}\r{{\"n\":{b}}}\n"));
        prop_assert_eq!(got.len(), 1);
        prop_assert_eq!(got[0].0, line);
        prop_assert!(matches!(got[0].1, Entry::Problem(_)), "not a problem: {:?}", got[0].1);

        // A CR with no LF before an object.
        let got = read_text(&format!("{prefix}\r{{\"n\":{b}}}\n"));
        prop_assert_eq!(got.len(), 1);
        prop_assert_eq!(got[0].0, line);
        prop_assert!(matches!(got[0].1, Entry::Legacy(_)), "not legacy: {:?}", got[0].1);

        // A file ending in an object and a CR with no LF.
        let got = read_text(&format!("{prefix}{{\"n\":{a}}}\r"));
        prop_assert_eq!(got.len(), 1);
        prop_assert_eq!(got[0].0, line);
        prop_assert!(matches!(got[0].1, Entry::Legacy(_)), "not legacy: {:?}", got[0].1);
    }
}
