use stapel_core::page::hunks;

fn text(lines: &[&str]) -> String {
    let mut s = lines.join("\n");
    s.push('\n');
    s
}

fn numbered(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("l{i}")).collect()
}

fn join(v: &[String]) -> String {
    text(&v.iter().map(String::as_str).collect::<Vec<_>>())
}

#[test]
fn groups_near_changes() {
    let old = numbered(30);
    // changes at lines 10 and 15: 5 lines apart, one hunk
    let mut near = old.clone();
    near[9] = "x10".into();
    near[14] = "x15".into();
    let h = hunks(&join(&old), &join(&near), 1);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].starts_with("@@ line 8 @@\n"), "{}", h[0]);
    assert!(h[0].contains("-l10\n+x10\n"), "{}", h[0]);
    assert!(h[0].contains("-l15\n+x15\n"), "{}", h[0]);

    // changes at lines 10 and 16: 6 lines apart, two hunks
    let mut far = old.clone();
    far[9] = "x10".into();
    far[15] = "x16".into();
    let h = hunks(&join(&old), &join(&far), 1);
    assert_eq!(h.len(), 2, "{h:?}");
    assert!(h[0].starts_with("@@ line 8 @@\n"), "{}", h[0]);
    assert!(h[1].starts_with("@@ line 14 @@\n"), "{}", h[1]);

    // only deleted lines at the end
    let short = join(&old[..28].to_vec());
    let h = hunks(&join(&old), &short, 1);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].contains("-l29\n-l30"), "{}", h[0]);
    assert!(!h[0].contains("\n+"), "{}", h[0]);

    // an empty current text
    let h = hunks(&text(&["a", "b"]), "", 5);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].starts_with("@@ line 5 @@\n"), "{}", h[0]);
    assert!(h[0].contains("-a\n-b"), "{}", h[0]);

    // a control character is one space
    let h = hunks("a\n", "a\tb\u{1}\n", 1);
    assert_eq!(h.len(), 1);
    assert!(h[0].contains("+a b "), "{}", h[0]);
    assert!(h[0].contains("-a"), "{}", h[0]);

    // equal texts give no hunk
    assert!(hunks("a\nb\n", "a\nb\n", 1).is_empty());
}

#[test]
fn numbers_lines_from_the_heading() {
    let old = text(&["a", "b", "c"]);
    let new = text(&["a", "B", "c"]);
    // first line of the section at line 1 and at line 40
    let h = hunks(&old, &new, 1);
    assert_eq!(h, vec!["@@ line 1 @@\n a\n-b\n+B\n c".to_string()], "{h:?}");
    let h = hunks(&old, &new, 40);
    assert_eq!(h[0].lines().next(), Some("@@ line 40 @@"), "{h:?}");

    // a hunk at the first line of the section
    let h = hunks(&text(&["a", "b"]), &text(&["A", "b"]), 40);
    assert_eq!(h[0], "@@ line 40 @@\n-a\n+A\n b");

    // deleted lines before a kept line: the line that follows them
    let h = hunks(
        &text(&["a", "b", "c", "d", "e", "f", "g", "h"]),
        &text(&["a", "b", "c", "f", "g", "h"]),
        10,
    );
    assert_eq!(h[0].lines().next(), Some("@@ line 11 @@"), "{h:?}");
}

#[test]
fn appended_line_at_the_end() {
    // texts with no newline at the end, as `page_text` passes them
    let h = hunks("a\nb", "a\nb\nc", 1);
    assert_eq!(h, vec!["@@ line 1 @@\n a\n b\n+c".to_string()], "{h:?}");

    let h = hunks("a\nb\nc", "a\nb", 1);
    assert_eq!(h, vec!["@@ line 1 @@\n a\n b\n-c".to_string()], "{h:?}");
}
