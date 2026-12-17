import type { ServerState } from "./state/server-state";

export interface Server {
  name: string;
  title: string;
  section: string;
  auth: string;
  state: ServerState;
  permissionsUrl?: string;
}
