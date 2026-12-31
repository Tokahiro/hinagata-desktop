use domain::{Name, Person, PersonId};

use crate::{Error, UseCases};

impl UseCases {
    pub fn add_person(&self, id: PersonId, name: &str) -> Result<(), Error> {
        let person = Person {
            id,
            name: Name::new(name)?,
        };
        if self.store.add_person(&person)? {
            Ok(())
        } else {
            Err(Error::NameTaken)
        }
    }
}
