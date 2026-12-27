# Game Template Design Spec

## Goal

Add a stack-agnostic `game` project type and four optional game-focused capabilities (`blender`, `pixijs`, `ui-sound-design`, `steam`) to quickstarter so a newly scaffolded video game repository starts nearly empty while pre-filled with curated game development agent skills.

## Non-goals

- No Rust CLI code changes: quickstarter's catalog discovery, manifest-free composition, and optional `MultiSelect` capability flow already support this template as pure data.
- No starter source code, build manifest (`package.json` or `Cargo.toml`), language layer, engine scaffolding, or `justfile`.
- No changes to existing project types (`typescript:web`, `typescript:node`, `rust:cli`), their capabilities, or their interactive prompt flows.

## Architecture and tag catalog

### Project type: `game`

File: `templates/project-types/game/project-type.json`

- `key`: `"game"`
- `name`: `"Game"`
- `description`: `"An empty, stack-agnostic video game repository pre-filled with game development agent skills."`
- `language`: `"language-agnostic"` (non-empty so `ComposePlan::language_dir()` points to a nonexistent directory rather than `templates/languages/`, and compatibility refusal messages read naturally as `"...and game is a language-agnostic one"`).
- `order`: `4` (after `typescript:web`, `typescript:node`, and `rust:cli`).
- No `files/`, `package/`, `shared`, `packagesDir`, `package.json`, or `Cargo.toml`.

`ComposePlan::manifest_kind()` detects neither `package.json` nor `Cargo.toml`, so composition skips manifest merging and writes no manifest file.

#### Token values in `templates/project-types/game/project-type.json`

Every token consumed by `templates/base/files/` and `cli/src/app.rs` is defined explicitly:

| Token | Value |
| --- | --- |
| `STACK_SUMMARY` | `- This repository starts as a language- and engine-agnostic video game project template, pre-loaded with agent skills for game development.` / `- No language, runtime, engine, or build manifest is pre-selected. Update this section once you choose your stack.` |
| `STACK_DESCRIPTION` | `A video game project scaffolded with game development agent skills. Choose your engine, language, and tooling as you build, and document them here and in \`AGENTS.md\`.` |
| `PROJECT_TYPE_RULES` | `- No language or engine rules yet. Add stack-specific rules under \`docs/rules/\` once you choose your engine and language.` |
| `BUILD_TEST_BLOCK` | `No build system or test runner is configured yet. Document your engine, build, test, and lint commands here once you choose a stack.` |
| `PROJECT_TYPE_IGNORES` | `""` (empty seam; line removed during substitution) |
| `LANGUAGE_IGNORES` | `""` (empty seam; line removed during substitution) |
| `LANGUAGE_RULES` | `""` (empty seam; line removed during substitution) |
| `EXTRA_RULES` | `""` (empty seam; line removed during substitution) |
| `LAYOUT_RULES` | `""` (empty seam; line removed during substitution) |
| `SKILLS_LIST_COMMAND` | `npx skills list` |
| `SKILLS_INSTALL_COMMAND` | `npx --yes skills experimental_install` |
| `SKILLS_UPDATE_COMMAND` | `./scripts/skills/update-skills.sh` |
| `SKILLS_RESTORE_NOTE` | `` `npx --yes skills experimental_install` restores them after a clone. `` |
| `NEXT_STEPS` | `npx skills list                   # see the installed agent skills` / `./scripts/skills/update-skills.sh # update agent skills to the latest` |

### Capabilities

Four pure skill-bundle capabilities live under `templates/capabilities/<slug>/capability.json`. None ship `files/`, `package/`, manifest fragments, or tokens. All four declare `"projectTypes": ["game"]` and `"conflictsWith": []` so they are:

1. Scoped strictly to `game` (leaving `typescript:web`, `typescript:node`, and `rust:cli` prompts untouched).
2. Independent and freely composable (a single game can combine any subset, including all four at once).
3. Offered together in one optional `MultiSelect` prompt (`"Anything else for your Game project?"`), and optional under `--yes` when omitted.

| Slug and key | Name | Order | Description |
| --- | --- | --- | --- |
| `blender` | `Blender (3D)` | `1` | `3D modeling, rendering, and orthographic registration via Blender MCP.` |
| `pixijs` | `PixiJS (2D Web)` | `2` | `2D WebGL/WebGPU/Canvas game rendering with PixiJS v8.` |
| `ui-sound-design` | `UI sound design (Web Audio)` | `3` | `Programmatic UI sound synthesis with Web Audio API and Tone.js.` |
| `steam` | `Steam publishing` | `4` | `Steamworks and SteamPipe release workflow (depots, steamcmd, store review).` |

## Skills manifest

Add the following entries to `skills-manifest.json` (sorted alphabetically within each list, matching existing conventions):

### `projectTypes.game` (general game skills)

- `gamedev-skills/awesome-gamedev-agent-skills/skills/disciplines/create-game-assets`
- `gamedev-skills/awesome-gamedev-agent-skills/skills/disciplines/game-feel`
- `mpsuesser/book-skills/games-agency-as-art`

### `capabilities` (stack- and pipeline-specific game skills)

- `blender`:
  - `roble3/cc-blender-skill/plugin/skills/blender-modeling`
  - `roble3/cc-blender-skill/plugin/skills/blender-rendering`
  - `roble3/cc-blender-skill/plugin/skills/orthographic-registration`
  - `roble3/cc-blender-skill/plugin/skills/text-to-blender`
- `pixijs`:
  - `pixijs/pixijs-skills/skills/pixijs`
- `ui-sound-design`:
  - `dannyjpwilliams/ui-sound-design-skill/skills/ui-sound-design`
- `steam`:
  - `gamedev-skills/awesome-gamedev-agent-skills/skills/workflows/steam-publish`

All four Blender skills belong in one `blender` capability because the modeling, rendering, and orthographic registration skills directly depend on `../text-to-blender/references/mcp-backends.md`.

`pbakaus/impeccable` is not included in `game` or any of its capabilities, so `SELF_INSTALLING_SKILLS` resolves to `""` and `skills_manifest_test.rs` keeps `impeccable` restricted to web project types.

## Generated project output and CLI flow

Scaffolding with `-p game` produces only the base layer files:

- `AGENTS.md` (with `CLAUDE.md` and `.cursor/rules/agents.mdc` symlinks preserved)
- `README.md`
- `.gitignore`
- `docs/skills.md`
- `scripts/skills/update-skills.sh` (executable, `SELF_INSTALLING_SKILLS=""`)
- `skills-lock.json` (created at scaffold runtime when `npx skills add` installs the selected specs)

Example CLI invocations:

- Bare game project: `quickstarter -n my-game -p game --yes`
- Game project with capabilities: `quickstarter -n my-game -p game -c blender,pixijs,ui-sound-design,steam --yes`

## Testing and verification

1. **Existing automatic guards (no code edits required to trigger):**
   - `cli/tests/skills_manifest_test.rs`: verifies bidirectional agreement between `templates/` and `skills-manifest.json`, spec well-formedness, no duplicates, no global repeats, and `impeccable` web-only restriction.
   - `cli/tests/template_tokens_test.rs`: verifies no two combinable capabilities define the same token.
   - `cli/tests/real_templates_test.rs::every_capability_composes_cleanly_with_every_project_type_it_fits`: composes `game` with each of its four capabilities individually and asserts zero unfilled tokens.
2. **New tests in `cli/tests/real_templates_test.rs`:**
   - Bare `game` composition: base files present, `CLAUDE.md` symlink preserved, no `package.json` and no `Cargo.toml`, no bundled CLI skill, `SELF_INSTALLING_SKILLS=""`, zero unfilled tokens, and expected `AGENTS.md` / `README.md` substitutions.
   - Combined `game` composition with all four capabilities (`blender`, `pixijs`, `ui-sound-design`, `steam`) selected simultaneously: succeeds with no manifest and zero unfilled tokens.
   - `game` skill selection: base `game` gets `global` plus the 3 base game specs (and no Rust, Mantine, Playwright, or Impeccable specs); adding each capability adds its expected specs.
   - Include `GAME` in `every_project_type_can_update_all_of_its_skills_with_one_script`.
3. **Full verification:** Run `cargo test` and `cargo clippy --all-targets -- -D warnings`.

## Documentation updates

Update in the same change per `AGENTS.md`:

- `docs/scaffolder.md`: list `game` and its four capabilities in the tag model table and prose; clarify that stack-specific project types use `<language>:<product>` while stack-agnostic ones (`game`) use a plain key; update the skills and update-script wiring sections to mention `game` (`./scripts/skills/update-skills.sh` directly).
- `AGENTS.md`: list `game` among project types and `blender`, `pixijs`, `ui-sound-design`, `steam` among capabilities.

## Decisions

| ID and scope | Question and options | Recommended and why | User chose | Rejected alternatives | Followed recommendation? | Rationale and impact |
| --- | --- | --- | --- | --- | --- | --- |
| A1, workflow routing | Session ran Gemini Neon (Medium) vs. Antigravity design floor Gemini Neon (High). Options: proceed on Medium; pause to switch session to High; hand off via `orca-cli` to High; pause and wait. | None | Switched session to Gemini Neon (XHigh) and instructed to proceed with xhigh reasoning. | Proceed on Gemini Neon (Medium); hand off to a fresh Antigravity agent via `orca-cli`; pause and wait. | N/A | Exceeds the Antigravity `design` floor (`gemini-4-neon-high`); design and planning continue in this session. |
| B1, skill catalog | How to split the 10 video game skills from `rts-js` between base `game` and capabilities? Options: (1) 3 base (`create-game-assets`, `game-feel`, `games-agency-as-art`) + 4 optional capabilities (`blender`, `pixijs`, `ui-sound-design`, `steam`); (2) 4 base (move `ui-sound-design` to base) + 3 capabilities; (3) 2 base + 5 capabilities (move `create-game-assets` to capability); (4) archetype bundles (`2d-web`, `3d-blender`, `steam`). | Option 1: keeps base `game` stack-agnostic while allowing any mix of Blender, PixiJS, Web Audio UI sound, and Steam publishing. | Option 1: 3 base skills + 4 optional capabilities (`blender`, `pixijs`, `ui-sound-design`, `steam`). | Option 2 (4 base + 3 capabilities); Option 3 (2 base + 5 capabilities); Option 4 (archetype bundles). | Yes | Establishes the exact `skills-manifest.json` entries and four optional `MultiSelect` capability directories. |
| C1, template design | Which template structure approach to use? Options: (A) Bare `game` key + base layer only + 4 game-scoped capabilities; (B) Bare `game` key + starter `docs/rules/game.md` and `justfile`; (C) Colon key like `any:game`. | Approach A: matches the requested empty skills template with zero unnecessary files or tool dependencies. | Approach A: bare `game` template + 4 game-scoped capabilities. | Approach B (starter `docs/rules/game.md` and `justfile`); Approach C (colon key like `any:game`). | Yes | Keeps `templates/project-types/game/` to `project-type.json` only, leaves existing project types untouched, and requires no Rust CLI code changes. |
| D1, spec approval | Approve the Game Template Design Spec before writing the implementation plan? Options: approve spec and write the implementation plan; hold for spec edits. | Approve spec and write the implementation plan: passed self-review with zero ambiguities and all 14 base tokens accounted for. | Approve spec and write the implementation plan. | Hold for spec edits. | Yes | Spec frozen as baseline for implementation planning. |
| E1, branch integration | How to proceed with `feat/game-template` after code review and review-prep? Options: keep worktree for review first; merge locally into `main` and clean up worktree; push and open a GitHub PR. | Keep worktree for review first: allows reading the walkthrough and diff before merging or pushing. | Merge `feat/game-template` locally into `main` and clean up the worktree. | Keep worktree for review first; push `feat/game-template` and open a GitHub PR. | No | Merged `feat/game-template` locally into `main` (unpushed) and removed the verified merged worktree and branch. |
