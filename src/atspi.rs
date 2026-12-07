//! AT-SPI adapter (Linux).
//!
//! Pattern: Adapter + Facade over atspi-proxies/zbus - deviation: it also acts as a Protection Proxy (offers less than the
//! foreign object; Protection Proxy is not in the catalog, reported).
//!
//! Every call this module makes: `Accessible.{GetChildren, GetRole, GetState, Name}`, `Component.GetExtents` and
//! `DBus.GetConnectionUnixProcessID`. `clippy.toml` bans the other ways we know of (a deny list); the test counterpart records what really goes out.

use std::time::Duration;

use fs_kernel_registry::Keyed;
use futures_lite::future::block_on;
use zbus::names::BusName;
use zbus::proxy::CacheProperties;

use crate::{Children, Error, NodeId, Read, UiConn, UiNode, UiTree};

mod calls;
#[cfg(test)]
mod counterpart;
#[cfg(test)]
mod refused;
#[cfg(test)]
mod tests;

use calls::{child_ids, describe};

const REGISTRY: &str = "org.a11y.atspi.Registry";
const ROOT: &str = "/org/a11y/atspi/accessible/root";
/// A program that does not answer must not block the reader.
const TIMEOUT: Duration = Duration::from_secs(5);

/// Pattern: Abstract Factory - makes the handle of a session; holds nothing itself.
pub(crate) struct AtspiUi;

impl Keyed for AtspiUi {
    fn key(&self) -> &'static str {
        "atspi"
    }
}

impl UiTree for AtspiUi {
    fn open<'id>(&self, read: &Read<'id>) -> Result<Box<dyn UiConn<'id> + 'id>, Error> {
        // The address comes from the token and from nowhere else.
        let connection = block_on(async {
            zbus::connection::Builder::address(read.target().address())?
                .method_timeout(TIMEOUT)
                .build()
                .await
        })
        .map_err(|_| Error::Connect)?;
        Ok(Box::new(AtspiConn {
            connection,
            read: read.held(),
        }))
    }
}

/// Pattern: Proxy - one connection for one session; dropping the handle closes it.
struct AtspiConn<'id> {
    connection: zbus::Connection,
    read: Read<'id>,
}

impl Drop for AtspiConn<'_> {
    fn drop(&mut self) {
        // `close` takes the connection by value; the clone shares the one socket, which is shut down here.
        let _ = block_on(self.connection.clone().close());
    }
}

impl<'id> UiConn<'id> for AtspiConn<'id> {
    fn app(&self) -> Result<UiNode<'id>, Error> {
        let pid = self.read.target().pid();
        block_on(async {
            let registry = NodeId {
                owner: REGISTRY.to_owned(),
                path: ROOT.to_owned(),
            };
            let bus = zbus::fdo::DBusProxy::builder(&self.connection)
                .cache_properties(CacheProperties::No)
                .build()
                .await
                .map_err(|_| Error::Call)?;
            // Other programs and services are on this bus too: only the process id decides.
            for id in child_ids(&self.connection, &registry).await? {
                // Unique names only: a well-known name could change its owner after the process id check.
                if !id.owner.starts_with(':') {
                    continue;
                }
                let Ok(name) = BusName::try_from(id.owner.as_str()) else {
                    continue;
                };
                if bus.get_connection_unix_process_id(name).await.ok() == Some(pid) {
                    return Ok(describe(&self.connection, &self.read, id).await);
                }
            }
            Err(Error::AppNotFound(pid))
        })
    }

    fn children(&self, node: &UiNode<'id>) -> Result<Children<'_, 'id>, Error> {
        if node.sid != self.read.sid() {
            return Err(Error::ForeignNode);
        }
        if !node.descend {
            return Ok(Box::new(std::iter::empty()));
        }
        let mut ids = block_on(child_ids(&self.connection, &node.id))?;
        // A program may point into another one (embedding, or on purpose): that is not the approved program.
        ids.retain(|id| id.owner == node.id.owner);
        Ok(Box::new(ids.into_iter().map(|id| {
            block_on(describe(&self.connection, &self.read, id))
        })))
    }
}
