import type { FoundHost } from "./found-host";

export interface HostFinding {
  state: "finding";
}

export interface HostFound {
  state: "found";
  found: FoundHost;
}

export interface HostNotFound {
  state: "failed";
  reason: string;
}

/** Where the lookup of a typed host stands. */
export type HostLookup = HostFinding | HostFound | HostNotFound;
