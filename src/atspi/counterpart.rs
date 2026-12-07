//! Pattern: Test Double - an AT-SPI server in the same process behind a socket pair; it records every call.

#![allow(clippy::unused_self, reason = "the signatures of a server interface")]

use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use atspi_common::{ObjectRef, ObjectRefOwned, Role, State, StateSet};
use futures_lite::StreamExt;
use futures_lite::future::block_on;
use zbus::names::UniqueName;
use zbus::zvariant::ObjectPath;

use super::ROOT;

pub(super) const APP: &str = ":1.7";
const OTHER: &str = ":1.9";

struct Node {
    role: Role,
    name: &'static str,
    children: Vec<(&'static str, &'static str)>,
}

#[zbus::interface(name = "org.a11y.atspi.Accessible")]
impl Node {
    fn get_role(&self) -> Role {
        self.role
    }
    fn get_children(&self) -> Vec<ObjectRefOwned> {
        self.children
            .iter()
            .map(|(owner, path)| {
                ObjectRef::new_owned(
                    UniqueName::from_static_str_unchecked(owner),
                    ObjectPath::from_static_str_unchecked(path),
                )
            })
            .collect()
    }
    fn get_state(&self) -> StateSet {
        StateSet::new(State::Expandable)
    }
    #[zbus(property)]
    fn name(&self) -> String {
        self.name.to_owned()
    }
    #[zbus(property)]
    fn description(&self) -> String {
        "secret".to_owned()
    }
}

struct Daemon;

#[zbus::interface(name = "org.freedesktop.DBus")]
impl Daemon {
    #[zbus(name = "GetConnectionUnixProcessID")]
    fn pid(&self, name: &str) -> u32 {
        if name == APP { 4242 } else { 7 }
    }
}

pub(super) type Calls = Arc<Mutex<Vec<(String, String)>>>;

fn node(role: Role, name: &'static str, children: &[(&'static str, &'static str)]) -> Node {
    Node {
        role,
        name,
        children: children.to_vec(),
    }
}

/// Returns the server (kept alive), the client connection and the recorded calls as (path, member).
pub(super) fn counterpart() -> (zbus::Connection, zbus::Connection, Calls) {
    let (here, there) = UnixStream::pair().expect("socket pair");
    let nodes = [
        (
            ROOT,
            node(
                Role::DesktopFrame,
                "desktop",
                &[(OTHER, "/other"), (APP, "/app")],
            ),
        ),
        ("/other", node(Role::Application, "Thunar", &[])),
        ("/app", node(Role::Application, "program", &[(APP, "/win")])),
        (
            "/win",
            node(
                Role::Frame,
                "private-letter.txt",
                &[
                    (APP, "/bar"),
                    (APP, "/pass"),
                    (APP, "/text"),
                    (OTHER, "/other"),
                    (APP, "/win"),
                ],
            ),
        ),
        ("/bar", node(Role::MenuBar, "", &[(APP, "/menu")])),
        (
            "/menu",
            node(Role::Menu, "File\u{1b}[31m", &[(APP, "/item")]),
        ),
        ("/item", node(Role::MenuItem, "Open", &[])),
        (
            "/pass",
            node(Role::PasswordText, "hunter2", &[(APP, "/under")]),
        ),
        ("/under", node(Role::Label, "under", &[])),
        ("/text", node(Role::Text, "typed words", &[])),
    ];
    let calls: Calls = Arc::default();
    let seen = Arc::clone(&calls);
    let (server, client) = block_on(async {
        let mut builder = zbus::connection::Builder::async_io_unix_stream(here)
            .server(zbus::Guid::generate())?
            .p2p()
            .serve_at("/org/freedesktop/DBus", Daemon)?;
        for (path, object) in nodes {
            builder = builder.serve_at(path, object)?;
        }
        futures_lite::future::try_zip(
            builder.build(),
            zbus::connection::Builder::async_io_unix_stream(there)
                .p2p()
                .build(),
        )
        .await
    })
    .expect("peer connection");
    let mut incoming = zbus::MessageStream::from(&server);
    std::thread::spawn(move || {
        block_on(async {
            while let Some(Ok(message)) = incoming.next().await {
                let header = message.header();
                if message.message_type() != zbus::message::Type::MethodCall {
                    continue;
                }
                let path = header.path().map(ToString::to_string).unwrap_or_default();
                let mut member = header.member().map(ToString::to_string).unwrap_or_default();
                if member == "Get" {
                    let (_, property): (String, String) =
                        message.body().deserialize().unwrap_or_default();
                    member = format!("Get {property}");
                }
                seen.lock().expect("record").push((path, member));
            }
        });
    });
    (server, client, calls)
}
