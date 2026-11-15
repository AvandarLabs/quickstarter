//! End-to-end tests of the version-control step and of where the project
//! lands, driven through the real binary under `--yes`.
//!
//! `gh` is never logged in here (see `cli_sandbox`), so these cover the local
//! repository and every GitHub refusal, but never create a real repository.

#[path = "support/cli_sandbox.rs"]
mod cli_sandbox;
// Only the Rust project type is built here.
#[allow(dead_code)]
#[path = "support/fixture_templates.rs"]
mod fixture_templates;
#[path = "support/git_fixture.rs"]
mod git_fixture;

use std::process::Output;

use cli_sandbox::{Sandbox, stderr, stdout};
use fixture_templates::RUST_PROJECT_TYPE;

/// A complete `--yes` command for a project called `my-app` built at `dir`,
/// plus `extra`.
fn build_at(sandbox: &Sandbox, dir: &str, extra: &[&str]) -> Output {
    let mut args = vec!["--yes", "--name", "my-app", "--dir", dir, "-p", RUST_PROJECT_TYPE];
    args.extend_from_slice(extra);
    sandbox.run(&args)
}

fn build(sandbox: &Sandbox, extra: &[&str]) -> Output {
    build_at(sandbox, sandbox.target_dir.to_str().unwrap(), extra)
}

#[test]
fn the_project_is_a_git_repository_by_default() {
    let sandbox = Sandbox::new();
    let output = build(&sandbox, &[]);
    assert!(output.status.success(), "{}", stderr(&output));

    let project = sandbox.target_dir.join("my-app");
    assert!(project.join(".git").exists());
    // Without --github-owner, --yes never reaches GitHub.
    assert!(!stdout(&output).contains("GitHub"), "{}", stdout(&output));
}

#[test]
fn no_git_leaves_the_project_without_a_repository() {
    let sandbox = Sandbox::new();
    let output = build(&sandbox, &["--no-git"]);
    assert!(output.status.success(), "{}", stderr(&output));

    let project = sandbox.target_dir.join("my-app");
    assert!(project.join("README.md").is_file());
    assert!(!project.join(".git").exists());
}

#[test]
fn a_github_owner_without_gh_logged_in_fails_before_building() {
    let sandbox = Sandbox::new();
    let output = build(&sandbox, &["--github-owner", "someone"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("gh auth login"), "{}", stderr(&output));
    assert!(!sandbox.target_dir.join("my-app").exists());
}

#[test]
fn a_location_named_after_the_project_is_not_nested() {
    let sandbox = Sandbox::new();
    let location = sandbox.target_dir.join("my-app");

    let output = build_at(&sandbox, location.to_str().unwrap(), &[]);
    assert!(output.status.success(), "{}", stderr(&output));

    assert!(location.join("README.md").is_file());
    assert!(!location.join("my-app").exists());
}

#[test]
fn an_empty_directory_made_ahead_of_time_is_built_into() {
    let sandbox = Sandbox::new();
    let location = sandbox.target_dir.join("my-app");
    std::fs::create_dir(&location).unwrap();

    let output = build_at(&sandbox, location.to_str().unwrap(), &[]);
    assert!(output.status.success(), "{}", stderr(&output));

    assert!(location.join("README.md").is_file());
    assert!(location.join(".git").exists());
    assert!(!location.join("my-app").exists());
}

#[test]
fn a_non_empty_directory_named_after_the_project_is_refused() {
    let sandbox = Sandbox::new();
    let location = sandbox.target_dir.join("my-app");
    std::fs::create_dir(&location).unwrap();
    std::fs::write(location.join("notes.txt"), "mine").unwrap();

    let output = build_at(&sandbox, location.to_str().unwrap(), &[]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("already exists"), "{}", stderr(&output));
    assert_eq!(std::fs::read_to_string(location.join("notes.txt")).unwrap(), "mine");
}
