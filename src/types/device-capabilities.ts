// Mirrors `crate::compat::capabilities::DeviceCapabilities` (serde camelCase).
//
// The single source of truth for what the connected Android device can do.
// The UI uses these flags to enable/disable or hint version-specific actions.
export type DeviceCapabilities = {
  apiLevel: number;
  androidRelease: string;
  rootAvailable: boolean;
  supportsShowLabel: boolean;
  supportsCacheOnlyClear: boolean;
  imeiReadable: boolean;
  storageRoots: string[];
};
