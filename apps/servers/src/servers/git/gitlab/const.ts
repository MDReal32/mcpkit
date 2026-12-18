import type { SelfHostedProduct } from "@usemcpkit/bindings";

/**
 * GitLab Self-Managed: the host's own MCP server answers from 18.6, on the Free tier from 19.2; other hosts get the
 * OpenAPI alternative, whose generated file starts in 15.4. The version needs a token.
 */
export const SELF_MANAGED_PRODUCTS: SelfHostedProduct[] = [
  {
    name: "gitlab",
    title: "GitLab",
    siteTitle: "GitLab Self-Managed",
    versionPath: "/api/v4/version",
    versionField: "version",
    userPath: "/api/v4/user",
    userField: "username",
    mcpPath: "/api/v4/mcp",
    openapiFrom: "15.4",
    tokenPages: [
      {
        title: "Create a fine-grained token",
        path: "/-/user_settings/personal_access_tokens/granular/new",
        tip: "On the User tab, open Duo and add MCP tool: Execute. Then, on Group and project, add read access to what the tools should see (projects, merge requests, pipelines)."
      },
      {
        title: "Create a classic token",
        path: "/-/user_settings/personal_access_tokens?name=UseMCPKit&scopes=api,mcp",
        tip: "Opens with api and mcp ticked; tick them by hand if GitLab clears them."
      }
    ]
  }
];
