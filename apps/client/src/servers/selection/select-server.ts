export const selectServer = (name: string) => {
  window.location.hash = encodeURIComponent(name);
};
