//! Pattern: Facade - the only file that talks to the atspi proxies; every call that can leave this crate stands here.

use atspi_common::{CoordType, State};
use atspi_proxies::accessible::AccessibleProxy;
use atspi_proxies::component::ComponentProxy;
use zbus::proxy::CacheProperties;

use crate::node::clean;
use crate::{Error, Kind, NodeId, Read, Rect, UiNode};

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

/// Role first; what else is asked for says the token's policy and nothing else.
pub(super) async fn describe<'id>(
    connection: &zbus::Connection,
    read: &Read<'id>,
    id: NodeId,
) -> UiNode<'id> {
    let mut node = UiNode {
        id,
        kind: Kind::Content,
        role: "unreadable",
        name: None,
        expanded: None,
        bounds: None,
        // An unreadable role may be a password field: nothing below it either.
        descend: false,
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
    node.role = role.name();
    let wanted = read.policy().rule(node.role);
    node.kind = wanted.kind;
    node.descend = wanted.children;
    if wanted.name {
        node.name = proxy.name().await.ok().as_deref().and_then(clean);
    }
    if wanted.state {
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
pub(super) async fn child_ids(
    connection: &zbus::Connection,
    id: &NodeId,
) -> Result<Vec<NodeId>, Error> {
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
