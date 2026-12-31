import { type PaymentRow, paymentRows } from "./balances/balances.ts";
import { type Data, load, loaded, NO_DATA } from "./data.ts";
import type { Answer, Effect } from "./effects.ts";
import {
  checkExpense,
  type ExpenseDraft,
  type ExpenseFormView,
  expenseFormView,
  NO_EXPENSE,
  toggled,
} from "./expenses/expense-form.ts";
import { type ExpenseRow, expenseRows } from "./expenses/list.ts";
import { removalProblem, type RemovalView } from "./expenses/removal.ts";
import { answered, edit, emptyForm, type Form, submit } from "./form.ts";
import type { Input } from "./inputs.ts";
import { showCents } from "./money.ts";
import { type PersonRow, personRows } from "./people/list.ts";
import {
  checkPerson,
  NO_PERSON,
  type PersonDraft,
  type PersonFormView,
  personFormView,
} from "./people/person-form.ts";

export type ScreenView = {
  /** Why the data is out of date or missing. The user can try a `refresh`. */
  readonly notice: string | null;
  readonly loading: boolean;
  /** Null until the first data is loaded. */
  readonly household: HouseholdView | null;
  readonly personForm: PersonFormView;
  /** Null while there are no people. */
  readonly expenseForm: ExpenseFormView | null;
  /** The dialog is open while this is not null. */
  readonly removal: RemovalView | null;
  /** The last successful action, for a live region. Empty if there is none. */
  readonly message: string;
};

export type HouseholdView = {
  readonly people: readonly PersonRow[];
  readonly payments: readonly PaymentRow[];
  readonly expenses: readonly ExpenseRow[];
};

const BROKEN = "The data cannot be read. Try again. If that fails too, restart the program.";

/** The state machine of the screen. It has no side effects. */
export class Screen {
  #data: Data = NO_DATA;
  #person: Form<PersonDraft> = emptyForm(NO_PERSON);
  #expense: Form<ExpenseDraft> = emptyForm(NO_EXPENSE);
  #removal: RemovalView | null = null;
  #message = "";

  /** The caller runs the effects in order. */
  handle(input: Input): readonly Effect[] {
    switch (input.kind) {
      case "refresh":
        return this.#load();
      case "loaded": {
        const [data, effects] = loaded(this.#data, input.answer);
        this.#data = data;
        return effects;
      }

      case "name-typed":
        this.#person = edit(this.#person, "name", { name: input.text });
        return [];
      case "person-submitted":
        return this.#submitPerson(input.newId);
      case "person-answered":
        return this.#personAnswered(input.answer);

      case "what-typed":
        this.#expense = edit(this.#expense, "what", { what: input.text });
        return [];
      case "amount-typed":
        this.#expense = edit(this.#expense, "amount", { amount: input.text });
        return [];
      case "payer-picked":
        this.#expense = edit(this.#expense, "payer", { paidBy: input.id });
        return [];
      case "sharer-toggled": {
        const leftOut = toggled(this.#expense.draft, input.id);
        this.#expense = edit(this.#expense, "sharers", { leftOut });
        return [];
      }
      case "expense-submitted":
        return this.#submitExpense(input.newId);
      case "expense-answered":
        return this.#expenseAnswered(input.answer);

      case "removal-asked":
        this.#askRemoval(input.id);
        return [];
      case "removal-cancelled":
        if (!this.#removal?.removing) this.#removal = null;
        return [];
      case "removal-confirmed":
        return this.#confirmRemoval();
      case "removal-answered":
        return this.#removalAnswered(input.answer);
    }
  }

  view(): ScreenView {
    const { household } = this.#data;
    const people = household?.people ?? [];
    return {
      notice: this.#data.broken ? BROKEN : null,
      loading: this.#data.loading,
      household: household && {
        people: personRows(household),
        payments: paymentRows(household),
        expenses: expenseRows(household),
      },
      personForm: personFormView(this.#person),
      expenseForm: people.length === 0 ? null : expenseFormView(this.#expense, people),
      removal: this.#removal,
      message: this.#message,
    };
  }

  #load(): readonly Effect[] {
    const [data, effects] = load(this.#data);
    this.#data = data;
    return effects;
  }

  #submitPerson(newId: string): readonly Effect[] {
    const checked = checkPerson(this.#person.draft);
    const [form, effects] = submit(this.#person, checked, (value) => ({
      kind: "add-person",
      person: { id: newId, ...value },
    }));
    this.#person = form;
    this.#message = "";
    return effects;
  }

  // Reload after every answer, also after a failure.

  #personAnswered(answer: Answer): readonly Effect[] {
    if (!this.#person.saving) return [];
    if (answer.ok) this.#sayAdded(this.#person.saving.name);
    this.#person = answered(this.#person, NO_PERSON, answer);
    return this.#load();
  }

  #submitExpense(newId: string): readonly Effect[] {
    const checked = checkExpense(this.#expense.draft, this.#data.household?.people ?? []);
    const [form, effects] = submit(this.#expense, checked, (value) => ({
      kind: "add-expense",
      expense: { id: newId, ...value },
    }));
    this.#expense = form;
    this.#message = "";
    return effects;
  }

  #expenseAnswered(answer: Answer): readonly Effect[] {
    if (!this.#expense.saving) return [];
    if (answer.ok) this.#sayAdded(this.#expense.saving.what);
    this.#expense = answered(this.#expense, NO_EXPENSE, answer);
    return this.#load();
  }

  #sayAdded(what: string): void {
    this.#message = `Added: ${what.trim()}`;
  }

  #askRemoval(id: string): void {
    const { household } = this.#data;
    const expense = household?.expenses.find((other) => other.id === id);
    if (!household || !expense || this.#removal?.removing) return;
    const amount = showCents(expense.cents, household.currency);
    this.#removal = { id, what: expense.what, amount, problem: null, removing: false };
    this.#message = "";
  }

  #confirmRemoval(): readonly Effect[] {
    if (!this.#removal || this.#removal.removing) return [];
    this.#removal = { ...this.#removal, problem: null, removing: true };
    return [{ kind: "remove-expense", id: this.#removal.id }];
  }

  #removalAnswered(answer: Answer): readonly Effect[] {
    if (!this.#removal?.removing) return [];
    // The expense is already gone, which is what the user wants.
    if (answer.ok || answer.failure.kind === "not-found") {
      this.#message = `Removed: ${this.#removal.what}`;
      this.#removal = null;
    } else {
      const problem = removalProblem(answer.failure);
      this.#removal = { ...this.#removal, problem, removing: false };
    }
    return this.#load();
  }
}
