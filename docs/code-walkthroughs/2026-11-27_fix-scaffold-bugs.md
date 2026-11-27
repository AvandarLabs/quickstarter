# Fixing Scaffold Skill Isolation, Web-Only Impeccable Scoping, and TanStack Start Lint Failures

<small>

> <table border="0">
> <tr><th colspan="2">Files</th><th colspan="2">Lines</th></tr>
> <tr><td>Changed (total)</td><td>15</td><td>Insertions (+)</td><td>346</td></tr>
> <tr><td>Added</td><td>2</td><td>Deletions (-)</td><td>35</td></tr>
> <tr><td>Deleted</td><td>0</td><td>Net change</td><td>+311</td></tr>
> </table>

</small>

## 1. Purpose

Scaffolding a fresh project exposed four defects in the generated output. When a developer scaffolded a new project into a subdirectory of an existing git repository, the `impeccable` skill<sup>G1</sup> installer walked up to the enclosing repository's<sup>G4</sup> `.git` directory and wrote files into the parent repository instead of the new project. Non-web projects (Node CLIs and Rust CLIs) also installed `impeccable` even though it is a frontend design skill, and generated projects left `impeccable`'s Claude agent<sup>G3</sup> files untracked in git. Separately, a newly scaffolded TanStack Start project failed its own `oxlint` check on its router and root route files.

This change:

- Keeps skill<sup>G1</sup> installers that search upward for `.git` inside the new project directory while they run (§4).
- Moves `impeccable` from global skills to web projects only and gitignores its generated Claude agent<sup>G3</sup> files (§5).
- Fixes the `oxlint` violations in the TanStack Start template and clarifies the em dash rule in the base template (§6).

## 2. Background technical context

```text
skills-manifest.json                     (changed)
cli/src/
├── app.rs
├── compose/
└── skills/
    ├── commands.rs                      (changed)
    ├── install.rs                       (changed)
    └── project_root.rs                  (new)
templates/
├── base/files/                          (changed)
│   └── scripts/skills/
│       └── update-skills.sh
└── capabilities/
    └── tanstack-start/                  (changed)
```

<small>

| Unit | What it is |
| --- | --- |
| `skills-manifest.json` | Lists the agent skill<sup>G1</sup> specs a scaffolded project installs, grouped into global, project-type<sup>G6</sup>, and capability<sup>G2</sup> entries. Read by `install.rs` to select skills before template composition runs. |
| `app.rs` | Orchestrates a scaffolding run: resolves CLI answers, selects skill<sup>G1</sup> specs, composes template files, installs agent skills, and then initializes git. Calls `install.rs` to select specs, `commands.rs` and `compose/` to build the template files, and `commands.rs` then `install.rs` to run the installers. |
| `compose/` | Copies the selected template layers<sup>G11</sup> into the new project directory, merges its dependency manifests, and substitutes `{{TOKEN}}` placeholders. Called by `app.rs` with the `SELF_INSTALLING_SKILLS` token<sup>G12</sup> derived from the selected skills. |
| `commands.rs` | Turns selected skill<sup>G1</sup> specs into `npx` install commands and extracts the package names of self-installing skills<sup>G8</sup> such as `impeccable`. Flags root-seeking<sup>G7</sup> commands so `install.rs` pins<sup>G5</sup> their project root. |
| `install.rs` | Reads `skills-manifest.json` to select specs for a project's tags<sup>G10</sup> and runs each planned command inside the new project directory through `ProcessRunner`. Acquires a `RootPin` from `project_root.rs` for flagged commands. |
| `project_root.rs` | Holds `RootPin`, a guard that creates a temporary empty `.git` directory before a root-seeking<sup>G7</sup> skill<sup>G1</sup> installer runs and removes it on drop. Used by `ProcessRunner` in `install.rs`. |
| `base/files/` | The base template layer<sup>G11</sup> copied into the root of every generated project regardless of language, including `.gitignore`, `AGENTS.md`, and `docs/skills.md`. Overlaid first by `compose/`. |
| `update-skills.sh` | The shell script copied into every generated project to update its installed agent skills<sup>G1</sup>. Reads the substituted `SELF_INSTALLING_SKILLS` token<sup>G12</sup> to decide whether to run `impeccable`'s own updater. |
| `tanstack-start/` | The capability<sup>G2</sup> template layer<sup>G11</sup> overlaid onto a `typescript:web` project when the user selects TanStack Start, including its starter `package/src/` files. Applied by `compose/` after the project type's<sup>G6</sup> files. |

</small>

## 3. Shape of the solution

This branch carries three strands of work. The first two strands address how `quickstarter` installs and scopes `pbakaus/impeccable` during scaffolding: strand 1 (§4) keeps `impeccable` inside the new project directory during installation, and strand 2 (§5) limits `impeccable` to web project types<sup>G6</sup> and ignores its generated Claude agent<sup>G3</sup> files. Strand 3 (§6) is independent of the skills work and fixes lint failures in the TanStack Start template files that shipped in the same branch.

During a scaffolding run, `cli/src/app.rs` selects skill<sup>G1</sup> specs from `skills-manifest.json`, composes the template files (substituting `SELF_INSTALLING_SKILLS`), runs each skill's install command through `ProcessRunner`, and only then initializes the new project's git repository.

```mermaid
%%{init: {'flowchart': {'wrappingWidth': 360}}}%%
flowchart TD
    M["skills-manifest.json lists<br/>pbakaus/impeccable under typescript:web"] --> S["install::select_specs picks specs<br/>for chosen project type"]
    S --> T["app::skill_tokens sets<br/>SELF_INSTALLING_SKILLS token"]
    S --> C["commands::install_commands marks<br/>impeccable with pins_project_root = true"]
    T --> B["compose writes project files<br/>and .gitignore"]
    C --> R["ProcessRunner::run acquires RootPin<br/>for &lt;new-project&gt;/.git"]
    B --> R
    R --> I["npx -y impeccable install stops<br/>upward search at &lt;new-project&gt;/.git"]
    I --> D["RootPin::drop removes empty<br/>&lt;new-project&gt;/.git"]
    D --> G["app::set_up_git runs git init<br/>if requested"]
```

> *Skill<sup>G1</sup> selection decides both the `SELF_INSTALLING_SKILLS` template token<sup>G12</sup> and which install commands run; `ProcessRunner::run` creates a temporary empty `.git` directory only for installers that search upward for `.git`, before git initialization runs.*
>
> **Diagram key**
>
> | | |
> | --- | --- |
> | **SELF_INSTALLING_SKILLS** | Template token<sup>G12</sup> substituted into `update-skills.sh` listing skills that update through their own CLI. |
> | **pins_project_root** | Boolean flag on `SkillCommand` marking installers that search upward for `.git`. |
> | **RootPin** | RAII guard that creates an empty `.git` directory for the installer and deletes it on drop. |

## 4. Keeping skill installers that search upward for .git inside the new project

This section covers the first strand of the branch: preventing a skill<sup>G1</sup> installer that searches upward for `.git` from writing into an enclosing repository<sup>G4</sup>.

### 4.1 impeccable writes into an enclosing git repository when run before git init

#### The Problem

With `--scope=project`, `npx impeccable install` does not install into its current working directory. Instead, it walks upward from its working directory until it finds a `.git` entry and treats that directory as the project root. In `cli/src/app.rs`, `install_agent_skills` runs after `build_project` and before `set_up_git`, so a newly scaffolded directory has no `.git` yet. When a developer scaffolds a project inside an existing git repository (for example, a new app inside a monorepo's `apps/` directory), `impeccable` walks past the new project and writes `.agents/`, `.claude/`, `.cursor/`, and `.opencode/` files into the enclosing repository<sup>G4</sup>. `impeccable` offers no CLI flag or environment variable to override its project root.

#### The Solution

The scaffolder marks commands that search upward for `.git` with `pins_project_root: true` on `SkillCommand`. While `ProcessRunner::run` executes a flagged command, `RootPin::pin(dest)` creates an empty `.git` directory inside the new project so the installer stops its upward search at `dest`, then `RootPin::drop` removes that empty directory as soon as the child process finishes.

### 4.2 RootPin creates a temporary empty .git directory only when none exists and deletes it only if still empty

To ensure the temporary `.git` directory from §4.1 is removed on both normal exit and error paths, `RootPin` in `cli/src/skills/project_root.rs` ties its creation and deletion to a Rust RAII guard rather than inline command-execution code.

**File: `cli/src/skills/project_root.rs`**

```rust {5-11,18-20}
impl RootPin {
    /// Makes `project` the root a root-seeking installer finds, creating an
    /// empty marker there unless it already has a `.git` of any kind.
    pub fn pin(project: &Path) -> Result<RootPin> {
        let marker = project.join(ROOT_MARKER_NAME);
        if marker.symlink_metadata().is_ok() {
            return Ok(RootPin { created: None });
        }
        std::fs::create_dir(&marker)
            .with_context(|| format!("creating the project root marker {}", marker.display()))?;
        Ok(RootPin { created: Some(marker) })
    }
}

impl Drop for RootPin {
    ...
    fn drop(&mut self) {
        if let Some(marker) = &self.created {
            let _ = std::fs::remove_dir(marker);
        }
    }
}
```

Two filesystem calls enforce the safety boundaries of `RootPin`:

- **Pre-existing `.git` detection uses `symlink_metadata()` instead of `exists()`.** `Path::exists()` follows symlinks and returns `false` for a broken symlink; `symlink_metadata()` detects a real `.git` directory, a git worktree's `.git` file, or any `.git` symlink and returns `RootPin { created: None }` so `Drop` never touches it.
- **Removing the temporary `.git` directory uses `std::fs::remove_dir()` instead of `remove_dir_all()`.** `remove_dir` removes only an empty directory. If an installer unexpectedly writes files inside the temporary `.git` directory, `remove_dir` fails silently on drop and leaves the directory intact for the user to inspect rather than deleting those files.

```mermaid
stateDiagram-v2
    [*] --> CheckMarker: RootPin.pin(dest)
    CheckMarker --> ExistingGit: dest/.git exists (dir, file, or symlink)
    CheckMarker --> Pinned: no dest/.git, create_dir(dest/.git)
    ExistingGit --> Untouched: Drop does nothing (created is None)
    Pinned --> Cleaned: Drop calls remove_dir, dir is empty
    Pinned --> Preserved: Drop calls remove_dir, dir is non-empty
    Untouched --> [*]
    Cleaned --> [*]
    Preserved --> [*]
```

> *`RootPin` only deletes a `.git` directory that it created itself and that remained empty during command execution.*
>
> **Diagram key**
>
> | | |
> | --- | --- |
> | **CheckMarker** | Inspects `dest/.git` via `symlink_metadata()` before creating anything. |
> | **ExistingGit** | A `.git` directory, worktree file, or symlink was already present (`created: None`). |
> | **Pinned<sup>G5</sup>** | `RootPin` created a temporary empty `dest/.git` directory (`created: Some(path)`). |
> | **Untouched** | Pre-existing `.git` entry left unmodified when `RootPin` drops. |
> | **Cleaned** | Temporary empty `dest/.git` removed by `std::fs::remove_dir`. |
> | **Preserved** | Non-empty temporary `dest/.git` left on disk because `remove_dir` refuses non-empty directories. |

### 4.3 ProcessRunner creates the temporary .git directory only for commands marked with pins_project_root

To limit the temporary `.git` directory from §4.2 to installers that need it, `cli/src/skills/commands.rs` sets `pins_project_root: true` only on `impeccable_install_command()`; `skills_add_command()` sets it to `false` because `npx skills add` installs directly into its working directory. `ProcessRunner::run` in `cli/src/skills/install.rs` reads `command.pins_project_root` before spawning the child process.

**File: `cli/src/skills/install.rs`**

```rust {3-6}
impl CommandRunner for ProcessRunner {
    fn run(&self, command: &SkillCommand, dest: &Path) -> Result<()> {
        let _pin = command
            .pins_project_root
            .then(|| RootPin::pin(dest))
            .transpose()?;
        let status = Command::new(&command.program)
            ...
```

Binding the guard to `_pin` (rather than `_`) keeps the `Option<RootPin>` alive until the end of `run`, after `.status()` returns. If `Command::new(...).status()` fails to spawn or exits non-zero, Rust drops `_pin` when returning early and still removes the empty `.git` marker.

## 5. Installing impeccable only on web projects and gitignoring its generated Claude agent files

This section covers the second strand of the branch: restricting `pbakaus/impeccable` to web project types<sup>G6</sup> and preventing its generated Claude agent<sup>G3</sup> files from appearing as untracked files in git status.

### 5.1 Non-web projects installed impeccable when it was listed as a global skill

#### The Problem

`skills-manifest.json` previously listed `"pbakaus/impeccable"` in its `"global"` array, so every scaffolded project (including `typescript:node` and `rust:cli`) installed `impeccable`, wrote four copies of its skill<sup>G1</sup> (one each for `.agents/`, `.claude/`, `.cursor/`, and `.opencode/`, accounting for most of the ~14MB and 600+ files of vendored skills), substituted `SELF_INSTALLING_SKILLS="impeccable"` into `scripts/skills/update-skills.sh`, and shipped a hardcoded `SELF_INSTALLING_SKILLS="impeccable"` example in `docs/skills.md`.

#### The Solution

Moving `"pbakaus/impeccable"` from `"global"` to `"projectTypes"."typescript:web"` in `skills-manifest.json` changes the selected spec<sup>G9</sup> list returned by `install::select_specs` in `cli/src/app.rs`. Downstream, `app::skill_tokens` calls `commands::self_installing_skill_names(&specs)` to compute `SELF_INSTALLING_SKILLS`:

| Project type | Selected specs include `pbakaus/impeccable` | `SELF_INSTALLING_SKILLS` token |
| --- | --- | --- |
| `typescript:web` | Yes | `"impeccable"` |
| `typescript:node` | No | `""` |
| `rust:cli` | No | `""` |

When `SELF_INSTALLING_SKILLS` is empty, `scripts/skills/update-skills.sh` skips the self-installing loop and only runs `npx --yes skills update --project --yes`. A new test in `cli/tests/skills_manifest_test.rs` (`impeccable_is_installed_only_for_web_project_types`) enforces that only project types<sup>G6</sup> in `WEB_PROJECT_TYPES` (`&["typescript:web"]`) select `IMPECCABLE_SPEC`, and `cli/tests/real_templates_test.rs` verifies the substituted token<sup>G12</sup> for each project type.

### 5.2 Gitignoring impeccable's generated Claude agent files without hiding project agents

In addition to `.agents/`, `.claude/skills/`, `.cursor/`, and `.opencode/`, `impeccable` writes Claude agent<sup>G3</sup> definitions into `.claude/agents/impeccable-*.md`. Those files were previously untracked after scaffolding a web project. `templates/base/files/.gitignore` now adds `.claude/agents/impeccable-*.md` under its commented Agent skills<sup>G1</sup> section. Ignoring only the `impeccable-*.md` glob keeps any custom Claude agents a team adds to `.claude/agents/` tracked in git.

## 6. Fixing TanStack Start template lint failures and clarifying the base template em dash rule

This section is independent of the skills changes in §§4-5 and shipped in the same branch so a freshly scaffolded TanStack Start project passes its own `pnpm check` (including oxlint and TypeScript) with zero edits.

### 6.1 getRouter in router.tsx failed oxlint without an explicit return type

#### The Problem

The generated project's `oxlint` configuration requires explicit return types on exported functions. In `templates/capabilities/tanstack-start/package/src/router.tsx`, `export function getRouter()` relied on return-type inference because TanStack Router's return type encodes the full generated `routeTree` type and is impractical to write by hand.

#### The Solution

Extracting a private helper `_createAppRouter()` lets TypeScript infer the full router type once, export it as `AppRouter`, and annotate `getRouter(): AppRouter` explicitly without spelling out TanStack Router's generic signature.

**File: `templates/capabilities/tanstack-start/package/src/router.tsx`**

```typescript {1,9,17-19,24}
function _createAppRouter() {
  return createRouter({
    routeTree,
    scrollRestoration: true,
  });
}

/** The application's router, with the full type of its route tree. */
export type AppRouter = ReturnType<typeof _createAppRouter>;

/**
 * Creates the application router. TanStack Start calls `getRouter` to build a
 * fresh router instance for every request (server) and once on the client. The
 * route tree is generated automatically by Start from the files in
 * `src/routes`. Do not edit `routeTree.gen.ts` by hand.
 */
export function getRouter(): AppRouter {
  return _createAppRouter();
}

// Register the router instance for full type safety across the app.
declare module "@tanstack/react-router" {
  interface Register {
    router: AppRouter;
  }
}
```

The module augmentation for `@tanstack/react-router` also reuses `AppRouter` directly instead of `ReturnType<typeof getRouter>`, and the leading underscore on `_createAppRouter` follows the generated project's convention for non-exported top-level helpers.

### 6.2 Route.head in routes/__root.tsx failed oxlint with a concise arrow body

#### The Problem

The generated project's `oxlint` rules require block bodies with explicit `return` statements on arrow functions. `Route`'s `head` callback in `templates/capabilities/tanstack-start/package/src/routes/__root.tsx` used a concise parenthesized object return (`head: () => ({ ... })`).

#### The Solution

Converting `head` to a block body with an explicit `return { ... }` satisfies the lint rule with identical runtime behavior.

**File: `templates/capabilities/tanstack-start/package/src/routes/__root.tsx`**

```typescript {2-3,9-10}
export const Route = createRootRoute({
  head: () => {
    return {
      meta: [
        { charSet: "utf-8" },
        { name: "viewport", content: "width=device-width, initial-scale=1" },
        { title: "{{PROJECT_NAME}}" },
      ],
    };
  },
  component: RootComponent,
});
```

### 6.3 Clarifying the em dash rule in the base AGENTS.md

In the same commit as the TanStack Start lint fixes, `templates/base/files/AGENTS.md` replaces the literal em dash character in its comment rule with `U+2014` so generated projects state the code point unambiguously.

## 7. Decisions

- **Create a temporary empty `.git` directory (`RootPin`) during skill<sup>G1</sup> installation rather than running `git init` before installing skills.** Moving `git init` ahead of `install_agent_skills` was rejected because `--no-git` scaffolds must not create a git repository, and `git init` also creates the initial commit that includes `skills-lock.json` written by the skills step. Evidence that would reverse this: `impeccable` adding a `--project-root` flag or environment variable.
- **Remove the temporary `.git` marker with `std::fs::remove_dir` rather than `remove_dir_all`.** Recursive deletion was rejected so that if any tool unexpectedly writes files into the temporary `.git`, those files stay visible instead of being deleted silently. Evidence that would reverse this: a supported root-seeking<sup>G7</sup> installer that legitimately writes disposable files into `.git`.
- **List `pbakaus/impeccable` only under `typescript:web` in `skills-manifest.json` rather than in `global`.** Keeping it global was rejected because Node CLI and Rust CLI projects have no browser UI and incurred four unused copies of `impeccable` (most of the ~14MB and 600+ files of vendored skill<sup>G1</sup> content). Evidence that would reverse this: adding another web UI project type<sup>G6</sup>, which should be added to both `skills-manifest.json` and `WEB_PROJECT_TYPES` in `cli/tests/skills_manifest_test.rs`.
- **Gitignore only `.claude/agents/impeccable-*.md` rather than all of `.claude/agents/`.** Ignoring the entire directory was rejected so generated projects can commit their own custom Claude agents<sup>G3</sup>. Evidence that would reverse this: `impeccable` changing its generated agent filename prefix.
- **Derive `AppRouter` from a private `_createAppRouter()` helper rather than hand-writing TanStack Router's generic return type on `getRouter`.** Hand-writing the generic type was rejected because it depends on the generated `routeTree` type and breaks whenever routes change. Evidence that would reverse this: TanStack Start shipping a built-in router type helper or `oxlint` relaxing explicit return types for router factories.

## 8. Deliberately not handled

- **`npx skills add` commands do not create a temporary `.git` directory.** `npx skills add` installs into its working directory rather than searching upward for `.git`, so `skills_add_command` leaves `pins_project_root` as `false`.
- **Non-empty temporary `.git` directories are not force-deleted.** `RootPin::drop` intentionally leaves a marker directory behind if something wrote into it.
- **`scripts/skills/update-skills.sh` does not create a temporary `.git` directory when updating `impeccable` inside a nested project that has no `.git` of its own.** After scaffolding finishes, normal projects either have their own `.git` from `set_up_git` or opted out with `--no-git`.
- **The network-bound `npx impeccable` integration test is `#[ignore]` by default.** `the_real_impeccable_installer_writes_only_inside_the_project` in `cli/tests/skill_install_scope_test.rs` requires network access and is run on demand with `-- --ignored`; offline CI runs the stand-in root-seeking<sup>G7</sup> script tests.

<div style="page-break-before: always"></div>

## Appendix A. Manual testing

<small>

1. Run the Rust unit and integration test suite and clippy checks from `cli/`:

   ```sh
   cd cli && cargo test && cargo clippy --all-targets
   ```

   Expected: 236 tests pass, 0 fail, 1 ignored (`the_real_impeccable_installer_writes_only_inside_the_project`), and `cargo clippy --all-targets` exits cleanly with no warnings.

2. Run the offline skill<sup>G1</sup>-install-scope tests:

   ```sh
   cd cli && cargo test --test skill_install_scope_test
   ```

   - **Before this change:** an installer that walks upward for `.git` wrote `.claude/agents/impeccable-stand-in.md` into the enclosing repository<sup>G4</sup>.
   - **Now:** `an_unpinned_root_seeking_installer_escapes_into_the_enclosing_repository` reproduces the escape, and `a_pinned_installer_writes_only_inside_the_project` confirms a pinned<sup>G5</sup> installer writes only inside the new project and removes its temporary `.git` marker.

3. Optionally (requires network access), run the ignored real `npx impeccable` scope test:

   ```sh
   cd cli && cargo test --test skill_install_scope_test -- --ignored
   ```

   Expected: 1 test passes, with `.agents/skills/impeccable/SKILL.md` created inside the nested project, zero files written in the enclosing repo<sup>G4</sup>, and no `.git` left behind.

4. Run the manifest scoping guard and real-template token<sup>G12</sup> substitution tests:

   ```sh
   cd cli && cargo test --test skills_manifest_test --test real_templates_test
   ```

   - **Before this change:** `typescript:node` and `rust:cli` projects received `pbakaus/impeccable` and `SELF_INSTALLING_SKILLS="impeccable"`.
   - **Now:** only `typescript:web` selects `pbakaus/impeccable` and gets `SELF_INSTALLING_SKILLS="impeccable"`; `typescript:node` and `rust:cli` get `SELF_INSTALLING_SKILLS=""`.

5. Scaffold a fresh `typescript:web` project with `tanstack-start` inside a throwaway git repository and run `pnpm check` inside the scaffolded project:

   - **Before this change:** `impeccable` wrote files into the enclosing repo<sup>G4</sup>, `.claude/agents/impeccable-*.md` appeared untracked in `git status`, and `pnpm check` failed on `src/router.tsx` and `src/routes/__root.tsx`.
   - **Now:** no files land in the enclosing repo<sup>G4</sup>, `.claude/agents/impeccable-*.md` is gitignored, and `pnpm check` passes.

</small>

<div style="page-break-before: always"></div>

## Appendix B. Glossary

<small>

| Term | Meaning |
| --- | --- |
| **G1** Agent skill (skill) | A reusable instruction bundle installed into a scaffolded project for coding agents (Claude Code, Cursor, OpenCode, Codex) to load during development. |
| **G2** Capability | An optional or mutually exclusive add-on layer (such as `tanstack-start` or `monorepo`) layered on top of a project type<sup>G6</sup> when scaffolding. |
| **G3** Claude agent | A markdown agent definition file written under `.claude/agents/` for Claude Code. `impeccable` generates files matching `impeccable-*.md` alongside any custom agents a team commits. |
| **G4** Enclosing repository (enclosing git repository, enclosing repo) | An existing git repository that contains the directory where a developer scaffolds a new project, such as a monorepo whose `apps/` directory holds the new project. |
| **G5** Pin (pinned, pinning) | Creating a temporary empty `.git` directory inside the newly scaffolded project while a root-seeking<sup>G7</sup> skill<sup>G1</sup> installer runs, so the installer treats the new project as its root instead of an enclosing repository<sup>G4</sup> (implemented by `RootPin` and `pins_project_root`). |
| **G6** Project type (project-type) | The single primary category a developer chooses when scaffolding a project (`typescript:web`, `typescript:node`, or `rust:cli`), which selects its build system, starter files, and base skills. |
| **G7** Root-seeking | Describes a skill<sup>G1</sup> installer (such as `npx impeccable install --scope=project`) that ignores its current working directory and walks upward to the nearest `.git` entry to decide where to write files. |
| **G8** Self-installing skill | An agent skill<sup>G1</sup> (currently `pbakaus/impeccable`) that installs and updates itself through its own CLI rather than through `npx skills` and `skills-lock.json`. |
| **G9** Skill spec (spec) | The source identifier for an agent skill<sup>G1</sup> in `skills-manifest.json` (such as `pbakaus/impeccable` or `owner/repo/path/to/skill`) that tells the scaffolder what to install. |
| **G10** Tag | Either the chosen project type<sup>G6</sup> or one of the chosen capabilities<sup>G2</sup> for a scaffolding run; `skills-manifest.json` selects agent skills<sup>G1</sup> by matching a project's tags. |
| **G11** Template layer | A directory under `templates/` (base, language, shared, project type<sup>G6</sup>, or capability<sup>G2</sup>) whose files are overlaid in order to build the scaffolded project. |
| **G12** Template token (token) | A `{{TOKEN}}` placeholder inside template files (such as `{{SELF_INSTALLING_SKILLS}}` or `{{PROJECT_NAME}}`) that the scaffolder replaces with concrete values during composition. |

</small>
