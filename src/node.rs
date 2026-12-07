//! Pattern: Value object - one node of a foreign window. There is no field for a value, a text or a description.

use crate::session::Mark;

/// Longest structure name that is kept; the foreign program chooses the text.
const NAME_MAX: usize = 120;

/// What a node is, as far as the rules care. Closed set; the platform's own role word is [`UiNode::role`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Kind {
    /// The application object.
    Application,
    /// A window frame; its title counts as content (it often carries a document name).
    Window,
    /// A menu bar.
    MenuBar,
    /// A menu or popup menu.
    Menu,
    /// An entry of a menu.
    MenuItem,
    /// A button.
    Button,
    /// A tool bar.
    ToolBar,
    /// A dialog, alert or file chooser.
    Dialog,
    /// A password field: no name, no state, no children; only its place, so a picture can be blackened.
    Password,
    /// Everything else: its name is never asked for.
    Content,
}

impl Kind {
    /// Whether the name of such a node is structure. The ONE place that decides it.
    #[must_use]
    pub fn is_structure(self) -> bool {
        matches!(
            self,
            Self::MenuBar
                | Self::Menu
                | Self::MenuItem
                | Self::Button
                | Self::ToolBar
                | Self::Dialog
        )
    }

    /// Whether the node can be folded open (its state is read).
    #[must_use]
    pub fn can_fold(self) -> bool {
        matches!(self, Self::Menu | Self::MenuItem | Self::Button)
    }
}

/// Pattern: Value object - a place relative to the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
}

/// Pattern: Newtype - how an adapter finds a node again. Opaque outside this crate.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeId {
    pub(crate) owner: String,
    pub(crate) path: String,
}

/// Pattern: Value object - one node, bound to its session by the mark.
#[derive(Clone, Debug)]
pub struct UiNode<'id> {
    pub(crate) id: NodeId,
    pub(crate) kind: Kind,
    pub(crate) role: &'static str,
    pub(crate) name: Option<String>,
    pub(crate) expanded: Option<bool>,
    pub(crate) bounds: Option<Rect>,
    pub(crate) sid: u64,
    pub(crate) mark: Mark<'id>,
}

impl UiNode<'_> {
    /// The identity of the node.
    #[must_use]
    pub fn id(&self) -> &NodeId {
        &self.id
    }

    /// What the node is.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The role word of the platform, e.g. `menu bar`.
    #[must_use]
    pub fn role(&self) -> &str {
        self.role
    }

    /// The structure name; `None` for content, passwords, windows and the application.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Whether a foldable node is open.
    #[must_use]
    pub fn expanded(&self) -> Option<bool> {
        self.expanded
    }

    /// Where the node is inside its window.
    #[must_use]
    pub fn bounds(&self) -> Option<Rect> {
        self.bounds
    }
}

/// A foreign string for output: no control or direction characters, bounded.
pub(crate) fn clean(name: &str) -> Option<String> {
    let text: String = name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .take(NAME_MAX)
        .collect();
    (!text.is_empty()).then_some(text)
}
