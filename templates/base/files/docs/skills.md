# Agent skills

This project ships a curated set of agent skills so every coding agent working
here starts with the same tooling. This document explains how they get onto
disk and who owns what.

## Two managers, one wrapper

Downloaded skills come from up to two tools:

- **`npx skills`** installs everything listed in `skills-lock.json`. It writes
  the real skill directories to `.agents/skills/`, symlinks them into
  `.claude/skills/` for Claude Code, and relies on Cursor, OpenCode, and Codex
  reading `.agents/skills/` natively.
- **`npx impeccable`** installs the `impeccable` skill, on a project with a web
  frontend (it is a frontend design skill). It ships its own installer and
  writes a copy per frontend (`.agents`, `.claude`, `.cursor`,
  `.opencode`) plus its hook manifests, so it is never in `skills-lock.json`.

One wrapper and one script cover both, so there is a single place to ask what
is installed and a single place to bring it up to date:

- `{{SKILLS_LIST_COMMAND}}`: merged listing of every skill, flagging any that are missing.
- `{{SKILLS_INSTALL_COMMAND}}`: install the locked skills that are not on disk yet.
- `{{SKILLS_UPDATE_COMMAND}}`: update every skill, from both managers.

The first two run this project's own skills tooling under `scripts/skills`.
`{{SKILLS_UPDATE_COMMAND}}` runs `scripts/skills/update-skills.sh`, which is a
plain shell script on purpose: updating skills is the one thing every project
does the same way whatever it is written in, so it does not go through the
language's own tooling. The script updates everything in the lock with
`npx skills update`, then updates each self-installing skill through its own
CLI. That list is at the top of the script, written when the project was
scaffolded:

```sh
SELF_INSTALLING_SKILLS="{{SELF_INSTALLING_SKILLS}}"
```

An empty list means this project has no self-installing skill.

Let each manager maintain its own per-frontend symlinks and copies.

## What git tracks

Git tracks `skills-lock.json` for downloaded skills. Their installed files
and Impeccable's generated Claude agents are ignored. Templates with bundled
skills (`cli-command-conventions` on CLI templates, `make-game-v0` on `game`)
also track those directories in `.agents/skills/` and their links in
`.claude/skills/`, so they are available as soon as the project is cloned.

Installing restores the set of downloaded skills recorded in the lock:

- {{SKILLS_RESTORE_NOTE}}
  Installing adds whatever the lock asks for that is not already on disk and
  leaves everything else untouched. A complete project makes no network calls
  at all, so it stays fast.
- Install and update are separate for the same reason a package manager keeps
  them separate: `{{SKILLS_INSTALL_COMMAND}}` materializes what is locked without
  upgrading anything, and `{{SKILLS_UPDATE_COMMAND}}` is the deliberate "go get
  the latest" step.
- Where the restore runs automatically, `CI=true` or `SKIP_SKILLS_INSTALL=1`
  turns it off. No agent frontend runs in CI, so the network cost there buys
  nothing.

## Changing the skill set

Add or remove downloaded skills through their manager:

```sh
npx skills add <owner>/<repo> --skill <name> --agent claude-code cursor opencode codex
npx skills remove <name>
```

Both commands update `skills-lock.json`. Commit that change: it is what every
other clone and CI checkout installs from.

The lock was not written by hand. The scaffolder that created this project ran
`npx skills add` for each skill its manifest selects for a project of this
shape, and those installs wrote `skills-lock.json`. That is why a fresh project
starts with a curated list rather than an empty one; from here on the lock is
this repository's own, and the commands above are what change it.
