//! STP-87 AC-1: the headings, fences and comments of `ticket.md` follow the Terms of the one Markdown rule.

use stapel_core::markdown::scan;

/// The heading of the first line of `text`.
fn heading_of(text: &str) -> Option<(usize, String)> {
    scan(text).remove(0).heading
}

// AC-1: the title of a heading and its closing run of `#`.
#[test]
fn closing_run() {
    let title = |text: &str, level: usize, title: &str| {
        assert_eq!(heading_of(text), Some((level, title.to_string())), "{text:?}");
    };
    let none = |text: &str| assert_eq!(heading_of(text), None, "{text:?}");

    // A `#` that sticks to the title is part of it.
    title("## C#", 2, "C#");
    title("## a#", 2, "a#");
    title("### F# and C#", 3, "F# and C#");
    // A run of `#` after a blank or a tab goes away.
    title("## Spec ##", 2, "Spec");
    title("# a\t#", 1, "a");
    title("## C# ##", 2, "C#");
    title("## Spec   ##   ", 2, "Spec");
    // A title of only `#` stays as it is.
    title("## ##", 2, "##");
    title("## #", 2, "#");
    // No title, no Heading.
    none("#");
    none("## ");
    none("##\t");
    // A tab after the run of `#` is enough.
    title("#\tx", 1, "x");
    // Seven `#` are no Heading.
    none("####### x");
    title("###### x", 6, "x");
    // Three blanks before the Heading, not four.
    title("   ## x", 2, "x");
    none("    ## x");
}

// AC-1: what a Fence or a Comment is, and that the line after it is read again.
#[test]
fn fences_and_comments() {
    /// Each line of `text` up to the last `## C#` heading says whether it is a Block line; the line
    /// with the heading is the last of `flags` and shows that the block ended before it.
    fn check(text: &str, flags: &[bool]) {
        let lines = scan(text);
        let got: Vec<bool> = lines.iter().take(flags.len()).map(|l| l.in_block).collect();
        assert_eq!(got, flags, "{text:?}");
        assert_eq!(
            lines[flags.len() - 1].heading,
            Some((2, "C#".to_string())),
            "{text:?}"
        );
    }

    // Each kind of Fence.
    check("```\n# x\n```\n## C#", &[true, true, true, false]);
    check("~~~\n# x\n~~~\n## C#", &[true, true, true, false]);
    // A longer run: a shorter run, or another character, does not close it.
    check(
        "````\n```\n# x\n~~~~\n````\n## C#",
        &[true, true, true, true, true, false],
    );
    check("~~~~\n~~~\n# x\n~~~~\n## C#", &[true, true, true, true, false]);
    // A closing run longer than the opening run, and a Fence with an info string.
    check("```rust\n# x\n`````\n## C#", &[true, true, true, false]);
    // Backticks after the opening run: no Fence; the lines after it are read as text.
    check("``` a`b\n# x\n## C#", &[false, false, false]);
    // A tilde Fence may have backticks in its info string.
    check("~~~ a`b\n# x\n~~~\n## C#", &[true, true, true, false]);
    // Three blanks before the opening run, not four.
    check("   ```\n# x\n   ```\n## C#", &[true, true, true, false]);
    check("    ```\n## C#", &[false, false]);
    // White space after the closing run closes it, also U+00A0; text after it does not.
    check("```\n# x\n``` \t\n## C#", &[true, true, true, false]);
    check("```\n# x\n```\u{a0}\n## C#", &[true, true, true, false]);
    check("```\n# x\n``` x\n```\n## C#", &[true, true, true, true, false]);

    // A Fence in a Comment and a Comment in a Fence.
    check("<!--\n```\n# x\n-->\n## C#", &[true, true, true, true, false]);
    check("```\n<!--\n# x\n```\n## C#", &[true, true, true, true, false]);
    check("```\n<!-- x -->\n# x\n```\n## C#", &[true, true, true, true, false]);
    // A Comment of one line, and text after `-->`.
    check("<!-- a -->\n## C#", &[true, false]);
    check("<!-- a\n# x\n--> tail\n## C#", &[true, true, true, false]);
    check("   <!-- a\n# x\n-->\n## C#", &[true, true, true, false]);
    // Four blanks before `<!--`: text.
    check("    <!--\n# x\n## C#", &[false, false, false]);

    // CRLF and a lone CR end a line.
    check("```\r\n# x\r\n```\r\n## C#\r\n", &[true, true, true, false]);
    check("```\r# x\r```\r## C#\r", &[true, true, true, false]);
    check("<!--\r# x\r-->\r## C#", &[true, true, true, false]);
}
