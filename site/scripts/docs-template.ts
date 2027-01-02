import type { CollectedDoc } from './docs-collect.ts';

export type GeneratedFile = { readonly path: string; readonly content: string };

const INTERPRETED_BY_ANGULAR = /[{}@]/g;
const PAGE_LINK = /href="\/docs\/(?!screenshots\/)/g;

function literal(html: string): string {
  return html.replace(INTERPRETED_BY_ANGULAR, (character) => (character === '@' ? '&#64;' : `{{ '${character}' }}`));
}

export function localiseDocLinks(html: string, base: string): string {
  return html.replace(PAGE_LINK, `href="${base}/`);
}

export function docTemplate(html: string, slug: string): string {
  const linked = localiseDocLinks(literal(html), '{{ base() }}');
  const pageAnchor = `href="{{ base() }}/${slug}#`;
  return `${linked.replaceAll('href="#', pageAnchor)}\n`;
}

function className(slug: string): string {
  return `Doc${slug.replace(/(?:^|-)([a-z0-9])/g, (_, first: string) => first.toUpperCase())}`;
}

function component(slug: string): string {
  return `import { ChangeDetectionStrategy, Component, input } from '@angular/core';

@Component({
  selector: 'rx-doc-${slug}',
  templateUrl: './${slug}.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
  preserveWhitespaces: true,
  host: { style: 'display: block' },
})
export class ${className(slug)} {
  readonly base = input.required<string>();
}
`;
}

function index(pages: readonly CollectedDoc[]): string {
  const imports = pages.map(({ slug }) => `import { ${className(slug)} } from './pages/${slug}';`);
  const entries = pages.map(
    ({ slug, title, description }) =>
      `  { slug: ${JSON.stringify(slug)}, title: ${JSON.stringify(title)}, description: ${JSON.stringify(description)}, component: ${className(slug)} },`,
  );
  return [
    "import type { DocPage } from '../doc-page';",
    ...imports,
    '',
    'export const DOC_PAGES: readonly DocPage[] = [',
    ...entries,
    '];',
    '',
  ].join('\n');
}

export function docFiles(pages: readonly CollectedDoc[]): GeneratedFile[] {
  return [
    { path: 'pages.ts', content: index(pages) },
    ...pages.flatMap(({ slug, html }) => [
      { path: `pages/${slug}.ts`, content: component(slug) },
      { path: `pages/${slug}.html`, content: docTemplate(html, slug) },
    ]),
  ];
}
