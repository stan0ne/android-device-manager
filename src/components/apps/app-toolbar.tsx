import type { ReactElement } from "react";
import { ArrowDown, ArrowUp, Package, RefreshCw, Search } from "lucide-react";
import { Button } from "@/components/ui/button";
import { cn } from "@/utils/cn";
import type { AppFilter, AppSort, AppSortField, AppType } from "@/types/apps";

type AppToolbarProps = {
  query: string;
  onQueryChange: (value: string) => void;
  filter: AppFilter;
  onFilterChange: (patch: Partial<AppFilter>) => void;
  sort: AppSort;
  onSortChange: (sort: AppSort) => void;
  onRefresh: () => void;
  loading: boolean;
};

const appTypeOptions: { label: string; value: AppType | null }[] = [
  { label: "All", value: null },
  { label: "System", value: "system" },
  { label: "User", value: "user" },
];

const enabledOptions: { label: string; value: boolean | null }[] = [
  { label: "All", value: null },
  { label: "Enabled", value: true },
  { label: "Disabled", value: false },
];

const sortOptions: { label: string; value: AppSortField }[] = [
  { label: "Name", value: "name" },
  { label: "Package", value: "package" },
  { label: "Install time", value: "install_time" },
];

export function AppToolbar(props: AppToolbarProps): ReactElement {
  return (
    <div className="flex flex-wrap items-center gap-3 border-b border-border pb-4">
      <div className="relative min-w-[240px] flex-1">
        <div className="pointer-events-none absolute left-3 top-1/2 flex h-5 w-5 -translate-y-1/2 items-center justify-center text-muted-foreground">
          <Search className="h-4 w-4" aria-hidden="true" />
        </div>
        <input
          aria-label="Search applications"
          className="h-9 w-full rounded-lg border border-input bg-background pl-10 pr-3 text-sm outline-none transition-colors focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-ring"
          onChange={(event) => props.onQueryChange(event.target.value)}
          placeholder="Search by name or package"
          type="text"
          value={props.query}
        />
      </div>

      <div className="flex items-center gap-0.5 rounded-lg border border-border bg-muted/30 p-0.5">
        {appTypeOptions.map((option) => (
          <ToolbarToggle
            key={`type-${option.label}`}
            active={props.filter.appType === option.value}
            label={option.label}
            onClick={() => props.onFilterChange({ appType: option.value })}
          />
        ))}
      </div>

      <div className="flex items-center gap-0.5 rounded-lg border border-border bg-muted/30 p-0.5">
        {enabledOptions.map((option) => (
          <ToolbarToggle
            key={`enabled-${option.label}`}
            active={props.filter.enabled === option.value}
            label={option.label}
            onClick={() => props.onFilterChange({ enabled: option.value })}
          />
        ))}
      </div>

      <select
        aria-label="Sort field"
        className="h-9 rounded-lg border border-input bg-background px-3 text-sm outline-none transition-colors focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-ring"
        onChange={(event) =>
          props.onSortChange({ ...props.sort, field: event.target.value as AppSortField })
        }
        value={props.sort.field}
      >
        {sortOptions.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>

      <Button
        asChild={false}
        aria-label={props.sort.ascending ? "Sort descending" : "Sort ascending"}
        onClick={() => props.onSortChange({ ...props.sort, ascending: !props.sort.ascending })}
        type="button"
        variant="outline"
        size="icon"
      >
        {props.sort.ascending ? (
          <ArrowUp className="h-4 w-4" aria-hidden="true" />
        ) : (
          <ArrowDown className="h-4 w-4" aria-hidden="true" />
        )}
      </Button>

      <Button
        asChild={false}
        aria-label="Refresh applications"
        disabled={props.loading}
        onClick={props.onRefresh}
        type="button"
        variant="outline"
        size="icon"
      >
        <RefreshCw className={cn("h-4 w-4", props.loading && "animate-spin")} aria-hidden="true" />
      </Button>

      <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-emerald-100 text-emerald-600 dark:bg-emerald-950 dark:text-emerald-400">
        <Package className="h-4 w-4" aria-hidden="true" />
      </div>
    </div>
  );
}

function ToolbarToggle(props: { active: boolean; label: string; onClick: () => void }): ReactElement {
  return (
    <button
      className={cn(
        "h-7 rounded-md px-2.5 text-xs font-medium transition-all",
        props.active
          ? "bg-primary text-primary-foreground shadow-sm"
          : "text-muted-foreground hover:text-foreground",
      )}
      onClick={props.onClick}
      type="button"
    >
      {props.label}
    </button>
  );
}
