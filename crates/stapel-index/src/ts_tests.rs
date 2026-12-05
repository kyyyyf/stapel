//! The tests of a TS test file (STP-54): the calls of `it` and `test` at the top level and in `describe`
//! calls, with the line of the call and the name the `describe` titles and the title give.

use tree_sitter::Node;

/// One test: the line (from 1) of its call and its name, the titles of its `describe` calls and its own
/// title joined by one space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TsTest {
    pub line: usize,
    pub name: String,
    /// The callees of the body: a name or a dotted path, and for a path or a call on a call result its
    /// last member too.
    pub calls: Vec<String>,
    /// The values of the string and template literals of the body.
    pub strings: Vec<String>,
    /// Whether a title of the name is a template title: a title of a `.each` call or a template literal
    /// that holds a placeholder.
    pub template: bool,
    /// The line comment right above the call (its `//` included, trailing white space dropped); none when
    /// the line above holds no comment that stands alone on its line.
    pub mark: Option<String>,
    /// The line (from 1) of the mark.
    pub mark_line: Option<usize>,
}

/// The `//` comments of the program `root` that start with `// stapel:`, as `(line from 1, text)` with
/// trailing white space dropped, in source order. Text of a template literal is no comment.
pub fn mark_comments(root: Node, source: &[u8]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if node.kind() == "comment" {
            let text = text(node, source);
            if text
                .strip_prefix("//")
                .is_some_and(|rest| rest.trim_start().starts_with("stapel:"))
            {
                out.push((node.start_position().row + 1, text.trim_end().to_string()));
            }
            continue;
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    out.sort();
    out
}

/// The `//` comment node that ends on the line right above `statement` and stands alone on its line.
fn mark_above(statement: Node, source: &[u8]) -> Option<String> {
    let comment = statement.prev_sibling().filter(|c| c.kind() == "comment")?;
    let row = statement.start_position().row;
    let text = text(comment, source);
    if comment.end_position().row + 1 != row
        || comment.start_position().row != comment.end_position().row
        || !text.starts_with("//")
    {
        return None;
    }
    let line_start = comment.start_byte() - comment.start_position().column;
    let before = std::str::from_utf8(&source[line_start..comment.start_byte()]).ok()?;
    before
        .chars()
        .all(char::is_whitespace)
        .then(|| text.trim_end().to_string())
}

/// Whether `title` holds a placeholder: `%s`, `%d`, `%i`, `%p`, `%j`, `%o`, `%#`, `$` and an identifier,
/// or `${`. `%%` is no placeholder.
pub fn has_placeholder(title: &str) -> bool {
    let chars: Vec<char> = title.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        match chars[at] {
            '%' => match chars.get(at + 1) {
                Some('%') => at += 1,
                Some('s' | 'd' | 'i' | 'p' | 'j' | 'o' | '#') => return true,
                _ => {}
            },
            '$' => {
                if chars
                    .get(at + 1)
                    .is_some_and(|c| *c == '{' || c.is_alphabetic() || *c == '_' || *c == '$')
                {
                    return true;
                }
            }
            _ => {}
        }
        at += 1;
    }
    false
}

/// The callees and the literals under `node`, in source order.
fn collect(node: Node, source: &[u8], calls: &mut Vec<String>, strings: &mut Vec<String>) {
    match node.kind() {
        "call_expression" => {
            if let Some(callee) = node.child_by_field_name("function") {
                match callee.kind() {
                    "identifier" => calls.push(text(callee, source).to_string()),
                    "member_expression" => {
                        if let Some(property) = callee.child_by_field_name("property") {
                            let last = text(property, source).to_string();
                            let path = callee
                                .child_by_field_name("object")
                                .and_then(|o| dotted(o, source));
                            if let Some(path) = path {
                                calls.push(format!("{path}.{last}"));
                            }
                            calls.push(last);
                        }
                    }
                    _ => {}
                }
            }
        }
        "string" | "template_string" => {
            if let Some(value) = title_of(node, source) {
                strings.push(value);
            }
        }
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect(child, source, calls, strings);
    }
}

/// The dotted path `a.b.c` of an identifier or member chain; none for another node.
fn dotted(node: Node, source: &[u8]) -> Option<String> {
    match node.kind() {
        "identifier" | "this" => Some(text(node, source).to_string()),
        "member_expression" => {
            let object = dotted(node.child_by_field_name("object")?, source)?;
            let property = node.child_by_field_name("property")?;
            Some(format!("{object}.{}", text(property, source)))
        }
        _ => None,
    }
}

fn is_function(node: Node) -> bool {
    matches!(
        node.kind(),
        "arrow_function" | "function_expression" | "function"
    )
}

/// What a call is, by its callee.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Test,
    Describe,
}

fn text<'a>(node: Node, source: &'a [u8]) -> &'a str {
    std::str::from_utf8(&source[node.byte_range()]).unwrap_or("")
}

/// The kind of the call whose callee is `callee`: `test`, `it` or `describe`, with `.only`, `.skip` (and
/// `.todo` for a test) or `.each(...)`.
fn kind_of(callee: Node, source: &[u8]) -> Option<Kind> {
    let base = |name: &str, member: Option<&str>| -> Option<Kind> {
        let kind = match name {
            "test" | "it" => Kind::Test,
            "describe" => Kind::Describe,
            _ => return None,
        };
        match (kind, member) {
            (_, None) => Some(kind),
            (_, Some("only" | "skip")) => Some(kind),
            (Kind::Test, Some("todo")) => Some(kind),
            _ => None,
        }
    };
    match callee.kind() {
        "identifier" => base(text(callee, source), None),
        "member_expression" => {
            let object = callee.child_by_field_name("object")?;
            let property = callee.child_by_field_name("property")?;
            if object.kind() != "identifier" {
                return None;
            }
            base(text(object, source), Some(text(property, source)))
        }
        // `test.each(table)(title, body)`
        "call_expression" => {
            let inner = callee.child_by_field_name("function")?;
            if inner.kind() != "member_expression" {
                return None;
            }
            let object = inner.child_by_field_name("object")?;
            let property = inner.child_by_field_name("property")?;
            if object.kind() != "identifier" || text(property, source) != "each" {
                return None;
            }
            base(text(object, source), None)
        }
        _ => None,
    }
}

/// The value of a string or template literal; none for another node.
fn title_of(node: Node, source: &[u8]) -> Option<String> {
    match node.kind() {
        "string" => {
            let mut out = String::new();
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                match child.kind() {
                    "string_fragment" => out.push_str(text(child, source)),
                    "escape_sequence" => {
                        let raw = text(child, source);
                        out.push_str(&match raw.chars().nth(1) {
                            Some('n') => "\n".to_string(),
                            Some('t') => "\t".to_string(),
                            Some('r') => "\r".to_string(),
                            Some(c) if raw.len() == 2 => c.to_string(),
                            _ => raw.to_string(),
                        });
                    }
                    _ => {}
                }
            }
            Some(out)
        }
        "template_string" => {
            let raw = text(node, source);
            Some(raw.strip_prefix('`')?.strip_suffix('`')?.to_string())
        }
        _ => None,
    }
}

/// The statements of the body of the function node `node`; none when it is no function with a block.
fn body_of(node: Node) -> Option<Node> {
    match node.kind() {
        "arrow_function" | "function_expression" | "function" => {
            node.child_by_field_name("body").filter(|b| b.kind() == "statement_block")
        }
        _ => None,
    }
}

fn walk(block: Node, source: &[u8], titles: &mut Vec<(String, bool)>, out: &mut Vec<TsTest>) {
    let mut cursor = block.walk();
    for statement in block.named_children(&mut cursor) {
        if statement.kind() != "expression_statement" {
            continue;
        }
        let Some(call) = statement.named_child(0).filter(|c| c.kind() == "call_expression") else {
            continue;
        };
        let Some(kind) = call
            .child_by_field_name("function")
            .and_then(|f| kind_of(f, source))
        else {
            continue;
        };
        let Some(arguments) = call.child_by_field_name("arguments") else {
            continue;
        };
        let mut arg_cursor = arguments.walk();
        let mut args = arguments.named_children(&mut arg_cursor);
        let Some(first) = args.next() else {
            continue;
        };
        let Some(title) = title_of(first, source) else {
            continue;
        };
        let each = call
            .child_by_field_name("function")
            .is_some_and(|f| f.kind() == "call_expression");
        let template =
            (each || first.kind() == "template_string") && has_placeholder(&title);
        match kind {
            Kind::Test => {
                let mut parts: Vec<(String, bool)> = titles.clone();
                parts.push((title, template));
                let template = parts.iter().any(|p| p.1);
                let parts: Vec<String> = parts.into_iter().map(|p| p.0).collect();
                let (mut calls, mut strings) = (Vec::new(), Vec::new());
                if let Some(function) = args.find(|a| is_function(*a)) {
                    collect(function, source, &mut calls, &mut strings);
                }
                let mark = mark_above(statement, source);
                out.push(TsTest {
                    line: call.start_position().row + 1,
                    name: parts.join(" "),
                    calls,
                    strings,
                    template,
                    mark_line: mark.as_ref().map(|_| statement.start_position().row),
                    mark,
                });
            }
            Kind::Describe => {
                if let Some(body) = args.find_map(body_of) {
                    titles.push((title, template));
                    walk(body, source, titles, out);
                    titles.pop();
                }
            }
        }
    }
}

/// The tests of the parsed program `root` of a TS file, in source order.
pub fn tests(root: Node, source: &[u8]) -> Vec<TsTest> {
    let mut out = Vec::new();
    walk(root, source, &mut Vec::new(), &mut out);
    out
}
