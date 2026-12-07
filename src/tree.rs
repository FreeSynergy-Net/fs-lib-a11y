//! Pattern: Strategy + Registry - the one trait every platform adapter implements, and the adapters of this platform.

use fs_kernel_registry::{Keyed, Refused, Registry};

use crate::{Error, Read, UiNode};

/// Pattern: Strategy - read-only, structure-only view of a foreign program. Implemented only by adapters of this crate
/// (nodes cannot be built outside).
pub trait UiTree: Keyed {
    /// A handle for the program of the token. It owns the connection and closes it when it is dropped.
    ///
    /// # Errors
    /// [`Error::Connect`] when the bus cannot be reached.
    fn open<'id>(&self, read: &Read<'id>) -> Result<Box<dyn UiConn<'id> + 'id>, Error>;
}

/// Pattern: Iterator - the children of a node, each one described only when it is asked for.
pub type Children<'a, 'id> = Box<dyn ExactSizeIterator<Item = UiNode<'id>> + 'a>;

/// Pattern: Proxy - the handle of one session to one program. Deviation: it offers far less than the program does.
pub trait UiConn<'id> {
    /// The application of the token's process id, and no other one.
    ///
    /// # Errors
    /// [`Error`]: no such application or the call failed.
    fn app(&self) -> Result<UiNode<'id>, Error>;

    /// The children of a node of the same session. A password field has none.
    ///
    /// # Errors
    /// [`Error`]: the node is from another session or the call failed.
    fn children(&self, node: &UiNode<'id>) -> Result<Children<'_, 'id>, Error>;
}

/// Pattern: Factory - the adapters of this platform, filled here and nowhere else. Empty where there is none yet.
///
/// # Errors
/// [`Refused`] when two adapters claim one key.
pub fn backends() -> Result<Registry<dyn UiTree>, Refused> {
    #[allow(unused_mut, reason = "no adapter on this platform yet")]
    let mut all: Registry<dyn UiTree> = Registry::new();
    #[cfg(target_os = "linux")]
    all.register(Box::new(crate::atspi::AtspiUi))?;
    Ok(all)
}
