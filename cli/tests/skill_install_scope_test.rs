//! Where a skill installer writes when the new project sits inside another git
//! repository.
//!
//! Impeccable's installer finds its "project" by walking up from its working
//! directory to the nearest `.git`. A project scaffolded into a subdirectory of
//! an existing repository has no `.git` of its own until the git step, which
//! runs after the skills, so the installer would write into the enclosing
//! repository. These tests drive the real [`ProcessRunner`] and assert that
//! nothing lands outside the project folder.
//!
//! The first two use a stand-in installer that searches for its root the same
//! way, so they run offline. The last runs the real `npx impeccable` and is
//! ignored by default because it needs the network: run it with
//! `cargo test --test skill_install_scope_test -- --ignored`.

// Only the empty-repository helper is used here.
#[allow(dead_code)]
#[path = "support/git_fixture.rs"]
mod git_fixture;

use std::path::{Path, PathBuf};

use quickstarter::skills::commands::{self, IMPECCABLE_SPEC, SkillCommand};
use quickstarter::skills::install::{CommandRunner, ProcessRunner};

/// A stand-in for impeccable: walks up from the working directory to the
/// nearest `.git` and writes a Claude agent there.
const ROOT_SEEKING_SCRIPT: &str = r#"
dir="$PWD"
while [ ! -e "$dir/.git" ] && [ "$dir" != "/" ]; do dir=$(dirname "$dir"); done
mkdir -p "$dir/.claude/agents"
echo agent > "$dir/.claude/agents/impeccable-stand-in.md"
"#;

/// A throwaway repository with an empty project folder two levels down.
struct NestedProject {
    _temp: tempfile::TempDir,
    outer: PathBuf,
    project: PathBuf,
}

impl NestedProject {
    fn new() -> NestedProject {
        let temp = tempfile::tempdir().unwrap();
        let outer = temp.path().join("outer");
        std::fs::create_dir_all(&outer).unwrap();
        git_fixture::commit_all_allowing_empty(&outer);
        let project = outer.join("apps").join("my-app");
        std::fs::create_dir_all(&project).unwrap();
        NestedProject { _temp: temp, outer, project }
    }

    /// Every path under the enclosing repository that is neither its `.git`
    /// nor inside the project folder.
    fn written_outside_the_project(&self) -> Vec<PathBuf> {
        let mut stray = Vec::new();
        collect_outside(&self.outer, &self.outer, &self.project, &mut stray);
        stray
    }
}

/// Walks `dir`, recording what is not on the path to (or inside) `project`.
fn collect_outside(outer: &Path, dir: &Path, project: &Path, stray: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path == outer.join(".git") || path.starts_with(project) {
            continue;
        }
        if project.starts_with(&path) {
            collect_outside(outer, &path, project, stray);
        } else {
            stray.push(path);
        }
    }
}

fn stand_in_installer(pins_project_root: bool) -> SkillCommand {
    SkillCommand {
        label: "stand-in".to_string(),
        program: "sh".to_string(),
        args: vec!["-c".to_string(), ROOT_SEEKING_SCRIPT.to_string()],
        pins_project_root,
    }
}

#[test]
fn an_unpinned_root_seeking_installer_escapes_into_the_enclosing_repository() {
    let nested = NestedProject::new();

    ProcessRunner.run(&stand_in_installer(false), &nested.project).unwrap();

    assert!(nested.outer.join(".claude/agents/impeccable-stand-in.md").is_file());
}

#[test]
fn a_pinned_installer_writes_only_inside_the_project() {
    let nested = NestedProject::new();

    ProcessRunner.run(&stand_in_installer(true), &nested.project).unwrap();

    assert!(nested.project.join(".claude/agents/impeccable-stand-in.md").is_file());
    assert_eq!(nested.written_outside_the_project(), Vec::<PathBuf>::new());
    assert!(!nested.project.join(".git").exists(), "the root marker was left behind");
}

#[test]
#[ignore = "runs the real `npx impeccable`, which needs the network"]
fn the_real_impeccable_installer_writes_only_inside_the_project() {
    let nested = NestedProject::new();
    let planned = commands::install_commands(&[IMPECCABLE_SPEC.to_string()]);

    ProcessRunner.run(&planned[0], &nested.project).unwrap();

    assert!(nested.project.join(".agents/skills/impeccable/SKILL.md").is_file());
    assert_eq!(nested.written_outside_the_project(), Vec::<PathBuf>::new());
    assert!(!nested.project.join(".git").exists(), "the root marker was left behind");
}
