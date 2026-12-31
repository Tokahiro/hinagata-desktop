//! `cargo xtask check`: all checks except the end-to-end test, as in CI.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::{TaskResult, arch, bun, files, step, types};

/// Stops at the first failure.
pub(crate) fn run(root: &Path) -> TaskResult {
    println!("==> arch-check");
    arch::run(root)?;
    cargo(root, &["fmt", "--all", "--check"])?;

    // The crate `desktop` does not compile without the built front end.
    bun(root, &["install", "--frozen-lockfile"])?;
    bun(root, &["run", "build"])?;

    let written = root.join(types::FOLDER);
    let committed = contents(&written)?;
    types::run(root)?;
    if contents(&written)? != committed {
        return Err(format!(
            "{} was out of date. It is updated now: commit it",
            types::FOLDER
        ));
    }

    cargo(
        root,
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    cargo(root, &["test", "--workspace", "--locked", "--quiet"])?;

    bun(root, &["check"])?;
    bun(root, &["lint"])?;
    bun(root, &["fmt", "--check"])?;
    bun(root, &["test"])?;

    if has_cargo_deny() {
        cargo(root, &["deny", "--locked", "check"])?;
        println!("==> all checks passed");
    } else {
        println!(
            "==> NOT CHECKED: advisories, bans, licenses and sources, because cargo-deny is missing.\n    \
             CI checks them. To check them here: cargo install cargo-deny --locked"
        );
        println!("==> all other checks passed");
    }
    Ok(())
}

/// Empty if the folder is missing.
fn contents(folder: &Path) -> Result<BTreeMap<PathBuf, String>, String> {
    if !folder.exists() {
        return Ok(BTreeMap::new());
    }
    let paths = files::find(folder, |_| true)?;
    paths
        .into_iter()
        .map(|path| files::read(&path).map(|text| (path, text)))
        .collect()
}

fn cargo(root: &Path, arguments: &[&str]) -> TaskResult {
    step(root, Command::new("cargo").args(arguments))
}

fn has_cargo_deny() -> bool {
    let mut version = Command::new("cargo-deny");
    version
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    version.status().is_ok_and(|status| status.success())
}
