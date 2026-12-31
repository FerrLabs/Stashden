import type { Type } from '@angular/core';
import type { CanMatchFn, Routes } from '@angular/router';
import type { Locale } from './content/locale';

export type Pages = Record<'home' | 'install' | 'api' | 'notFound', Type<unknown>> & {
  docs: () => Promise<Type<unknown>>;
};

export function siteRoutes(components: Pages, docSlugs: readonly string[]): Routes {
  const isDocPage: CanMatchFn = (_route, segments) => docSlugs.includes(segments[1]?.path ?? '');

  const pages = (locale: Locale): Routes => [
    { path: '', component: components.home, data: { locale } },
    { path: 'install', component: components.install, data: { locale } },
    { path: 'api', component: components.api, data: { locale } },
    { path: 'docs', pathMatch: 'full', redirectTo: `docs/${docSlugs[0]}` },
    {
      path: 'docs/:slug',
      loadComponent: components.docs,
      canMatch: [isDocPage],
      data: { locale },
    },
    { path: '**', component: components.notFound, data: { locale } },
  ];

  return [{ path: 'fr', children: pages('fr') }, ...pages('en')];
}
