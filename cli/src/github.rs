//! Publishing the new project to GitHub through the `gh` CLI.
//!
//! GitHub is optional: a machine without `gh`, or with `gh` not logged in, has
//! no [`Account`], and the project is still made a local git repository. When
//! there is one, the user picks which owner the repository goes under: their
//! personal account or one of their organizations.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// The `gh` user a run is logged in as, and every owner it can create under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The personal account's login.
    pub login: String,
    /// The organizations the account belongs to.
    pub orgs: Vec<String>,
}

impl Account {
    /// Every owner a repository can be created under, the personal account
    /// first.
    pub fn owners(&self) -> Vec<&str> {
        std::iter::once(self.login.as_str())
            .chain(self.orgs.iter().map(String::as_str))
            .collect()
    }

    /// Finds the owner `wanted` names, case-insensitively as GitHub does.
    pub fn find_owner(&self, wanted: &str) -> Option<&str> {
        self.owners()
            .into_iter()
            .find(|owner| owner.eq_ignore_ascii_case(wanted.trim()))
    }
}

/// The account `gh` is logged in as, or `None` when `gh` is missing or not
/// logged in. An organization list that cannot be read counts as none, so the
/// personal account is still offered.
pub fn detect() -> Option<Account> {
    gh(&["auth", "status"]).ok()?;
    let login = gh(&["api", "user", "--jq", ".login"])
        .ok()?
        .trim()
        .to_string();
    if login.is_empty() {
        return None;
    }
    let orgs = gh(&["api", "user/orgs", "--paginate", "--jq", ".[].login"])
        .map(|stdout| parse_logins(&stdout))
        .unwrap_or_default();
    Some(Account { login, orgs })
}

/// Creates a private repository `owner/name` from the committed project in
/// `dest`, sets it as `origin`, pushes, and returns the repository's URL.
pub fn create_repo(dest: &Path, owner: &str, name: &str) -> Result<String> {
    let full_name = format!("{owner}/{name}");
    let stdout = run_gh(
        dest,
        &[
            "repo",
            "create",
            &full_name,
            "--private",
            "--source",
            ".",
            "--remote",
            "origin",
            "--push",
        ],
    )
    .with_context(|| format!("creating the GitHub repository {full_name}"))?;
    let url = stdout
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("https://"));
    Ok(url.map_or_else(|| format!("https://github.com/{full_name}"), str::to_string))
}

/// The command that creates the repository by hand, for when `create_repo`
/// fails.
pub fn create_command(owner: &str, name: &str) -> String {
    format!("gh repo create {owner}/{name} --private --source . --remote origin --push")
}

/// Turns a project name into a GitHub repository name. GitHub allows letters,
/// digits, `-`, `_` and `.`, and replaces anything else with `-`; doing the
/// same here means the name we report is the name GitHub creates.
pub fn repo_name(project_name: &str) -> String {
    project_name
        .trim()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
                character
            } else {
                '-'
            }
        })
        .collect()
}

/// Splits `gh`'s one-login-per-line output into logins.
fn parse_logins(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

/// Runs `gh` in the current directory, returning its stdout.
fn gh(args: &[&str]) -> Result<String> {
    run_gh(Path::new("."), args)
}

/// Runs `gh` in `cwd`, turning a non-zero exit into an error carrying its
/// stderr.
fn run_gh(cwd: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("gh")
        .args(args)
        .current_dir(cwd)
        .output()
        .context("running gh")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("gh {} failed: {}", args.join(" "), stderr.trim());
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account() -> Account {
        Account {
            login: "jpsyx".to_string(),
            orgs: vec!["AvandarLabs".to_string()],
        }
    }

    #[test]
    fn the_personal_account_is_the_first_owner() {
        assert_eq!(account().owners(), vec!["jpsyx", "AvandarLabs"]);
    }

    #[test]
    fn an_owner_is_found_case_insensitively() {
        assert_eq!(account().find_owner("avandarlabs"), Some("AvandarLabs"));
        assert_eq!(account().find_owner("someone-else"), None);
    }

    #[test]
    fn logins_are_read_one_per_line() {
        assert_eq!(
            parse_logins("AvandarLabs\n\n  other \n"),
            vec!["AvandarLabs", "other"]
        );
        assert!(parse_logins("").is_empty());
    }

    #[test]
    fn a_repo_name_keeps_the_characters_github_allows() {
        assert_eq!(repo_name("my-app_v2.0"), "my-app_v2.0");
        assert_eq!(repo_name("My App"), "My-App");
    }

    #[test]
    fn the_manual_command_names_the_repository() {
        assert_eq!(
            create_command("AvandarLabs", "my-app"),
            "gh repo create AvandarLabs/my-app --private --source . --remote origin --push"
        );
    }
}
