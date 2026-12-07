//! Rules of the security module that a compiler does not check: what may never be in the dependency graph, and how many
//! lint exceptions the sources hold.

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

fn sources(dir: &Path, out: &mut String) {
    for entry in fs::read_dir(dir).expect("dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else {
            out.push_str(&fs::read_to_string(&path).expect("source"));
        }
    }
}

#[test]
fn one_lint_exception_in_the_test_counterpart_and_no_unsafe() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut text = String::new();
    sources(&root.join("src"), &mut text);
    sources(&root.join("examples"), &mut text);
    let exceptions = ["allow(clippy::disallowed", "expect(clippy::disallowed"]
        .iter()
        .map(|p| text.matches(p).count())
        .sum::<usize>();
    assert_eq!(exceptions, 1);
    assert!(text.contains("#![forbid(unsafe_code)]"));
    assert!(!text.contains("do_action"), "read only");
}
