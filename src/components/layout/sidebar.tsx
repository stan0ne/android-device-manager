import type { ReactElement, ReactNode } from "react";
import { AppWindow, Files, Gauge, Info, PackageSearch } from "lucide-react";
import { navigationItems } from "@/routes/app-routes";
import { useUiStore } from "@/stores/ui-store";
import type { NavigationItem, PageId } from "@/types/navigation";
import { cn } from "@/utils/cn";

const iconByPageId: Record<PageId, ReactNode> = {
  dashboard: <Gauge className="h-5 w-5" aria-hidden="true" />,
  device: <Info className="h-5 w-5" aria-hidden="true" />,
  apps: <PackageSearch className="h-5 w-5" aria-hidden="true" />,
  files: <Files className="h-5 w-5" aria-hidden="true" />,
};

const pageColors: Record<PageId, string> = {
  dashboard: "bg-sky-100 text-sky-600 dark:bg-sky-950 dark:text-sky-400",
  device: "bg-violet-100 text-violet-600 dark:bg-violet-950 dark:text-violet-400",
  apps: "bg-emerald-100 text-emerald-600 dark:bg-emerald-950 dark:text-emerald-400",
  files: "bg-amber-100 text-amber-600 dark:bg-amber-950 dark:text-amber-400",
};

export function Sidebar(): ReactElement {
  const activePageId: string = useUiStore((state) => state.activePageId);
  const setActivePageId: (pageId: PageId) => void = useUiStore((state) => state.setActivePageId);

  return (
    <aside className="flex w-64 shrink-0 flex-col border-r border-border bg-card">
      <div className="flex h-14 items-center gap-3 border-b border-border px-4">
        <div className="flex h-8 w-8 items-center justify-center rounded-md bg-primary text-primary-foreground">
          <AppWindow className="h-4 w-4" aria-hidden="true" />
        </div>
        <div className="min-w-0">
          <p className="truncate text-sm font-semibold">Android Manager</p>
          <p className="truncate text-xs text-muted-foreground">Professional</p>
        </div>
      </div>
      <nav className="flex flex-1 flex-col gap-0.5 p-3" aria-label="Main navigation">
        {navigationItems.map((item: NavigationItem) => {
          const isActive: boolean = activePageId === item.id;
          return (
            <button
              className={cn(
                "flex w-full items-center gap-3 rounded-md px-3 py-2.5 text-left text-sm font-medium transition-colors",
                isActive
                  ? "bg-muted text-foreground"
                  : "text-muted-foreground hover:bg-muted/50 hover:text-foreground",
              )}
              key={item.id}
              onClick={() => setActivePageId(item.id)}
              type="button"
            >
              <span
                className={cn(
                  "flex h-8 w-8 items-center justify-center rounded-lg transition-colors",
                  isActive ? pageColors[item.id] : "bg-muted text-muted-foreground",
                )}
              >
                {iconByPageId[item.id]}
              </span>
              <span>{item.label}</span>
            </button>
          );
        })}
      </nav>
    </aside>
  );
}
