import { Component, useEffect, type ErrorInfo, type ReactElement, type ReactNode } from "react";

type ErrorBoundaryProps = {
  children: ReactNode;
};

type ErrorBoundaryState = {
  error: Error | null;
};

/**
 * Catches render-time errors so the app never shows a silent blank/white
 * screen. Rendering the message in the UI (instead of the default empty
 * output) makes runtime faults visible and debuggable.
 */
export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    // eslint-disable-next-line no-console
    console.error("App render error:", error, info.componentStack);
  }

  render(): ReactNode {
    if (this.state.error !== null) {
      return (
        <div
          style={{
            display: "flex",
            flexDirection: "column",
            alignItems: "flex-start",
            gap: 12,
            height: "100%",
            padding: 32,
            backgroundColor: "#7f1d1d",
            color: "#fecaca",
            fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace",
            fontSize: 13,
            whiteSpace: "pre-wrap",
            overflow: "auto",
          }}
        >
          <strong style={{ fontSize: 16, color: "#fecdd3" }}>App failed to render</strong>
          <div>{this.state.error.message}</div>
          <div style={{ opacity: 0.85 }}>{this.state.error.stack}</div>
        </div>
      );
    }

    return this.props.children;
  }
}