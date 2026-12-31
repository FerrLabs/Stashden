import type { DocSection } from '@ferrlabs/ui-ng/docs';
import type { DocPage } from './doc-page';
import type { DocSectionOutline } from './sections';

export function docsNav(
  sections: readonly DocSectionOutline[],
  pages: readonly DocPage[],
): readonly DocSection[] {
  const titles = new Map(pages.map((page) => [page.slug, page.title]));
  return sections.map((section) => ({
    label: section.label,
    items: section.slugs.map((slug) => ({ slug, label: titles.get(slug) ?? slug })),
  }));
}

export function localiseDocLinks(html: string, base: string): string {
  return base === '/docs' ? html : html.replaceAll('href="/docs/', `href="${base}/`);
}
