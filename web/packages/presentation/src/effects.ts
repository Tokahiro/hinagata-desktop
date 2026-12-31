import type { Field } from "./form.ts";
import type { NewExpense, NewPerson } from "./household.ts";

/**
 * What the caller must do. If an effect has an answer, the caller must always send it back, also
 * after an error.
 */
export type Effect =
  /** Answer: `loaded`. */
  | { readonly kind: "load" }
  /** Answer: `person-answered`. */
  | { readonly kind: "add-person"; readonly person: NewPerson }
  /** Answer: `expense-answered`. */
  | { readonly kind: "add-expense"; readonly expense: NewExpense }
  /** Answer: `removal-answered`. */
  | { readonly kind: "remove-expense"; readonly id: string }
  /** Move the focus to the first field with an error. */
  | { readonly kind: "focus"; readonly field: Field };

export type Answer<Value = null> =
  { readonly ok: true; readonly value: Value } | { readonly ok: false; readonly failure: Failure };

export type Failure =
  /** A value is not valid. `message` is for the user. */
  | { readonly kind: "invalid"; readonly message: string }
  | { readonly kind: "name-taken" }
  | { readonly kind: "not-found" }
  /** An internal error. */
  | { readonly kind: "broken" };
