# Terminal UI conventions

- Provide a searchable command palette and a discoverable way to open it.
  List every user action in the palette and show its actual shortcut beside
  it. Movement, text entry, and modal answers may stay local to their view.
- Resolve keys in the context of the active view. Printable keys type into
  a search field when it has focus. Show navigation, confirm, back, and quit
  hints where people need them. Make modal dismissal predictable and restore
  focus to the view that opened the modal.
- Send the interface to the controlling terminal or terminal stderr. Keep
  stdout available for data. Use the same semantic palette as the CLI and
  retain legible selection and status cues in monochrome.
- Restore any terminal state the UI changes, including input mode, cursor
  visibility, and alternate screen, on normal exit, cancellation, and error
  paths. Cover unexpected failures with a cleanup path as well.
- Keep key classification and state transitions testable independently of
  drawing. Draw from state without mutating it. Verify that every action
  shortcut has a palette entry and every displayed hint matches a binding.
