import type { ReactElement, ReactNode } from "react";

type EmptyStateProps = {
  title: string;
  description: string;
  icon: ReactNode;
};

export function EmptyState(props: EmptyStateProps): ReactElement {
  return (
    <section className="flex min-h-[360px] flex-col items-center justify-center gap-4 rounded-md border border-dashed border-border bg-card p-8 text-center">
      <div className="flex h-12 w-12 items-center justify-center rounded-md bg-muted text-muted-foreground">
        {props.icon}
      </div>
      <div className="max-w-md">
        <h1 className="text-xl font-semibold">{props.title}</h1>
        <p className="mt-2 text-sm leading-6 text-muted-foreground">{props.description}</p>
      </div>
    </section>
  );
}
