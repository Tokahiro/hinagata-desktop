//! `cargo xtask types`: writes the TypeScript types of the commands. ts-rs generates them from the
//! structs in `crates/desktop`, in one test for each `#[ts(export)]`. `.cargo/config.toml` sets the
//! output folder.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use crate::{TaskResult, step};

pub(crate) const FOLDER: &str = "web/packages/adapter-tauri/src/generated";

pub(crate) fn run(root: &Path) -> TaskResult {
    // Before the types are deleted, so that they stay if this fails.
    step(root, export().arg("--no-run"))?;
    // ts-rs only adds to a file, so a type that was deleted in Rust would stay.
    match fs::remove_dir_all(root.join(FOLDER)) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(format!("{FOLDER}: {error}"));
        }
        _ => {}
    }
    step(root, &mut export())
}

fn export() -> Command {
    let mut test = Command::new("cargo");
    test.args(["test", "--package", "desktop", "--lib", "--locked"])
        .args(["--quiet", "export_bindings"]);
    test
}
