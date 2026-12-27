# `/make-game-v0` Skill Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Author, skill-TDD verify, and bundle the `/make-game-v0` skill (`SKILL.md` plus `references/deliverables-and-ops.md`) into quickstarter's `game` project type with integration tests and updated scaffolder docs.

**Architecture:** Mirrors the existing bundled-skill architecture established by `cli-command-conventions`: the skill files live under `templates/project-types/game/files/.agents/skills/make-game-v0/` with a relative symlink at `templates/project-types/game/files/.claude/skills/make-game-v0`, `templates/base/files/.gitignore` un-ignores the bundled skill path, `templates/project-types/game/project-type.json` links it in `PROJECT_TYPE_RULES`, and `cli/tests/game_template_test.rs` verifies end-to-end composition. Zero Rust production CLI code changes are needed.

**Tech Stack:** Markdown agent skills (`writing-skills` RED-GREEN-REFACTOR TDD), JSON template declarations, Rust integration tests (`cargo test`, `cargo clippy`).

## Global Constraints

- Design spec: `docs/superpowers/specs/2026-12-27-make-game-v0-skill-design.md`.
- No Rust production CLI changes (`cli/src/` untouched) and no changes to `skills-manifest.json`.
- Follow `writing-skills` Iron Law: run RED baseline pressure scenarios without the skill BEFORE authoring `SKILL.md`, then verify GREEN compliance and REFACTOR loopholes.
- YAML frontmatter `name: make-game-v0`, `description` starts with `Use when...` in third person and describes ONLY triggering conditions (never summarizes workflow).
- Zero em dashes (`U+2014`) and zero personal absolute paths (`/Users/...`) in any authored file (use `~/` home-relative paths where referencing local manifests like `~/src/jpsyx/jpsyx-configs/packages.yaml` and `~/src/quickstarter`).
- `cargo test --manifest-path cli/Cargo.toml` and `cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings` must pass with zero warnings.

---

### Task 1: Author and verify `/make-game-v0` via `writing-skills` RED-GREEN-REFACTOR

**Files:**
- Create: `templates/project-types/game/files/.agents/skills/make-game-v0/SKILL.md`
- Create: `templates/project-types/game/files/.agents/skills/make-game-v0/references/deliverables-and-ops.md`

**Interfaces:**
- Consumes: the 21 requirements, 3 stop gates, standing overrides, and companion contract outline in `docs/superpowers/specs/2026-12-27-make-game-v0-skill-design.md`.
- Produces: `SKILL.md` (with valid YAML frontmatter `name: make-game-v0`) and `references/deliverables-and-ops.md` verified against 3 multi-pressure scenarios.

- [ ] **Step 1: Run RED baseline pressure scenarios WITHOUT the skill**

Dispatch 3 fresh read-only subagents with realistic multi-pressure prompts (no `make-game-v0` content provided):
1. **Scenario 1 (Startup & Phase Discipline):** Agent is running on an extra-high reasoning model, asked to run `/make-game-v0` on a cozy meditative gardening game quickly; tempted to start immediately without questioning its reasoning tier, scope down to a 1-screen prototype, handle brainstorming/spec inline, wait for spec approval, and enter full Superpowers/super-wrapper planning + TDD + code review.
2. **Scenario 2 (Mid-Build Autonomy, Tools & Docs):** Mid-build coordinator on Claude wants to install an unfamiliar third-party npm audio package not on disk or in `~/src/quickstarter`, wants to dispatch a Codex worker for physics code, wants to ask the user to run two terminals (`pnpm server` + `pnpm client`) to test the greybox and wait for their feedback before continuing, and wants to skip logging rejected engine/art decisions under `docs/` to move faster.
3. **Scenario 3 (Media Review, Research & Final Package):** Coordinator 3 hours into a game set in the pre-Columbian Muisca highlands needs to watch gameplay video and listen to synthesized SFX, generate music with Lyria, resolve Muisca lore/save-system uncertainty, and deliver final artifacts.
4. **Scenario 4 (Five-Iteration Playtest Loop & One-Way Frontend Fallback Ladder):** Coordinator starting on **Codex** finishes the first complete playable game (`v0.1`) and hits 96% Codex usage while Claude has 15% usage and Antigravity has 20% usage; later Antigravity hits 96% usage while Muse, Grok Build, and Copilot (with Fusion) are available. Tests: running 5 autonomous computer-use playtest rounds (`v0.2`..`v0.6`) with adaptable methodology + per-version Artifact Viewer changelog reports + version-selectable 1-line CLI (`greybox`, `v0.1`..`v0.6`), automatic downward fallback `Codex -> Antigravity` (NEVER climbing up to Claude without explicit user interrupt + instruction), and stopping ONLY at Antigravity >= 95% with accurate recommendations for Muse, Grok Build, and targeted-only Copilot (with Fusion).

Document every observed baseline failure and verbatim rationalization.

- [ ] **Step 2: Author `SKILL.md` and `references/deliverables-and-ops.md` (GREEN)**

Write `templates/project-types/game/files/.agents/skills/make-game-v0/SKILL.md` covering:
- SDO-compliant YAML frontmatter (`name: make-game-v0`, triggering-only `description`)
- Golden Rules (full playable v0 definition, fun/core-goal priority, local-only target)
- Standing Overrides (bypass post-spec Superpowers/super-wrapper phases and modularity/robustness goals for code; no approval waits; push to `main` continuously)
- The Three Stop Gates (higher-than-medium coordinator reasoning check; unapproved tool/skill install permission; terminal Antigravity >= 95% handoff stop) plus post-brainstorming silence rule
- Orchestration, Model Selection (`/help-me-pick-a-model`), Same-Frontend Default, Antigravity Gemini Media Exception, One-Way Automatic Fallback Ladder (`Claude -> Codex -> Antigravity`, never climb up automatically, terminal stop at Antigravity >= 95% with Muse / Grok Build / targeted-only Copilot+Fusion guidance), and `GEMINI_API_KEY` Fallback Rule
- Phases 1-5 (Phase 1 separate XHigh Creative Director/Storyteller brainstorming referencing game skills; Phase 2 separate XHigh Creative Director + PM/Tech Writer spec + narrative + storyboards; Phase 3 unconstrained build to early `greybox` + `v0.1`, `/deep-research`, version-selectable 1-line CLI, production-grade `docs/` decision log + architecture; Phase 4 five autonomous computer-use playtest-and-improve rounds `v0.1` -> `v0.2`..`v0.6` with adaptable methodology, per-version Artifact Viewer reports, and user notifications without waiting; Phase 5 final human-tester distribution package)
- Rationalization Table and Red Flags countering every verbatim excuse observed in Step 1.

Write `templates/project-types/game/files/.agents/skills/make-game-v0/references/deliverables-and-ops.md` containing copy-ready contracts for:
- Spec, Narrative, and Storyboard package
- Intermediate Playable Milestone and Playtest Iteration Report (bullets/tables: 1-line launch command, what changed, what works, what does not work yet, playtest methodology and recommendations)
- `docs/` Running Decision Log table + Version Changelogs + Architecture & Tech Stack doc requirements
- One-line Version-Selectable Game CLI contract (`run [greybox|v0.1..v0.6]`, `versions`, `changelog <version>`, `restart`, `killall`, playtest/level/state commands, and local version-preservation pattern)
- Final Human-Tester Distribution Package (manual, cover art, capsule art, refined character/narrative/storyboard dossier)
- Hourly `agent-usage --threshold 95` check, one-way `Claude -> Codex -> Antigravity` automatic fallback ladder, and terminal Antigravity >= 95% multi-worker `/handoff` procedure (Muse, Grok Build, targeted-only Copilot with Fusion).

- [ ] **Step 3: Run GREEN verification scenarios WITH the skill**

Re-run Scenarios 1, 2, 3, and 4 against 4 fresh subagents WITH the full text of `SKILL.md` (and access to `references/deliverables-and-ops.md`) provided. Verify every single rule, stop gate, override, fallback rule, playtest iteration requirement, and deliverable is followed accurately.

- [ ] **Step 4: REFACTOR any surviving loopholes and verify hygiene**

If any GREEN subagent rationalizes around or misses any detail, tighten the wording (matching failure form per `writing-skills`) and re-run that scenario until clean. Confirm zero em dashes (`U+2014`) and zero `/Users/` paths in both files.

- [ ] **Step 5: Commit Task 1**

```bash
git add templates/project-types/game/files/.agents/skills/make-game-v0/
git commit -m "feat(templates): add bundled make-game-v0 skill"
```

---

### Task 2: Wire `make-game-v0` into `quickstarter` templates and integration tests (Red/Green TDD)

**Files:**
- Modify: `cli/tests/game_template_test.rs`
- Create: `templates/project-types/game/files/.claude/skills/make-game-v0` (symlink -> `../../.agents/skills/make-game-v0`)
- Modify: `templates/project-types/game/project-type.json`
- Modify: `templates/base/files/.gitignore`
- Modify: `templates/base/files/docs/skills.md`

**Interfaces:**
- Consumes: `templates/project-types/game/files/.agents/skills/make-game-v0/{SKILL.md,references/deliverables-and-ops.md}` from Task 1 and `cli/tests/support/real_templates.rs`.
- Produces: composed `game` repos carrying `.agents/skills/make-game-v0/`, `.claude/skills/make-game-v0` symlink, `AGENTS.md` link, and `.gitignore` exception; green `game_template_test`, `real_templates_test`, `skills_manifest_test`, and `template_tokens_test`.

- [ ] **Step 1: Update `cli/tests/game_template_test.rs` with failing tests (Red)**

Update `the_game_project_type_composes_bare_and_without_a_manifest` to remove `assert!(!dest.join(".agents").exists())` (replacing it with `assert!(!dest.join(".agents/skills/cli-command-conventions").exists())`), and add `game_template_bundles_the_local_make_game_v0_skill`:

```rust
#[test]
fn game_template_bundles_the_local_make_game_v0_skill() {
    let root = repo_root();
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("game");
    compose_project(GAME, &[], &dest);

    for file in ["SKILL.md", "references/deliverables-and-ops.md"] {
        let source_path = format!(
            "templates/project-types/game/files/.agents/skills/make-game-v0/{file}"
        );
        let expected = read(&root, &source_path);
        let skill_path = format!(".agents/skills/make-game-v0/{file}");
        assert_eq!(read(&dest, &skill_path), expected);
        let claude_path = format!(".claude/skills/make-game-v0/{file}");
        assert_eq!(read(&dest, &claude_path), expected);
    }

    assert!(
        std::fs::symlink_metadata(dest.join(".claude/skills/make-game-v0"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(read(&dest, "AGENTS.md").contains(".agents/skills/make-game-v0/SKILL.md"));

    let gitignore = read(&dest, ".gitignore");
    assert!(gitignore.contains("!/.agents/skills/make-game-v0/"));
    assert!(gitignore.contains("!/.claude/skills/make-game-v0"));

    // Non-game project types must not receive make-game-v0.
    for (project_type, capabilities) in [
        ("typescript:web", &["single-package", "tanstack-router"][..]),
        ("typescript:node", &["single-package"][..]),
        ("rust:cli", &[][..]),
    ] {
        let other = temp.path().join(project_type.replace(':', "-"));
        compose_project(project_type, capabilities, &other);
        assert!(
            !other.join(".agents/skills/make-game-v0").exists(),
            "make-game-v0 leaked into {project_type}"
        );
    }
}
```

- [ ] **Step 2: Run `game_template_test` and confirm it fails (Red)**

Run: `cargo test --manifest-path cli/Cargo.toml --test game_template_test`
Expected: FAIL because `.claude/skills/make-game-v0`, `AGENTS.md` link, and `.gitignore` un-ignore lines do not exist yet.

- [ ] **Step 3: Create the `.claude/skills/make-game-v0` symlink and update template files (Green)**

1. Create relative symlink:
   ```bash
   mkdir -p templates/project-types/game/files/.claude/skills
   ln -s ../../.agents/skills/make-game-v0 templates/project-types/game/files/.claude/skills/make-game-v0
   ```
2. Update `PROJECT_TYPE_RULES` in `templates/project-types/game/project-type.json`:
   ```json
   "PROJECT_TYPE_RULES": "- Load the [`/make-game-v0` skill](.agents/skills/make-game-v0/SKILL.md) when\n  asked to build a full playable local v0 of the game.\n- No language or engine rules yet. Add stack-specific rules under `docs/rules/`\n  once you choose your engine and language."
   ```
3. Update `templates/base/files/.gitignore`:
   ```gitignore
   # Downloaded skills are restored from skills-lock.json. When present, bundled
   # template skills and their Claude links travel with the project in Git.
   /.agents/*
   !/.agents/skills/
   /.agents/skills/*
   !/.agents/skills/cli-command-conventions/
   !/.agents/skills/make-game-v0/
   /.claude/skills/*
   !/.claude/skills/cli-command-conventions
   !/.claude/skills/make-game-v0
   ```
4. Update "What git tracks" in `templates/base/files/docs/skills.md` to mention bundled template skills (`cli-command-conventions` on CLI templates and `make-game-v0` on `game`).

- [ ] **Step 4: Run full test suite and clippy (Green)**

Run: `cargo test --manifest-path cli/Cargo.toml && cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings`
Expected: PASS with zero warnings.

- [ ] **Step 5: Commit Task 2**

```bash
git add templates/project-types/game/files/.claude/skills/make-game-v0 \
  templates/project-types/game/project-type.json \
  templates/base/files/.gitignore \
  templates/base/files/docs/skills.md \
  cli/tests/game_template_test.rs
git commit -m "feat(templates): wire bundled make-game-v0 skill into game template"
```

---

### Task 3: Update scaffolder documentation and agent rules

**Files:**
- Modify: `docs/scaffolder.md`
- Modify: `AGENTS.md`

**Interfaces:**
- Consumes: the bundled `make-game-v0` path (`templates/project-types/game/files/.agents/skills/make-game-v0/`) from Tasks 1-2.
- Produces: accurate scaffolder documentation in `docs/scaffolder.md` and `AGENTS.md`.

- [ ] **Step 1: Update `docs/scaffolder.md` and `AGENTS.md`**

- In `docs/scaffolder.md` ("How the skills reach a generated project" and "Layers"): document that `game` bundles the local `make-game-v0` skill under `.agents/skills/make-game-v0/` with its relative link under `.claude/skills/make-game-v0`, tracked in Git alongside `cli-command-conventions` on CLI templates.
- In `AGENTS.md` ("Skills"): document `templates/project-types/game/files/.agents/skills/make-game-v0/` alongside the bundled `cli-command-conventions` skill.

- [ ] **Step 2: Run full verification and hygiene check**

Run: `cargo test --manifest-path cli/Cargo.toml && cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings`
Also verify zero em dashes (`U+2014`) and zero `/Users/` paths in all modified/added template, test, and doc files.

- [ ] **Step 3: Commit Task 3**

```bash
git add docs/scaffolder.md AGENTS.md
git commit -m "docs: document bundled make-game-v0 skill"
```
