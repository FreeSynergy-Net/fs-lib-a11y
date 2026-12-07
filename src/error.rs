//! Pattern: Value object - the own error type. No foreign type and no text sent by the foreign program gets out.

use std::fmt;

/// Pattern: Value object - why nothing was read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bus address is not a local socket path.
    Address,
    /// The accessibility bus could not be reached.
    Connect,
    /// A call to the program or the registry failed (the foreign message is dropped on purpose).
    Call,
    /// No application on this bus belongs to the process id.
    AppNotFound(u32),
    /// The node comes from another session.
    ForeignNode,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address => f.write_str("a11y-address: only unix:path= addresses are accepted"),
            Self::Connect => {
                f.write_str("a11y-connect: the accessibility bus could not be reached")
            }
            Self::Call => f.write_str("a11y-call: a read call failed"),
            Self::AppNotFound(pid) => write!(f, "a11y-no-app: no application with pid {pid}"),
            Self::ForeignNode => f.write_str("a11y-foreign-node: the node is from another session"),
        }
    }
}

impl std::error::Error for Error {}
