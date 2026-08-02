import { useState, useEffect, useMemo, useRef, useCallback, type ReactElement } from "react";
import { PackageSearch } from "lucide-react";
import { AppProgressBar } from "@/components/apps/app-progress-bar";
import { AppTable } from "@/components/apps/app-table";
import { AppToolbar } from "@/components/apps/app-toolbar";
import { BatchActionBar } from "@/components/apps/batch-action-bar";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorView } from "@/components/common/error-view";
import { LoadingView } from "@/components/common/loading-view";
import { QueueIndicator } from "@/components/apps/queue-indicator";
import { useAppsStore } from "@/stores/apps-store";
import { useActionQueueStore } from "@/stores/action-queue-store";
import { useAdbStore } from "@/stores/adb-store";
import { onAppNotify, onAppProgress, onAppLabels } from "@/services/tauri-commands";
import { AppDialog } from "@/components/apps/app-dialog";
import { prettyPackageName } from "@/utils/formatting";
import type { AppAction, AppSort, InstalledApp } from "@/types/apps";

const SIDEBAR_WIDTH: number = 256; // matches w-64 in sidebar.tsx

export function AppManagerPage(): ReactElement {
  const status = useAppsStore((state) => state.status);
  const apps = useAppsStore((state) => state.apps);
  const filter = useAppsStore((state) => state.filter);
  const sort = useAppsStore((state) => state.sort);
  const progress = useAppsStore((state) => state.progress);
  const error = useAppsStore((state) => state.error);
  const load = useAppsStore((state) => state.load);
  const setFilter = useAppsStore((state) => state.setFilter);
  const setSort = useAppsStore((state) => state.setSort);
  const [dialogApp, setDialogApp] = useState<InstalledApp | null>(null);
  const [selectedPackages, setSelectedPackages] = useState<Set<string>>(new Set());
  const sortFieldRef = useRef(sort.field);
  const enqueue = useActionQueueStore((state) => state.enqueue);

  const handleBatchAction = useCallback(
    (action: AppAction): void => {
      if (selectedPackages.size === 0) return;

      const apps = useAppsStore.getState().apps;
      for (const pkg of selectedPackages) {
        const app = apps.find((a) => a.packageName === pkg);
        enqueue(action, pkg, app?.appName ?? pkg);
      }
      setSelectedPackages(new Set());
    },
    [selectedPackages, enqueue],
  );

  const handleSortChange = (next: AppSort): void => {
    const fieldChanged: boolean = next.field !== sortFieldRef.current;
    sortFieldRef.current = next.field;
    setSort({
      ...next,
      ascending: fieldChanged && next.field === "install_time" ? false : next.ascending,
    });
  };

  const adbState = useAdbStore((state) => state.state);
  const connected: boolean = adbState?.status === "connected";

  const prevConnected = useRef<boolean>(connected);

  useEffect(() => {
    if (prevConnected.current !== connected) {
      prevConnected.current = connected;
      void load();
    }
  }, [connected, load]);

  useEffect(() => {
    if (status === "idle") {
      setFilter({ appType: null, enabled: null, query: "" });
      void (async () => {
        try {
          await useAdbStore.getState().refresh();
        } catch {
          /* ADB state updated to reflect disconnection */
        }
        void load();
      })();
    }
  }, [load, setFilter, status]);

  useEffect(() => {
    let active = true;
    let unsubscribers: Array<() => void> = [];

    void (async () => {
      const unlistenProgress = await onAppProgress((event) => useAppsStore.getState().setProgress(event));
      const unlistenNotify = await onAppNotify((event) => useAppsStore.getState().pushNotification(event));
      const unlistenLabels = await onAppLabels((event) => useAppsStore.getState().applyLabel(event));

      if (active) {
        unsubscribers = [unlistenProgress, unlistenNotify, unlistenLabels];
      } else {
        unlistenProgress();
        unlistenNotify();
        unlistenLabels();
      }
    })();

    return () => {
      active = false;
      unsubscribers.forEach((unsubscribe) => unsubscribe());
    };
  }, []);

  const visibleApps = useMemo(() => {
    const query: string = filter.query.trim().toLowerCase();

    const filtered = apps.filter((app) => {
      if (filter.appType !== null && app.appType !== filter.appType) {
        return false;
      }
      if (filter.enabled !== null && app.enabled !== filter.enabled) {
        return false;
      }
      if (query.length > 0) {
        const haystack: string = `${app.appName} ${app.packageName}`.toLowerCase();
        if (!haystack.includes(query)) {
          return false;
        }
      }
      return true;
    });

    const direction: number = sort.ascending ? 1 : -1;

    function displayName(app: InstalledApp): string {
      return app.appName !== app.packageName ? app.appName : prettyPackageName(app.packageName);
    }

    return [...filtered].sort((a, b) => {
      let comparison: number;

      if (sort.field === "name") {
        comparison = displayName(a).toLowerCase().localeCompare(displayName(b).toLowerCase());
      } else if (sort.field === "package") {
        comparison = a.packageName.localeCompare(b.packageName);
      } else {
        comparison = (a.installedAt ?? 0) - (b.installedAt ?? 0);
        if (comparison === 0) {
          comparison = a.packageName.localeCompare(b.packageName);
        }
      }

      return comparison * direction;
    });
  }, [apps, filter, sort]);

  if (status === "loading" || status === "idle") {
    return <LoadingView label="Loading installed applications..." />;
  }

  if (status === "error") {
    if (!connected) {
      return (
        <EmptyState
          description="Connect an Android device over ADB to browse and manage its installed applications."
          icon={<PackageSearch className="h-6 w-6" aria-hidden="true" />}
          title="No Android device connected"
        />
      );
    }

    return <ErrorView message={error?.message ?? "Applications could not be loaded."} title="Application list unavailable" />;
  }

  if (!connected) {
    return (
      <EmptyState
        description="Connect an Android device over ADB to browse and manage its installed applications."
        icon={<PackageSearch className="h-6 w-6" aria-hidden="true" />}
        title="No Android device connected"
      />
    );
  }

  return (
    <div className="h-full overflow-auto p-6 pb-16">
      <div className="flex flex-col gap-4">
        <AppToolbar
          filter={filter}
          loading={progress !== null && !progress.done}
          onFilterChange={setFilter}
          onQueryChange={(value) => setFilter({ query: value })}
          onRefresh={() => void load()}
          onSortChange={handleSortChange}
          query={filter.query}
          sort={sort}
        />
        <AppProgressBar progress={progress} />
        <div className="flex items-center justify-end px-1">
          <QueueIndicator />
        </div>
        <AppTable
          apps={visibleApps}
          selectedPackages={selectedPackages}
          onSelect={(packageName) => {
            const app = apps.find((a) => a.packageName === packageName) ?? null;
            setDialogApp(app);
          }}
          onSelectionChange={setSelectedPackages}
        />
      </div>
      {selectedPackages.size > 0 && (
        <div
          className="fixed bottom-0 z-30 border-t border-border bg-card shadow-[0_-4px_12px_rgba(0,0,0,0.08)]"
          style={{ left: SIDEBAR_WIDTH, right: 0 }}
        >
          <BatchActionBar
            count={selectedPackages.size}
            onBatchAction={handleBatchAction}
            onClear={() => setSelectedPackages(new Set())}
          />
        </div>
      )}
      <AppDialog
        app={dialogApp}
        onClose={() => setDialogApp(null)}
      />
    </div>
  );
}
