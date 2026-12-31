use std::collections::BTreeMap;

use domain::{Cents, Expense, ExpenseId, NewExpense, PersonId, Timestamp, Uuid};
use rusqlite::{Connection, Result, Row, params};

use crate::people::{id, invalid_value};

pub(crate) fn all(connection: &Connection) -> Result<Vec<Expense>> {
    let mut shares = BTreeMap::<Uuid, Vec<PersonId>>::new();
    let mut statement = connection.prepare_cached("SELECT expense, person FROM expense_share")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        shares
            .entry(id(row, 0)?)
            .or_default()
            .push(PersonId(id(row, 1)?));
    }
    connection
        .prepare_cached(
            "SELECT id, what, cents, paid_by, added_at FROM expense
             ORDER BY added_at DESC, id DESC",
        )?
        .query_map([], |row| {
            let shared_by = shares.remove(&id(row, 0)?).unwrap_or_default();
            expense(row, shared_by)
        })?
        .collect()
}

pub(crate) fn add(connection: &Connection, expense: &Expense) -> Result<()> {
    let id = expense.id().0.to_string();
    connection
        .prepare_cached(
            "INSERT INTO expense (id, what, cents, paid_by, added_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?
        .execute(params![
            id,
            expense.what(),
            expense.cents().0,
            expense.paid_by().0.to_string(),
            expense.added_at().0,
        ])?;
    let mut share =
        connection.prepare_cached("INSERT INTO expense_share (expense, person) VALUES (?1, ?2)")?;
    for person in expense.shared_by() {
        share.execute(params![id, person.0.to_string()])?;
    }
    Ok(())
}

pub(crate) fn remove(connection: &Connection, id: ExpenseId) -> Result<bool> {
    let removed = connection
        .prepare_cached("DELETE FROM expense WHERE id = ?1")?
        .execute([id.0.to_string()])?;
    Ok(removed > 0)
}

/// Reads the columns `id, what, cents, paid_by, added_at`.
fn expense(row: &Row<'_>, shared_by: Vec<PersonId>) -> Result<Expense> {
    let new = NewExpense {
        id: ExpenseId(id(row, 0)?),
        what: row.get(1)?,
        cents: Cents(row.get(2)?),
        paid_by: PersonId(id(row, 3)?),
        shared_by,
    };
    Expense::new(new, Timestamp(row.get(4)?)).map_err(invalid_value(1))
}
