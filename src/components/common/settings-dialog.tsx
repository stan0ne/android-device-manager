import { useEffect, useState, type FormEvent, type ReactElement } from "react";
import { Settings2, TerminalSquare, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useAdbStore } from "@/stores/adb-store";
import { useUiStore } from "@/stores/ui-store";

export function SettingsDialog(): ReactElement | null {
  const open = useUiStore((state) => state.settingsOpen);
  const setOpen = useUiStore((state) => state.setSettingsOpen);
  const settings = useAdbStore((state) => state.settings);
  const isLoading = useAdbStore((state) => state.status === "loading");
  const setCustomPath = useAdbStore((state) => state.setCustomPath);
  const clearCustomPath = useAdbStore((state) => state.clearCustomPath);

  const [pathInput, setPathInput] = useState<string>("");
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  useEffect(() => {
    if (open) {
      setPathInput(settings?.customAdbPath ?? "");
      setStatusMessage(null);
    }
  }, [open, settings]);

  if (!open) {
    return null;
  }

  const hasCustomPath: boolean = (settings?.customAdbPath ?? "").length > 0;

  const submitPath = (event: FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    if (pathInput.trim().length === 0) return;

    void (async (): Promise<void> => {
      try {
        await setCustomPath(pathInput.trim());
        setStatusMessage(`Saved: ${pathInput.trim()}`);
      } catch {
        setStatusMessage("Could not save the ADB path.");
      }
    })();
  };

  const clearPath = (): void => {
    void (async (): Promise<void> => {
      try {
        await clearCustomPath();
        setPathInput("");
        setStatusMessage("Custom ADB path removed.");
      } catch {
        setStatusMessage("Could not remove the ADB path.");
      }
    })();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4" role="dialog" aria-modal="true">
      <div className="flex w-full max-w-md flex-col overflow-hidden rounded-xl border border-border bg-card shadow-2xl">
        <header className="flex items-start gap-4 border-b border-border bg-gradient-to-r from-primary/5 to-transparent p-5">
          <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary dark:bg-primary/20">
            <Settings2 className="h-6 w-6" aria-hidden="true" />
          </div>
          <div className="min-w-0 flex-1">
            <h2 className="text-base font-semibold">Settings</h2>
            <p className="mt-0.5 text-xs text-muted-foreground">ADB connection options</p>
          </div>
          <button
            aria-label="Close"
            className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground"
            onClick={() => setOpen(false)}
            type="button"
          >
            <X className="h-4 w-4" aria-hidden="true" />
          </button>
        </header>

        <div className="space-y-5 p-5">
          <section>
            <div className="flex items-center gap-2">
              <TerminalSquare className="h-4 w-4 text-muted-foreground" aria-hidden="true" />
              <h3 className="text-sm font-semibold">Custom ADB path</h3>
            </div>
            <p className="mt-1 text-sm leading-relaxed text-muted-foreground">
              When ADB is not found on your system, point to an{" "}
              <span className="font-medium text-foreground">adb executable</span> manually. For example,{" "}
              <span className="rounded bg-muted px-1 font-mono text-xs">
                C:\platform-tools\adb.exe
              </span>{" "}
              or{" "}
              <span className="rounded bg-muted px-1 font-mono text-xs">
                /usr/local/bin/android-platform-tools/adb
              </span>
              .
            </p>

            <form className="mt-3 space-y-2" onSubmit={submitPath}>
              <input
                aria-label="Custom ADB executable path"
                className="h-9 w-full rounded-lg border border-input bg-background px-3 font-mono text-sm outline-none transition-colors focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-ring"
                onChange={(event) => setPathInput(event.target.value)}
                placeholder="/path/to/adb"
                type="text"
                value={pathInput}
              />
              <div className="flex items-center gap-2">
                <Button
                  asChild={false}
                  className="flex-1"
                  disabled={isLoading || pathInput.trim().length === 0}
                  type="submit"
                  variant="outline"
                >
                  <span>Save path</span>
                </Button>
                {hasCustomPath && (
                  <Button asChild={false} disabled={isLoading} onClick={clearPath} type="button" variant="ghost">
                    <span>Reset to default</span>
                  </Button>
                )}
              </div>
            </form>

            {statusMessage !== null && (
              <p className="mt-3 rounded-lg bg-muted px-3 py-2 text-center text-sm text-foreground" role="status">
                {statusMessage}
              </p>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}