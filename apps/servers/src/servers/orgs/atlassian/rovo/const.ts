import type { SelfHostedProduct } from "@usemcpkit/bindings";

/** Jira and Confluence Data Center: the version from the application links manifest, which needs no sign-in. */
export const DATA_CENTER_PRODUCTS: SelfHostedProduct[] = [
  {
    name: "jira",
    title: "Jira",
    versionPath: "/rest/applinks/1.0/manifest",
    versionField: "version",
    userPath: "/rest/api/2/myself",
    userField: "name",
    openapiFrom: "10.0",
    localProgram: "mcp-atlassian",
    tokenPage: "/secure/ViewProfile.jspa?selectedTab=com.atlassian.pats.pats-plugin:jira-user-personal-access-tokens"
  },
  {
    name: "confluence",
    title: "Confluence",
    versionPath: "/rest/applinks/1.0/manifest",
    versionField: "version",
    userPath: "/rest/api/user/current",
    userField: "username",
    openapiFrom: "9.0",
    localProgram: "mcp-atlassian",
    tokenPage: "/plugins/personalaccesstokens/usertokens.action"
  }
];
