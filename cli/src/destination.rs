//! Where the new project lands.
//!
//! The project normally lands at `<location>/<name>`. The exception is a
//! location that already ends in the project's name: a user who created
//! `~/src/my-project` ahead of time and then points the scaffolder at it means
//! that directory, not `~/src/my-project/my-project`. Such a directory may
//! already exist as long as it is empty.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Files an otherwise empty directory may hold and still count as empty:
/// macOS drops a `.DS_Store` into any folder opened in Finder.
const IGNORED_ENTRIES: &[&str] = &[".DS_Store"];

/// The directory the project is composed into.
#[derive(Debug, PartialEq, Eq)]
pub struct Destination {
    /// The project's root directory.
    pub path: PathBuf,
    /// Whether `path` existed before the run (an empty directory named after
    /// the project), so a failed run empties it rather than deleting it.
    pub existed: bool,
}

impl Destination {
    /// Resolves where `project_name` lands under `location`, and refuses a
    /// directory that is already taken.
    pub fn resolve(location: &str, project_name: &str) -> Result<Destination> {
        let base = expand_location(location)?;
        let path = target_path(&base, project_name);
        let existed = path.exists();
        if existed && !(path == base && is_empty_dir(&path)?) {
            bail!(
                "{} already exists. Choose a different name or location.",
                path.display()
            );
        }
        Ok(Destination { path, existed })
    }

    /// Removes whatever a failed run wrote, leaving a directory the user made
    /// ahead of time in place.
    pub fn discard(&self) {
        if !self.existed {
            std::fs::remove_dir_all(&self.path).ok();
            return;
        }
        let Ok(entries) = std::fs::read_dir(&self.path) else {
            return;
        };
        for entry in entries.flatten() {
            if is_ignored(&entry.file_name()) {
                continue;
            }
            let path = entry.path();
            if path.is_dir() && !path.is_symlink() {
                std::fs::remove_dir_all(&path).ok();
            } else {
                std::fs::remove_file(&path).ok();
            }
        }
    }
}

/// The project's directory: `base` itself when it is already named after the
/// project, and `base/<name>` otherwise.
fn target_path(base: &Path, project_name: &str) -> PathBuf {
    if base.file_name().is_some_and(|name| name == project_name) {
        base.to_path_buf()
    } else {
        base.join(project_name)
    }
}

/// Turns the typed location into a path, expanding a leading `~` to the home
/// directory and an empty location or `.` to the current directory.
fn expand_location(location: &str) -> Result<PathBuf> {
    if location.is_empty() || location == "." {
        std::env::current_dir().context("reading the current directory")
    } else if let Some(rest) = location.strip_prefix("~/") {
        Ok(home_dir()?.join(rest))
    } else if location == "~" {
        home_dir()
    } else {
        Ok(PathBuf::from(location))
    }
}

fn home_dir() -> Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .context("HOME is not set, so '~' cannot be expanded")
}

/// Whether `path` is a directory holding nothing but ignorable entries.
fn is_empty_dir(path: &Path) -> Result<bool> {
    if !path.is_dir() {
        return Ok(false);
    }
    let mut entries =
        std::fs::read_dir(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(entries.all(|entry| entry.is_ok_and(|entry| is_ignored(&entry.file_name()))))
}

fn is_ignored(name: &std::ffi::OsStr) -> bool {
    IGNORED_ENTRIES.iter().any(|ignored| name == *ignored)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolve_in(base: &Path, project_name: &str) -> Result<Destination> {
        Destination::resolve(base.to_str().unwrap(), project_name)
    }

    #[test]
    fn the_project_lands_under_the_location() {
        let temp = tempfile::tempdir().unwrap();
        let dest = resolve_in(temp.path(), "my-app").unwrap();
        assert_eq!(
            dest,
            Destination {
                path: temp.path().join("my-app"),
                existed: false
            }
        );
    }

    #[test]
    fn a_location_named_after_the_project_is_not_nested() {
        let temp = tempfile::tempdir().unwrap();
        let location = temp.path().join("my-app");

        let dest = resolve_in(&location, "my-app").unwrap();

        assert_eq!(
            dest,
            Destination {
                path: location,
                existed: false
            }
        );
    }

    #[test]
    fn a_trailing_slash_still_counts_as_named_after_the_project() {
        let temp = tempfile::tempdir().unwrap();
        let location = format!("{}/my-app/", temp.path().display());

        let dest = Destination::resolve(&location, "my-app").unwrap();

        assert_eq!(dest.path.file_name().unwrap(), "my-app");
        assert_ne!(dest.path.parent().unwrap().file_name().unwrap(), "my-app");
    }

    #[test]
    fn an_empty_directory_named_after_the_project_is_reused() {
        let temp = tempfile::tempdir().unwrap();
        let location = temp.path().join("my-app");
        std::fs::create_dir(&location).unwrap();
        std::fs::write(location.join(".DS_Store"), "").unwrap();

        let dest = resolve_in(&location, "my-app").unwrap();

        assert_eq!(
            dest,
            Destination {
                path: location,
                existed: true
            }
        );
    }

    #[test]
    fn a_non_empty_directory_named_after_the_project_is_refused() {
        let temp = tempfile::tempdir().unwrap();
        let location = temp.path().join("my-app");
        std::fs::create_dir(&location).unwrap();
        std::fs::write(location.join("notes.txt"), "mine").unwrap();

        let error = resolve_in(&location, "my-app").unwrap_err().to_string();

        assert!(error.contains("already exists"), "{error}");
    }

    #[test]
    fn an_existing_project_directory_under_the_location_is_refused() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir(temp.path().join("my-app")).unwrap();

        // Even an empty one: the user did not point at it, so it may be
        // something else entirely that happens to share the name.
        assert!(resolve_in(temp.path(), "my-app").is_err());
    }

    #[test]
    fn discarding_a_reused_directory_empties_it_but_keeps_it() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("my-app");
        std::fs::create_dir_all(path.join("src")).unwrap();
        std::fs::write(path.join("README.md"), "partial").unwrap();

        Destination {
            path: path.clone(),
            existed: true,
        }
        .discard();

        assert!(path.is_dir());
        assert_eq!(std::fs::read_dir(&path).unwrap().count(), 0);
    }

    #[test]
    fn discarding_a_new_directory_removes_it() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("my-app");
        std::fs::create_dir_all(path.join("src")).unwrap();

        Destination {
            path: path.clone(),
            existed: false,
        }
        .discard();

        assert!(!path.exists());
    }
}
