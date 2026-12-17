export type Theme = "light" | "dark";

export const THEME_KEY = "usemcpkit-theme";

export const currentTheme = (): Theme => (document.documentElement.dataset.theme === "dark" ? "dark" : "light");

export const setTheme = (theme: Theme) => {
  document.documentElement.dataset.theme = theme;
};

export const chooseTheme = (theme: Theme) => {
  setTheme(theme);
  localStorage.setItem(THEME_KEY, theme);
};
