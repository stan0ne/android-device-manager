import type { ReactElement } from "react";

type ErrorViewProps = {
  title: string;
  message: string;
};

export function ErrorView(props: ErrorViewProps): ReactElement {
  return (
    <section className="rounded-md border border-destructive bg-card p-4 text-card-foreground">
      <h2 className="text-sm font-semibold text-destructive">{props.title}</h2>
      <p className="mt-2 text-sm text-muted-foreground">{props.message}</p>
    </section>
  );
}
