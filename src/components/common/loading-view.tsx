import type { ReactElement } from "react";

type LoadingViewProps = {
  label: string;
};

export function LoadingView(props: LoadingViewProps): ReactElement {
  return (
    <div className="flex min-h-40 items-center justify-center text-sm text-muted-foreground">
      {props.label}
    </div>
  );
}
