//! Pattern: Composite - the whole tree of one program as data, bounded in depth and size, written once for all adapters.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use crate::{Error, NodeId, UiConn, UiNode};

/// Pattern: Value object - how far a walk goes. A foreign program must not be able to keep us busy forever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Deepest level below the application.
    pub depth: usize,
    /// Most nodes in total; nothing beyond them is described.
    pub nodes: usize,
    /// Longest time. Checked between nodes, so a walk can overrun by the calls of one node.
    pub deadline: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            depth: 40,
            nodes: 5000,
            deadline: Duration::from_secs(60),
        }
    }
}

/// Pattern: Composite - a node with what is below it.
#[derive(Clone, Debug)]
pub struct Branch<'id> {
    /// The node.
    pub node: UiNode<'id>,
    /// Its children in the order of the program.
    pub children: Vec<Branch<'id>>,
}

/// Pattern: Value object - the result of one walk.
#[derive(Clone, Debug)]
pub struct Snapshot<'id> {
    /// The application.
    pub root: Branch<'id>,
    /// How many nodes were read.
    pub nodes: usize,
    /// A limit was reached or a node could not list its children: the tree is not complete.
    pub incomplete: bool,
}

impl Snapshot<'_> {
    /// The tree as text: one line per node, indented, role and structure name only.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        line(&self.root, 0, &mut out);
        out
    }
}

fn line(branch: &Branch<'_>, depth: usize, out: &mut String) {
    let _ = write!(out, "{}{}", "  ".repeat(depth), branch.node.role());
    if let Some(name) = branch.node.name() {
        let _ = write!(out, " {name:?}");
    }
    out.push('\n');
    for child in &branch.children {
        line(child, depth + 1, out);
    }
}

struct Walk<'a, 'id> {
    ui: &'a dyn UiConn<'id>,
    limits: Limits,
    started: Instant,
    /// Nodes described, repeated ones included: they cost the same.
    asked: usize,
    seen: HashSet<NodeId>,
    incomplete: bool,
}

impl<'id> Walk<'_, 'id> {
    fn late(&self) -> bool {
        self.started.elapsed() >= self.limits.deadline
    }

    fn branch(&mut self, node: UiNode<'id>, depth: usize) -> Branch<'id> {
        let mut children = Vec::new();
        if node.descend {
            if self.late() {
                self.incomplete = true;
            } else {
                let ui = self.ui;
                match ui.children(&node) {
                    Ok(mut found) => {
                        // The limits come before the next child is described.
                        while found.len() > 0 {
                            let full = depth >= self.limits.depth
                                || self.asked >= self.limits.nodes
                                || self.late();
                            if full {
                                self.incomplete = true;
                                break;
                            }
                            let Some(child) = found.next() else { break };
                            self.asked += 1;
                            // A node that was already visited is a loop of the foreign tree.
                            if self.seen.insert(child.id().clone()) {
                                children.push(self.branch(child, depth + 1));
                            }
                        }
                    }
                    Err(_) => self.incomplete = true,
                }
            }
        }
        Branch { node, children }
    }
}

/// Read the whole tree of the handle's program.
///
/// # Errors
/// [`Error`] when the application itself cannot be read.
pub fn walk<'id>(ui: &dyn UiConn<'id>, limits: Limits) -> Result<Snapshot<'id>, Error> {
    let started = Instant::now();
    let app = ui.app()?;
    let mut walk = Walk {
        ui,
        limits,
        started,
        asked: 1,
        seen: HashSet::from([app.id().clone()]),
        incomplete: false,
    };
    let root = walk.branch(app, 0);
    Ok(Snapshot {
        root,
        nodes: walk.seen.len(),
        incomplete: walk.incomplete,
    })
}

#[cfg(test)]
mod tests;
