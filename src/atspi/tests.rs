//! Pattern: Test Double (see `counterpart`) - the real adapter against it: no bus, no other program. A read that is not on
//! the list shows up in the record.

use std::collections::BTreeSet;
use std::time::Duration;

use super::AtspiConn;
use super::counterpart::{counterpart, counterpart_with_a_well_known_name};
use crate::{Error, Limits, Profile, Target, UiConn, walk, with_session};

const CLOSED: Duration = Duration::from_secs(10);

/// One walk with the real handle; returns the text, the node count and every call, complete once the handle closed.
fn read_with(profile: Profile) -> (String, usize, Vec<(String, String)>) {
    let (_server, client, calls, done) = counterpart();
    let target = Target::new("unix:path=/nowhere", 4242).expect("target");
    let (text, nodes) = with_session(target, |session| {
        let ui = AtspiConn {
            connection: client,
            read: profile.read(&session).expect("token"),
        };
        let snapshot = walk(&ui, Limits::default()).expect("walk");
        assert!(!snapshot.incomplete);
        (snapshot.render(), snapshot.nodes)
    });
    done.recv_timeout(CLOSED)
        .expect("the dropped handle closes its connection");
    let calls = calls.lock().expect("record").clone();
    (text, nodes, calls)
}

fn on<'c>(calls: &'c [(String, String)], path: &str) -> Vec<&'c str> {
    calls
        .iter()
        .filter(|c| c.0 == path)
        .map(|c| c.1.as_str())
        .collect()
}

#[test]
fn reads_structure_only_and_nothing_of_a_password_field() {
    let (text, nodes, calls) = read_with(Profile::session());
    assert_eq!(
        text,
        "application\n  frame\n    menu bar\n      menu \"File[31m\"\n        menu item \"Open\"\n    password text\n    text\n    page tab\n"
    );
    assert_eq!(nodes, 8);
    let allowed = BTreeSet::from([
        "GetRole",
        "GetChildren",
        "GetState",
        "Get Name",
        "GetExtents",
        "GetConnectionUnixProcessID",
    ]);
    for (path, member) in &calls {
        assert!(
            allowed.contains(member.as_str()),
            "not on the list: {member} on {path}"
        );
    }
    assert_eq!(on(&calls, "/pass"), ["GetRole", "GetExtents"], "a password");
    assert!(on(&calls, "/under").is_empty(), "below a password field");
    assert!(on(&calls, "/other").is_empty(), "another program");
    for content in ["/app", "/win", "/text", "/tab"] {
        assert!(
            !on(&calls, content).contains(&"Get Name"),
            "name of content: {content}"
        );
    }
    assert_eq!(
        on(&calls, "/menu").first(),
        Some(&"GetRole"),
        "the role comes first"
    );
}

#[test]
fn the_sealed_profile_reads_the_tab_name_and_still_no_password() {
    let (text, _, calls) = read_with(Profile::sealed());
    assert!(text.contains("page tab \"Letter\""), "{text}");
    assert_eq!(on(&calls, "/pass"), ["GetRole", "GetExtents"]);
    assert!(!on(&calls, "/text").contains(&"Get Name"));
}

#[test]
fn an_unknown_pid_is_not_read() {
    let (_server, client, _calls, _done) = counterpart();
    let target = Target::new("unix:path=/nowhere", 99).expect("target");
    with_session(target, |session| {
        let ui = AtspiConn {
            connection: client,
            read: Profile::session().read(&session).expect("token"),
        };
        assert_eq!(ui.app().err(), Some(Error::AppNotFound(99)));
    });
}

#[test]
fn a_node_of_another_session_is_refused_without_a_call() {
    let (_server, client, calls, done) = counterpart();
    let target = Target::new("unix:path=/nowhere", 4242).expect("target");
    let before = with_session(target, |session| {
        let ui = AtspiConn {
            connection: client,
            read: Profile::session().read(&session).expect("token"),
        };
        let mut node = ui.app().expect("app");
        node.sid += 1;
        let before = calls.lock().expect("record").len();
        assert_eq!(ui.children(&node).err(), Some(Error::ForeignNode));
        before
    });
    done.recv_timeout(CLOSED).expect("closed");
    let calls = calls.lock().expect("record");
    assert!(
        !calls
            .iter()
            .skip(before)
            .any(|c| c.0 == "/app" && c.1 == "GetChildren"),
        "the refused node was asked"
    );
}

/// atspi-common 0.14.0 already refuses the list; our own check in `app` stands behind it.
#[test]
fn a_well_known_name_in_the_registry_is_never_read() {
    let (_server, client, calls, done) = counterpart_with_a_well_known_name();
    let target = Target::new("unix:path=/nowhere", 4242).expect("target");
    with_session(target, |session| {
        let ui = AtspiConn {
            connection: client,
            read: Profile::session().read(&session).expect("token"),
        };
        let found = ui.app().map(|node| node.id().clone());
        assert!(found.is_err() || found.is_ok_and(|id| id.owner.starts_with(':')));
    });
    done.recv_timeout(CLOSED).expect("closed");
    assert_eq!(
        on(&calls.lock().expect("record"), "/named"),
        [] as [&str; 0]
    );
}
