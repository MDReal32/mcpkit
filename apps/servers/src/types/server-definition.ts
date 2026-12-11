import type { Auth } from "./auth";
import type { Connect } from "./connect";

export interface ServerDefinition {
  name: string;
  title: string;
  section: string;
  connect: Connect;
  auth: Auth;
}
