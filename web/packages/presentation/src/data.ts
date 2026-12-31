import type { Answer, Effect } from "./effects.ts";
import type { Household } from "./household.ts";

/** The household and its loading state. */
export type Data = {
  readonly loading: boolean;
  /** Something changed during the current load, so another one must follow. */
  readonly again: boolean;
  /** The last load failed. */
  readonly broken: boolean;
  /** Null until the first load succeeds. */
  readonly household: Household | null;
};

export const NO_DATA: Data = { loading: false, again: false, broken: false, household: null };

/** Runs one load at a time, so that an old answer cannot replace a newer one. */
export function load(data: Data): [Data, Effect[]] {
  if (data.loading) return [{ ...data, again: true }, []];
  return [{ ...data, loading: true, again: false }, [{ kind: "load" }]];
}

export function loaded(data: Data, answer: Answer<Household>): [Data, Effect[]] {
  const household = answer.ok ? answer.value : data.household;
  const next = { ...data, loading: false, broken: !answer.ok, household };
  return data.again ? load(next) : [next, []];
}
