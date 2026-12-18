import { defineServer } from "../../../define-server";

export const aws = defineServer({
  name: "aws",
  title: "AWS",
  section: "cloud",
  connect: {
    type: "remote",
    url: "https://aws-mcp.us-east-1.api.aws/mcp"
  },
  auth: {
    type: "dcr"
  },
  timeouts: {
    signInSeconds: 3600
  }
});
