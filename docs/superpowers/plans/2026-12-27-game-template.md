# Game Template Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a stack-agnostic `game` project type and four optional game capabilities (`blender`, `pixijs`, `ui-sound-design`, `steam`) pre-configured with curated video game agent skills, integration tests, and updated documentation.

**Architecture:** Quickstarter discovers project types and capabilities from JSON declarations under `templates/`, composes manifest-free project types without generating `package.json` or `Cargo.toml`, and selects skills from `skills-manifest.json`. Because all runtime behavior is data-driven, this change adds template declarations, manifest entries, real-template integration tests, and docs with zero Rust production code changes.

**Tech Stack:** Rust (`cargo test`, `cargo clippy`), JSON template declarations, `skills-manifest.json`, Markdown docs.

## Global Constraints

- Design spec: `docs/superpowers/specs/2026-12-27-game-template-design.md`.
- No Rust production CLI changes (`cli/src/` untouched).
- No starter source code, build manifest (`package.json` or `Cargo.toml`), language layer, or `justfile` under `templates/project-types/game/`.
- Existing project types (`typescript:web`, `typescript:node`, `rust:cli`) and their capabilities/prompts remain unchanged.
- All four new capabilities declare `"projectTypes": ["game"]` and `"conflictsWith": []`.
- No em dashes (`U+2014`) in comments, docs, or output; use periods, colons, or hyphens.
- Keep functions short (`<= 45` lines) and test suites modular; `cargo test` and `cargo clippy --all-targets -- -D warnings` must pass.

---

### Task 1: Add the `game` project type, four capabilities, skills manifest entries, and integration tests

**Files:**
- Create: `cli/tests/support/real_templates.rs`
- Modify: `cli/tests/real_templates_test.rs:1-106,210-220,455-465`
- Create: `cli/tests/game_template_test.rs`
- Create: `templates/project-types/game/project-type.json`
- Create: `templates/capabilities/blender/capability.json`
- Create: `templates/capabilities/pixijs/capability.json`
- Create: `templates/capabilities/ui-sound-design/capability.json`
- Create: `templates/capabilities/steam/capability.json`
- Modify: `skills-manifest.json:60-91`

**Interfaces:**
- Consumes: `quickstarter::catalog::{self, Catalog, Selection}`, `quickstarter::compose::{self, ComposePlan}`, `quickstarter::skills::{commands, install, manifest}`.
- Produces:
  - `cli/tests/support/real_templates.rs`: `pub fn repo_root() -> PathBuf`, `pub fn catalog() -> Catalog`, `pub fn compose_project(project_type_key: &str, capability_keys: &[&str], dest: &Path)`, `pub fn assert_no_unfilled_tokens(dir: &Path)`, `pub fn read(dest: &Path, path: &str) -> String`.
  - Template catalog tags: project type `"game"` and capabilities `"blender"`, `"pixijs"`, `"ui-sound-design"`, `"steam"`.
  - `skills-manifest.json` entries for `"game"` and those four capabilities.

- [ ] **Step 1: Extract shared real-template test helpers into `cli/tests/support/real_templates.rs`**

Create `cli/tests/support/real_templates.rs`:

```rust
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
```

Update `cli/tests/real_templates_test.rs` to import `#[path = "support/real_templates.rs"] mod real_templates;` and replace its duplicated `repo_root`, `catalog`, `selection`, `compose_project`, `assert_no_unfilled_tokens`, and `read` definitions with `use real_templates::{assert_no_unfilled_tokens, catalog, compose_project, read, repo_root};`.

- [ ] **Step 2: Verify existing real-template tests still pass after helper extraction**

Run: `cargo test --manifest-path cli/Cargo.toml --test real_templates_test`
Expected: PASS (all existing tests green).

- [ ] **Step 3: Write the failing tests for the `game` template and its capabilities**

Create `cli/tests/game_template_test.rs`:

```rust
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
    assert!(!dest.join(".agents").exists());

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
        for game_cap in [BLENDER, PIXIJS, UI_SOUND_DESIGN, STEAM] {
            assert!(
                !keys.contains(&game_cap),
                "'{game_cap}' leaked onto '{}'",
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
```

Also add `const GAME: &str = "game";` and `(GAME, vec![])` to `every_project_type_can_update_all_of_its_skills_with_one_script` in `cli/tests/real_templates_test.rs`.

- [ ] **Step 4: Run the new test suite to confirm it fails (Red)**

Run: `cargo test --manifest-path cli/Cargo.toml --test game_template_test`
Expected: FAIL (`the templates declare no 'game' project type`, `no project type called 'game'`).

- [ ] **Step 5: Create `templates/project-types/game/project-type.json`**

```json
{
  "key": "game",
  "name": "Game",
  "description": "An empty, stack-agnostic video game repository pre-filled with game development agent skills.",
  "language": "language-agnostic",
  "order": 4,
  "tokens": {
    "STACK_SUMMARY": "- This repository starts as a language- and engine-agnostic video game project\n  template, pre-loaded with agent skills for game development.\n- No language, runtime, engine, or build manifest is pre-selected. Update this\n  section once you choose your stack.",
    "STACK_DESCRIPTION": "A video game project scaffolded with game development agent skills. Choose your\nengine, language, and tooling as you build, and document them here and in\n`AGENTS.md`.",
    "PROJECT_TYPE_RULES": "- No language or engine rules yet. Add stack-specific rules under `docs/rules/`\n  once you choose your engine and language.",
    "BUILD_TEST_BLOCK": "No build system or test runner is configured yet. Document your engine, build,\ntest, and lint commands here once you choose a stack.",
    "PROJECT_TYPE_IGNORES": "",
    "SKILLS_LIST_COMMAND": "npx skills list",
    "SKILLS_INSTALL_COMMAND": "npx --yes skills experimental_install",
    "SKILLS_UPDATE_COMMAND": "./scripts/skills/update-skills.sh",
    "SKILLS_RESTORE_NOTE": "`npx --yes skills experimental_install` restores them after a clone.",
    "NEXT_STEPS": "npx skills list                   # see the installed agent skills\n./scripts/skills/update-skills.sh # update agent skills to the latest",
    "EXTRA_RULES": "",
    "LANGUAGE_RULES": "",
    "LANGUAGE_IGNORES": "",
    "LAYOUT_RULES": ""
  }
}
```

- [ ] **Step 6: Create the four capability declarations under `templates/capabilities/`**

Create `templates/capabilities/blender/capability.json`:

```json
{
  "key": "blender",
  "name": "Blender (3D)",
  "description": "3D modeling, rendering, and orthographic registration via Blender MCP.",
  "order": 1,
  "projectTypes": [
    "game"
  ],
  "conflictsWith": []
}
```

Create `templates/capabilities/pixijs/capability.json`:

```json
{
  "key": "pixijs",
  "name": "PixiJS (2D Web)",
  "description": "2D WebGL/WebGPU/Canvas game rendering with PixiJS v8.",
  "order": 2,
  "projectTypes": [
    "game"
  ],
  "conflictsWith": []
}
```

Create `templates/capabilities/ui-sound-design/capability.json`:

```json
{
  "key": "ui-sound-design",
  "name": "UI sound design (Web Audio)",
  "description": "Programmatic UI sound synthesis with Web Audio API and Tone.js.",
  "order": 3,
  "projectTypes": [
    "game"
  ],
  "conflictsWith": []
}
```

Create `templates/capabilities/steam/capability.json`:

```json
{
  "key": "steam",
  "name": "Steam publishing",
  "description": "Steamworks and SteamPipe release workflow (depots, steamcmd, store review).",
  "order": 4,
  "projectTypes": [
    "game"
  ],
  "conflictsWith": []
}
```

- [ ] **Step 7: Update `skills-manifest.json`**

Add `"game"` under `projectTypes`:

```json
    "game": [
      "gamedev-skills/awesome-gamedev-agent-skills/skills/disciplines/create-game-assets",
      "gamedev-skills/awesome-gamedev-agent-skills/skills/disciplines/game-feel",
      "mpsuesser/book-skills/games-agency-as-art"
    ]
```

Add `"blender"`, `"pixijs"`, `"ui-sound-design"`, and `"steam"` under `capabilities`:

```json
    "blender": [
      "roble3/cc-blender-skill/plugin/skills/blender-modeling",
      "roble3/cc-blender-skill/plugin/skills/blender-rendering",
      "roble3/cc-blender-skill/plugin/skills/orthographic-registration",
      "roble3/cc-blender-skill/plugin/skills/text-to-blender"
    ],
    "pixijs": [
      "pixijs/pixijs-skills/skills/pixijs"
    ],
    "ui-sound-design": [
      "dannyjpwilliams/ui-sound-design-skill/skills/ui-sound-design"
    ],
    "steam": [
      "gamedev-skills/awesome-gamedev-agent-skills/skills/workflows/steam-publish"
    ]
```

- [ ] **Step 8: Run full test suite and clippy (Green)**

Run: `cargo test --manifest-path cli/Cargo.toml && cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings`
Expected: PASS with zero warnings (`game_template_test`, `real_templates_test`, `skills_manifest_test`, `template_tokens_test`, and all unit/integration tests pass).

- [ ] **Step 9: Commit Task 1**

```bash
git add templates/project-types/game/project-type.json \
  templates/capabilities/blender/capability.json \
  templates/capabilities/pixijs/capability.json \
  templates/capabilities/ui-sound-design/capability.json \
  templates/capabilities/steam/capability.json \
  skills-manifest.json \
  cli/tests/support/real_templates.rs \
  cli/tests/game_template_test.rs \
  cli/tests/real_templates_test.rs
git commit -m "feat(templates): add game project type and optional game capabilities"
```

---

### Task 2: Update scaffolder documentation and agent rules

**Files:**
- Modify: `docs/scaffolder.md`
- Modify: `AGENTS.md`

**Interfaces:**
- Consumes: the exact tag keys (`game`, `blender`, `pixijs`, `ui-sound-design`, `steam`) and skills-update entry point (`./scripts/skills/update-skills.sh`) established in Task 1.
- Produces: up-to-date architectural documentation in `docs/scaffolder.md` and `AGENTS.md`.

- [ ] **Step 1: Update `docs/scaffolder.md`**

Update these sections in `docs/scaffolder.md`:
1. **The tag model:** note that stack-specific project types use `<language>:<product>` while stack-agnostic ones (`game`) use a plain key; add `game` to the `Today` project types cell and `blender`, `pixijs`, `ui-sound-design`, `steam` to the `Today` capabilities cell; mention that `game` offers those four optional capabilities as a `MultiSelect` (no required choice group).
2. **Layers / capabilities note:** note that a capability may ship only `capability.json` and a `skills-manifest.json` entry (such as `game`'s four skill-bundle capabilities), with no `files/` or manifest fragment.
3. **Skills: one list per tag:** mention that `game` brings the general video game skills (`create-game-assets`, `game-feel`, `games-agency-as-art`) and its optional capabilities (`blender`, `pixijs`, `ui-sound-design`, `steam`) layer on stack- and pipeline-specific game skills.
4. **Wiring the update script into a project type:** add a row for `game` showing `./scripts/skills/update-skills.sh` directly (no task runner wrapper).

- [ ] **Step 2: Update `AGENTS.md`**

Update the **Architecture** and **Skills** sections in `AGENTS.md`:
1. Add `game` to the project types list and `blender`, `pixijs`, `ui-sound-design`, `steam` to the capabilities list, noting that `game`'s four capabilities are optional extras alongside `rust-tui`.
2. Note in **Skills** that `game` runs `./scripts/skills/update-skills.sh` directly.

- [ ] **Step 3: Run full verification and check for em dashes**

Run: `cargo test --manifest-path cli/Cargo.toml && cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings && git diff main -- docs/scaffolder.md AGENTS.md templates/ cli/tests/ | grep -n '—' || echo "No em dashes"`
Expected: All tests pass, clippy passes with zero warnings, and `No em dashes`.

- [ ] **Step 4: Commit Task 2**

```bash
git add docs/scaffolder.md AGENTS.md
git commit -m "docs: document game project type and capabilities"
```
