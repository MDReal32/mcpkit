import { defineServer } from "../../../define-server";

export const cloudflare = defineServer({
  name: "cloudflare",
  title: "Cloudflare",
  section: "cloud",
  connect: {
    type: "remote",
    url: "https://mcp.cloudflare.com/mcp"
  },
  auth: {
    type: "dcr"
  },
  permissions: {
    type: "url",
    url: "https://dash.cloudflare.com/profile/access-management/authorization"
  }
});
