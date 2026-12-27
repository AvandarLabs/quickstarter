//! Composes the real `game` template and verifies its capabilities and skill
//! selection.

#[path = "support/real_templates.rs"]
mod real_templates;

use quickstarter::catalog::{compatibility, groups};
use quickstarter::skills::manifest;
use real_templates::{assert_no_unfilled_tokens, catalog, compose_project, read, repo_root};

const GAME: &str = "game";
const BLENDER: &str = "blender";
const PIXIJS: &str = "pixijs";
const UI_SOUND_DESIGN: &str = "ui-sound-design";
const STEAM: &str = "steam";

#[test]
fn the_game_project_type_composes_bare_and_without_a_manifest() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("game");
    compose_project(GAME, &[], &dest);

    assert!(dest.join("AGENTS.md").is_file());
    assert!(dest.join("README.md").is_file());
    assert!(dest.join(".gitignore").is_file());
    assert!(dest.join("docs/skills.md").is_file());
    assert!(dest.join("scripts/skills/update-skills.sh").is_file());
    assert!(std::fs::symlink_metadata(dest.join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert!(
        std::fs::symlink_metadata(dest.join(".cursor/rules/agents.mdc"))
            .unwrap()
            .file_type()
            .is_symlink()
    );

    assert!(!dest.join("package.json").exists());
    assert!(!dest.join("Cargo.toml").exists());
    assert!(!dest.join("skills-lock.json").exists());
    assert!(!dest.join(".agents/skills/cli-command-conventions").exists());

    let agents = read(&dest, "AGENTS.md");
    assert!(agents.contains("npx skills list"));
    assert!(agents.contains("npx --yes skills experimental_install"));
    assert!(agents.contains("./scripts/skills/update-skills.sh"));
    assert!(read(&dest, "README.md").contains("# Demo App"));

    assert_no_unfilled_tokens(&dest);
}

#[test]
fn the_game_project_type_composes_with_all_four_capabilities_at_once() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("game");
    compose_project(GAME, &[BLENDER, PIXIJS, UI_SOUND_DESIGN, STEAM], &dest);

    assert!(!dest.join("package.json").exists());
    assert!(!dest.join("Cargo.toml").exists());
    assert!(dest.join("AGENTS.md").is_file());
    assert_no_unfilled_tokens(&dest);
}

#[test]
fn game_capabilities_are_all_optional_and_scoped_only_to_game() {
    let catalog = catalog();
    let game = catalog.project_types.iter().find(|one| one.key == GAME).unwrap();
    let fitting = compatibility::compatible(&catalog.capabilities, game);

    assert!(groups::choice_groups(&fitting).is_empty(), "game has no required choice groups");
    let optional: Vec<&str> =
        groups::optional_capabilities(&fitting).iter().map(|one| one.key.as_str()).collect();
    assert_eq!(optional, vec![BLENDER, PIXIJS, UI_SOUND_DESIGN, STEAM]);

    for project_type in catalog.project_types.iter().filter(|one| one.key != GAME) {
        let keys: Vec<&str> = compatibility::compatible(&catalog.capabilities, project_type)
            .into_iter()
            .map(|one| one.key.as_str())
            .collect();
        for game_capability in [BLENDER, PIXIJS, UI_SOUND_DESIGN, STEAM] {
            assert!(
                !keys.contains(&game_capability),
                "'{game_capability}' leaked onto '{}'",
                project_type.key
            );
        }
    }
}

#[test]
fn game_selects_general_game_skills_and_adds_each_capabilitys_specs() {
    let manifest = manifest::load(&repo_root()).unwrap().expect("the real manifest");

    let base_specs = manifest.specs_for(GAME, &[]).unwrap();
    for expected in [
        "gamedev-skills/awesome-gamedev-agent-skills/skills/disciplines/create-game-assets",
        "gamedev-skills/awesome-gamedev-agent-skills/skills/disciplines/game-feel",
        "mpsuesser/book-skills/games-agency-as-art",
    ] {
        assert!(base_specs.contains(&expected.to_string()), "missing {expected}");
    }
    for unwanted in ["impeccable", "mantine", "playwright", "rust-skills", "pixijs", "blender"] {
        assert!(
            !base_specs.iter().any(|spec| spec.contains(unwanted)),
            "unexpected '{unwanted}' in base game specs: {base_specs:?}"
        );
    }

    let full_specs = manifest
        .specs_for(
            GAME,
            &[
                BLENDER.to_string(),
                PIXIJS.to_string(),
                UI_SOUND_DESIGN.to_string(),
                STEAM.to_string(),
            ],
        )
        .unwrap();
    for expected in [
        "roble3/cc-blender-skill/plugin/skills/blender-modeling",
        "roble3/cc-blender-skill/plugin/skills/blender-rendering",
        "roble3/cc-blender-skill/plugin/skills/orthographic-registration",
        "roble3/cc-blender-skill/plugin/skills/text-to-blender",
        "pixijs/pixijs-skills/skills/pixijs",
        "dannyjpwilliams/ui-sound-design-skill/skills/ui-sound-design",
        "gamedev-skills/awesome-gamedev-agent-skills/skills/workflows/steam-publish",
    ] {
        assert!(full_specs.contains(&expected.to_string()), "missing {expected}");
    }
}

#[test]
fn game_template_bundles_the_local_make_game_v0_skill() {
    let root = repo_root();
    let temporary_root = tempfile::tempdir().unwrap();
    let game_destination = temporary_root.path().join("game");
    compose_project(GAME, &[], &game_destination);

    for file in [
        "SKILL.md",
        "references/deliverables-and-ops.md",
        "references/free-assets.md",
        "references/production-quality.md",
        "scripts/free_assets.py",
        "scripts/test_free_assets.py",
    ] {
        let source_path =
            format!("templates/project-types/game/files/.agents/skills/make-game-v0/{file}");
        let expected = read(&root, &source_path);
        let skill_path = format!(".agents/skills/make-game-v0/{file}");
        assert_eq!(read(&game_destination, &skill_path), expected);
        let claude_path = format!(".claude/skills/make-game-v0/{file}");
        assert_eq!(read(&game_destination, &claude_path), expected);
    }

    assert!(
        std::fs::symlink_metadata(game_destination.join(".claude/skills/make-game-v0"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(read(&game_destination, "AGENTS.md").contains(".agents/skills/make-game-v0/SKILL.md"));

    let gitignore = read(&game_destination, ".gitignore");
    assert!(gitignore.contains("!/.agents/skills/make-game-v0/"));
    assert!(gitignore.contains("!/.claude/skills/make-game-v0"));

    for (project_type, capabilities) in [
        ("typescript:web", &["single-package", "tanstack-router"][..]),
        ("typescript:node", &["single-package"][..]),
        ("rust:cli", &[][..]),
    ] {
        let other_destination = temporary_root.path().join(project_type.replace(':', "-"));
        compose_project(project_type, capabilities, &other_destination);
        assert!(
            !other_destination
                .join(".agents/skills/make-game-v0")
                .exists(),
            "make-game-v0 leaked into {project_type}"
        );
    }
}
