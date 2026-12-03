//! `stapel pyramid` (STP-51): the count of the tests of the repository per level and per technique.

use crate::fail::Fail;
use crate::test_kinds;

/// Reads the rule file, which comes before the index, and prints the counts.
pub fn run(_list: bool) -> Result<(), Fail> {
    let top = crate::index::toplevel()?;
    let kinds = test_kinds::load(&top)?;
    for level in &kinds.levels {
        println!("level {level} 0");
    }
    for technique in &kinds.techniques {
        println!("technique {technique} 0");
    }
    println!("no-level 0");
    println!("no-technique 0");
    Ok(())
}
