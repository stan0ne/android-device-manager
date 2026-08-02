import { useEffect, useState, type FormEvent, type ReactElement } from "react";
import { Loader2, PlugZap, Usb, Wifi } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useAdbStore } from "@/stores/adb-store";
import type { AdbState } from "@/types/adb";

type ConnectDialogProps = {
  open: boolean;
  onClose: () => void;
  hasDevice: boolean;
};

type Flow = "connect" | "pair";

function errorMessage(error: unknown): string {
  if (typeof error === "object" && error !== null) {
    const message = (error as { message?: unknown }).message;
    if (typeof message === "string" && message.length > 0) {
      return message;
    }
  }
  if (typeof error === "string") {
    return error;
  }
  return "Unknown error.";
}

function hostWithoutPort(hostPort: string): string {
  const separatorIndex: number = hostPort.lastIndexOf(":");
  if (separatorIndex <= 0) {
    return hostPort;
  }
  return hostPort.slice(0, separatorIndex);
}

export function ConnectDialog(props: ConnectDialogProps): ReactElement | null {
  const connect = useAdbStore((state) => state.connect);
  const pair = useAdbStore((state) => state.pair);
  const refresh = useAdbStore((state) => state.refresh);
  const reconnect = useAdbStore((state) => state.reconnect);
  const isLoading = useAdbStore((state) => state.status === "loading");

  const [flow, setFlow] = useState<Flow>("connect");
  const [hostPort, setHostPort] = useState<string>("");
  const [pairingCode, setPairingCode] = useState<string>("");
  const [actionError, setActionError] = useState<string | null>(null);
  const [actionSuccess, setActionSuccess] = useState<string | null>(null);

  useEffect(() => {
    if (props.open) {
      const adbState = useAdbStore.getState().state;
      const status: string | undefined = adbState?.status;
      const deviceConnected: boolean =
        props.hasDevice || status === "connected" || status === "multiple_devices";

      setFlow(deviceConnected ? "connect" : "pair");
    }
  }, [props.open, props.hasDevice]);

  if (!props.open) {
    return null;
  }

  const clearMessages = (): void => {
    setActionError(null);
    setActionSuccess(null);
  };

  const submitConnect = (event: FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    clearMessages();
    if (hostPort.trim().length === 0) return;

    void connect(hostPort.trim())
      .then(() => {
        setActionSuccess(`Connected to ${hostPort.trim()}.`);
        props.onClose();
      })
      .catch((error: unknown) => {
        setActionError(`Could not connect: ${errorMessage(error)}`);
      });
  };

  const submitPair = (event: FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    clearMessages();
    if (hostPort.trim().length === 0 || pairingCode.trim().length === 0) return;

    void (async (): Promise<void> => {
      try {
        await pair(hostPort.trim(), pairingCode.trim());

        const adbState = useAdbStore.getState().state;
        const status: string | undefined = adbState?.status;

        if (status === "connected" || status === "multiple_devices") {
          setActionSuccess(`Paired and connected to ${hostPort.trim()}.`);
          props.onClose();
          return;
        }

        // The wireless device usually connects shortly after pairing. Wait a
        // moment for it to appear before falling back to the connect tab.
        for (let attempt: number = 0; attempt < 8; attempt += 1) {
          await delay(500);
          const refreshed: AdbState | null = await useAdbStore.getState().poll();

          if (refreshed === null) continue;

          const hydrated: string | undefined = useAdbStore.getState().state?.status;
          if (hydrated === "connected" || hydrated === "multiple_devices") {
            setActionSuccess(`Paired and connected to ${hostPort.trim()}.`);
            props.onClose();
            return;
          }
        }

        setHostPort(`${hostWithoutPort(hostPort.trim())}:`);
        setFlow("connect");
        setActionSuccess(
          `Paired with ${hostPort.trim()}. The device is paired but not yet connected — enter its connection port below to finish.`,
        );
      } catch (error: unknown) {
        setActionError(`Pairing failed: ${errorMessage(error)}`);
      }
    })();
  };

  const delay = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

  const doUsbActions = (): void => {
    clearMessages();
    if (props.hasDevice) {
      void reconnect();
    } else {
      void refresh();
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4" role="dialog" aria-modal="true">
      <div className="w-full max-w-md overflow-hidden rounded-xl border border-border bg-card shadow-2xl">
        <div className="flex items-center justify-between border-b border-border px-5 py-4">
          <h2 className="text-base font-semibold">Connect a device</h2>
          <Button asChild={false} aria-label="Close" onClick={props.onClose} size="icon" type="button" variant="ghost">
            <PlugZap className="h-4 w-4" aria-hidden="true" />
          </Button>
        </div>

        <div className="space-y-5 p-5">
          <section>
            <div className="flex items-center gap-2 text-sm font-medium">
              <Usb className="h-4 w-4 text-muted-foreground" aria-hidden="true" />
              <span>USB</span>
            </div>
            <p className="mt-1 text-sm text-muted-foreground">
              {props.hasDevice
                ? "A device is already detected over USB. Re-scan to refresh it."
                : "Plug the device in and enable ADB debugging. Press the button to re-scan."}
            </p>
            <Button asChild={false} className="mt-3" disabled={isLoading} onClick={doUsbActions} type="button" variant="outline">
              {isLoading ? <Loader2 className="h-4 w-4 animate-spin" aria-hidden="true" /> : <Usb className="h-4 w-4" aria-hidden="true" />}
              <span>{props.hasDevice ? "Re-scan USB device" : "Scan for USB device"}</span>
            </Button>
          </section>

          <div className="my-4 border-t border-border" />

          <section>
            <div className="flex items-center gap-2 text-sm font-medium">
              <Wifi className="h-4 w-4 text-muted-foreground" aria-hidden="true" />
              <span>Wireless (ADB over Wi-Fi)</span>
            </div>

            <div className="mt-3 flex gap-1 rounded-lg bg-muted/50 p-1" role="tablist" aria-label="Wireless method">
              <button
                type="button"
                role="tab"
                aria-selected={flow === "connect"}
                className={`flex-1 rounded-md px-3 py-1.5 text-sm font-medium transition-colors ${
                  flow === "connect" ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground"
                }`}
                onClick={() => {
                  setFlow("connect");
                  clearMessages();
                }}
              >
                Connect
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={flow === "pair"}
                className={`flex-1 rounded-md px-3 py-1.5 text-sm font-medium transition-colors ${
                  flow === "pair" ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground"
                }`}
                onClick={() => {
                  setFlow("pair");
                  clearMessages();
                }}
              >
                Pair
              </button>
            </div>

            {flow === "connect" ? (
              <form className="mt-3 space-y-3" onSubmit={submitConnect}>
                <p className="text-xs text-muted-foreground">
                  Enter the connection address shown under <span className="font-medium">Wireless debugging</span> on your phone (this may differ from the pairing address).
                </p>
                <div>
                  <label htmlFor="connect-host" className="mb-1 block text-sm text-muted-foreground">
                    Device connection address (IP:port)
                  </label>
                  <input
                    id="connect-host"
                    className="h-9 w-full rounded-lg border border-input bg-background px-3 text-sm outline-none transition-colors focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-ring"
                    onChange={(event) => setHostPort(event.target.value)}
                    placeholder="192.168.1.10:5555"
                    type="text"
                    value={hostPort}
                  />
                </div>
                <Button asChild={false} className="w-full" disabled={isLoading || hostPort.trim().length === 0} type="submit">
                  {isLoading ? <Loader2 className="h-4 w-4 animate-spin" aria-hidden="true" /> : <Wifi className="h-4 w-4" aria-hidden="true" />}
                  <span>Connect</span>
                </Button>
              </form>
            ) : (
              <form className="mt-3 space-y-3" onSubmit={submitPair}>
                <div>
                  <label htmlFor="pair-host" className="mb-1 block text-sm text-muted-foreground">
                    Pairing address (IP:port)
                  </label>
                  <input
                    id="pair-host"
                    className="h-9 w-full rounded-lg border border-input bg-background px-3 text-sm outline-none transition-colors focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-ring"
                    onChange={(event) => setHostPort(event.target.value)}
                    placeholder="192.168.1.10:37000"
                    type="text"
                    value={hostPort}
                  />
                </div>
                <div>
                  <label htmlFor="pair-code" className="mb-1 block text-sm text-muted-foreground">
                    6-digit pairing code
                  </label>
                  <input
                    id="pair-code"
                    className="h-9 w-full rounded-lg border border-input bg-background px-3 text-sm outline-none transition-colors focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-ring"
                    onChange={(event) => setPairingCode(event.target.value)}
                    placeholder="123456"
                    type="text"
                    value={pairingCode}
                  />
                </div>
                <Button asChild={false} className="w-full" disabled={isLoading || hostPort.trim().length === 0 || pairingCode.trim().length === 0} type="submit">
                  {isLoading ? <Loader2 className="h-4 w-4 animate-spin" aria-hidden="true" /> : <Wifi className="h-4 w-4" aria-hidden="true" />}
                  <span>Pair</span>
                </Button>
              </form>
            )}

            {actionError !== null && (
              <p className="mt-3 rounded-lg bg-destructive/10 px-3 py-2 text-sm text-destructive" role="alert">
                {actionError}
              </p>
            )}

            {actionSuccess !== null && (
              <p className="mt-3 rounded-lg bg-emerald-500/10 px-3 py-2 text-sm text-emerald-600" role="status">
                {actionSuccess}
              </p>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}