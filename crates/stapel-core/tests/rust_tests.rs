//! STP-4 step 3 drift review: the lexer behind "Step test" and its text.

use stapel_core::rust_tests::{helper_text, test_functions};

fn names(src: &str) -> Vec<String> {
    test_functions(src).into_iter().map(|(n, _)| n).collect()
}

fn text_of(src: &str, name: &str) -> String {
    test_functions(src)
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no test {name} in {src}"))
        .1
}

// D3-1: a `;` inside the signature does not end the function.
#[test]
fn signature_with_semicolon_keeps_the_body() {
    let src = "#[test]\nfn t() -> [u8; 4] {\n    let body_marker = [1u8; 4];\n    body_marker\n}\n";
    assert!(
        text_of(src, "t").contains("body_marker"),
        "{:?}",
        test_functions(src)
    );
}

// D3-2: an escaped quote char literal is one literal; what follows is read normally.
#[test]
fn escaped_char_literals_do_not_swallow_code() {
    let src = "#[test]\nfn a() {\n    let q = '\\'';\n    let b = '}';\n    let s = \"x\";\n}\n\n#[test]\nfn b() {}\n";
    assert_eq!(names(src), ["a", "b"]);
    let a = text_of(src, "a");
    assert!(
        a.contains("'\\''") && a.contains("'}'") && a.contains("\"x\""),
        "{a}"
    );
}
// D3-3: the rules of the Terms: literals byte for byte, comments (doc comments too) dropped,
// raw strings, nested comments, lifetimes, attribute runs, `proptest!`, nested and other tests.
#[test]
fn lexer_follows_the_terms() {
    let src = r####"
/// A doc comment.
fn helper<'a>(x: &'a str) -> &'a str { x }

#[test]
#[ignore]
fn raw() {
    let r = r#"} // not a comment "#;
    let b = b"}";
    /* outer /* inner } */ still comment } */
    let c = '"';
}

#[tokio::test]
async fn not_a_step_test() {}

mod nested {
    #[test]
    fn inner() {}
}

proptest! {
    #[test]
    fn property(x in 0..10u32) { prop_assert!(x < 10); }
}
"####;
    assert_eq!(names(src), ["raw", "property"]);
    let raw = text_of(src, "raw");
    assert!(raw.starts_with("# [ test ] # [ ignore ] fn raw"), "{raw}");
    assert!(raw.contains("r#\"} // not a comment \"#"), "{raw}");
    assert!(raw.contains("b\"}\""), "{raw}");
    assert!(!raw.contains("inner") && !raw.contains("still"), "{raw}");
    assert!(raw.contains("'\"'"), "{raw}");
    assert!(
        helper_text(src).contains("helper < 'a >"),
        "{}",
        helper_text(src)
    );

    let docs_changed = src.replace("/// A doc comment.", "/// Another doc comment.");
    assert_eq!(helper_text(src), helper_text(&docs_changed));
    let spaced = src.replace("let c = '\"';", "let   c =\n '\"' ;");
    assert_eq!(text_of(src, "raw"), text_of(&spaced, "raw"));
    let literal = src.replace("not a comment", "not  a comment");
    assert_ne!(text_of(src, "raw"), text_of(&literal, "raw"));
}

// STP-56 AC-1 (CR2-2): byte chars and chars that hold a double quote are no strings.
#[test]
fn byte_chars_are_no_strings() {
    let src = "#[test]\nfn t() {\n    let a = b'\"';\n    let b = b'\\'';\n    let c = '\"';\n}\n";
    let found = stapel_core::rust_tests::test_details(src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].strings.is_empty(), "{found:?}");
    let with_string = src.replace("let c = '\"';", "let c = '\"';\n    let d = \"x\";");
    let found = stapel_core::rust_tests::test_details(&with_string);
    assert_eq!(found[0].strings, ["\"x\""], "{found:?}");
}

// STP-56 AC-9 (XR1-7): the facts of one test: line, macros, calls and strings of the body, mark.
#[test]
fn details_of_a_test() {
    let src = "use x::y;\n\
               proptest! {\n\
               \x20   // stapel: level=unit\n\
               \x20   /// A doc line.\n\
               \x20   #[test]\n\
               \x20   #[ignore]\n\
               \x20   fn d(v in strategy(3)) {\n\
               \x20       helper(\"in body\");\n\
               \x20       golden::<u8>(v);\n\
               \x20   }\n\
               }\n";
    let found = stapel_core::rust_tests::test_details(src);
    assert_eq!(found.len(), 1, "{found:?}");
    let d = &found[0];
    assert_eq!(d.name, "d");
    assert_eq!(d.line, 7);
    assert_eq!(d.macros, ["proptest"]);
    assert_eq!(d.calls, ["helper", "golden"]);
    assert_eq!(d.strings, ["\"in body\""]);
    assert_eq!(d.mark.as_deref(), Some("// stapel: level=unit"));
    assert_eq!(d.mark_line, Some(3));
}

// STP-56 AC-2 (CR2-3): a `->` inside a turbofish does not close it.
#[test]
fn arrow_in_turbofish() {
    let src = "#[test]\nfn t() {\n    golden::<fn() -> u8>(x);\n    other::<Vec<u8>>(y);\n    let z = not::<u8>;\n}\n";
    let found = stapel_core::rust_tests::test_details(src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].calls, ["golden", "other"], "{found:?}");
}

// STP-56 AC-4 (SR1-11): an attribute path that ends in `test` gives a test for the pyramid only.
#[test]
fn path_test_attributes() {
    let src = "#[tokio::test]\nasync fn a() {}\n\
               #[tokio::test(flavor = \"multi_thread\")]\nasync fn b() {}\n\
               #[async_std::test]\nasync fn c() {}\n\
               #[tokio::main]\nasync fn d() {}\n\
               #[test_case(1)]\nfn e(x: u8) {}\n\
               #[my_test]\nfn f() {}\n";
    let found = stapel_core::rust_tests::test_details(src);
    let names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["a", "b", "c"], "{found:?}");
    assert!(test_functions(src).is_empty(), "{:?}", test_functions(src));
}

// STP-56 AC-3 (CR2-4): an inline module inside `proptest!` is entered.
#[test]
fn modules_in_proptest() {
    let src = "proptest! {\n    mod m {\n        #[test]\n        fn p(x in 0..3u8) {}\n    }\n    #[test]\n    fn q(x in 0..3u8) {}\n}\n";
    let found = stapel_core::rust_tests::test_details(src);
    let names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["m::p", "q"], "{found:?}");
    for d in &found {
        assert_eq!(d.macros, ["proptest"], "{found:?}");
    }
}
