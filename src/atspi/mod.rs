//! AT-SPI adapter (Linux).
//!
//! Pattern: Adapter + Facade over atspi-proxies/zbus - deviation: it also acts as a Protection Proxy (offers less than the
//! foreign object; Protection Proxy is not in the catalog, reported).
//!
//! Every call this module makes: `Accessible.{GetChildren, GetRole, GetState, Name}`, `Component.GetExtents` and
//! `DBus.GetConnectionUnixProcessID`. `clippy.toml` bans the rest; the test counterpart records what really goes out.

use std::sync::Mutex;
use std::time::Duration;

use atspi_common::{CoordType, Role, State};
use atspi_proxies::accessible::AccessibleProxy;
use atspi_proxies::component::ComponentProxy;
use fs_kernel_registry::Keyed;
use futures_lite::future::block_on;
use zbus::names::BusName;
use zbus::proxy::CacheProperties;

use crate::node::clean;
use crate::{Error, Kind, NodeId, Read, Rect, UiNode, UiTree};

#[cfg(test)]
mod tests;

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

/// Proxies are built here only, always without property cache: a cache would fetch ALL properties (`GetAll`),
/// descriptions included.
async fn accessible<'c>(
    connection: &'c zbus::Connection,
    id: &NodeId,
) -> zbus::Result<AccessibleProxy<'c>> {
    AccessibleProxy::builder(connection)
        .destination(id.owner.clone())?
        .path(id.path.clone())?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

async fn extents(connection: &zbus::Connection, id: &NodeId) -> Option<Rect> {
    let component = ComponentProxy::builder(connection)
        .destination(id.owner.clone())
        .ok()?
        .path(id.path.clone())
        .ok()?
        .cache_properties(CacheProperties::No)
        .build()
        .await
        .ok()?;
    let (x, y, width, height) = component.get_extents(CoordType::Window).await.ok()?;
    Some(Rect {
        x,
        y,
        width,
        height,
    })
}

/// AT-SPI role to our kind: the one place of the platform mapping.
fn kind(role: Role) -> Kind {
    match role {
        Role::Application => Kind::Application,
        Role::Frame | Role::Window => Kind::Window,
        Role::MenuBar => Kind::MenuBar,
        Role::Menu | Role::PopupMenu => Kind::Menu,
        Role::MenuItem | Role::CheckMenuItem | Role::RadioMenuItem | Role::TearoffMenuItem => {
            Kind::MenuItem
        }
        Role::Button | Role::ToggleButton => Kind::Button,
        Role::ToolBar => Kind::ToolBar,
        Role::Dialog | Role::Alert | Role::FileChooser => Kind::Dialog,
        Role::PasswordText => Kind::Password,
        _ => Kind::Content,
    }
}

/// Role first; everything else depends on it.
async fn describe<'id>(connection: &zbus::Connection, read: &Read<'id>, id: NodeId) -> UiNode<'id> {
    let mut node = UiNode {
        id,
        kind: Kind::Content,
        role: "unreadable",
        name: None,
        expanded: None,
        bounds: None,
        sid: read.sid(),
        mark: read.mark(),
    };
    let Ok(proxy) = accessible(connection, &node.id).await else {
        return node;
    };
    // An unknown or failing role stays "unreadable": no name is asked for.
    let Ok(role) = proxy.get_role().await else {
        return node;
    };
    node.kind = kind(role);
    node.role = role.name();
    if node.kind.is_structure() {
        node.name = proxy.name().await.ok().as_deref().and_then(clean);
    }
    if node.kind.can_fold() {
        node.expanded = proxy
            .get_state()
            .await
            .ok()
            .map(|s| s.contains(State::Expanded));
    }
    node.bounds = extents(connection, &node.id).await;
    node
}

/// The children references of one object, null references left out.
async fn child_ids(connection: &zbus::Connection, id: &NodeId) -> Result<Vec<NodeId>, Error> {
    let proxy = accessible(connection, id).await.map_err(|_| Error::Call)?;
    let refs = proxy.get_children().await.map_err(|_| Error::Call)?;
    Ok(refs
        .iter()
        .filter_map(|r| {
            Some(NodeId {
                owner: r.name()?.to_string(),
                path: r.path().to_string(),
            })
        })
        .collect())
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
