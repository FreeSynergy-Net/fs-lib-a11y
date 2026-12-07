//! AT-SPI adapter (Linux).
//!
//! Pattern: Adapter + Facade over atspi-proxies/zbus - deviation: it also acts as a Protection Proxy (offers less than the
//! foreign object; Protection Proxy is not in the catalog, reported).
//!
//! Every call this module makes: `Accessible.{GetChildren, GetRole, GetState, Name}`, `Component.GetExtents` and
//! `DBus.GetConnectionUnixProcessID`. `clippy.toml` bans the rest; the test counterpart records what really goes out.

use std::sync::Mutex;
use std::time::Duration;

use fs_kernel_registry::Keyed;
use futures_lite::future::block_on;
use zbus::names::BusName;
use zbus::proxy::CacheProperties;

use crate::{Error, Kind, NodeId, Read, UiNode, UiTree};

mod calls;
#[cfg(test)]
mod counterpart;
#[cfg(test)]
mod tests;

use calls::{child_ids, describe};

const REGISTRY: &str = "org.a11y.atspi.Registry";
const ROOT: &str = "/org/a11y/atspi/accessible/root";
/// A program that does not answer must not block the reader.
const TIMEOUT: Duration = Duration::from_secs(5);

/// Pattern: Adapter - one connection per session, built from the address in the token and from nothing else.
#[derive(Default)]
pub(crate) struct AtspiUi {
    link: Mutex<Option<(u64, zbus::Connection)>>,
}

impl Keyed for AtspiUi {
    fn key(&self) -> &'static str {
        "atspi"
    }
}

impl AtspiUi {
    fn connection(&self, read: &Read<'_>) -> Result<zbus::Connection, Error> {
        let mut link = self.link.lock().map_err(|_| Error::Connect)?;
        if let Some((sid, connection)) = link.as_ref()
            && *sid == read.sid()
        {
            return Ok(connection.clone());
        }
        let connection = block_on(async {
            zbus::connection::Builder::address(read.target().address())?
                .method_timeout(TIMEOUT)
                .build()
                .await
        })
        .map_err(|_| Error::Connect)?;
        *link = Some((read.sid(), connection.clone()));
        Ok(connection)
    }
}

impl UiTree for AtspiUi {
    fn app<'id>(&self, read: &Read<'id>) -> Result<UiNode<'id>, Error> {
        let connection = self.connection(read)?;
        let pid = read.target().pid();
        block_on(async {
            let registry = NodeId {
                owner: REGISTRY.to_owned(),
                path: ROOT.to_owned(),
            };
            let bus = zbus::fdo::DBusProxy::builder(&connection)
                .cache_properties(CacheProperties::No)
                .build()
                .await
                .map_err(|_| Error::Call)?;
            // Other programs and services are on this bus too: only the process id decides.
            for id in child_ids(&connection, &registry).await? {
                let Ok(name) = BusName::try_from(id.owner.as_str()) else {
                    continue;
                };
                if bus.get_connection_unix_process_id(name).await.ok() == Some(pid) {
                    return Ok(describe(&connection, read, id).await);
                }
            }
            Err(Error::AppNotFound(pid))
        })
    }

    fn children<'id>(
        &self,
        read: &Read<'id>,
        node: &UiNode<'id>,
    ) -> Result<Vec<UiNode<'id>>, Error> {
        if node.sid != read.sid() {
            return Err(Error::ForeignNode);
        }
        if node.kind == Kind::Password {
            return Ok(Vec::new());
        }
        let connection = self.connection(read)?;
        block_on(async {
            let mut found = Vec::new();
            for id in child_ids(&connection, &node.id).await? {
                // A program may point into another one (embedding, or on purpose): that is not the approved program.
                if id.owner == node.id.owner {
                    found.push(describe(&connection, read, id).await);
                }
            }
            Ok(found)
        })
    }
}
