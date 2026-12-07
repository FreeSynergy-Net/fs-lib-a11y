//! Pattern: Test Double - a program with endless children: the limits must stop the asking, not only the keeping.

use std::cell::Cell;
use std::time::Duration;

use crate::{Children, Error, Kind, Limits, NodeId, Profile, Read, Target, UiConn, UiNode};
use crate::{walk, with_session};

struct Endless<'id> {
    read: Read<'id>,
    described: Cell<usize>,
    slow: Duration,
}

impl<'id> Endless<'id> {
    fn node(&self, number: usize) -> UiNode<'id> {
        UiNode {
            id: NodeId {
                owner: ":1.1".to_owned(),
                path: format!("/{number}"),
            },
            kind: Kind::Content,
            role: "panel",
            name: None,
            expanded: None,
            bounds: None,
            descend: true,
            sid: self.read.sid(),
            mark: self.read.mark(),
        }
    }
}

impl<'id> UiConn<'id> for Endless<'id> {
    fn app(&self) -> Result<UiNode<'id>, Error> {
        Ok(self.node(0))
    }

    fn children(&self, _: &UiNode<'id>) -> Result<Children<'_, 'id>, Error> {
        Ok(Box::new((1..100_000).map(|number| {
            std::thread::sleep(self.slow);
            self.described.set(self.described.get() + 1);
            self.node(number)
        })))
    }
}

/// (described children, incomplete)
fn run(limits: Limits, slow: Duration) -> (usize, bool) {
    let target = Target::new("unix:path=/nowhere", 1).expect("target");
    with_session(target, |session| {
        let ui = Endless {
            read: Profile::session().read(&session).expect("token"),
            described: Cell::new(0),
            slow,
        };
        let snapshot = walk(&ui, limits).expect("walk");
        (ui.described.get(), snapshot.incomplete)
    })
}

#[test]
fn nothing_beyond_the_node_limit_is_described() {
    let limits = Limits {
        depth: 1,
        nodes: 10,
        ..Limits::default()
    };
    assert_eq!(run(limits, Duration::ZERO), (9, true));
}

#[test]
fn the_deadline_stops_a_slow_program() {
    let limits = Limits {
        deadline: Duration::ZERO,
        ..Limits::default()
    };
    assert_eq!(run(limits, Duration::ZERO), (0, true));
    let limits = Limits {
        deadline: Duration::from_millis(100),
        ..Limits::default()
    };
    let (described, incomplete) = run(limits, Duration::from_millis(20));
    assert!(described <= 6 && incomplete, "{described}");
}
