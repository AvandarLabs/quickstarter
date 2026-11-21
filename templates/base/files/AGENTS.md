# Agent Rules

## Stack

{{STACK_SUMMARY}}

## Documentation

- Use `docs/` for architectural notes, design decisions, functionality
  overviews, and checklists (for example `docs/<topic>.md`). These docs exist
  so future humans and LLMs can learn the codebase quickly without having to
  read all of the source.
- **Keep the docs current as you build. This is a rule, not a suggestion.**
  Whenever you add, change, or remove a feature, module, route, data model, or
  architectural boundary, create or update the relevant file(s) in `docs/` as
  part of the same change. Treat updating the docs as part of the definition of
  done, not an afterthought.
  - New capability or subsystem: add or extend the `docs/` file that covers it.
  - Changed behavior, API, schema, or architecture: update the affected doc so
    it reflects reality. Do not leave stale descriptions behind.
  - Removed feature: delete or revise the parts of `docs/` that described it.
- Write docs at a high level: what a module or feature does, how the pieces fit
  together, and why the key decisions were made. Do not restate the code
  line by line.
- Before writing code, read the relevant files in `docs/` first (see
  "Implementation approaches").
- If Context7 MCP is configured, use it to reference the most up-to-date
  documentation of any library when you need it.

## Scope

- Only implement what is requested. Do not fix other bugs, clean up any other
  code, or do any refactors outside of what you were specifically asked to do.
- Only modify the files or directories that you are told to work on.
- If you absolutely must make modifications outside of the scope of
  files/directories you were told, then output a list of the files you changed
  that were outside of the requested scope of files. Include a 1-sentence
  explanation for each file about what changed.

## Implementation approaches

Before writing code:

- Determine which files in `docs/` are relevant to read.
- Determine which available skills are relevant. Run
  `{{SKILLS_LIST_COMMAND}}` to see what this project has installed.
- Determine which tests, if any, need to be written to test the requested
  functionality.

**Implement functionality using red/green TDD by default:**

1. **Red**: write a failing test that describes the desired behavior, and run
   it to confirm it fails for the expected reason before writing any
   implementation.
2. **Green**: write the minimum implementation needed to make the test pass,
   and run the test to confirm it passes.
3. **Refactor**: clean up the implementation while keeping the tests green.

As a rule, do not write implementation code before there is a failing test for
it. You may skip TDD only when writing a test adds no real value, for example:

- The change is trivial (e.g. copy tweaks, styling, renaming, config).
- The only test you could write would be redundant with existing coverage.
- The test would be tautological, asserting the implementation restates itself
  (e.g. simply checking that a variable is set, or that a hardcoded variable
  actually has the value we wrote).

When in doubt, write the test.

## Finishing a plan

- **Run `/avandar-code-review` after implementing any plan (and before
  `/diff-review`):** Once the plan is implemented and checks pass, resolve any
  remaining loose ends, then run `/avandar-code-review` at the end of
  implementing any plan, not only milestones. Fix every violation, re-verify
  the checks, and **commit the changes from the review**.
- **Run the full `/diff-review` and save the walkthrough in
  `docs/code-walkthroughs/`:** After `/avandar-code-review` has finished, all
  loose ends are tied up, and the review fixes are committed, run the full
  `/diff-review` skill against the branch's base comparison so every set of
  changes gets a code walkthrough. Copy the walkthrough Markdown it produces
  (and any assets it references) to `docs/code-walkthroughs/`, named with a
  date prefix and a short title naming the milestone and plan:
  `docs/code-walkthroughs/{YYYY-MM-DD}_<milestone>-<plan-slug>.md` (for
  example `docs/code-walkthroughs/2026-11-20_m0-test-rig.md`), or
  `{YYYY-MM-DD}_<plan-slug>.md` when the plan has no milestone. Do not commit
  walkthrough PDFs.
- **End every phase of work with the status checklist:** At the end of each
  phase (spec, plan, implementation, loose-end cleanup, code review, or
  walkthrough), show this checklist with `✅` for finished items and `❌` for
  unfinished ones. Keep the last item `❌` until **every** earlier item is `✅`,
  and only then switch it to `👍`. A `👍` on the last item means the branch is
  ready for full-branch review and nothing else is pending:
  - `✅` / `❌` Spec written
  - `✅` / `❌` Plan written
  - `✅` / `❌` Full plan implemented
  - `✅` / `❌` Resolved loose ends (open questions answered, straggling tasks
    done)
  - `✅` / `❌` Finished avandar code review
  - `✅` / `❌` Produced code walkthrough
  - `❌` (`👍` once all six above are `✅`) Ready for full-branch review,
    awaiting approval
- **Wait for approval:** Do not consider the branch ready for
  full-branch review until the walkthrough exists, and wait for approval
  before merging.

## Build, test, lint

{{BUILD_TEST_BLOCK}}

## General Code Style & Formatting

## Comments

- Do not use em dashes (—). Prefer a colon for explanations, or a hyphen (-)
  as a short dash for aside explanations where you would have used an em dash.
- Use block comments or docstrings to document exported or public interfaces,
  constants, objects, functions, and classes.

## Naming conventions

- Follow naming conventions for the language you are using.
- Use descriptive variable names with auxiliary verbs (e.g., isLoading,
  hasError).
- Avoid abbreviated names, such as `val`, use the full word `value`, unless
  this were to cause a naming collision with another variable in scope.
- Avoid vague names like `next`, `prev`, or `n`, that don't say what the
  variable actually actually holds. Always include a noun, such as `nextPage`,
  `prevRow` or `numPeople`.
- Builder functions for objects or classes should be named `create{Type}`.
  E.g. `createUser`
- Builder functions for strings or primitives should be named `build{Thing}`.
  E.g. `buildRoleKey`
- Builder functions that take some seed data to build an output should use the
  `*From{Seed}` format. E.g. `createUserFromId` or `buildKeyFromRole`
- Conversion or cast functions should use "to". E.g. `roleToDisplayLabel`
  or `app_type_to_key`.

## Functions & Logic

- Keep functions short (<= 45 lines).
- Extract logic into utility functions if:
  - The function will be too long otherwise
  - The logic will be reused

## Language & framework rules

The rules for this project's language and frameworks live in `docs/rules/`:

{{LANGUAGE_RULES}}
{{PROJECT_TYPE_RULES}}
{{EXTRA_RULES}}
{{LAYOUT_RULES}}

## Agent skills

- This project's agent skills are installed by two tools and neither should be
  driven by hand: `npx skills` for everything in `skills-lock.json`, and
  `npx impeccable` for the `impeccable` skill, which ships its own installer.
- **Never create or edit anything under `.agents/`, `.claude/skills/`,
  `.cursor/skills/`, or `.opencode/`.** Those directories are generated, and
  they are gitignored: `skills-lock.json` is the only skills file in git.
- {{SKILLS_RESTORE_NOTE}}
  `{{SKILLS_LIST_COMMAND}}` lists what is installed,
  `{{SKILLS_INSTALL_COMMAND}}` is the same step run on demand, and
  `{{SKILLS_UPDATE_COMMAND}}` upgrades everything to the latest.
- `{{SKILLS_UPDATE_COMMAND}}` runs `scripts/skills/update-skills.sh`, which
  updates both managers: `npx skills` for the lock, and each self-installing
  skill (the list at the top of the script) through its own CLI. Update skills
  there, never by calling one manager by hand.
- To add or remove a skill, use `npx skills add` / `npx skills remove` and
  commit the resulting `skills-lock.json` change in the same commit.
- The wrapper lives in `scripts/skills`. See [`docs/skills.md`](docs/skills.md)
  before changing it.
