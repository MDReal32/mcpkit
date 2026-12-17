import { defineServer } from "../../../define-server";

export const postman = defineServer({
  name: "postman",
  title: "Postman",
  section: "api",
  connect: {
    type: "remote",
    url: "https://mcp.postman.com/mcp"
  },
  auth: {
    type: "dcr"
  }
});
