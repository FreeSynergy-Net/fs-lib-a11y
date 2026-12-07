//! Pattern: Value object - what a run may read, as data. [`Profile`] issues the token, [`NamePolicy`] travels in it and
//! is the only thing the adapters ask. Two profiles differ by their rows, never by code. No stored profiles yet.

use crate::{Kind, Read, Session};

/// Pattern: Value object - what is read of a node of one role (the platform's role word).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rule {
    pub(crate) role: &'static str,
    pub(crate) kind: Kind,
    pub(crate) name: bool,
    pub(crate) state: bool,
    pub(crate) children: bool,
}

const fn row(role: &'static str, kind: Kind, name: bool, state: bool) -> Rule {
    Rule {
        role,
        kind,
        name,
        state,
        children: true,
    }
}

/// The floor under every profile: no row can open a password field.
pub(crate) const PASSWORD: Rule = Rule {
    role: "password text",
    kind: Kind::Password,
    name: false,
    state: false,
    children: false,
};

/// A role without a row: content. Its name is not asked for.
const CONTENT: Rule = row("", Kind::Content, false, false);

/// Names that are structure in every run.
const STRUCTURE: &[Rule] = &[
    row("application", Kind::Application, false, false),
    row("frame", Kind::Window, false, false),
    row("window", Kind::Window, false, false),
    row("menu bar", Kind::MenuBar, true, false),
    row("menu", Kind::Menu, true, true),
    row("popup menu", Kind::Menu, true, true),
    row("menu item", Kind::MenuItem, true, true),
    row("check menu item", Kind::MenuItem, true, true),
    row("radio menu item", Kind::MenuItem, true, true),
    row("tearoff menu item", Kind::MenuItem, true, true),
    row("button", Kind::Button, true, true),
    row("toggle button", Kind::Button, true, true),
    row("tool bar", Kind::ToolBar, true, false),
    row("dialog", Kind::Dialog, true, false),
    row("alert", Kind::Dialog, true, false),
    row("file chooser", Kind::Dialog, true, false),
];

/// Names that are structure only where nothing belongs to a person: test profile and sample data.
const NAVIGATION: &[Rule] = &[
    row("page tab", Kind::Content, true, false),
    row("list item", Kind::Content, true, false),
    row("tree item", Kind::Content, true, false),
];

/// Pattern: Chain of Responsibility - tables of rows; the first row for a role wins, the password floor comes before all.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NamePolicy {
    tables: &'static [&'static [Rule]],
}

impl NamePolicy {
    pub(crate) fn rule(self, role: &str) -> Rule {
        if role == PASSWORD.role {
            return PASSWORD;
        }
        self.tables
            .iter()
            .flat_map(|table| table.iter())
            .find(|rule| rule.role == role)
            .copied()
            .unwrap_or(CONTENT)
    }
}

/// Pattern: Abstract Factory - the issuer of tokens: it hands out exactly what it lists. Chosen by whoever starts the
/// run, never by the thing that is read.
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    name: &'static str,
    read: Option<NamePolicy>,
}

impl Profile {
    /// For a person's real session: names of menus, buttons, tool bars and dialogs only.
    #[must_use]
    pub const fn session() -> Self {
        Self {
            name: "session",
            read: Some(NamePolicy {
                tables: &[STRUCTURE],
            }),
        }
    }

    /// For a run with a throwaway test profile and sample data: names of tabs, list rows and tree items too.
    /// The library does NOT check that the run is sealed; the caller who picks this profile answers for it.
    #[must_use]
    pub const fn sealed() -> Self {
        Self {
            name: "sealed",
            read: Some(NamePolicy {
                tables: &[NAVIGATION, STRUCTURE],
            }),
        }
    }

    /// The name of the profile.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The read token for the program of `session`; `None` when this profile does not list reading.
    #[must_use]
    pub fn read<'id>(&self, session: &Session<'id>) -> Option<Read<'id>> {
        self.read.map(|policy| session.token(policy))
    }
}

#[cfg(test)]
mod tests {
    use super::{PASSWORD, Profile, STRUCTURE};
    use crate::{Target, with_session};

    #[test]
    fn a_profile_that_does_not_list_reading_issues_nothing() {
        let nothing = Profile {
            name: "nothing",
            read: None,
        };
        let target = Target::new("unix:path=/nowhere", 1).expect("target");
        with_session(target, |session| {
            assert!(nothing.read(&session).is_none());
            assert!(Profile::session().read(&session).is_some());
        });
    }

    #[test]
    fn the_profiles_differ_by_navigation_names_only_and_never_open_a_password_field() {
        let session = Profile::session().read.expect("policy");
        let sealed = Profile::sealed().read.expect("policy");
        for role in ["page tab", "list item", "tree item"] {
            assert!(!session.rule(role).name && sealed.rule(role).name, "{role}");
        }
        for rule in STRUCTURE {
            assert_eq!(session.rule(rule.role).name, sealed.rule(rule.role).name);
        }
        for policy in [session, sealed] {
            let rule = policy.rule(PASSWORD.role);
            assert!(!rule.name && !rule.state && !rule.children);
            assert!(!policy.rule("text").name);
        }
    }

    /// A misspelled row would silently do nothing - for the password floor that would open the field.
    #[cfg(target_os = "linux")]
    #[test]
    fn every_role_word_exists_on_the_platform() {
        let known: Vec<&str> = (0..200_u32)
            .filter_map(|n| atspi_common::Role::try_from(n).ok())
            .map(|role| role.name())
            .collect();
        let sealed = Profile::sealed().read.expect("policy");
        let rows = sealed.tables.iter().flat_map(|table| table.iter());
        for rule in rows.chain([&PASSWORD]) {
            assert!(known.contains(&rule.role), "unknown role: {}", rule.role);
        }
    }
}
