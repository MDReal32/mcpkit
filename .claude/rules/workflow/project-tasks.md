---
description: Every piece of work starts as a task in the UseMCPKit GitHub Project, assigned to the owner, and its status follows the work
---

# Project tasks

The owner keeps the work in the GitHub Project **UseMCPKit** (https://github.com/users/MDReal32/projects/5), linked to
`MDReal32/mcpkit`, so that no idea and no step gets lost.

## Before the work

* Every piece of work starts as a task: a feature, a fix, a refactor, a rule or docs change, or research the owner asked
  for. Add the task before the first change. If a task for it already exists, use that one.
* A task is something to build or change. A question, a remark, a decision or a step such as a merge is not a task: an
  open question goes into the body of the task it blocks, and research for a feature (for example reading master) is
  part of that feature's task.
* Assign every task to `MDReal32`.
* Set Status to **In Progress**, and set **Area** and **Kind**. Leave **Priority** empty unless the owner gives it.
* A task in **In Progress** or later is an issue in `MDReal32/mcpkit`, never a draft. Drafts are only for **Inbox** and
  **Todo**: turn a draft into an issue when its work starts.
* The title says what is being done, in a few words. The body holds the goal and the facts already known: urls, findings,
  open questions.

## While and after the work

* An idea or a later step the owner mentions without starting it goes in as a task with Status **Inbox**.
* When the work is committed on a branch with a pull request, add `Closes #<issue>` to the pull request description and
  move the task to **In Review**. It stays there until the pull request is merged; merging closes the issue and the
  project moves it to **Done**.
* A conversation, a short answer or a status check needs no task.

## Fields

| Field    | Options                                            |
|----------|----------------------------------------------------|
| Status   | Inbox, Todo, In Progress, In Review, Done          |
| Area     | Servers, Auth, CLI, Page, Build & CI, Brand, Docs  |
| Kind     | Feature, Bug, Idea, Decision                       |
| Priority | Now, Next, Later                                   |

GitHub reserves the field name `Type`, so the field is named **Kind**. The project is changed with `gh api graphql`
(`addProjectV2DraftIssue`, `updateProjectV2ItemFieldValue`, `convertProjectV2DraftIssueItemToIssue`).
