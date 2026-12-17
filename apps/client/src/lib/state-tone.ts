import type { ServerState } from "./server-state";

export interface StateTone {
  text: string;
  dot: string;
}

export const STATE_TONES: Record<ServerState, StateTone> = {
  connected: { text: "text-success", dot: "bg-success" },
  expired: { text: "text-fail", dot: "bg-fail" },
  "not connected": { text: "text-muted", dot: "bg-muted" }
};
