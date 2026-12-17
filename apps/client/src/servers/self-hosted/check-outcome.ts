import type { CheckResult } from "./check-result";

export interface CheckPassed {
  passed: true;
  result: CheckResult;
}

export interface CheckFailed {
  passed: false;
  reason: string;
}

export type CheckOutcome = CheckPassed | CheckFailed;
