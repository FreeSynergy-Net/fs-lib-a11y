//! Pattern: Composite - the whole tree of one program as data, bounded in depth and size, written once for all adapters.

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::{Error, Kind, NodeId, Read, UiNode, UiTree};

/// Pattern: Value object - how far a walk goes. A foreign program must not be able to keep us busy forever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Deepest level below the application.
    pub depth: usize,
    /// Most nodes in total.
    pub nodes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            depth: 40,
            nodes: 5000,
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
    tree: &'a dyn UiTree,
    read: &'a Read<'id>,
    limits: Limits,
    seen: HashSet<NodeId>,
    incomplete: bool,
}

impl<'id> Walk<'_, 'id> {
    fn branch(&mut self, node: UiNode<'id>, depth: usize) -> Branch<'id> {
        let mut children = Vec::new();
        if node.kind() != Kind::Password {
            match self.tree.children(self.read, &node) {
                Ok(found) => {
                    for child in found {
                        let full =
                            depth >= self.limits.depth || self.seen.len() >= self.limits.nodes;
                        if full {
                            self.incomplete = true;
                            break;
                        }
                        // A node that was already visited is a loop of the foreign tree.
                        if self.seen.insert(child.id().clone()) {
                            children.push(self.branch(child, depth + 1));
                        }
                    }
                }
                Err(_) => self.incomplete = true,
            }
        }
        Branch { node, children }
    }
}

/// Read the whole tree of the token's program.
///
/// # Errors
/// [`Error`] when the application itself cannot be read.
pub fn walk<'id>(
    tree: &dyn UiTree,
    read: &Read<'id>,
    limits: Limits,
) -> Result<Snapshot<'id>, Error> {
    let app = tree.app(read)?;
    let mut walk = Walk {
        tree,
        read,
        limits,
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
