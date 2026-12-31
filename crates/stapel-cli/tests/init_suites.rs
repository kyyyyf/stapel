//! STP-63: the suite workflows written by `stapel init`.

mod common;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn run_init(dir: &std::path::Path) -> String {
    let mut cmd = common::stapel(dir);
    cmd.env("STAPEL_TEST_BUILD_COMMIT", SHA);
    let out = cmd
        .args(["init", "--prefix", "ABC"])
        .assert()
        .success()
        .get_output()
        .clone();
    String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap()
}

// STP-63 AC-14: an unchanged suite workflow of an older stapel is rewritten, an edited one is kept
// with the warning of `stapel-check.yml`, and a file whose table was removed stays as it is.
#[test]
fn reruns() {
    use sha2::{Digest, Sha256};
    let repo = common::git_repo();
    let dir = repo.path();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    run_init(dir);
    let toml_path = dir.join(".stapel/stapel.toml");
    let base = std::fs::read_to_string(&toml_path).unwrap();
    let mut text = base.clone();
    text.push_str(
        "\n[suites.push]\nlevels = [\"unit\"]\n\
         \n[suites.release]\nlevels = [\"unit\"]\n\
         \n[suites.schedule]\nlevels = [\"unit\"]\ncron = \"0 3 * * 1\"\n",
    );
    std::fs::write(&toml_path, &text).unwrap();
    run_init(dir);

    let rel = |name: &str| format!(".github/workflows/stapel-{name}.yml");
    let golden = |name: &str| {
        let body = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("tests/golden/stapel_{name}.yml")),
        )
        .unwrap()
        .replace("{PREFIX}", "ABC")
        .replace("{COMMIT}", SHA)
        .replace("{CRON}", "0 3 * * 1");
        let hash: String = Sha256::digest(body.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        format!("# stapel: {} sha256:{hash}\n{body}", env!("CARGO_PKG_VERSION"))
    };
    let marked = |version: &str, body: &str| {
        let hash: String = Sha256::digest(body.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        format!("# stapel: {version} sha256:{hash}\n{body}")
    };

    // push: unchanged text of an older stapel; release: edited; schedule: table removed.
    let old_push = marked("0.0.1", "name: old\n");
    std::fs::write(dir.join(rel("push")), &old_push).unwrap();
    let edited_release = format!("{}# my edit\n", golden("release"));
    std::fs::write(dir.join(rel("release")), &edited_release).unwrap();
    let schedule_before = common::read(dir, &rel("schedule"));
    let mut text = base.clone();
    text.push_str(
        "\n[suites.push]\nlevels = [\"unit\"]\n\
         \n[suites.release]\nlevels = [\"unit\"]\n",
    );
    std::fs::write(&toml_path, text).unwrap();

    let output = run_init(dir);
    assert!(
        output.lines().any(|l| l == format!("updated: {}", rel("push"))),
        "{output}"
    );
    assert_eq!(common::read(dir, &rel("push")), golden("push"));
    assert!(
        output.lines().any(|l| l
            == format!(
                "warning: {} is not the file stapel wrote; kept. Delete it and run stapel init to \
                 take stapel's text",
                rel("release")
            )),
        "{output}"
    );
    assert_eq!(common::read(dir, &rel("release")), edited_release);
    assert_eq!(common::read(dir, &rel("schedule")), schedule_before);
    assert!(!output.contains(&rel("schedule")), "{output}");
}

// STP-63 AC-13: the three files are the marker line plus the golden workflows, and `init` says
// `created:` for each.
#[test]
fn writes_workflows() {
    let repo = common::git_repo();
    let dir = repo.path();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    run_init(dir);
    let toml_path = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml_path).unwrap();
    text.push_str(
        "\n[suites.push]\nlevels = [\"unit\"]\n\
         \n[suites.release]\nlevels = [\"unit\"]\n\
         \n[suites.schedule]\nlevels = [\"unit\"]\ncron = \"0 3 * * 1\"\n",
    );
    std::fs::write(&toml_path, text).unwrap();
    let output = run_init(dir);
    for name in ["push", "release", "schedule"] {
        let rel = format!(".github/workflows/stapel-{name}.yml");
        assert!(
            output.lines().any(|l| l == format!("created: {rel}")),
            "{output}"
        );
        let written = common::read(dir, &rel);
        let (marker, body) = written.split_once('\n').expect("marker line");
        let rest = marker.strip_prefix("# stapel: ").expect("marker form");
        let (version, hash) = rest.split_once(" sha256:").expect("marker form");
        assert_eq!(version, env!("CARGO_PKG_VERSION"));
        use sha2::{Digest, Sha256};
        let digest: String = Sha256::digest(body.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(digest, hash, "the hash does not match in {rel}");
        let golden = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("tests/golden/stapel_{name}.yml")),
        )
        .unwrap()
        .replace("{PREFIX}", "ABC")
        .replace("{COMMIT}", SHA)
        .replace("{CRON}", "0 3 * * 1");
        assert_eq!(body, golden, "{rel}");
        // AC-18: the grammar library is built before the suite runs.
        let build = body.find("run: stapel grammar build").expect("a grammar build step");
        let suite = body.find(&format!("stapel suite {name}")).expect("a suite step");
        assert!(build < suite, "{rel}: grammar build after the suite");
    }
}

// STP-63 AC-15: no suite workflow for a project with only `[suites.ticket]`, the junit runner, a key
// without a prefix or a bad table (which also warns); a folder at a suite workflow path exits 2 and
// writes nothing.
#[test]
fn no_workflows() {
    let push = ".github/workflows/stapel-push.yml";
    let check = ".github/workflows/stapel-check.yml";
    // A set-up project whose `stapel.toml` got `extra`, then `edit` of the text.
    let project = |extra: &str, edit: &dyn Fn(String) -> String| {
        let repo = common::git_repo();
        let dir = repo.path();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        run_init(dir);
        let toml_path = dir.join(".stapel/stapel.toml");
        let mut text = std::fs::read_to_string(&toml_path).unwrap();
        text.push_str(extra);
        std::fs::write(&toml_path, edit(text)).unwrap();
        repo
    };
    let same = |t: String| t;
    let suites_warning = |output: &str| output.lines().any(|l| l.starts_with("warning:") && l.contains("suite"));

    let repo = project("\n[suites.ticket]\nlevels = [\"unit\"]\n", &same);
    let output = run_init(repo.path());
    assert!(!repo.path().join(push).exists(), "{output}");
    assert!(!suites_warning(&output), "{output}");

    let both = "\n[suites.ticket]\nlevels = [\"unit\"]\n\n[suites.push]\nlevels = [\"unit\"]\n";
    let repo = project(both, &|t| {
        t.replace(
            "runner = \"cargo\"",
            "runner = \"junit\"\ncommand = \"true {file}\"\nreport = \"junit.xml\"",
        )
    });
    let output = run_init(repo.path());
    assert!(!repo.path().join(push).exists(), "{output}");
    assert!(!suites_warning(&output), "{output}");

    let repo = project(both, &|t| t.replace("ABC-{n}", "T{n}"));
    let output = run_init(repo.path());
    assert!(!repo.path().join(push).exists(), "{output}");
    assert!(!suites_warning(&output), "{output}");

    let repo = project("\n[suites.push]\nlevels = [\"huge\"]\n", &same);
    let output = run_init(repo.path());
    assert!(!repo.path().join(push).exists(), "{output}");
    assert!(
        output.lines().any(|l| l.starts_with("warning:") && l.contains("huge")),
        "{output}"
    );

    let repo = project("\n[suites.push]\nlevels = [\"unit\"]\n", &same);
    let dir = repo.path();
    std::fs::remove_file(dir.join(check)).unwrap();
    std::fs::create_dir_all(dir.join(push)).unwrap();
    let mut cmd = common::stapel(dir);
    cmd.env("STAPEL_TEST_BUILD_COMMIT", SHA);
    let out = cmd.args(["init"]).assert().code(2).get_output().clone();
    assert!(!dir.join(check).exists());
    assert!(dir.join(push).is_dir());
    assert!(String::from_utf8_lossy(&out.stderr).contains("stapel-push.yml"));
}

// STP-63 AC-16: the schedule workflow holds the cron of `[suites.schedule]` in place of `0 3 * * 1`.
#[test]
fn schedule_cron() {
    let repo = common::git_repo();
    let dir = repo.path();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    run_init(dir);
    let toml_path = dir.join(".stapel/stapel.toml");
    let mut text = std::fs::read_to_string(&toml_path).unwrap();
    text.push_str("\n[suites.schedule]\nlevels = [\"unit\"]\ncron = \"15 2 * * *\"\n");
    std::fs::write(&toml_path, text).unwrap();
    run_init(dir);
    let written = common::read(dir, ".github/workflows/stapel-schedule.yml");
    let body = written.split_once('\n').expect("marker line").1;
    let golden = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/stapel_schedule.yml"),
    )
    .unwrap()
    .replace("{PREFIX}", "ABC")
    .replace("{COMMIT}", SHA)
    .replace("{CRON}", "15 2 * * *");
    assert_eq!(body, golden);
    assert!(body.contains("- cron: \"15 2 * * *\""));
    assert!(!body.contains("0 3 * * 1"));
}

// STP-74 AC-4, AC-6: with `[ci] install` the push, release and schedule workflows hold the Install
// command as a single-quoted `run` value, also with no or a dirty build commit; a bad `[suites]` writes
// none of them and warns; without `[ci]` and a clean build commit nothing is written and nothing warns.
#[test]
fn install_command() {
    use sha2::{Digest, Sha256};
    const PINNED: &str = "run: cargo install --git https://github.com/kyyyyf/stapel --rev {COMMIT} --locked stapel-cli";
    let init_with = |dir: &std::path::Path, commit: Option<&str>| {
        let mut cmd = common::stapel(dir);
        cmd.env_remove("STAPEL_TEST_BUILD_COMMIT");
        if let Some(v) = commit {
            cmd.env("STAPEL_TEST_BUILD_COMMIT", v);
        }
        let out = cmd.arg("init").assert().success().get_output().clone();
        String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap()
    };
    let project = |extra: &str| {
        let repo = common::git_repo();
        let dir = repo.path();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        run_init(dir);
        let toml_path = dir.join(".stapel/stapel.toml");
        let mut text = std::fs::read_to_string(&toml_path).unwrap();
        text.push_str(extra);
        std::fs::write(&toml_path, text).unwrap();
        repo
    };
    let rel = |name: &str| format!(".github/workflows/stapel-{name}.yml");
    let suites = |cron: &str| {
        format!(
            "\n[suites.push]\nlevels = [\"unit\"]\n\
             \n[suites.release]\nlevels = [\"unit\"]\n\
             \n[suites.schedule]\nlevels = [\"unit\"]\ncron = \"{cron}\"\n"
        )
    };
    let ci = |command: &str| {
        format!("\n[ci]\ninstall = {}\n", toml::Value::String(command.to_string()))
    };
    let dirty = format!("{SHA}-dirty");
    let commands = [
        "sh ci/install-stapel.sh --fast",
        "export K=${{ secrets.TOKEN }}: 'x' # {PREFIX} {COMMIT} {CRON} {INSTALL} \\",
    ];
    for command in commands {
        for commit in [None, Some(SHA), Some(dirty.as_str())] {
            let repo = project(&format!("{}{}", suites("15 2 * * *"), ci(command)));
            let dir = repo.path();
            let output = init_with(dir, commit);
            for name in ["push", "release", "schedule"] {
                assert!(
                    output.lines().any(|l| l == format!("created: {}", rel(name))),
                    "{name} {commit:?}: {output}"
                );
                let written = common::read(dir, &rel(name));
                let (marker, body) = written.split_once('\n').expect("marker line");
                let rest = marker.strip_prefix("# stapel: ").expect("marker form");
                let (version, hash) = rest.split_once(" sha256:").expect("marker form");
                assert_eq!(version, env!("CARGO_PKG_VERSION"));
                let digest: String = Sha256::digest(body.as_bytes())
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                assert_eq!(digest, hash, "{name}");
                let golden = std::fs::read_to_string(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join(format!("tests/golden/stapel_{name}.yml")),
                )
                .unwrap()
                .replace("{PREFIX}", "ABC")
                .replace("{CRON}", "15 2 * * *");
                assert!(golden.contains(PINNED), "{name}");
                let want =
                    golden.replace(PINNED, &format!("run: '{}'", command.replace('\'', "''")));
                assert_eq!(body, want, "{name} {commit:?}");
                if let Some(c) = commit {
                    assert!(!written.contains(c), "{name}: {written}");
                }
            }
        }
    }

    // A bad cron with `[ci]` and no build commit: the warning, no suite workflow.
    let repo = project(&format!("{}{}", suites("not a cron"), ci("sh ci/install-stapel.sh")));
    let dir = repo.path();
    let output = init_with(dir, None);
    assert!(
        output.lines().any(|l| l.starts_with("warning: no suite workflow was written")),
        "{output}"
    );
    for name in ["push", "release", "schedule"] {
        assert!(!dir.join(rel(name)).exists(), "{name}: {output}");
    }

    // No `[ci]` and no clean build commit: no suite workflow and no warning about them.
    let repo = project(&suites("not a cron"));
    let dir = repo.path();
    let output = init_with(dir, None);
    assert!(!output.contains("no suite workflow was written"), "{output}");
    assert!(!dir.join(rel("push")).exists(), "{output}");
}

// STP-78 AC-1: the first `stapel init` in a repository whose `stapel.toml` has `[suites]` writes the
// workflows of push, release and schedule with `created:`, and the second run changes nothing.
#[test]
fn first_run() {
    let repo = common::git_repo();
    let dir = repo.path();
    let toml = starter_with(
        "\n[suites.push]\nlevels = [\"unit\"]\n\
         \n[suites.release]\nlevels = [\"unit\"]\n\
         \n[suites.schedule]\nlevels = [\"unit\"]\ncron = \"0 3 * * 1\"\n",
    );
    std::fs::create_dir_all(dir.join(".stapel")).unwrap();
    std::fs::write(dir.join(".stapel/stapel.toml"), toml).unwrap();
    let output = run_init(dir);
    for name in ["push", "release", "schedule"] {
        let rel = format!(".github/workflows/stapel-{name}.yml");
        assert!(output.lines().any(|l| l == format!("created: {rel}")), "{name}: {output}");
        assert!(dir.join(&rel).is_file(), "{rel}");
    }
    assert!(
        output.lines().any(|l| l == "created: .stapel/config/test-kinds/cargo.toml"),
        "{output}"
    );
    let second = run_init(dir);
    assert!(second.contains("already set up: nothing changed"), "{second}");
    assert!(!second.contains("created:") && !second.contains("updated:"), "{second}");
}

// STP-78 AC-2: at the first run a bad `[suites]` writes no suite workflow and the warning names the
// cause; a rule file of the project gives the known level names.
#[test]
fn first_run_reads_the_rules() {
    let push = ".github/workflows/stapel-push.yml";
    let repo = common::git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".stapel")).unwrap();
    std::fs::write(
        dir.join(".stapel/stapel.toml"),
        starter_with("\n[suites.push]\nlevels = [\"huge\"]\n"),
    )
    .unwrap();
    let output = run_init(dir);
    assert!(
        output
            .lines()
            .any(|l| l.starts_with("warning: no suite workflow was written") && l.contains("huge")),
        "{output}"
    );
    assert!(!dir.join(push).exists(), "{output}");

    // A rule file of the project with a level of its own: its names are the known ones.
    let repo = common::git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".stapel/config/test-kinds")).unwrap();
    let rules = "levels = [\"unit\", \"smoke\"]\ntechniques = [\"example\"]\n\n\
                 [[level]]\nname = \"unit\"\nplace = \"src\"\n";
    std::fs::write(dir.join(".stapel/config/test-kinds/cargo.toml"), rules).unwrap();
    std::fs::write(
        dir.join(".stapel/stapel.toml"),
        starter_with("\n[suites.push]\nlevels = [\"smoke\"]\n"),
    )
    .unwrap();
    let output = run_init(dir);
    assert!(output.lines().any(|l| l == format!("created: {push}")), "{output}");
    assert!(!output.contains("no suite workflow was written"), "{output}");
    assert_eq!(common::read(dir, ".stapel/config/test-kinds/cargo.toml"), rules);
}

// STP-78 AC-3: the job `suite` of the push workflow has the line `if: github.ref_name ==
// github.event.repository.default_branch` right under its name, and the trigger still leaves out the
// ticket branches.
#[test]
fn push_runs_on_the_default_branch() {
    let repo = common::git_repo();
    let dir = repo.path();
    let toml = starter_with("\n[suites.push]\nlevels = [\"unit\"]\n");
    std::fs::create_dir_all(dir.join(".stapel")).unwrap();
    std::fs::write(dir.join(".stapel/stapel.toml"), toml).unwrap();
    run_init(dir);
    let text = common::read(dir, ".github/workflows/stapel-push.yml");
    let lines: Vec<&str> = text.lines().collect();
    let job = lines.iter().position(|l| *l == "  suite:").expect("job suite");
    assert_eq!(
        lines.get(job + 1),
        Some(&"    if: github.ref_name == github.event.repository.default_branch"),
        "{text}"
    );
    assert_eq!(text.matches("default_branch").count(), 1, "{text}");
    assert!(lines.contains(&"    branches-ignore: [\"ABC-[0-9]+\"]"), "{text}");
}

/// The starter `stapel.toml` of `stapel init --prefix ABC` with `extra` appended.
fn starter_with(extra: &str) -> String {
    let repo = common::git_repo();
    let dir = repo.path();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    run_init(dir);
    let mut text = std::fs::read_to_string(dir.join(".stapel/stapel.toml")).unwrap();
    text.push_str(extra);
    text
}

// STP-85 AC-10: a rule file of cargo that is not UTF-8 gives no suite workflow, and the warning names the
// file.
#[test]
fn unreadable_rule_file() {
    let push = ".github/workflows/stapel-push.yml";
    let repo = common::git_repo();
    let dir = repo.path();
    std::fs::create_dir_all(dir.join(".stapel/config/test-kinds")).unwrap();
    std::fs::write(dir.join(".stapel/config/test-kinds/cargo.toml"), [0xff_u8, 0xfe, 0x80, b'\n']).unwrap();
    std::fs::write(
        dir.join(".stapel/stapel.toml"),
        starter_with("\n[suites.push]\nlevels = [\"unit\"]\n"),
    )
    .unwrap();
    let output = run_init(dir);
    assert!(
        output.lines().any(|l| l.starts_with("warning: no suite workflow was written")
            && l.contains(".stapel/config/test-kinds/cargo.toml")),
        "{output}"
    );
    assert!(!dir.join(push).exists(), "{output}");
}
