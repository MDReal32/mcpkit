import { defineTool } from "@usemcpkit/core";
import { JIRA_DATA_CENTER_9 } from "../../const";

export const getRemoteLinks = defineTool({
  name: "rest/api/2/issue/{issueIdOrKey}/remotelink:get",
  description: "List the external (remote) links of an issue, or the one with a global id.",
  input: {
    type: "object",
    properties: {
      issueIdOrKey: { type: "string", description: "Issue id or key, such as PROJ-123." },
      globalId: {
        type: "string",
        description: "The global id of the remote link, an id the linking application chose, such as a URL.",
      },
    },
    required: ["issueIdOrKey"],
  },
  request: {
    method: "GET",
    path: "/rest/api/2/issue/{issueIdOrKey}/remotelink",
    query: ["globalId"],
  },
  applies: JIRA_DATA_CENTER_9,
});
