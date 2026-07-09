export function formatBytes(value: number | null): string {
  if (value === null) {
    return "Unavailable";
  }

  const units: string[] = ["B", "KB", "MB", "GB", "TB"];
  let unitIndex: number = 0;
  let normalizedValue: number = value;

  while (normalizedValue >= 1024 && unitIndex < units.length - 1) {
    normalizedValue = normalizedValue / 1024;
    unitIndex += 1;
  }

  return `${normalizedValue.toFixed(unitIndex === 0 ? 0 : 1)} ${units[unitIndex]}`;
}

export function formatPercentage(available: number, total: number): string {
  if (total <= 0) {
    return "0%";
  }

  return `${Math.round((available / total) * 100)}%`;
}

const GENERIC_SEGMENTS = new Set([
  "com", "org", "net", "io", "co", "me",
  "android", "google", "app", "apps",
  "service", "services", "provider", "providers",
]);

export function prettyPackageName(packageName: string): string {
  const segments: string[] = packageName.split(".");
  const meaningful: string[] = segments.filter((s) => !GENERIC_SEGMENTS.has(s));

  if (meaningful.length === 0) {
    return packageName;
  }

  // take the last 1-2 meaningful segments, rightmost first
  const parts: string[] = meaningful.slice(-2).map((s) =>
    s.charAt(0).toUpperCase() + s.slice(1),
  );

  return parts.join(" ");
}
