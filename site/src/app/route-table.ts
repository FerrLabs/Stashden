import type { Type } from '@angular/core';
import type { Routes } from '@angular/router';
import type { Locale } from './content/locale';

export type Pages = Record<'home' | 'install' | 'api' | 'notFound', Type<unknown>>;

export function siteRoutes(components: Pages): Routes {
  const pages = (locale: Locale): Routes => [
    { path: '', component: components.home, data: { locale } },
    { path: 'install', component: components.install, data: { locale } },
    { path: 'api', component: components.api, data: { locale } },
    { path: '**', component: components.notFound, data: { locale } },
  ];

  return [{ path: 'fr', children: pages('fr') }, ...pages('en')];
}
