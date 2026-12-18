export const selectServer = (name: string, site: string | null = null) => {
  const path = site ? [name, site] : [name];
  window.location.hash = path.map(encodeURIComponent).join("/");
};
