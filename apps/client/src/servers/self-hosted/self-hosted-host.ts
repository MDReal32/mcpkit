import type { ServerState } from "../state/server-state";

export interface SelfHostedHost {
  product: string;
  host: string;
  version: string;
  tools: string;
  state: ServerState;
}
