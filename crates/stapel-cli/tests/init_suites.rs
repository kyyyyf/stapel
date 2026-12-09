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
    }
}
