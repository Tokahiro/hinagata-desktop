//! The desktop program. Only this crate depends on Tauri.

mod balances;
mod expenses;
mod household;
mod people;
mod problem;

use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;

use application::UseCases;
use tauri::async_runtime::spawn_blocking;
use tauri::{App, Builder, Context, Manager, Runtime, WebviewWindowBuilder};

use crate::problem::Problem;

/// The state that the commands share.
struct AppState {
    use_cases: Arc<UseCases>,
}

impl AppState {
    /// Runs a use case on a thread where blocking is allowed.
    async fn run<T: Send + 'static>(
        &self,
        call: impl FnOnce(&UseCases) -> Result<T, application::Error> + Send + 'static,
    ) -> Result<T, Problem> {
        let use_cases = Arc::clone(&self.use_cases);
        match spawn_blocking(move || call(&use_cases)).await {
            Ok(result) => result.map_err(Problem::from),
            Err(stopped) => Err(Problem::broken(&stopped)),
        }
    }
}

/// All commands. build.rs and capabilities/main.json must list them too.
pub fn with_commands<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        household::get_household,
        people::add_person,
        expenses::add_expense,
        expenses::remove_expense,
    ])
}

/// The configuration, the front end and the capabilities, embedded at compile time.
pub fn context<R: Runtime>() -> Context<R> {
    tauri::generate_context!()
}

/// Opens the store in `data`, or in the app data folder of the operating system. The window opens
/// after it, so that no command can run without a store.
pub fn start<R: Runtime>(app: &App<R>, data: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let folder = match data {
        Some(folder) => folder,
        None => app.path().app_local_data_dir()?,
    };
    app.manage(AppState {
        use_cases: Arc::new(app::open(&folder)?),
    });
    for window in &app.config().app.windows {
        WebviewWindowBuilder::from_config(app, window)?.build()?;
    }
    Ok(())
}
