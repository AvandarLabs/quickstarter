# Listing conventions

Use one shared listing view per CLI for all inventories. Callers supply rows,
column names, searchable fields, optional grouping and detail data. The view
owns layout, theme, alignment, search, navigation, pagination and interaction.
Do not hand-print an independent table for each command.

- Every listing accepts positional search words. Bare listing and explicit
  `list` accept the same filter: `tool things words` and
  `tool things list words`. Every word narrows using case-insensitive substring
  matching across the declared searchable fields. Never search secret values.
- Groups are a view parameter. A row carries a group key and the view chooses
  its heading. Group keys are searchable; every group with surviving rows keeps
  its heading even when the heading itself does not match.
- On a human terminal, an unfiltered listing always opens the searchable view,
  regardless of terminal height or row count. Support arrows and j/k,
  bold-green selection, `/` live filtering and Return for details. Additional
  movement keys such as ctrl-j/ctrl-k, u/d, g/G may complement these.
- A supplied filter means print and return, with pagination when needed. Piped
  output and agent/unattended output are plain and parseable, never forced into
  a selector. Zero matches exits 1; successful matches exit 0.
- Return means **show details**, never execute the listed command. Only invoke
  an entry's `--help` when source inspection proves it is side-effect-free;
  otherwise show known fields. An alias may expand to anything.
- A true `list` action earns singular/plural command spellings through one
  shared inflection mechanism. Bare invocation of that listing means `list`.
  Do not add a fake `list` action to a non-listing command just to gain an alias.
  This inventory-specific behavior takes precedence over the general action
  wizard for a multi-action workflow.
- Keep widths consistent across groups and cap long cells so neighboring
  columns remain visible. Keep filtering, grouping, sizing and key transitions
  pure and testable independently of terminal drawing.
