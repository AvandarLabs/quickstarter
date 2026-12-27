# Agent Rules

This repository is a **project scaffolder**, not one of the projects it
builds. It has two parts: the Rust CLI under `cli/`, and the template layers
under `templates/`. The rules that a *generated* project follows live in
`templates/base/files/AGENTS.md` and its `docs/rules/`; the rules below are for
working on the scaffolder.

## Architecture

Read [`docs/scaffolder.md`](docs/scaffolder.md) before changing composition
behavior.

A generated repo carries **tags** of two types: exactly one **project type**
(`typescript:web`, `typescript:node`, `rust:cli`, `game`), which decides the
build system (if any), the starting files, and the base skills, plus any number
of **capabilities** (`tanstack-router`, `tanstack-start`, `single-package`,
`monorepo`, `rust-tui`, `blender`, `pixijs`, `ui-sound-design`, `steam`)
layered on top. Which
combinations are legal is declared by the tags themselves (`projectTypes`,
`languages`, `conflictsWith`) and read by `cli/src/catalog/`, never hardcoded.
Capabilities that exclude one another form a choice group, and a group that
fits the chosen project type is a required choice; one that excludes nothing is
an optional extra (`rust-tui` on `rust:cli`, and `blender`, `pixijs`,
`ui-sound-design`, and `steam` on `game`).

A project is composed with four techniques:

- **Overlay** (`cli/src/compose/overlay.rs`, ordered by
  `cli/src/compose/plan.rs`): copy `base/files`, then the language layer's
  `files` (`languages/<language>/`), then each shared layer the project type
  names (`shared/<name>/`), then the project type's `files` and `package`, then
  each chosen capability's `files` and `package`. Later layers win, so a
  capability owns a whole file (its `vite.config.ts`) that its project type
  also ships. `files/` always lands at the project root; `package/` lands where
  the starter package lives, which is the root unless a **workspace**
  capability (`"workspace": true`, today `monorepo`) moves it to
  `<packagesDir>/<package name>`.
- **Manifest merge** (`cli/src/compose/package_json.rs`,
  `cli/src/compose/cargo_toml.rs`): the language layer's manifest (the shared
  tooling) with the project type's and each capability's merged on top, or the
  project type's alone when the language ships none. A workspace writes two:
  the root (language plus the workspace capability's fragment) and the package
  (project type plus every other capability's fragment). Which merge runs is the `ManifestKind` detected
  from the manifest at the project type's layer root (`package.json` or
  `Cargo.toml`); a project type that ships neither composes without one rather
  than failing, and a capability fragment of the other kind is refused by name
  rather than skipped. The TOML merge is `toml_edit`, because a
  parse-and-reserialize would delete the comment above every dependency. A
  token in a manifest has to sit inside a value (`name = "{{PACKAGE_NAME}}"`):
  the manifest is parsed before substitution runs.
- **Token substitution** (`cli/src/compose/tokens.rs`): `{{TOKEN}}`s for files
  that are mostly shared but carry a few tag-specific lines. Every UTF-8 text
  file is processed, extensionless ones (`.gitignore`, `justfile`) included.
- **Seams** (the part of substitution that lets a capability add code): a line
  holding nothing but a token, declared empty by the project type that owns the
  file and filled by a capability that needs the line. Today `EXTRA_MODULES`,
  `EXTRA_SUBCOMMANDS` and `EXTRA_DISPATCH` in the `rust:cli` source, and
  `EXTRA_RULES` and `LAYOUT_RULES` in the base `AGENTS.md`, which every
  project type declares (the layout capability fills the second), and
  `LANGUAGE_RULES` / `LANGUAGE_IGNORES`, which a language layer fills and a
  project type with no language layer declares empty. A
  seam line whose value is empty is deleted whole, newline included, so a
  project that took no capability has no blank hole and still passes
  `cargo fmt --check`.

## The CLI surface

Load the [CLI command conventions skill](.agents/skills/cli-command-conventions/SKILL.md)
before designing, changing, or reviewing the scaffolder's CLI.

Every answer has a flag and every flag is optional: what the user omits is
asked for. `--yes` turns the questions off, making the answers with no default
(`--name`, `--project-type`) required and turning an unmade required capability
choice into an error. `-c, --capability` repeats and also takes a
comma-separated list. The git answers follow the same pattern: `--git` /
`--no-git` (default yes), and `--github-owner` / `--no-github`, resolved in
`cli/src/cli/resolve/git.rs`. The owner question is asked only when `gh` is
logged in and the account has an organization; `--yes` never creates a GitHub
repository unless `--github-owner` names where, and the tests isolate `gh`
(`cli/tests/support/cli_sandbox.rs`) so they cannot reach a real account. A
`--dir` already ending in the project name is the project directory, not its
parent (`cli/src/destination.rs`). Keep those three pieces in step when you add an answer:
the flag in `cli/src/cli/args.rs`, the resolution in `cli/src/cli/resolve.rs`,
and the question in `cli/src/cli/prompts.rs`. An answer with a fixed set of
choices gets a `Select` (a `MultiSelect` when several may be ticked), never
free text.

## Where things go

- A change that should affect **every** project, whatever its language, goes
  in `templates/base/`. Keep that layer small: it holds `AGENTS.md`, the
  `README.md`, `.gitignore`, `docs/skills.md`, and the skills update script.
- A change every project type of one language needs goes in
  `templates/languages/<language>/`: its `files/`, its `package.json` (the
  shared tooling), and its `language.json` tokens. A project type's token of
  the same name wins.
- A change several project types of *different* languages need (the CLI
  experience rules) goes in `templates/shared/<name>/files/`, and each project
  type opts in with `"shared": ["<name>"]`.
- A change specific to one language and product goes in
  `templates/project-types/<slug>/`. What belongs to the starter package
  (source, its tsconfig, its test config) goes in `package/`; what belongs to
  the repository root (rules, lint config) goes in `files/`. Deep language rules belong in its
  `files/docs/rules/`, not in a token value.
- A change specific to one library goes in `templates/capabilities/<slug>/`,
  along with the compatibility it declares (`projectTypes`, `languages`,
  `conflictsWith`). Declare a conflict on both sides.
- A capability that adds a dependency ships a manifest fragment of the kind its
  project types merge: `Cargo.toml` on `rust:cli`, `package.json` on
  `typescript:web`. The other kind fails composition, so a fragment is never
  silently dropped.
- A capability that has to add a line to a file its project type owns fills a
  **seam** token; it never overlays the file to get one line in. At most one
  capability per project type may fill a given seam, because the token map is
  flat and the second one would silently win:
  `cli/tests/template_tokens_test.rs` fails the build on that pair.
  Capabilities that exclude each other are exempt, since a project chooses
  exactly one of them (both routers define `STACK_LINE`). A seam that does not
  exist yet is a change to the project type: one more empty token in its
  `project-type.json`, and the line that carries it.
- Never duplicate a shared file into a project type or a capability just to
  tweak one line. Add a `{{TOKEN}}` in the shared file and give it a value in
  the `project-type.json` or `capability.json` of whichever tag knows the
  answer.

## Skills

Downloaded scaffolder skills and generated project skills are selected
independently. The local CLI conventions skill is shared through
`templates/shared/cli/files/.agents/skills/cli-command-conventions/`. The
scaffolder's local skill links to that source, and projects opting into the
`cli` layer receive the skill and its Claude link during composition.

- **This repo's downloaded skills** (`.agents/skills`, tracked in
  `skills-lock.json`) are local tooling for people working on the scaffolder.
  Install one with `skills add ...` and commit the lock. No manifest change is
  needed, and nothing about generated projects changes.
- **A generated project's downloaded skills** come from
  [`skills-manifest.json`](skills-manifest.json), which is keyed by tag in
  three sections: `global` (every project), `projectTypes` (keyed by project
  type key), and `capabilities` (keyed by capability key). A project gets the
  union of the three lists that apply to it. Adding a skill for new projects
  means adding its full source spec (the string `npx skills add` receives:
  `owner/repo`, or `owner/repo/path/to/skill` when the SKILL.md is not at the
  repository root) to the right section. A new tag needs an entry here, even
  an empty one, and its compatibility is declared in `templates/` rather than
  here: the manifest only says what each tag installs.

The manifest is live: the scaffolder installs the selected specs with `npx
skills add` inside the new project, so a spec added here is installed by the
next run. `pbakaus/impeccable` is the one spec not handed to `npx skills`,
because it installs itself through its own CLI. That CLI installs into the
nearest enclosing `.git`, so its command sets `pins_project_root` and the
runner pins the root to the new project (`cli/src/skills/project_root.rs`). The
generated project is told
which of its skills are self-installing through the `SELF_INSTALLING_SKILLS`
token, so its own `scripts/skills/update-skills.sh` can update them the same
way. Another self-installing skill means teaching
`cli/src/skills/commands.rs` about it and that script how to update it. A new
project type wires that one script to its own task runner (`pnpm skills:update`
from the TypeScript language layer, `just skills-update` on `rust:cli`), or
runs `./scripts/skills/update-skills.sh` directly when it has none (`game`).

`cli/tests/skills_manifest_test.rs` guards the manifest's invariants: every
spec well formed and unique, a non-empty `global`, and the tags the manifest
names being exactly the tags `templates/` declares. See the skills section of
[`docs/scaffolder.md`](docs/scaffolder.md).

## Rust conventions

- One module per file; keep files small (~400 lines of production code is the
  smell threshold). Inline tests do not count toward the production threshold,
  but they remain subject to modularity review. Model parent/child
  relationships through the directory tree, mirroring the code's ownership.
- Apply the same modularity standard to unit tests, test-only modules,
  integration tests, test support, harnesses, and fixtures. Split large or
  multi-responsibility suites by behavior or subsystem, and compose fixtures
  from focused helpers instead of building monolithic test infrastructure.
- Use `anyhow` with `.context(...)` for error messages the user will read.
- Document exported items with `///` doc comments.
- Do not use em dashes in comments or output. Prefer a colon or a hyphen.
- Keep functions short (<= 45 lines).

## TDD

Implement with red/green TDD by default. The pure logic (merge, tokens,
overlay, catalog) is unit-tested inline; `cli/tests/` composes the **real**
templates end-to-end. Run `cargo test` and `cargo clippy` before finishing.

## Finishing a plan

When a plan is implemented, run these steps in order without waiting for the
user to request either review.

1. **Resolve loose ends.** Finish remaining tasks and resolve open questions.
2. **Run `/avandar-code-review` across the branch.** Fix every violation it
   finds, re-run `cargo test` and `cargo clippy`, and commit the fixes when
   authorized.
3. **Run the full `/diff-review` in Initial mode** (never walkthrough-only
   mode) after the checks pass. When a walkthrough is required as a
   deliverable, copy the generated walkthrough Markdown to
   `docs/code-walkthroughs/{YYYY-MM-DD}_<milestone>-<plan-slug>.md` (for
   example `2026-11-20_m0-test-rig.md`). Omit the milestone and its hyphen
   when there is none. Commit the Markdown when authorized. Keep walkthrough
   PDFs out of Git.

When commits are deferred, review the uncommitted changes and save any
required walkthrough in the working tree. Ask for full-branch review only
after any required walkthrough Markdown is committed. Merge only with
explicit approval.

### Status checklist

End every phase of work (spec, plan, implementation, loose ends, code review,
walkthrough) with this checklist so the user can see where things stand on
returning. Use `✅` for completed phases and `[ ]` for pending phases.

It is your choice, based on the scope of work, when a spec, plan, or code
walkthrough is unnecessary to produce as a deliverable. Sometimes a plan
may be necessary but a spec or walkthrough are not. There is no hard and
fast rule. Use your judgement.

Start each skipped item with `⏭️`, strike through the phase label
with `~~`, and append `(skipped)` outside the strikethrough.

Keep the last item at `❌` until each of the six phases is `✅` or `⏭️` and
any required walkthrough Markdown is committed. Then switch it to `👍` to
show the branch is ready for full-branch review.

Place the checklist before `Next Actions`. The review items refer to
`/avandar-code-review` and the walkthrough produced by the full `/diff-review`.

```markdown
- ⏭️ ~~Spec written~~ (skipped)
- ⏭️ ~~Plan written~~ (skipped)
- ✅ Implementation complete
- [ ] Resolved loose ends
- [ ] Finished avandar code review
- ⏭️ ~~Produced code walkthrough~~ (skipped)
- ❌ Ready for full-branch review, awaiting approval
```

## Keeping docs current

When you add or change a project type, a capability, a composition technique,
or the CLI's behavior, update `docs/scaffolder.md` and this file in the same
change.
