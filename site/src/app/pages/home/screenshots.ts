import type { Locale } from '../../content/locale';

export const SCREENSHOTS = ['browser', 'browser-phone', 'preview', 'share', 'versions', 'accounts'] as const;

export type ScreenshotName = (typeof SCREENSHOTS)[number];

export type Screenshot = {
  light: string;
  dark: string;
  width: number;
  height: number;
};

type Size = readonly [width: number, height: number];

const SIZES: Record<Locale, Record<ScreenshotName, Size>> = {
  en: {
    browser: [1200, 720],
    'browser-phone': [390, 628],
    preview: [623, 455],
    share: [478, 490],
    versions: [510, 542],
    accounts: [390, 771],
  },
  fr: {
    browser: [1200, 720],
    'browser-phone': [390, 620],
    preview: [623, 455],
    share: [478, 490],
    versions: [510, 562],
    accounts: [390, 790],
  },
};

export function screenshot(locale: Locale, name: ScreenshotName): Screenshot {
  const [width, height] = SIZES[locale][name];
  return {
    light: `home/${locale}/${name}-light.webp`,
    dark: `home/${locale}/${name}-dark.webp`,
    width,
    height,
  };
}
