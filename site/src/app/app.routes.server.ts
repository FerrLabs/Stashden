import { RenderMode, type ServerRoute } from '@angular/ssr';
import { DOC_SLUGS } from './docs/sections';

const docPages = () => Promise.resolve(DOC_SLUGS.map((slug) => ({ slug })));

export const serverRoutes: ServerRoute[] = [
  { path: 'docs/:slug', renderMode: RenderMode.Prerender, getPrerenderParams: docPages },
  { path: 'fr/docs/:slug', renderMode: RenderMode.Prerender, getPrerenderParams: docPages },
  { path: '**', renderMode: RenderMode.Prerender },
];
