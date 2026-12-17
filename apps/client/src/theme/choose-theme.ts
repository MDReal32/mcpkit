import { THEME_KEY } from "./const";
import { setTheme } from "./set-theme";
import type { Theme } from "./theme";

export const chooseTheme = (theme: Theme) => {
  setTheme(theme);
  localStorage.setItem(THEME_KEY, theme);
};
