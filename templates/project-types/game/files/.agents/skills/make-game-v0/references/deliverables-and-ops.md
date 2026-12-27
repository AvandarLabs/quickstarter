# `/make-game-v0` Deliverables and Operations Reference

Use these contracts alongside [SKILL.md](../SKILL.md). Keep every user-facing report scannable with bullet points and tables rather than long prose.

## 1. Phase 2 Spec, Narrative, and Storyboards Package

Save in `docs/` and upload the Markdown to Artifact Viewer (`art add`).

| Artifact | Required contents |
| --- | --- |
| `docs/spec.md` | Core experiential goal (fun / meditative / etc.), full game loop, progression and win/end states, mechanics, game feel targets, audio/visual direction, local runtime constraints, and complete v0 feature scope. |
| `docs/narrative.md` | World, setting, premise, key characters (motivations, arcs, visual/voice notes), story beats from opening to ending, and dialogue/tone guidelines. |
| `docs/storyboards.md` | Scene-by-scene visual and interactive storyboards covering opening, core gameplay moments, climactic beats, and ending (ASCII/Mermaid/generated concept frames). |

## 2. One-Line Version-Selectable Game CLI

Users never open multiple terminals or run multi-step commands. Use a community runner (`just`, `pnpm`) when natural for the stack, or provide an executable `./game` CLI wrapper at the repo root.

| Command | Behavior |
| --- | --- |
| `game run` (or `just run`) | Launch the latest working version in one command (starts any needed local services automatically and cleans up on exit). |
| `game run greybox` / `game run v0.1` .. `game run v0.6` | Launch any preserved milestone version on demand in one command. |
| `game versions` | List all available launchable versions (`greybox`, `v0.1`..`v0.6`) with one-line summaries and changelog paths. |
| `game changelog <version>` | Print what changed in that version. |
| `game restart` | Cleanly restart the running game instance. |
| `game killall` | Terminate all lingering game or local helper processes. |
| Playtest helpers (e.g. `game run --level <id> --state <preset> --seed <n>`) | Jump directly to levels, states, or settings to speed up autonomous playtesting and user verification. |

### Preserving Every Milestone Version Locally

Before starting improvements for the next version, tag the commit (`greybox`, `v0.1`, `v0.2`, ..., `v0.6`) and snapshot its runnable bundle (or manage cached detached worktrees/builds under a gitignored `.game-versions/<tag>/` directory) so `game run <version>` always works offline in one command without disturbing `main`.

## 3. Intermediate Milestone and Playtest Iteration Reports

Publish a report to `docs/versions/<version>.md` AND Artifact Viewer (`art add --kind report`) whenever `greybox`, any intermediate playable level, `v0.1`, or playtest rounds `v0.2` through `v0.6` finish. Notify the user immediately and continue without waiting for feedback.

```markdown
# <Game Name> - <version> Playable Report

- **Launch command:** `game run <version>`
- **Kill / restart:** `game restart` / `game killall`
- **Playtest methodology (v0.2+):** <agents/personas used, tools, focus areas>

## What changed since <previous version>
- <concise bullet per improvement across mechanics, feel, visuals, audio, modeling, narrative>

## What works
| Area | Status | Notes |
| --- | --- | --- |
| Core loop | Works | <what the tester can play right now> |

## What does not work yet (or known issues)
| Area | Current limitation | Planned fix |
| --- | --- | --- |
| <area> | <honest gap> | <next version / round> |

## Recommendations carried into next round (v0.1-v0.5)
- <prioritized actionable improvements for the next version>
```

## 4. Production-Grade `docs/` Standards

Documentation is the ONE technical deliverable maintained to production software engineering standards throughout the run:

- **`docs/decisions.md` (Running Decision Log):** Record **every** decision (technical, artistic, narrative, audio, UX) as it is made:

| ID | Category | Decision | Alternatives considered and rejected | Rationale |
| --- | --- | --- | --- | --- |
| D1 | Tech stack | ... | ... | ... |

- **`docs/architecture.md`:** High-level system architecture, tech stack, asset pipeline, CLI design, and version-preservation mechanism. Update whenever architecture changes.
- **`docs/research/`:** Every `/deep-research` output (geography, mythology, culture, history, gameplay preferences), also uploaded via `art add --kind research`.
- **`docs/versions/`:** Per-version playtest findings and changelogs (`greybox.md`, `v0.1.md` .. `v0.6.md`).

## 5. Final Human-Tester Distribution Package (with `v0.6`)

Verify all items exist, are committed and pushed to `main`, and user-facing docs are published in Artifact Viewer:

| Deliverable | Location | Contents |
| --- | --- | --- |
| Playable versions (`greybox`, `v0.1`..`v0.6`) | Launchable via `game run <version>` | Every milestone runs locally in one command with matching `docs/versions/<version>.md`. |
| User manual | `docs/manual.md` (+ Artifact Viewer) | Controls, gameplay loop, objectives, accessibility/settings, and 1-line CLI usage. |
| Cover art and capsule art | `assets/marketing/` (or `docs/art/`) | High-resolution vertical/square cover art plus horizontal store/library capsule art. |
| Artistic and narrative dossier | `docs/art-and-narrative-dossier.md` (+ Artifact Viewer) | Refined key characters, world/setting guide, complete narrative, and polished storyboards ready for real human testers. |
| Production `docs/` | `docs/decisions.md`, `docs/architecture.md`, `docs/research/`, `docs/versions/` | Complete, current, zero stale descriptions. |

## 6. Hourly `agent-usage` Check and Multi-Worker Handoff

Run `agent-usage --threshold 95` every hour.

| Current frontend | At >= 95% usage | Next action |
| --- | --- | --- |
| **Claude** | Automatic downward fallback | Stop dispatching new Claude workers -> run `/handoff` to a **Codex** medium-reasoning coordinator -> move/re-dispatch active workers on Codex -> notify user briefly -> keep going without waiting. |
| **Codex** | Automatic downward fallback | Stop dispatching new Codex workers -> run `/handoff` to an **Antigravity** medium-reasoning coordinator -> move/re-dispatch active workers on Antigravity (now main frontend for all work) -> notify user briefly -> keep going without waiting. |
| **Antigravity** | **Terminal Stop Gate (Gate 3)** | Stop dispatching new workers -> present live `agent-usage` headroom -> recommend **Muse** or **Grok Build** for continued full coordination, noting **Copilot (with Fusion)** is available and very powerful but depletes usage very fast so is recommended only for targeted tasks -> wait for user confirmation -> if approved, run `/handoff` and move all workers. |

**Never climb up:** Starting on Codex permits automatic fallback ONLY to Antigravity (never Claude). Falling to Antigravity permits NO automatic climb to Codex or Claude. Climb up ONLY when the user explicitly interrupts and tells you BOTH that you are allowed to AND that you should do so.
