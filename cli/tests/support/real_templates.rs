//! Shared helpers for integration tests that compose the real, authored
//! templates under `templates/` rather than fixtures.

use std::path::{Path, PathBuf};

use quickstarter::catalog::{self, Catalog, Selection};
use quickstarter::compose::{self, ComposePlan};
use quickstarter::skills::{commands, install};

/// Root of this repository, one level above the `cli/` crate.
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Discovers the real template catalog from `templates/`.
pub fn catalog() -> Catalog {
    catalog::discover(&repo_root().join("templates")).unwrap()
}

/// The selection a user's answers would produce, validated by the same code
/// the CLI uses.
fn selection<'catalog>(
    catalog: &'catalog Catalog,
    project_type_key: &str,
    capability_keys: &[&str],
) -> Selection<'catalog> {
    let project_type = catalog
        .project_types
        .iter()
        .find(|one| one.key == project_type_key)
        .unwrap_or_else(|| panic!("the templates declare no '{project_type_key}' project type"));
    let keys: Vec<String> = capability_keys.iter().map(|key| (*key).to_string()).collect();
    Selection::resolve(project_type, &keys, &catalog.capabilities).unwrap()
}

/// Composes one combination of real tags into `dest`, exactly as a run does.
pub fn compose_project(project_type_key: &str, capability_keys: &[&str], dest: &Path) {
    let root = repo_root();
    let catalog = catalog();
    let selection = selection(&catalog, project_type_key, capability_keys);

    // The real run selects the skills first, because the templates carry a
    // token naming the ones that install themselves.
    let specs =
        install::select_specs(&root, &selection.project_type.key, &selection.capability_keys())
            .unwrap();
    let mut extra_tokens = compose::tokens::Tokens::new();
    extra_tokens.insert(
        "SELF_INSTALLING_SKILLS".to_string(),
        commands::self_installing_skill_names(&specs).join(" "),
    );

    let plan = ComposePlan {
        template_root: &root,
        project_type: selection.project_type,
        capabilities: &selection.capabilities,
        project_name: "Demo App",
        package_name: "demo-app",
        extra_tokens,
    };
    compose::compose(&plan, dest).unwrap();
}

/// Fails if any composed text file still contains an unfilled `{{TOKEN}}`.
pub fn assert_no_unfilled_tokens(dir: &Path) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let meta = std::fs::symlink_metadata(&path).unwrap();
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            assert_no_unfilled_tokens(&path);
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            assert!(!text.contains("{{"), "unfilled token in {}", path.display());
        }
    }
}

/// Reads a UTF-8 file relative to `dest`, panicking with its relative path if
/// missing.
pub fn read(dest: &Path, path: &str) -> String {
    std::fs::read_to_string(dest.join(path)).unwrap_or_else(|_| panic!("{path} is missing"))
}
