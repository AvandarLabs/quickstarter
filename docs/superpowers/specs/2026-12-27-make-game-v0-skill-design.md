# `/make-game-v0` Skill Design Spec

## Goal

Add a bundled `make-game-v0` agent skill (`SKILL.md` plus `references/deliverables-and-ops.md`) to quickstarter's `game` project type so every newly scaffolded video game repository ships with an end-to-end, autonomous rapid game-building workflow for creating a fully playable local v0 game.

## Non-goals

- No Rust production CLI changes (`cli/src/` untouched).
- No changes to `skills-manifest.json` (`make-game-v0` is a bundled template skill tracked in Git, mirroring `cli-command-conventions`).
- No changes to non-game project types (`typescript:web`, `typescript:node`, `rust:cli`), except that `templates/base/files/.gitignore` carries harmless un-ignore entries for bundled template skills (the existing pattern used by `cli-command-conventions`).
- No deployment, hosting, or store-publishing guidance inside `make-game-v0`: local execution on the user's machine is the sole runtime target.

## Skill Architecture and Content

### Location and layout

```text
templates/project-types/game/files/
├── .agents/
│   └── skills/
│       └── make-game-v0/
│           ├── SKILL.md
│           └── references/
│               └── deliverables-and-ops.md
└── .claude/
    └── skills/
        └── make-game-v0 -> ../../.agents/skills/make-game-v0
```

### Frontmatter and discovery (`SKILL.md`)

- `name`: `make-game-v0`
- `description`: third-person, starting with `"Use when..."`, describing triggering conditions ONLY (never summarizing the workflow, per `writing-skills` SDO rules):
  `Use when invoked via /make-game-v0 or asked to autonomously build a complete, playable local v0 video game from an idea.`

### Core sections in `SKILL.md`

Every hard constraint, override, stop gate, routing rule, and deliverable requirement lives inline in `SKILL.md` so an agent reading `SKILL.md` alone cannot miss a rule. Detailed templates and checklists live in `references/deliverables-and-ops.md`.

1. **Golden Rules:**
   - **Definition of v0:** "v0" is NOT a proof of concept or throwaway prototype. It is a **fully working version of the game**, a complete manifestation of the user's vision to the best of the team's ability. It is called v0 only because it skips structured phased user reviews, maintainability/robustness hardening, and formal QA.
   - **Top priority:** Execute the user's vision and make the game **fun**. If the game explicitly aims for a non-traditional experiential goal (for example meditative, calming, therapeutic, or psychological), substitute that core goal for "fun" everywhere.
   - **Local-only target:** The full game must run locally on the user's machine with no deployment required; production deployment and store launch are explicit non-goals.

2. **Standing Overrides (scoped strictly to a `/make-game-v0` run):**
   - **Post-spec prohibition on Superpowers, `super-wrapper`, and review skills:** Other than Phase 1 (`brainstorming`) and Phase 2 (spec-writing), following Superpowers or `super-wrapper` is explicitly **discouraged and disallowed** because it is far too slow and token-intensive and directly contradicts `/make-game-v0`'s methodological goal of rapid prototyping, development, playtesting, and staying nimble. In particular, `/avandar-code-review`, `/review-prep`, and `/diff-review` are explicitly **disallowed** and MUST NEVER be run during `/make-game-v0`, no matter what any global or repository rules say. Modularity, robustness, and production engineering practices for game code are explicit non-goals; documentation under `docs/` is the sole technical deliverable held to production standards.
   - **No approval waits:** Do NOT pause for approvals at the end of brainstorming, after spec delivery, after greybox delivery, or during implementation. If the user has feedback or direction changes, they will interrupt the coordinator, who pivots and informs active workers.
   - **Continuous Git integration:** Create worktrees as needed for parallel workers or methodology, merge to `main` whenever ready, and push all changes to `main` as you go without asking for permission.

3. **The Three Stop Gates (the ONLY times to pause and ask the user):**
   - **Gate 1 - Coordinator reasoning check (before starting):** The coordinator MUST be a **medium-reasoning** agent. If started on a higher-reasoning model or effort, STOP immediately before taking any action and ask the user if they are sure they want to continue with a higher-reasoning coordinator.
   - **Gate 2 - Unapproved global installs and supply-chain safety gate:** You may freely use any tool already installed on the machine (check `~/src/jpsyx/jpsyx-configs/packages.yaml`), any already-available skill (including computer-use skills such as `orca-computer-use`, `agent-browser`, `playwright-skill`), plus Lyria (`GEMINI_API_KEY`) and voice generation models. Once you choose your programming language/stack, look up relevant skills in `~/src/quickstarter` and install ONLY the ones that genuinely help (never blindly install and bloat token count), and delete/prune unused repo skills once your stack and tools are locked in (reinstall later if needed). **Repo-local installs need NO permission:** any new tool, skill, binary, package, software, or MCP server installed strictly locally for this repo is pre-authorized, subject to a **Supply-Chain Time Gate** (minimum 7-day / `10080`-minute release age, e.g. `pnpm` `minimumReleaseAge: 10080`, 30-day minimum repo age for newly created non-official projects, plus provenance/sketchiness audit and lockfile pinning). **MCP servers MUST be repo-local only** (never global). STOP and ask permission ONLY for **global** installs not already on this computer or in `~/src/quickstarter`, or if a needed local tool fails the supply-chain time gate or looks sketchy.
   - **Gate 3 - Exhausted automatic fallback ladder (Antigravity >= 95%):** Run `agent-usage --threshold 95` every hour. Automatic one-way fallback moves down `Claude -> Codex -> Antigravity` without stopping when Claude or Codex reaches >= 95% (see Frontend Fallback Ladder below). ONLY when **Antigravity** (the final automatic fallback) reaches >= 95%, STOP dispatching new workers, inform the user, and recommend a remaining frontend based on `agent-usage` headroom: **Muse** or **Grok Build** for continued full coordination, or **Copilot (with Fusion)** only for targeted high-value tasks (powerful, but usage depletes very fast). If the user agrees, perform `/handoff` and move all active workers to the chosen frontend as the new coordinator.
   - **Post-brainstorming silence rule:** Once Phase 1 brainstorming Q&A finishes, ask the user NO further questions except Gates 2 and 3 above.

4. **Orchestration, Model Routing, and Frontend Fallback Ladder:**
   - Spawn subagents or `/orchestration` workers freely; match reasoning tier to task complexity (extra-high for creative direction, spec writing, and hard architecture/systems; medium/high for core building and modeling/audio; lower reasoning for playtesting, simple fixes, and monitoring).
   - Use knowledge of your own frontend and model classes; whenever unsure which model fits a task, run `/help-me-pick-a-model`.
   - **Same-frontend default:** Keep all `/orchestration` workers on the coordinator's current frontend (Claude, Codex, Antigravity, etc.).
   - **Built-in Gemini media exception:** While coordinating on Claude or Codex, tasks requiring strong video-watching or sound-listening capabilities may always dispatch Gemini agents on **Antigravity** via `/orchestration`. Only dispatch other frontends if the user explicitly overrides the same-frontend rule.
   - **One-way automatic fallback ladder (`Claude -> Codex -> Antigravity`):**
     - Check `agent-usage --threshold 95` every hour.
     - On **Claude >= 95%**: stop dispatching new Claude workers, automatically hand off coordinator + migrate all active workers to **Codex**, briefly inform the user, and keep working without waiting.
     - On **Codex >= 95%**: stop dispatching new Codex workers, automatically hand off coordinator + migrate all active workers to **Antigravity** (which now becomes the main frontend for all work, not only video/sound), briefly inform the user, and keep working without waiting.
     - **Never climb up the ladder automatically:** A run starting on Codex may fall back only to Antigravity (never climb up to Claude), and a run on Antigravity may never climb up to Codex or Claude, even if a higher-priority frontend has abundant headroom. Climbing up is allowed ONLY if the user explicitly interrupts and states both that you are allowed to climb up and that you should do so.
     - **Terminal stop at Antigravity >= 95%:** Trigger Gate 3 above (stop dispatching, recommend Muse, Grok Build, or targeted-only Copilot with Fusion, and wait for user direction).
   - **Global API keys (specialized model jobs ONLY, NEVER development):** Global keys include `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPEN_ROUTER_API_KEY`, and others listed safely (masked) via `jpsyx keys list`. Agents may call any API for which a key exists and may copy needed keys silently into gitignored `.env.local` via CLI redirection, but MUST NEVER read, print, or output secret values into the conversation (`cat .env.local`, `echo $KEY`, bare `jpsyx keys get`). API keys are strictly forbidden as usage replacements for coding/development and are permitted EXCLUSIVELY for targeted specialized model jobs (such as Lyria music, OpenRouter dialogue/narrative models, Anthropic storytelling passes, voice/image models), using `/help-me-pick-a-model` when unsure. For Gemini tasks Antigravity supports, prefer Antigravity via `/orchestration` first.

5. **End-to-End Execution Phases:**
   - **Phase 1 - Brainstorming (Superpowers `brainstorming`):** Dispatch a **separate extra-high reasoning agent** explicitly given the persona of an **expert storyteller and video game creative director**. Reference the repo's installed game skills (`games-agency-as-art`, `game-feel`, `create-game-assets`, and any capability skills) to ask targeted questions about mechanics, game feel, and **especially the story**, offering active creative suggestions to flesh out the idea. When Q&A finishes, proceed directly to Phase 2 without waiting for sign-off.
   - **Phase 2 - Spec, Narrative, and Storyboards:** Dispatch **another separate extra-high reasoning agent** with the same expert storyteller + video game creative director persona **plus** project management and technical writing expertise. Deliver three components together: (1) product and game design spec, (2) full game narrative, and (3) storyboards. Save to `docs/` and Artifact Viewer (`art`), then move straight into Phase 3 without waiting for approval.
   - **Phase 3 - Rapid Build to Greybox and `v0.1`, Grounded Research, and Docs:**
     - Complete freedom over language, game engine, 3D/sprite tools, audio tools (Blender, Audacity, Lyria, voice models).
     - Use `/deep-research` whenever the game draws on real geography, mythologies, cultures, history, societies, or social contexts, or when uncertain about gameplay/player preferences. Save every research report to both `docs/` and Artifact Viewer (`art add --kind research`).
     - Build a **1-line version-selectable CLI** from the start (`just`/`pnpm` if community-standard for the chosen stack, else a dedicated `game` CLI with `game run [version]`, `game restart`, `game killall`, plus playtest helpers for jumping to levels or setting state/settings). Users must never open multiple terminals or run multi-step commands, and MUST be able to launch `greybox`, `v0.1`, `v0.2`, ..., `v0.6` individually at any time.
     - Deliver an **early playable greyboxed version (`greybox`)** as soon as the core loop runs (never hold it until the end), then complete the full playable **`v0.1`** build. For `greybox`, any intermediate playable level, and `v0.1`, publish a concise Artifact Viewer report (`art add --kind report`, bullets/tables only, no long prose) listing exact 1-line run commands, what works, and what does not work yet; continue building without waiting for feedback.
     - Maintain production-grade `docs/` continuously: `docs/decisions.md` (running decision log of ALL technical, artistic, narrative, audio, and UX decisions with rejected alternatives and edification-oriented rationale explaining why each language, game engine, framework, and tool was chosen over alternatives), `docs/assets.md` (catalog of every created asset with embedded images/screenshots or relative audio paths, plus the exact tool stack and how each asset was generated and processed), version changelogs, and `docs/architecture.md`.
     - Push changes to `main` continuously; check `agent-usage --threshold 95` hourly and follow the fallback ladder.
   - **Phase 4 - Five Playtest-and-Improve Iterations (`v0.1` -> `v0.6`):**
     - Starting from `v0.1`, run **five full playtest-and-improve rounds**, producing **`v0.2`**, **`v0.3`**, **`v0.4`**, **`v0.5`**, and **`v0.6`**.
     - Conduct ALL playtesting autonomously with computer-use skills (`orca-computer-use`, `agent-browser`, etc.) on **lower-reasoning agents** (using Antigravity Gemini when visually/aurally judging gameplay video or sound).
     - Choose and adapt the playtesting methodology for each round (single agent/subagent, multiple parallel agents, or distinct player personas such as newcomer, explorer, combat/mechanics critic, visual/audio reviewer).
     - After each round: (1) compile a structured report of recommendations and improvements across any area (narrative, sound, visuals, modeling, mechanics, feel, UX), (2) implement the improvements and tag/snapshot the new launchable version (`v0.2`..`v0.6`), (3) save the version changelog/report in `docs/` AND publish it to Artifact Viewer (`art add --kind report`) with the exact 1-line launch command and what changed, and (4) notify the user that the new iteration is ready without waiting for feedback before starting the next round.
   - **Phase 5 - Final Tester Distribution Package (delivered alongside `v0.6`):**
     - Verify every milestone version (`greybox`, `v0.1`, `v0.2`, `v0.3`, `v0.4`, `v0.5`, `v0.6`) remains cleanly launchable via the 1-line CLI and has a readable changelog/report of what changed.
     - Deliver the human-tester distribution package (saved in repo + Artifact Viewer where appropriate): user manual, game cover art, capsule art, and refined character/world/narrative/storyboard artistic dossier.
     - Publish final playable Artifact Viewer report with exact 1-line commands for all versions and verification summary.

6. **Rationalization Table and Red Flags:**
   - Populated and hardened from `writing-skills` RED-GREEN-REFACTOR baseline pressure testing (targeting high-reasoning coordinator inertia, "just a prototype" shortcutting, waiting for spec/greybox approval, slipping into Superpowers/super-wrapper post-spec rituals, skipping decision-log docs, cross-frontend drift, multi-terminal launch instructions, and skipped `agent-usage` checks).

### Companion Reference (`references/deliverables-and-ops.md`)

Contains concise, copy-ready contracts referenced from `SKILL.md`:
- Spec, Narrative, and Storyboard package structure
- Intermediate Playable Milestone and Playtest Iteration Report template (table/bullet format: 1-line launch command, what changed, what works, what does not work yet, playtest methodology and recommendations)
- `docs/` Running Decision Log table format, Version Changelogs (`docs/versions/`), and Architecture doc checklist
- One-line Version-Selectable Game CLI command matrix (`run [greybox|v0.1..v0.6]`, `versions`, `changelog <version>`, `restart`, `killall`, level/state flags) and local version-preservation pattern
- Final Human-Tester Distribution Package checklist (manual, cover art, capsule art, refined character/narrative/storyboard dossier)
- Hourly `agent-usage --threshold 95` check, one-way `Claude -> Codex -> Antigravity` automatic fallback ladder, never-climb-up rule, and terminal Antigravity >= 95% `/handoff` checklist (Muse, Grok Build, targeted-only Copilot with Fusion)

## Quickstarter Template Integration

1. **Bundle the skill in `game`:** Add `templates/project-types/game/files/.agents/skills/make-game-v0/{SKILL.md,references/deliverables-and-ops.md}` and relative symlink `templates/project-types/game/files/.claude/skills/make-game-v0 -> ../../.agents/skills/make-game-v0`.
2. **Link in `game` project rules (`templates/project-types/game/project-type.json`):** Update `PROJECT_TYPE_RULES` to point to `.agents/skills/make-game-v0/SKILL.md` for building a full local playable v0.
3. **Un-ignore in `templates/base/files/.gitignore`:** Add `!/.agents/skills/make-game-v0/` and `!/.claude/skills/make-game-v0` right beside the `cli-command-conventions` exceptions, updating the comment to cover bundled template skills.
4. **Update `templates/base/files/docs/skills.md`:** Update "What git tracks" to note that templates with bundled skills (`cli-command-conventions` on CLI templates, `make-game-v0` on `game`) track those directories in `.agents/skills/` and their `.claude/skills/` links in Git.
5. **Update integration tests (`cli/tests/game_template_test.rs` and `cli/tests/real_templates_test.rs`):**
   - Update `the_game_project_type_composes_bare_and_without_a_manifest` (previously asserting `!.agents` exists) and add a dedicated test verifying `game` bundles `.agents/skills/make-game-v0/{SKILL.md,references/deliverables-and-ops.md}`, preserves the `.claude/skills/make-game-v0` symlink, references it in `AGENTS.md`, un-ignores it in `.gitignore`, does NOT bundle `cli-command-conventions`, and that non-game project types (`typescript:web`, `typescript:node`, `rust:cli`) do NOT receive `make-game-v0`.
6. **Update scaffolder docs (`docs/scaffolder.md` and `AGENTS.md`):** Document the bundled `make-game-v0` skill alongside `cli-command-conventions`.

## Skill-TDD Verification Plan (`writing-skills`)

Before authoring `SKILL.md` or `references/deliverables-and-ops.md`, follow `writing-skills` RED-GREEN-REFACTOR:

1. **RED (Baseline without skill):** Run 3 realistic multi-pressure scenarios against fresh subagents (without `make-game-v0` loaded) testing:
   - Scenario 1: Coordinator started on high/xhigh reasoning asked to build a game v0 quickly (tests coordinator reasoning stop gate, full-game vs prototype definition, separate XHigh brainstorm/spec personas, no post-spec approval wait, and skipping post-spec Superpowers rituals).
   - Scenario 2: Mid-build pressure with an unapproved external tool temptation, cross-frontend temptation, multi-terminal server+client setup, and temptation to skip `docs/` decision logs and wait for greybox feedback.
   - Scenario 3: Long-running session hitting 96% frontend usage while needing audio/video review and cultural/mythological worldbuilding (tests `agent-usage` >= 95% stop-and-handoff gate, Antigravity Gemini media exception + `GEMINI_API_KEY` fallback rule, `/deep-research` + Artifact Viewer persistence, and final tester package deliverables).
2. **GREEN (Author minimal skill + companion reference):** Write `SKILL.md` and `references/deliverables-and-ops.md` directly countering observed baseline failures using matched guidance forms (prohibitions + rationalization table for discipline failures; positive recipes/contracts for output shapes; observable conditionals for gates). Re-run all 3 scenarios WITH the skill and confirm full compliance.
3. **REFACTOR (Close loopholes):** Address any surviving edge-case rationalizations observed in GREEN and re-verify.
4. **Repository verification:** Run `cargo test --manifest-path cli/Cargo.toml` and `cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings`, confirm zero em dashes and zero personal absolute paths.

## Decisions

| ID and scope | Question and options | Recommended and why | User chose | Rejected alternatives | Followed recommendation? | Rationale and impact |
| --- | --- | --- | --- | --- | --- | --- |
| F1, skill hosting | Where should `make-game-v0` live and how should `game` repos receive it? Options: (1) Bundle in `quickstarter` under `templates/project-types/game/files/.agents/skills/make-game-v0/`; (2) Host in `jpsyx/agent-skills` and add to `skills-manifest.json` under `projectTypes.game`; (3) Personal global skill in `jpsyx-configs`. | Option 1: self-contained in `quickstarter`, matches `cli-command-conventions`, needs no cross-repo publish before scaffolding works. | Option 1: bundle in `quickstarter` (`templates/project-types/game/files/.agents/skills/make-game-v0/`). | Option 2 (`jpsyx/agent-skills` + `skills-manifest.json`); Option 3 (personal global skill in `jpsyx-configs`). | Yes | Skill ships directly inside `templates/project-types/game/files/` with `.claude/skills/make-game-v0` link and `.gitignore` exception. |
| G1, skill layout | Which skill layout and `.gitignore` wiring to use? Options: (A) Focused `SKILL.md` + 1 companion `references/deliverables-and-ops.md`, un-ignore in `base/.gitignore`; (B) Single self-contained `SKILL.md`, un-ignore in `base/.gitignore`; (C) Multi-file phase split + new `.gitignore` seam across all project types. | Approach A: keeps hard gates crisp in `SKILL.md`, templates clean in one companion file, and mirrors `cli-command-conventions` cleanly. | Approach A: `SKILL.md` + `references/deliverables-and-ops.md`, bundled in `game`. | Approach B (single self-contained `SKILL.md`); Approach C (multi-file phase split + new `.gitignore` seam). | Yes | Establishes the two-file skill structure and keeps existing non-game `project-type.json` files untouched. |
| H1, spec approval | Approve the `/make-game-v0` Skill Design Spec before writing the implementation plan and running skill-TDD? Options: approve spec and proceed to planning and implementation; hold for spec edits. | Approve spec and proceed: every requirement, stop gate, standing override, and quickstarter wiring detail passed self-review cleanly. | Approve spec and proceed to planning and implementation. | Hold for spec edits. | Yes | Spec frozen as baseline for planning, skill-TDD, and quickstarter template integration. |
| H2, scope expansion (user-initiated) | User added two requirements mid-run: (1) call the first complete game `v0.1` and run 5 autonomous computer-use playtest-and-improve rounds (`v0.2` through `v0.6`) with flexible methodology, versioned reports, and 1-line CLI launch of `greybox` and every `v0.x`; (2) replace the hard 95% stop on Claude/Codex with an automatic one-way `Claude -> Codex -> Antigravity` fallback ladder (never climb up without explicit user interrupt + instruction; hard stop only at Antigravity >= 95% recommending Muse, Grok Build, or targeted-only Copilot with Fusion). | N/A (direct user requirement) | Adopt both updates directly into `make-game-v0` spec, plan, skill files, and skill-TDD scenarios. | N/A | N/A | Expands Phase 4 into 5 versioned playtest iterations (`v0.1` -> `v0.6`) and refines Gate 3 into a one-way automatic fallback ladder with a terminal stop at Antigravity >= 95%. |
| H3, anti-Superpowers prohibition (user-initiated) | User clarified that post-spec Superpowers and `super-wrapper` are explicitly NOT encouraged and disallowed (too slow and token-intensive for nimble rapid prototyping/development/playtesting), and that `/avandar-code-review` and `/review-prep` must NEVER run during `/make-game-v0` regardless of global or repo rules. | N/A (direct user requirement) | Strengthened Standing Overrides, Rationalization Table, and Red Flags in `SKILL.md` and updated the spec to explicitly forbid post-spec Superpowers, `super-wrapper`, `/avandar-code-review`, and `/review-prep`. | N/A | N/A | Eliminates any ambiguity or authority-pressure loophole around post-spec workflow and review skills during `/make-game-v0`. |
| H4, assets log, skill pruning, local MCP/installs, time gate (user-initiated) | User added five refinements: (1) log every created asset in `docs/` with embedded images/screenshots or audio paths plus exact generation stack/how-to, and explain why each language/engine/framework/tool was chosen over alternatives; (2) selectively install helpful language skills from `~/src/quickstarter` without bloating tokens; (3) prune unused skills once stack/tools are chosen; (4) allow repo-local MCP servers (never global) and allow any repo-local install without permission (permission required only for global installs); (5) add a pnpm-style supply-chain time gate (7-day release age / `minimumReleaseAge: 10080`, 30-day new-project age, provenance check) to block too-recent or sketchy installs. | N/A (direct user requirement) | Updated `SKILL.md`, `references/deliverables-and-ops.md`, and this spec with all five refinements, refined Gate 2, and added targeted GREEN verification. | N/A | N/A | Keeps token usage lean, makes `docs/` genuinely educational for the user, unlocks fast repo-local tooling/MCPs, and guards open local installs with a concrete supply-chain cooldown gate. |
| H5, branch integration (user-initiated) | User instructed to merge `feat/make-game-v0-skill` to `main` and push while `/review-prep` was still in progress. | N/A (direct user instruction) | Stopped `/review-prep`, skipped walkthrough deliverable, merged `feat/make-game-v0-skill` into `main`, pushed `main` to `origin`, and cleaned up the worktree and branch. | Wait for `/review-prep` walkthrough to finish before merging. | N/A | Ships `/make-game-v0` live to `origin/main` immediately; `/avandar-code-review` and all 242 tests + clippy passed beforehand. |
| H6, global API keys and secret hygiene (user-initiated) | User added rules for global API keys (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPEN_ROUTER_API_KEY`, plus `jpsyx keys list`), silent copying into `.env.local` (never reading/printing key values into conversation), permitting any keyed API exclusively for specialized model jobs (using `/help-me-pick-a-model` when unsure), and strictly forbidding API keys as usage replacements for development. | N/A (direct user requirement) | Updated `SKILL.md`, `references/deliverables-and-ops.md`, and this spec on `feat/make-game-v0-api-keys` with RED/GREEN skill verification. | N/A | N/A | Unlocks specialized multi-provider APIs for game content/assets while preventing secret leaks in transcripts and preventing subscription-bypass coding spend. |
| I1, branch integration | How to integrate `feat/make-game-v0-api-keys`? Options: merge into `main`, push to `origin`, and clean up worktree; merge locally only; keep worktree for review. | Merge into `main`, push to `origin`, and clean up worktree: small verified Markdown-only skill update passing RED/GREEN skill-TDD and all 242 Rust tests. | Merge `feat/make-game-v0-api-keys` into `main`, push to `origin`, and clean up worktree. | Merge locally into `main` only; keep worktree for review first. | Yes | Ships H6 API-key and secret-hygiene rules live to `origin/main` and cleans up the worktree. |
