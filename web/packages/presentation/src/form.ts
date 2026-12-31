import type { Answer, Effect, Failure } from "./effects.ts";

export type Field = "name" | "what" | "amount" | "payer" | "sharers";

export type FieldError = { readonly field: Field; readonly text: string };

export type Form<Draft> = {
  readonly draft: Draft;
  readonly errors: readonly FieldError[];
  /** An error that belongs to no field. */
  readonly problem: string | null;
  /** The draft that is being saved. */
  readonly saving: Draft | null;
};

export type Checked<Value> =
  | { readonly ok: true; readonly value: Value }
  | { readonly ok: false; readonly errors: readonly FieldError[] };

const NAME_TAKEN =
  "Your first entry was not saved, because its name is taken. Save again to add this one.";

export function emptyForm<Draft>(draft: Draft): Form<Draft> {
  return { draft, errors: [], problem: null, saving: null };
}

export function errorOf(form: Form<unknown>, field: Field): string | null {
  return form.errors.find((error) => error.field === field)?.text ?? null;
}

export function edit<Draft>(form: Form<Draft>, field: Field, change: Partial<Draft>): Form<Draft> {
  const errors = form.errors.filter((error) => error.field !== field);
  return { ...form, draft: { ...form.draft, ...change }, errors };
}

export function submit<Draft, Value>(
  form: Form<Draft>,
  checked: Checked<Value>,
  save: (value: Value) => Effect,
): [Form<Draft>, Effect[]] {
  if (form.saving) return [form, []];
  if (!checked.ok) {
    const focus = checked.errors.slice(0, 1).map(({ field }): Effect => ({ kind: "focus", field }));
    return [{ ...form, errors: checked.errors, problem: null }, focus];
  }
  const saving = { ...form, errors: [], problem: null, saving: form.draft };
  return [saving, [save(checked.value)]];
}

export function answered<Draft>(form: Form<Draft>, empty: Draft, answer: Answer): Form<Draft> {
  const open = { ...form, saving: null };
  if (answer.ok) {
    // Keep what the user has typed since the submit.
    return form.draft === form.saving ? emptyForm(empty) : open;
  }
  if (answer.failure.kind === "name-taken") {
    // The field can have another name by now.
    if (form.draft !== form.saving) return { ...open, problem: NAME_TAKEN };
    return { ...open, errors: [{ field: "name", text: "There is a person with this name." }] };
  }
  return { ...open, problem: problemOf(answer.failure) };
}

function problemOf(failure: Failure): string {
  switch (failure.kind) {
    case "invalid":
      return failure.message;
    case "not-found":
      return "A person in this form is not in the household. Choose again.";
    default:
      return "This was not saved. Save again. If that fails too, restart the program.";
  }
}
