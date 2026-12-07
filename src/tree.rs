//! Pattern: Strategy + Registry - the one trait every platform adapter implements, and the adapters of this platform.

use fs_kernel_registry::{Keyed, Refused, Registry};

use crate::{Error, Read, UiNode};

/// Pattern: Strategy - read-only, structure-only view of a foreign program. Implemented only by adapters of this crate
/// (nodes cannot be built outside).
pub trait UiTree: Keyed {
    /// The application of the token's process id, and no other one.
    ///
    /// # Errors
    /// [`Error`]: bus not reachable or no such application.
    fn app<'id>(&self, read: &Read<'id>) -> Result<UiNode<'id>, Error>;

    /// The children of a node of the same session. A password field has none.
    ///
    /// # Errors
    /// [`Error`]: the node is from another session or the call failed.
    fn children<'id>(
        &self,
        read: &Read<'id>,
        node: &UiNode<'id>,
    ) -> Result<Vec<UiNode<'id>>, Error>;
}

/// Pattern: Factory - the adapters of this platform, filled here and nowhere else. Empty where there is none yet.
///
/// # Errors
/// [`Refused`] when two adapters claim one key.
pub fn backends() -> Result<Registry<dyn UiTree>, Refused> {
    #[allow(unused_mut, reason = "no adapter on this platform yet")]
    let mut all: Registry<dyn UiTree> = Registry::new();
    #[cfg(target_os = "linux")]
    all.register(Box::new(crate::atspi::AtspiUi::default()))?;
    Ok(all)
}
