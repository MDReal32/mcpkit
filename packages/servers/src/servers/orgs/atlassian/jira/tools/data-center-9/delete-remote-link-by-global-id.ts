import { defineTool } from "@usemcpkit/core";
import { JIRA_DATA_CENTER_9 } from "../../const";

export const deleteRemoteLinkByGlobalId = defineTool({
  name: "rest/api/2/issue/{issueIdOrKey}/remotelink:delete",
  description: "Delete the external (remote) link of an issue that has a global id.",
  input: {
    type: "object",
    properties: {
      issueIdOrKey: { type: "string", description: "Issue id or key, such as PROJ-123." },
      globalId: {
        type: "string",
        description: "The global id of the remote link, an id the linking application chose, such as a URL.",
      },
    },
    required: ["issueIdOrKey", "globalId"],
  },
  request: {
    method: "DELETE",
    path: "/rest/api/2/issue/{issueIdOrKey}/remotelink",
    query: ["globalId"],
  },
  applies: JIRA_DATA_CENTER_9,
});
