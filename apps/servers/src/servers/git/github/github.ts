import { defineServer } from "../../../define-server";

export const github = defineServer({
  name: "github",
  title: "GitHub",
  section: "git",
  connect: {
    type: "remote",
    url: "https://api.githubcopilot.com/mcp/"
  },
  auth: {
    type: "device_flow",
    clientId: "Ov23liIy5pi85X0MzBqr",
    deviceAuthorizationEndpoint: "https://github.com/login/device/code",
    tokenEndpoint: "https://github.com/login/oauth/access_token",
    scopes: ["read:user", "repo"]
  }
});
