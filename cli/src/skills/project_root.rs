//! Pinning an installer's project root to the new project.
//!
//! Some installers (impeccable's, with `--scope=project`) do not install into
//! their working directory: they walk up from it to the nearest `.git` and
//! treat that directory as the project. The skills are installed before the
//! git step, so a project scaffolded inside another repository has no `.git`
//! of its own yet, and the installer would write into the enclosing
//! repository instead. Impeccable offers no flag or environment variable to
//! name the root, so the scaffolder gives it the marker it searches for: an
//! empty `.git` directory in the project, removed as soon as the installer
//! exits.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// The entry a root-seeking installer stops at.
pub const ROOT_MARKER_NAME: &str = ".git";

/// Holds the project root pinned while it is alive. Dropping it removes the
/// marker it created; a `.git` that was already there is never touched.
#[derive(Debug)]
pub struct RootPin {
    /// The marker this pin created, or `None` when the project already had
    /// one.
    created: Option<PathBuf>,
}

impl RootPin {
    /// Makes `project` the root a root-seeking installer finds, creating an
    /// empty marker there unless it already has a `.git` of any kind.
    pub fn pin(project: &Path) -> Result<RootPin> {
        let marker = project.join(ROOT_MARKER_NAME);
        if marker.symlink_metadata().is_ok() {
            return Ok(RootPin { created: None });
        }
        std::fs::create_dir(&marker)
            .with_context(|| format!("creating the project root marker {}", marker.display()))?;
        Ok(RootPin { created: Some(marker) })
    }
}

impl Drop for RootPin {
    /// Removes the marker this pin created. `remove_dir` only removes an empty
    /// directory, so a marker something wrote into is left for the user to see
    /// rather than deleted with its contents.
    fn drop(&mut self) {
        if let Some(marker) = &self.created {
            let _ = std::fs::remove_dir(marker);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_without_a_git_entry_gets_a_marker_while_pinned() {
        let project = tempfile::tempdir().unwrap();

        let pin = RootPin::pin(project.path()).unwrap();
        assert!(project.path().join(ROOT_MARKER_NAME).is_dir());

        drop(pin);
        assert!(!project.path().join(ROOT_MARKER_NAME).exists());
    }

    #[test]
    fn an_existing_git_directory_is_left_alone() {
        let project = tempfile::tempdir().unwrap();
        let git = project.path().join(ROOT_MARKER_NAME);
        std::fs::create_dir(&git).unwrap();
        std::fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();

        drop(RootPin::pin(project.path()).unwrap());

        assert!(git.join("HEAD").is_file());
    }

    #[test]
    fn an_existing_git_file_is_left_alone() {
        let project = tempfile::tempdir().unwrap();
        let git = project.path().join(ROOT_MARKER_NAME);
        std::fs::write(&git, "gitdir: elsewhere\n").unwrap();

        drop(RootPin::pin(project.path()).unwrap());

        assert_eq!(std::fs::read_to_string(&git).unwrap(), "gitdir: elsewhere\n");
    }

    #[test]
    fn a_marker_something_wrote_into_is_not_deleted() {
        let project = tempfile::tempdir().unwrap();
        let pin = RootPin::pin(project.path()).unwrap();
        let note = project.path().join(ROOT_MARKER_NAME).join("note");
        std::fs::write(&note, "kept").unwrap();

        drop(pin);

        assert!(note.is_file());
    }
}
