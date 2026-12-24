import { useEffect } from "react";
import type { Theme } from "@/ipc/api";

/** Applies the theme setting to <html> (class `dark` or `light`), following the OS for `system`. */
export function useTheme(theme: Theme | undefined) {
  useEffect(() => {
    const media = window.matchMedia?.("(prefers-color-scheme: light)");
    const apply = () => {
      const light = theme === "light" || (theme === "system" && !!media?.matches);
      document.documentElement.classList.toggle("light", light);
      document.documentElement.classList.toggle("dark", !light);
    };
    apply();
    if (theme !== "system" || !media) return;
    media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, [theme]);
}
