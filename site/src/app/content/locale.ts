export const LOCALES = ['en', 'fr'] as const;

export type Locale = (typeof LOCALES)[number];

export const DEFAULT_LOCALE: Locale = 'en';

function pathOf(url: string): string {
  const end = url.search(/[?#]/);
  return end === -1 ? url : url.slice(0, end);
}

export function localeOf(url: string): Locale {
  const path = pathOf(url);
  return path === '/fr' || path.startsWith('/fr/') ? 'fr' : DEFAULT_LOCALE;
}

export function withoutLocale(url: string): string {
  const path = localeOf(url) === 'fr' ? pathOf(url).slice('/fr'.length) : pathOf(url);
  return path.startsWith('/') ? path : `/${path}`;
}

export function withLocale(locale: Locale, path: string): string {
  const normalised = path === '/' ? '' : path;
  return locale === DEFAULT_LOCALE ? normalised || '/' : `/fr${normalised}`;
}

export function translationsOf(url: string): { locale: Locale; url: string }[] {
  const path = withoutLocale(url);
  return LOCALES.map((locale) => ({ locale, url: withLocale(locale, path) }));
}

export function alternatesOf(url: string): { hreflang: Locale | 'x-default'; href: string }[] {
  const path = withoutLocale(url);
  return [
    ...translationsOf(url).map(({ locale, url: href }) => ({ hreflang: locale, href })),
    { hreflang: 'x-default', href: withLocale(DEFAULT_LOCALE, path) },
  ];
}

export function anchorOn(url: string, id: string): string {
  const hash = url.indexOf('#');
  return `${hash === -1 ? url : url.slice(0, hash)}#${id}`;
}
