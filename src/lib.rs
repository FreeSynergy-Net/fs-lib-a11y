//! Read the structure of the window of ONE foreign program: roles and structure names, nothing else.
//!
//! Pattern: Strategy (trait [`UiTree`], one object per platform in the registry of `fs-kernel-registry`) + Capability object
//! (the token [`Read`]).
//!
//! What does not exist here: actions, input, focus, text, values, descriptions, pixels, storage. Opening and closing menus
//! comes later as a second interface with its own tokens.
//!
//! A token cannot be built by hand:
//! ```compile_fail
//! let token = fs_lib_a11y::Read { target: todo!() };
//! ```
//! A token of one session does not fit a node of another one:
//! ```compile_fail
//! use fs_lib_a11y::{Target, UiTree, with_session};
//! fn mix(tree: &dyn UiTree, a: Target, b: Target) {
//!     with_session(a, |first| {
//!         let node = tree.app(&first.read()).unwrap();
//!         with_session(b, |second| {
//!             let _ = tree.children(&second.read(), &node);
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
    clippy::disallowed_macros
)]
// The test counterpart is a server and needs `zbus::interface`; clippy reports attribute macros at crate level only.
#![cfg_attr(test, allow(clippy::disallowed_macros))]

#[cfg(target_os = "linux")]
mod atspi;
mod error;
mod node;
mod session;
mod tree;
mod walk;

pub use error::Error;
pub use node::{Kind, NodeId, Rect, UiNode};
pub use session::{Read, Session, Target, with_session};
pub use tree::{UiTree, backends};
pub use walk::{Branch, Limits, Snapshot, walk};
