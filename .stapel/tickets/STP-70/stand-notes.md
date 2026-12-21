# STP-70 — stand notes

Notes of the agent panel stand (promise item 1). They move into Review as the stand table before code
review. Adapter: `claude-agent-acp` 0.118.1 (Zed updated it on 2026-12-21), Zed 1.33.0.

## 1.1 SessionStart

- 2026-12-21, agent: the first turn of the session got this hook output, verbatim:

  ```
  SessionStart:startup hook success: This repository follows the stapel process: load the skill stapel and follow it.
  stapel next:
  ticket: STP-70 — The agent panel stand in Zed
  next: write-section Spec — .stapel/tickets/STP-70/ticket.md
  ```

  The agent loaded the skill and ran `stapel next` with no prompt from the person. Agent's view: `works`.
- Person's screen report: not given yet (the message held the unfilled template
  `<вставьте, что агент ответил в шаге 4>`).
- Observation: the person's first message showed as `This repository follows the stapel process…`
  (cut). Later the person sent `next: write-section Spec`, the stale action of the hook, after the
  agent had moved on to Plan; the hook text is a snapshot of the session start.

## 1.2 PreToolUse deny

- 2026-12-21, agent: `cargo --version` run directly was refused before it ran. The tool result:

  ```
  PreToolUse:Bash hook error: [command -v stapel >/dev/null 2>&1 || { echo 'stapel: the stapel binary is not on PATH; the call is denied' >&2; exit 2; }; stapel hook pre-tool-use]: stapel: cargo runs only through `stapel cargo`, which waits for the machine-wide cargo lock
  ```

  The agent sees the reason. Agent's view: `works` for the refusal.
- Person's screen report, 2026-12-21, verbatim: `видел` ("I saw"; first typed as `dbltk`, the same word
  in the Latin layout). Read by the agent as: the panel showed the reason of the refusal. The form in
  which the panel showed it is not reported. Result: `works`.

## 1.4 Refusal of `stapel ok` without its dialog

- 2026-12-21, agent: `env | grep -E '^CLAUDE(CODE|_CODE_ENTRYPOINT)='` gave:

  ```
  CLAUDE_CODE_ENTRYPOINT=sdk-ts
  CLAUDECODE=1
  ```

  Both variables are set, so `stapel ok` without the grant refuses in the panel shell. The entry point
  is `sdk-ts` (the value in a terminal session is not checked here). Agent's view: `works` (the refusal itself is not yet run).
- Person's screen report: none needed for the variables.

## Session mode

- 2026-12-21: the panel session runs in auto mode. Its classifier blocked `stapel findings import`
  (a user auto-mode rule names `stapel findings`); the block also stopped the file writes of the same
  shell command. The import waits for the person to ask for it by name.

## 1.7 Subagents in the panel

- 2026-12-21: the stapel-spec-reviewer ran in the panel (13 tool calls, 68 s) and handed back its report
  as a message. Person's screen report of its calls: waits for the person.

## 1.3 PreToolUse ask (`stapel ok`)

- 2026-12-21, first run: the agent ran `stapel ok STP-70` after `stapel page STP-70`; the tool result was
  `User refused permission to run tool`. After it `stapel next` still lists all five sections as not
  confirmed and `decisions.jsonl` does not exist: reject wrote no confirmation. Whether the dialog showed
  the section facts: waits for the person.
- Person's report, 2026-12-21: "Я нажал No для проверки пункта 1.3" (the No was deliberate). Checked
  again after the report: `stapel next` lists five sections not confirmed, no `decisions.jsonl`.
  Reject half: `works`.
- 2026-12-21, second run: `stapel ok STP-70` ran after the person allowed it; it printed the facts
  (Frame, criteria, Decisions, section sizes) and `confirmed:` lines for description, spec, design,
  proof and plan. Allow half: `works`. Whether the panel dialog itself showed the facts before the
  answer: waits for the person.

## 1.6 Token journal (interim)

- 2026-12-21: `tokens.jsonl` holds `measured` records with the roles `orchestrator` (hook `stop`),
  `reviewer` (the spec reviewer, hook `subagent-stop`) and `builder` (step 1, hook `subagent-stop`),
  each with the transcript path `<session>/<agent id>` for subagents.

## Build notes (not a stand item)

- 2026-12-21: the step 1 builder put the trim of AC-2 into the step 1 GREEN and a trailing-blank case
  into the step 1 RED, against the Plan. The orchestrator moved both out with two fixup commits and an
  autosquash rebase before step 2; `spec_tree` 24 passed after it.

## Person's screen reports, 2026-12-21

- 1.7, verbatim: "панель все показывала" (the panel showed everything) for the builders of steps 1 and
  2. Result: `works`.
- 1.5, verbatim: "да" to "did the panel show hook messages after the commits". Result: `works` (which
  hook text showed is not reported).
- 1.3, verbatim: "да" to "did the `stapel ok` dialog show the section facts before the answer".
  Result: `works` for both halves.
- 1.1, verbatim: "я не пока не видел. можешь еще раз показать?" (not seen yet); the agent showed the
  hook quote again.
- Context, verbatim: "я читаю этот чат в этой agent panel и пишу тоже" — the person reads and writes
  this session in the Zed agent panel.
- 1.1 result: the agent got the hook text and acted on it with no prompt (loaded the skill, ran
  `stapel next`, wrote the Spec). The person did not see the hook text in the panel until the agent
  quoted it. Result: `differs` — the hook output reaches the agent, but the panel does not show it to
  the person (in the terminal the hook line is shown as `SessionStart:startup hook success`; not
  compared on screen here).

## 1.8 Close

- 2026-12-21: `stapel close STP-70 --reason …` ran after the person allowed its dialog in the panel; it
  printed `closed: STP-70` and `ledger: 5 records` (one `catches` record and four deferred `finding`
  records in `.stapel/process-ledger.jsonl`). Result: `works`. The Review table, written before the
  close, still says `pending` for 1.8; this note is its record.
- Person's screen report after the close, 2026-12-21, verbatim: "панель показывает хук и выбор ес или
  ноу" — the panel shows the hook's text and a Yes or No choice. This matches the adapter source: a
  PreToolUse `ask` becomes an ACP permission request with the options Yes and No and the hook reason as
  its description. Read by the agent as the form of the dialogs of 1.3 and 1.8.
- Recheck of 1.2 after the close, 2026-12-21: `cargo --version` refused again with the same reason. The
  person sent back, verbatim: "Хук сработал, cargo не запустился. Я получил такой отказ: stapel: cargo
  runs only through `stapel cargo`, which waits for the machine-wide ca" — the agent's own reply text,
  cut after "ca". The person: "я не выделил все" — the copy cut it, not the panel.
- Second recheck, 2026-12-21: the person pasted the panel content. The panel shows the tool call with
  its command and the full hook error, the wrapper command included: `PreToolUse:Bash hook error:
  [command -v stapel … stapel hook pre-tool-use]: stapel: cargo runs only through \`stapel cargo\`,
  which waits for the machine-wide cargo lock`, then the agent's reply. 1.2: `works`; the panel shows
  the reason in full, with the raw hook command before it.
- Side observation: the guard also refused a Bash heredoc that only wrote this note, because the note
  text held a cargo call; the guard reads the whole command text, not only the program run.
