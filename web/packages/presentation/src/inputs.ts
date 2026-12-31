import type { Answer } from "./effects.ts";
import type { Household } from "./household.ts";

/** Events from the user, and answers to effects. */
export type Input =
  /** The first input, or a retry after an error. */
  | { readonly kind: "refresh" }
  | { readonly kind: "loaded"; readonly answer: Answer<Household> }
  | { readonly kind: "name-typed"; readonly text: string }
  /** `newId` is a new UUID. */
  | { readonly kind: "person-submitted"; readonly newId: string }
  | { readonly kind: "person-answered"; readonly answer: Answer }
  | { readonly kind: "what-typed"; readonly text: string }
  | { readonly kind: "amount-typed"; readonly text: string }
  | { readonly kind: "payer-picked"; readonly id: string }
  | { readonly kind: "sharer-toggled"; readonly id: string }
  | { readonly kind: "expense-submitted"; readonly newId: string }
  | { readonly kind: "expense-answered"; readonly answer: Answer }
  | { readonly kind: "removal-asked"; readonly id: string }
  | { readonly kind: "removal-cancelled" }
  | { readonly kind: "removal-confirmed" }
  | { readonly kind: "removal-answered"; readonly answer: Answer };
