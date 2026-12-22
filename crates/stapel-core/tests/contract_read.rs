//! STP-75 step 1: the Contract parts of a Description and the changes between two texts.

use stapel_core::contract::{changes, Kind};

fn description(risk: &str, goals: &str, promise: &str, tail: &str) -> String {
    format!(
        "Source: x.\n\n### Frame\n\n**Problem.** A problem.\n\n**Plan item:** 1.1.\n\n**Risk tags:** {risk}\n\n**Non-goals.** {goals}\n\n**Promise (closed list).** {promise}\n\n1. Level. It works.\n2. Contract. **Bold** inside.\n\n**Size.** Small.\n{tail}"
    )
}

fn base() -> String {
    description("`guard`.", "None.", "Items 1 to 2.", "")
}

fn named(old: &str, new: &str) -> Vec<String> {
    changes(old, new)
        .into_iter()
        .map(|c| {
            let word = match c.kind {
                Kind::Changed => "changed",
                Kind::Missing => "missing",
                Kind::Twice => "twice",
            };
            format!("{} {word}", c.part)
        })
        .collect()
}

#[test]
fn parts_and_changes() {
    let old = base();
    assert!(named(&old, &old).is_empty());

    // Each part changed.
    assert_eq!(
        named(&old, &description("`interface`.", "None.", "Items 1 to 2.", "")),
        ["risk tags changed"]
    );
    assert_eq!(
        named(&old, &description("`guard`.", "Some.", "Items 1 to 2.", "")),
        ["non-goals changed"]
    );
    assert_eq!(
        named(&old, &description("`guard`.", "None.", "Items 1 to 3.", "")),
        ["promise changed"]
    );

    // A rewrapped promise and runs of blanks are the same text.
    assert!(named(
        &old,
        &description("`guard`.", "None.", "Items\n1   to\t2.", "")
    )
    .is_empty());

    // The rest of the Frame, Decisions and the places block give no name.
    let other = old
        .replace("A problem.", "Another problem.")
        .replace("Small.", "Large.")
        .replace("**Plan item:** 1.1.", "**Plan item:** 1.2.");
    assert!(named(&old, &other).is_empty());
    let with_tail = format!(
        "{old}\n<!-- stapel:places:begin -->\n- place: a.rs\n<!-- stapel:places:end -->\n\n## Decisions\n\n- A decision.\n"
    );
    let changed_tail = with_tail
        .replace("- place: a.rs", "- place: b.rs")
        .replace("A decision.", "Another decision.");
    assert!(named(&with_tail, &changed_tail).is_empty());
    assert!(named(&old, &with_tail).is_empty());

    // Both promise labels start a promise (neither is missing), but the label line is part of the text.
    let plain = old.replace("**Promise (closed list).**", "**Promise.**");
    assert_eq!(named(&old, &plain), ["promise changed"]);
    assert!(named(&plain, &plain).is_empty());
    // Text inside the label counts.
    let in_label = old.replace("**Risk tags:**", "**Risk tags: none**");
    assert_eq!(named(&old, &in_label), ["risk tags changed"]);
    // A label with no closing `**` keeps its whole line.
    let open = old.replace("**Non-goals.** None.", "**Non-goals. None.");
    assert_eq!(named(&old, &open), ["non-goals changed"]);
    let open_other = old.replace("**Non-goals.** None.", "**Non-goals. Some.");
    assert_eq!(named(&open, &open_other), ["non-goals changed"]);

    // The part ends at a places block: text after it is not the promise.
    let after_block = old.replace(
        "**Size.** Small.",
        "<!-- stapel:places:begin -->\n- place: a.rs\n<!-- stapel:places:end -->\nLoose words.\n\n**Size.** Small.",
    );
    assert!(named(&old, &after_block).is_empty());

    // A promise line that starts with other bold text: the part goes on.
    let bold = old.replace("1. Level. It works.", "**Level.** It works.");
    assert_eq!(named(&old, &bold), ["promise changed"]);
    assert!(named(&bold, &bold).is_empty());
    let bold_later = bold.replace("**Bold** inside", "**Bold** elsewhere");
    assert_eq!(named(&bold, &bold_later), ["promise changed"]);
    // A list item with bold text inside the promise belongs to it.
    let item = old.replace("**Bold** inside", "**Bold** outside");
    assert_eq!(named(&old, &item), ["promise changed"]);

    // `**Not promised.**` added and removed.
    let with_np = description("`guard`.", "None.", "Items 1 to 2.", "\n**Not promised.** Nothing.\n");
    assert_eq!(named(&old, &with_np), ["not promised changed"]);
    assert_eq!(named(&with_np, &old), ["not promised changed"]);

    // A part in a code fence is no part.
    let fenced = old.replace("**Non-goals.** None.\n\n", "").replace(
        "**Size.** Small.",
        "**Size.** Small.\n\n```\n**Non-goals.** None.\n```",
    );
    assert_eq!(named(&old, &fenced), ["non-goals missing"]);

    // A part twice; a part missing.
    let twice = old.replace(
        "**Size.** Small.",
        "**Risk tags:** `guard`.\n\n**Size.** Small.",
    );
    assert_eq!(named(&old, &twice), ["risk tags twice"]);
    let gone = old.replace("**Promise (closed list).** Items 1 to 2.", "");
    assert!(named(&old, &gone).contains(&"promise missing".to_string()));

    // The Delta changed, added and removed.
    let delta = "\n### Spec delta\n\n#### Added A-1\n\nThe tool works.\n";
    let with_delta = format!("{old}{delta}");
    assert_eq!(named(&old, &with_delta), ["spec delta changed"]);
    assert_eq!(named(&with_delta, &old), ["spec delta changed"]);
    assert!(named(&with_delta, &with_delta).is_empty());
    assert_eq!(
        named(&with_delta, &with_delta.replace("The tool works", "The tool fails")),
        ["spec delta changed"]
    );
    assert!(named(&with_delta, &with_delta.replace("works.", "works.\n")).is_empty());
}
