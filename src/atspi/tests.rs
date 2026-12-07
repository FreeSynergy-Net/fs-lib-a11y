//! Pattern: Test Double (see `counterpart`) - the real adapter, unchanged, against it: no bus, no other program. A read that
//! is not on the list shows up in the record.

use std::collections::BTreeSet;
use std::sync::Mutex;

use super::AtspiUi;
use super::counterpart::counterpart;
use crate::{Error, Limits, Target, UiTree, walk, with_session};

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
