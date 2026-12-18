import type { LocalProgram, SelfHostedProduct } from "@usemcpkit/bindings";

/** The package that serves Jira and Confluence Data Center over stdio: https://github.com/sooperset/mcp-atlassian */
const MCP_ATLASSIAN: Pick<LocalProgram, "package" | "version" | "executable"> = {
  package: "mcp-atlassian",
  version: "0.24.10",
  executable: "mcp-atlassian"
};

/** Jira and Confluence Data Center: the version from the application links manifest, which needs no sign-in. */
export const DATA_CENTER_PRODUCTS: SelfHostedProduct[] = [
  {
    name: "jira",
    title: "Jira",
    siteTitle: "Jira Data Center",
    versionPath: "/rest/applinks/1.0/manifest",
    versionField: "version",
    userPath: "/rest/api/2/myself",
    userField: "name",
    openapiFrom: "10.0",
    localProgram: {
      ...MCP_ATLASSIAN,
      urlVariable: "JIRA_URL",
      tokenVariable: "JIRA_PERSONAL_TOKEN"
    },
    tokenPages: [{ title: "Create a personal access token", path: "/secure/ViewProfile.jspa?selectedTab=com.atlassian.pats.pats-plugin:jira-user-personal-access-tokens" }]
  },
  {
    name: "confluence",
    title: "Confluence",
    siteTitle: "Confluence Data Center",
    versionPath: "/rest/applinks/1.0/manifest",
    versionField: "version",
    userPath: "/rest/api/user/current",
    userField: "username",
    openapiFrom: "9.0",
    localProgram: {
      ...MCP_ATLASSIAN,
      urlVariable: "CONFLUENCE_URL",
      tokenVariable: "CONFLUENCE_PERSONAL_TOKEN"
    },
    tokenPages: [{ title: "Create a personal access token", path: "/plugins/personalaccesstokens/usertokens.action" }]
  }
];
