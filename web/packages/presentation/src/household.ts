/** All amounts are in whole cents. */
export type Household = {
  /** Such as `EUR`. */
  readonly currency: string;
  readonly people: readonly Person[];
  /** Newest first. */
  readonly expenses: readonly Expense[];
  readonly balances: readonly Balance[];
  /** The payments that settle all balances. */
  readonly settlement: readonly Payment[];
};

export type Person = {
  readonly id: string;
  readonly name: string;
};

export type NewPerson = Person;

export type NewExpense = {
  readonly id: string;
  readonly what: string;
  readonly cents: number;
  /** The id of a person, as in `sharedBy`. */
  readonly paidBy: string;
  readonly sharedBy: readonly string[];
};

export type Expense = NewExpense & {
  /** Milliseconds since 1970. */
  readonly addedAt: number;
};

/** What a person paid minus their shares. Positive when they get money back. */
export type Balance = {
  readonly person: string;
  readonly cents: number;
};

export type Payment = {
  readonly from: string;
  readonly to: string;
  readonly cents: number;
};

export function nameOf(household: Household, id: string): string {
  return household.people.find((person) => person.id === id)?.name ?? "Unknown person";
}
