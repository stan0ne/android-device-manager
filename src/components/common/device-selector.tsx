import { useState, type ReactElement } from "react";
import { Check, ChevronsUpDown, Smartphone } from "lucide-react";
import { useAdbStore } from "@/stores/adb-store";
import { Button } from "@/components/ui/button";
import { cn } from "@/utils/cn";
import type { AdbConnectionStatus, AdbDevice, AdbDeviceState, AdbState } from "@/types/adb";

const stateLabel: Record<AdbDeviceState, string> = {
  connected: "Connected",
  unauthorized: "Unauthorized",
  offline: "Offline",
  recovery: "Recovery",
  sideload: "Sideload",
  bootloader: "Bootloader",
  unknown: "Unknown",
};

/**
 * Subscription helpers. Reading `state.state` (a stable reference) instead of
 * calling `.map()` / `?? []` inside a selector avoids the zustand
 * `useSyncExternalStore` "getSnapshot should be cached" infinite loop.
 */
function plainDevices(state: AdbState | null | undefined): AdbDevice[] {
  return state?.devices ?? [];
}

function plainStatus(state: AdbState | null | undefined): AdbConnectionStatus | null {
  return state?.status ?? null;
}

export function DeviceSelector(): ReactElement | null {
  const adbState = useAdbStore((state) => state.state);
  const isLoading = useAdbStore((state) => state.status === "loading");
  const selectDevice = useAdbStore((state) => state.selectDevice);
  const [open, setOpen] = useState<boolean>(false);

  const status = plainStatus(adbState);
  const devices = plainDevices(adbState);
  const selectedSerial = adbState?.selectedDevice?.serialNumber ?? null;

  if (status !== "connected" && status !== "multiple_devices") {
    return null;
  }

  return (
    <div className="relative">
      <Button
        asChild={false}
        aria-haspopup="listbox"
        aria-expanded={open}
        disabled={isLoading}
        onClick={() => setOpen((current) => !current)}
        type="button"
        variant="outline"
      >
        <Smartphone className="h-5 w-5" aria-hidden="true" />
        <span className="max-w-[160px] truncate">{selectedSerial ?? "Select device"}</span>
        <ChevronsUpDown className="h-5 w-5 text-muted-foreground" aria-hidden="true" />
      </Button>

      {open && (
        <>
          <div className="fixed inset-0 z-40" onClick={() => setOpen(false)} aria-hidden="true" />
          <ul
            className="absolute right-0 z-50 mt-1 max-h-72 w-64 overflow-auto rounded-lg border border-border bg-popover text-popover-foreground shadow-lg"
            role="listbox"
            aria-label="Active Android device"
          >
            {devices.map((device: AdbDevice) => {
              const active: boolean = device.serialNumber === selectedSerial;
              return (
                <li key={device.serialNumber}>
                  <button
                    type="button"
                    role="option"
                    aria-selected={active}
                    disabled={device.state !== "connected"}
                    onClick={() => {
                      setOpen(false);
                      if (!active) {
                        void selectDevice(device.serialNumber);
                      }
                    }}
                    className={cn(
                      "flex w-full items-center gap-2 px-3 py-2 text-left text-sm",
                      active && "bg-muted",
                      device.state !== "connected" && "cursor-not-allowed opacity-60",
                      !active && device.state === "connected" && "hover:bg-muted/60",
                    )}
                  >
                    <span className="min-w-0 flex-1 truncate">{device.serialNumber}</span>
                    <span className="shrink-0 text-xs text-muted-foreground">{stateLabel[device.state]}</span>
                    {active && <Check className="h-4 w-4 shrink-0 text-primary" aria-hidden="true" />}
                  </button>
                </li>
              );
            })}
          </ul>
        </>
      )}
    </div>
  );
}