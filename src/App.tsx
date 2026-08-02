import { useEffect, type ReactElement } from "react";
import { AppShell } from "@/components/layout/app-shell";
import { AboutDialog } from "@/components/common/about-dialog";
import { SettingsDialog } from "@/components/common/settings-dialog";
import { resolvePage } from "@/routes/app-routes";
import { useAdbStore } from "@/stores/adb-store";
import { useUiStore } from "@/stores/ui-store";
import type { PageId } from "@/types/navigation";

export default function App(): ReactElement {
  const activePageId: PageId = useUiStore((state) => state.activePageId);
  const loadAdb: () => Promise<void> = useAdbStore((state) => state.load);
  const pollAdb = useAdbStore((state) => state.poll);
  const page: ReactElement = resolvePage(activePageId);

  useEffect(() => {
    void loadAdb();
  }, [loadAdb]);

  useEffect(() => {
    const interval: ReturnType<typeof setInterval> = setInterval(() => {
      void pollAdb();
    }, 5000);

    return () => clearInterval(interval);
  }, [pollAdb]);

  return (
    <AppShell>
      {page}
      <AboutDialog />
      <SettingsDialog />
    </AppShell>
  );
}
