import { create } from "zustand";
import type { PageId } from "@/types/navigation";

type Theme = "light" | "dark";

type UiState = {
  activePageId: PageId;
  theme: Theme;
  setActivePageId: (pageId: PageId) => void;
  toggleTheme: () => void;
};

function applyTheme(theme: Theme): Theme {
  document.documentElement.classList.toggle("dark", theme === "dark");
  return theme;
}

export const useUiStore = create<UiState>((set) => ({
  activePageId: "dashboard",
  theme: applyTheme("dark"),
  setActivePageId: (pageId: PageId) => set({ activePageId: pageId }),
  toggleTheme: () =>
    set((state: UiState) => {
      const nextTheme: Theme = state.theme === "dark" ? "light" : "dark";

      return {
        theme: applyTheme(nextTheme),
      };
    }),
}));
