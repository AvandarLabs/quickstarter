//! What to compose: the chosen tags, the names, and the layers they imply.
//!
//! The plan is the one place that knows where a tag's files live and how the
//! token map is stacked, so [`crate::compose::compose`] stays a list of steps.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::catalog::capability::CAPABILITIES_DIR_NAME;
use crate::catalog::project_type::PROJECT_TYPES_DIR_NAME;
use crate::catalog::{Capability, ProjectType};
use crate::compose::tokens::Tokens;

/// Directory inside the template repository that holds every layer.
pub const TEMPLATES_DIR_NAME: &str = "templates";

/// The layer every project type shares.
pub const BASE_DIR_NAME: &str = "base";

/// The directory under `templates/` holding one layer per language.
pub const LANGUAGES_DIR_NAME: &str = "languages";

/// The file a language layer declares its tokens in.
pub const LANGUAGE_FILE_NAME: &str = "language.json";

/// The directory under `templates/` holding the layers several project types
/// of different languages opt into by name.
pub const SHARED_DIR_NAME: &str = "shared";

/// The directory inside a layer whose contents are overlaid at the project
/// root.
pub const FILES_DIR_NAME: &str = "files";

/// The directory inside a project type or capability whose contents are
/// overlaid into the starter package: the root for a single package, the
/// package's own directory in a workspace.
pub const PACKAGE_DIR_NAME: &str = "package";

/// The manifest a JavaScript layer contributes to the merge.
pub const PACKAGE_JSON_FILE_NAME: &str = "package.json";

/// The manifest a Rust layer contributes to the merge.
pub const CARGO_TOML_FILE_NAME: &str = "Cargo.toml";

/// The dependency manifest a project type builds its project from, and so the
/// merge composition runs.
///
/// It is detected from what the project type's layer ships rather than
/// declared, which is what lets a project type opt into a merge simply by
/// putting its language's manifest at the root of its layer. A project type
/// that ships neither composes with no manifest at all, because a language
/// without one must not be handed an empty file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestKind {
    /// `package.json`, deep-merged as JSON by
    /// [`crate::compose::package_json`].
    PackageJson,
    /// `Cargo.toml`, merged as TOML by [`crate::compose::cargo_toml`], which
    /// keeps the comment above every dependency.
    CargoToml,
}

impl ManifestKind {
    /// Every kind there is, in the order a layer is searched for one.
    pub const ALL: [ManifestKind; 2] = [ManifestKind::PackageJson, ManifestKind::CargoToml];

    /// The file a layer ships to take part in this merge. The names live here,
    /// with the rest of the layout, rather than in the merges themselves.
    pub fn file_name(self) -> &'static str {
        match self {
            ManifestKind::PackageJson => PACKAGE_JSON_FILE_NAME,
            ManifestKind::CargoToml => CARGO_TOML_FILE_NAME,
        }
    }
}

/// One directory overlaid into the project, and where inside the project it
/// lands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLayer {
    /// The `files/` or `package/` directory in the template repository.
    pub source: PathBuf,
    /// Where it lands, relative to the project root: empty for the root
    /// itself, the starter package's path for a `package/` layer of a
    /// workspace.
    pub dest: PathBuf,
}

/// One dependency manifest to write: the base with every fragment merged onto
/// it, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestTarget {
    /// The directory the manifest is written to, relative to the project root.
    pub dest: PathBuf,
    /// The manifest every fragment is merged onto.
    pub base: PathBuf,
    /// The fragments, in order. A layer that ships none contributes nothing,
    /// so a path need not exist.
    pub fragments: Vec<PathBuf>,
}

/// The tokens a `language.json` declares.
#[derive(Debug, Default, Deserialize)]
struct LanguageDeclaration {
    #[serde(default)]
    tokens: Tokens,
}

/// Inputs describing what to build and from where.
pub struct ComposePlan<'plan> {
    /// Root of the cloned template repository (the directory containing
    /// `templates/`).
    pub template_root: &'plan Path,
    /// The chosen project type, which supplies a layer and its tokens.
    pub project_type: &'plan ProjectType,
    /// The chosen capabilities, in the order they are overlaid.
    pub capabilities: &'plan [&'plan Capability],
    /// Display name of the project (used in titles and headings).
    pub project_name: &'plan str,
    /// npm-safe package name (used for `package.json` `name`).
    pub package_name: &'plan str,
    /// Tokens the caller computed rather than a tag declaring them, such as
    /// the self-installing skills the new project's own update script drives.
    /// They win over a tag's token of the same name.
    pub extra_tokens: Tokens,
}

impl ComposePlan<'_> {
    /// The `templates/` directory of the cloned repository.
    pub fn templates_dir(&self) -> PathBuf {
        self.template_root.join(TEMPLATES_DIR_NAME)
    }

    /// The base layer's directory.
    pub fn base_dir(&self) -> PathBuf {
        self.templates_dir().join(BASE_DIR_NAME)
    }

    /// The directory of the project type's language layer. It need not exist:
    /// a language whose project types share nothing ships no layer.
    pub fn language_dir(&self) -> PathBuf {
        self.templates_dir()
            .join(LANGUAGES_DIR_NAME)
            .join(&self.project_type.language)
    }

    /// The chosen project type's directory.
    pub fn project_type_dir(&self) -> PathBuf {
        self.templates_dir()
            .join(PROJECT_TYPES_DIR_NAME)
            .join(&self.project_type.slug)
    }

    /// The capability that lays the project out as a workspace, if one was
    /// chosen.
    ///
    /// Errors when two were chosen, or when the project type declares no
    /// `packagesDir` to put its starter package in: either would compose a
    /// project whose files land somewhere nobody decided.
    pub fn workspace(&self) -> Result<Option<&Capability>> {
        let mut chosen = self.capabilities.iter().copied().filter(|one| one.workspace);
        let workspace = chosen.next();
        if let Some(second) = chosen.next() {
            bail!(
                "'{}' and '{}' both lay the project out as a workspace. Choose one.",
                workspace.map(|one| one.key.as_str()).unwrap_or_default(),
                second.key
            );
        }
        if let Some(workspace) = workspace
            && self.project_type.packages_dir.is_none()
        {
            bail!(
                "'{}' lays the project out as a workspace, but the project type '{}' \
                 declares no packagesDir to put its package in.",
                workspace.key,
                self.project_type.key
            );
        }
        Ok(workspace)
    }

    /// Where the starter package lives, relative to the project root: the root
    /// itself for a single package, `<packagesDir>/<package name>` for a
    /// workspace.
    pub fn package_path(&self) -> Result<PathBuf> {
        Ok(match (self.workspace()?, &self.project_type.packages_dir) {
            (Some(_), Some(packages_dir)) => Path::new(packages_dir).join(self.package_name),
            _ => PathBuf::new(),
        })
    }

    /// Every directory to overlay, in order, and where each lands: the base
    /// layer, the language layer, each shared layer, the project type, then
    /// each capability. Later layers win, which is how a capability owns a
    /// whole file its project type also ships.
    ///
    /// A tag's `files/` land at the project root and its `package/` at the
    /// starter package's path, which is the root too unless the project is a
    /// workspace.
    pub fn file_layers(&self) -> Result<Vec<FileLayer>> {
        let package = self.package_path()?;
        let root = |source: PathBuf| FileLayer { source, dest: PathBuf::new() };
        let mut layers = vec![
            root(self.base_dir().join(FILES_DIR_NAME)),
            root(self.language_dir().join(FILES_DIR_NAME)),
        ];
        layers.extend(self.shared_dirs().map(|dir| root(dir.join(FILES_DIR_NAME))));
        let tag_dirs = std::iter::once(self.project_type_dir()).chain(self.capability_dirs());
        for dir in tag_dirs {
            layers.push(root(dir.join(FILES_DIR_NAME)));
            layers.push(FileLayer { source: dir.join(PACKAGE_DIR_NAME), dest: package.clone() });
        }
        Ok(layers)
    }

    /// The manifest the project is built from, or `None` when its language has
    /// none and the project is composed without one. The language layer is
    /// searched first, then the project type's.
    pub fn manifest_kind(&self) -> Option<ManifestKind> {
        [self.language_dir(), self.project_type_dir()]
            .into_iter()
            .find_map(|dir| {
                ManifestKind::ALL
                    .into_iter()
                    .find(|kind| dir.join(kind.file_name()).is_file())
            })
    }

    /// The manifests of `kind` to write.
    ///
    /// A single package gets one: the language layer's manifest (or, with
    /// none, the project type's) with the project type's and every
    /// capability's merged on top. A workspace gets two: the root, which is
    /// the language layer's tooling plus the workspace capability's fragment,
    /// and the starter package, which is the project type's manifest plus
    /// every other capability's.
    pub fn manifest_targets(&self, kind: ManifestKind) -> Result<Vec<ManifestTarget>> {
        let file = kind.file_name();
        let language = self.language_dir().join(file);
        let project_type = self.project_type_dir().join(file);
        let Some(workspace) = self.workspace()? else {
            let fragments = self.capability_dirs().map(|dir| dir.join(file));
            let (base, fragments) = if language.is_file() {
                (language, std::iter::once(project_type).chain(fragments).collect())
            } else {
                (project_type, fragments.collect())
            };
            return Ok(vec![ManifestTarget { dest: PathBuf::new(), base, fragments }]);
        };

        if !language.is_file() || !project_type.is_file() {
            bail!(
                "a workspace needs a {file} in both the '{}' language layer and the '{}' \
                 project type, one for the root and one for the package.",
                self.project_type.language,
                self.project_type.key
            );
        }
        let workspace_dir = self.capability_dir(workspace);
        let package_fragments = self
            .capabilities
            .iter()
            .filter(|one| !one.workspace)
            .map(|one| self.capability_dir(one).join(file))
            .collect();
        Ok(vec![
            ManifestTarget {
                dest: PathBuf::new(),
                base: language,
                fragments: vec![workspace_dir.join(file)],
            },
            ManifestTarget {
                dest: self.package_path()?,
                base: project_type,
                fragments: package_fragments,
            },
        ])
    }

    /// Every manifest a chosen capability ships that a project expecting
    /// `expected` cannot merge, as (capability key, path).
    ///
    /// A `Cargo.toml` fragment on a `package.json` project (or any fragment at
    /// all when the project type ships no manifest) is an authoring mistake
    /// whose only symptom would be a dependency quietly missing from the
    /// generated project, so composition refuses it instead.
    pub fn foreign_manifests(&self, expected: Option<ManifestKind>) -> Vec<(&str, PathBuf)> {
        let mut foreign = Vec::new();
        for (capability, dir) in self.capabilities.iter().zip(self.capability_dirs()) {
            for kind in ManifestKind::ALL {
                let path = dir.join(kind.file_name());
                if Some(kind) != expected && path.is_file() {
                    foreign.push((capability.key.as_str(), path));
                }
            }
        }
        foreign
    }

    /// The token map: the language layer's tokens, then the project type's,
    /// then each capability's (so a later capability wins), then the caller's
    /// extras, then the built-in names and paths, which nothing may override.
    pub fn tokens(&self) -> Result<Tokens> {
        let mut tokens = self.language_tokens()?;
        tokens.extend(self.project_type.tokens.clone());
        for capability in self.capabilities {
            tokens.extend(capability.tokens.clone());
        }
        tokens.extend(self.extra_tokens.clone());
        let package = self.package_path()?;
        tokens.insert("PROJECT_NAME".to_string(), self.project_name.to_string());
        tokens.insert("PACKAGE_NAME".to_string(), self.package_name.to_string());
        tokens.insert("PACKAGE_PATH".to_string(), relative_path(&package));
        tokens.insert("ROOT_FROM_PACKAGE".to_string(), path_back_to_root(&package));
        Ok(tokens)
    }

    /// The tokens the language layer's `language.json` declares, or none when
    /// the language ships no layer.
    fn language_tokens(&self) -> Result<Tokens> {
        let path = self.language_dir().join(LANGUAGE_FILE_NAME);
        if !path.is_file() {
            return Ok(Tokens::new());
        }
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let declaration: LanguageDeclaration = serde_json::from_str(&text)
            .with_context(|| format!("parsing {}", path.display()))?;
        Ok(declaration.tokens)
    }

    /// Each shared layer's directory, in the order the project type names them.
    fn shared_dirs(&self) -> impl Iterator<Item = PathBuf> {
        let shared_root = self.templates_dir().join(SHARED_DIR_NAME);
        self.project_type.shared.iter().map(move |name| shared_root.join(name))
    }

    /// One capability's directory.
    fn capability_dir(&self, capability: &Capability) -> PathBuf {
        self.templates_dir().join(CAPABILITIES_DIR_NAME).join(&capability.slug)
    }

    /// Each chosen capability's directory, in the order they are overlaid.
    fn capability_dirs(&self) -> impl Iterator<Item = PathBuf> {
        self.capabilities.iter().map(|capability| self.capability_dir(capability))
    }
}

/// `path` as a token value: `.` for the root, the path itself otherwise.
fn relative_path(path: &Path) -> String {
    if path.as_os_str().is_empty() {
        ".".to_string()
    } else {
        path.display().to_string()
    }
}

/// The relative path from `path` back to the project root: `.` for the root,
/// one `..` per component otherwise.
fn path_back_to_root(path: &Path) -> String {
    let depth = path.components().count();
    if depth == 0 {
        ".".to_string()
    } else {
        vec![".."; depth].join("/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::test_tags;

    fn tokens_of(pairs: &[(&str, &str)]) -> Tokens {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect()
    }

    fn plan<'plan>(
        project_type: &'plan ProjectType,
        capabilities: &'plan [&'plan Capability],
        extra_tokens: Tokens,
    ) -> ComposePlan<'plan> {
        ComposePlan {
            template_root: Path::new("/template"),
            project_type,
            capabilities,
            project_name: "My App",
            package_name: "my-app",
            extra_tokens,
        }
    }

    fn rendered(layers: &[FileLayer]) -> Vec<(String, String)> {
        layers
            .iter()
            .map(|layer| (layer.source.display().to_string(), layer.dest.display().to_string()))
            .collect()
    }

    #[test]
    fn layers_run_base_language_shared_project_type_then_capabilities_in_order() {
        let mut project_type = test_tags::project_type("typescript:node", "typescript");
        project_type.shared = vec!["cli".to_string()];
        let router = test_tags::capability("tanstack-router");
        let prettier = test_tags::capability("prettier");
        let capabilities = vec![&router, &prettier];

        let layers = plan(&project_type, &capabilities, Tokens::new()).file_layers().unwrap();

        let root = String::new();
        assert_eq!(
            rendered(&layers),
            vec![
                ("/template/templates/base/files".to_string(), root.clone()),
                ("/template/templates/languages/typescript/files".to_string(), root.clone()),
                ("/template/templates/shared/cli/files".to_string(), root.clone()),
                ("/template/templates/project-types/typescript-node/files".to_string(), root.clone()),
                ("/template/templates/project-types/typescript-node/package".to_string(), root.clone()),
                ("/template/templates/capabilities/tanstack-router/files".to_string(), root.clone()),
                ("/template/templates/capabilities/tanstack-router/package".to_string(), root.clone()),
                ("/template/templates/capabilities/prettier/files".to_string(), root.clone()),
                ("/template/templates/capabilities/prettier/package".to_string(), root),
            ]
        );
    }

    fn workspace_capability() -> Capability {
        let mut monorepo = test_tags::capability("monorepo");
        monorepo.workspace = true;
        monorepo
    }

    fn workspace_project_type() -> ProjectType {
        let mut project_type = test_tags::project_type("typescript:node", "typescript");
        project_type.packages_dir = Some("packages".to_string());
        project_type
    }

    #[test]
    fn a_workspace_moves_every_package_layer_into_the_package_and_leaves_files_at_the_root() {
        let project_type = workspace_project_type();
        let monorepo = workspace_capability();
        let capabilities = vec![&monorepo];

        let layers = plan(&project_type, &capabilities, Tokens::new()).file_layers().unwrap();

        for layer in &layers {
            let expected = if layer.source.ends_with(PACKAGE_DIR_NAME) {
                PathBuf::from("packages/my-app")
            } else {
                PathBuf::new()
            };
            assert_eq!(layer.dest, expected, "{layer:?}");
        }
    }

    #[test]
    fn a_workspace_on_a_project_type_with_no_packages_dir_is_refused() {
        let project_type = test_tags::project_type("rust:cli", "rust");
        let monorepo = workspace_capability();
        let capabilities = vec![&monorepo];

        let error = plan(&project_type, &capabilities, Tokens::new())
            .file_layers()
            .unwrap_err()
            .to_string();

        assert!(error.contains("packagesDir"), "{error}");
    }

    #[test]
    fn two_workspace_capabilities_are_refused() {
        let project_type = workspace_project_type();
        let first = workspace_capability();
        let mut second = workspace_capability();
        second.key = "nx".to_string();
        let capabilities = vec![&first, &second];

        let error = plan(&project_type, &capabilities, Tokens::new())
            .package_path()
            .unwrap_err()
            .to_string();

        assert!(error.contains("monorepo") && error.contains("nx"), "{error}");
    }

    #[test]
    fn the_package_paths_are_tokens() {
        let project_type = workspace_project_type();
        let monorepo = workspace_capability();
        let workspace = vec![&monorepo];

        let single = plan(&project_type, &[], Tokens::new()).tokens().unwrap();
        let nested = plan(&project_type, &workspace, Tokens::new()).tokens().unwrap();

        assert_eq!(single.get("PACKAGE_PATH").unwrap(), ".");
        assert_eq!(single.get("ROOT_FROM_PACKAGE").unwrap(), ".");
        assert_eq!(nested.get("PACKAGE_PATH").unwrap(), "packages/my-app");
        assert_eq!(nested.get("ROOT_FROM_PACKAGE").unwrap(), "../..");
    }

    /// A template repository on disk, because which merge runs is read from
    /// what a layer actually ships.
    struct Layers {
        temp: tempfile::TempDir,
    }

    impl Layers {
        fn new() -> Layers {
            Layers { temp: tempfile::tempdir().unwrap() }
        }

        /// Puts `file` at the root of a layer's directory.
        fn ship(&self, dir: &str, slug: &str, file: &str) -> &Layers {
            let layer = self.temp.path().join("templates").join(dir).join(slug);
            std::fs::create_dir_all(&layer).unwrap();
            std::fs::write(layer.join(file), "").unwrap();
            self
        }
    }

    fn rooted_plan<'plan>(
        root: &'plan Path,
        project_type: &'plan ProjectType,
        capabilities: &'plan [&'plan Capability],
    ) -> ComposePlan<'plan> {
        ComposePlan {
            template_root: root,
            project_type,
            capabilities,
            project_name: "My App",
            package_name: "my-app",
            extra_tokens: Tokens::new(),
        }
    }

    #[test]
    fn a_project_type_shipping_a_package_json_merges_json() {
        let layers = Layers::new();
        layers.ship("project-types", "typescript-web", "package.json");
        let project_type = test_tags::project_type("typescript:web", "typescript");

        let plan = rooted_plan(layers.temp.path(), &project_type, &[]);

        assert_eq!(plan.manifest_kind(), Some(ManifestKind::PackageJson));
    }

    #[test]
    fn a_language_layer_shipping_a_package_json_merges_json() {
        let layers = Layers::new();
        layers.ship("languages", "typescript", "package.json");
        let project_type = test_tags::project_type("typescript:node", "typescript");

        let plan = rooted_plan(layers.temp.path(), &project_type, &[]);

        assert_eq!(plan.manifest_kind(), Some(ManifestKind::PackageJson));
    }

    #[test]
    fn a_project_type_shipping_a_cargo_toml_merges_toml() {
        let layers = Layers::new();
        layers.ship("project-types", "rust-cli", "Cargo.toml");
        let project_type = test_tags::project_type("rust:cli", "rust");

        let plan = rooted_plan(layers.temp.path(), &project_type, &[]);

        assert_eq!(plan.manifest_kind(), Some(ManifestKind::CargoToml));
    }

    #[test]
    fn a_project_type_shipping_neither_merges_nothing() {
        let layers = Layers::new();
        layers.ship("project-types", "rust-cli", "project-type.json");
        let project_type = test_tags::project_type("rust:cli", "rust");

        let plan = rooted_plan(layers.temp.path(), &project_type, &[]);

        assert_eq!(plan.manifest_kind(), None);
    }

    fn file_names(paths: &[PathBuf]) -> Vec<String> {
        paths
            .iter()
            .map(|path| {
                let layer = path.parent().unwrap().file_name().unwrap().to_string_lossy();
                format!("{layer}/{}", path.file_name().unwrap().to_string_lossy())
            })
            .collect()
    }

    #[test]
    fn without_a_language_manifest_the_project_type_is_the_base() {
        let layers = Layers::new();
        layers.ship("project-types", "rust-cli", "Cargo.toml");
        let project_type = test_tags::project_type("rust:cli", "rust");
        let tui = test_tags::capability("rust-tui");
        let capabilities = vec![&tui];

        let targets = rooted_plan(layers.temp.path(), &project_type, &capabilities)
            .manifest_targets(ManifestKind::CargoToml)
            .unwrap();

        assert_eq!(targets.len(), 1);
        assert!(targets[0].base.ends_with("project-types/rust-cli/Cargo.toml"));
        assert_eq!(file_names(&targets[0].fragments), vec!["rust-tui/Cargo.toml"]);
    }

    #[test]
    fn a_single_package_merges_the_project_type_and_capabilities_onto_the_language() {
        let layers = Layers::new();
        layers.ship("languages", "typescript", "package.json");
        layers.ship("project-types", "typescript-web", "package.json");
        let project_type = test_tags::project_type("typescript:web", "typescript");
        let router = test_tags::capability("tanstack-router");
        let capabilities = vec![&router];

        let targets = rooted_plan(layers.temp.path(), &project_type, &capabilities)
            .manifest_targets(ManifestKind::PackageJson)
            .unwrap();

        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].dest, PathBuf::new());
        assert!(targets[0].base.ends_with("languages/typescript/package.json"));
        assert_eq!(
            file_names(&targets[0].fragments),
            vec!["typescript-web/package.json", "tanstack-router/package.json"]
        );
    }

    #[test]
    fn a_workspace_writes_a_root_manifest_and_a_package_manifest() {
        let layers = Layers::new();
        layers.ship("languages", "typescript", "package.json");
        layers.ship("project-types", "typescript-node", "package.json");
        let project_type = workspace_project_type();
        let monorepo = workspace_capability();
        let prettier = test_tags::capability("prettier");
        let capabilities = vec![&monorepo, &prettier];

        let targets = rooted_plan(layers.temp.path(), &project_type, &capabilities)
            .manifest_targets(ManifestKind::PackageJson)
            .unwrap();

        assert_eq!(targets.len(), 2);
        assert_eq!(targets[0].dest, PathBuf::new());
        assert!(targets[0].base.ends_with("languages/typescript/package.json"));
        assert_eq!(file_names(&targets[0].fragments), vec!["monorepo/package.json"]);
        assert_eq!(targets[1].dest, PathBuf::from("packages/my-app"));
        assert!(targets[1].base.ends_with("project-types/typescript-node/package.json"));
        assert_eq!(file_names(&targets[1].fragments), vec!["prettier/package.json"]);
    }

    #[test]
    fn a_workspace_without_a_language_manifest_is_refused() {
        let layers = Layers::new();
        layers.ship("project-types", "typescript-node", "package.json");
        let project_type = workspace_project_type();
        let monorepo = workspace_capability();
        let capabilities = vec![&monorepo];

        let error = rooted_plan(layers.temp.path(), &project_type, &capabilities)
            .manifest_targets(ManifestKind::PackageJson)
            .unwrap_err()
            .to_string();

        assert!(error.contains("language layer"), "{error}");
    }

    #[test]
    fn the_project_types_tokens_win_over_the_languages() {
        let layers = Layers::new();
        let dir = layers.temp.path().join("templates/languages/typescript");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("language.json"),
            r#"{ "tokens": { "SKILLS_LIST_COMMAND": "pnpm skills", "STACK_LINE": "TypeScript" } }"#,
        )
        .unwrap();
        let mut project_type = test_tags::project_type("typescript:node", "typescript");
        project_type.tokens = tokens_of(&[("STACK_LINE", "Node")]);

        let tokens = rooted_plan(layers.temp.path(), &project_type, &[]).tokens().unwrap();

        assert_eq!(tokens.get("SKILLS_LIST_COMMAND").unwrap(), "pnpm skills");
        assert_eq!(tokens.get("STACK_LINE").unwrap(), "Node");
    }

    #[test]
    fn a_capability_fragment_of_another_kind_is_reported_as_foreign() {
        let layers = Layers::new();
        layers.ship("project-types", "rust-cli", "Cargo.toml");
        layers.ship("capabilities", "prettier", "package.json");
        let project_type = test_tags::project_type("rust:cli", "rust");
        let prettier = test_tags::capability("prettier");
        let capabilities = vec![&prettier];

        let plan = rooted_plan(layers.temp.path(), &project_type, &capabilities);
        let foreign = plan.foreign_manifests(Some(ManifestKind::CargoToml));

        assert_eq!(foreign.len(), 1, "{foreign:?}");
        assert_eq!(foreign[0].0, "prettier");
        assert!(foreign[0].1.ends_with("prettier/package.json"), "{foreign:?}");
    }

    #[test]
    fn a_capability_fragment_of_the_projects_own_kind_is_not_foreign() {
        let layers = Layers::new();
        layers.ship("project-types", "rust-cli", "Cargo.toml");
        layers.ship("capabilities", "rust-tui", "Cargo.toml");
        let project_type = test_tags::project_type("rust:cli", "rust");
        let tui = test_tags::capability("rust-tui");
        let capabilities = vec![&tui];

        let plan = rooted_plan(layers.temp.path(), &project_type, &capabilities);

        assert!(plan.foreign_manifests(Some(ManifestKind::CargoToml)).is_empty());
    }

    #[test]
    fn every_fragment_is_foreign_to_a_project_type_with_no_manifest_at_all() {
        let layers = Layers::new();
        layers.ship("project-types", "rust-cli", "project-type.json");
        layers.ship("capabilities", "rust-tui", "Cargo.toml");
        let project_type = test_tags::project_type("rust:cli", "rust");
        let tui = test_tags::capability("rust-tui");
        let capabilities = vec![&tui];

        let plan = rooted_plan(layers.temp.path(), &project_type, &capabilities);

        assert_eq!(plan.foreign_manifests(None).len(), 1);
    }

    #[test]
    fn a_capability_token_wins_over_the_project_types() {
        let mut project_type = test_tags::project_type("typescript:web", "typescript");
        project_type.tokens = tokens_of(&[("STACK_LINE", "Vite"), ("KEEP", "kept")]);
        let mut router = test_tags::capability("tanstack-router");
        router.tokens = tokens_of(&[("STACK_LINE", "TanStack Router")]);
        let capabilities = vec![&router];

        let tokens = plan(&project_type, &capabilities, Tokens::new()).tokens().unwrap();

        assert_eq!(tokens.get("STACK_LINE").unwrap(), "TanStack Router");
        assert_eq!(tokens.get("KEEP").unwrap(), "kept");
    }

    #[test]
    fn a_later_capability_token_wins_over_an_earlier_one() {
        let project_type = test_tags::project_type("typescript:web", "typescript");
        let mut first = test_tags::capability("first");
        first.tokens = tokens_of(&[("DEV_URL", "first")]);
        let mut second = test_tags::capability("second");
        second.tokens = tokens_of(&[("DEV_URL", "second")]);
        let capabilities = vec![&first, &second];

        let tokens = plan(&project_type, &capabilities, Tokens::new()).tokens().unwrap();

        assert_eq!(tokens.get("DEV_URL").unwrap(), "second");
    }

    #[test]
    fn the_callers_tokens_win_over_every_tag_and_the_names_win_over_everything() {
        let mut project_type = test_tags::project_type("typescript:web", "typescript");
        project_type.tokens =
            tokens_of(&[("SELF_INSTALLING_SKILLS", "wrong"), ("PROJECT_NAME", "wrong")]);
        let capabilities: Vec<&Capability> = Vec::new();
        let extra = tokens_of(&[("SELF_INSTALLING_SKILLS", "impeccable"), ("PROJECT_NAME", "no")]);

        let tokens = plan(&project_type, &capabilities, extra).tokens().unwrap();

        assert_eq!(tokens.get("SELF_INSTALLING_SKILLS").unwrap(), "impeccable");
        assert_eq!(tokens.get("PROJECT_NAME").unwrap(), "My App");
        assert_eq!(tokens.get("PACKAGE_NAME").unwrap(), "my-app");
    }
}
