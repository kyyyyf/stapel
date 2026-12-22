//! Helpers shared by the tests of the workspace (STP-77): the lookup of a grammar library.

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

/// The library of the grammar `package` for the running test executable; panics with the
/// error of [`library_for`].
pub fn grammar_library(package: &str) -> PathBuf {
    let exe = std::env::current_exe().expect("the test executable has a path");
    library_for(&exe, package).unwrap_or_else(|e| panic!("{e}"))
}
