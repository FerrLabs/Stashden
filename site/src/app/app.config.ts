import {
  type ApplicationConfig,
  ErrorHandler,
  inject,
  provideZonelessChangeDetection,
} from '@angular/core';
import { provideClientHydration } from '@angular/platform-browser';
import { provideRouter, Router, withInMemoryScrolling } from '@angular/router';
import { SITE_LOCALE_NAVIGATE, type SiteLocaleNavigate } from '@ferrlabs/ui-ng';
import { routes } from './app.routes';
import { TelemetryErrorHandler } from './telemetry';

function navigateWithRouter(): SiteLocaleNavigate {
  const router = inject(Router);
  return (url) => router.navigateByUrl(url);
}

export const appConfig: ApplicationConfig = {
  providers: [
    { provide: ErrorHandler, useClass: TelemetryErrorHandler },
    provideZonelessChangeDetection(),
    provideRouter(routes, withInMemoryScrolling({ anchorScrolling: 'enabled', scrollPositionRestoration: 'top' })),
    provideClientHydration(),
    { provide: SITE_LOCALE_NAVIGATE, useFactory: navigateWithRouter },
  ],
};
