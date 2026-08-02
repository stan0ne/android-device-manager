import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import { ErrorBoundary } from "@/components/common/error-boundary";
import "./styles.css";

function installGlobalHandlers(): void {
  const renderError = (event: ErrorEvent | PromiseRejectionEvent): void => {
    const error: Error =
      event instanceof PromiseRejectionEvent
        ? event.reason instanceof Error
          ? event.reason
          : new Error(String(event.reason))
        : event.error instanceof Error
          ? event.error
          : new Error(event.message);

    const body: HTMLElement | null = document.getElementById("root");
    if (body !== null) {
      body.style.background = "#7f1d1d";
      body.innerHTML = "";
      const pre = document.createElement("pre");
      pre.textContent = `[uncaught error] ${error.message}\n${error.stack ?? "(no stack)"}`;
      pre.style.color = "#fecaca";
      pre.style.padding = "16px";
      pre.style.fontFamily = "Menlo, monospace";
      pre.style.fontSize = "12px";
      pre.style.whiteSpace = "pre-wrap";
      body.appendChild(pre);
    }
  };

  window.addEventListener("error", renderError);
  window.addEventListener("unhandledrejection", renderError);
}

const rootElement: HTMLElement | null = document.getElementById("root");

if (rootElement === null) {
  throw new Error("Root element was not found.");
}

installGlobalHandlers();

createRoot(rootElement).render(
  <StrictMode>
    <ErrorBoundary>
      <App />
    </ErrorBoundary>
  </StrictMode>,
);