/** The folder paths from the top level down to a section: `orgs/atlassian` gives `orgs` and `orgs/atlassian`. */
export const sectionPaths = (section: string) =>
  section.split("/").map((_, index, names) => names.slice(0, index + 1).join("/"));
