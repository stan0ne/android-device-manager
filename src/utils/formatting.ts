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
