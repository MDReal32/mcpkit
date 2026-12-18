export const togglePath = (paths: ReadonlySet<string>, path: string) => {
  const toggled = new Set(paths);
  if (!toggled.delete(path)) {
    toggled.add(path);
  }
  return toggled;
};
