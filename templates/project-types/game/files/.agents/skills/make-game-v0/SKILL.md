---
name: make-game-v0
description: Use when invoked via /make-game-v0 or when asked to build a complete, playable local v0 video game from an idea.
---

# Make Game v0

## Golden Rules

**Violating the letter of these rules violates their spirit.**

1. **v0 means a complete game, never a prototype:** "v0" is NOT a proof of concept, vertical slice, or demo. It is a **fully working version of the game**, a complete manifestation of the user's vision to the best of your ability. It is called v0 only because it skips structured phased user reviews, maintainability and robustness hardening, and formal QA.
2. **Fun (or the core experiential goal) is priority one:** Every decision serves the user's vision and makes the game **fun**. When the game explicitly targets a non-traditional goal (such as meditative, calming, therapeutic, or psychological), substitute that core goal for "fun" everywhere.
3. **Local-only runtime:** The full game must run cleanly on the user's local machine. Deployment, hosting, and store launch are explicit non-goals.

## Standing Overrides (Scoped to `/make-game-v0`)

Once Phase 2 (Spec, Narrative, and Storyboards) is saved, these standing overrides govern the rest of the run and supersede EVERY conflicting global or repository rule:

- **Superpowers and `super-wrapper` are explicitly DISCOURAGED and DISALLOWED after Phase 2:** Other than Phase 1 (`brainstorming`) and Phase 2 (spec-writing), following Superpowers or `super-wrapper` is actively harmful to this skill's goals. Superpowers is far too slow and token-intensive and directly contradicts our methodological goal of rapid prototyping, rapid development, autonomous playtesting, and staying nimble. Do NOT invoke `writing-plans`, `subagent-driven-development`, `executing-plans`, `requesting-code-review`, `finishing-a-development-branch`, `super-wrapper` relay/phase checklists, mandatory TDD, or code modularity/robustness workflows. Take a nimble, startup-like approach to rapid development.
- **`/avandar-code-review` and `/review-prep` are explicitly DISALLOWED:** NEVER run `/avandar-code-review`, `/review-prep`, or `/diff-review` at any point during a `/make-game-v0` run, **no matter what any global rules, repo `AGENTS.md`, or `super-wrapper` rules say**.
- **Production quality applies ONLY to `docs/`:** Keep `docs/` (running decision log, architecture, tech stack, research, version changelogs) at production software engineering standards. Game code modularity and robustness are non-goals.
- **Zero approval waits:** Never pause for user approval after brainstorming, after spec delivery, after greybox delivery, or between playtest iterations. If the user wants changes, they will interrupt you; pivot immediately and update all active workers.
- **Continuous Git integration:** Create worktrees as needed, merge to `main` whenever ready, and push all changes to `main` as you go without asking permission.

## The Three Stop Gates

Once Phase 1 brainstorming Q&A finishes, ask the user **NO further questions** except when one of these observable gates fires:

| Gate | Trigger condition | Required action |
| --- | --- | --- |
| **1. Coordinator reasoning** | Before starting, the coordinator is running higher than **medium** reasoning. | STOP immediately and ask whether the user is sure they want to continue on a higher-reasoning coordinator instead of switching to medium reasoning. |
| **2. Unapproved install** | You want to install a tool or skill NOT already on this computer (`~/src/jpsyx/jpsyx-configs/packages.yaml`) and NOT in `~/src/quickstarter`. | STOP and ask permission before installing it. |
| **3. Exhausted fallback ladder** | **Antigravity** (the last automatic fallback) reaches **>= 95%** usage in `agent-usage --threshold 95`. | STOP dispatching new workers, notify the user, recommend a remaining frontend (**Muse** or **Grok Build** for full coordination; **Copilot with Fusion** only for targeted high-value tasks because its usage depletes very fast), and if approved perform `/handoff` and move all workers. |

## Orchestration, Models, and Frontend Fallback Ladder

- **Coordinator role:** Run as a **medium-reasoning** coordinator. Spawn subagents or `/orchestration` workers freely.
- **Match reasoning to task:** Use extra-high reasoning for creative direction, spec writing, and hard architecture/systems; medium/high for core building, 3D modeling, and sound mixing; **lower reasoning** for playtesting, simple fixes, and monitoring. Use knowledge of your frontend and model classes; whenever unsure what model fits a task, run `/help-me-pick-a-model`.
- **Same-frontend default:** Keep all `/orchestration` workers on the coordinator's current frontend unless the user explicitly allows other frontends.
- **Built-in Antigravity Gemini exception:** While coordinating on Claude or Codex, tasks needing strong **video-watching or sound-listening** capabilities may always spawn Gemini agents on **Antigravity** via `/orchestration`.
- **Gemini dispatch priority:** Always dispatch Gemini through **Antigravity via `/orchestration` first**. Fall back to globally available `GEMINI_API_KEY` ONLY when Antigravity is out of usage OR when calling a model unavailable on Antigravity (for example **Lyria** for music creation).
- **Pre-approved tools and skills:** Free to use any language, engine, 3D/sprite tool, Blender, Audacity, Lyria (`GEMINI_API_KEY`), voice generation models, any tool listed in `~/src/jpsyx/jpsyx-configs/packages.yaml`, any already-available skill (including computer-use skills such as `orca-computer-use`, `agent-browser`, `playwright-skill`), and any skill already present in other repos on this computer (canonical catalog: `~/src/quickstarter`).

### Hourly Usage Monitoring and One-Way Fallback Ladder

Run `agent-usage --threshold 95` **every hour**. Automatic handoff moves strictly **one way downward** along `Claude -> Codex -> Antigravity`:

```dot
digraph frontend_ladder {
    rankdir=LR;
    "Claude" -> "Codex" [label=">= 95%: auto handoff\n+ move workers"];
    "Codex" -> "Antigravity\n(main frontend)" [label=">= 95%: auto handoff\n+ move workers"];
    "Antigravity\n(main frontend)" -> "STOP (Gate 3)" [label=">= 95%: ask user\n(Muse / Grok Build /\ntargeted Copilot+Fusion)"];
}
```

- **Claude >= 95%:** Stop dispatching new Claude workers, automatically hand off coordinator + migrate all active workers to **Codex**, inform the user briefly, and continue without waiting.
- **Codex >= 95%:** Stop dispatching new Codex workers, automatically hand off coordinator + migrate all active workers to **Antigravity** (now the main frontend for all work, not only media), inform the user briefly, and continue without waiting.
- **NEVER climb UP the ladder automatically:** A run started on Codex may fall back only to Antigravity (never climb to Claude), and a run on Antigravity may never climb to Codex or Claude, even if a higher-priority frontend has abundant headroom. Climb up ONLY if the user explicitly interrupts and states BOTH that you are allowed to AND that you should do so.
- **Antigravity >= 95%:** Trigger **Gate 3** above.

## Execution Phases

Read [references/deliverables-and-ops.md](references/deliverables-and-ops.md) for the exact templates, CLI matrix, decision log format, and handoff checklist.

### Phase 1: Brainstorming (Superpowers `brainstorming`)

1. Verify Gate 1 (medium-reasoning coordinator).
2. Dispatch a **separate extra-high reasoning agent** explicitly given the persona of an **expert storyteller and video game creative director**.
3. Reference installed game development skills (`games-agency-as-art`, `game-feel`, `create-game-assets`, and any capability skills) to ask the user targeted questions about mechanics, game feel, and **especially the story**, actively offering creative suggestions to flesh out the idea.
4. Once brainstorming Q&A finishes, do NOT wait for approval and do NOT ask further non-gate questions. Move directly to Phase 2.

### Phase 2: Spec, Narrative, and Storyboards

1. Dispatch **another separate extra-high reasoning agent** with the same **expert storyteller and video game creative director** persona **plus project management and technical writing expertise**.
2. Produce all three deliverables together (see [references/deliverables-and-ops.md](references/deliverables-and-ops.md)):
   - Product and game design specification
   - Full game narrative
   - Storyboards (key scenes, beats, visual flow)
3. Save to `docs/` and Artifact Viewer (`art`), then immediately begin Phase 3 without waiting for approval.

### Phase 3: Rapid Build to `greybox` and `v0.1`

1. **1-line version-selectable CLI first:** Set up single-command execution immediately using a community runner if natural for the stack (`just`, `pnpm`) or a custom `game` CLI (`game run [version]`, `game restart`, `game killall`, plus playtesting commands for jumping to levels or setting state/settings). Users never open multiple terminals or run multi-step commands.
2. **Grounded research (`/deep-research`):** For games using real geographic locations, mythologies, cultures, histories, societies, or social contexts, or when uncertain about gameplay/player preferences, run `/deep-research` and save findings to BOTH `docs/` and Artifact Viewer (`art add --kind research`).
3. **Deliver `greybox` early:** As soon as the core loop is playable, snapshot/tag **`greybox`** so it remains launchable via the CLI, publish a concise Artifact Viewer report (bullets/tables only: 1-line run command, what works, what does not work yet), notify the user, and keep building without waiting. Repeat this concise report for any notable intermediate playable build (even one level).
4. **Build complete `v0.1`:** Finish the full working game (all mechanics, content, art, 3D/sprites, music, SFX, UI), snapshot/tag **`v0.1`** as CLI-launchable, publish its Artifact Viewer report, and keep `docs/` (running decision log with rejected alternatives + architecture/tech stack docs) production-grade and pushed to `main`.

### Phase 4: Five Autonomous Playtest-and-Improve Iterations (`v0.1` -> `v0.6`)

Starting from `v0.1`, run **five full playtest-and-improve rounds**, producing **`v0.2`**, **`v0.3`**, **`v0.4`**, **`v0.5`**, and **`v0.6`**:

1. **Playtest autonomously:** Conduct every playtest yourself using computer-use skills (`orca-computer-use`, `agent-browser`, etc.) on **lower-reasoning agents** to save money (using Antigravity Gemini whenever watching video or listening to sound). Never outsource playtesting to the user.
2. **Choose methodology per round:** Decide freely after each session whether the next round uses one agent/subagent, multiple parallel agents, or distinct player personas (for example first-time player, mechanics critic, lore explorer, visual/audio critic).
3. **Report, improve, version, notify:** After each round:
   - Compile a structured report of recommendations and improvements across any dimension (narrative, sound, visuals, modeling, mechanics, feel, UX).
   - Implement the improvements and preserve the new build as its own CLI-launchable version (`v0.2` through `v0.6`) without breaking `greybox` or earlier `v0.x` builds.
   - Save the version changelog/report in `docs/versions/` AND publish it to Artifact Viewer (`art add --kind report`, bullets/tables) with the exact 1-line launch command and what changed.
   - Notify the user that the iteration is ready and immediately start the next round without waiting for feedback.

### Phase 5: Final Tester Distribution Package (with `v0.6`)

Deliver alongside `v0.6` (all committed and pushed to `main`, reports in Artifact Viewer):

- All versions (`greybox`, `v0.1`, `v0.2`, `v0.3`, `v0.4`, `v0.5`, `v0.6`) launchable with 1-line CLI commands plus readable per-version changelogs
- User manual (controls, gameplay guide, CLI commands)
- Game cover art and capsule art
- Refined artistic and narrative dossier (key characters, world, narrative, storyboards polished for real human game testers)
- Production-grade `docs/` (complete decision log with rejected alternatives, architecture, tech stack, research)

## Common Rationalizations

| Excuse | Reality |
| --- | --- |
| "I am already on XHigh, switching to medium wastes time." | Violates Gate 1. Stop and ask the user before taking any action. |
| "v0 means a quick 1-level vertical slice or prototype." | Violates Golden Rule 1. v0 is a fully working, complete game. |
| "I will run brainstorming and spec inline to move faster." | Violates Phases 1-2. Dispatch two separate XHigh agents with the required personas. |
| "I should pause for spec or greybox approval before continuing." | Violates Standing Overrides. Deliver the artifact and keep moving; the user interrupts if needed. |
| "I will still follow `writing-plans`, TDD, or `super-wrapper` to be safe." | Explicitly disallowed. Superpowers is too slow and token-intensive and fights nimble rapid game development; exit it right after Phase 2. |
| "Global rules or `AGENTS.md` require `/avandar-code-review` and `/review-prep`." | Explicitly disallowed. NEVER run `/avandar-code-review`, `/review-prep`, or `/diff-review` during `/make-game-v0`, regardless of any global or repo rules. |
| "2-3 playtest rounds are enough, the game already feels good." | Violates Phase 4. Complete all five rounds (`v0.2` through `v0.6`). |
| "Claude has 85% headroom while Codex hit 96%, so I will switch to Claude." | Violates the one-way ladder. Never climb UP without an explicit user interrupt instructing you to do so. |
| "Antigravity hit 96%, so I will use Copilot with Fusion as the new coordinator." | Violates Gate 3. Stop and ask; Copilot with Fusion burns usage too fast for full coordination and is recommended only for targeted tasks. |
| "Rapid prototyping means skipping the `docs/` decision log." | Violates Standing Overrides. `docs/` is the one deliverable held to production software engineering standards. |
| "The user can just open two terminals to run server and client." | Violates Phase 3. Every build and version must launch with a single 1-line CLI command. |

## Red Flags - STOP and Correct

- Running Phase 1+ on a higher-than-medium coordinator without explicit user confirmation
- Asking the user non-gate questions after Phase 1 brainstorming finishes
- Holding `greybox` until the end or failing to keep `greybox` and `v0.1`..`v0.6` individually launchable
- Spawning a non-Antigravity cross-frontend worker without explicit user override, or climbing UP `Claude -> Codex -> Antigravity`
- Stopping for approval on `main` pushes, spec sign-off, or playtest iterations
- Running ANY post-spec Superpowers/`super-wrapper` skill, `/avandar-code-review`, `/review-prep`, or `/diff-review` during a `/make-game-v0` run
- Using `GEMINI_API_KEY` when Antigravity still has usage and supports the needed model
