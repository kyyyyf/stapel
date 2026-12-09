//! STP-62 AC-1: `stapel brief KEY STEP` prints the part `## Places` with the places the step names.

mod common;

use common::{repo_with_ticket, set_section, stapel};
use std::path::Path;

const GOLDEN: &str = "tests/golden/brief_places.txt";

const FRAME: &str = "### Frame\n\n\
    **Problem.** The thing.\n\n\
    <!-- stapel:places:begin -->\n\
    - places: 2 indexed, 0 unknown, 1 new, 0 not indexed\n\
    - place: src/a.rs\n\
    - place: src/b.rs\n\
    - new: src/c.rs\n\
    <!-- stapel:places:end -->\n\n\
    **Promise.** One item.";

const PLAN: &str = "1. One. Names AC-1 and changes `b.rs` and `src/c.rs`.";

const SPEC: &str = "| № | Criterion | Test |\n|---|---|---|\n\
    | AC-1 | One. | `brief_places::names_places` |";

// AC-1
#[test]
fn names_places() {
    let repo = repo_with_ticket();
    let dir: &Path = repo.path();
    set_section(dir, "ABC-1", "Description", FRAME);
    set_section(dir, "ABC-1", "Plan", PLAN);
    set_section(dir, "ABC-1", "Spec", SPEC);
    let out = stapel(dir)
        .args(["brief", "ABC-1", "1"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let golden =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN)).unwrap();
    assert_eq!(text, golden);
}
