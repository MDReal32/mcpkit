import { addAttachments } from "./add-attachments";
import { addComment } from "./add-comment";
import { addWorklog } from "./add-worklog";
import { assign } from "./assign";
import { createIssue } from "./create-issue";
import { createRemoteLink } from "./create-remote-link";
import { deleteRemoteLink } from "./delete-remote-link";
import { deleteRemoteLinkByGlobalId } from "./delete-remote-link-by-global-id";
import { doTransition } from "./do-transition";
import { editIssue } from "./edit-issue";
import { findUsers } from "./find-users";
import { getAttachment } from "./get-attachment";
import { getBoardSprints } from "./get-board-sprints";
import { getBoards } from "./get-boards";
import { getComments } from "./get-comments";
import { getFields } from "./get-fields";
import { getIssue } from "./get-issue";
import { getMyself } from "./get-myself";
import { getProject } from "./get-project";
import { getProjects } from "./get-projects";
import { getRemoteLink } from "./get-remote-link";
import { getRemoteLinks } from "./get-remote-links";
import { getServerInfo } from "./get-server-info";
import { getSprintIssues } from "./get-sprint-issues";
import { getTransitions } from "./get-transitions";
import { getWorklogs } from "./get-worklogs";
import { linkIssues } from "./link-issues";
import { search } from "./search";
import { searchUsingPost } from "./search-using-post";
import { updateComment } from "./update-comment";
import { updateRemoteLink } from "./update-remote-link";

/** Jira Data Center 9.x, which Atlassian publishes no OpenAPI document for: its core endpoints, by hand. */
export const DATA_CENTER_9_TOOLS = [
  getIssue,
  createIssue,
  editIssue,
  search,
  searchUsingPost,
  getComments,
  addComment,
  updateComment,
  getTransitions,
  doTransition,
  assign,
  getAttachment,
  addAttachments,
  getWorklogs,
  addWorklog,
  linkIssues,
  getRemoteLinks,
  createRemoteLink,
  deleteRemoteLinkByGlobalId,
  getRemoteLink,
  updateRemoteLink,
  deleteRemoteLink,
  getFields,
  getProjects,
  getProject,
  getMyself,
  findUsers,
  getServerInfo,
  getBoards,
  getBoardSprints,
  getSprintIssues,
];
