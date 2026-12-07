//! The real adapter against a counterpart in the same process, over a socket pair: no bus, no other program. The
//! counterpart records EVERY call that arrives, so a read that is not on the list shows up.

#![allow(clippy::unused_self, reason = "the signatures of a server interface")]

use std::collections::BTreeSet;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use atspi_common::{ObjectRef, ObjectRefOwned, Role, State, StateSet};
use futures_lite::StreamExt;
use zbus::names::UniqueName;
use zbus::zvariant::ObjectPath;

use super::*;
use crate::{Limits, Target, walk, with_session};

const APP: &str = ":1.7";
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

type Calls = Arc<Mutex<Vec<(String, String)>>>;

fn node(role: Role, name: &'static str, children: &[(&'static str, &'static str)]) -> Node {
    Node {
        role,
        name,
        children: children.to_vec(),
    }
}

/// Returns the server (kept alive), the client connection and the recorded calls as (path, member).
fn counterpart() -> (zbus::Connection, zbus::Connection, Calls) {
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

#[test]
fn reads_structure_only_and_nothing_of_a_password_field() {
    let (_server, client, calls) = counterpart();
    let target = Target::new("unix:path=/nowhere", 4242).expect("target");
    let (text, nodes) = with_session(target, |session| {
        let read = session.read();
        let adapter = AtspiUi {
            link: Mutex::new(Some((read.sid(), client))),
        };
        let snapshot = walk(&adapter, &read, Limits::default()).expect("walk");
        assert!(!snapshot.incomplete);
        (snapshot.render(), snapshot.nodes)
    });
    assert_eq!(
        text,
        "application\n  frame\n    menu bar\n      menu \"File[31m\"\n        menu item \"Open\"\n    password text\n    text\n"
    );
    assert_eq!(nodes, 7);

    std::thread::sleep(std::time::Duration::from_millis(200));
    let calls = calls.lock().expect("record");
    let allowed = BTreeSet::from([
        "GetRole",
        "GetChildren",
        "GetState",
        "Get Name",
        "GetExtents",
        "GetConnectionUnixProcessID",
    ]);
    for (path, member) in calls.iter() {
        assert!(
            allowed.contains(member.as_str()),
            "not on the list: {member} on {path}"
        );
    }
    let on = |path: &str| -> Vec<&str> {
        calls
            .iter()
            .filter(|c| c.0 == path)
            .map(|c| c.1.as_str())
            .collect()
    };
    assert_eq!(on("/pass"), ["GetRole", "GetExtents"], "a password field");
    assert!(on("/under").is_empty(), "below a password field");
    assert!(on("/other").is_empty(), "another program");
    for content in ["/app", "/win", "/text"] {
        assert!(
            !on(content).contains(&"Get Name"),
            "name of content: {content}"
        );
    }
    assert_eq!(
        on("/menu").first(),
        Some(&"GetRole"),
        "the role comes first"
    );
}

#[test]
fn an_unknown_pid_is_not_read() {
    let (_server, client, _calls) = counterpart();
    let adapter = AtspiUi::default();
    let target = Target::new("unix:path=/nowhere", 99).expect("target");
    with_session(target, |session| {
        let read = session.read();
        *adapter.link.lock().expect("lock") = Some((read.sid(), client));
        assert_eq!(adapter.app(&read).err(), Some(Error::AppNotFound(99)));
    });
}
