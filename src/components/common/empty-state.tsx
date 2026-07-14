import type { ReactElement, ReactNode } from "react";

type EmptyStateProps = {
  title: string;
  description: string;
  icon: ReactNode;
};

export function EmptyState(props: EmptyStateProps): ReactElement {
  return (
    <section className="flex min-h-[360px] flex-col items-center justify-center gap-5 rounded-xl border border-dashed border-border bg-card p-8 text-center">
      <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-primary/10 text-primary dark:bg-primary/20">
        {props.icon}
      </div>
      <div className="max-w-md">
        <h1 className="text-xl font-semibold">{props.title}</h1>
        <p className="mt-2 text-sm leading-6 text-muted-foreground">{props.description}</p>
      </div>
    </section>
  );
}
