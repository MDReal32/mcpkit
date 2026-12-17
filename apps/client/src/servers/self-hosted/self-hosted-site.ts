import type { SelfHostedHost } from "./self-hosted-host";

export interface SelfHostedSite {
  name: string;
  hosts: SelfHostedHost[];
}
