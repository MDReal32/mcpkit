import type { Auth } from "./auth";
import type { Connect } from "./connect";
import type { Permissions } from "./permissions";
import type { Timeouts } from "./timeouts";

export interface ServerDefinition {
  name: string;
  title: string;
  section: string;
  connect: Connect;
  auth: Auth;
  permissions?: Permissions;
  timeouts?: Timeouts;
}
