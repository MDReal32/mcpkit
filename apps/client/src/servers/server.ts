import type { SelfHosted } from "./self-hosted/self-hosted";
import type { ServerState } from "./state/server-state";

export interface Server {
  name: string;
  title: string;
  section: string;
  auth: string;
  state: ServerState;
  permissionsUrl?: string;
  selfHosted?: SelfHosted;
}
