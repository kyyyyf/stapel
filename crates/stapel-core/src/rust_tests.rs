//! Test functions of a Rust file, read by a lexer; the file is never compiled, so a `}` or `//` inside
//! a literal ends nothing. Tokens drop comments, white space between them becomes one space, and string,
//! char and raw literals are kept byte for byte.
//!
//! Two readings:
//! - The step tests of `stapel check` (STP-4, "Step test": `test_functions`, `helper_text`,
//!   `with_tests_from`): a function with the attribute `#[test]` at the top level or inside a
//!   top-level `proptest! { … }`; its text runs from its first attribute to its closing brace.
//! - The tests of `stapel pyramid` (STP-51, STP-56: `test_details`): also in inline modules at any
//!   depth and inside `proptest!`, also with an attribute path that ends in `test` (`#[tokio::test]`);
//!   its calls and strings are read from its body only.

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    Punct(char),
    Word,
    Literal,
}

#[derive(Debug, Clone)]
struct Token {
    kind: Kind,
    text: String,
    /// The character range of the token in the source.
    start: usize,
    end: usize,
}

fn lex(src: &str) -> Vec<Token> {
    lex_with_comments(src).0
}

/// The tokens and the character ranges of the line comments (`//` up to the end of the line, the line
/// feed excluded) that the lexer saw outside literals and block comments.
fn lex_with_comments(src: &str) -> (Vec<Token>, Vec<(usize, usize)>) {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut comments = Vec::new();
    let mut i = 0;
    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            let start = i;
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            comments.push((start, i));
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            let mut depth = 0usize;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if let Some(end) = raw_string_end(&c, i) {
            out.push(Token {
                kind: Kind::Literal,
                text: c[i..end].iter().collect(),
                start: i,
                end,
            });
            i = end;
        } else if ch == '"' || (ch == 'b' && c.get(i + 1) == Some(&'"')) {
            let start = i;
            i += if ch == 'b' { 2 } else { 1 };
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i = (i + 1).min(c.len());
            out.push(Token {
                kind: Kind::Literal,
                text: c[start..i].iter().collect(),
                start,
                end: i,
            });
        } else if ch == '\'' {
            let start = i;
            if c.get(i + 1) == Some(&'\\') {
                // The quote, the backslash and the escaped character, then up to the closing quote.
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
                i = (i + 1).min(c.len());
                out.push(Token {
                    kind: Kind::Literal,
                    text: c[start..i].iter().collect(),
                    start,
                    end: i,
                });
            } else if c.get(i + 2) == Some(&'\'') {
                i += 3;
                out.push(Token {
                    kind: Kind::Literal,
                    text: c[start..i].iter().collect(),
                    start,
                    end: i,
                });
            } else {
                // A lifetime or a label.
                i += 1;
                while i < c.len() && word(c[i]) {
                    i += 1;
                }
                out.push(Token {
                    kind: Kind::Word,
                    text: c[start..i].iter().collect(),
                    start,
                    end: i,
                });
            }
        } else if word(ch) {
            let start = i;
            while i < c.len() && word(c[i]) {
                i += 1;
            }
            out.push(Token {
                kind: Kind::Word,
                text: c[start..i].iter().collect(),
                start,
                end: i,
            });
        } else {
            out.push(Token {
                kind: Kind::Punct(ch),
                text: ch.to_string(),
                start: i,
                end: i + 1,
            });
            i += 1;
        }
    }
    (out, comments)
}

/// The end of a raw string literal (`r"…"`, `r#"…"#`, `br"…"`) starting at `i`, if one does.
fn raw_string_end(c: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    if c.get(j) == Some(&'b') {
        j += 1;
    }
    if c.get(j) != Some(&'r') {
        return None;
    }
    if i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_') {
        return None;
    }
    j += 1;
    let mut hashes = 0;
    while c.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    if c.get(j) != Some(&'"') {
        return None;
    }
    j += 1;
    while j < c.len() {
        if c[j] == '"' && (1..=hashes).all(|k| c.get(j + k) == Some(&'#')) {
            return Some(j + 1 + hashes);
        }
        j += 1;
    }
    Some(c.len())
}

fn is(t: &Token, ch: char) -> bool {
    t.kind == Kind::Punct(ch)
}

/// The index after the `]` that closes the `[` at `open`.
fn close_bracket(tokens: &[Token], open: usize) -> usize {
    let mut depth = 0usize;
    for (k, t) in tokens.iter().enumerate().skip(open) {
        if is(t, '[') {
            depth += 1;
        } else if is(t, ']') {
            depth -= 1;
            if depth == 0 {
                return k + 1;
            }
        }
    }
    tokens.len()
}

/// The index after the `}` that closes the `{` at `open`.
fn close_brace(tokens: &[Token], open: usize) -> usize {
    let mut depth = 0usize;
    for (k, t) in tokens.iter().enumerate().skip(open) {
        if is(t, '{') {
            depth += 1;
        } else if is(t, '}') {
            depth -= 1;
            if depth == 0 {
                return k + 1;
            }
        }
    }
    tokens.len()
}

fn join(tokens: &[Token]) -> String {
    tokens
        .iter()
        .map(|t| t.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether the tokens inside `#[…]` are a path `a::…::test` of two or more words, followed by nothing or
/// by arguments in parentheses.
fn is_test_path(inner: &[Token]) -> bool {
    let path_end = inner
        .iter()
        .position(|t| is(t, '('))
        .unwrap_or(inner.len());
    if path_end < inner.len() && !inner.last().is_some_and(|t| is(t, ')')) {
        return false;
    }
    let path = &inner[..path_end];
    // word (`::` word)*, each `::` as two `:` tokens.
    let mut words = 0;
    let mut k = 0;
    while k < path.len() {
        if path[k].kind != Kind::Word {
            return false;
        }
        words += 1;
        k += 1;
        if k == path.len() {
            break;
        }
        if !(is(&path[k], ':') && path.get(k + 1).is_some_and(|t| is(t, ':'))) {
            return false;
        }
        k += 2;
        if k == path.len() {
            return false;
        }
    }
    words >= 2 && path.last().is_some_and(|t| t.text == "test")
}

/// Ranges of test functions among the items of `tokens[start..end]`.
fn scan(
    tokens: &[Token],
    start: usize,
    end: usize,
    top: bool,
    modules: bool,
    prefix: Option<&str>,
    out: &mut Vec<(String, usize, usize)>,
) {
    let mut i = start;
    while i < end {
        let t = &tokens[i];
        // An inline module `mod name { … }`, when its tests count (STP-51), at any depth.
        if modules
            && top
            && t.kind == Kind::Word
            && t.text == "mod"
            && tokens.get(i + 1).is_some_and(|t| t.kind == Kind::Word)
            && tokens.get(i + 2).is_some_and(|t| is(t, '{'))
        {
            let close = close_brace(tokens, i + 2);
            let inner = prefix.map(|p| format!("{p}{}::", tokens[i + 1].text));
            scan(
                tokens,
                i + 3,
                close.saturating_sub(1),
                true,
                true,
                inner.as_deref(),
                out,
            );
            i = close;
            continue;
        }
        // `proptest! {` or `proptest::proptest! {` at top level.
        let qualified = t.kind == Kind::Word
            && t.text == "proptest"
            && tokens.get(i + 1).is_some_and(|t| is(t, ':'))
            && tokens.get(i + 2).is_some_and(|t| is(t, ':'))
            && tokens
                .get(i + 3)
                .is_some_and(|t| t.kind == Kind::Word && t.text == "proptest");
        let m = if qualified { i + 3 } else { i };
        if top
            && tokens[m].kind == Kind::Word
            && tokens[m].text == "proptest"
            && tokens.get(m + 1).is_some_and(|t| is(t, '!'))
            && tokens.get(m + 2).is_some_and(|t| is(t, '{'))
        {
            let close = close_brace(tokens, m + 2);
            // When modules count, an inline module inside the macro is entered too (STP-56 CR2-4).
            scan(
                tokens,
                m + 3,
                close.saturating_sub(1),
                modules,
                modules,
                prefix,
                out,
            );
            i = close;
            continue;
        }
        if is(t, '#') {
            // A run of attributes, then the item they belong to.
            let attrs_start = i;
            let mut test = false;
            while i < end && is(&tokens[i], '#') {
                let mut open = i + 1;
                if tokens.get(open).is_some_and(|t| is(t, '!')) {
                    open += 1;
                }
                if !tokens.get(open).is_some_and(|t| is(t, '[')) {
                    break;
                }
                let after = close_bracket(tokens, open);
                let inner = &tokens[open + 1..after.saturating_sub(1).max(open + 1)];
                if inner.len() == 1 && inner[0].kind == Kind::Word && inner[0].text == "test" {
                    test = true;
                }
                // When modules count (the pyramid), a path of two or more words ending in `test`,
                // with or without arguments, also marks a test (STP-56 SR1-11): `#[tokio::test]`.
                if modules && is_test_path(inner) {
                    test = true;
                }
                i = after;
            }
            if i == attrs_start {
                i += 1;
                continue;
            }
            let mut k = i;
            while k < end
                && tokens[k].kind == Kind::Word
                && ["pub", "async", "unsafe", "const", "extern"].contains(&tokens[k].text.as_str())
            {
                k += 1;
                if tokens.get(k).is_some_and(|t| is(t, '(')) {
                    while k < end && !is(&tokens[k], ')') {
                        k += 1;
                    }
                    k += 1;
                }
            }
            if test
                && k + 1 < end
                && tokens[k].kind == Kind::Word
                && tokens[k].text == "fn"
                && tokens[k + 1].kind == Kind::Word
            {
                let name = format!("{}{}", prefix.unwrap_or(""), tokens[k + 1].text);
                // The body is the first `{` outside parentheses and brackets; a `;` there means
                // no body.
                let mut b = k + 2;
                let mut depth = 0usize;
                while b < end {
                    let t = &tokens[b];
                    if is(t, '(') || is(t, '[') {
                        depth += 1;
                    } else if is(t, ')') || is(t, ']') {
                        depth = depth.saturating_sub(1);
                    } else if depth == 0 && (is(t, '{') || is(t, ';')) {
                        break;
                    }
                    b += 1;
                }
                let close = if b < end && is(&tokens[b], '{') {
                    close_brace(tokens, b)
                } else {
                    b + 1
                };
                out.push((name, attrs_start, close.min(tokens.len())));
                i = close;
            }
            continue;
        }
        if is(t, '{') {
            i = close_brace(tokens, i);
            continue;
        }
        i += 1;
    }
}

/// The test functions of a file, in file order, as (name, text).
pub fn test_functions(src: &str) -> Vec<(String, String)> {
    let tokens = lex(src);
    let mut ranges = Vec::new();
    scan(&tokens, 0, tokens.len(), true, false, None, &mut ranges);
    ranges
        .into_iter()
        .map(|(name, a, b)| (name, join(&tokens[a..b])))
        .collect()
}

/// A test function with what `stapel pyramid` reads of it (STP-51).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestDetail {
    pub name: String,
    /// The line of its `fn`, counted from 1.
    pub line: usize,
    /// The names of the macros `name! { … }` whose block holds the test.
    pub macros: Vec<String>,
    /// The names that the test calls: a word followed by `(` or by `::<…>(`.
    pub calls: Vec<String>,
    /// The string literals of the test, as written (quotes and prefix included).
    pub strings: Vec<String>,
    /// The line comment right above the test (above its doc comment lines and attributes), as written
    /// with its `//` and without trailing white space; none when the line above holds no such comment.
    pub mark: Option<String>,
    /// The line (from 1) of the mark.
    pub mark_line: Option<usize>,
}

/// The line comments of `src` that start with `// stapel:`, as `(line from 1, text)` with trailing white
/// space dropped, in file order. Text inside literals and block comments is no comment.
pub fn mark_comments(src: &str) -> Vec<(usize, String)> {
    let (_, comments) = lex_with_comments(src);
    let chars: Vec<char> = src.chars().collect();
    comments
        .into_iter()
        .filter_map(|(start, end)| {
            let text: String = chars[start..end].iter().collect();
            let rest = text.strip_prefix("//")?.trim_start();
            rest.starts_with("stapel:").then(|| {
                let line = chars[..start].iter().filter(|c| **c == '\n').count() + 1;
                (line, text.trim_end().to_string())
            })
        })
        .collect()
}

/// The Rust keywords that a `(` may follow; none of them is a call (STP-56: `fn() -> u8` is a type).
const KEYWORDS: [&str; 16] = [
    "fn", "if", "while", "match", "return", "in", "for", "let", "as", "mut", "ref", "move", "impl",
    "dyn", "where", "else",
];

/// The index after the `>` that closes the `<` at `open`, if the angle brackets are balanced.
fn close_angle(tokens: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (k, t) in tokens.iter().enumerate().skip(open) {
        if is(t, '<') {
            depth += 1;
        } else if is(t, '>') && !(k > 0 && is(&tokens[k - 1], '-') && tokens[k - 1].end == t.start) {
            // The `>` of `->` closes nothing (STP-56 CR2-3).
            depth -= 1;
            if depth == 0 {
                return Some(k + 1);
            }
        } else if is(t, ';') || is(t, '{') || is(t, '}') {
            return None;
        }
    }
    None
}

/// The test functions of a file with their lines and their facts, in file order; tests inside inline
/// modules count.
pub fn test_details(src: &str) -> Vec<TestDetail> {
    let (tokens, comments) = lex_with_comments(src);
    let chars: Vec<char> = src.chars().collect();
    // The line comments that stand alone on their line, by line (from 0): the text of the comment.
    let mut alone: std::collections::HashMap<usize, String> = std::collections::HashMap::new();
    {
        let mut starts = vec![0usize];
        starts.extend(
            chars
                .iter()
                .enumerate()
                .filter(|(_, ch)| **ch == '\n')
                .map(|(i, _)| i + 1),
        );
        for (s, e) in &comments {
            let row = starts.partition_point(|n| n <= s) - 1;
            if chars[starts[row]..*s].iter().all(|ch| ch.is_whitespace()) {
                alone.insert(row, chars[*s..*e].iter().collect::<String>().trim_end().to_string());
            }
        }
    }
    // The token ranges of the blocks `name! { … }`.
    let mut blocks: Vec<(String, usize, usize)> = Vec::new();
    for i in 0..tokens.len() {
        if tokens[i].kind == Kind::Word
            && tokens.get(i + 1).is_some_and(|t| is(t, '!'))
            && tokens.get(i + 2).is_some_and(|t| is(t, '{'))
        {
            blocks.push((tokens[i].text.clone(), i + 2, close_brace(&tokens, i + 2)));
        }
    }
    let mut ranges = Vec::new();
    scan(&tokens, 0, tokens.len(), true, true, Some(""), &mut ranges);
    let mut newlines = Vec::new();
    for (i, ch) in src.chars().enumerate() {
        if ch == '\n' {
            newlines.push(i);
        }
    }
    ranges
        .into_iter()
        .filter(|(_, a, b)| a < b)
        .map(|(name, a, b)| {
            let at = tokens[a..b]
                .iter()
                .find(|t| t.kind == Kind::Word && t.text == "fn")
                .map_or(tokens[a].start, |t| t.start);
            let mut macros: Vec<String> = Vec::new();
            for (m, open, close) in &blocks {
                if *open < a && b <= *close && !macros.contains(m) {
                    macros.push(m.clone());
                }
            }
            let mut calls = Vec::new();
            let mut strings = Vec::new();
            // The body starts at the first `{` outside parentheses and brackets after the `fn`.
            let fn_at = (a..b)
                .find(|k| tokens[*k].kind == Kind::Word && tokens[*k].text == "fn")
                .unwrap_or(a);
            let mut open = 0usize;
            let mut body = b;
            for k in fn_at..b {
                if is(&tokens[k], '(') || is(&tokens[k], '[') {
                    open += 1;
                } else if is(&tokens[k], ')') || is(&tokens[k], ']') {
                    open = open.saturating_sub(1);
                } else if open == 0 && is(&tokens[k], '{') {
                    body = k;
                    break;
                }
            }
            for k in body..b {
                let t = &tokens[k];
                // A string literal token holds a double quote and does not start as a char literal.
                if t.kind == Kind::Literal && t.text.contains('"') && !t.text.starts_with('\'') {
                    strings.push(t.text.clone());
                } else if t.kind == Kind::Word && !KEYWORDS.contains(&t.text.as_str()) {
                    let next = k + 1;
                    let called = if tokens.get(next).is_some_and(|t| is(t, '(')) {
                        true
                    } else if tokens.get(next).is_some_and(|t| is(t, ':'))
                        && tokens.get(next + 1).is_some_and(|t| is(t, ':'))
                        && tokens.get(next + 2).is_some_and(|t| is(t, '<'))
                    {
                        close_angle(&tokens, next + 2)
                            .is_some_and(|e| tokens.get(e).is_some_and(|t| is(t, '(')))
                    } else {
                        false
                    };
                    if called {
                        calls.push(t.text.clone());
                    }
                }
            }
            // The first line of the test is the line of its first token; the doc comment lines right
            // above it belong to it.
            let mut row = newlines.partition_point(|n| *n < tokens[a].start);
            while row > 0 && alone.get(&(row - 1)).is_some_and(|c| c.starts_with("///")) {
                row -= 1;
            }
            let mark = row
                .checked_sub(1)
                .and_then(|above| alone.get(&above))
                .filter(|c| !c.starts_with("///"))
                .cloned();
            let mark_line = mark.as_ref().map(|_| row);
            TestDetail {
                mark_line,
                name,
                line: newlines.partition_point(|n| *n < at) + 1,
                macros,
                calls,
                strings,
                mark,
            }
        })
        .collect()
}

/// The source text and name of each test function, byte for byte, in file order.
fn test_spans(src: &str) -> Vec<(String, String, usize, usize)> {
    let c: Vec<char> = src.chars().collect();
    let tokens = lex(src);
    let mut ranges = Vec::new();
    scan(&tokens, 0, tokens.len(), true, false, None, &mut ranges);
    ranges
        .into_iter()
        .filter(|(_, a, b)| a < b)
        .map(|(name, a, b)| {
            let (s, e) = (tokens[a].start, tokens[b - 1].end);
            (name, c[s..e].iter().collect(), s, e)
        })
        .collect()
}

/// `base` with the test functions named in `names` replaced by their text in `newer` (STP-37 AC-10).
/// A named test missing in `newer` is left as it is in `base`.
pub fn with_tests_from(base: &str, newer: &str, names: &[String]) -> String {
    let c: Vec<char> = base.chars().collect();
    let from = test_spans(newer);
    let mut out = String::new();
    let mut at = 0;
    for (name, _, s, e) in test_spans(base) {
        if !names.contains(&name) {
            continue;
        }
        if let Some((_, text, _, _)) = from.iter().find(|(n, ..)| *n == name) {
            out.extend(&c[at..s]);
            out.push_str(text);
            at = e;
        }
    }
    out.extend(&c[at..]);
    out
}

/// STP-83: the name and the words of each test of a file, inline modules and attribute paths that end
/// in `test` included (the name has the module path in front), in file order; and the words of the rest
/// of the file. Comments and blanks are no words.
pub fn tests_and_rest(src: &str) -> (Vec<(String, String)>, String) {
    let tokens = lex(src);
    let mut ranges = Vec::new();
    scan(&tokens, 0, tokens.len(), true, true, Some(""), &mut ranges);
    ranges.retain(|(_, a, b)| a < b);
    let mut keep = vec![true; tokens.len()];
    for (_, a, b) in &ranges {
        keep[*a..*b].iter_mut().for_each(|k| *k = false);
    }
    let tests = ranges
        .into_iter()
        .map(|(name, a, b)| (name, join(&tokens[a..b])))
        .collect();
    let rest: Vec<Token> = tokens
        .into_iter()
        .zip(keep)
        .filter_map(|(t, k)| k.then_some(t))
        .collect();
    (tests, join(&rest))
}

/// The file's text as tokens without its test functions: the helpers and other items.
pub fn helper_text(src: &str) -> String {
    let tokens = lex(src);
    let mut ranges = Vec::new();
    scan(&tokens, 0, tokens.len(), true, false, None, &mut ranges);
    let mut keep = vec![true; tokens.len()];
    for (_, a, b) in ranges {
        keep[a..b].iter_mut().for_each(|k| *k = false);
    }
    let kept: Vec<Token> = tokens
        .into_iter()
        .zip(keep)
        .filter_map(|(t, k)| k.then_some(t))
        .collect();
    join(&kept)
}
