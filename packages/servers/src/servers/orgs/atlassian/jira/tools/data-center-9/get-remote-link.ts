import { defineTool } from "@usemcpkit/core";
import { JIRA_DATA_CENTER_9 } from "../../const";

export const getRemoteLink = defineTool({
  name: "rest/api/2/issue/{issueIdOrKey}/remotelink/{linkId}:get",
  description: "Get one external (remote) link of an issue.",
  input: {
    type: "object",
    properties: {
      issueIdOrKey: { type: "string", description: "Issue id or key, such as PROJ-123." },
      linkId: { type: "string", description: "Id of the remote link." },
    },
    required: ["issueIdOrKey", "linkId"],
  },
  request: {
    method: "GET",
    path: "/rest/api/2/issue/{issueIdOrKey}/remotelink/{linkId}",
  },
  applies: JIRA_DATA_CENTER_9,
});
