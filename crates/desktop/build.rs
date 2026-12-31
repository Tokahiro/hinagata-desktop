fn main() {
    // With this list, Tauri rejects commands that no capability allows. Without it, the window can
    // call all of them.
    let commands = tauri_build::AppManifest::new().commands(&[
        "get_household",
        "add_person",
        "add_expense",
        "remove_expense",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .expect("tauri.conf.json and the capabilities must be valid");
}
