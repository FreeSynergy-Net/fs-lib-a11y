//! Rules of the security module that a compiler does not check: what may never be in the dependency graph, and how many
//! lint exceptions the sources hold.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[test]
fn no_input_crates_and_no_second_way_to_the_bus() {
    let lock = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock"))
        .expect("Cargo.lock")
        // A Windows checkout may end lines with CRLF; without this the ban list would pass silently there.
        .replace("\r\n", "\n");
    for banned in [
        "atspi",
        "atspi-connection",
        "xa11y",
        "evdev",
        "enigo",
        "uinput",
        "x11rb",
        "uiautomation",
    ] {
        assert!(
            !lock.contains(&format!("name = \"{banned}\"\n")),
            "banned crate: {banned}"
        );
    }
    for pinned in ["atspi-common", "atspi-proxies"] {
        assert!(
            lock.contains(&format!("name = \"{pinned}\"\nversion = \"0.14.0\"")),
            "{pinned} moved: check clippy.toml again"
        );
    }
}

/// (path below the crate, text) of every source file.
fn sources(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources(root, &path, out);
        } else {
            let name = path.strip_prefix(root).expect("below the crate");
            out.push((
                name.to_string_lossy().replace('\\', "/"),
                fs::read_to_string(&path).expect("source"),
            ));
        }
    }
}

/// The text of every attribute, brackets matched.
fn attributes(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for (start, _) in text.match_indices('#') {
        let rest = &text[start..];
        if !(rest.starts_with("#[") || rest.starts_with("#![")) {
            continue;
        }
        let mut depth = 0;
        for (at, c) in rest.char_indices() {
            match c {
                '[' => depth += 1,
                ']' if depth == 1 => {
                    found.push(&rest[..=at]);
                    break;
                }
                ']' => depth -= 1,
                _ => {}
            }
        }
    }
    found
}

/// Whether an attribute can switch the gate off: the disallowed lints, their groups, or the proof in `refused.rs`.
fn weakens(attribute: &str) -> bool {
    let lowers = ["allow(", "expect(", "warn("]
        .iter()
        .any(|level| attribute.contains(level));
    let gate = [
        "clippy::disallowed",
        "clippy::style",
        "clippy::all",
        "warnings",
        "unfulfilled_lint",
    ];
    lowers && gate.iter().any(|lint| attribute.contains(lint))
}

#[test]
fn the_gate_is_switched_off_in_test_code_only_and_there_is_no_unsafe() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "examples", "tests"] {
        sources(root, &root.join(dir), &mut files);
    }
    // This file names the lints as text.
    files.retain(|(name, _)| name != "tests/rules.rs");
    let exceptions: BTreeMap<&str, usize> = files
        .iter()
        .map(|(name, text)| {
            let count = attributes(text).into_iter().filter(|a| weakens(a)).count();
            (name.as_str(), count)
        })
        .filter(|(_, count)| *count > 0)
        .collect();
    // lib.rs: `cfg(test)` only, crate wide because clippy reports attribute macros there. counterpart.rs: the test
    // server. refused.rs: one `expect` per refused item, which is a proof and not an opening.
    let expected = BTreeMap::from([
        ("src/atspi/counterpart.rs", 1),
        ("src/atspi/refused.rs", 29),
        ("src/lib.rs", 1),
    ]);
    assert_eq!(exceptions, expected);

    let text = |wanted: &str| {
        let file = files.iter().find(|(name, _)| name == wanted);
        file.expect("file").1.as_str()
    };
    assert!(text("src/lib.rs").contains("#![cfg_attr(test, allow(clippy::disallowed_macros))]"));
    for crate_root in ["src/lib.rs", "examples/fs-a11y-read.rs"] {
        assert!(
            attributes(text(crate_root)).contains(&"#![forbid(unsafe_code)]"),
            "{crate_root}"
        );
    }
    for module in ["mod counterpart;", "mod refused;"] {
        assert!(
            text("src/atspi.rs")
                .replace("\r\n", "\n")
                .contains(&format!("#[cfg(test)]\n{module}")),
            "test code only: {module}"
        );
    }
    for (name, text) in &files {
        assert!(!text.contains("do_action"), "read only: {name}");
    }
    // Other places that could lower a lint.
    assert!(!root.join(".clippy.toml").exists());
    for config in ["Cargo.toml", ".cargo/config.toml"] {
        let text = fs::read_to_string(root.join(config)).expect("config");
        assert!(
            !text.contains("[lints") && !text.contains("rustflags"),
            "{config}"
        );
    }
}

/// `blocking-api` would add `*ProxyBlocking` types that `clippy.toml` does not name.
#[cfg(target_os = "linux")]
#[test]
fn zbus_has_no_blocking_api() {
    let out = std::process::Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree",
            "--offline",
            "--locked",
            "-e",
            "features",
            "-i",
            "zbus",
        ])
        .output()
        .expect("cargo tree");
    let tree = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && tree.contains("zbus feature \"async-io\""),
        "cargo tree said nothing: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!tree.contains("blocking-api"), "{tree}");
}
