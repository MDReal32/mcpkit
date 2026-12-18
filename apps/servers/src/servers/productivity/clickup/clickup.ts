import { defineServer } from "../../../define-server";

export const clickup = defineServer({
  name: "clickup",
  title: "ClickUp",
  section: "productivity",
  connect: {
    type: "remote",
    url: "https://mcp.clickup.com/mcp"
  },
  auth: {
    type: "dcr"
  }
});
