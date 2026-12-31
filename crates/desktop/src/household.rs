use application::UseCases;
use domain::CURRENCY;
use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::AppState;
use crate::balances::{Balance, Payment};
use crate::expenses::Expense;
use crate::people::Person;
use crate::problem::Problem;

/// The household with its balances and settlement, read as one snapshot.
#[derive(Serialize, TS)]
#[ts(export, export_to = "commands.ts")]
pub(crate) struct Household {
    /// Such as EUR.
    currency: String,
    /// Sorted by name.
    people: Vec<Person>,
    /// Newest first.
    expenses: Vec<Expense>,
    /// One for each person, in the order of `people`. The sum is zero.
    balances: Vec<Balance>,
    /// Payments that settle all balances.
    settlement: Vec<Payment>,
}

impl From<&application::Household> for Household {
    fn from(household: &application::Household) -> Self {
        Self {
            currency: CURRENCY.to_string(),
            people: household.people.iter().map(Person::from).collect(),
            expenses: household.expenses.iter().map(Expense::from).collect(),
            balances: household.balances.iter().map(Balance::from).collect(),
            settlement: household.settlement.iter().map(Payment::from).collect(),
        }
    }
}

/// Everything that the front end shows.
#[tauri::command]
pub(crate) async fn get_household(state: State<'_, AppState>) -> Result<Household, Problem> {
    let household = state.run(UseCases::household).await?;
    Ok(Household::from(&household))
}
