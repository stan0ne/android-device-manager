import { useCallback, type ReactElement } from "react";
import { Check, Package, Smartphone } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/utils/cn";
import { prettyPackageName } from "@/utils/formatting";
import type { InstalledApp } from "@/types/apps";

type AppTableProps = {
  apps: InstalledApp[];
  selectedPackages: ReadonlySet<string>;
  onSelect: (packageName: string) => void;
  onSelectionChange: (selected: Set<string>) => void;
};

export function AppTable(props: AppTableProps): ReactElement {
  const allSelected: boolean = props.apps.length > 0 && props.apps.every((a) => props.selectedPackages.has(a.packageName));

  const toggleAll = useCallback(() => {
    if (allSelected) {
      props.onSelectionChange(new Set());
    } else {
      props.onSelectionChange(new Set(props.apps.map((a) => a.packageName)));
    }
  }, [allSelected, props.apps, props.onSelectionChange]);

  const toggleOne = useCallback(
    (packageName: string) => {
      const next = new Set(props.selectedPackages);
      if (next.has(packageName)) {
        next.delete(packageName);
      } else {
        next.add(packageName);
      }
      props.onSelectionChange(next);
    },
    [props.selectedPackages, props.onSelectionChange],
  );

  if (props.apps.length === 0) {
    return (
      <div className="flex min-h-40 flex-col items-center justify-center gap-2 text-sm text-muted-foreground">
        <Package className="h-8 w-8 text-muted-foreground/40" aria-hidden="true" />
        <p>No applications match the current filters.</p>
      </div>
    );
  }

  return (
    <div className="h-full overflow-hidden rounded-xl border border-border">
      <table className="w-full table-fixed border-collapse text-sm">
        <colgroup>
          <col className="w-[44px]" />
          <col className="w-auto" />
          <col className="w-[80px]" />
          <col className="w-[90px]" />
        </colgroup>
        <thead className="sticky top-0 z-10 bg-card">
          <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
            <th className="w-[44px] px-3 py-3">
              <button
                aria-label={allSelected ? "Deselect all" : "Select all"}
                className={cn(
                  "flex h-4 w-4 items-center justify-center rounded border transition-colors",
                  allSelected ? "bg-primary border-primary text-primary-foreground" : "border-border hover:bg-muted",
                )}
                onClick={toggleAll}
                type="button"
              >
                {allSelected && <Check className="h-3 w-3" aria-hidden="true" />}
              </button>
            </th>
            <th className="px-3 py-3 font-medium">Application</th>
            <th className="px-3 py-3 font-medium">Type</th>
            <th className="px-3 py-3 font-medium">Status</th>
          </tr>
        </thead>
        <tbody>
          {props.apps.map((app) => {
            const checked: boolean = props.selectedPackages.has(app.packageName);
            return (
              <tr
                className={cn(
                  "border-b border-border/40 transition-colors last:border-b-0 hover:bg-muted/50",
                  checked && "bg-primary/5",
                )}
                key={app.packageName}
              >
                <td className="w-[44px] px-3 py-2.5">
                  <button
                    aria-label={`Select ${app.appName !== app.packageName ? app.appName : prettyPackageName(app.packageName)}`}
                    className={cn(
                      "flex h-4 w-4 items-center justify-center rounded border transition-colors",
                      checked ? "bg-primary border-primary text-primary-foreground" : "border-border hover:bg-muted",
                    )}
                    onClick={(e) => {
                      e.stopPropagation();
                      toggleOne(app.packageName);
                    }}
                    type="button"
                  >
                    {checked && <Check className="h-3 w-3" aria-hidden="true" />}
                  </button>
                </td>
                <td
                  className="cursor-pointer px-3 py-2.5"
                  onClick={() => props.onSelect(app.packageName)}
                >
                  <div className="flex items-center gap-3">
                    <AppIcon app={app} />
                    <div className="min-w-0">
                      <p className="truncate font-medium">{app.appName !== app.packageName ? app.appName : prettyPackageName(app.packageName)}</p>
                      <p className="truncate text-xs text-muted-foreground">{app.packageName}</p>
                    </div>
                  </div>
                </td>
                <td className="px-3 py-2.5">
                  <Badge tone={app.appType === "system" ? "neutral" : "success"}>
                    {app.appType === "system" ? "System" : "User"}
                  </Badge>
                </td>
                <td className="px-3 py-2.5">
                  <Badge tone={app.enabled ? "success" : "warning"}>
                    {app.enabled ? "Enabled" : "Disabled"}
                  </Badge>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

function AppIcon(props: { app: InstalledApp }): ReactElement {
  if (props.app.icon !== null && props.app.icon.length > 0) {
    return (
      <img
        alt=""
        className="h-9 w-9 shrink-0 rounded-xl"
        src={`data:image/png;base64,${props.app.icon}`}
      />
    );
  }

  return (
    <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-emerald-100 to-emerald-50 text-emerald-600 dark:from-emerald-950 dark:to-emerald-900 dark:text-emerald-400">
      <Smartphone className="h-4 w-4" aria-hidden="true" />
    </div>
  );
}
