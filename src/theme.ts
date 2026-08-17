import { Theme } from "./api";

/** Applies a theme by writing CSS variables onto :root. */
export function applyTheme(theme: Theme) {
  const root = document.documentElement;
  for (const [key, value] of Object.entries(theme.colors)) {
    root.style.setProperty(`--${key}`, value);
  }
  root.style.setProperty("--font-family", theme.fontFamily);
  root.style.setProperty("--input-font-size", `${theme.inputFontSize}px`);
  root.style.setProperty("--title-font-size", `${theme.titleFontSize}px`);
  root.style.setProperty("--subtitle-font-size", `${theme.subtitleFontSize}px`);
  root.style.setProperty("--radius", `${theme.radius}px`);
  root.style.setProperty("--window-opacity", `${theme.opacity}`);
  root.style.setProperty("--blur", `${theme.blur}px`);
}
