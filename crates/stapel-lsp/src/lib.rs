//! LSP server for Zed: section actions and diagnostics on the ticket documents.

use lsp_server::{Connection, ErrorCode, Message, Notification, Response};
use lsp_types::{
    CodeAction, CodeActionOrCommand, CodeActionParams, CodeActionProviderCapability, Command,
    Diagnostic, DiagnosticSeverity, DidChangeTextDocumentParams, DidCloseTextDocumentParams,
    DidOpenTextDocumentParams, DidSaveTextDocumentParams, ExecuteCommandOptions,
    ExecuteCommandParams, InitializeParams, LogMessageParams, MessageType, Position,
    PublishDiagnosticsParams, Range, ServerCapabilities, ShowMessageParams,
    TextDocumentSyncCapability, TextDocumentSyncKind, TextDocumentSyncOptions,
    TextDocumentSyncSaveOptions, Uri,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// A ticket document: its root, its key and whether it is `page.md`.
pub struct TicketDoc {
    pub root: PathBuf,
    pub key: String,
    pub is_page: bool,
}

/// Classifies a URI as a ticket document; `None` for anything else.
pub fn classify(uri: &Uri) -> Option<TicketDoc> {
    let doc = locate(uri)?;
    let text = std::fs::read_to_string(doc.root.join(".stapel/stapel.toml")).ok()?;
    let config = stapel_core::config::Config::parse_at(&text, &doc.root).ok()?;
    stapel_core::tickets::key_number(&config, &doc.key)?;
    Some(doc)
}

/// The place of a URI: `ticket.md` or `page.md` in a ticket folder with a `state.json`; the
/// configuration is not read.
fn locate(uri: &Uri) -> Option<TicketDoc> {
    let doc = locate_path(uri)?;
    let key_dir = doc.root.join(".stapel/tickets").join(&doc.key);
    if !key_dir.join("state.json").is_file() {
        return None;
    }
    Some(doc)
}

/// The place of a URI by its path alone: nothing on disk is read.
fn locate_path(uri: &Uri) -> Option<TicketDoc> {
    if !uri.scheme()?.as_str().eq_ignore_ascii_case("file") {
        return None;
    }
    let decoded = uri.path().as_estr().decode().into_string().ok()?;
    let path = PathBuf::from(decoded.as_ref() as &str);
    if !path.is_absolute() {
        return None;
    }
    let is_page = match path.file_name()?.to_str()? {
        "ticket.md" => false,
        "page.md" => true,
        _ => return None,
    };
    let key_dir = path.parent()?;
    let key = key_dir.file_name()?.to_str()?.to_string();
    let tickets = key_dir.parent()?;
    if tickets.file_name()? != "tickets" {
        return None;
    }
    let stapel = tickets.parent()?;
    if stapel.file_name()? != ".stapel" {
        return None;
    }
    let root = stapel.parent()?.to_path_buf();
    Some(TicketDoc { root, key, is_page })
}

/// The Information diagnostics on the heading of each waiting section of `text`, or the cause
/// (naming the file) when `stapel.toml` or `state.json` cannot be read.
fn waiting_diagnostics(doc: &TicketDoc, text: &str) -> Result<Option<Computed>, String> {
    let toml = doc.root.join(".stapel/stapel.toml");
    let source = std::fs::read_to_string(&toml)
        .map_err(|e| format!("cannot read {}: {e}", toml.display()))?;
    let config = stapel_core::config::Config::parse_at(&source, &doc.root)
        .map_err(|e| format!("cannot load {}: {e}", toml.display()))?;
    if stapel_core::tickets::key_number(&config, &doc.key).is_none() {
        return Ok(None);
    }
    let path = doc.root.join(format!(".stapel/tickets/{}/state.json", doc.key));
    let state = match stapel_core::state::load(&path) {
        stapel_core::state::Loaded::State(state) => state,
        // A hand-written state of STP-1 has no confirmations to compare with.
        stapel_core::state::Loaded::Legacy(_) => return Ok(None),
        stapel_core::state::Loaded::Unreadable(why) => {
            return Err(format!("cannot read {}: {why}", path.display()));
        }
    };
    let sections = stapel_core::ticket::parse(text);
    let scanned = stapel_core::ticket::scan(text);
    let mut out = Vec::new();
    let mut logs = Vec::new();
    // A Held ticket (STP-75) waits for no confirmation: its headings carry no warning.
    let held = matches!(
        stapel_core::contract::standing(
            &config,
            &sections,
            &state,
            &stapel_core::triage::ticket_records(
                &doc.root.join(format!(".stapel/tickets/{}", doc.key))
            ),
        ),
        stapel_core::contract::Standing::Held { .. }
    );
    for def in config.sections.iter().filter(|s| s.owner != "generated") {
        if stapel_core::stage::is_fresh(&config, &sections, &state, &def.id) {
            continue;
        }
        if let Some(hints) = changed_lines(&scanned, &sections, &state, &def.id, &def.title, &mut logs)
        {
            out.extend(hints);
        }
        if held {
            continue;
        }
        for (line, s) in scanned.iter().enumerate() {
            let Some((2, title)) = &s.heading else { continue };
            if !title.trim().eq_ignore_ascii_case(def.title.trim()) {
                continue;
            }
            let end = s.line.trim_end_matches('\r').encode_utf16().count();
            out.push(Diagnostic {
                range: Range::new(
                    Position::new(line as u32, 0),
                    Position::new(line as u32, end as u32),
                ),
                severity: Some(DiagnosticSeverity::WARNING),
                source: Some("stapel".to_string()),
                message: format!("waiting for confirmation (owner: {})", def.owner),
                ..Default::default()
            });
        }
    }
    Ok(Some(Computed { list: out, logs }))
}

/// The diagnostics of a buffer and the lines for the log.
struct Computed {
    list: Vec<Diagnostic>,
    /// The section id and the line for the log of each section over the limit.
    logs: Vec<(String, String)>,
}

/// The longest body or confirmed text that gets Hints, in lines.
const MAX_HINT_LINES: usize = 5000;

/// The Hints on the lines of a changed section that the line diff marks inserted against its
/// confirmed text; none for a fresh section, a section without a stored text, a missing or
/// duplicated heading, or a text of more than `MAX_HINT_LINES` lines (logged).
fn changed_lines(
    scanned: &[stapel_core::ticket::Scanned],
    sections: &[stapel_core::ticket::Section],
    state: &stapel_core::state::State,
    id: &str,
    title: &str,
    logs: &mut Vec<(String, String)>,
) -> Option<Vec<Diagnostic>> {
    let confirmed = stapel_core::stage::latest(state, id)?;
    let old_text = confirmed.text.as_deref()?;
    let body = match stapel_core::ticket::find(sections, title) {
        stapel_core::ticket::Lookup::Found(body) => body,
        _ => return None,
    };
    if stapel_core::hash::section_hash(body) == confirmed.hash {
        return None;
    }
    let heading = scanned.iter().position(|s| {
        matches!(&s.heading, Some((2, t)) if t.trim().eq_ignore_ascii_case(title.trim()))
    })?;
    let end = scanned[heading + 1..]
        .iter()
        .position(|s| matches!(s.heading, Some((2, _))))
        .map_or(scanned.len(), |i| heading + 1 + i);
    let first = heading + 1;
    let new_lines: Vec<String> = scanned[first..end]
        .iter()
        .map(|s| stapel_core::hash::normal_form(&s.line))
        .collect();
    // Split as `ticket::scan` does, with no empty element after a final line end.
    let old_unified = old_text.replace("\r\n", "\n").replace('\r', "\n");
    let mut old_lines: Vec<String> = old_unified
        .split('\n')
        .map(stapel_core::hash::normal_form)
        .collect();
    if old_unified.ends_with('\n') {
        old_lines.pop();
    }
    // Blank lines at the edges of a side are not counted.
    let counted = |lines: &[String]| {
        let first = lines.iter().position(|l| !l.is_empty());
        let last = lines.iter().rposition(|l| !l.is_empty());
        first.zip(last).map_or(0, |(f, l)| l - f + 1)
    };
    if counted(&new_lines) > MAX_HINT_LINES || counted(&old_lines) > MAX_HINT_LINES {
        logs.push((
            id.to_string(),
            format!(
                "stapel lsp: section {id} has more than {MAX_HINT_LINES} lines; no changed-line hints"
            ),
        ));
        return None;
    }
    let old_refs: Vec<&str> = old_lines.iter().map(String::as_str).collect();
    let new_refs: Vec<&str> = new_lines.iter().map(String::as_str).collect();
    let diff = similar::TextDiff::from_slices(&old_refs, &new_refs);
    let mut out = Vec::new();
    for change in diff.iter_all_changes() {
        if change.tag() != similar::ChangeTag::Insert {
            continue;
        }
        let Some(index) = change.new_index() else { continue };
        if new_lines[index].is_empty() {
            continue;
        }
        let line = first + index;
        let width = scanned[line].line.trim_end_matches('\r').encode_utf16().count();
        out.push(Diagnostic {
            range: Range::new(
                Position::new(line as u32, 0),
                Position::new(line as u32, width as u32),
            ),
            severity: Some(DiagnosticSeverity::WARNING),
            source: Some("stapel".to_string()),
            message: "changed since the last confirmation".to_string(),
            ..Default::default()
        });
    }
    Some(out)
}

/// What the server knows about the diagnostics it sent.
#[derive(Default)]
struct Published {
    /// Documents with a non-empty list on the client.
    shown: HashSet<Uri>,
    /// The last cause logged for a document, until its files read again.
    bad: HashMap<Uri, String>,
    /// The sections of a document whose long-section warning is logged and that stay long.
    long: HashMap<Uri, HashSet<String>>,
}

fn publish(connection: &Connection, uri: &Uri, diagnostics: Vec<Diagnostic>) {
    let params = PublishDiagnosticsParams {
        uri: uri.clone(),
        diagnostics,
        version: None,
    };
    let note = Notification::new("textDocument/publishDiagnostics".to_string(), params);
    let _ = connection.sender.send(Message::Notification(note));
}

/// Publishes an empty list when a list is shown, and forgets the logged cause.
fn clear(connection: &Connection, uri: &Uri, sent: &mut Published) {
    sent.bad.remove(uri);
    sent.long.remove(uri);
    if sent.shown.remove(uri) {
        publish(connection, uri, Vec::new());
    }
}

/// Publishes the diagnostics of an open `ticket.md` from its buffer; logs a bad state once.
fn refresh(connection: &Connection, docs: &HashMap<Uri, String>, uri: &Uri, sent: &mut Published) {
    let Some(text) = docs.get(uri) else { return };
    if !locate_path(uri).is_some_and(|d| !d.is_page) {
        return;
    }
    let Some(doc) = locate(uri) else {
        clear(connection, uri, sent);
        return;
    };
    match waiting_diagnostics(&doc, text) {
        Ok(Some(Computed { list, logs })) => {
            let before = sent.long.remove(uri).unwrap_or_default();
            let mut now = HashSet::new();
            for (id, message) in logs {
                now.insert(id.clone());
                if before.contains(&id) {
                    continue;
                }
                let note = Notification::new(
                    "window/logMessage".to_string(),
                    LogMessageParams {
                        typ: MessageType::WARNING,
                        message,
                    },
                );
                let _ = connection.sender.send(Message::Notification(note));
            }
            if !now.is_empty() {
                sent.long.insert(uri.clone(), now);
            }
            sent.bad.remove(uri);
            if list.is_empty() {
                sent.shown.remove(uri);
            } else {
                sent.shown.insert(uri.clone());
            }
            publish(connection, uri, list);
        }
        Ok(None) => clear(connection, uri, sent),
        Err(cause) => {
            sent.long.remove(uri);
            if sent.shown.remove(uri) {
                publish(connection, uri, Vec::new());
            }
            if sent.bad.get(uri) != Some(&cause) {
                let note = Notification::new(
                    "window/logMessage".to_string(),
                    LogMessageParams {
                        typ: MessageType::ERROR,
                        message: format!("stapel lsp: {cause}"),
                    },
                );
                let _ = connection.sender.send(Message::Notification(note));
                sent.bad.insert(uri.clone(), cause);
            }
        }
    }
}

fn button(title: String, command: &str, uri: &Uri) -> CodeActionOrCommand {
    CodeActionOrCommand::CodeAction(CodeAction {
        title: title.clone(),
        command: Some(Command {
            title,
            command: command.to_string(),
            arguments: Some(vec![serde_json::json!(uri.as_str())]),
        }),
        ..Default::default()
    })
}

/// The root of an inbox document: `<root>/.stapel/inbox.md` where `<root>/.stapel/stapel.toml` loads.
fn inbox_root(uri: &Uri) -> Option<PathBuf> {
    if !uri.scheme()?.as_str().eq_ignore_ascii_case("file") {
        return None;
    }
    let decoded = uri.path().as_estr().decode().into_string().ok()?;
    let path = PathBuf::from(decoded.as_ref() as &str);
    if !path.is_absolute() || path.file_name()? != "inbox.md" {
        return None;
    }
    let stapel = path.parent()?;
    if stapel.file_name()? != ".stapel" {
        return None;
    }
    let root = stapel.parent()?.to_path_buf();
    let text = std::fs::read_to_string(stapel.join("stapel.toml")).ok()?;
    stapel_core::config::Config::parse_at(&text, &root).ok()?;
    Some(root)
}

/// The person's fates, in the order of their buttons.
const PERSON_FATES: [&str; 4] = ["patch", "bad_plan", "defer", "no-change"];

/// The entry of an inbox line.
enum InboxEntry {
    Finding(String, String),
    Confirmation(String),
}

/// The entry that holds `line`: the nearest heading at or above it must be a `### ` entry heading.
fn inbox_entry(text: &str, line: usize) -> Option<InboxEntry> {
    let scanned = stapel_core::ticket::scan(text);
    let upto = line.min(scanned.len().checked_sub(1)?);
    let (level, title) = scanned[..=upto].iter().rev().find_map(|s| s.heading.clone())?;
    if level != 3 {
        return None;
    }
    let words: Vec<&str> = title.split_whitespace().collect();
    match words.as_slice() {
        [key, "finding", id] => Some(InboxEntry::Finding(key.to_string(), id.to_string())),
        [key, "confirmation"] => Some(InboxEntry::Confirmation(key.to_string())),
        _ => None,
    }
}

/// The buttons of an open inbox document for the entry at `line`.
fn inbox_buttons(text: &str, uri: &Uri, line: usize) -> Vec<CodeActionOrCommand> {
    let mut list = Vec::new();
    match inbox_entry(text, line) {
        Some(InboxEntry::Finding(key, id)) => {
            for fate in PERSON_FATES {
                let title = format!("answer {id}: {fate}");
                list.push(CodeActionOrCommand::CodeAction(CodeAction {
                    title: title.clone(),
                    command: Some(Command {
                        title,
                        command: "stapel.answer".to_string(),
                        arguments: Some(vec![
                            serde_json::json!(uri.as_str()),
                            serde_json::json!(key),
                            serde_json::json!(id),
                            serde_json::json!(fate),
                        ]),
                    }),
                    ..Default::default()
                }));
            }
        }
        Some(InboxEntry::Confirmation(key)) => {
            let title = format!("stapel page {key}");
            list.push(CodeActionOrCommand::CodeAction(CodeAction {
                title: title.clone(),
                command: Some(Command {
                    title,
                    command: "stapel.page".to_string(),
                    arguments: Some(vec![serde_json::json!(uri.as_str()), serde_json::json!(key)]),
                }),
                ..Default::default()
            }));
        }
        None => {}
    }
    list.push(button("stapel inbox".to_string(), "stapel.inbox", uri));
    list
}

/// The buttons of an open ticket or inbox document at `line`; none for any other URI.
fn buttons(docs: &HashMap<Uri, String>, uri: &Uri, line: usize) -> Vec<CodeActionOrCommand> {
    let Some(text) = docs.get(uri) else {
        return Vec::new();
    };
    if inbox_root(uri).is_some() {
        return inbox_buttons(text, uri, line);
    }
    let Some(doc) = classify(uri) else {
        return Vec::new();
    };
    let mut list = vec![
        button(format!("stapel status {}", doc.key), "stapel.status", uri),
        button("stapel next".to_string(), "stapel.next", uri),
        button(format!("stapel page {}", doc.key), "stapel.page", uri),
    ];
    if let Some(hash) = current_page(docs, uri, &doc) {
        let title = format!("stapel ok {}", doc.key);
        list.push(CodeActionOrCommand::CodeAction(CodeAction {
            title: title.clone(),
            command: Some(Command {
                title,
                command: "stapel.ok".to_string(),
                arguments: Some(vec![serde_json::json!(uri.as_str()), serde_json::json!(hash)]),
            }),
            ..Default::default()
        }));
    }
    list
}

/// The `ok` button's run is the child's `stapel ok KEY`, which records `via: terminal`.
///
/// The hash of `page.md` when it is a current page: on disk it is the text `stapel page KEY`
/// would write now, a section waits, and the open buffer equals the disk.
fn current_page(docs: &HashMap<Uri, String>, uri: &Uri, doc: &TicketDoc) -> Option<String> {
    if !doc.is_page {
        return None;
    }
    let text = std::fs::read_to_string(doc.root.join(".stapel/stapel.toml")).ok()?;
    let config = stapel_core::config::Config::parse_at(&text, &doc.root).ok()?;
    let waiting = stapel_core::confirm::prepare_waiting(&doc.root, &config, &doc.key).ok()?;
    if waiting.is_empty() {
        return None;
    }
    let want = stapel_core::page::page_text(&config, &waiting);
    let disk = std::fs::read(doc.root.join(format!(".stapel/tickets/{}/page.md", doc.key))).ok()?;
    if disk != want.as_bytes() || docs.get(uri)?.as_bytes() != disk.as_slice() {
        return None;
    }
    Some(stapel_core::page::page_hash(&disk))
}

/// The command names of the buttons.
pub const COMMANDS: [&str; 6] = [
    "stapel.status",
    "stapel.next",
    "stapel.page",
    "stapel.ok",
    "stapel.answer",
    "stapel.inbox",
];

fn capabilities() -> ServerCapabilities {
    ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Options(
            TextDocumentSyncOptions {
                open_close: Some(true),
                change: Some(TextDocumentSyncKind::FULL),
                save: Some(TextDocumentSyncSaveOptions::Supported(true)),
                ..Default::default()
            },
        )),
        code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
        execute_command_provider: Some(ExecuteCommandOptions {
            commands: COMMANDS.iter().map(|c| c.to_string()).collect(),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Serves LSP on standard input and output; returns the process exit code.
pub fn run() -> i32 {
    let (connection, io_threads) = Connection::stdio();
    let code = serve(&connection);
    drop(connection);
    let _ = io_threads.join();
    code
}

fn serve(connection: &Connection) -> i32 {
    let (id, params) = match connection.initialize_start() {
        Ok(pair) => pair,
        Err(_) => return 1,
    };
    if serde_json::from_value::<InitializeParams>(params).is_err() {
        return 1;
    }
    let result = serde_json::json!({ "capabilities": capabilities() });
    if connection.initialize_finish(id, result).is_err() {
        return 1;
    }
    let mut shutdown = false;
    let mut docs: HashMap<Uri, String> = HashMap::new();
    let mut sent = Published::default();
    while let Ok(msg) = connection.receiver.recv() {
        match msg {
            Message::Request(req) => {
                if shutdown {
                    reply_error(connection, req.id, ErrorCode::InvalidRequest, "shutting down");
                } else if req.method == "textDocument/codeAction" {
                    let actions = match serde_json::from_value::<CodeActionParams>(req.params) {
                        Ok(p) => {
                            // A client that asks for a kind (on format or save) gets no button.
                            if p.context.only.as_ref().is_some_and(|o| !o.is_empty()) {
                                Vec::new()
                            } else {
                                buttons(&docs, &p.text_document.uri, p.range.start.line as usize)
                            }
                        }
                        Err(e) => {
                            reply_error(connection, req.id, ErrorCode::InvalidParams, &e.to_string());
                            continue;
                        }
                    };
                    let _ = connection
                        .sender
                        .send(Message::Response(Response::new_ok(req.id, actions)));
                } else if req.method == "workspace/executeCommand" {
                    let params = match serde_json::from_value::<ExecuteCommandParams>(req.params) {
                        Ok(p) => p,
                        Err(e) => {
                            reply_error(connection, req.id, ErrorCode::InvalidParams, &e.to_string());
                            continue;
                        }
                    };
                    match button_args(&docs, &params) {
                        Ok((args, doc, label)) => {
                            if agent_shell() {
                                show(
                                    connection,
                                    MessageType::ERROR,
                                    AGENT_SHELL.to_string(),
                                );
                            } else if params.command == "stapel.ok" && !offered_page_is_current(&docs, &params, &doc) {
                                show(
                                    connection,
                                    MessageType::ERROR,
                                    format!(
                                        "stapel lsp: page.md is not current; run stapel page {} and read it again",
                                        doc.key
                                    ),
                                );
                            } else {
                                run_button(connection, &doc, &args, label);
                                rewrite_inbox(&docs, &params);
                                let open: Vec<Uri> = docs.keys().cloned().collect();
                                for uri in open {
                                    refresh(connection, &docs, &uri, &mut sent);
                                }
                            }
                            let _ = connection
                                .sender
                                .send(Message::Response(Response::new_ok(req.id, ())));
                        }
                        Err(Fail::Refuse(text)) => {
                            show(connection, MessageType::ERROR, text);
                            let _ = connection
                                .sender
                                .send(Message::Response(Response::new_ok(req.id, ())));
                        }
                        Err(Fail::Invalid(text)) => {
                            reply_error(connection, req.id, ErrorCode::InvalidParams, &text)
                        }
                    }
                } else if req.method == "shutdown" {
                    shutdown = true;
                    let _ = connection
                        .sender
                        .send(Message::Response(Response::new_ok(req.id, ())));
                } else {
                    let text = format!("unhandled method {}", req.method);
                    reply_error(connection, req.id, ErrorCode::MethodNotFound, &text);
                }
            }
            Message::Notification(note) => {
                match note.method.as_str() {
                    "exit" => return if shutdown { 0 } else { 1 },
                    "textDocument/didOpen" => {
                        if let Ok(p) = serde_json::from_value::<DidOpenTextDocumentParams>(note.params) {
                            let uri = p.text_document.uri;
                            docs.insert(uri.clone(), p.text_document.text);
                            refresh(connection, &docs, &uri, &mut sent);
                        }
                    }
                    "textDocument/didChange" => {
                        if let Ok(p) =
                            serde_json::from_value::<DidChangeTextDocumentParams>(note.params)
                        {
                            let uri = p.text_document.uri;
                            if let (Some(text), Some(slot)) =
                                (p.content_changes.into_iter().last(), docs.get_mut(&uri))
                            {
                                *slot = text.text;
                                refresh(connection, &docs, &uri, &mut sent);
                            }
                        }
                    }
                    "textDocument/didSave" => {
                        if let Ok(p) =
                            serde_json::from_value::<DidSaveTextDocumentParams>(note.params)
                        {
                            refresh(connection, &docs, &p.text_document.uri, &mut sent);
                        }
                    }
                    "textDocument/didClose" => {
                        if let Ok(p) =
                            serde_json::from_value::<DidCloseTextDocumentParams>(note.params)
                        {
                            let uri = p.text_document.uri;
                            let was_open = docs.remove(&uri).is_some();
                            sent.shown.remove(&uri);
                            sent.bad.remove(&uri);
                            sent.long.remove(&uri);
                            if was_open && locate_path(&uri).is_some_and(|d| !d.is_page) {
                                publish(connection, &uri, Vec::new());
                            }
                        }
                    }
                    _ => {}
                }
            }
            Message::Response(_) => {}
        }
    }
    1
}

fn reply_error(connection: &Connection, id: lsp_server::RequestId, code: ErrorCode, text: &str) {
    let resp = Response::new_err(id, code as i32, text.to_string());
    let _ = connection.sender.send(Message::Response(resp));
}

const AGENT_SHELL: &str = "stapel lsp: this editor was started from an agent's shell (CLAUDECODE or CLAUDE_CODE_ENTRYPOINT is set); start it from your own shell to use the buttons";

/// Why a command does not run: wrong arguments (InvalidParams) or a state that refuses it (an
/// Error message and `null`).
enum Fail {
    Invalid(String),
    Refuse(String),
}

/// The `stapel` arguments and the document of a button command on an open ticket document.
fn button_args(
    docs: &HashMap<Uri, String>,
    params: &ExecuteCommandParams,
) -> Result<(Vec<String>, TicketDoc, Option<String>), Fail> {
    let command = params.command.as_str();
    if !COMMANDS.contains(&command) {
        return Err(Fail::Invalid(format!("stapel lsp: unknown command {command}")));
    }
    if command == "stapel.answer" {
        return answer_args(docs, params);
    }
    if command == "stapel.inbox" {
        return inbox_args(docs, params);
    }
    let first_is_inbox = params
        .arguments
        .first()
        .and_then(|a| a.as_str())
        .and_then(|s| s.parse::<Uri>().ok())
        .is_some_and(|u| docs.contains_key(&u) && inbox_root(&u).is_some());
    if command == "stapel.page" && first_is_inbox {
        return page_args(params);
    }
    let bad = || Fail::Invalid("stapel lsp: the arguments must be the URI of an open ticket.md or page.md".to_string());
    let want = if command == "stapel.ok" { 2 } else { 1 };
    if params.arguments.len() != want {
        return Err(bad());
    }
    if want == 2 && !params.arguments[1].is_string() {
        return Err(bad());
    }
    let uri: Uri = params.arguments[0]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or_else(bad)?;
    if !docs.contains_key(&uri) {
        return Err(bad());
    }
    let doc = classify(&uri).ok_or_else(bad)?;
    if command == "stapel.ok" && !doc.is_page {
        return Err(bad());
    }
    let args = match command {
        "stapel.status" => vec!["status".to_string(), doc.key.clone()],
        "stapel.next" => vec!["next".to_string()],
        "stapel.page" => vec!["page".to_string(), doc.key.clone()],
        _ => vec!["ok".to_string(), doc.key.clone()],
    };
    Ok((args, doc, None))
}

/// The live worktree of the repository at `root` whose branch names `key`.
fn worktree_of(root: &std::path::Path, key: &str) -> Option<PathBuf> {
    stapel_core::parallel::worktrees(root)
        .into_iter()
        .filter(|w| !w.prunable && w.path.is_dir())
        .find(|w| {
            stapel_core::parallel::current_branch(&w.path)
                .is_some_and(|b| b.eq_ignore_ascii_case(key))
        })
        .map(|w| w.path)
}

/// The text after `note:` in the entry `### <key> finding <id>` of an inbox buffer, trimmed.
fn entry_note(text: &str, key: &str, id: &str) -> Option<String> {
    let scanned = stapel_core::ticket::scan(text);
    let heading = scanned.iter().position(|s| {
        s.heading.as_ref().is_some_and(|(level, title)| {
            *level == 3 && title.split_whitespace().collect::<Vec<_>>() == [key, "finding", id]
        })
    })?;
    Some(
        scanned[heading + 1..]
            .iter()
            .take_while(|s| s.heading.is_none())
            .find_map(|s| s.line.strip_prefix("note:").map(|n| n.trim().to_string()))
            .unwrap_or_default(),
    )
}

/// The run of `stapel.answer`: `[inbox URI, KEY, ID, FATE]`, the note from the buffer, the run in
/// the worktree of KEY; the label leaves the note out.
fn answer_args(
    docs: &HashMap<Uri, String>,
    params: &ExecuteCommandParams,
) -> Result<(Vec<String>, TicketDoc, Option<String>), Fail> {
    let bad = || Fail::Invalid("stapel lsp: the arguments must be the URI of an open inbox.md, a key, an id and one of patch, bad_plan, defer, no-change".to_string());
    let strings: Vec<&str> = params.arguments.iter().filter_map(|a| a.as_str()).collect();
    if params.arguments.len() != 4 || strings.len() != 4 {
        return Err(bad());
    }
    let uri: Uri = strings[0].parse().map_err(|_| bad())?;
    let text = docs.get(&uri).ok_or_else(bad)?;
    let root = inbox_root(&uri).ok_or_else(bad)?;
    let (key, id, fate) = (strings[1], strings[2], strings[3]);
    if !PERSON_FATES.contains(&fate) {
        return Err(bad());
    }
    if agent_shell() {
        return Err(Fail::Refuse(AGENT_SHELL.to_string()));
    }
    let note = match entry_note(text, key, id) {
        None => {
            return Err(Fail::Refuse(format!(
                "stapel lsp: {key} {id} is not in this inbox; run stapel inbox"
            )));
        }
        Some(n) if n.is_empty() => {
            return Err(Fail::Refuse(format!(
                "stapel lsp: write the note after note: in the entry of {key} {id} first"
            )));
        }
        Some(n) => n,
    };
    let worktree = worktree_of(&root, key)
        .ok_or_else(|| Fail::Refuse(format!("stapel lsp: no worktree has the branch of {key}")))?;
    let args = ["answer", "--", key, id, fate, note.as_str()]
        .iter()
        .map(|a| a.to_string())
        .collect();
    let label = format!("stapel answer {key} {id} {fate}");
    let doc = TicketDoc {
        root: worktree,
        key: key.to_string(),
        is_page: false,
    };
    Ok((args, doc, Some(label)))
}

/// The run of `stapel.inbox`: `[inbox URI]`, `stapel inbox` in the inbox root.
fn inbox_args(
    docs: &HashMap<Uri, String>,
    params: &ExecuteCommandParams,
) -> Result<(Vec<String>, TicketDoc, Option<String>), Fail> {
    let bad = || Fail::Invalid("stapel lsp: the argument must be the URI of an open inbox.md".to_string());
    if params.arguments.len() != 1 {
        return Err(bad());
    }
    let uri: Uri = params.arguments[0]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or_else(bad)?;
    if !docs.contains_key(&uri) {
        return Err(bad());
    }
    let root = inbox_root(&uri).ok_or_else(bad)?;
    let doc = TicketDoc {
        root,
        key: String::new(),
        is_page: false,
    };
    Ok((vec!["inbox".to_string()], doc, None))
}

/// The run of `stapel.page` from an inbox document: `[inbox URI, KEY]`, `stapel page KEY` in the
/// worktree of KEY. The caller has checked that the first argument is an open inbox.
fn page_args(params: &ExecuteCommandParams) -> Result<(Vec<String>, TicketDoc, Option<String>), Fail> {
    let bad = || Fail::Invalid("stapel lsp: the arguments must be the URI of an open inbox.md and a key".to_string());
    if params.arguments.len() != 2 {
        return Err(bad());
    }
    let (Some(uri), Some(key)) = (
        params.arguments[0].as_str().and_then(|s| s.parse::<Uri>().ok()),
        params.arguments[1].as_str(),
    ) else {
        return Err(bad());
    };
    let root = inbox_root(&uri).ok_or_else(bad)?;
    if agent_shell() {
        return Err(Fail::Refuse(AGENT_SHELL.to_string()));
    }
    let worktree = worktree_of(&root, key)
        .ok_or_else(|| Fail::Refuse(format!("stapel lsp: no worktree has the branch of {key}")))?;
    let doc = TicketDoc {
        root: worktree,
        key: key.to_string(),
        is_page: false,
    };
    Ok((vec!["page".to_string(), key.to_string()], doc, None))
}

/// True when `page.md` is a current page now and its hash is the offered one.
fn offered_page_is_current(
    docs: &HashMap<Uri, String>,
    params: &ExecuteCommandParams,
    doc: &TicketDoc,
) -> bool {
    let Some(uri) = params.arguments[0].as_str().and_then(|s| s.parse::<Uri>().ok()) else {
        return false;
    };
    let offered = params.arguments[1].as_str();
    match current_page(docs, &uri, doc) {
        Some(hash) => Some(hash.as_str()) == offered,
        None => false,
    }
}

/// The `### ` entries of an inbox text: the heading and the text of the `note:` line, if any.
fn entry_notes(text: &str) -> Vec<(String, Option<String>)> {
    let mut list: Vec<(String, Option<String>)> = Vec::new();
    let mut in_entry = false;
    for s in stapel_core::ticket::scan(text) {
        if let Some((level, title)) = &s.heading {
            in_entry = *level == 3;
            if in_entry {
                list.push((title.split_whitespace().collect::<Vec<_>>().join(" "), None));
            }
        } else if in_entry
            && let Some(n) = s.line.strip_prefix("note:")
            && let Some(last) = list.last_mut()
            && last.1.is_none()
        {
            last.1 = Some(n.trim().to_string());
        }
    }
    list
}

/// `fresh` with the `note:` line of each entry whose heading is in `buffer` set to the buffer's note.
fn carry_notes(fresh: &str, buffer: &str) -> String {
    let old = entry_notes(buffer);
    let mut out = String::new();
    let mut heading: Option<String> = None;
    let mut done = false;
    let scanned = stapel_core::ticket::scan(fresh);
    for (i, s) in scanned.iter().enumerate() {
        let mut line = s.line.to_string();
        if let Some((level, title)) = &s.heading {
            heading = (*level == 3).then(|| title.split_whitespace().collect::<Vec<_>>().join(" "));
            done = false;
        } else if let Some(h) = &heading
            && !done
            && line.starts_with("note:")
        {
            done = true;
            if let Some((_, Some(note))) = old.iter().find(|(t, _)| t == h)
                && !note.is_empty()
            {
                line = format!("note: {note}");
            }
        }
        out.push_str(&line);
        if i + 1 < scanned.len() {
            out.push('\n');
        }
    }
    out
}

/// After a run from an inbox document: writes the inbox again and carries the buffer's notes over.
fn rewrite_inbox(docs: &HashMap<Uri, String>, params: &ExecuteCommandParams) {
    if !matches!(params.command.as_str(), "stapel.answer" | "stapel.page" | "stapel.inbox") {
        return;
    }
    let Some(uri) = params.arguments.first().and_then(|a| a.as_str()).and_then(|s| s.parse::<Uri>().ok()) else {
        return;
    };
    let (Some(root), Some(buffer)) = (inbox_root(&uri), docs.get(&uri)) else {
        return;
    };
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let ran = stapel_core::child::command(exe)
        .arg("inbox")
        .current_dir(&root)
        .stdin(std::process::Stdio::null())
        .output();
    if !ran.is_ok_and(|o| o.status.success()) {
        return;
    }
    let path = root.join(".stapel/inbox.md");
    if let Ok(fresh) = std::fs::read_to_string(&path) {
        let merged = carry_notes(&fresh, buffer);
        if merged != fresh {
            let _ = std::fs::write(&path, merged);
        }
    }
}

/// True when the server's environment says it was started from an agent's shell.
fn agent_shell() -> bool {
    std::env::var_os("CLAUDECODE").is_some() || std::env::var_os("CLAUDE_CODE_ENTRYPOINT").is_some()
}

fn show(connection: &Connection, typ: MessageType, message: String) {
    let params = ShowMessageParams { typ, message };
    let note = Notification::new("window/showMessage".to_string(), params);
    let _ = connection.sender.send(Message::Notification(note));
}

/// Runs this executable with `args` in the root, logs the output and shows the outcome.
fn run_button(connection: &Connection, doc: &TicketDoc, args: &[String], label: Option<String>) {
    let label = label.unwrap_or_else(|| format!("stapel {}", args.join(" ")));
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => {
            show(connection, MessageType::ERROR, format!("{label}: could not run: {e}"));
            return;
        }
    };
    let output = stapel_core::child::command(exe)
        .args(args)
        .current_dir(&doc.root)
        .stdin(std::process::Stdio::null())
        .output();
    let output = match output {
        Ok(o) => o,
        Err(e) => {
            show(connection, MessageType::ERROR, format!("{label}: could not run: {e}"));
            return;
        }
    };
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    let note = Notification::new(
        "window/logMessage".to_string(),
        LogMessageParams {
            typ: MessageType::INFO,
            message: format!("{label}\n{text}"),
        },
    );
    let _ = connection.sender.send(Message::Notification(note));
    let first = text.lines().find(|l| !l.trim().is_empty()).map(str::trim);
    match output.status.code() {
        Some(0) => show(
            connection,
            MessageType::INFO,
            format!("{label}: {}", first.unwrap_or("done")),
        ),
        Some(n) => {
            let message = match first {
                Some(l) => format!("{label}: exit {n}: {l}"),
                None => format!("{label}: exit {n}"),
            };
            show(connection, MessageType::ERROR, message);
        }
        None => {
            use std::os::unix::process::ExitStatusExt;
            let sig = output.status.signal().unwrap_or(0);
            show(connection, MessageType::ERROR, format!("{label}: killed by signal {sig}"));
        }
    }
}
