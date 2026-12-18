import { failureOf } from "../../api/failure-of";
import type { HostForm } from "../host-form";
import { sitePath } from "./site-path";

export const addSite = async (
  server: string,
  name: string,
  products: Record<string, HostForm>,
  session: string | null
) => {
  const response = await fetch(sitePath(server), {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name, products, session })
  });
  if (!response.ok) {
    throw await failureOf(response);
  }
};
