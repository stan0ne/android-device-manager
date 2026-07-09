import type { ReactElement, ReactNode } from "react";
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
      <div className="w-full max-w-md rounded-md border border-border bg-card p-5 text-card-foreground shadow-lg">
        <h2 className="text-base font-semibold">{props.title}</h2>
        <p className="mt-2 text-sm leading-6 text-muted-foreground">{props.description}</p>
        {props.children}
        <div className="mt-5 flex justify-end gap-2">
          <Button
            asChild={false}
            onClick={props.onCancel}
            type="button"
            variant="outline"
          >
            {props.cancelLabel ?? "Cancel"}
          </Button>
          <Button
            asChild={false}
            onClick={props.onConfirm}
            type="button"
            variant={props.destructive ? "default" : "default"}
            className={props.destructive ? "bg-destructive text-destructive-foreground hover:opacity-90" : undefined}
          >
            {props.confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}
