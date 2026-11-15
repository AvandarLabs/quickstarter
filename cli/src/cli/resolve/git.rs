//! Resolving what to do about version control: whether the project becomes a
//! git repository, and which GitHub owner, if any, it is created under.
//!
//! The GitHub question is only asked of a user `gh` is logged in as, and only
//! when they have an organization to choose: with none, the repository goes
//! under their personal account without asking. `--yes` never creates a
//! repository on GitHub unless `--github-owner` names where, because that is
//! a public action no default should take.

use anyhow::{Result, bail};

use crate::cli::prompts;
use crate::cli::resolve::Resolver;
use crate::github::Account;

/// The git flags a user passed.
#[derive(Debug, Default, Clone, Copy)]
pub struct GitFlags<'a> {
    /// `--git` or `--no-git`, when one was passed.
    pub answer: Option<bool>,
    /// `--github-owner`.
    pub owner: Option<&'a str>,
    /// `--no-github`.
    pub no_github: bool,
}

/// What to do about version control once the project is composed.
#[derive(Debug, PartialEq, Eq)]
pub struct GitPlan {
    /// Whether to make the project a git repository.
    pub init: bool,
    /// The GitHub owner to create the repository under, if any.
    pub github_owner: Option<String>,
}

impl Resolver {
    /// Whether to make the project a git repository (yes by default), and
    /// where on GitHub to create it. `detect` looks up the `gh` account, and is
    /// only called when the answer depends on it.
    pub fn git_plan(
        &self,
        flags: &GitFlags,
        detect: impl FnOnce() -> Option<Account>,
    ) -> Result<GitPlan> {
        let init = match flags.answer {
            Some(answer) => answer,
            None if self.interactive => prompts::confirm_git()?,
            None => true,
        };
        let skip_github = !init || flags.no_github || (flags.owner.is_none() && !self.interactive);
        if skip_github {
            return Ok(GitPlan {
                init,
                github_owner: None,
            });
        }
        let github_owner = github_owner(flags.owner, detect())?;
        Ok(GitPlan { init, github_owner })
    }
}

/// The owner to create the repository under: the one passed, the only one
/// there is, or the one picked from the list. `None` when `gh` has no account.
fn github_owner(passed: Option<&str>, account: Option<Account>) -> Result<Option<String>> {
    if let Some(wanted) = passed {
        return passed_owner(wanted, account).map(Some);
    }
    let Some(account) = account else {
        return Ok(None);
    };
    if account.orgs.is_empty() {
        return Ok(Some(account.login));
    }
    prompts::select_github_owner(&account).map(Some)
}

/// Checks a `--github-owner` value against the owners `gh` can create under.
fn passed_owner(wanted: &str, account: Option<Account>) -> Result<String> {
    let Some(account) = account else {
        bail!(
            "--github-owner needs the gh CLI installed and logged in. Run `gh auth login`, \
             or drop --github-owner to keep the repository local."
        );
    };
    match account.find_owner(wanted) {
        Some(owner) => Ok(owner.to_string()),
        None => bail!(
            "{} cannot create repositories under {wanted:?}. Available owners: {}",
            account.login,
            account.owners().join(", ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn personal_only() -> Option<Account> {
        Some(Account {
            login: "jpsyx".to_string(),
            orgs: Vec::new(),
        })
    }

    fn with_orgs() -> Option<Account> {
        Some(Account {
            login: "jpsyx".to_string(),
            orgs: vec!["AvandarLabs".to_string()],
        })
    }

    fn unreachable_detect() -> Option<Account> {
        panic!("gh should not be consulted");
    }

    fn plan(init: bool, owner: Option<&str>) -> GitPlan {
        GitPlan {
            init,
            github_owner: owner.map(str::to_string),
        }
    }

    #[test]
    fn yes_makes_a_local_repository_without_consulting_gh() {
        let flags = GitFlags::default();
        let result = Resolver::new(false)
            .git_plan(&flags, unreachable_detect)
            .unwrap();
        assert_eq!(result, plan(true, None));
    }

    #[test]
    fn no_git_skips_github_too() {
        let flags = GitFlags {
            answer: Some(false),
            ..GitFlags::default()
        };
        let result = Resolver::new(true)
            .git_plan(&flags, unreachable_detect)
            .unwrap();
        assert_eq!(result, plan(false, None));
    }

    #[test]
    fn no_github_keeps_the_repository_local() {
        let flags = GitFlags {
            answer: Some(true),
            no_github: true,
            ..GitFlags::default()
        };
        let result = Resolver::new(true)
            .git_plan(&flags, unreachable_detect)
            .unwrap();
        assert_eq!(result, plan(true, None));
    }

    #[test]
    fn without_gh_the_repository_stays_local() {
        let flags = GitFlags {
            answer: Some(true),
            ..GitFlags::default()
        };
        let result = Resolver::new(true).git_plan(&flags, || None).unwrap();
        assert_eq!(result, plan(true, None));
    }

    #[test]
    fn a_user_with_no_organization_gets_their_personal_account_unasked() {
        let flags = GitFlags {
            answer: Some(true),
            ..GitFlags::default()
        };
        let result = Resolver::new(true).git_plan(&flags, personal_only).unwrap();
        assert_eq!(result, plan(true, Some("jpsyx")));
    }

    #[test]
    fn a_passed_owner_is_matched_against_the_account() {
        let flags = GitFlags {
            answer: Some(true),
            owner: Some("avandarlabs"),
            no_github: false,
        };
        let result = Resolver::new(false).git_plan(&flags, with_orgs).unwrap();
        assert_eq!(result, plan(true, Some("AvandarLabs")));
    }

    #[test]
    fn an_unknown_passed_owner_lists_the_real_ones() {
        let flags = GitFlags {
            answer: Some(true),
            owner: Some("nope"),
            no_github: false,
        };
        let error = Resolver::new(false)
            .git_plan(&flags, with_orgs)
            .unwrap_err()
            .to_string();
        assert!(error.contains("jpsyx, AvandarLabs"), "{error}");
    }

    #[test]
    fn a_passed_owner_without_gh_says_how_to_log_in() {
        let flags = GitFlags {
            answer: Some(true),
            owner: Some("jpsyx"),
            no_github: false,
        };
        let error = Resolver::new(false)
            .git_plan(&flags, || None)
            .unwrap_err()
            .to_string();
        assert!(error.contains("gh auth login"), "{error}");
    }
}
