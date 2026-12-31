import { expect, test } from "bun:test";

import { Screen } from "@app/presentation";

import { failed, HOME, ready, send } from "./driver.ts";

const LOADED = { kind: "loaded", answer: { ok: true, value: HOME } } as const;

test("the first start loads and shows the household", () => {
  const screen = new Screen();
  expect(send(screen, { kind: "refresh" })).toEqual([{ kind: "load" }]);
  expect(screen.view()).toMatchObject({ loading: true, household: null, notice: null });

  expect(send(screen, LOADED)).toEqual([]);
  expect(screen.view()).toMatchObject({ loading: false, notice: null });
  expect(screen.view().household).toEqual({
    people: [
      { id: "p1", name: "Anna", standing: "gets-back", balance: "gets back 6.25 EUR" },
      { id: "p2", name: "Bo", standing: "owes", balance: "owes 6.25 EUR" },
    ],
    payments: [{ id: "p2 p1", from: "Bo", to: "Anna", amount: "6.25 EUR" }],
    expenses: [
      {
        id: "e1",
        what: "Dinner",
        amount: "12.50 EUR",
        paidBy: "Anna",
        sharedBy: "everyone",
        day: "25 Dec 2026",
      },
    ],
  });
});

test("an expense lists its sharers unless everyone shares it", () => {
  const people = [...HOME.people, { id: "p3", name: "Cy" }];
  const { household } = ready({ ...HOME, people }).view();
  expect(household?.expenses[0]?.sharedBy).toBe("Anna, Bo");
  expect(household?.people[2]).toMatchObject({ standing: "even", balance: "is even" });
});

test("a failed load shows a notice, keeps the data and can be retried", () => {
  const notice = "The data cannot be read. Try again. If that fails too, restart the program.";
  const first = new Screen();
  send(first, { kind: "refresh" }, { kind: "loaded", answer: failed("broken") });
  expect(first.view()).toMatchObject({ loading: false, household: null, notice });

  const screen = ready();
  send(screen, { kind: "refresh" }, { kind: "loaded", answer: failed("broken") });
  expect(screen.view().household?.expenses).toHaveLength(1);
  expect(screen.view()).toMatchObject({ loading: false, notice });

  expect(send(screen, { kind: "refresh" })).toEqual([{ kind: "load" }]);
  send(screen, LOADED);
  expect(screen.view().notice).toBeNull();
});

test("a refresh during a load runs after it", () => {
  const screen = ready();
  expect(send(screen, { kind: "refresh" })).toEqual([{ kind: "load" }]);
  expect(send(screen, { kind: "refresh" })).toEqual([]);
  expect(send(screen, { kind: "refresh" })).toEqual([]);
  expect(send(screen, LOADED)).toEqual([{ kind: "load" }]);
  expect(send(screen, LOADED)).toEqual([]);
  expect(screen.view().loading).toBe(false);
});
