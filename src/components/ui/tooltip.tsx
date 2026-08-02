import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

type TooltipProps = {
  content: string;
  /** Delay (ms) before showing on first hover. Defaults to 1500. */
  delayMs?: number;
  children: ReactNode;
};

const DEFAULT_DELAY_MS: number = 1500;

/**
 * Lightweight CSS tooltip with a hover delay. Avoids adding a @radix-ui
 * dependency. Uses pointer/focus events (mouse + keyboard) and ranks the
 * bubble above the child. Contrast is guaranteed in both themes by using the
 * inverted foreground/background tokens.
 */
export function Tooltip({ content, delayMs = DEFAULT_DELAY_MS, children }: TooltipProps): ReactElement {
  const [visible, setVisible] = useState<boolean>(false);
  const showTimer = useRef<number | null>(null);
  const hideTimer = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (showTimer.current !== null) window.clearTimeout(showTimer.current);
      if (hideTimer.current !== null) window.clearTimeout(hideTimer.current);
    };
  }, []);

  const cancelTimers = (): void => {
    if (showTimer.current !== null) {
      window.clearTimeout(showTimer.current);
      showTimer.current = null;
    }
    if (hideTimer.current !== null) {
      window.clearTimeout(hideTimer.current);
      hideTimer.current = null;
    }
  };

  const show = (): void => {
    hideTimer.current = null;
    showTimer.current = window.setTimeout(() => setVisible(true), delayMs);
  };

  const hide = (): void => {
    if (showTimer.current !== null) {
      window.clearTimeout(showTimer.current);
      showTimer.current = null;
    }
    hideTimer.current = window.setTimeout(() => setVisible(false), 120);
  };

  const toggle = (nowVisible: boolean): void => {
    cancelTimers();
    if (nowVisible) {
      show();
    } else {
      hide();
    }
  };

  return (
    <span
      className="relative inline-flex"
      onPointerEnter={() => toggle(true)}
      onPointerLeave={() => toggle(false)}
      onFocus={() => toggle(true)}
      onBlur={() => toggle(false)}
    >
      {children}
      {visible && (
        <span
          className="pointer-events-none absolute left-1/2 top-full z-50 mt-2 max-w-[calc(100vw-24px)] -translate-x-1/2 whitespace-normal break-words rounded-md bg-foreground px-2.5 py-1.5 text-center text-xs font-medium leading-snug text-background shadow-xl ring-1 ring-ring/30"
          role="tooltip"
        >
          {content}
          <span className="absolute left-1/2 -top-1 -translate-x-1/2 border-4 border-transparent border-b-foreground" aria-hidden="true" />
        </span>
      )}
    </span>
  );
}