import { postman } from "./api";
import { aws, cloudflare } from "./cloud";
import { github } from "./git";
import { clickup } from "./productivity";

export const SERVERS = [aws, clickup, cloudflare, github, postman];
