import type { ServerState } from "./server-state";

export interface Server {
  name: string;
  title: string;
  section: string;
  auth: string;
  state: ServerState;
  permissionsUrl?: string;
}
