use serde::Serialize;
use ts_rs::TS;

/// What a person paid minus their shares.
#[derive(Serialize, TS)]
#[ts(export, export_to = "commands.ts")]
pub(crate) struct Balance {
    /// The id of the person.
    person: String,
    /// Positive when the household owes the person.
    cents: i64,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "commands.ts")]
pub(crate) struct Payment {
    /// The id of the person who pays.
    from: String,
    /// The id of the person who receives it.
    to: String,
    cents: i64,
}

impl From<&domain::Balance> for Balance {
    fn from(balance: &domain::Balance) -> Self {
        Self {
            person: balance.person.0.to_string(),
            cents: balance.cents.0,
        }
    }
}

impl From<&domain::Payment> for Payment {
    fn from(payment: &domain::Payment) -> Self {
        Self {
            from: payment.from.0.to_string(),
            to: payment.to.0.to_string(),
            cents: payment.cents.0,
        }
    }
}
