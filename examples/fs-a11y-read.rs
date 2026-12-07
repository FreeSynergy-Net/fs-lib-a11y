//! The read spike: print the tree of one program INSIDE the sealed run (`sealed-run --reader FILE ...`).
//!
//! Pattern: Facade - walls check, bus address of the sandbox, one walk, print. It refuses outside the sealed run, so it
//! cannot read the real session by mistake (a guard against mistakes, not against an attacker of the same user).

#![forbid(unsafe_code)]

use std::process::{Command, ExitCode};

use fs_lib_a11y::{Limits, Profile, Target, backends, walk, with_session};

fn sealed() -> bool {
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_default();
    let mark = read("/proc/self/mountinfo").lines().any(|l| {
        l.split(' ').nth(4) == Some("/run/sealed-run/mark")
            && l.split(' ').nth(5).is_some_and(|o| o.starts_with("ro"))
    });
    let only_loopback = read("/proc/net/dev")
        .lines()
        .skip(2)
        .all(|l| l.trim_start().starts_with("lo:"));
    mark && only_loopback && read("/proc/1/comm").trim() == "bwrap"
}

/// The address of the sandbox's own accessibility bus (the library itself never asks a session bus).
fn address() -> Option<String> {
    let out = Command::new("/usr/bin/gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.a11y.Bus",
            "--object-path",
            "/org/a11y/bus",
        ])
        .args(["--method", "org.a11y.Bus.GetAddress"])
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    Some(
        text.trim()
            .strip_prefix("('")?
            .strip_suffix("',)")?
            .to_owned(),
    )
}

fn run() -> Result<(), String> {
    let pid: u32 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .ok_or("usage: fs-a11y-read <pid>")?;
    if !sealed() {
        return Err("refused: not inside the sealed run".to_owned());
    }
    let address = address().ok_or("no accessibility bus address")?;
    let target = Target::new(&address, pid).map_err(|e| e.to_string())?;
    let all = backends().map_err(|e| e.to_string())?;
    let tree = all.iter().next().ok_or("no adapter on this platform")?;
    with_session(target, |session| {
        let token = Profile::session()
            .read(&session)
            .ok_or("the profile does not list reading")?;
        let ui = tree.open(&token).map_err(|e| e.to_string())?;
        let snapshot = walk(ui.as_ref(), Limits::default()).map_err(|e| e.to_string())?;
        print!("{}", snapshot.render());
        println!(
            "# adapter={} nodes={} incomplete={}",
            tree.key(),
            snapshot.nodes,
            snapshot.incomplete
        );
        Ok(())
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
