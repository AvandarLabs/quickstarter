# Stack-agnostic game project type and optional game capabilities

<small>Prepared December 27, 2026</small>

<small>

> <table border="0">
> <tr><th colspan="2">Files</th><th colspan="2">Lines</th></tr>
> <tr><td>Changed (total)</td><td>10</td><td>Insertions (+)</td><td>325</td></tr>
> <tr><td>Added</td><td>7</td><td>Deletions (-)</td><td>90</td></tr>
> <tr><td>Deleted</td><td>0</td><td>Net change</td><td>+235</td></tr>
> </table>

</small>

## 1. Purpose

Every project type<sup> G7</sup> quickstarter previously offered (`typescript:web`, `typescript:node`, and `rust:cli`) committed a new repository to one programming language, starter source files, and a build manifest<sup> G1</sup>. Developers starting a video game repository without pre-selecting an engine or language had no way to scaffold a bare project pre-loaded with game development agent skills. With this change, quickstarter can generate an empty, stack-agnostic game repository that carries the shared agent rules, skill update script, and curated game skills.

This change:

- Adds a stack-agnostic `game` project type<sup> G7</sup> that composes<sup>G4</sup> only the base agent files with no build manifest<sup> G1</sup> or starter source code.
- Adds four optional, game-scoped capabilities<sup>G2</sup> (`blender`, `pixijs`, `ui-sound-design`, and `steam`) that combine freely to install specialized game agent skills.
- Extracts shared real-template integration test helpers, adds end-to-end coverage for `game` composition<sup>G4</sup> and skill selection, and updates the scaffolder documentation.

## 2. Background technical context

```text
skills-manifest.json                    (changed)
cli/
├── src/
│   ├── app.rs
│   ├── catalog/
│   ├── compose/
│   │   ├── plan.rs
│   │   └── tokens.rs
│   └── skills/
└── tests/
    ├── skills_manifest_test.rs
    └── template_tokens_test.rs
templates/
├── base/files/
└── languages/
```

<small>

| Unit | What it is |
| --- | --- |
| `skills-manifest.json` | Lists the agent skill specs<sup> G10</sup> each generated project installs under `global`, `projectTypes`, and `capabilities`. Read by `skills/` after the user picks tags<sup>G11</sup>. |
| `app.rs` | Top-level scaffolding runner. Coordinates tag<sup>G11</sup> discovery, project composition<sup>G4</sup>, `npx skills add` installation, and the post-scaffold next-steps output. |
| `catalog/` | Discovers project types<sup> G7</sup> and capabilities<sup>G2</sup> from `templates/`, checks which capabilities fit a project type, and splits them into required choice groups<sup> G3</sup> or optional extras. |
| `compose/` | Assembles a new project on disk by overlaying template directories, merging any dependency manifest<sup> G1</sup>, and running token<sup>G13</sup> substitution. Called by `app.rs`. |
| `plan.rs` | Resolves which layer<sup>G12</sup> directories, tokens<sup>G13</sup>, and dependency manifest<sup> G1</sup> (`package.json`, `Cargo.toml`, or none) a chosen project type<sup> G7</sup> and its capabilities<sup>G2</sup> require. |
| `tokens.rs` | Replaces `{{TOKEN}}` placeholders across generated UTF-8 files and deletes any line holding only an empty token<sup>G13</sup>. |
| `skills/` | Unions the selected tags<sup>G11</sup>' specs from `skills-manifest.json`, routes self-installing skills<sup> G9</sup> to their own CLI, and installs the rest with `npx skills add`. |
| `skills_manifest_test.rs` | Integration test guarding `skills-manifest.json` against malformed or duplicate specs, tag<sup>G11</sup> mismatches with `templates/`, and the `pbakaus/impeccable` frontend design skill outside web project types<sup> G7</sup>. |
| `template_tokens_test.rs` | Integration test checking that no two capabilities<sup>G2</sup> combinable on one project type<sup> G7</sup> define the same `{{TOKEN}}`. |
| `base/files/` | The starter files copied into every generated repository, including `AGENTS.md`, `README.md`, `.gitignore`, `docs/skills.md`, and `scripts/skills/update-skills.sh`. |
| `languages/` | Holds one optional template layer<sup> G12</sup> per programming language. `plan.rs` looks up `project_type.language` here, and `compose/` skips the layer when no matching directory exists. |

</small>

## 3. Shape of the solution

This section explains how quickstarter's existing Rust scaffolding pipeline reads the new `game` project type<sup> G7</sup> declaration, its four game capability<sup>G2</sup> declarations, and the new `skills-manifest.json` entries to generate a bare game repository without changing any production code under `cli/src/`.

Quickstarter discovers tags<sup>G11</sup> from disk, checks compatibility from each tag's JSON fields, skips manifest merging when a project type<sup> G7</sup> ships no manifest, and installs skills from `skills-manifest.json`. Adding the `game` project type and its four capabilities<sup>G2</sup> exercises three existing runtime paths together for the first time in the real catalog: a project type with no language layer<sup> G5</sup>, a project type with no build manifest<sup> G1</sup> (`ComposePlan::manifest_kind()` returns `None`), and pure skill-bundle capabilities that ship no files, manifest fragments<sup> G6</sup>, or tokens<sup>G13</sup>.

```mermaid
%%{init: {'flowchart': {'wrappingWidth': 420}}}%%
flowchart TD
    PT["templates/project-types/game/project-type.json<br/>key 'game', language 'language-agnostic', 14 tokens"]
    CAPS["templates/capabilities/*/capability.json<br/>blender, pixijs, ui-sound-design, steam<br/>projectTypes: ['game'], conflictsWith: []"]
    SM["skills-manifest.json<br/>'game' (3 specs) and<br/>four capabilities (7 specs)"]

    DISC["catalog::discover loads tags<br/>compatibility and groups mark all four optional"]
    COMP["compose::compose overlays templates/base/files/ only<br/>skips language layer and manifest merge<br/>(manifest_kind is None)"]
    SUB["tokens::substitute fills 8 game text tokens,<br/>PROJECT_NAME, and SELF_INSTALLING_SKILLS ('')<br/>deletes 5 empty seam lines"]
    INST["app::install_agent_skills runs npx skills add<br/>18 global + 3 base game + 0 to 7 capability specs"]

    PT -->|"discovered by"| DISC
    CAPS -->|"filtered for game by"| DISC
    DISC -->|"selected project type<br/>and capabilities"| COMP
    DISC -->|"selected tag keys"| SM
    SM -->|"0 self-installing specs"| SUB
    SM -->|"21 to 28 skill specs"| INST
    COMP -->|"base files on disk"| SUB
    SUB -->|"finished bare repo"| INST
```

> *No production code under `cli/src/` changed: the five JSON declarations and `skills-manifest.json` drive quickstarter's existing tag<sup>G11</sup> discovery, manifest-free composition<sup>G4</sup>, empty-line placeholder removal, and skill installation stages.*
>
> **Diagram key**
>
> | | |
> | --- | --- |
> | **`catalog::discover`** | Reads `project-type.json` and `capability.json` files from `templates/`; `compatibility` and `groups` filter capabilities<sup>G2</sup> and classify them as required or optional. |
> | **`compose::compose`** | Copies selected template layers<sup> G12</sup> onto disk and skips manifest merging when `manifest_kind` is `None`. |
> | **`tokens::substitute`** | Replaces `{{TOKEN}}` placeholders (including `PROJECT_NAME` and `SELF_INSTALLING_SKILLS`) and deletes lines whose only token<sup>G13</sup> is empty. |
> | **`app::install_agent_skills`** | Runs `npx skills add` inside the new repository for every selected skill spec<sup> G10</sup> from `skills-manifest.json`. |

The `language` and `tokens` fields in `templates/project-types/game/project-type.json` carry the constraints of a stack-agnostic template:

**File: `templates/project-types/game/project-type.json`**

```json {4,8,12-15}
{
  "key": "game",
  ...
  "language": "language-agnostic",
  "order": 4,
  "tokens": {
    ...
    "PROJECT_TYPE_IGNORES": "",
    ...
    "SKILLS_UPDATE_COMMAND": "./scripts/skills/update-skills.sh",
    ...
    "EXTRA_RULES": "",
    "LANGUAGE_RULES": "",
    "LANGUAGE_IGNORES": "",
    "LAYOUT_RULES": ""
  }
}
```

The highlighted `"language": "language-agnostic"` value is non-empty by necessity. `ComposePlan::language_dir()` joins `templates/languages` with `project_type.language`; an empty string would point at `templates/languages/` itself (an existing directory) rather than an absent language directory, whereas `"language-agnostic"` resolves to a nonexistent path so `compose::overlay_layers` skips language files and `ComposePlan::language_tokens` returns an empty map. When a user tries to pair a language-restricted capability<sup>G2</sup> with `game`, `compatibility::misfit_reason()` also reads `project_type.language` directly and formats the error as `"...and game is a language-agnostic one"`.

Because no language layer<sup> G5</sup> supplies `LANGUAGE_RULES` or `LANGUAGE_IGNORES`, `game` declares all 14 project-type tokens<sup>G13</sup> itself: 8 text values for `templates/base/files/`, the `NEXT_STEPS` value read by `app::next_steps` and printed by `app::report_success` after scaffolding, and the 5 highlighted empty seams<sup>G8</sup> (`PROJECT_TYPE_IGNORES`, `EXTRA_RULES`, `LANGUAGE_RULES`, `LANGUAGE_IGNORES`, and `LAYOUT_RULES`). Leaving any of those seams undefined would preserve literal `{{...}}` placeholders in the generated repository, whereas declaring each as `""` causes `tokens::substitute` to delete the entire seam line, newline included.

Each of the four capabilities<sup>G2</sup> (`blender`, `pixijs`, `ui-sound-design`, and `steam`) lives in `templates/capabilities/<slug>/capability.json` with no root `files/`, starter-package `package/`, manifest fragment<sup> G6</sup>, or token<sup>G13</sup> overrides. Setting `"projectTypes": ["game"]` keeps `compatibility::compatible` from offering them on `typescript:web`, `typescript:node`, or `rust:cli`, and setting `"conflictsWith": []` keeps `groups::choice_groups` empty so `groups::optional_capabilities` offers all four together as independent options, sorted `1` through `4` by each capability's `order` field. Because `ComposePlan::manifest_kind()` returns `None` for `game`, `compose::write_manifests` writes neither `package.json` nor `Cargo.toml` and refuses any capability that later adds a manifest fragment.

In `skills-manifest.json`, `SkillsManifest::specs_for` unions the 18 `global` specs, 3 general specs under `projectTypes.game` (`create-game-assets`, `game-feel`, and `games-agency-as-art`), and up to 7 capability<sup>G2</sup> specs (`4` under `blender`, `1` under `pixijs`, `1` under `ui-sound-design`, and `1` under `steam`), totaling 21 specs for a bare `game` project and 28 when all four capabilities are selected. Because `pbakaus/impeccable` (the frontend design skill that installs through its own CLI rather than `npx skills add`) is excluded from `game` and its capabilities, `commands::self_installing_skill_names` returns an empty list and `scripts/skills/update-skills.sh` receives `SELF_INSTALLING_SKILLS=""`. Existing guards in `cli/tests/skills_manifest_test.rs`, `cli/tests/template_tokens_test.rs`, and `cli/tests/real_templates_test.rs` validate that `skills-manifest.json` and `templates/` declare the exact same set of tag<sup>G11</sup> keys, that every skill spec<sup> G10</sup> is well formed, that `impeccable` stays restricted to web project types<sup> G7</sup>, that combinable capabilities never define the same token<sup>G13</sup>, and that every single capability composes<sup>G4</sup> cleanly; `cli/tests/game_template_test.rs` adds dedicated checks for bare composition, all-four-capabilities composition, capability scoping, and skill selection using helpers extracted into `cli/tests/support/real_templates.rs`.

Interface change:

Quickstarter is a terminal-only CLI with no graphical or browser interface to capture, so the changed `dialoguer` interactive prompts and post-scaffold summary are shown verbatim below. In non-interactive mode (`--yes`), `-p game` requires no `-c` flag because `game` has no required choice groups<sup> G3</sup>.

```text
? What kind of project? ›
  TypeScript web app - Vite + React + Mantine, in TypeScript, with oxlint, oxfmt, and vitest.
  TypeScript Node CLI - A Node.js command-line tool in TypeScript: Acclimate, tsx, tsc, oxlint, oxfmt, and vitest.
  Rust CLI - A standalone Rust command-line tool: cargo, clap, anyhow, a TOML config file, just.
❯ Game - An empty, stack-agnostic video game repository pre-filled with game development agent skills.

? Anything else for your Game project? ›
⬚ Blender (3D) - 3D modeling, rendering, and orthographic registration via Blender MCP.
⬚ PixiJS (2D Web) - 2D WebGL/WebGPU/Canvas game rendering with PixiJS v8.
⬚ UI sound design (Web Audio) - Programmatic UI sound synthesis with Web Audio API and Tone.js.
⬚ Steam publishing - Steamworks and SteamPipe release workflow (depots, steamcmd, store review).

Next steps:
  cd <project-dir>
  npx skills list                   # see the installed agent skills
  ./scripts/skills/update-skills.sh # update agent skills to the latest
```

Decisions:

- **The `game` project type<sup> G7</sup> uses a plain `"game"` key and `"language": "language-agnostic"`.** A colon-prefixed key such as `"any:game"` and an empty `"language": ""` were rejected because `game` commits to no language, while a non-empty `language` keeps `ComposePlan::language_dir()` pointing at a nonexistent directory and keeps `compatibility::misfit_reason()` grammatical.
- **A `game` repository ships only the base layer<sup>G12</sup> files and runs `./scripts/skills/update-skills.sh` directly.** Adding a starter `docs/rules/game.md` and a `justfile` was rejected so the scaffolded repo introduces no engine assumptions, build manifest<sup> G1</sup>, or `just` dependency.
- **Three general game skills live on base `game`, while `blender`, `pixijs`, `ui-sound-design`, and `steam` are four independent, game-scoped optional capabilities<sup>G2</sup>.** Moving `ui-sound-design` onto base `game`, splitting `create-game-assets` into a capability, or grouping into mutually exclusive archetype bundles (`2d-web`, `3d-blender`) were rejected so base `game` stays stack-agnostic, any combination of 2D/3D/audio/Steam skills can be mixed in one repository, and none of the four leak onto non-game project types<sup> G7</sup>.
- **All four Blender skills (`blender-modeling`, `blender-rendering`, `orthographic-registration`, and `text-to-blender`) are bundled under one `blender` capability<sup>G2</sup>.** Splitting them into separate capabilities was rejected because the first three skills depend directly on `../text-to-blender/references/mcp-backends.md`.
- **The self-installing frontend design skill `pbakaus/impeccable` is excluded from `game` and all four game capabilities<sup>G2</sup>.** Including it on `game` or `pixijs` was rejected because `cli/tests/skills_manifest_test.rs` restricts `impeccable` to `WEB_PROJECT_TYPES` (`typescript:web`), keeping `SELF_INSTALLING_SKILLS` empty on `game`.

Not handled:

- Starter game source code, engine templates, build manifests<sup> G1</sup> (`package.json` or `Cargo.toml`), and a `justfile` or `docs/rules/game.md` are deliberately omitted to keep `game` stack-agnostic.
- `game` uses the unmodified base-layer<sup>G12</sup> `AGENTS.md` and `docs/skills.md` without adding a custom `scripts/skills` CLI wrapper (matching `rust:cli`, which also omits TypeScript's `scripts/skills/SkillsCli.ts`), and invokes `npx skills` and `./scripts/skills/update-skills.sh` directly rather than wrapping install and update in a `justfile`.
- Existing project types<sup> G7</sup> (`typescript:web`, `typescript:node`, and `rust:cli`), their capabilities<sup>G2</sup>, and `cli/src/` production code are unchanged.

<div style="page-break-before: always"></div>

## Appendix A. Manual testing

<small>

1. From the repository root, run the full Rust test suite and clippy checks with warnings denied:

   ```sh
   cargo test --manifest-path cli/Cargo.toml && cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings
   ```

   Confirm `game_template_test`, `real_templates_test`, `skills_manifest_test`, and `template_tokens_test` all pass with zero warnings.

2. Launch quickstarter interactively against this local checkout to verify the added project type<sup> G7</sup> and multi-select prompts (note: quickstarter clones the local checkout right after **Project name** so it can read the catalog; confirming past the capability<sup>G2</sup> multi-select composes<sup>G4</sup> the project and runs `npx skills add`, which requires internet access, so press Ctrl-C at the capability prompt if you only want to inspect the interactive flow):

   ```sh
   cargo run --manifest-path cli/Cargo.toml -- --repo . --dir /tmp/qs-game-interactive --no-git
   ```

   When prompted for **Project name**, type:

   > My Game

   When prompted for **What kind of project?**, confirm **Game - An empty, stack-agnostic video game repository pre-filled with game development agent skills.** appears fourth (after **Rust CLI**) and select it. Confirm no required single-choice prompt appears and the next prompt is **Anything else for your Game project?** listing **Blender (3D)**, **PixiJS (2D Web)**, **UI sound design (Web Audio)**, and **Steam publishing** in that order.

3. Scaffold a bare `game` project non-interactively (requires network access for `npx skills add`):

   ```sh
   rm -rf /tmp/qs-game-bare && cargo run --manifest-path cli/Cargo.toml -- --repo . --yes --no-git --name "Demo Game" --dir /tmp/qs-game-bare -p game
   ```

   Verify `/tmp/qs-game-bare/Demo Game` contains `AGENTS.md`, `README.md`, `.gitignore`, `docs/skills.md`, `scripts/skills/update-skills.sh`, and symlinks `CLAUDE.md` and `.cursor/rules/agents.mdc`, has neither `package.json` nor `Cargo.toml`, and leaves no unfilled `{{` tokens<sup>G13</sup>:

   ```sh
   ls -la "/tmp/qs-game-bare/Demo Game" "/tmp/qs-game-bare/Demo Game/docs" "/tmp/qs-game-bare/Demo Game/scripts/skills" "/tmp/qs-game-bare/Demo Game/.cursor/rules" && ! grep -rn --exclude-dir=.agents --exclude-dir=.claude '{{' "/tmp/qs-game-bare/Demo Game"
   ```

4. Scaffold a `game` project with all four capabilities<sup>G2</sup> selected simultaneously (requires network access for `npx skills add`):

   ```sh
   rm -rf /tmp/qs-game-full && cargo run --manifest-path cli/Cargo.toml -- --repo . --yes --no-git --name "Full Game" --dir /tmp/qs-game-full -p game -c blender,pixijs,ui-sound-design,steam
   ```

   Confirm the completion output names `Game + Blender (3D) + PixiJS (2D Web) + UI sound design (Web Audio) + Steam publishing` and prints `npx skills list` and `./scripts/skills/update-skills.sh` under **Next steps**.

5. Confirm game capabilities<sup>G2</sup> are rejected on non-game project types<sup> G7</sup>:

   ```sh
   cargo run --manifest-path cli/Cargo.toml -- --repo . --yes --no-git --name "Bad Combo" --dir /tmp/qs-game-bad -p rust:cli -c blender
   ```

   Confirm the command exits non-zero and prints `blender only fits a game project, and this one is rust:cli`.

6. Remove the temporary directories created during testing:

   ```sh
   rm -rf /tmp/qs-game-interactive /tmp/qs-game-bare /tmp/qs-game-full /tmp/qs-game-bad
   ```

</small>

<div style="page-break-before: always"></div>

## Appendix B. Glossary

<small>

| Term | Meaning |
| --- | --- |
| **G1** Build manifest (dependency manifest) | A project's package or build configuration file, such as `package.json` for TypeScript or `Cargo.toml` for Rust. Quickstarter merges manifest files across template layers<sup> G12</sup>, or skips merging when a project type<sup> G7</sup> ships none. |
| **G2** Capability | An optional or selectable add-on a user layers onto a project type<sup> G7</sup> during scaffolding, such as a router, TUI library, or game skill bundle. Each capability declares which project types it fits and which other capabilities it conflicts with in its `capability.json`. |
| **G3** Choice group | A set of mutually exclusive capabilities<sup>G2</sup> that fit the chosen project type<sup> G7</sup>, presented as a required single-select prompt during scaffolding. Capabilities that conflict with nothing are offered as optional multi-select extras instead. |
| **G4** Compose (composition) | Quickstarter's process for assembling a new project directory on disk from template layers<sup> G12</sup>. It overlays template files in layer order, merges any build manifest<sup> G1</sup>, and replaces `{{TOKEN}}` placeholders. |
| **G5** Language layer | A template layer<sup> G12</sup> under `templates/languages/<language>/` that holds files, tooling, and tokens<sup>G13</sup> shared by every project type<sup> G7</sup> using that programming language. When no directory matches a project type's `language` field, quickstarter skips this layer. |
| **G6** Manifest fragment | A partial `package.json` or `Cargo.toml` shipped by a capability<sup>G2</sup> to add dependencies or scripts to the generated project's build manifest<sup> G1</sup>. Composition<sup>G4</sup> fails if a capability ships a fragment that does not match the project type's<sup> G7</sup> manifest kind. |
| **G7** Project type | The primary template a user chooses at the **What kind of project?** prompt, such as `typescript:web`, `rust:cli`, or `game`. It determines the generated repository's starting files, build manifest<sup> G1</sup> (if any), and base set of agent skills. |
| **G8** Seam (seam line) | A line in a shared template file that holds only a `{{TOKEN}}` placeholder, declared as an empty string by the project type<sup> G7</sup> so a capability<sup>G2</sup> can insert content there. When left empty, token<sup>G13</sup> substitution deletes the entire line and its newline. |
| **G9** Self-installing skill | An agent skill that installs and updates through its own CLI package rather than `npx skills add`, such as `pbakaus/impeccable`. Quickstarter writes the list of selected self-installing skills into `scripts/skills/update-skills.sh` via the `SELF_INSTALLING_SKILLS` token<sup>G13</sup>. |
| **G10** Skill spec (spec) | The source identifier for one agent skill in `skills-manifest.json`, formatted as `owner/repo` or `owner/repo/path/to/skill`. Quickstarter passes each selected spec to `npx skills add` (or to the skill's own installer for a self-installing skill<sup> G9</sup>). |
| **G11** Tag | Either a project type<sup> G7</sup> or a capability<sup>G2</sup> discovered from `templates/`. Quickstarter uses the user's selected tag keys to look up which template layers<sup> G12</sup> to compose<sup>G4</sup> and which agent skills to install from `skills-manifest.json`. |
| **G12** Template layer (layer) | A directory of template files and optional metadata under `templates/` (base, language, shared, project type<sup> G7</sup>, or capability<sup>G2</sup>) that quickstarter copies into the generated project in order, with later layers overwriting earlier files of the same path. |
| **G13** Token (token substitution) | A `{{NAME}}` placeholder in template UTF-8 files that quickstarter replaces with values from the language layer<sup> G5</sup>, project type<sup> G7</sup>, capabilities<sup>G2</sup>, and built-in project names during composition<sup>G4</sup>. |

</small>
