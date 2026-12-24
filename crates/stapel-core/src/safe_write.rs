//! Writes in the working tree that follow no symbolic link (STP-80 AC-22). Each part of the path below the
//! top folder is looked at before the write; a part that is a link fails the write with
//! `<path> is a symbolic link`, the path relative to the top folder. The top folder itself may be reached
//! through a link.

use std::path::{Component, Path, PathBuf};

/// The first part of `path` below `top` that is a symbolic link, as a path relative to `top`; a path
/// outside `top` is not looked at.
pub fn link_in(top: &Path, path: &Path) -> Option<PathBuf> {
    let rel = path.strip_prefix(top).ok()?;
    let mut seen = top.to_path_buf();
    let mut shown = PathBuf::new();
    for part in rel.components() {
        match part {
            Component::Normal(name) => {
                seen.push(name);
                shown.push(name);
                if std::fs::symlink_metadata(&seen).is_ok_and(|m| m.file_type().is_symlink()) {
                    return Some(shown);
                }
            }
            other => {
                seen.push(other.as_os_str());
                shown.push(other.as_os_str());
            }
        }
    }
    None
}

/// Fails with `<path> is a symbolic link` when a part of `path` below `top` is a link.
pub fn check(top: &Path, path: &Path) -> Result<(), String> {
    match link_in(top, path) {
        Some(link) => Err(format!("{} is a symbolic link", link.display())),
        None => Ok(()),
    }
}

/// `std::fs::write` after `check`.
pub fn write(top: &Path, path: &Path, bytes: impl AsRef<[u8]>) -> Result<(), String> {
    check(top, path)?;
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// `std::fs::create_dir_all` after `check`.
pub fn create_dir_all(top: &Path, path: &Path) -> Result<(), String> {
    check(top, path)?;
    std::fs::create_dir_all(path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn names_the_first_link_below_the_top() {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path().join("top");
        std::fs::create_dir_all(top.join("a")).unwrap();
        let other = dir.path().join("other");
        std::fs::create_dir_all(&other).unwrap();
        symlink(&other, top.join("a/b")).unwrap();
        let path = top.join("a/b/c/file");
        assert_eq!(link_in(&top, &path), Some(PathBuf::from("a/b")));
        assert_eq!(
            check(&top, &path),
            Err("a/b is a symbolic link".to_string())
        );
        assert_eq!(link_in(&top, &top.join("a/x")), None);
        // The top folder is reached through a link.
        let via = dir.path().join("via");
        symlink(&top, &via).unwrap();
        assert_eq!(link_in(&via, &via.join("a/x")), None);
    }
}
