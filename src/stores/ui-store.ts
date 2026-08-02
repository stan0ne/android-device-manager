import { create } from "zustand";
import type { PageId } from "@/types/navigation";

type Theme = "light" | "dark";

type UiState = {
  activePageId: PageId;
  theme: Theme;
  aboutOpen: boolean;
  settingsOpen: boolean;
  setActivePageId: (pageId: PageId) => void;
  toggleTheme: () => void;
  setAboutOpen: (open: boolean) => void;
  setSettingsOpen: (open: boolean) => void;
};

function applyTheme(theme: Theme): Theme {
  document.documentElement.classList.toggle("dark", theme === "dark");
  return theme;
}

export const useUiStore = create<UiState>((set) => ({
  activePageId: "dashboard",
  theme: applyTheme("dark"),
  aboutOpen: false,
  settingsOpen: false,
  setActivePageId: (pageId: PageId) => set({ activePageId: pageId }),
  toggleTheme: () =>
    set((state: UiState) => {
      const nextTheme: Theme = state.theme === "dark" ? "light" : "dark";

      return {
        theme: applyTheme(nextTheme),
      };
    }),
  setAboutOpen: (open: boolean) => set({ aboutOpen: open }),
  setSettingsOpen: (open: boolean) => set({ settingsOpen: open }),
}));
