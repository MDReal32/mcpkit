import type { Theme } from "./theme";

export const setTheme = (theme: Theme) => {
  document.documentElement.dataset.theme = theme;
};
