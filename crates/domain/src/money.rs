use std::ops::{AddAssign, Neg, SubAssign};

/// An amount of money in whole cents. A negative amount is a debt.
///
/// The sum of 90 billion expenses of the maximum amount fits in an `i64`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cents(pub i64);

impl AddAssign for Cents {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl SubAssign for Cents {
    fn sub_assign(&mut self, other: Self) {
        self.0 -= other.0;
    }
}

impl Neg for Cents {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

/// The currency of all amounts. It must have 100 cents to the unit.
pub const CURRENCY: &str = "EUR";
