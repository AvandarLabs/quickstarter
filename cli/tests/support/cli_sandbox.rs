//! Running the real binary against a cloneable fixture template repository.
//!
//! Every run is cut off from the developer's GitHub login: `gh` is pointed at
//! an empty config directory and the token variables are cleared, so no test
//! can ever create a real repository, whatever machine runs it.

use std::path::PathBuf;
use std::process::{Command, Output};

use crate::fixture_templates;
use crate::git_fixture;

/// A temp directory holding the cloneable template fixture and the target dir.
pub struct Sandbox {
    temp: tempfile::TempDir,
    pub template_repo: PathBuf,
    pub target_dir: PathBuf,
}

impl Sandbox {
    /// Writes and commits the fixture templates, and makes an empty target.
    pub fn new() -> Sandbox {
        let temp = tempfile::tempdir().unwrap();
        let template_repo = temp.path().join("template-repo");
        fixture_templates::write(&template_repo);
        git_fixture::commit_all(&template_repo);

        let target_dir = temp.path().join("target");
        std::fs::create_dir_all(&target_dir).unwrap();

        Sandbox { temp, template_repo, target_dir }
    }

    /// Runs the binary with `args`, building from the fixture templates.
    pub fn run(&self, args: &[&str]) -> Output {
        let gh_config = self.temp.path().join("gh-config");
        std::fs::create_dir_all(&gh_config).unwrap();
        Command::new(env!("CARGO_BIN_EXE_quickstarter"))
            .args(args)
            .args(["--repo", self.template_repo.to_str().unwrap()])
            .env("GH_CONFIG_DIR", &gh_config)
            .env_remove("GH_TOKEN")
            .env_remove("GITHUB_TOKEN")
            .env_remove("GH_ENTERPRISE_TOKEN")
            .env_remove("GITHUB_ENTERPRISE_TOKEN")
            .output()
            .unwrap()
    }

}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).to_string()
}
