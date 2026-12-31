import { afterEach, expect, test } from "bun:test";

import { addExpense, addPerson, loadHousehold, removeExpense } from "@app/adapter-tauri";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";

const HOME = { currency: "EUR", people: [], expenses: [], balances: [], settlement: [] };
const DINNER = { id: "e1", what: "Dinner", cents: 1250, paidBy: "p1", sharedBy: ["p1"] };

// The mocks of Tauri need `window`.
Object.assign(globalThis, { window: globalThis });
afterEach(clearMocks);

/** Mocks the answer to each command and returns the list of calls. */
function answers(answer: (command: string) => unknown): [string, unknown][] {
  const called: [string, unknown][] = [];
  mockIPC((command, values) => {
    called.push([command, values]);
    return answer(command);
  });
  return called;
}

function refuses(error: unknown): void {
  answers(() => Promise.reject(error));
}

test("each call invokes its command and returns the answer", async () => {
  const called = answers((command) => (command === "get_household" ? HOME : null));
  const done = { ok: true, value: null } as const;
  expect(await loadHousehold()).toEqual({ ok: true, value: HOME });
  expect(await addPerson({ id: "p1", name: "Anna" })).toEqual(done);
  expect(await addExpense(DINNER)).toEqual(done);
  expect(await removeExpense("e1")).toEqual(done);
  expect(called).toEqual([
    ["get_household", {}],
    ["add_person", { person: { id: "p1", name: "Anna" } }],
    ["add_expense", { expense: DINNER }],
    ["remove_expense", { id: "e1" }],
  ]);
});

test("each error code maps to a failure, and anything else is broken", async () => {
  const kinds = {
    personNotFound: "not-found",
    expenseNotFound: "not-found",
    nameTaken: "name-taken",
    broken: "broken",
  } as const;
  for (const [code, kind] of Object.entries(kinds)) {
    refuses({ code });
    expect(await removeExpense("e1")).toEqual({ ok: false, failure: { kind } });
  }
  refuses({ code: "invalid", detail: "a name must be short" });
  const refused = { kind: "invalid", message: "A name must be short." } as const;
  expect(await addPerson({ id: "p1", name: "Anna" })).toEqual({ ok: false, failure: refused });

  for (const error of ["remove_expense not allowed", null, new Error("x"), {}]) {
    refuses(error);
    expect(await loadHousehold()).toEqual({ ok: false, failure: { kind: "broken" } });
  }
});
