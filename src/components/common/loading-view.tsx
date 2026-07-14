import type { ReactElement } from "react";
import { Loader2 } from "lucide-react";

type LoadingViewProps = {
  label: string;
};

export function LoadingView(props: LoadingViewProps): ReactElement {
  return (
    <div className="flex min-h-40 flex-col items-center justify-center gap-3">
      <Loader2 className="h-6 w-6 animate-spin text-primary" aria-hidden="true" />
      <p className="text-sm text-muted-foreground">{props.label}</p>
    </div>
  );
}
