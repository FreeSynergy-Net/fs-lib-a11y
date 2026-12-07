# fs-lib-a11y

Read the structure of the window of **one** foreign program through its accessibility tree: roles, and names only where a
name is structure (menu bar, menu, menu entry, button, tool bar, dialog). German: [README.de.md](README.de.md).

Pattern: Strategy (trait `UiTree`, one object per platform in the registry of `fs-kernel-registry`) + Capability object
(token `Read`).

## What it does not do
No actions, no input, no focus, no text, values or descriptions, no pixels, no storage. Nothing below a password field;
of the field itself only its place (so a picture can be blackened). Window titles and tab names count as content.

## Platforms
- Linux: AT-SPI through `atspi-proxies` / `atspi-common` 0.14.0 (pinned, wrapped, unchanged), on a bus address the
  caller hands in. The library never asks a session bus.
- Windows and macOS: no adapter yet; the crate compiles and `backends()` is empty.

## Limits (honest)
- The checks protect against our own mistakes, not against another process of the same user.
- A program that shows content as a menu entry (recent files) or in a dialog title shows it here too: read programs
  with a test profile and sample data only.
- Objects that a program embeds from another process are skipped.
- `atspi-common` 0.14.0 pulls `quick-xml` with RUSTSEC-2026-0194 through a test and proc-macro path only (fixed
  upstream, not released yet).

## Read spike
`examples/fs-a11y-read.rs` prints the tree of one process. It refuses to run outside the sealed run.

Built with help from Claude (AI). Licence: MIT OR Apache-2.0.
