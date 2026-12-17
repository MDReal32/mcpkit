import { defineServer } from "../../../../define-server";

export const rovo = defineServer({
  name: "rovo",
  title: "Rovo (Atlassian)",
  section: "orgs/atlassian",
  connect: {
    type: "remote",
    url: "https://mcp.atlassian.com/v1/mcp"
  },
  auth: {
    type: "dcr"
  },
  permissions: {
    type: "url",
    url: "https://id.atlassian.com/manage-profile/apps"
  }
});
