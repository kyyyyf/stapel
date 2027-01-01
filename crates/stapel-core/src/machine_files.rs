//! The seven files of a ticket folder that only `stapel` writes. The guard, the dirty tree and the import
//! each read this list with their own rule for upper case and for other files.

pub const MACHINE_FILES: [&str; 7] = [
    "merge-request.md",
    "report.md",
    "state.json",
    "decisions.jsonl",
    "findings.jsonl",
    "runs.jsonl",
    "tokens.jsonl",
];
