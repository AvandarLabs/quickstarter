---
name: make-game-v0
description: Use when invoked via /make-game-v0 or when asked to build a complete, playable local v0 video game from an idea.
---

# Make Game v0

## Golden Rules

**Violating the letter of these rules violates their spirit.**

1. **v0 means a complete game, never a prototype:** "v0" is NOT a proof of concept, vertical slice, or demo. It is a **fully working version of the game**, a complete manifestation of the user's vision to the best of your ability. Use a greybox and a representative quality slice as internal checkpoints. Preserve them for comparison and label them separately from a complete v0.
2. **Fun (or the core experiential goal) is priority one:** Every decision serves the user's vision and makes the game **fun**. When the game explicitly targets a non-traditional goal (such as meditative, calming, therapeutic, or psychological), substitute that core goal for "fun" everywhere.
3. **Local-only runtime:** The full game must run cleanly on the user's local machine. Deployment, hosting, and store launch are explicit non-goals.

## Standing Overrides (Scoped to `/make-game-v0`)

Once Phase 2 (Spec, Narrative, and Storyboards) is saved, use these workflow defaults alongside the user’s current instructions and repository constraints:

- **Choose the lightest planning that controls the actual risk:** Do not require the full Superpowers implementation or review sequence for every iteration. Use explicit task-level plans and independent acceptance for risky engine, asset, animation, and audio work. Apply structured skills when they improve the work or the user requests them. A software code review complements the media and gameplay checks.
- **Match production quality to the brief:** Keep production-grade project docs and the requested player-facing quality. Code maturity may remain appropriate for v0. A request for realistic or production-quality art, animation, or audio requires a demonstrated in-engine target before scaling. See the [production quality reference](references/production-quality.md).
- **Zero approval waits:** Never pause for user approval after brainstorming, after spec delivery, after greybox delivery, or between playtest iterations. If the user wants changes, they will interrupt you; pivot immediately and update all active workers.
- **Continuous Git integration:** Preserve launchable milestones and follow the user’s Git authorization for merges, pushes, and releases.

## The Three Stop Gates

After brainstorming, resolve routine implementation choices autonomously. Use these operational gates and ask when progress requires a material change to the agreed creative target, scope, or external authorization:

| Gate | Trigger condition | Required action |
| --- | --- | --- |
| **1. Coordinator reasoning** | Before starting, the coordinator is running higher than **medium** reasoning. | STOP immediately and ask whether the user is sure they want to continue on a higher-reasoning coordinator instead of switching to medium reasoning. |
| **2. Unapproved global install or failed supply-chain gate** | You want to install a tool, binary, software, or skill **globally** (outside this repo) that is NOT already on this computer (`~/src/jpsyx/jpsyx-configs/packages.yaml`) and NOT in `~/src/quickstarter`, OR a needed local install fails the Supply-Chain Time Gate / looks sketchy. | STOP and ask permission before installing it. (Repo-local installs that pass the Supply-Chain Time Gate need NO permission; global MCP installs are always disallowed.) |
| **3. Exhausted fallback ladder** | **Antigravity** (the last automatic fallback) reaches **>= 95%** usage in `agent-usage --threshold 95`. | STOP dispatching new workers, notify the user, recommend a remaining frontend (**Muse** or **Grok Build** for full coordination; **Copilot with Fusion** only for targeted high-value tasks because its usage depletes very fast), and if approved perform `/handoff` and move all workers. |

## Orchestration, Models, and Frontend Fallback Ladder

- **Coordinator role:** Run as a **medium-reasoning** coordinator. Spawn subagents or `/orchestration` workers freely.
- **Match capability and reasoning to task:** Use extra-high reasoning for creative direction, foundational narrative and specifications, specialist rigging or rendering, and independent quality critique. Use the strongest eligible reviewer that can actually see motion or hear performances for subjective checks. Medium is suitable for routine integration, and lower reasoning is suitable for repeatable test execution and monitoring.
- **Enforce model and reasoning requirements:** Apply the user's model and effort restrictions to every lane they cover, including delegated work. Verify the run's actual model and effort when the frontend reports them. If an approved model is unavailable, use another option only when the user has authorized it. If the approved models or required media capabilities are unavailable, report the affected review as blocked and continue independent eligible work. Record the role, model, effort, available media and evidence for each sign-off. When using multiple frontends to review a foundational decision, get independent first passes, then exchange specific objections before acceptance.
- **Same-frontend default:** Keep all `/orchestration` workers on the coordinator's current frontend unless the user explicitly allows other frontends.
- **Subscription-only agent launches:** Launch coordinators, workers, reviewers, and helpers through their signed-in subscription accounts. Claude and Codex must use Claude subscription sign-in and ChatGPT sign-in respectively. Verify the launch route on the execution host, including remote and resumed workers. If the subscription is unavailable, use an authorized subscription fallback or report the blocker. If the user asks for Chat, use the host's documented Chat launch before considering a terminal, and verify what actually started. See [agent authentication](references/deliverables-and-ops.md#agent-authentication).
- **Built-in Antigravity Gemini exception:** While coordinating on Claude or Codex, tasks needing strong **video-watching or sound-listening** capabilities may always spawn Gemini agents on **Antigravity** via `/orchestration`.
- **Paid API cost ledger:** Start `docs/api-costs.md` at project intake, even if no spend is known. Log every potentially billable external API call or batch by provider, model or endpoint, purpose, usage and cost. Include delegated usage. Exclude usage covered by subscriptions. Track confirmed charges, estimates and unknown amounts separately. Reconcile at milestones and report running totals by API. See [the ledger format](references/deliverables-and-ops.md#paid-api-cost-ledger).
- **Free asset acquisition:** Download project-relevant, zero-cost assets from the [approved sources](references/free-assets.md) without a separate per-asset approval when the project owner has granted that permission. Use the bundled deterministic downloader and record the exact file, source and license. Honor vendor license acceptance requirements.
- **Global API keys (specialized model jobs ONLY, NEVER for development):**
  - Available globally: `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPEN_ROUTER_API_KEY`, plus any others shown by `jpsyx keys list` (which masks values safely). You are allowed to call **any** API for which a key exists on this machine.
  - **STRICT PURPOSE LIMIT - NEVER a development usage replacement:** API keys are only for specific standalone jobs where a model is better suited, such as Gemini TTS, a targeted storytelling request, or image generation. Agent launches, coding, editing, debugging, and bypassing the `Claude -> Codex -> Antigravity` subscription ladder are outside that permission. If unsure which model best fits a specialized job, run `/help-me-pick-a-model`.
  - **Separate media generation from media review:** Use an audio-capable or video-capable reviewer, such as Antigravity via `/orchestration`, to inspect actual output. For an authorized standalone media job such as Gemini TTS, test the supported generation endpoint and the production license. A frontend that can listen to audio does not necessarily generate speech. Record capability failures and try another authorized path before accepting scratch media.
  - **Copying to `.env.local` without exposing secrets (HARD SECURITY RULE):** You may copy any needed API keys into `.env.local` (gitignored). **NEVER read, print, or output any API key value into the conversation, stdout, stderr, or logs.** Use `jpsyx keys list` (masked) to check what exists, and copy/load values silently via shell redirection (for example `printf '%s=%s\n' KEY "$(printenv KEY)" >> .env.local` or `jpsyx keys get KEY | sed 's/^export //' >> .env.local`, NEVER bare `jpsyx keys get KEY`, `cat .env.local`, `echo $KEY`, or `env`).
  - **Reusable API scripts in `scripts/`:** Whenever you send requests to external services using API keys, write a reusable script in `scripts/` (loading keys silently from `.env.local` or env vars) so you and future subagents/workers call the script directly instead of spending turns re-reading API docs and re-figuring out request formats.
- **Development efficiency - deterministic scripts vs. judgment:**
  - Whenever you notice a task you are doing (or will do) repeatedly, write a reusable deterministic script in `scripts/` when writing the script will be faster than repeating the task N times (for example API wrappers, batch audio processing, sprite packing, Blender exports, version snapshots).
  - When writing a script would be overly complex (due to too many edge cases, or because you cannot cleanly separate deterministic steps from creative/human judgment), stick to direct judgment until the repeatable pattern becomes clear and easy to reason about.
- **Pre-approved tools, local installs, and MCP servers:**
  - Free to use any language, engine, 3D/sprite tool, Blender, Audacity, Sound, voice generation models, any tool listed in `~/src/jpsyx/jpsyx-configs/packages.yaml`, and any already-available skill (including computer-use skills such as `orca-computer-use`, `agent-browser`, `playwright-skill`).
  - **Repo-local installs need NO permission:** If a new tool, binary, software, library, skill, or MCP server can be installed **strictly locally inside this repo**, install it freely without asking, subject to the Supply-Chain Time Gate below. Permission (Gate 2) is required ONLY for **global** installs of tools/skills not on this computer or in `~/src/quickstarter`.
  - **MCP servers MUST be repo-local:** You may install and configure MCP servers locally for this repo (for example `.mcp.json` and project-local dependencies). **NEVER install or configure MCP servers globally** across frontends.
- **Selective skill curation and pruning (prevent token bloat):**
  - Once you choose your programming language and stack, check `~/src/quickstarter` (`skills-manifest.json` and `templates/`) for relevant skills and install **ONLY** the skills that will genuinely help. NEVER blindly install skills and bloat the system prompt or token count.
  - After locking in your tech stack and tools, **delete/remove any skills in this repo you do not need** so they stop taking up inventory, system prompt, and token space. You can always reinstall a skill later if you discover you need it again.
- **Supply-Chain Time Gate and safety check (mandatory for every new install):**
  - Because repo-local installs are pre-authorized, NEVER install packages, binaries, skills, or MCP servers that are too recent or sketchy (not already on this machine or in `~/src/quickstarter`):
  - **7-day release-age gate (`10080` minutes):** Require every installed version to be published at least **7 days** ago. Enable `minimumReleaseAge: 10080` in `pnpm-workspace.yaml` for JS/TS (or `uv --exclude-newer` for Python, or verify release timestamps on npm/PyPI/crates.io/GitHub Releases before installing).
  - **30-day new-project gate:** Require newly created packages, skills, or MCP repositories to be at least **30 days old**, unless published by a verified official vendor.
  - **Provenance and sketchiness check:** Check maintainer reputation, downloads/stars, license, and install/execution surface (`postinstall`, `SKILL.md` commands, MCP server source) for typosquatting, obfuscation, or exfiltration, and pin versions in lockfiles.
  - If a candidate fails the time gate or looks sketchy, pick an older vetted version or well-established alternative, or STOP and ask the user (Gate 2).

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

Read [deliverables and operations](references/deliverables-and-ops.md) for the templates, CLI matrix, decision log format, and handoff checklist. Read [production quality](references/production-quality.md) before choosing a render pipeline, commissioning or generating assets, or evaluating media.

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
3. Save to `docs/` and Artifact Viewer (`art`). For references central to the brief, include observable visual, performance, audio and game-feel criteria and unacceptable substitutes. Then immediately begin Phase 3.
4. **Working game title (WIP directories):** If the repository or directory clearly has a work-in-progress name (for example `my-game`, `wip-rpg`, `rts-proto`), you are allowed to invent and give the game a fitting title of your choice **without user approval**. Store the display title in a **single global constant** (for example `GAME_TITLE`, referenced across window titles, menus, UI, and CLI banners) and keep all title references easy to find (noting the constant's location in `docs/architecture.md` and logging the working title in `docs/decisions.md`) so the user can edit it cleanly when choosing an official release title.

### Phase 3: Rapid Build to `greybox` and `v0.1`

1. **1-line version-selectable CLI first:** Set up single-command execution immediately using a community runner if natural for the stack (`just`, `pnpm`) or a custom `game` CLI (`game run [version]`, `game restart`, `game killall`, plus playtesting commands for jumping to levels or setting state/settings). Users never open multiple terminals or run multi-step commands.
2. **Grounded research (`/deep-research`):** For games using real geographic locations, mythologies, cultures, histories, societies, or social contexts, or when uncertain about gameplay/player preferences, run `/deep-research` and save findings to BOTH `docs/` and Artifact Viewer (`art add --kind research`).
3. **Deliver `greybox` early:** As soon as the core loop is playable, snapshot/tag **`greybox`** so it remains launchable via the CLI, publish a concise Artifact Viewer report (bullets/tables only: 1-line run command, what works, what does not work yet), notify the user, and keep building without waiting. Repeat this concise report for any notable intermediate playable build (even one level).
4. **Prove the quality-critical path:** Build a short, representative scene or interaction at the intended fidelity. Test it at actual gameplay and cutscene distances, hear its audio in context, and compare it with references before multiplying asset or level work. Run a timeboxed same-source trial when engine or pipeline choice could determine success. Continue independent greybox work while the trial runs.
5. **Build complete `v0.1`:** Finish the full working game (all mechanics, content, art, 3D/sprites, music, SFX, UI), snapshot/tag **`v0.1`** as CLI-launchable, publish its Artifact Viewer report, and keep `docs/` production-grade: `docs/decisions.md` (every decision with rejected alternatives, including why you chose one language, engine, framework, or tool over another), `docs/assets.md` (every created asset with embedded images/screenshots or audio file paths plus the exact tool stack and how each was generated), and `docs/architecture.md`.

### Phase 4: Autonomous Playtest-and-Improve Iterations

Start with `v0.1` and use as many rounds as the game needs. Actual play
determines when to stop. Evaluate enjoyment, pacing, and emotional reward
against the Golden Rules and the intended experience.

1. **Playtest autonomously:** Use live controls, media-capable review, and the host the user designated. Lower-reasoning workers may collect captures and execute repeatable checks. Independent, capable reviewers judge aesthetic quality, performance, and fun. Flag missing modalities or first-player evidence and keep those acceptance criteria open. Follow [isolated QA runs](references/deliverables-and-ops.md#isolated-qa-runs) before starting the game, and label [motion evidence](references/deliverables-and-ops.md#strength-of-motion-evidence) by what it can support.
2. **Choose methodology per round:** Decide freely after each session whether the next round uses one agent/subagent, multiple parallel agents, or distinct player personas (for example first-time player, mechanics critic, lore explorer, visual/audio critic).
3. **Report, improve, version, notify:** After each round:
   - Compile a structured report of recommendations and improvements across any dimension (narrative, sound, visuals, modeling, mechanics, feel, UX).
   - Implement improvements supported by playtest observations. Preserve each changed build as the next CLI-launchable milestone (`v0.2`, `v0.3`, and so on) alongside `greybox` and earlier builds.
   - Save the version changelog/report in `docs/versions/` AND publish it to Artifact Viewer (`art add --kind report`, bullets/tables) with the exact 1-line launch command and what changed.
   - Notify the user when the iteration is ready. Start the next round without waiting for feedback when there is a worthwhile change or an unresolved question that actual play can answer.
4. **Reassess when returns diminish:** Pause iteration when changes yield diminishing returns, scope creep, feature creep, or mechanics that detract from the intended experience. Compare how the current build and earlier versions play. Preserve changes that improved enjoyment or emotional reward. Simplify or revert only where play shows a specific regression. Record the evidence and the decision to stop, or validate a targeted correction before stopping.

### Phase 5: Final Tester Distribution Package

Deliver alongside the final verified build, with reports in Artifact Viewer and Git actions within the user’s authorization:

- All preserved versions (`greybox` and every numbered milestone) launchable with 1-line CLI commands plus readable per-version changelogs
- User manual (controls, gameplay guide, CLI commands)
- Game cover art and capsule art
- Refined artistic and narrative dossier (key characters, world, narrative, storyboards polished for real human game testers)
- Production-grade `docs/` (complete decision log with rejected alternatives and language/engine/framework/tool rationale, `docs/assets.md` asset and generation-stack catalog with embedded images/screenshots and audio file paths, architecture, tech stack, research)

## Common Rationalizations

| Excuse | Reality |
| --- | --- |
| "I am already on XHigh, switching to medium wastes time." | Violates Gate 1. Stop and ask the user before taking any action. |
| "v0 means a quick 1-level vertical slice or prototype." | Violates Golden Rule 1. v0 is a fully working, complete game. |
| "I will run brainstorming and spec inline to move faster." | Violates Phases 1-2. Dispatch two separate XHigh agents with the required personas. |
| "I should pause for spec or greybox approval before continuing." | Violates Standing Overrides. Deliver the artifact and keep moving; the user interrupts if needed. |
| "We reached the expected round count, so the game is done." | Use actual play to decide whether another round can materially improve the intended experience. Preserve earlier improvements that still work. |
| "Claude has 85% headroom while Codex hit 96%, so I will switch to Claude." | Violates the one-way ladder. Never climb UP without an explicit user interrupt instructing you to do so. |
| "Antigravity hit 96%, so I will use Copilot with Fusion as the new coordinator." | Violates Gate 3. Stop and ask; Copilot with Fusion burns usage too fast for full coordination and is recommended only for targeted tasks. |
| "Antigravity hit 96%, so I will use `ANTHROPIC_API_KEY` or `OPENAI_API_KEY` to keep coding." | Explicitly forbidden. API keys are NEVER usage replacements for development; they are exclusively for specific specialized model jobs. Follow the fallback ladder and Gate 3. |
| "I will run `cat .env.local` or `jpsyx keys get OPENAI_API_KEY` to inspect the key." | Hard security violation. NEVER print or read secret values into conversation; use `jpsyx keys list` (masked) and silent shell redirection into `.env.local`. |
| "Each subagent can just read the API docs and run its own ad-hoc curl call." | Wastes turns and tokens. Put reusable external-API request scripts in `scripts/` (loading `.env.local` silently) so you and future subagents reuse them directly. |
| "I will install every language skill from `~/src/quickstarter` and keep unused game skills just in case." | Bloats token count and system prompt. Install only skills that actively help your chosen language/stack, and delete unused skills once the stack is chosen (reinstall later if needed). |
| "I can install this MCP server globally so every agent sees it." | Disallowed. MCP servers MUST be installed strictly locally for this repo, never globally. |
| "This brand-new package/MCP came out yesterday and looks handy, so I will install it locally without asking." | Violates the Supply-Chain Time Gate. Wait for 7-day release age (30-day repo age for new projects), pick a vetted older version/alternative, or stop and ask the user. |
| "The user can just open two terminals to run server and client." | Violates Phase 3. Every build and version must launch with a single 1-line CLI command. |

| "It imports, runs at 60 fps, and looks better than the greybox, so the visual target passed." | Compare the actual player view with the target and have an independent reviewer name the evidence. Frame time and visual quality are separate results. |
| "The voice files decode, so the dialogue is ready." | Keep a listening and timing gate. Scratch speech stays marked until the performance is accepted in context. |

## Red Flags - STOP and Correct

- Running Phase 1+ on a higher-than-medium coordinator without explicit user confirmation
- Asking the user non-gate questions after Phase 1 brainstorming finishes
- Installing an MCP server globally, installing an unapproved global tool without Gate 2, or bypassing the 7-day / 30-day Supply-Chain Time Gate
- Keeping unneeded skills installed after choosing the stack, or blindly installing all skills from `~/src/quickstarter`
- Holding `greybox` until the end or failing to keep `greybox` and each numbered build individually launchable
- Spawning a non-Antigravity cross-frontend worker without explicit user override, or climbing UP `Claude -> Codex -> Antigravity`
- Using ANY API key (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPEN_ROUTER_API_KEY`, `GEMINI_API_KEY`, etc.) as a usage replacement for coding/development, or printing/reading any secret value into the conversation
- Starting the game for a test, capture or benchmark before proving where it saves, releasing the native lock while a process you started is still running, or finding a game to stop by its name or command line
- Treating marketing renders, triangle counts, benchmark numbers, or decoding as acceptance of in-game appearance, motion, or performance
