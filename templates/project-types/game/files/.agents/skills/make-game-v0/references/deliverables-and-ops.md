# `/make-game-v0` Deliverables and Operations Reference

Use these contracts alongside [SKILL.md](../SKILL.md) and the [production quality reference](production-quality.md). Keep every user-facing report scannable with bullet points and tables rather than long prose.

## 1. Phase 2 Spec, Narrative, and Storyboards Package

Save in `docs/` and upload the Markdown to Artifact Viewer (`art add`).

| Artifact | Required contents |
| --- | --- |
| `docs/spec.md` | Core experiential goal (fun / meditative / etc.), full game loop, progression and win/end states, mechanics, game feel targets, audio/visual direction, local runtime constraints, and complete v0 feature scope. |
| `docs/narrative.md` | World, setting, premise, key characters (motivations, arcs, visual/voice notes), story beats from opening to ending, and dialogue/tone guidelines. |
| `docs/storyboards.md` | Scene-by-scene visual and interactive storyboards covering opening, core gameplay moments, climactic beats, and ending (ASCII/Mermaid/generated concept frames). |

**Working title rule:** If the repo directory has a clearly WIP name, you may choose a fitting working title without asking approval. Define it in one clearly named global constant (for example `GAME_TITLE`) used everywhere in code/UI/CLI, keep doc and art title references easy to locate, log the chosen title in `docs/decisions.md`, and record the constant's file path in `docs/architecture.md` so the user can swap in an official release title cleanly later.

## 2. One-Line Version-Selectable Game CLI

Users never open multiple terminals or run multi-step commands. Use a community runner (`just`, `pnpm`) when natural for the stack, or provide an executable `./game` CLI wrapper at the repo root.

| Command | Behavior |
| --- | --- |
| `game run` (or `just run`) | Launch the latest working version in one command (starts any needed local services automatically and cleans up on exit). |
| `game run greybox` / `game run <version>` | Launch any preserved milestone version on demand in one command. |
| `game versions` | List all available launchable versions (`greybox` and every numbered milestone) with one-line summaries and changelog paths. |
| `game changelog <version>` | Print what changed in that version. |
| `game restart` | Cleanly restart the running game instance. |
| `game killall` | Terminate all lingering game or local helper processes. |
| Playtest helpers (e.g. `game run --level <id> --state <preset> --seed <n>`) | Jump directly to levels, states, or settings to speed up autonomous playtesting and user verification. |

### Preserving Every Milestone Version Locally

Before starting improvements for the next version, tag the commit (`greybox`, `v0.1`, and each subsequent build) and snapshot its runnable bundle (or manage cached detached worktrees/builds under a gitignored `.game-versions/<tag>/` directory) so `game run <version>` always works offline in one command without disturbing `main`.

### Isolated QA runs

Tests, captures and benchmarks must never load or change the player's real data. Isolate every run that starts the game, including quick checks and headless ones.

1. **Use expendable copies.** Run a disposable checkout with test assets and a new, empty user-data folder. A different save name inside the real folder is not isolation.
2. **Prove the save location first.** Have the engine print its resolved save folder without loading any game code, and stop unless it is inside the test folder. A game can write a save during startup, before the first line of a test runs.
3. **Fingerprint the real save, read-only.** Hash it before and after the run. If the hashes differ, stop and report both. The player may have been playing. Leave the files as they are, restore only from a known copy, and never reconstruct what they used to contain.
4. **Own the exact process, and hold the native lock until it exits.** Start the engine directly, wait on that process, and stop it only by the process ID you recorded. Searching by name, path or command line can miss your game or stop someone else's. Release the lock only after the wait ends, including after a failure or interruption. Never remove another run's lock.

On macOS with Godot 4.8, `HOME` moves `user://`, while `CFFIXED_USER_HOME` moves the home folder that Apple frameworks use. Set both. `CFFIXED_USER_HOME` alone leaves the real save exposed.

```sh
#!/bin/sh
# Usage: qa-run.sh GODOT PROJECT [GODOT ARGUMENTS...]
# GODOT is the full path of the engine binary. PROJECT is a disposable checkout.
set -eu
godot=$1; project=$(cd "$2" && pwd -P); shift 2
lock=/tmp/my-game-native.lock # Use the project's existing lock.
magic=$(head -c 2 "$godot")   # Stops here if the engine is not at that path.
[ "$magic" != '#!' ] || { echo "Pass the engine binary, not a launcher script." >&2; exit 1; }
qa=$(cd "$(mktemp -d)" && pwd -P)
mkdir "$qa/home" "$qa/probe"

# exec turns the calling process into the engine, so $! below is the engine's own ID.
engine() { exec env -i PATH="$PATH" TMPDIR="$qa" HOME="$qa/home" CFFIXED_USER_HOME="$qa/home" "$godot" "$@"; }
fingerprint() { [ ! -d "$real" ] || find "$real" -type f -exec shasum -a 256 {} + | sort; }

# An empty project with the same save settings reports the location without running game code.
{ printf 'config_version=5\n[application]\n'
  grep -E '^config/(name|use_custom_user_dir|custom_user_dir_name)(\.[a-z0-9_]+)*=' "$project/project.godot"
} > "$qa/probe/project.godot"
printf 'extends SceneTree\nfunc _initialize():\n\tprint("SAVES=", ProjectSettings.globalize_path("user://"))\n\tquit()\n' > "$qa/probe/probe.gd"
saves=$(engine --headless --path "$qa/probe" --script res://probe.gd | sed -n 's/^SAVES=//p')
case "$saves" in "$qa/home/"*) ;; *) echo "Not isolated: $saves" >&2; exit 1 ;; esac
real="$HOME/${saves#"$qa/home/"}"

game= stops=0
trap 'stops=$((stops + 1)); [ -z "$game" ] || kill "$game" 2>/dev/null || :' HUP INT TERM
until mkdir "$lock" 2>/dev/null; do [ "$stops" = 0 ] || exit 130; sleep 1; done
trap 'rmdir "$lock"' EXIT
fingerprint > "$qa/before"
[ "$stops" = 0 ] || exit 130

engine --path "$project" "$@" &
game=$!
[ "$stops" = 0 ] || kill "$game" 2>/dev/null || : # A signal arrived before the ID was recorded.
while :; do # A signal ends wait early, so wait again until the game itself has exited.
  seen=$stops status=0
  wait "$game" || status=$?
  [ "$stops" != "$seen" ] || break
done
game=

fingerprint > "$qa/after"
echo "Real save files checked: $(wc -l < "$qa/before")"
cmp "$qa/before" "$qa/after" || { echo "The real save changed. Compare $qa/before and $qa/after." >&2; exit 1; }
[ "$stops" = 0 ] || exit 130
exit "$status"
```

- **Save count:** 0 means no real save was found, so check the path before relying on the comparison.
- **Clean environment:** Provider keys stay out of the game. Pass any variable a test needs by name.
- **Stopping a run:** Press Ctrl-C, or send `TERM` to the script if it was started in the background, where Ctrl-C and `INT` may be ignored.
- **Direct launches only:** The script owns one process, the engine it starts. A project launcher that detaches the game, restarts it or starts helpers needs its own process handling, which this example does not cover. That launcher must keep running until the game exits, or report the game's process ID so the lock stays held until that process ends. IDs are reused, so confirm that the start time still matches before stopping anything.
- **Leftover lock:** If the script itself is force-killed, the lock stays and the game may still be running. Confirm that your game has exited before removing your own lock.

## 3. Intermediate Milestone and Playtest Iteration Reports

Publish a report to `docs/versions/<version>.md` AND Artifact Viewer (`art add --kind report`) whenever `greybox`, any intermediate playable level, `v0.1`, or a playtest round finishes. Notify the user immediately and follow the Phase 4 reassessment before starting another round.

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

## Acceptance evidence
| Dimension | Status | Evidence |
| --- | --- | --- |
| Playability and performance | <pass / fail / unverified> | <actual input path, device, native timings> |
| Visual target and motion | <pass / fail / unverified> | <matched player views, native-speed capture, independent finding> |
| Voice, score and effects | <pass / fail / unverified> | <audition and in-context listening results> |
| Fun, pacing and emotional read | <pass / fail / unverified> | <observations from gameplay and unprompted reactions> |

## What does not work yet (or known issues)
| Area | Current limitation | Planned fix |
| --- | --- | --- |
| <area> | <honest gap> | <next version / round> |

## Final reassessment or next round
- **Playtest evidence:** <what affected enjoyment, pacing, or emotional reward>
- **Next round or final reassessment:** <worthwhile question or change to test, or evidence for stopping and what to preserve or simplify>
```

### Strength of motion evidence

State which kind of evidence supports each motion result, with its frame rate and sampling interval.

| Evidence | Can support | Cannot support |
| --- | --- | --- |
| Frames at their original timestamps | Poses, contact, clipping, event timing and measured distances | Overall flow, rhythm, subtle snaps or sound |
| Continuous playback at normal speed | Flow, weight and timing as a player sees them | Sound, unless the reviewer can hear it |

- A defect visible in timestamped frames is a valid failure. Frames that look right leave flow unverified until someone watches playback.
- Several reviewers reading the same frames still provide frame evidence. Report it as such, and never call a contact sheet playback.

## 4. Production-Grade `docs/` Standards

Maintain production-grade documentation throughout the run so the user can see why decisions were made and reproduce the build and media checks.

- **`docs/decisions.md` (Running Decision Log):** Record **every** decision (technical, artistic, narrative, audio, UX) as it is made. Always explain why you chose one programming language over another, one game engine over another, one framework over another, and one creative/audio/build tool over another (plus what each tool is used for):

| ID | Category | Decision | Alternatives considered and rejected | Why this choice (and when this tool/stack fits) |
| --- | --- | --- | --- | --- |
| D1 | Language / Engine | ... | ... | ... |

- **`docs/assets.md` (Asset and Generation-Stack Catalog):** Log **every asset created** (3D models, sprites, textures, UI elements, cover/capsule art, SFX, music, voice lines, shaders/VFX). Embed images or screenshots (`![label](../assets/...)`) for visual assets and 3D renders, link relative file paths (`[track](../assets/audio/...)`) for audio files, and document the exact tool stack and workflow used to generate and process each one (for example Blender modeling and rendering, Audacity EQ and reverb, Sound generation, FFmpeg trimming, Web Audio synthesis):

| Asset | Preview or path | Type | Tool stack used | How it was generated and processed |
| --- | --- | --- | --- | --- |
| Hero idle sprite | `![Hero idle](../assets/sprites/hero-idle.png)` | 2D sprite | Blender (EEVEE) + ImageMagick | Modeled low-poly mesh, rendered 8 orthographic frames, trimmed and packed into sheet. |
| Forest theme | `[forest-theme.ogg](../assets/audio/forest-theme.ogg)` | Music | Sound + Audacity + FFmpeg | Generated an original base loop with Sound, trimmed seamless loop and normalized loudness in Audacity, encoded OGG. |

- **`docs/architecture.md`:** High-level system architecture, tech stack, asset pipeline, CLI design, and version-preservation mechanism. Update whenever architecture changes.
- **`docs/research/`:** Every `/deep-research` output (geography, mythology, culture, history, gameplay preferences), also uploaded via `art add --kind research`.
- **`docs/versions/`:** Per-version playtest findings and changelogs (one file per build, starting with `greybox.md` and `v0.1.md`).

### Agent authentication

Check the account and authentication method in the environment that will
actually start or resume the agent. A signed-in account on the coordinator's
machine does not establish which credentials a worker will use.

- Use the named subscription on the execution host. Check Claude with
  `claude auth status` and Codex with `codex login status`. Confirm Claude
  subscription OAuth or Codex ChatGPT sign-in and check that the harness
  does not add a key or route the launch through another provider.
- Run those checks in a clean environment without a login shell. Shell
  startup files can add keys that the agent never received, so a tool shell
  does not show what the agent is using. If the agent sets
  `CLAUDE_CONFIG_DIR` or `CODEX_HOME`, pass it too so the check reads the
  same account. The output can include an email address, so record only the
  sign-in method and plan.

  ```sh
  env -i HOME="$HOME" USER="$USER" PATH="$PATH" claude auth status
  ```

- Exclude API-key and provider overrides from the agent launch process.
  Keep credentials available to separately authorized tool calls.
- If the user asked for Chat, use the host's documented launch for a
  supported Chat session first. If that is unavailable or its launch
  environment cannot be verified, report it and get the user's agreement
  before using a terminal. When a terminal is acceptable, start a verified
  subscription-authenticated one and have orchestration adopt it.
- After every launch, verify what actually started: the mode, the frontend,
  model and effort, and the host and workspace. The requested settings are
  not proof. Check the agent process for provider keys by name only, and
  never print their values. On macOS, with `pid` set to the agent's process
  ID:

  ```sh
  ps eww -o command= -p "$pid" | tr ' ' '\n' |
    grep -oE '^(HOME|[A-Z_]*(API_KEY|AUTH_TOKEN|BASE_URL)|CLAUDE_CODE_USE_[A-Z]+)=' | sort -u
  ```

  `HOME=` should appear with no model provider names. If nothing appears,
  the system hid that process's environment and the check proves nothing.
- A failed Chat launch, an unexpected model or an expired sign-in is a
  blocker to report. Never recover from it with an API key or by switching
  providers automatically.
- If subscription authentication cannot be verified, leave that launch
  blocked. Use another subscription only if the user has already authorized
  it for the role.

### Paid API cost ledger

Keep `docs/api-costs.md` current from the first potentially billable request.
Add or update a row as soon as usage is known. Ask delegated workers to supply
the same fields. Group comparable calls as a batch when the total usage and
purpose are clear. Include retries and failures when they may incur a charge.

| Date (UTC) | Provider / API / model | Purpose | Usage and units | Cost and currency | Status / evidence |
| --- | --- | --- | --- | --- | --- |
| YYYY-MM-DD | Provider / endpoint / model | Asset or task | Requests, tokens, images, seconds, or provider units | Amount and currency, or unknown | Confirmed, estimated, or unknown, plus nonsensitive evidence |

- **Confirmed** uses an attributable provider receipt, billing export, or
  request cost. **Estimated** records the measured units, rate source and
  date, and how the amount was calculated. **Unknown** covers missing usage,
  rate, billing access, or account attribution. Keep unknowns out of the
  numerical totals and state how many entries remain unpriced.
- Exclude subscription-covered usage. When coverage is uncertain, keep the
  row marked unknown until the billing channel is verified.
- Show confirmed and estimated subtotals separately by provider and currency.
  Reconcile against available provider billing at each milestone and final
  handoff. Replace estimates when the same charge is confirmed to avoid
  double counting. Never commit credentials, account secrets, or raw invoices.

## 5. Skill Curation, Repo-Local MCPs, API Keys, and Supply-Chain Time Gate

- **After choosing language and stack:**
  1. Inspect `~/src/quickstarter` (`skills-manifest.json` and `templates/`) and install ONLY skills that actively help your chosen language/stack (avoid token bloat).
  2. Prune unused skills (`npx skills remove <name>` or delete unused bundled/installed skills you do not need) to keep inventory and system prompt lean; reinstall later only if needed.
- **Repo-local MCP servers:** Configure MCP servers strictly inside repo-local config (for example `.mcp.json`) and repo-local environments. NEVER modify global user/frontend MCP configs.
- **Global API keys and `.env.local` (specialized model jobs ONLY):**
  - Run `jpsyx keys list` to discover all globally configured keys with masked values (including `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPEN_ROUTER_API_KEY`).
  - Allowed only for specific standalone model tasks where a model is uniquely better suited (music/Lyria, voice, image, specialized OpenRouter dialogue or narrative requests, targeted creative passes). Consult `/help-me-pick-a-model` when unsure. Agent launches always follow [agent authentication](#agent-authentication).
  - Copy needed keys silently into gitignored `.env.local` without printing values to conversation:
    ```sh
    # From current shell environment (prints nothing, POSIX-safe):
    for key in GEMINI_API_KEY OPEN_ROUTER_API_KEY; do
      value="$(printenv "$key" 2>/dev/null || true)"
      [ -n "$value" ] && printf '%s=%s\n' "$key" "$value" >> .env.local
    done
    # Or silently from jpsyx keys without echoing to stdout:
    jpsyx keys get OPEN_ROUTER_API_KEY | sed 's/^export //' >> .env.local
    ```
  - **NEVER** run `cat .env.local`, `echo $API_KEY`, bare `jpsyx keys get NAME`, or `env` into the conversation. Verify presence with key-name-only checks such as `cut -d= -f1 .env.local`.
  - **Wrap external API calls in `scripts/`:** Write a reusable script in `scripts/` (for example `scripts/call-openrouter.py` or `scripts/generate-lyria.py`) that loads `.env.local` silently and exposes clean CLI arguments so future subagents never spend turns re-reading API docs.
- **Deterministic scripts vs. judgment (`scripts/`):**

| Situation | Action |
| --- | --- |
| Repeatable deterministic work where writing a script is faster than repeating the task N times (API calls, batch audio/image/sprite/Blender processing, build/test harnesses) | Write a reusable script in `scripts/` and document it in `docs/architecture.md` so all workers reuse it. |
| High edge-case complexity or entangled creative/human judgment that cannot be cleanly separated from deterministic steps | Stick to direct judgment until the repeatable pattern becomes clear and easy to reason about. |

- **Supply-Chain Time Gate checklist (every new package, binary, skill, or MCP not already on this machine or in `~/src/quickstarter`):**
  - **JS/TS (`pnpm`):** Add `minimumReleaseAge: 10080` (7 days, in minutes) to `pnpm-workspace.yaml` before installing dependencies.
  - **Python (`uv`):** Pass `--exclude-newer <YYYY-MM-DD>` set to at least 7 days before today.
  - **Rust / GitHub / Skills / MCPs:** Verify the exact release/tag/commit timestamp is at least **7 days** old (and newly created repos/projects are at least **30 days** old unless from a verified official vendor).
  - **Safety audit:** Check maintainer identity, adoption, license, and install/execution code (`postinstall`, `SKILL.md` commands, MCP source) before installing; pin exact versions in lockfiles.
  - If a needed tool fails the time gate or looks sketchy, choose an older vetted version/alternative or trigger Gate 2 and ask the user.

## 6. Final Human-Tester Distribution Package

Use the final verified build after Phase 4. Verify all items exist, are committed and pushed to `main`, and user-facing docs are published in Artifact Viewer:

| Deliverable | Location | Contents |
| --- | --- | --- |
| Playable versions (`greybox` and every numbered milestone) | Launchable via `game run <version>` | Every milestone runs locally in one command with matching `docs/versions/<version>.md`. |
| User manual | `docs/manual.md` (+ Artifact Viewer) | Controls, gameplay loop, objectives, accessibility/settings, and 1-line CLI usage. |
| Cover art and capsule art | `assets/marketing/` (or `docs/art/`) | High-resolution vertical/square cover art plus horizontal store/library capsule art. |
| Artistic and narrative dossier | `docs/art-and-narrative-dossier.md` (+ Artifact Viewer) | Refined key characters, world/setting guide, complete narrative, and polished storyboards ready for real human testers. |
| Production `docs/` | `docs/decisions.md`, `docs/assets.md`, `docs/architecture.md`, `docs/api-costs.md`, `docs/research/`, `docs/versions/` | Complete, current, zero stale descriptions; includes embedded visual asset previews, audio paths, and tool/language/engine/framework rationale. |

## 7. Hourly `agent-usage` Check and Multi-Worker Handoff

Run `agent-usage --threshold 95` every hour.

| Current frontend | At >= 95% usage | Next action |
| --- | --- | --- |
| **Claude** | Automatic downward fallback | Stop dispatching new Claude workers -> run `/handoff` to a **Codex** medium-reasoning coordinator -> move/re-dispatch active workers on Codex -> notify user briefly -> keep going without waiting. |
| **Codex** | Automatic downward fallback | Stop dispatching new Codex workers -> run `/handoff` to an **Antigravity** medium-reasoning coordinator -> move/re-dispatch active workers on Antigravity (now main frontend for all work) -> notify user briefly -> keep going without waiting. |
| **Antigravity** | **Terminal Stop Gate (Gate 3)** | Stop dispatching new workers -> present live `agent-usage` headroom -> recommend **Muse** or **Grok Build** for continued full coordination, noting **Copilot (with Fusion)** is available and very powerful but depletes usage very fast so is recommended only for targeted tasks -> wait for user confirmation -> if approved, run `/handoff` and move all workers. |

**Never climb up:** Starting on Codex permits automatic fallback ONLY to Antigravity (never Claude). Falling to Antigravity permits NO automatic climb to Codex or Claude. Climb up ONLY when the user explicitly interrupts and tells you BOTH that you are allowed to AND that you should do so.
