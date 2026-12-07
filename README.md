# fs-lib-a11y

Read the structure of the window of **one** foreign program through its accessibility tree: roles, and names only where a
name is structure (menu bar, menu, menu entry, button, tool bar, dialog). German: [README.de.md](README.de.md).

Pattern: Strategy (trait `UiTree`, one object per platform in the registry of `fs-kernel-registry`) + Capability object
(token `Read`).

## Use
`with_session` binds a session to one program. A `Profile` issues the token `Read`; there is no other way to one.
`UiTree::open` gives a handle (`UiConn`) that owns the connection and closes it when it is dropped. `walk` reads the
tree within `Limits` (depth, nodes, deadline; the deadline is checked between nodes).

## Profiles
What is read of a role is data in the profile, not code:
- `Profile::session()`: names of menu bars, menus, menu entries, buttons, tool bars and dialogs.
- `Profile::sealed()`: the same, plus names of page tabs, list items and tree items. For runs with a throwaway test
  profile and sample data. The library does not check that a run is sealed: the caller answers for the choice.

No profile reads a password field. Profiles are not stored or configurable yet.

## What it does not do
No actions, no input, no focus, no text, values or descriptions, no pixels, no storage. Nothing below a password field;
of the field itself only its place (so a picture can be blackened). Window titles count as content; tab names too,
except in the profile `sealed`. Nothing below a node whose role cannot be read.

## Platforms
- Linux: AT-SPI through `atspi-proxies` / `atspi-common` 0.14.0 (pinned, wrapped, unchanged), on a bus address the
  caller hands in. The library never asks a session bus.
- Windows and macOS: no adapter yet; the crate compiles and `backends()` is empty.

## Limits (honest)
- The checks protect against our own mistakes, not against another process of the same user.
- A program that shows content as a menu entry (recent files) or in a dialog title shows it here too: read programs
  with a test profile and sample data only.
- Objects that a program embeds from another process are skipped.
- `clippy.toml` is a hand-written deny list against our own mistakes, not a complete positive list.

## Read spike
`examples/fs-a11y-read.rs` prints the tree of one process. It refuses to run outside the sealed run
(a heuristic that guards against mistakes).

Built with help from Claude (AI). Licence: MIT OR Apache-2.0.
