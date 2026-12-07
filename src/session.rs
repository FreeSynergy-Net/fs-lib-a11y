//! Pattern: Capability object - a session is bound to one program (bus address + process id); its token [`Read`], issued by
//! a [`crate::Profile`], is the proof every read needs. The session mark is invariant and generative, so tokens and nodes of two sessions never mix.

use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::Error;
use crate::profile::NamePolicy;

/// Invariant in `'id`: a covariant mark would let the token of one session pass for another one.
pub(crate) type Mark<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

/// Pattern: Value object - which program is read: the address of ITS accessibility bus and its process id.
/// The library never asks any session bus for an address; the caller hands it in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    address: String,
    pid: u32,
}

impl Target {
    /// A target on a local socket.
    ///
    /// # Errors
    /// [`Error::Address`] for everything that is not `unix:path=` (no TCP, no abstract socket, no launcher).
    pub fn new(address: &str, pid: u32) -> Result<Self, Error> {
        let local = address.starts_with("unix:path=/") && !address.contains(';');
        if !local {
            return Err(Error::Address);
        }
        Ok(Self {
            address: address.to_owned(),
            pid,
        })
    }

    /// The bus address.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// The process id of the program.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.pid
    }
}

/// Pattern: Capability object - the scope of one read run. Exists only inside [`with_session`].
pub struct Session<'id> {
    target: Target,
    sid: u64,
    mark: Mark<'id>,
}

impl<'id> Session<'id> {
    /// Only [`crate::Profile`] calls this: there is no way to a token past a profile.
    pub(crate) fn token(&self, policy: NamePolicy) -> Read<'id> {
        Read {
            target: self.target.clone(),
            sid: self.sid,
            mark: self.mark,
            policy,
        }
    }
}

/// Pattern: Capability object - proof for reading the structure of exactly this program. Private fields, no `Clone`,
/// no `Default`.
pub struct Read<'id> {
    target: Target,
    sid: u64,
    mark: Mark<'id>,
    policy: NamePolicy,
}

impl<'id> Read<'id> {
    /// The program this token is for.
    #[must_use]
    pub fn target(&self) -> &Target {
        &self.target
    }

    pub(crate) fn sid(&self) -> u64 {
        self.sid
    }

    pub(crate) fn mark(&self) -> Mark<'id> {
        self.mark
    }

    pub(crate) fn policy(&self) -> NamePolicy {
        self.policy
    }

    /// A copy for the handle of an adapter; not public, a token is not handed on.
    pub(crate) fn held(&self) -> Self {
        Self {
            target: self.target.clone(),
            sid: self.sid,
            mark: self.mark,
            policy: self.policy,
        }
    }
}

/// Pattern: Template Method - open a session for one program, run `body` inside it.
pub fn with_session<R>(target: Target, body: impl for<'id> FnOnce(Session<'id>) -> R) -> R {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    body(Session {
        target,
        sid: NEXT.fetch_add(1, Ordering::Relaxed),
        mark: PhantomData,
    })
}
