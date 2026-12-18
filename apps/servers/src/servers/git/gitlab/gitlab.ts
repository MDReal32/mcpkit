import { defineServer } from "../../../define-server";

export const gitlab = defineServer({
  name: "gitlab",
  title: "GitLab",
  section: "git",
  connect: {
    type: "remote",
    url: "https://gitlab.com/api/v4/mcp"
  },
  auth: {
    type: "oauth_app",
    clientId: "b53d1de62557ac391bfe4660b4b346861522fc1dba2fb6fc60802e4568f53cd9"
  },
  permissions: {
    type: "url",
    url: "https://gitlab.com/-/user_settings/applications"
  }
});
