import type { ReactElement } from "react";
import { AlertTriangle } from "lucide-react";

type ErrorViewProps = {
  title: string;
  message: string;
};

export function ErrorView(props: ErrorViewProps): ReactElement {
  return (
    <section className="flex items-start gap-4 rounded-lg border border-destructive/50 bg-card p-5">
      <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-destructive/10 text-destructive">
        <AlertTriangle className="h-5 w-5" aria-hidden="true" />
      </div>
      <div>
        <h2 className="text-sm font-semibold text-destructive">{props.title}</h2>
        <p className="mt-1.5 text-sm text-muted-foreground">{props.message}</p>
      </div>
    </section>
  );
}
