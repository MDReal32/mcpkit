import { THEME_KEY } from "./const";
import { setTheme } from "./set-theme";

export const followSystemTheme = () => {
  const system = matchMedia("(prefers-color-scheme: dark)");
  system.addEventListener("change", (event) => {
    if (localStorage.getItem(THEME_KEY) === null) {
      setTheme(event.matches ? "dark" : "light");
    }
  });
};
