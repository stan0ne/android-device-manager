import type { ReactElement, ReactNode } from "react";
import { Sidebar } from "@/components/layout/sidebar";
import { TopToolbar } from "@/components/layout/top-toolbar";

type AppShellProps = {
  children: ReactNode;
};

export function AppShell(props: AppShellProps): ReactElement {
  return (
    <div className="flex h-screen bg-background text-foreground">
      <Sidebar />
      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        <TopToolbar />
        <main className="min-h-0 flex-1 overflow-hidden">{props.children}</main>
      </div>
    </div>
  );
}
