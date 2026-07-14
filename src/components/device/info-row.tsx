import type { ReactElement } from "react";

type InfoRowProps = {
  label: string;
  value: string;
};

export function InfoRow(props: InfoRowProps): ReactElement {
  return (
    <div className="flex items-baseline justify-between gap-2 rounded-md bg-muted/50 px-3 py-1.5">
      <span className="shrink-0 text-xs font-medium text-muted-foreground">{props.label}</span>
      <span className="truncate text-right text-sm font-medium">{props.value}</span>
    </div>
  );
}
