import { defineServer } from "../../../../define-server";
import { DATA_CENTER_PRODUCTS } from "./const";

export const rovo = defineServer({
  name: "rovo",
  title: "Rovo (Atlassian)",
  section: "orgs/atlassian",
  connect: {
    type: "remote",
    url: "https://mcp.atlassian.com/v2/mcp"
  },
  auth: {
    type: "dcr"
  },
  permissions: {
    type: "url",
    url: "https://id.atlassian.com/manage-profile/apps"
  },
  selfHosted: DATA_CENTER_PRODUCTS
});
