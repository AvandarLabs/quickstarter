---
name: cli-command-conventions
description: Use when designing, implementing, reviewing, or testing CLI commands, shell scripts, wrappers, arguments, options, help, prompts, menus, listings, terminal UIs, or terminal output.
---

# CLI command conventions

Give people a discoverable terminal interface and give scripts the same
capabilities through explicit inputs and stable outputs. Apply this contract
to every command, including small wrappers and launchers. Read the project's
implementation rules for its argument parser, prompts, and theme.

## Commands and help

- Support `-h` and `--help` at the root and every subcommand. Help takes
  precedence over validation, dependency checks, configuration and file reads,
  prompts, and side effects. Write it to stdout and exit 0, even outside a
  project directory. Honor `--` as the end of options so a literal `--help`
  can be passed as data.
- Include a one-line purpose, a synopsis, subcommands, arguments, options,
  accepted values, defaults, and worked examples. Use `[optional]`,
  `<required>`, `...`, and `|` to express the syntax. Give substantial commands
  at least two examples. One is enough for a small wrapper.
- Keep parsing, help, and prompts aligned with one command definition. Update
  help alongside interface changes. Reject unknown options and invalid
  combinations explicitly. Usage errors print the relevant usage and a
  recovery hint to stderr and exit nonzero. Use exit 2 for usage errors when
  consistent with the CLI's published exit codes.

## Interactive and unattended inputs

- Every action and value has a subcommand, flag, or argument. A fully
  specified invocation and an explicit unattended mode never open a prompt.
  Missing required input in unattended mode fails promptly with the exact
  flag or invocation that would supply it.
- With a usable terminal, a bare root or group with multiple actions opens an
  action menu. A bare command with configurable inputs opens its full wizard,
  whether reached through that menu or typed directly. Offer every applicable
  input, including optional ones and their visible defaults. Ask for the mode
  before inputs that depend on it. A command that takes no inputs can run
  directly. Inventories follow the listing rules linked below.
- Resolve explicit values first, then saved configuration for settings users
  regularly repeat. Outside the full wizard, resolved values skip their
  prompts. Prompt interactively for remaining required inputs. Apply documented
  defaults when running unattended, and fail for required values still missing.
  In the full wizard, offer saved and built-in defaults for review or editing.
- Centralize prompt handling. Describe the subject, answering flag, choices,
  and default. Use single-select for one fixed choice and multi-select when
  several choices are allowed. Read from the controlling terminal when stdin
  carries data. Draw on the terminal or stderr, keeping stdout clean.
- Choice menus, including yes/no, support Up/Down and j/k with wrapping, g/G
  for first/last, and Enter to confirm. Mark selection with a textual cursor
  and bold green when color is enabled. Show key hints, allow editing, and
  keep invalid input distinct from accepting a default. Escape, Ctrl-C, EOF,
  and any advertised quit key cancel promptly, restore the terminal, and stop
  further side effects.

## Output and feedback

| Surface | Contract |
| --- | --- |
| Data | Stdout contains the documented result, such as a path, URL, or JSON. Preserve spaces and quoting. Use stable, parseable output for scripts. |
| Progress | Announce work on stderr before it starts. Report meaningful phases and periodic updates during long silent work, including with redirected streams. Flush promptly. Reserve verbose mode for diagnostic detail. |
| Success | Use green and ✅ for a useful completion message on stderr. Exit 0 only when the requested work succeeded. Report partial failure accurately. |
| Warning | Use yellow and ⚠️ on stderr. |
| Error | Use red and ❌ on stderr with the concrete cause. On the next line, indent the yellow ⚠️ recovery hint by two spaces. Give the command, flag, or other actionable next step. Exit nonzero. |
| Styling | Use a shared semantic theme for headings, accents, values, muted text, status, prompts, and selection. Assume a dark terminal and keep foreground colors high contrast. Use bright tones when using the ANSI palette. |
| Plain output | Disable color and control sequences on non-terminal output, when `NO_COLOR` is nonempty, or when `TERM=dumb`. Preserve readable status, selection markers, and recovery text. |

```text
❌ tool: Could not read project settings.
  ⚠️ Run tool config check --project demo to locate the invalid setting.
```

## Listings and full-screen views

- For inventory, search, or detail views, read [listing conventions](references/listings.md).
  A list's Enter action displays details. Menu confirmation selects an action.
- For interactive full-screen interfaces, read [terminal UI conventions](references/terminal-ui.md).
  Make actions discoverable without memorizing keybindings.

## Reliability and verification

- Validate cheap preconditions before expensive work or mutations. Check for
  existing resources and distinguish absence from lookup or authentication
  failure. Fail closed when the result is uncertain. Discover tools and paths
  portably. Startup hooks check dependencies, provision them where the project
  permits, and recheck before use.
- Propagate subprocess failures and surface meaningful diagnostics without
  leaking secrets or polluting structured output. Keep arguments as data
  when invoking subprocesses. Clean up only resources owned by the failed
  operation and explain how to retry safely.
- Verify the normal entry points with red/green tests for changed behavior.
  Test side-effect-free help, bad usage, full-wizard optional inputs, explicit
  unattended arguments, streams under redirection, plain mode, early progress,
  recovery hints, and exit codes. Exercise keyboard navigation, cancellation,
  terminal restoration, and listing or palette behavior where applicable.
  Keep decisions testable apart from terminal rendering and isolate external
  services and filesystem mutations. Run the project's required checks.
