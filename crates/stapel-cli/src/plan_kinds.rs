//! STP-61: the Kinds table of the Test plan, `### Kinds` with the header `| Level | Technique | Tests |`.

/// One row of the Kinds table: the level and the technique as written, and the tests in backticks.
#[derive(Debug, PartialEq, Eq)]
pub struct KindsRow {
    pub level: String,
    pub technique: String,
    pub tests: Vec<String>,
}

/// The lines of the `## Test plan` section, outside fenced code blocks, up to the next `## ` heading.
fn test_plan_lines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut inside = false;
    let mut fenced = false;
    for line in text.lines() {
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if line.starts_with("## ") {
            inside = line.trim_end() == "## Test plan";
            continue;
        }
        if inside {
            out.push(line);
        }
    }
    out
}

fn cells(line: &str) -> Vec<&str> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner.split('|').map(str::trim).collect()
}

fn test_names(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| s.contains("::"))
        .map(|s| s.trim().to_string())
        .collect()
}

/// The tests named in the tables of the Test plan other than the Kinds table, in the order of the text.
pub fn planned_tests(text: &str) -> Vec<String> {
    let lines = test_plan_lines(text);
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        if !lines[at].starts_with('|') {
            at += 1;
            continue;
        }
        let end = lines[at..]
            .iter()
            .position(|l| !l.starts_with('|'))
            .map_or(lines.len(), |n| at + n);
        let block = &lines[at..end];
        at = end;
        let head = cells(block[0]);
        if block.len() < 2 || head == ["Level", "Technique", "Tests"] {
            continue;
        }
        for row in &block[2..] {
            for (i, cell) in cells(row).into_iter().enumerate() {
                if matches!(head.get(i).copied(), Some("Test" | "Tests")) {
                    for name in test_names(cell) {
                        if !out.contains(&name) {
                            out.push(name);
                        }
                    }
                }
            }
        }
    }
    out
}

/// True when `a` and `b` name the same test: the names are equal byte for byte.
pub fn same_test(a: &str, b: &str) -> bool {
    a == b
}

/// The rows of the Kinds table of the Test plan; `None` when the section has no `### Kinds` heading
/// followed, before the next heading, by a table with the header `Level`, `Technique`, `Tests`.
pub fn kinds_table(text: &str) -> Option<Vec<KindsRow>> {
    let lines = test_plan_lines(text);
    let mut at = 0;
    while at < lines.len() {
        if lines[at].trim_end() != "### Kinds" {
            at += 1;
            continue;
        }
        at += 1;
        while at < lines.len() && !lines[at].starts_with('#') {
            if lines[at].starts_with('|')
                && cells(lines[at]) == ["Level", "Technique", "Tests"]
                && lines.get(at + 1).is_some_and(|l| l.starts_with('|'))
            {
                let mut rows = Vec::new();
                for row in lines[at + 2..].iter().take_while(|l| l.starts_with('|')) {
                    let c = cells(row);
                    rows.push(KindsRow {
                        level: c.first().copied().unwrap_or("").to_string(),
                        technique: c.get(1).copied().unwrap_or("").to_string(),
                        tests: c
                            .get(2)
                            .map(|t| {
                                t.split('`')
                                    .skip(1)
                                    .step_by(2)
                                    .filter(|s| s.contains("::"))
                                    .map(|s| s.trim().to_string())
                                    .collect()
                            })
                            .unwrap_or_default(),
                    });
                }
                return Some(rows);
            }
            at += 1;
        }
    }
    None
}
