import { initTelemetry as startTelemetry } from '@ferrlabs/telemetry';
import { CAPABILITY_PATHS } from './telemetry-paths';

export { TelemetryErrorHandler } from '@ferrlabs/telemetry/angular';

export function initTelemetry(): void {
  startTelemetry({ appName: 'stashden-web', collectorUrl: STASHDEN_TELEMETRY_URL, enabled: STASHDEN_TELEMETRY_URL.length > 0, capabilityPaths: CAPABILITY_PATHS });
}
