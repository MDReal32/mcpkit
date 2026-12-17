import { failureOf } from "../../api/failure-of";
import type { HostForm } from "../host-form";
import { sitePath } from "./site-path";

export const addSite = async (server: string, name: string, products: Record<string, HostForm>) => {
  const response = await fetch(sitePath(server), {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name, products })
  });
  if (!response.ok) {
    throw await failureOf(response);
  }
};
