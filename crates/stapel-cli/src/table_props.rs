//! STP-65 AC-9: the Test plan readers of `plan_kinds` give a result for any text and read generated tables back.

use crate::plan_kinds::{kinds_table, planned_tests};
use proptest::prelude::*;

proptest! {
    #[test]
    fn planned_tests_read_back(
        cats in proptest::collection::vec(
            proptest::collection::vec(("[a-z_]{1,8}", "[a-z_]{1,8}"), 1..=3),
            0..=4,
        ),
        kinds in proptest::collection::vec(("[a-z_]{1,8}", "[a-z_]{1,8}"), 1..=4),
    ) {
        let mut text = String::from("## Test plan\n\n");
        let mut expected: Vec<String> = Vec::new();
        for (i, tests) in cats.iter().enumerate() {
            text.push_str("| Category | Cases | Tests |\n|---|---|---|\n");
            let names: Vec<String> = tests
                .iter()
                .enumerate()
                .map(|(j, (a, b))| format!("c{i}x{j}{a}::{b}"))
                .collect();
            let cell: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
            text.push_str(&format!("| row {i} | cases | {} |\n\n", cell.join(", ")));
            expected.extend(names);
        }
        text.push_str("### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n");
        let kind_names: Vec<String> = kinds
            .iter()
            .enumerate()
            .map(|(j, (a, b))| format!("k{j}{a}::{b}"))
            .collect();
        let cell: Vec<String> = kind_names.iter().map(|n| format!("`{n}`")).collect();
        text.push_str(&format!("| unit | example | {} |\n", cell.join(", ")));
        let got = planned_tests(&text);
        prop_assert_eq!(&got, &expected);
        for k in &kind_names {
            prop_assert!(!got.contains(k));
        }
    }

    #[test]
    fn readers_never_panic(
        text in prop_oneof![
            "[ -~\\n\\t\u{e9}]{0,4096}",
            proptest::collection::vec(
                prop_oneof![
                    Just("## Test plan".to_string()),
                    Just("### Kinds".to_string()),
                    Just("| Level | Technique | Tests |".to_string()),
                    Just("|---|---|---|".to_string()),
                    Just("```".to_string()),
                    "[|`#:a-z_ \\-]{0,40}",
                ],
                0..60,
            ).prop_map(|lines| lines.join("\n")),
        ]
    ) {
        let _ = planned_tests(&text);
        let _ = kinds_table(&text);
    }

    #[test]
    fn reads_generated_kinds_table(
        rows in proptest::collection::vec(
            (
                "[a-z-]{1,12}",
                "[a-z-]{1,12}",
                proptest::collection::vec(("[a-z_]{1,12}", "[a-z_]{1,12}"), 1..=3),
            ),
            0..=8,
        )
    ) {
        let mut text = String::from(
            "## Test plan\n\n### Kinds\n\n| Level | Technique | Tests |\n|---|---|---|\n",
        );
        let mut expected = Vec::new();
        for (level, technique, tests) in &rows {
            let names: Vec<String> = tests.iter().map(|(a, b)| format!("{a}::{b}")).collect();
            let cell: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
            text.push_str(&format!("| {level} | {technique} | {} |\n", cell.join(", ")));
            expected.push((level.clone(), technique.clone(), names));
        }
        let got = kinds_table(&text).expect("the table is found");
        prop_assert_eq!(got.len(), expected.len());
        for (row, (level, technique, names)) in got.iter().zip(expected.iter()) {
            prop_assert_eq!(&row.level, level);
            prop_assert_eq!(&row.technique, technique);
            prop_assert_eq!(&row.tests, names);
        }
    }
}
