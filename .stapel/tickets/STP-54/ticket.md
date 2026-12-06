# STP-54 — junit rules and project rules

## Description

Source: `docs/PLAN.md`, phase 5, item 5.2d (ledger 2026-11-26 and 2026-11-28); ticket 3 of
`.stapel/features/test-pyramid.md`, requirements R1 (the junit part), R2 (the junit rule set), R3 and R19;
with the deferred LOW finding XR1-4 of STP-51.

### Frame

**Problem.** `stapel pyramid` (STP-51, STP-53) gives kinds only to cargo tests. Under `[check] runner =
"junit"` it finds no test and counts every report case as `unfound`. A project cannot correct a kind, and a
test cannot say that it is a component test. Tickets 4 to 8 of 5.2d count kinds in every project.

**Plan item:** 5.2d.

**Risk tags:** `interface` (`[pyramid]` keys of `stapel.toml`, the mark line, new report lines), `data`
(the rule file `.stapel/config/test-kinds/junit.toml` that `stapel init` installs).

**Non-goals.** Tickets 4 to 6 (target, guard, Test plan kinds, suites); the Rust parse findings of STP-51
(the next ticket); shipped rules that give a cargo test `component` or `e2e`; test calls other than the
`describe`, `it` and `test` of jest and vitest; new level or technique names from a project; `--json`.

**Promise (closed list).**

1. Rule file: under junit `stapel pyramid` reads `junit.toml` (no fallback), else `cargo.toml`; `stapel
   init` installs both. A rule may have the condition `path`, a glob over the test file path. Refused
   besides the STP-51 cases (XR1-4): an unknown top-level key, no `techniques`, a value of the wrong type,
   empty `levels`, an unknown technique name, a bad glob, and `place`, `in_macro` or `binary_mention`
   under junit.
2. Junit parse: under junit only TS tests are read. A test is a call of `it` or `test` (also `.each`,
   `.only`, `.skip`, `.todo`) with a string or template title, in a stored file of `ts::is_test_file`, at
   top level or in nested `describe` calls (also `.each`, `.only`, `.skip`).
   Its name is the `describe` titles and its title joined by one space. Its calls are the callees of its
   body (a name, a dotted path, or the last member of a call on a call result); `call_prefix` holds when one
   of them or its last member starts with the prefix. With a TS test file stored, a missing `typescript`
   grammar library is refused.
3. Junit report: when the file of `[check] report` exists, the cases with a file and then the others, each
   in report order, match at most one parsed test: the first free plain test of equal name (of the case's
   file when it has one), else the first template test whose title matches it. A template test counts
   once per matched case, or once with none. An unmatched case is a test of its own, of its `file`
   attribute or of no file. An unreadable report is a warning.
4. Shipped junit rules: levels `e2e` (a folder `e2e` or `.e2e.` in the name), `system` (a call with the
   prefix `spawn`, `exec` or `fork`), `library-api` (a top folder `test` or `tests`), else `unit` (a test
   with a file);
   techniques `property-based` (`fc.assert`, `fc.property`), `golden` (`toMatchSnapshot`,
   `toMatchInlineSnapshot`, `toMatchFileSnapshot`), else `example`.
5. Project rules: `[[pyramid.level]]` and `[[pyramid.technique]]` of `stapel.toml` have the form of the
   rule file, name known kinds, and apply before the shipped rules; `[pyramid] components` lists folders,
   and `component = true` holds inside them. A bad name, key, glob or folder is refused, naming the key.
6. Marks: `// stapel: level=<name>`, `technique=<name>` or both, on the line right above a test (above its
   attributes and doc comment in Rust), give that kind first. An unknown mark, or a mark above no test,
   gives nothing and prints `unknown-mark`.
7. Report under junit: the lines of STP-51 and STP-53; under `--time` a kind's time is the sum of the
   `time` of the cases of its tests, a skipped case is `not-run`, and the line `unfound` is gone.

Not promised: titles built at run time other than `.each`; renamed `describe` or `it`; a non-default
jest-junit name form; a stale report; paths that differ only in case; the counts of this repository.

**Prior art.** STP-51 (`stapel pyramid`, `compiled_tests`, `test_kinds`, the rule file), STP-53 (`--time`,
`run_junit`, the line `unfound`), STP-52 (the TS grammar of the index, `ts::is_test_file`), STP-28 (the
junit suite run and `junit::read_report`); jest-junit (`classNameTemplate`, `titleTemplate`,
`addFileAttribute`); `jest --listTests`, which lists files only; pytest markers and the tags of JUnit 5
(`@Tag`) as marks in a test.

**Size.** About 700 source and 1000 test lines; 16 Plan steps (step 10 split into a coverage step and 10b during the build). Route: full, auto (risk tags).

### Decisions

Typed lines (`docs/decisions/0003-ticket-documents-from-bmad.md`): Decision, Assumption, Open question.

- 2026-12-04: Decision (junit tests, the human): the tests come from both sources: the parse of the TS
  test files gives the tests with no run, and the junit report, when it exists, adds the test cases that no
  parsed test matches. Rejected (recommended): the parse alone; the report alone (it needs a run and gives
  no place).
- 2026-12-04: Decision (mark, the human, recommended): a mark is a comment line `// stapel: level=<name>`
  right above the test, one form for Rust and TS. Rejected: a Rust attribute and a TS tag `@component` in the
  title (the tag changes the name in the report); a name prefix (it changes test names).
- 2026-12-04: Decision (project rules, the human, recommended): `[[pyramid.level]]` and
  `[[pyramid.technique]]` tables in `stapel.toml` with the keys of the rule file and `path`, before the
  shipped rules; `[pyramid] components` and the condition `component = true`. Rejected: a separate project
  rule file; project tables that replace the shipped rules.
- 2026-12-04: Decision (deferred findings, the human): all 9 LOW findings of STP-51 (XR1-4, CR2-2, CR2-3,
  CR2-4, XR1-6, SR1-11, XR1-7, XR2-2, XR2-4) and STP-52 DRM-1 are taken.
- 2026-12-04: Decision (split, the human, recommended): with them the Frame passed the brief limit (1778
  tokens of 1600), so XR1-4 stays here (promise item 1, it changes the same rule parse) and the other eight
  and DRM-1 go to the next ticket of 5.2d, taken right after this one. Rejected: moving project rules and
  marks out; one ticket with a shorter text.
- 2026-12-04: Decision (agent): the shipped junit levels and techniques of item 4 (folder `e2e`, a process
  spawn, top folders `test` and `tests`, fast-check, jest snapshots), so that a plain jest project gets
  every level but `component` with no project rule.
- 2026-12-04: Decision (agent): a `.each` test counts once per matched report case, so the counts follow
  what runs; with no report it counts once.
- 2026-12-04: Decision (agent): under junit the line `unfound` of STP-53 is dropped, since every report case
  becomes a test (promise item 3).

## Spec

Terms (the others are those of STP-51 and STP-53: test, place, level, technique, rule file, no level, pair):

- **Rule file of the runner**: `.stapel/config/test-kinds/junit.toml` when `[check] runner = "junit"`, else
  `.stapel/config/test-kinds/cargo.toml`.
- **Junit test**: a parsed test (promise item 2) or a report case that no parsed test matches (item 3). Its
  **name** is its `describe` titles and its own title joined by one space; a report case's name is its
  `name` attribute.
- **Template title**: a title of a `.each` call (of `it`, `test` or `describe`), or a template literal, that
  holds `%s`, `%d`, `%i`, `%p`, `%j`, `%o`, `%#`, `$` followed by an identifier (with `.` parts), or `${…}`;
  as a pattern each of them matches one or more characters, `%%` matches `%`, and every other character
  itself. A test whose name holds a template title is a template test; every other is plain.
- **Report-only test**: a junit test from an unmatched case; its line is `-`, and with no file its path is
  `-`, so its `--list` and `unlevelled` lines read `<path>:- <name>` or `-:- <name>`. A rule with `path`,
  `place` or `component` holds for no test with no file; a rule with none of them holds as for any test.
- **Conditions under junit**: `path`, `component`, `call_prefix` (item 2) and `string_contains` (over the
  string and template literals of the test body) hold as for Rust tests; `place`, `in_macro` and
  `binary_mention` are refused.
- **Known names**: the `levels` and `techniques` of the rule file of the runner; both shipped files list
  the five levels `unit`, `component`, `library-api`, `system`, `e2e` and the three techniques.
- **File of a case**: its `file` attribute with `\` read as `/`, a leading `./` dropped, and an absolute
  path under the top folder made relative to it; an absolute path outside the top folder gives no file.
- **Glob**: a path from the top folder; `*` matches within one segment, `?` one character of a segment,
  `**/` zero or more whole segments, `/**` at the end everything below; bytes compare exactly. A glob that
  is empty, starts with `/` or `./`, ends with `/`, holds an empty or `..` segment, `**` that is not a whole
  segment, `[`, `]`, `{` or `}` is bad.
- **Project rule**: a `[[pyramid.level]]` or `[[pyramid.technique]]` table of `stapel.toml`.
- **Component folder**: an entry of `[pyramid] components`, a relative folder path; a leading `./` and a
  trailing `/` are dropped. An empty entry, an absolute path, a `..` segment, a missing path or a file is
  bad. The condition `component` takes only `true`; with no `[pyramid] components` it holds for no test.
- **Mark**: a line comment (not inside a string, template literal or block comment) of a test file that
  the report reads (a compiled Rust file, a TS test file) that, with white space and a trailing `\r`
  trimmed, is `// stapel:` and then one or two pairs `level=<name>` and `technique=<name>` in any order,
  separated by one or more spaces; a key twice is another form. It belongs to the test whose first line is
  right below it: for Rust the first attribute or doc comment line, for TS the line of the call.
- **Order of a kind**: the mark, then the project rules in file order, then the rules of the rule file of
  the runner in file order; the first that gives the level (or the technique) gives it.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `[check] runner = "junit"` THE `stapel pyramid` reads `.stapel/config/test-kinds/junit.toml` and no other rule file, and with the runner absent or `cargo` it reads `cargo.toml`; `stapel init` installs both files from the binary, both list the known names, and a changed rule in `junit.toml` gives another kind with no code change; IF the rule file of the runner is missing THEN the command exits 2 with the refusal that names that file, and reads no other. | `pyramid_junit::rule_file_by_runner` |
| AC-2 | IF the rule file has `levels = []`, `techniques = []`, a bad glob (`""`, `./a`, `a/[b]`), or under junit a rule with `place`, `in_macro` or `binary_mention`, and also (as STP-51 refuses already) an unknown top-level key, no `techniques`, a value of the wrong type (a number for `name`, a string for `binary_mention`) or a technique rule with a name that `techniques` does not list THEN `stapel pyramid` exits 2, prints nothing on stdout and prints the refusal of STP-51 with the path of the rule file of the runner (`junit.toml` under junit). | `pyramid::rule_file_refusals` |
| AC-3 | WHEN `.ts`, `.js` and `.tsx` test files hold `test`, `it`, `.only`, `.skip`, `.todo` and `.each` calls (one with the title `''`) at the top level and inside nested `describe`, `describe.only`, `describe.skip` and `describe.each` calls THE `stapel pyramid --list` prints for each the STP-51 line `<level> <technique> <path>:<line> <name>`, the name being the `describe` titles and its title joined by one space; a non-string first argument, a file that is no test file and a `describe` with no test give no test. | `pyramid_junit::tests_found` |
| AC-4 | IF under junit a TS test file is stored and the `typescript` grammar library is missing THEN `stapel pyramid` exits 2 with `stapel: no grammar library for typescript: run stapel grammar build`; under junit with no TS test file, and under cargo, a missing `typescript` library says nothing; under junit no Rust test is read and a missing `rust` library says nothing. | `pyramid_junit::typescript_library_missing` |
| AC-5 | WHEN a rule has `path = "<glob>"` THE rule holds only for a test whose file path from the top folder matches the glob as the term Glob says (`src/*` not `src/a/b.rs`, `**/x.rs` also `x.rs`, `a?.rs` `ab.rs` not `abc.rs`), shown under the cargo runner; under junit the same condition gives the shipped levels of AC-6. | `pyramid_rules::path_condition` |
| AC-6 | WHEN the shipped junit rules apply to tests in `e2e/a.test.ts`, `web/b.e2e.test.ts`, `test/c.test.ts` with a `spawn(` call, `tests/d.test.ts`, `src/__tests__/e.test.ts`, `src/f.spec.ts`, and `src/g.test.ts` with tests calling `fork(`, `execa(` and `spawnSync(` THE levels are `e2e`, `e2e`, `system`, `library-api`, `unit`, `unit`, and `system` for the three (a prefix match, so `forkJoin(` is `system` too). | `pyramid_junit::levels_of_junit_rules` |
| AC-7 | WHEN junit tests call `fc.assert(`, `fc.property(`, `expect(x).toMatchSnapshot()`, `expect(x).toMatchInlineSnapshot()`, `child_process.execFile(` and nothing of these THE techniques are `property-based`, `property-based`, `golden`, `golden`, `example` and `example`, and the `execFile` test is `system`. | `pyramid_junit::techniques_of_junit_rules` |
| AC-8 | WHEN `a.test.ts` and `b.test.ts` each hold a plain test `works`, the report has, in this order, `works` with no file, `works` with `file="./b.test.ts"` and a third `works`, and also a case `other` with an absolute `file` under the top folder and a case `lost` with neither THE case naming `b` matches the test of `b`, the first case that of `a`, the third and `other` are report-only tests (`other` with the kinds of its file), and `lost` has no level; `--list` prints `<level> <technique> <path>:- <name>` for `other` and `- example -:- lost`, and `unlevelled -:- lost`. | `pyramid_junit::report_cases`, `pyramid_junit::case_file_pairing` |
| AC-9 | WHEN a parsed `test.each(…)('adds %i and %i', …)` has three report cases `adds 1 and 2`, `adds 2 and 3`, `adds 3 and 4`, and a parsed `it.each` template has no report case THE first counts 3 tests and the second counts 1; a case matches at most one test, a plain test of equal name before a template, and of two templates the first in path and line order; a test under `describe.each('%s')` is a template test; a title of 30 `%s` against a case name of 5000 characters with no match ends with no match. | `pyramid_junit::each_templates` |
| AC-10 | IF the file of `[check] report` cannot be read as a junit report THEN `stapel pyramid` prints `warning: <report>: <reason>; the report adds no tests` on stderr, counts the parsed tests alone and exits 0; with no report file it prints no warning. | `pyramid_junit::unreadable_report` |
| AC-11 | WHEN `stapel pyramid` and `stapel pyramid --list` run on the junit fixture of the Test plan THE stdout equals the golden files `pyramid_junit_report.txt` and `pyramid_junit_list.txt`. | `pyramid_junit::report_text` |
| AC-12 | WHEN `stapel pyramid --time` runs under junit THE time of each kind is the sum of the `time` attributes of the cases of its tests (a matched case for its parsed test, an unmatched case for its report-only test, 0 for a parsed test with no case), a case with a `failure` or `error` element counts one failed test, adds ` failed <n>` to both its level line and its technique line, prints `failed: <path>:<line> <case name>` on stderr (with `-` as in the term Report-only test) and makes the exit code 1, a `skipped` case adds ` not-run <n>` to both with no change of the exit code, and no line `unfound` is printed; the other exit codes of STP-53 AC-12 hold. | `pyramid_time::junit_times`, `pyramid_time::junit_failures` |
| AC-13 | WHEN `stapel.toml` holds a `[[pyramid.level]]` with `name = "component"` and `path = "tests/guards/**"` THE tests under `tests/guards/` get the level `component` ahead of the shipped rule, the other tests keep their shipped level, and a `[[pyramid.technique]]` likewise gives its technique first. | `pyramid_rules::project_rules_first` |
| AC-14 | WHEN `[pyramid] components = ["crates/core"]` and a project rule or a rule of the rule file with `component = true` THE rule holds for the tests of files inside the fixture folder crates/core and for no other test. | `pyramid_rules::components`, `pyramid_rules::component_in_rule_file` |
| AC-15 | IF a project rule names a level or technique that is no known name, has an unknown key, a bad glob (`""`, `/a`, `a/../b`, `a/[b]`), `component = false`, or under junit `place`, `in_macro` or `binary_mention`, or a component folder is bad (`""`, `/abs`, `../x`, a file, a missing folder), or `[pyramid]` has an unknown key THEN `stapel pyramid` exits 2, prints nothing on stdout and prints `stapel: stapel.toml: <key>: <reason>`. | `pyramid_rules::project_rule_refusals` |
| AC-16 | WHEN a Rust test in `src/` and a TS test in `src/` have the mark `// stapel: level=component` (above `#[test]` for Rust) and a third has `// stapel: level=component technique=golden` THE first two get the level `component` ahead of the project and shipped rules, and the third also the technique `golden`; a mark above a `///` line and `#[test]`, an indented mark, a mark ending in `\r` and one with two spaces between its pairs also give their kinds. | `pyramid_rules::marks_in_rust`, `pyramid_rules::marks_in_typescript`, `pyramid_rules::mark_before_project_rule` |
| AC-17 | IF a mark names a level or technique that is no known name, a line starting `// stapel:` has another form, or a mark is right above no test (two lines above, above a `describe`) THEN the report prints `unknown-mark <path>:<line> <text>`, `<text>` being the comment with white space trimmed, after the `unlevelled` lines, the test gets its kinds from the rules, and the exit code stays 0; a `// stapel: level=huge` inside a Rust string, a raw string, a block comment or a TS template literal is no mark and prints nothing. | `pyramid_rules::unknown_mark`, `pyramid_rules::half_known_mark`, `pyramid_rules::mark_forms`, `pyramid_rules::mark_before_project_rule` |
| AC-18 | WHEN the junit run of `stapel pyramid --time` is stopped by the time limit THE stdout ends every level and technique line, also one with count 0, in ` incomplete`, since a stopped junit run tells no kind that finished; the exit codes of STP-53 AC-12 hold. | `pyramid_time::junit_failures` |
| AC-19 | IF `stapel.toml` is not TOML or its `pyramid` is no table THEN `stapel pyramid` exits 2, prints nothing on stdout and prints `stapel: stapel.toml: <reason>`; a key of `stapel.toml` that `Config` does not know changes neither the runner nor the report that `stapel pyramid` reads. | `pyramid_rules::runner_of_raw_toml` |

## Test plan

Integration tests in two new files `crates/stapel-cli/tests/pyramid_junit.rs` and
`crates/stapel-cli/tests/pyramid_rules.rs`, the changed tests `pyramid::rule_file_refusals`,
`pyramid_time::junit_times` and `pyramid_time::junit_failures`, and the golden files
`crates/stapel-cli/tests/golden/pyramid_junit_report.txt` and `pyramid_junit_list.txt`, read at run time
(no `include_str!`). The fixtures are git repositories in a temporary folder with the grammar libraries
from the fake cargo of `pyramid.rs`; the junit fixtures have a `[check]` with `runner = "junit"`, a
`command` and a `report` and a report file written by the test; no test runs jest, node or a nested cargo
build. Light tests: `stapel cargo test -j 4 -p stapel-cli --test pyramid_junit --test pyramid_rules --test
pyramid --test pyramid_time -- --test-threads=4`; before each GREEN also `--test
ticket_drift` (the ticket lint) and `--test fixtures` (the private-data test).

| Category | Cases | Tests |
|---|---|---|
| Rule file by runner | a junit project with only `junit.toml`, a cargo project with only `cargo.toml`, each missing the other: the other is not read; a junit project with no `junit.toml`: exit 2 naming it; `stapel init` writes both, each with the known names; `junit.toml` with `unit` changed to `e2e` for `src/**` | `pyramid_junit::rule_file_by_runner` |
| Rule file refusals | fail at RED: `levels = []`, `techniques = []`, the bad globs `""`, `./a`, `a/[b]`, and in a junit rule file `place`, `in_macro`, `binary_mention` (the refusal names `junit.toml`); already refused by STP-51 and asserted again: an unknown top-level key, no `techniques`, `name = 1`, `binary_mention = "yes"`, an unlisted technique name | `pyramid::rule_file_refusals` |
| TS parse | `test`, `it`, `.only`, `.skip`, `.todo`, `.each` at top level and in two nested `describe`; `describe.only`, `describe.skip`, `describe.each`; a test titled `''`; `test(name, …)` with a variable; a `.ts` file that is no test file; an empty `describe`; `x.test.js`, `y.test.tsx`; an untracked test file | `pyramid_junit::tests_found` |
| TS library | no `typescript` record under junit with a TS test file: exit 2; under junit with no TS test file: exit 0; under cargo: exit 0; no `rust` record under junit: exit 0, a Rust `#[test]` not counted | `pyramid_junit::typescript_library_missing` |
| Path glob | `tests/guards/**`, `**/*.e2e.*`, the three examples of AC-5, under cargo | `pyramid_rules::path_condition` |
| Junit levels | the files and calls of AC-6 | `pyramid_junit::levels_of_junit_rules` |
| Junit techniques | the six calls of AC-7 | `pyramid_junit::techniques_of_junit_rules` |
| Report cases | the cases of AC-8; a `file` with `\`; a `file` outside the top folder; a case with a `file` that is no test file | `pyramid_junit::report_cases` |
| Templates | the cases of AC-9; `$a`, `$a.b` and `${a}` titles; `100%% done`; a plain `adds 1 and 2` beside the template; two templates matching one case; a test under `describe.each('%s')`; 30 `%s` against 5000 characters | `pyramid_junit::each_templates` |
| Unreadable report | a report that is not XML, an empty report, no report file | `pyramid_junit::unreadable_report` |
| Report text | a junit fixture with tests of every shipped junit level (`component` shows 0), a report with an unmatched case with a file and one without; stdout against the golden files | `pyramid_junit::report_text` |
| Junit time | the report of STP-53 with matched cases of `time="0.5"` and `time="1.3"`: the times on their kind lines, no `unfound`; an unmatched case of `time="2.0"`: on its kind lines; a `skipped` case: ` not-run 1`, exit 0; a `failure` and an `error` case: ` failed 1` on their level and technique lines, the `failed:` lines, exit 1; an unmatched failed case; a template test with two failed cases: ` failed 2` | `pyramid_time::junit_times`, `pyramid_time::junit_failures` |
| Project rules | a cargo fixture with tests under `tests/guards/` and `tests/`; a junit fixture with a project technique rule | `pyramid_rules::project_rules_first` |
| Components | `components = ["crates/core"]`; tests in the fixture folders crates/core/src, crates/core/tests and crates/corex/src; a `component = true` rule with no `components` key: holds for no test | `pyramid_rules::components` |
| Project refusals | `name = "huge"`, `pattern = "x"`, each bad glob and bad component folder of AC-15, `component = false`, `place`, `in_macro`, `binary_mention` in a project rule under junit, `[pyramid] level = 1`; `components = ["./crates/core/"]` accepted | `pyramid_rules::project_rule_refusals` |
| Marks | a Rust test in `src/lib.rs` beside unit tests with a mark above `#[test]`, one above `#[test] #[ignore]`, one above `///` and `#[test]`, an indented one, one ending in `\r`; the same kinds of place in a TS `src/a.test.ts`; both pairs in one mark, with two spaces | `pyramid_rules::marks_in_rust`, `pyramid_rules::marks_in_typescript` |
| Unknown marks | `level=huge`, `technique=`, `// stapel: lvl=unit`, `level=unit level=e2e`, a mark with an empty line before its test, a mark above a `describe`; mark text inside a Rust string, a raw string, a block comment and a TS template literal: nothing printed | `pyramid_rules::unknown_mark` |
| Half-known marks (fix DR-1) | `level=component technique=huge` and `level=huge technique=golden`: unknown-mark and the kinds of the rules; in Rust and TS | `pyramid_rules::half_known_mark` |
| Mark forms (fix DR-2) | `//stapel: level=component`, `//  stapel: level=component`, `// stapel:level=component`, a tab between pairs: unknown-mark, kinds of the rules; in Rust and TS | `pyramid_rules::mark_forms` |
| Component in the rule file (fix CR1-1) | `cargo.toml` with a first level rule `component = true` and `[pyramid] components = ["crates/core"]`: tests of that folder get `component`, others their level | `pyramid_rules::component_in_rule_file` |
| Runner of raw TOML (fix XR1-3) | junit with `[check] tiemout_secs = 5` and `cargo.toml` installed: junit rules read; junit with `[pyramid] foo = 1` and no `cargo.toml`: refusal `stapel.toml: pyramid.foo`; a `stapel.toml` that is not TOML and `pyramid = 5`: exit 2, nothing on stdout | `pyramid_rules::runner_of_raw_toml` |
| Pairing and order (coverage, XR1-5, DR-5) | two `works` tests in a and b, one case `works` with `file="./b.test.ts"` and a distinct time: b gets it, a none; a case with a file before one without in the report; a plain test in one file and a template in another | `pyramid_junit::case_file_pairing` |
| Mark order (coverage, XR1-6, XR1-8) | a mark against a project rule; a `// stapel:` after code | `pyramid_rules::mark_before_project_rule` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `path` of a rule | glob string | 1 character / any | `""`: refused | a bad glob (term Glob): refused | the term Glob, bytes exact | `pyramid_rules::path_condition`, `pyramid_rules::project_rule_refusals` |
| `[pyramid] components` | list of folder paths | 0 entries / any | `[]`: `component = true` holds for no test; `""`: refused | a bad folder (term Component folder): refused | folder prefix with `/`; `./` and a trailing `/` dropped | `pyramid_rules::components`, `pyramid_rules::project_rule_refusals` |
| `component` of a rule | `true` | — | absent: no condition | `false` or not a boolean: refused | — | `pyramid_rules::components`, `pyramid_rules::project_rule_refusals` |
| `[[pyramid.level]]`, `[[pyramid.technique]]` | tables | 0 / any | none: shipped rules only | unknown name or key: refused | — | `pyramid_rules::project_rules_first`, `pyramid_rules::project_rule_refusals` |
| mark line | comment text | `// stapel: level=x` / one line | `// stapel:` alone: unknown mark | unknown name or form, or above no test: unknown mark | the line right above only; white space and `\r` trimmed | `pyramid_rules::marks_in_rust`, `pyramid_rules::unknown_mark` |
| TS test title | string or template literal | `''` / any | `''`: a test with an empty title | a non-string argument: no test | byte equal for matching | `pyramid_junit::tests_found` |
| junit case `file` | path string | — | absent: no file | outside the top folder: no file; a path that is no test file: kinds by its path | the term File of a case | `pyramid_junit::report_cases` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| junit report | missing | the parsed tests alone, no warning | `pyramid_junit::unreadable_report` |
| junit report | not XML, empty | warning, exit 0 | `pyramid_junit::unreadable_report` |
| junit report | stale against the files | read as it is | not promised |
| junit report | a `skipped` case | a test, ` not-run` under `--time` | `pyramid_time::junit_times` |
| junit report | `file` absolute, with `./` or `\` | read as the term File of a case says | `pyramid_junit::report_cases` |
| os | paths that differ only in case (a case-insensitive file system) | bytes compare exactly | not promised |
| junit report | a case name in a non-default jest-junit form | an unmatched case, a test of its own | not promised |
| grammar library | `typescript` missing under junit, with a TS test file stored | refused, exit 2 | `pyramid_junit::typescript_library_missing` |
| grammar library | `typescript` missing under junit with no TS test file (a Java or Python project); `rust` missing under junit | report cases only, exit 0 | `pyramid_junit::typescript_library_missing` |
| rule file | the rule file of the runner missing (no `stapel init` after an update) | refused, exit 2, naming it | `pyramid_junit::rule_file_by_runner` |
| git | an untracked test file that git does not ignore | read (the index of STP-44) | `pyramid_junit::tests_found` |
| git | an ignored test file | not read; its report cases are report-only tests | not promised |
| git | paths with white space, a component folder that is a symbolic link | not promised (STP-51) | — |
| jest | `xit`, `fit`, `xdescribe`, `it.only.each`, `test.concurrent`, tagged-template `test.each` tables | not parsed; their cases are report-only tests | not promised |
| grammar library | `rust` missing under cargo | refused, exit 2 (STP-51) | `pyramid::typescript_library_missing` |
| `stapel.toml` | no `[pyramid]` | shipped rules only | `pyramid_rules::project_rules_first` |
| `stapel.toml` | a bad `[pyramid]` key | refused, exit 2 | `pyramid_rules::project_rule_refusals` |

**Review Focus:** two parsed tests of one name in two files and fewer report cases than tests
(`pyramid_junit::report_cases`); a `.each` title with no placeholder whose N equal case names give one
match and N-1 report-only tests (`pyramid_junit::each_templates`); a Rust test whose
mark is above a block of several attributes (`pyramid_rules::marks_in_rust`); a project rule that names
`component` while the rule file has no rule for it (`pyramid_rules::project_rules_first`).

**Author self-check.** Done on 2026-12-04, again after spec review rounds 1 and 2: each promise item maps to a criterion (1: AC-1, AC-2, AC-5; 2:
AC-3, AC-4, AC-7; 3: AC-8, AC-9, AC-10; 4: AC-6, AC-7; 5: AC-13, AC-14, AC-15; 6: AC-16, AC-17; 7: AC-11,
AC-12).

## Design

### Facts

- F-1: `crates/stapel-cli/src/test_kinds.rs` reads `cargo.toml` only (`RULE_FILE`, `load`, `parse`); a
  `Rule` has the conditions `place`, `binary_mention`, `in_macro`, `call_prefix`, `string_contains`.
- F-2: `crates/stapel-cli/src/pyramid.rs` `run` calls `index::compiled_tests`, applies the rules with
  `holds` and `level_of`, and under junit (`run_junit`) counts every report case as `unfound`.
- F-3: `crates/stapel-cli/src/index.rs` `compiled_tests` reads Rust files only and refuses only a failed
  `rust` library; `stapel_index::ts::is_test_file` tells a jest test file.
- F-4: `crates/stapel-core/src/rust_tests.rs` lexes Rust and drops comments, so a mark is read from the
  raw lines; `stapel_core::junit::Case` has no `file`.
- F-5: `crates/stapel-core/src/config.rs` refuses unknown keys of `stapel.toml` and has no `[pyramid]`.

### Shape

- `crates/stapel-cli/assets/config/test-kinds/junit.toml`: the shipped junit rules; `init.rs` installs it.
- `crates/stapel-cli/src/test_kinds.rs`: `load(top, runner)` picks the file; conditions gain `path` and
  `component`; the checks of AC-2; project rules are parsed with the same code and put first.
- `crates/stapel-core/src/config.rs`: a `Pyramid` section with `components` and the rule tables kept as
  raw TOML for `test_kinds` to check.
- `crates/stapel-cli/src/index.rs`: `junit_tests(top)` parses TS test files with the `typescript` grammar
  and returns `FoundTest`s with name, line, calls and strings; marks are read for both languages.
- `crates/stapel-cli/src/pyramid.rs`: merges report cases (equal name, then templates) and drops the
  `unfound` line; prints `unknown-mark` lines.
- `crates/stapel-core/src/junit.rs`: `Case` gains `file`.

### Decisions (before the build)

- 2026-12-04, agent (SR1-15): under junit the condition `place` is refused in the rule file and in project
  rules, since no junit test has a place; the shipped junit rules use `path`.
- 2026-12-04, agent (SR1-9): a template title is matched by a wildcard match without backtracking (two
  positions and the last wildcard, time at most the product of the lengths), not by a regex; the report
  is bounded by `MAX_REPORT` of `junit.rs`.
- 2026-12-04, agent (SR1-10): `call_prefix` stays a prefix, so `spawnSync`, `execa`, `execFile` and also
  `forkJoin` give `system`; a project rule or a mark corrects a wrong case.
- 2026-12-04, agent (SR1-1): a report case with a `file` matches only parsed tests of that file; among
  several free tests of equal name the first in path and line order.
- 2026-12-04, agent (SR2-13): a mark is a line comment as the lexer of each language sees it: for Rust a
  `//` comment outside literals and block comments (the lexer of `rust_tests.rs` keeps its position), for
  TS a `comment` node of the grammar that starts with `//`.
- 2026-12-04, agent (SR2-1, SR2-2): the Plan order: `path` first, then the TS parse with a fixture rule
  file, then the shipped `junit.toml`; the golden report shows `component` 0, since marks come last.
- 2026-12-04, agent (SR2-3): cases with a file are matched first, so a case with no file never takes a
  test that a later case names by file.
- 2026-12-04, agent (SR2-8): under junit only TS tests are read, so a Java or Python project with the
  junit runner counts its report cases as report-only tests and needs no grammar library.

### Decisions (as built)

- 2026-12-05, agent: the planned RED of step 10 (`pyramid_junit::report_text`) passed at its base, so it
  went in as the coverage step 10 with a `history:` line (its golden files are new test inputs), and the
  time part became step 10b; confirmed by `stapel ok`. Its `golden` helper is nested in the test, since
  `history:` excuses only test functions.
- 2026-12-05, agent: `[pyramid]` is read by `test_kinds::load` from `stapel.toml` as raw TOML, not
  through `Config::parse`, so an unknown `[pyramid]` key is refused (exit 2) instead of making the whole
  file unread; the refusal keys are `pyramid.level`, `pyramid.technique`, `pyramid.components` and
  `pyramid.<key>`.
- 2026-12-05, agent: `component` is refused unless it is `true` in the rule files of the runner as well as
  in project rules, one check for both.
- 2026-12-05, agent: a component folder is normalised by dropping a leading `./` and a trailing `/`; then
  an empty folder, an absolute path and an empty or `..` segment are refused each with its own reason, and
  a file or a missing folder as "not a folder of the repository".
- 2026-12-05, agent: Rust marks come from the lexer of `rust_tests.rs` (`TestDetail.mark`,
  `mark_comments`), TS marks from `comment` nodes of the grammar (`TsTest.mark`, `Extract.ts_marks`); the
  index extract version is 13; `ts_tests` rows hold `[line, name, calls, strings, template, mark,
  mark_line]`.
- 2026-12-05, agent: a `// stapel:` comment after code on the same line is above no test and prints
  `unknown-mark`.
- 2026-12-05, agent: under `--time` an unreadable report prints its warning once and also the exit line
  `stapel: pyramid: the report <report>: <reason>` of STP-53, so the exit code is 1 there.
- 2026-12-06, agent (step 16, 16b): a mark gives its kinds only when its form is `// stapel: ` with pairs
  apart by spaces and every name is known (`known_mark`); `//stapel:`, `// stapel:level=` and a tab
  are another form.
- 2026-12-06, agent (step 17): a `component` rule of the rule file of the runner gets the folders of
  `[pyramid] components`, as a project rule does.
- 2026-12-06, agent (step 18): `runner_of` and `with_report` read `[check] runner` and `[check] report`
  from the raw TOML of `stapel.toml` (`test_kinds::project_table`); `--time` still reads `[check]`
  through `Config::parse`, so a typo in `[check]` stops `--time` with exit 1 as before.
- 2026-12-06, agent (step 19): a junit run stopped by the time limit marks every kind ` incomplete`
  (AC-18), since the report of a stopped run tells no kind that finished; under cargo only the kinds
  with an unfinished run get it, as in STP-53.
- 2026-12-06, agent (step 20b): for a `// stapel:` comment after code, `<text>` of the `unknown-mark`
  line is the comment alone (AC-17).
- 2026-12-05, agent: outside the promise, the closed STP-53 ticket text was changed (c7561bf) so that the
  full ticket lint passes: two fixture names lost their backticks.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `pyramid_junit::rule_file_by_runner` |
| AC-2 | `pyramid::rule_file_refusals` |
| AC-3 | `pyramid_junit::tests_found` |
| AC-4 | `pyramid_junit::typescript_library_missing` |
| AC-5 | `pyramid_rules::path_condition` |
| AC-6 | `pyramid_junit::levels_of_junit_rules` |
| AC-7 | `pyramid_junit::techniques_of_junit_rules` |
| AC-8 | `pyramid_junit::report_cases`, `pyramid_junit::case_file_pairing` |
| AC-9 | `pyramid_junit::each_templates` |
| AC-10 | `pyramid_junit::unreadable_report` |
| AC-11 | `pyramid_junit::report_text` |
| AC-12 | `pyramid_time::junit_times`, `pyramid_time::junit_failures` |
| AC-13 | `pyramid_rules::project_rules_first` |
| AC-14 | `pyramid_rules::components`, `pyramid_rules::component_in_rule_file` |
| AC-15 | `pyramid_rules::project_rule_refusals` |
| AC-16 | `pyramid_rules::marks_in_rust`, `pyramid_rules::marks_in_typescript`, `pyramid_rules::mark_before_project_rule` |
| AC-17 | `pyramid_rules::unknown_mark`, `pyramid_rules::half_known_mark`, `pyramid_rules::mark_forms`, `pyramid_rules::mark_before_project_rule` |
| AC-18 | `pyramid_time::junit_failures` |
| AC-19 | `pyramid_rules::runner_of_raw_toml` |

## Plan

Route: full (tags `interface`, `data`), auto.

1. The path condition (AC-5; test `pyramid_rules::path_condition`): the RED adds the test file and the
   test on cargo fixtures; the GREEN adds the condition `path` and the glob of the term Glob.
2. The TS parse (AC-3; test `pyramid_junit::tests_found`): the RED adds the test file and the test, whose
   junit fixtures write their own `junit.toml`; the GREEN picks the rule file by the runner and parses the
   TS test files into tests with names and lines.
3. The TS library (AC-4; test `pyramid_junit::typescript_library_missing`): the RED adds the test; the
   GREEN refuses a missing `typescript` library under junit with a TS test file.
4. The rule file of the runner (AC-1; test `pyramid_junit::rule_file_by_runner`): the RED adds the test;
   the GREEN adds the asset `junit.toml` with the known names and the rule `unit` for `**`, installs it in
   `init.rs`, refuses a missing rule file of the runner, and runs `stapel init` in this repository.
5. Rule file refusals (AC-2; test `pyramid::rule_file_refusals`): the RED adds the cases of its Test plan
   row; the GREEN refuses the empty lists, the bad globs and the three conditions under junit, naming the
   rule file of the runner.
6. Calls and the shipped junit rules (AC-6, AC-7; tests `pyramid_junit::levels_of_junit_rules`,
   `pyramid_junit::techniques_of_junit_rules`): the RED adds the tests; the GREEN collects the TS callees
   and strings, adds the level and technique rules of item 4 to `junit.toml`, and runs `stapel init` again.
7. Report cases (AC-8; test `pyramid_junit::report_cases`): the RED adds the test; the GREEN reads the
   report, matches by name and adds unmatched cases with `Case::file`.
8. Templates (AC-9; test `pyramid_junit::each_templates`): the RED adds the test; the GREEN matches
   template titles.
9. The unreadable report (AC-10; test `pyramid_junit::unreadable_report`): the RED adds the test; the
   GREEN warns.
10. The junit report text (AC-11; test `pyramid_junit::report_text`): one coverage commit with the test
    and the golden files, which pass since steps 7 to 9 merge the report cases without `--time`.
10b. The junit time (AC-12; tests `pyramid_time::junit_times`, `pyramid_time::junit_failures`): the RED
    changes the two STP-53 tests; the GREEN gives report times to the kinds and drops `unfound`.
11. Project rules (AC-13; test `pyramid_rules::project_rules_first`): the RED adds the test; the GREEN reads `[[pyramid.level]]` and `[[pyramid.technique]]` and puts them first.
12. Components (AC-14; test `pyramid_rules::components`): the RED adds the test; the GREEN reads
    `[pyramid] components` and adds the condition `component`.
13. Project refusals (AC-15; test `pyramid_rules::project_rule_refusals`): the RED adds the test; the
    GREEN refuses the bad project rules and folders, naming `stapel.toml` and the key.
14. Marks (AC-16; tests `pyramid_rules::marks_in_rust`, `pyramid_rules::marks_in_typescript`): the RED
    adds the tests; the GREEN reads marks as line comments and puts them first.
15. Unknown marks (AC-17; test `pyramid_rules::unknown_mark`): the RED adds the test; the GREEN prints
    `unknown-mark` and skips text inside literals and block comments.
16. Fix (DR-1; AC-17; test `pyramid_rules::half_known_mark`): the RED adds the test; the GREEN uses a mark
    only when every name it gives is known.
16b. Fix (DR-2; AC-17; test `pyramid_rules::mark_forms`): the RED adds the test; the GREEN reads only
    `// stapel:` with one space before `stapel:` and pairs apart by spaces.
17. Fix (CR1-1; AC-14; test `pyramid_rules::component_in_rule_file`): the RED adds the test; the GREEN
    gives a `component` rule of the rule file the folders of `[pyramid] components`.
18. Fix (XR1-14; AC-15; test `pyramid_rules::runner_of_raw_toml`): the GREEN reads `[check] runner` from
    raw TOML and refuses a `stapel.toml` that is not TOML and a `[pyramid]` that is no table.
19. Fix (XR1-2; AC-12; test `pyramid_time::junit_failures`): the RED changes the time-limit part of the
    test to expect ` incomplete` on every kind line; the GREEN marks every kind incomplete when the junit
    run is stopped.
20. Coverage (XR1-5; AC-8; test `pyramid_junit::case_file_pairing`): one commit adds the test, which
    passes with the code of the earlier steps.
20b. Coverage (XR1-6, XR1-8; AC-16; test `pyramid_rules::mark_before_project_rule`): one commit adds the
    test, which passes with the code of the earlier steps.

## Review

**Reviewers and rounds.** Spec review rounds 1 and 2 (stapel-spec-reviewer); code review round 1
(stapel-reviewer, stapel-external-reviewer on opus, stapel-drift on the whole ticket) with fix steps 16,
16b, 17, 18, 19 and coverage steps 20, 20b; code review round 2 (stapel-reviewer, stapel-external-reviewer
on opus; drift runs once) whose one MEDIUM (XR2-1) and three LOWs were ticket-text gaps, patched as AC-18,
AC-19 and Design as built and confirmed by `stapel ok`. Round 2 left no HIGH finding, so no third round
was run.

**Checks.** Each `stapel check` ran with the case-sensitive TMPDIR: the step check after step 15 and after
the fix steps, every step failing at RED and passing at GREEN and HEAD (steps 10, 20 and 20b are coverage
commits); the head check at 2e90eac passed 1403 tests (suite 811 s). No stand: the ticket promises no
screen output beyond the lines its tests compare.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 2 | 9 | 4 | 0 | defer 1, patch 14 |
| spec-review | 2 | reviewer | 2 | 10 | 5 | 0 | defer 1, patch 16 |
| code-review | 1 | drift, external, reviewer | 0 | 8 | 22 | 0 | defer 11, patch 19 |
| code-review | 2 | external, reviewer | 0 | 1 | 12 | 0 | defer 9, patch 4 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| steps | pass | 35dae8d | 2026-12-06T08:08:12Z | cached 15, pass 5 |
| head | pass | 2e90eac | 2026-12-06T08:32:12Z | cached 20 |
<!-- stapel:review:end -->

## Summary

`stapel pyramid` picks the rule file of the runner (`cargo.toml` or `junit.toml`, no fallback) and, under
junit, counts the TS tests of the jest test files: the parsed tests and the report cases that no parsed
test matches, with plain names before `.each` templates and cases with a file first. `stapel init` ships
junit rules for e2e, system, library-api and unit, and property-based and golden. `stapel.toml` may add
project rules (`[[pyramid.level]]`, `[[pyramid.technique]]`, a `path` glob, `[pyramid] components` with
`component = true`) ahead of the shipped rules, and a line `// stapel: level=… technique=…` right above a
test gives its kinds ahead of all rules; a bad mark prints `unknown-mark`. Under `--time` the junit times,
failures and not-run cases go to the kind lines and the `unfound` line of STP-53 is gone.

- Built: 15 Plan steps (step 10 a coverage commit with a `history:` line, its time part as step 10b),
  5 fix steps and 2 coverage steps of code review round 1 (steps 16 and 20 split for the brief size).
- Checks: the step checks after step 15 and after the fix steps; the full check before the close passed
  (1403 tests, suite 811 s).
- Reviews: spec review rounds 1 and 2; code review round 1 (reviewer, external on opus, drift) and
  round 2 (reviewer, external on opus); no third round, since round 2 left no HIGH finding. Round 2's one
  MEDIUM (XR2-1) was a spec gap: AC-18 now states the ` incomplete` lines of a stopped junit run.
- Spec changes after code review: AC-14 also for a rule of the rule file; AC-17 `<text>` is the comment;
  new AC-18 (` incomplete` under junit) and AC-19 (a `stapel.toml` that is not TOML or a `pyramid` that is
  no table is refused; a key `Config` does not know changes neither runner nor report).
- Outside the promise: the closed STP-53 ticket text lost two backticks (c7561bf), so the full ticket
  lint passes on main too.
- Deferred, for the person to decide here or in a later ticket of 5.2d:
  - SR1-14 (a stale report from an earlier run is read), SR2-16 and XR1-9 (`xit`, `fit`, `xdescribe`,
    `it.only.each`, `test.concurrent`, tagged-template tables, and the `%f` and `%$` placeholders);
  - template edges: CR1-6/CR2-1 (`${` with no `}`), XR1-10/CR2-2 (placeholders in a `describe` title),
    XR1-11 (escapes in titles);
  - CR1-7, XR1-13, CR2-4 (Windows and `../` paths of a report case);
  - CR1-8 (`exec` and `fork` prefixes catch `executeQuery`, `forkJoin`);
  - XR1-12, CR2-5 (a glob with many `*` in one segment is exponential);
  - XR2-2, CR2-3 (`--time` still reads `[check]` through `Config::parse`; a non-string runner or report
    is read as none); CR1-5 (exit 1 under `--time` with an unreadable report, from STP-53);
  - XR2-6 (a `.` component folder holds for no test), CR2-6 and XR2-7 (no junit test of a component
    rule, no test of a mark against a project technique rule), CR1-9 (order of `failed:` lines),
    XR1-15 (the TS walk also runs on Rust files).
- Agent decisions to overrule if wrong: those of Design (before the build and as built), mainly
  `place`, `in_macro` and `binary_mention` refused under junit; `call_prefix` stays a prefix; a junit
  run stopped by the limit marks every kind ` incomplete`; `[pyramid]`, the runner and the report are
  read from the raw TOML of `stapel.toml`; a `// stapel:` comment after code is an unknown mark.
- Next: the ticket of 5.2d with the eight deferred Rust LOWs of STP-51 and DRM-1 of STP-52, as decided
  at the Frame.
