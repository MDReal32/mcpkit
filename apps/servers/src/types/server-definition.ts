import type { Auth } from "./auth";
import type { Connect } from "./connect";
import type { Timeouts } from "./timeouts";

export interface ServerDefinition {
  name: string;
  title: string;
  section: string;
  connect: Connect;
  auth: Auth;
  timeouts?: Timeouts;
}
