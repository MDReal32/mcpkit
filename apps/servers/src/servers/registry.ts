import { aws, cloudflare } from "./cloud";
import { github } from "./git";

export const SERVERS = [aws, cloudflare, github];
