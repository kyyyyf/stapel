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

#[test]
fn comments_and_other_headings() {
    let old = base();
    let with_promise = |promise: &str| description("`guard`.", "None.", promise, "");

    // A comment of one line with text behind it inside the promise: added and changed.
    let one_line = with_promise("Items 1 to 2.\n<!-- note --> Extra words.");
    assert_eq!(named(&old, &one_line), ["promise changed"]);
    assert_eq!(named(&one_line, &old), ["promise changed"]);
    assert!(named(&one_line, &one_line).is_empty());
    let one_line_changed = with_promise("Items 1 to 2.\n<!-- note --> Other words.");
    assert_eq!(named(&one_line, &one_line_changed), ["promise changed"]);
    // The comment text itself belongs to the part.
    let one_line_text = with_promise("Items 1 to 2.\n<!-- other --> Extra words.");
    assert_eq!(named(&one_line, &one_line_text), ["promise changed"]);

    // The last line of a longer comment with text behind it, and the comment text.
    let long = with_promise("Items 1 to 2.\n<!--\nnote\nend --> tail words.");
    assert_eq!(named(&old, &long), ["promise changed"]);
    assert!(named(&long, &long).is_empty());
    let long_tail = with_promise("Items 1 to 2.\n<!--\nnote\nend --> other words.");
    assert_eq!(named(&long, &long_tail), ["promise changed"]);
    let long_text = with_promise("Items 1 to 2.\n<!--\nother\nend --> tail words.");
    assert_eq!(named(&long, &long_text), ["promise changed"]);

    // A label inside a comment is no label; a heading inside a comment ends nothing.
    let label = with_promise("Items 1 to 2.\n<!--\n**Non-goals.** Other.\n-->");
    assert_eq!(named(&old, &label), ["promise changed"]);
    let label_changed = with_promise("Items 1 to 2.\n<!--\n**Non-goals.** Else.\n-->");
    assert_eq!(named(&label, &label_changed), ["promise changed"]);
    let heading_one = with_promise("Items 1 to 2.\n<!--\n### Hidden\n-->\nTail one.");
    let heading_two = with_promise("Items 1 to 2.\n<!--\n### Hidden\n-->\nTail two.");
    assert_eq!(named(&heading_one, &heading_two), ["promise changed"]);
    let heading_text = with_promise("Items 1 to 2.\n<!--\n### Shown\n-->\nTail one.");
    assert_eq!(named(&heading_one, &heading_text), ["promise changed"]);

    // The places block ends the part and stays out of the text, beside a comment too.
    let comment = old.replace("**Size.** Small.", "<!-- note --> Extra words.\n\n**Size.** Small.");
    let block = |place: &str| {
        comment.replace(
            "**Size.** Small.",
            &format!(
                "<!-- stapel:places:begin -->\n- place: {place}\n<!-- stapel:places:end -->\n\n**Size.** Small."
            ),
        )
    };
    let with_block = block("a.rs");
    assert!(named(&comment, &with_block).is_empty());
    assert!(named(&with_block, &block("b.rs")).is_empty());
    let after_comment = with_promise("Items 1 to 2.\n<!-- note --> Extra words.");
    let promise_block = after_comment.replace(
        "**Size.** Small.",
        "<!-- stapel:places:begin -->\n- place: a.rs\n<!-- stapel:places:end -->\n\n**Size.** Small.",
    );
    assert!(named(&after_comment, &promise_block).is_empty());
    assert!(named(&promise_block, &promise_block.replace("a.rs", "b.rs")).is_empty());

    // A comment that is the same in both texts gives no name.
    assert!(named(&one_line, &one_line.replace("Small.", "Large.")).is_empty());

    // A line that starts with a Frame label in Decisions or in the Delta is no part.
    let decisions = format!("{old}\n## Decisions\n\n**Promise.** A decision.\n\n**Risk tags:** none.\n");
    assert!(named(&old, &decisions).is_empty());
    assert!(named(&decisions, &decisions).is_empty());
    assert!(named(&decisions, &old).is_empty());
    let delta = format!("{old}\n### Spec delta\n\n**Promise.** In the delta.\n");
    assert_eq!(named(&old, &delta), ["spec delta changed"]);
    assert!(named(&delta, &delta).is_empty());
    assert_eq!(
        named(&delta, &delta.replace("In the delta", "Still in the delta")),
        ["spec delta changed"]
    );
    // It does not replace a missing part.
    let gone = old.replace("**Promise (closed list).** Items 1 to 2.", "");
    let gone_decisions = format!("{gone}\n## Decisions\n\n**Promise.** A decision.\n");
    assert!(named(&old, &gone_decisions).contains(&"promise missing".to_string()));
    let gone_delta = format!("{gone}\n### Spec delta\n\n**Promise.** In the delta.\n");
    assert!(named(&old, &gone_delta).contains(&"promise missing".to_string()));

    // The comment lines of a part and of the Delta are in the text the reviewer reads.
    let text = stapel_core::contract::contract_text(&long);
    assert!(text.contains("note") && text.contains("tail words"));
    let delta_comment = format!("{old}\n### Spec delta\n\n<!-- delta note --> Words.\n");
    assert_eq!(named(&delta, &delta_comment), ["spec delta changed"]);
    assert!(stapel_core::contract::contract_text(&delta_comment).contains("delta note"));
}

// AC-27
#[test]
fn tags_have_one_label() {
    let frame = |label: &str| {
        format!("Source: x.\n\n### Frame\n\n**Problem.** A problem.\n\n{label} `guard`.\n\n**Size.** Small.\n")
    };
    for label in ["**Risk tags:**", "**Risk tags.**", "**Risk tags**"] {
        assert_eq!(
            stapel_core::review::frame_tags(&frame(label)),
            ["guard"],
            "label {label}"
        );
    }
    let none = "Source: x.\n\n### Frame\n\n**Problem.** A problem.\n\n**Size.** Small. `guard`.\n";
    assert!(stapel_core::review::frame_tags(none).is_empty());
}
