//! Read the structure of the window of ONE foreign program: roles and structure names, nothing else.
//!
//! Pattern: Strategy (trait [`UiTree`], one object per platform in the registry of `fs-kernel-registry`) + Capability object
//! (the token [`Read`], issued only by a [`Profile`]; what is read of a role is data of the profile).
//!
//! What does not exist here: actions, input, focus, text, values, descriptions, pixels, storage. Opening and closing menus
//! comes later as a second interface with its own tokens.
//!
//! A session is opened, a profile issues the token, an adapter makes the handle:
//! ```no_run
//! use fs_lib_a11y::{Limits, Profile, Target, UiTree, walk, with_session};
//! fn read(tree: &dyn UiTree, a: Target) {
//!     with_session(a, |session| {
//!         let token = Profile::session().read(&session).unwrap();
//!         let ui = tree.open(&token).unwrap();
//!         let node = ui.app().unwrap();
//!         let _ = ui.children(&node);
//!         let _ = walk(ui.as_ref(), Limits::default());
//!     });
//! }
//! ```
//! A token cannot be built by hand:
//! ```compile_fail
//! let token = fs_lib_a11y::Read { target: todo!() };
//! ```
//! A session alone gives no token:
//! ```compile_fail
//! fn take(session: fs_lib_a11y::Session<'_>) {
//!     let _ = session.read();
//! }
//! ```
//! A node of one session does not fit the handle of another one:
//! ```compile_fail
//! use fs_lib_a11y::{Profile, Target, UiTree, with_session};
//! fn mix(tree: &dyn UiTree, a: Target, b: Target) {
//!     with_session(a, |first| {
//!         let ui = tree.open(&Profile::session().read(&first).unwrap()).unwrap();
//!         let node = ui.app().unwrap();
//!         with_session(b, |second| {
//!             let other = tree.open(&Profile::session().read(&second).unwrap()).unwrap();
//!             let _ = other.children(&node);
//!         });
//!     });
//! }
//! ```

#![forbid(unsafe_code)]
#![cfg_attr(
    not(target_os = "linux"),
    allow(dead_code, reason = "no adapter on this platform yet")
)]
#![deny(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros,
    unfulfilled_lint_expectations
)]
// The test counterpart is a server and needs `zbus::interface`; clippy reports attribute macros at crate level only.
#![cfg_attr(test, allow(clippy::disallowed_macros))]

#[cfg(target_os = "linux")]
mod atspi;
mod error;
mod node;
mod profile;
mod session;
mod tree;
mod walk;

pub use error::Error;
pub use node::{Kind, NodeId, Rect, UiNode};
pub use profile::Profile;
pub use session::{Read, Session, Target, with_session};
pub use tree::{Children, UiConn, UiTree, backends};
pub use walk::{Branch, Limits, Snapshot, walk};
