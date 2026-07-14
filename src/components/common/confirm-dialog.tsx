import type { ReactElement, ReactNode } from "react";
import { AlertTriangle } from "lucide-react";
import { Button } from "@/components/ui/button";

type ConfirmDialogProps = {
  open: boolean;
  title: string;
  description: string;
  confirmLabel: string;
  cancelLabel?: string;
  destructive?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
  children?: ReactNode;
};

export function ConfirmDialog(props: ConfirmDialogProps): ReactElement | null {
  if (!props.open) {
    return null;
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4" role="dialog" aria-modal="true">
      <div className="w-full max-w-md overflow-hidden rounded-xl border border-border bg-card shadow-2xl">
        <div className="flex items-start gap-4 p-5">
          {props.destructive && (
            <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-destructive/10 text-destructive">
              <AlertTriangle className="h-5 w-5" aria-hidden="true" />
            </div>
          )}
          <div className="min-w-0">
            <h2 className="text-base font-semibold">{props.title}</h2>
            <p className="mt-1.5 text-sm leading-6 text-muted-foreground">{props.description}</p>
            {props.children}
          </div>
        </div>
        <div className="flex justify-end gap-2 border-t border-border bg-muted/30 px-5 py-3">
          <Button asChild={false} onClick={props.onCancel} type="button" variant="outline">
            {props.cancelLabel ?? "Cancel"}
          </Button>
          <Button
            asChild={false}
            onClick={props.onConfirm}
            type="button"
            className={props.destructive ? "bg-destructive text-destructive-foreground hover:opacity-90" : undefined}
          >
            {props.confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}
