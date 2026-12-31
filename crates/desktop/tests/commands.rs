//! Calls the commands through the mock runtime of Tauri, without a real window. The tests use the
//! real context, because `tauri::test::mock_context` does not check the capabilities.

use std::path::Path;

use serde_json::{Value, json};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{App, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const ANNA: &str = "00000000-0000-4000-8000-000000000001";
const BO: &str = "00000000-0000-4000-8000-000000000002";
const DINNER: &str = "00000000-0000-4000-8000-00000000000d";

/// The origin of the front end. On Windows, Tauri uses an http address instead of its own scheme.
const PAGE: &str = if cfg!(windows) {
    "http://tauri.localhost"
} else {
    "tauri://localhost"
};

fn program(data: &Path) -> App<MockRuntime> {
    let app = desktop::with_commands(mock_builder())
        .build(desktop::context())
        .unwrap();
    desktop::start(&app, Some(data.to_path_buf())).unwrap();
    app
}

fn call(app: &App<MockRuntime>, command: &str, values: Value) -> Result<Value, Value> {
    let window = app.get_webview_window("main").unwrap();
    call_from(&window, PAGE, command, values)
}

fn call_from(
    window: &WebviewWindow<MockRuntime>,
    page: &str,
    command: &str,
    values: Value,
) -> Result<Value, Value> {
    let request = InvokeRequest {
        cmd: command.to_string(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: page.parse().unwrap(),
        body: InvokeBody::Json(values),
        headers: tauri::http::HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    get_ipc_response(window, request).map(|answer| answer.deserialize().unwrap())
}

fn dinner() -> Value {
    json!({ "expense": {
        "id": DINNER, "what": "Dinner", "cents": 1250, "paidBy": ANNA, "sharedBy": [ANNA, BO],
    } })
}

fn refused(code: &str) -> Result<Value, Value> {
    Err(json!({ "code": code }))
}

#[test]
fn people_and_expenses_can_be_added_and_removed() {
    let folder = tempfile::tempdir().unwrap();
    let app = program(folder.path());
    for (id, name) in [(ANNA, " Anna "), (BO, "Bo")] {
        let person = json!({ "person": { "id": id, "name": name } });
        assert_eq!(call(&app, "add_person", person), Ok(Value::Null));
    }
    assert_eq!(call(&app, "add_expense", dinner()), Ok(Value::Null));

    let mut household = call(&app, "get_household", json!({})).unwrap();
    let added_at = household["expenses"][0]["addedAt"].take();
    assert!(added_at.is_i64(), "{added_at}");
    assert_eq!(
        household,
        json!({
            "currency": "EUR",
            "people": [{ "id": ANNA, "name": "Anna" }, { "id": BO, "name": "Bo" }],
            "expenses": [{
                "id": DINNER, "what": "Dinner", "cents": 1250, "paidBy": ANNA,
                "sharedBy": [ANNA, BO], "addedAt": null,
            }],
            "balances": [{ "person": ANNA, "cents": 625 }, { "person": BO, "cents": -625 }],
            "settlement": [{ "from": BO, "to": ANNA, "cents": 625 }],
        })
    );

    let id = json!({ "id": DINNER });
    assert_eq!(call(&app, "remove_expense", id.clone()), Ok(Value::Null));
    assert_eq!(call(&app, "remove_expense", id), refused("expenseNotFound"));
}

#[test]
fn domain_errors_have_a_code() {
    let folder = tempfile::tempdir().unwrap();
    let app = program(folder.path());
    let person = |id: &str, name: &str| json!({ "person": { "id": id, "name": name } });
    assert_eq!(
        call(&app, "add_person", person(ANNA, "Anna")),
        Ok(Value::Null)
    );

    let taken = call(&app, "add_person", person(BO, "ANNA"));
    assert_eq!(taken, refused("nameTaken"));
    // Bo does not exist.
    let expense = call(&app, "add_expense", dinner());
    assert_eq!(expense, refused("personNotFound"));
    for (id, name) in [("x", "Bo"), (BO, " ")] {
        let invalid = call(&app, "add_person", person(id, name)).unwrap_err();
        assert_eq!(invalid["code"], "invalid");
        assert!(invalid["detail"].is_string(), "{invalid}");
    }

    // Errors from Tauri itself are strings. The front end relies on this difference.
    let without_a_name = json!({ "person": { "id": ANNA } });
    let refused = call(&app, "add_person", without_a_name).unwrap_err();
    assert!(refused.is_string(), "{refused}");
}

#[test]
fn only_the_main_window_can_call_only_the_allowed_commands() {
    let folder = tempfile::tempdir().unwrap();
    let app = program(folder.path());
    let main = app.get_webview_window("main").unwrap();
    let other = WebviewWindowBuilder::new(&app, "other", WebviewUrl::default())
        .build()
        .unwrap();
    for (window, page, command) in [
        (&other, PAGE, "get_household"),
        (&main, "https://example.com", "get_household"),
        (&main, PAGE, "plugin:app|version"),
        (&main, PAGE, "plugin:event|listen"),
        (&main, PAGE, "no_such_command"),
    ] {
        let refused = call_from(window, page, command, json!({})).unwrap_err();
        assert!(refused.to_string().contains("not allowed"), "{refused}");
    }
}

#[test]
fn the_startup_error_names_a_damaged_database() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("household.db"), "x".repeat(4096)).unwrap();
    let app = desktop::with_commands(mock_builder())
        .build(desktop::context())
        .unwrap();
    let error = desktop::start(&app, Some(folder.path().to_path_buf())).unwrap_err();
    assert!(error.to_string().contains("household.db"), "{error}");
    assert!(app.get_webview_window("main").is_none());
}
