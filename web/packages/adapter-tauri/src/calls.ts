import type { Answer, Household, NewExpense, NewPerson } from "@app/presentation";
import { invoke } from "@tauri-apps/api/core";

import { failureOf } from "./failure.ts";
import type * as commands from "./generated/commands.ts";

export function loadHousehold(): Promise<Answer<Household>> {
  // Fails to compile when the commands and the types of `presentation` differ.
  return call<commands.Household>("get_household");
}

export function addPerson(person: NewPerson): Promise<Answer> {
  return call<null>("add_person", { person: person satisfies commands.NewPerson });
}

export function addExpense({ sharedBy, ...rest }: NewExpense): Promise<Answer> {
  const expense: commands.NewExpense = { ...rest, sharedBy: [...sharedBy] };
  return call<null>("add_expense", { expense });
}

export function removeExpense(id: string): Promise<Answer> {
  return call<null>("remove_expense", { id });
}

/** Never throws, because the form stays in "saving" until it gets an answer. */
async function call<Value>(
  command: string,
  values?: Record<string, unknown>,
): Promise<Answer<Value>> {
  try {
    return { ok: true, value: await invoke<Value>(command, values) };
  } catch (error) {
    return { ok: false, failure: failureOf(error) };
  }
}
