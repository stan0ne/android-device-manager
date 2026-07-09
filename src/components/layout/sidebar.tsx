import type { ReactElement } from "react";
import { AppWindow, Files, Gauge, Info, PackageSearch } from "lucide-react";
import { Button } from "@/components/ui/button";
import { navigationItems } from "@/routes/app-routes";
import { useUiStore } from "@/stores/ui-store";
import type { NavigationItem, PageId } from "@/types/navigation";
import { cn } from "@/utils/cn";

const iconByPageId: Record<PageId, ReactElement> = {
  dashboard: <Gauge className="h-4 w-4" aria-hidden="true" />,
  device: <Info className="h-4 w-4" aria-hidden="true" />,
  apps: <PackageSearch className="h-4 w-4" aria-hidden="true" />,
  files: <Files className="h-4 w-4" aria-hidden="true" />,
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
      <nav className="flex flex-1 flex-col gap-1 p-3" aria-label="Main navigation">
        {navigationItems.map((item: NavigationItem) => (
          <Button
            asChild={false}
            className={cn(
              "w-full justify-start",
              activePageId === item.id ? "bg-muted text-foreground" : "text-muted-foreground",
            )}
            key={item.id}
            onClick={() => setActivePageId(item.id)}
            type="button"
            variant="ghost"
          >
            {iconByPageId[item.id]}
            <span>{item.label}</span>
          </Button>
        ))}
      </nav>
    </aside>
  );
}
