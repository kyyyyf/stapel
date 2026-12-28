//! STP-82: the report of the comparison of S and P (`comparison.md`) and the hidden tests.

use sha2::{Digest, Sha256};
use std::path::PathBuf;

const MARKER: &str = "not measured:";

fn ticket_file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.stapel/tickets/STP-82")
        .join(name)
}

fn ids() -> Vec<String> {
    (1..=18).map(|n| format!("M-{n}")).collect()
}

/// The cells of one table line, trimmed; `None` when the line is no table line.
fn cells(line: &str) -> Option<Vec<String>> {
    let line = line.trim();
    if !line.starts_with('|') {
        return None;
    }
    let inner = line.trim_start_matches('|').trim_end_matches('|');
    Some(inner.split('|').map(|c| c.trim().to_string()).collect())
}

/// The rows of the measure table: the lines whose first cell is an id `M-<n>`.
fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter_map(cells)
        .filter(|c| {
            c.first().is_some_and(|id| {
                id.strip_prefix("M-")
                    .is_some_and(|n| !n.is_empty() && n.chars().all(|ch| ch.is_ascii_digit()))
            })
        })
        .collect()
}

/// The problems of the rows and of the line `Contamination:`; empty when all is right.
fn row_problems(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let rows = rows(text);
    for id in ids() {
        let n = rows.iter().filter(|r| r[0] == id).count();
        if n == 0 {
            out.push(format!("{id}: no row in the measure table"));
        } else if n > 1 {
            out.push(format!("{id}: {n} rows in the measure table, one is needed"));
        }
    }
    // The line must stand above the measure table: before its first row.
    let first_row = text
        .lines()
        .position(|l| cells(l).is_some_and(|c| c[0].starts_with("M-")))
        .unwrap_or(usize::MAX);
    let line = text
        .lines()
        .position(|l| l.starts_with("Contamination:"));
    match line {
        None => out.push("no line starting with `Contamination:`".to_string()),
        Some(i) if i > first_row => {
            out.push("the line `Contamination:` is not above the measure table".to_string())
        }
        Some(_) => {}
    }
    out
}

fn cell_is_good(cell: &str) -> bool {
    if let Some(reason) = cell.strip_prefix(MARKER) {
        return reason.split_whitespace().count() >= 3;
    }
    cell == "pass" || cell == "fail" || cell.chars().any(|c| c.is_ascii_digit())
}

/// The cells of S and P (columns 3 and 4) that are not a value or a marker with a reason.
fn cell_problems(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for r in rows(text) {
        for (col, who) in [(2, "S"), (3, "P")] {
            let cell = r.get(col).map(String::as_str).unwrap_or("");
            if !cell_is_good(cell) {
                out.push(format!("{} {who}: bad cell `{cell}`", r[0]));
            }
        }
    }
    out
}

fn table(rows: &[(&str, &str, &str)]) -> String {
    let mut t = String::from("Contamination: none\n\n| Id | Measure | S | P |\n|---|---|---|---|\n");
    for (id, s, p) in rows {
        t.push_str(&format!("| {id} | a measure | {s} | {p} |\n"));
    }
    t
}

fn full_table(s: &str, p: &str) -> String {
    let all: Vec<(String, String, String)> = ids()
        .into_iter()
        .map(|i| (i, s.to_string(), p.to_string()))
        .collect();
    let refs: Vec<(&str, &str, &str)> = all
        .iter()
        .map(|(i, s, p)| (i.as_str(), s.as_str(), p.as_str()))
        .collect();
    table(&refs)
}

fn read_report() -> String {
    let path = ticket_file("comparison.md");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("the report {} cannot be read: {e}", path.display()))
}

#[test]
fn every_measure_has_one_row() {
    // Cases on table texts.
    assert!(row_problems(&full_table("1", "2")).is_empty());
    let without = full_table("1", "2").replace("| M-7 |", "| X-7 |");
    let p = row_problems(&without);
    assert!(p.iter().any(|m| m.starts_with("M-7:")), "{p:?}");
    let twice = format!("{}| M-3 | again | 1 | 1 |\n", full_table("1", "2"));
    let p = row_problems(&twice);
    assert!(p.iter().any(|m| m.starts_with("M-3:")), "{p:?}");
    let no_line = full_table("1", "2").replace("Contamination: none\n", "");
    let p = row_problems(&no_line);
    assert!(p.iter().any(|m| m.contains("Contamination:")), "{p:?}");
    let below = format!("{}\nContamination: none\n", full_table("1", "2").replace("Contamination: none\n", ""));
    let p = row_problems(&below);
    assert!(p.iter().any(|m| m.contains("not above")), "{p:?}");

    let problems = row_problems(&read_report());
    assert!(problems.is_empty(), "the report has problems:\n{}", problems.join("\n"));
}

#[test]
fn every_cell_has_a_value_or_a_reason() {
    // Cases on table texts.
    for good in ["0", "12 of 14", "pass", "fail", "not measured: the tool is missing"] {
        let p = cell_problems(&full_table(good, good));
        assert!(p.is_empty(), "`{good}` must pass: {p:?}");
    }
    for bad in ["", "TBD", "not measured:", "not measured: n/a", "not measured: no data", "text"] {
        let p = cell_problems(&full_table(bad, "1"));
        assert!(p.iter().any(|m| m.starts_with("M-1 S:")), "`{bad}` must fail: {p:?}");
        let p = cell_problems(&full_table("1", bad));
        assert!(p.iter().any(|m| m.starts_with("M-18 P:")), "`{bad}` must fail in P: {p:?}");
    }

    let problems = cell_problems(&read_report());
    assert!(problems.is_empty(), "the report has bad cells:\n{}", problems.join("\n"));
}

#[test]
fn hidden_tests_match_their_hash() {
    let hash_path = ticket_file("hidden-tests.sha256");
    let spec_path = ticket_file("hidden-tests.spec.ts");
    let hash_line = std::fs::read_to_string(&hash_path)
        .unwrap_or_else(|e| panic!("hidden-tests.sha256 cannot be read: {e}"));
    let spec = std::fs::read(&spec_path)
        .unwrap_or_else(|e| panic!("hidden-tests.spec.ts cannot be read: {e}"));
    let line = hash_line.trim_end_matches('\n');
    let (hex, name) = line
        .split_once("  ")
        .unwrap_or_else(|| panic!("hidden-tests.sha256 has a line of another form: `{line}`"));
    assert_eq!(hex.len(), 64, "the hash is not 64 digits: `{hex}`");
    assert!(
        hex.chars().all(|c| c.is_ascii_hexdigit()),
        "the hash has a non-hex digit: `{hex}`"
    );
    assert_eq!(name, "hidden-tests.spec.ts", "the file name in the hash line");
    let actual: String = Sha256::digest(&spec)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(actual, hex, "the SHA-256 of hidden-tests.spec.ts is not the committed one");
}
