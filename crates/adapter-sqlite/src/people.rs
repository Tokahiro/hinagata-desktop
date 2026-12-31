use domain::{Invalid, Name, Person, PersonId, Uuid};
use rusqlite::types::Type;
use rusqlite::{Connection, Result, Row, params};

/// The error for a stored value that is not valid in the domain.
pub(crate) fn invalid_value(column: usize) -> impl FnOnce(Invalid) -> rusqlite::Error {
    move |invalid| rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(invalid))
}

pub(crate) fn id(row: &Row<'_>, column: usize) -> Result<Uuid> {
    row.get_ref(column)?
        .as_str()?
        .parse()
        .map_err(invalid_value(column))
}

pub(crate) fn all(connection: &Connection) -> Result<Vec<Person>> {
    connection
        .prepare_cached("SELECT id, name FROM person ORDER BY name_key")?
        .query_map([], |row| {
            let name = Name::new(row.get_ref(1)?.as_str()?).map_err(invalid_value(1))?;
            Ok(Person {
                id: PersonId(id(row, 0)?),
                name,
            })
        })?
        .collect()
}

/// Returns false if the name is taken.
pub(crate) fn add(connection: &Connection, person: &Person) -> Result<bool> {
    let added = connection
        .prepare_cached(
            "INSERT INTO person (id, name, name_key) VALUES (?1, ?2, ?3)
             ON CONFLICT (name_key) DO NOTHING",
        )?
        .execute(params![
            person.id.0.to_string(),
            person.name.as_str(),
            person.name.key()
        ])?;
    Ok(added == 1)
}
