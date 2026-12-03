//! `stapel pyramid` (STP-51): the count of the tests of the repository per level and per technique.

use crate::fail::Fail;
use crate::index::FoundTest;
use crate::test_kinds::{self, Rule};

/// Whether the conditions of `rule` hold for `test`. Until the later steps the condition `binary_mention`
/// holds for no test (`binary_mention = false` holds for every test), and the conditions of the
/// techniques never hold.
fn holds(rule: &Rule, test: &FoundTest) -> bool {
    let c = &rule.conditions;
    c.place.is_none_or(|place| place == test.place)
        && c.binary_mention != Some(true)
        && c.in_macro.is_none()
        && c.call_prefix.is_none()
        && c.string_contains.is_none()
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
    let levelled: Vec<(&FoundTest, Option<&str>)> = tests
        .iter()
        .map(|test| (test, level_of(&kinds.level_rules, test)))
        .collect();
    if list {
        for (test, level) in &levelled {
            println!(
                "{} - {}:{} {}",
                level.unwrap_or("-"),
                test.path,
                test.line,
                test.name
            );
        }
    }
    for level in &kinds.levels {
        let count = levelled
            .iter()
            .filter(|(_, l)| *l == Some(level.as_str()))
            .count();
        println!("level {level} {count}");
    }
    for technique in &kinds.techniques {
        println!("technique {technique} 0");
    }
    println!("no-level {}", levelled.iter().filter(|(_, l)| l.is_none()).count());
    println!("no-technique {}", tests.len());
    Ok(())
}
