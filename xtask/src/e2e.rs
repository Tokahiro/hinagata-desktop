//! `cargo xtask e2e`: tests the real program on a virtual display.

use std::path::Path;
use std::process::Command;

use crate::{TaskResult, WEB, bun, step};

pub(crate) fn run(root: &Path) -> TaskResult {
    if !cfg!(target_os = "linux") {
        return Err("the end-to-end test runs on Linux only".to_string());
    }
    bun(root, &["install", "--frozen-lockfile"])?;
    bun(root, &["run", "build"])?;
    step(
        root,
        Command::new("cargo").args(["build", "--locked", "--package", "desktop"]),
    )?;

    // The program is in the same target folder as this program.
    let program = std::env::current_exe()
        .map_err(|error| format!("the folder of the programs: {error}"))?
        .with_file_name("expenses-desktop");
    // With its own session bus. The program looks for a running instance there, and would otherwise
    // find the one that the developer has open.
    step(
        &root.join(WEB),
        Command::new("xvfb-run")
            .args(["--auto-servernum", "dbus-run-session", "--"])
            .args(["bun", "run", "e2e"])
            .env("PROGRAM", program),
    )
}
