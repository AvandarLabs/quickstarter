//! Composes the real, authored templates (not fixtures) to guard against
//! authoring mistakes such as an unfilled `{{TOKEN}}` or a misfiled layer.
//! `template_root` is the repository root, one level above this crate.

use std::path::{Path, PathBuf};

use quickstarter::catalog::{self, Catalog, Selection, compatibility, groups};
use quickstarter::compose::{self, ComposePlan};
use quickstarter::skills::commands;
use quickstarter::skills::install;
use quickstarter::skills::manifest;

/// The project type of the web app.
const WEB: &str = "typescript:web";

/// The project type of the Node command-line tool.
const NODE: &str = "typescript:node";

/// The project type of the command-line tool.
const RUST: &str = "rust:cli";

/// The two capabilities a web app chooses between.
const ROUTER: &str = "tanstack-router";
const START: &str = "tanstack-start";

/// The two layouts a TypeScript project chooses between.
const SINGLE: &str = "single-package";
const MONOREPO: &str = "monorepo";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn catalog() -> Catalog {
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
fn compose_project(project_type_key: &str, capability_keys: &[&str], dest: &Path) {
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

/// The composed `package.json` of a project.
fn manifest_of(dest: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(dest.join("package.json")).unwrap()).unwrap()
}

/// Fails if any composed text file still contains an unfilled `{{TOKEN}}`.
fn assert_no_unfilled_tokens(dir: &Path) {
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

#[test]
fn the_router_capability_composes_cleanly() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("app");
    compose_project(WEB, &[SINGLE, ROUTER], &dest);

    assert!(dest.join("index.html").is_file());
    assert!(dest.join("src/main.tsx").is_file());
    assert!(dest.join("src/routes/__root.tsx").is_file());

    let manifest = manifest_of(&dest);
    assert_eq!(manifest["name"], "demo-app");
    assert!(manifest["dependencies"]["@tanstack/react-router"].is_string());
    assert!(manifest["devDependencies"]["@tanstack/router-plugin"].is_string());
    assert!(manifest["dependencies"]["@mantine/core"].is_string());

    // Shared symlink survives and the title token was filled in.
    assert!(std::fs::symlink_metadata(dest.join("CLAUDE.md")).unwrap().file_type().is_symlink());
    let html = std::fs::read_to_string(dest.join("index.html")).unwrap();
    assert!(html.contains("<title>Demo App</title>"));

    assert_no_unfilled_tokens(&dest);
}

#[test]
fn the_start_capability_composes_cleanly() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("app");
    compose_project(WEB, &[SINGLE, START], &dest);

    // Start has no index.html or main.tsx; it defines its document in __root.
    assert!(!dest.join("index.html").exists());
    assert!(!dest.join("src/main.tsx").exists());
    assert!(dest.join("src/router.tsx").is_file());
    assert!(dest.join("src/routes/__root.tsx").is_file());

    let manifest = manifest_of(&dest);
    assert!(manifest["dependencies"]["@tanstack/react-start"].is_string());
    assert_eq!(manifest["scripts"]["start"], "node .output/server/index.mjs");

    let vite = std::fs::read_to_string(dest.join("vite.config.ts")).unwrap();
    assert!(vite.contains("tanstackStart"));

    assert_no_unfilled_tokens(&dest);
}

#[test]
fn the_rust_project_type_composes_cleanly_and_without_a_package_json() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("app");
    compose_project(RUST, &[], &dest);

    assert!(dest.join("Cargo.toml").is_file());
    assert!(dest.join("src/main.rs").is_file());

    // cargo is the build system here, so no npm manifest may appear, empty or
    // otherwise, and nothing from the web project type may leak in.
    assert!(!dest.join("package.json").exists());
    assert!(!dest.join("vite.config.ts").exists());
    assert!(!dest.join("tsconfig.json").exists());

    // The shared base layer still arrives, tokens filled in from this project
    // type rather than from a web one.
    assert!(dest.join("AGENTS.md").is_file());
    assert!(dest.join("README.md").is_file());
    let manifest = std::fs::read_to_string(dest.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"demo-app\""), "{manifest}");

    assert_no_unfilled_tokens(&dest);
}

/// `capability` plus the first member of every required choice it leaves
/// unmade, which is the smallest selection a run would accept.
fn completed_selection<'catalog>(
    catalog: &'catalog Catalog,
    project_type: &catalog::ProjectType,
    capability: &'catalog catalog::Capability,
) -> Vec<&'catalog str> {
    let fitting = compatibility::compatible(&catalog.capabilities, project_type);
    let mut chosen = vec![capability];
    for group in groups::choice_groups(&fitting) {
        if !group.is_covered_by(&chosen) {
            chosen.push(group.members[0]);
        }
    }
    chosen.iter().map(|one| one.key.as_str()).collect()
}

#[test]
fn every_capability_composes_cleanly_with_every_project_type_it_fits() {
    // The tests above name one combination each. This one is data-driven, so a
    // capability added to `templates/` is composed here the day it lands: its
    // manifest fragment has to be the kind its project type merges, and every
    // token it leaves behind has to have a value. Every other required choice
    // is made with its first member, as a run would insist on.
    let catalog = catalog();
    for project_type in &catalog.project_types {
        for capability in compatibility::compatible(&catalog.capabilities, project_type) {
            let temp = tempfile::tempdir().unwrap();
            let dest = temp.path().join("app");
            let keys = completed_selection(&catalog, project_type, capability);

            compose_project(&project_type.key, &keys, &dest);

            assert_no_unfilled_tokens(&dest);
        }
    }
}

/// The composed `package.json` in `dir`, relative to the project.
fn manifest_in(dest: &Path, dir: &str) -> serde_json::Value {
    manifest_of(&dest.join(dir))
}

fn read(dest: &Path, path: &str) -> String {
    std::fs::read_to_string(dest.join(path)).unwrap_or_else(|_| panic!("{path} is missing"))
}

#[test]
fn a_single_package_node_cli_composes_at_the_root() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("app");
    compose_project(NODE, &[SINGLE], &dest);

    assert!(dest.join("src/main.ts").is_file());
    assert!(dest.join("src/greet/greet.test.ts").is_file());
    assert!(dest.join("scripts/skills/SkillsCli.ts").is_file());
    assert!(!dest.join("pnpm-workspace.yaml").exists());

    // One manifest: the language's tooling with the CLI's package merged on.
    let manifest = manifest_of(&dest);
    assert_eq!(manifest["name"], "demo-app");
    assert_eq!(manifest["bin"]["demo-app"], "dist/main.js");
    assert_eq!(manifest["scripts"]["lint"], "oxlint .");
    assert_eq!(manifest["scripts"]["dev"], "tsx src/main.ts");
    assert!(manifest["dependencies"]["@avandar/acclimate"].is_string());

    assert!(read(&dest, "tsconfig.json").contains(r#""extends": "./tsconfig.base.json""#));
    for rule in ["typescript", "typescript-backend", "node", "cli-ux", "cli-typescript"] {
        assert!(dest.join(format!("docs/rules/{rule}.md")).is_file(), "{rule}.md is missing");
        assert!(read(&dest, "AGENTS.md").contains(&format!("docs/rules/{rule}.md")), "{rule}");
    }
    assert!(!dest.join("docs/rules/react.md").exists());
    assert!(!dest.join("docs/rules/monorepo.md").exists());

    assert_no_unfilled_tokens(&dest);
}

#[test]
fn a_monorepo_node_cli_keeps_tooling_at_the_root_and_the_cli_in_packages() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("app");
    compose_project(NODE, &[MONOREPO], &dest);

    assert!(dest.join("pnpm-workspace.yaml").is_file());
    assert!(dest.join("scripts/skills/SkillsCli.ts").is_file());
    assert!(dest.join("tsconfig.base.json").is_file());
    assert!(dest.join("packages/demo-app/src/main.ts").is_file());
    assert!(!dest.join("src").exists(), "no source at a workspace root");

    let root = manifest_of(&dest);
    assert_eq!(root["name"], "demo-app-monorepo");
    assert_eq!(root["scripts"]["build"], "pnpm -r build");
    assert_eq!(root["scripts"]["dev"], "pnpm --filter demo-app dev");
    assert!(root["devDependencies"]["typescript"].is_string());
    assert!(root.get("bin").is_none());

    let package = manifest_in(&dest, "packages/demo-app");
    assert_eq!(package["name"], "demo-app");
    assert_eq!(package["bin"]["demo-app"], "dist/main.js");
    assert!(package["scripts"].get("lint").is_none(), "tooling stays at the root");

    let tsconfig = read(&dest, "packages/demo-app/tsconfig.json");
    assert!(tsconfig.contains(r#""extends": "../../tsconfig.base.json""#), "{tsconfig}");
    assert!(read(&dest, "AGENTS.md").contains("docs/rules/monorepo.md"));
    assert!(read(&dest, "docs/rules/monorepo.md").contains("`packages/demo-app`"));

    assert_no_unfilled_tokens(&dest);
}

#[test]
fn a_monorepo_web_app_goes_under_apps() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("app");
    compose_project(WEB, &[MONOREPO, ROUTER], &dest);

    assert!(dest.join("apps/demo-app/src/routes/__root.tsx").is_file());
    assert!(dest.join("apps/demo-app/vite.config.ts").is_file());
    assert!(dest.join("apps/demo-app/index.html").is_file());
    assert!(dest.join(".oxlintrc.json").is_file());
    assert!(dest.join("docs/rules/react.md").is_file());

    let package = manifest_in(&dest, "apps/demo-app");
    assert!(package["dependencies"]["@tanstack/react-router"].is_string());
    assert!(manifest_of(&dest)["dependencies"].is_null(), "the root has no runtime deps");

    assert_no_unfilled_tokens(&dest);
}

#[test]
fn cli_templates_bundle_the_local_cli_skill() {
    let root = repo_root();
    for (project_type, capabilities) in [
        (RUST, &[][..]),
        (RUST, &["rust-tui"][..]),
        (NODE, &[SINGLE][..]),
        (NODE, &[MONOREPO][..]),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("app");
        compose_project(project_type, capabilities, &dest);

        for file in [
            "SKILL.md",
            "references/listings.md",
            "references/terminal-ui.md",
        ] {
            let skill_path = format!(".agents/skills/cli-command-conventions/{file}");
            let expected = read(&root, &skill_path);
            assert_eq!(read(&dest, &skill_path), expected, "{project_type}");
            let claude_path = format!(".claude/skills/cli-command-conventions/{file}");
            assert_eq!(read(&dest, &claude_path), expected, "{project_type}");
        }
        assert!(
            read(&dest, "AGENTS.md").contains(".agents/skills/cli-command-conventions/SKILL.md")
        );
        assert!(!dest.join("skills-lock.json").exists());
    }
}

#[test]
fn web_composition_writes_no_cli_skill_or_downloaded_skills() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("app");
    compose_project(WEB, &[SINGLE, ROUTER], &dest);

    // Web projects have no bundled skills. The scaffolder installs their
    // downloaded skills and writes the lock after composition.
    assert!(!dest.join("skills-lock.json").exists());
    assert!(!dest.join(".agents").exists());
    assert!(!dest.join(".claude/skills").exists());
}

#[test]
fn every_project_type_selects_the_global_skills() {
    let root = repo_root();
    let manifest = manifest::load(&root).unwrap().expect("the real manifest");

    for project_type in &catalog().project_types {
        let specs = manifest.specs_for(&project_type.key, &[]).unwrap();
        for spec in manifest.global_specs() {
            assert!(specs.contains(spec), "{}: missing global skill {spec}", project_type.key);
        }
    }
}

#[test]
fn a_typescript_project_gets_the_typescript_skills_and_no_rust_one() {
    let root = repo_root();
    let manifest = manifest::load(&root).unwrap().expect("the real manifest");

    let specs = manifest.specs_for(WEB, &[ROUTER.to_string()]).unwrap();

    assert!(
        specs.iter().any(|spec| spec.ends_with("typescript-magician")),
        "no TypeScript skill selected: {specs:?}"
    );
    // Rust skills belong to a Rust project, never to a web one.
    for spec in &specs {
        assert!(
            !spec.starts_with("actionbook/") && !spec.starts_with("leonardomso/"),
            "rust skill leaked into a web project: {spec}"
        );
    }
}

#[test]
fn a_rust_project_gets_the_rust_skills_and_no_web_one() {
    let root = repo_root();
    let manifest = manifest::load(&root).unwrap().expect("the real manifest");

    let specs = manifest.specs_for(RUST, &[]).unwrap();

    assert!(
        specs.iter().any(|spec| spec.contains("rust")),
        "no Rust skill selected: {specs:?}"
    );
    for spec in &specs {
        assert!(!spec.contains("mantine"), "a Mantine skill reached a CLI project: {spec}");
        assert!(!spec.contains("playwright"), "a browser skill reached a CLI project: {spec}");
    }
}

#[test]
fn the_web_project_type_gets_the_skills_tooling() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("app");
    compose_project(WEB, &[SINGLE, ROUTER], &dest);

    assert!(dest.join("scripts/skills/SkillsCli.ts").is_file());
    assert!(dest.join("vitest.config.ts").is_file());

    let manifest = manifest_of(&dest);
    let scripts = &manifest["scripts"];

    // The scaffolder installs the skills once, at creation. Restoring them in
    // a later clone is the project's own job, so the wiring that does it has
    // to survive composition.
    assert_eq!(scripts["skills"], "tsx scripts/skills/SkillsCli.ts");
    assert_eq!(scripts["skills:install"], "tsx scripts/skills/SkillsCli.ts install");
    assert_eq!(scripts["skills:update"], "./scripts/skills/update-skills.sh");

    // `postinstall` must install, never update: `pnpm install` does not
    // upgrade an installed package and must not upgrade an installed skill.
    let postinstall = scripts["postinstall"].as_str().unwrap();
    assert!(postinstall.contains("install"), "{postinstall}");
    assert!(!postinstall.contains("update"), "{postinstall}");
    assert_eq!(scripts["test"], "vitest run");
    assert!(manifest["devDependencies"]["@avandar/acclimate"].is_string());
    assert!(manifest["devDependencies"]["tsx"].is_string());
    assert!(manifest["devDependencies"]["vitest"].is_string());

    // The restored directories must not be committed by the generated repo.
    let gitignore = std::fs::read_to_string(dest.join(".gitignore")).unwrap();
    assert!(gitignore.contains(".agents/"));
    assert!(gitignore.contains(".claude/skills/"));

    // `npx skills` writes the lock into the new project as it installs, and it
    // is tracked, so it must not be ignored.
    // Comments mentioning it do not count.
    let is_lock_ignored = gitignore
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .any(|line| line.contains("skills-lock.json"));
    assert!(!is_lock_ignored, "skills-lock.json must stay tracked");
}

#[test]
fn every_project_type_can_update_all_of_its_skills_with_one_script() {
    for (project_type, capabilities) in
        [(WEB, vec![SINGLE, ROUTER]), (NODE, vec![SINGLE]), (NODE, vec![MONOREPO]), (RUST, vec![])]
    {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("app");
        compose_project(project_type, &capabilities, &dest);

        let script_path = dest.join("scripts/skills/update-skills.sh");
        assert!(script_path.is_file(), "{project_type}: the update script must reach the project");

        // The script is run directly, so composition has to preserve its mode.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&script_path).unwrap().permissions().mode();
            assert!(mode & 0o111 != 0, "{project_type}: update-skills.sh is not executable");
        }

        // The scaffolder tells the project which of its skills install
        // themselves, so the script drives their own CLI and `npx skills` does
        // the rest.
        let script = std::fs::read_to_string(&script_path).unwrap();
        // Only a web project gets impeccable, the one self-installing skill.
        let expected = if project_type == WEB { "impeccable" } else { "" };
        assert!(
            script.contains(&format!(r#"SELF_INSTALLING_SKILLS="{expected}""#)),
            "{project_type}: the self-installing skills were not substituted: {script}"
        );
        assert!(script.contains("npx --yes skills update"), "{project_type}: {script}");
    }
}

#[test]
fn every_web_capability_builds_before_it_type_checks() {
    for capability in [ROUTER, START] {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("app");
        compose_project(WEB, &[SINGLE, capability], &dest);

        let manifest = manifest_of(&dest);
        let build = manifest["scripts"]["build"].as_str().unwrap();

        // Both capabilities generate `src/routeTree.gen.ts` from their Vite
        // plugin, and every entry point imports it. Running `tsc` first means a
        // freshly scaffolded project cannot type-check or build at all.
        let vite_position = build.find("vite build").expect("build must run vite");
        let tsc_position = build.find("tsc").expect("build must run tsc");
        assert!(
            vite_position < tsc_position,
            "{capability}: vite build must precede tsc: {build}"
        );

        // `check` builds before it type-checks for the same reason.
        let check = manifest["scripts"]["check"].as_str().unwrap();
        let build_position = check.find("pnpm build").expect("check must build");
        if let Some(type_check_position) = check.find("pnpm type-check") {
            assert!(build_position < type_check_position, "{capability}: {check}");
        }
    }
}

#[test]
fn every_typescript_project_type_asks_which_layout() {
    let catalog = catalog();
    for project_type in catalog.project_types.iter().filter(|one| one.language == "typescript") {
        let fitting = compatibility::compatible(&catalog.capabilities, project_type);
        let questions: Vec<String> =
            groups::choice_groups(&fitting).iter().map(groups::ChoiceGroup::question).collect();
        assert!(
            questions.iter().any(|question| question == "Which layout?"),
            "{}: {questions:?}",
            project_type.key
        );
    }
}
