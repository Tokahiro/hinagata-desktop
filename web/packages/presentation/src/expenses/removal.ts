import type { Failure } from "../effects.ts";

/** The confirmation dialog for removing an expense. */
export type RemovalView = {
  readonly id: string;
  readonly what: string;
  readonly amount: string;
  readonly problem: string | null;
  /** While true, the dialog cannot be closed. */
  readonly removing: boolean;
};

export function removalProblem(failure: Failure): string {
  return failure.kind === "invalid"
    ? failure.message
    : "This was not removed. Try again. If that fails too, restart the program.";
}
