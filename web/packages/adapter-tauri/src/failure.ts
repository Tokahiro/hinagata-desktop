import type { Failure } from "@app/presentation";

import type { Problem } from "./generated/commands.ts";

/**
 * Maps the error of a command. Errors from Tauri itself are strings, for example if a permission is
 * missing.
 */
export function failureOf(error: unknown): Failure {
  if (typeof error !== "object" || error === null || !("code" in error)) return { kind: "broken" };
  const problem = error as Problem;
  switch (problem.code) {
    case "invalid":
      return { kind: "invalid", message: sentence(problem.detail) };
    case "personNotFound":
    case "expenseNotFound":
      return { kind: "not-found" };
    case "nameTaken":
      return { kind: "name-taken" };
    case "broken":
      return { kind: "broken" };
  }
}

/** The messages of the domain start in lower case and have no full stop. */
function sentence(text: string): string {
  return `${text.charAt(0).toUpperCase()}${text.slice(1)}.`;
}
