use std::fs;
use std::path::Path;

use domain::{Expense, Name};

/// The forms check the limits too, to show an error beside the field.
#[test]
fn the_front_end_has_the_limits_of_the_domain() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/packages/presentation/src");
    for (file, constant, limit) in [
        (
            "people/person-form.ts",
            "MAX_NAME_CHARACTERS",
            Name::MAX_CHARACTERS.to_string(),
        ),
        (
            "expenses/expense-form.ts",
            "MAX_EXPENSE_CHARACTERS",
            Expense::MAX_CHARACTERS.to_string(),
        ),
        (
            "expenses/expense-form.ts",
            "MAX_EXPENSE_CENTS",
            Expense::MAX_CENTS.to_string(),
        ),
    ] {
        let text = fs::read_to_string(source.join(file)).unwrap();
        let expected = format!("const {constant} = {limit};");
        assert!(
            text.replace('_', "").contains(&expected.replace('_', "")),
            "{expected}"
        );
    }
}
