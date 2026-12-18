import { failureOf } from "../../api/failure-of";
import type { CheckResult } from "../check-result";
import type { HostForm } from "../host-form";
import { sitePath } from "./site-path";

export const checkHost = async (server: string, product: string, form: HostForm) => {
  const response = await fetch(`${sitePath(server)}/check`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ product, ...form })
  });
  if (!response.ok) {
    throw await failureOf(response);
  }
  const result: CheckResult = await response.json();
  return result;
};
