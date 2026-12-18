import { postman } from "./api";
import { aws, cloudflare } from "./cloud";
import { github, gitlab } from "./git";
import { rovo } from "./orgs";
import { clickup } from "./productivity";

export const SERVERS = [aws, clickup, cloudflare, github, gitlab, postman, rovo];
