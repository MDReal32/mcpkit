import { defineTool } from "@usemcpkit/core";
import { JIRA_DATA_CENTER_9 } from "../../const";

export const updateRemoteLink = defineTool({
  name: "rest/api/2/issue/{issueIdOrKey}/remotelink/{linkId}:put",
  description: "Change an external (remote) link of an issue; send the whole link, since it is replaced.",
  input: {
    type: "object",
    properties: {
      issueIdOrKey: { type: "string", description: "Issue id or key, such as PROJ-123." },
      linkId: { type: "string", description: "Id of the remote link." },
      globalId: {
        type: "string",
        description:
          "A unique id the linking application gives the link, so it can be found and replaced later, for example the URL of the merge request.",
      },
      application: {
        type: "object",
        description:
          'The application the link comes from: { type, name }, for example { type: "com.gitlab", name: "GitLab" }.',
      },
      relationship: {
        type: "string",
        description: 'How the link relates to the issue, for example "mentioned in" or "causes".',
      },
      object: {
        type: "object",
        description:
          "The page linked to: { url, title, summary?, icon?: { url16x16, title }, status?: { resolved, icon? } }. url and title are required.",
      },
    },
    required: ["issueIdOrKey", "linkId", "object"],
  },
  request: {
    method: "PUT",
    path: "/rest/api/2/issue/{issueIdOrKey}/remotelink/{linkId}",
    body: ["globalId", "application", "relationship", "object"],
  },
  applies: JIRA_DATA_CENTER_9,
});
