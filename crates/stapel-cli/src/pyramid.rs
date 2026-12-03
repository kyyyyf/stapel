//! `stapel pyramid` (STP-51): the count of the tests of the repository per level and per technique.

use crate::fail::Fail;
use crate::index::FoundTest;
use crate::test_kinds::{self, Rule};

/// Whether the conditions of `rule` hold for `test`; all of them must.
fn holds(rule: &Rule, test: &FoundTest) -> bool {
    let c = &rule.conditions;
    c.place.is_none_or(|place| place == test.place)
        && c.binary_mention.is_none_or(|want| want == test.binary_mention)
        && c.in_macro.as_ref().is_none_or(|m| test.macros.contains(m))
        && c
            .call_prefix
            .as_ref()
            .is_none_or(|p| test.calls.iter().any(|call| call.starts_with(p.as_str())))
        && c
            .string_contains
            .as_ref()
            .is_none_or(|s| test.strings.iter().any(|lit| lit.contains(s.as_str())))
}

/// The level of `test`: the first level rule that holds, in file order.
fn level_of<'a>(rules: &'a [Rule], test: &FoundTest) -> Option<&'a str> {
    rules
        .iter()
        .find(|rule| holds(rule, test))
        .map(|rule| rule.name.as_str())
}

/// Reads the rule file, which comes before the index, and prints the counts.
pub fn run(list: bool) -> Result<(), Fail> {
    let top = crate::index::toplevel()?;
    let kinds = test_kinds::load(&top)?;
    let tests = crate::index::compiled_tests(&top)?;
    let mut sorted: Vec<&FoundTest> = tests.iter().collect();
    sorted.sort_by(|a, b| {
        a.path
            .as_bytes()
            .cmp(b.path.as_bytes())
            .then(a.line.cmp(&b.line))
    });
    let levelled: Vec<(&FoundTest, Option<&str>, Option<&str>)> = sorted
        .into_iter()
        .map(|test| {
            (
                test,
                level_of(&kinds.level_rules, test),
                level_of(&kinds.technique_rules, test),
            )
        })
        .collect();
    if list {
        for (test, level, technique) in &levelled {
            println!(
                "{} {} {}:{} {}",
                level.unwrap_or("-"),
                technique.unwrap_or("-"),
                test.path,
                test.line,
                test.name
            );
        }
    }
    for level in &kinds.levels {
        let count = levelled
            .iter()
            .filter(|(_, l, _)| *l == Some(level.as_str()))
            .count();
        println!("level {level} {count}");
    }
    for technique in &kinds.techniques {
        let count = levelled
            .iter()
            .filter(|(_, _, t)| *t == Some(technique.as_str()))
            .count();
        println!("technique {technique} {count}");
    }
    let unlevelled: Vec<&FoundTest> = levelled
        .iter()
        .filter(|(_, l, _)| l.is_none())
        .map(|(test, _, _)| *test)
        .collect();
    println!("no-level {}", unlevelled.len());
    println!("no-technique {}", levelled.iter().filter(|(_, _, t)| t.is_none()).count());
    for test in unlevelled {
        println!("unlevelled {}:{} {}", test.path, test.line, test.name);
    }
    Ok(())
}
