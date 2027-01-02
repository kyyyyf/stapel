//! Helpers shared by the tests of the workspace (STP-77): the lookup of a grammar library, and the
//! reader of a pyramid note (STP-84).

use std::path::{Path, PathBuf};

fn file_name(package: &str) -> String {
    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    format!("lib{}.{ext}", package.replace('-', "_"))
}

fn folder_name(path: &Path) -> Option<&str> {
    path.file_name().and_then(|n| n.to_str())
}

/// Finds the library of the grammar `package` for the test executable `exe`, in the folder
/// layout of cargo 1.93 (beside the executable in `deps`) or of cargo 1.100
/// (`build/<package>/<hash>/out/`).
pub fn library_for(exe: &Path, package: &str) -> Result<PathBuf, String> {
    let file = file_name(package);
    let dir = exe.parent().ok_or_else(|| {
        format!(
            "no library of {package}: {} has no folder",
            exe.display()
        )
    })?;
    if folder_name(dir) == Some("deps") {
        let lib = dir.join(&file);
        return if lib.is_file() {
            Ok(lib)
        } else {
            Err(format!(
                "no library {file} of {package} in {}",
                dir.display()
            ))
        };
    }
    let build = if folder_name(dir) == Some("out") {
        dir.parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .filter(|b| folder_name(b) == Some("build"))
    } else {
        None
    };
    let Some(build) = build else {
        return Err(format!(
            "no library of {package}: {} is in neither cargo layout (searched {})",
            exe.display(),
            dir.display()
        ));
    };
    let limit = std::fs::metadata(exe)
        .and_then(|m| m.modified())
        .map_err(|e| format!("cannot read the time of {}: {e}", exe.display()))?;
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    if let Ok(hashes) = std::fs::read_dir(build.join(package)) {
        for hash in hashes.flatten() {
            let lib = hash.path().join("out").join(&file);
            let Ok(time) = std::fs::metadata(&lib).and_then(|m| m.modified()) else {
                continue;
            };
            if time > limit {
                continue;
            }
            if best.as_ref().is_none_or(|(t, _)| time > *t) {
                best = Some((time, lib));
            }
        }
    }
    best.map(|(_, lib)| lib).ok_or_else(|| {
        format!(
            "no library {file} of {package} that is not newer than the test in {}",
            build.join(package).display()
        )
    })
}

/// Writes a fake `cargo` script into `bin` and returns a `PATH` with `bin` first. The script
/// copies the library of the package named by the first `name = "..."` line of `Cargo.toml` to
/// `release/` in the folder after `--target-dir` (or in `target`); another name exits 1.
pub fn fake_cargo_path(bin: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let mut cases = String::new();
    for package in ["stapel-grammar-rust", "stapel-grammar-typescript"] {
        let lib = grammar_library(package);
        cases.push_str(&format!(
            "  {package}) SRC='{}' ;;\n",
            lib.display()
        ));
    }
    let script = format!(
        "#!/bin/sh\n\
         N=$(sed -n 's/^name = \"\\(.*\\)\"$/\\1/p' Cargo.toml | head -n 1)\n\
         case \"$N\" in\n\
         {cases}  *) exit 1 ;;\n\
         esac\n\
         T=target\n\
         while [ $# -gt 0 ]; do\n\
         \x20 if [ \"$1\" = --target-dir ]; then T=\"$2\"; fi\n\
         \x20 shift\n\
         done\n\
         mkdir -p \"$T/release\"\n\
         cp \"$SRC\" \"$T/release/$(basename \"$SRC\")\" || exit 1\n\
         exit 0\n"
    );
    std::fs::create_dir_all(bin).expect("the fake cargo folder is made");
    let cargo = bin.join("cargo");
    std::fs::write(&cargo, script).expect("the fake cargo is written");
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755))
        .expect("the fake cargo is executable");
    format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    )
}

/// The path of the running test binary; panics when the system gives none.
pub fn test_binary_path() -> PathBuf {
    std::env::current_exe().expect("the test executable has a path")
}

/// The library of the grammar `package` for the running test executable; panics with the
/// error of [`library_for`].
pub fn grammar_library(package: &str) -> PathBuf {
    let exe = test_binary_path();
    library_for(&exe, package).unwrap_or_else(|e| panic!("{e}"))
}

const LEVELS: [&str; 5] = ["unit", "component", "library-api", "system", "e2e"];

/// One range of a pyramid note: the level, the lowest and the highest share.
pub type Range = (&'static str, i64, i64);

/// The tolerance and the range of each level in a pyramid note of the ledger (STP-84). A word may have
/// brackets or punctuation around it, since the person writes the note in their own words.
pub fn read_note(note: &str) -> Result<(i64, Vec<Range>), String> {
    let words: Vec<&str> = note
        .split_whitespace()
        .map(|w| w.trim_matches(['(', ')', ',', ';', ':', '.']))
        .collect();
    let tolerance = words
        .windows(2)
        .find_map(|p| if p[0] == "tolerance" { p[1].parse().ok() } else { None })
        .ok_or_else(|| format!("no tolerance in: {note}"))?;
    let mut ranges = Vec::new();
    for level in LEVELS {
        let range = words
            .windows(2)
            .filter(|p| p[0] == level)
            .find_map(|p| {
                let (lo, hi) = p[1].split_once('-')?;
                Some((level, lo.parse().ok()?, hi.parse().ok()?))
            })
            .ok_or_else(|| format!("no range of {level} in: {note}"))?;
        ranges.push(range);
    }
    Ok((tolerance, ranges))
}

/// Removes every variable of the process whose name starts with `GIT_` (STP-91). The names are taken
/// first and compared as bytes, so that a value that is not UTF-8 does not matter.
///
/// # Safety
/// The process has one thread: call it only from the start-up of the process.
pub unsafe fn drop_git_variables() {
    use std::os::unix::ffi::OsStrExt;

    let names: Vec<std::ffi::OsString> = std::env::vars_os()
        .map(|(name, _)| name)
        .filter(|name| name.as_bytes().starts_with(b"GIT_"))
        .collect();
    for name in names {
        // SAFETY: the caller promises that the process has one thread.
        unsafe { std::env::remove_var(name) };
    }
}

/// Places a start-up function in the test crate that calls `drop_git_variables` before `main` (STP-91).
/// The macro stands in the crate of the test, so the linker keeps the function.
#[macro_export]
macro_rules! drop_git_variables {
    () => {
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        compile_error!("drop_git_variables! works on macOS and Linux only");

        const _: () = {
            extern "C" fn start() {
                // SAFETY: at the start of the process there is one thread.
                unsafe { $crate::drop_git_variables() }
            }

            #[used]
            #[cfg_attr(
                target_os = "macos",
                unsafe(link_section = "__DATA,__mod_init_func")
            )]
            #[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array"))]
            static START: extern "C" fn() = start;
        };
    };
}
