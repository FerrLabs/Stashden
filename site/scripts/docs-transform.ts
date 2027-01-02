import { Marked, type Token } from 'marked';
import { gfmHeadingId } from 'marked-gfm-heading-id';

export type ImageSize = { readonly width: number; readonly height: number };

export type RenderOptions = {
  readonly repository: string;
  readonly imageSize: (url: string) => ImageSize | undefined;
  readonly darkVariant: (url: string) => string | undefined;
};

export type RenderedDoc = {
  readonly title: string;
  readonly description: string;
  readonly html: string;
};

const DESCRIPTION_LIMIT = 160;
const DESCRIPTION_FLOOR = 70;
const HEADING = /^#[ \t]+(\S.*)$/m;
const FENCE = /(^```[\s\S]*?^```$)/m;

export function title(markdown: string): string {
  const heading = HEADING.exec(markdown);
  if (!heading?.[1]) throw new Error('a doc page needs a "# Title" line to take its title from');
  return plain(heading[1]);
}

function plain(text: string): string {
  return text
    .replace(/!?\[([^[\]]*)\]\((?:[^()]|\([^()]*\))*\)/g, '$1')
    .replace(/\*\*([^*]+)\*\*/g, '$1')
    .replace(/`([^`]*)`/g, '$1')
    .replace(/\s+/g, ' ')
    .trim();
}

function blocks(markdown: string): string[] {
  return markdown
    .replace(HEADING, '')
    .replace(/^```[\s\S]*?^```$/gm, '```')
    .split(/\n\s*\n/)
    .map((block) => block.trim())
    .filter(Boolean);
}

function isProse(block: string): boolean {
  return !/^(#|\||```|>|<|!\[|[-*+]\s|\d+\.\s)/.test(block);
}

function wholeSentences(text: string): string {
  const sentences = text.split(/(?<=[.?!])\s+/);
  if (sentences.length > 1 && sentences.at(-1)?.endsWith(':')) sentences.pop();
  let summary = sentences[0] ?? '';
  for (const sentence of sentences.slice(1)) {
    const fits = summary.length + 1 + sentence.length <= DESCRIPTION_LIMIT;
    if (!fits && summary.length >= DESCRIPTION_FLOOR) break;
    summary += ` ${sentence}`;
  }
  return summary.replace(/:$/, '.');
}

export function description(markdown: string): string {
  const all = blocks(markdown);
  const firstSection = all.findIndex((block) => block.startsWith('#'));
  const intro = (firstSection === -1 ? all : all.slice(0, firstSection)).find(isProse);
  if (!intro) throw new Error('a doc page needs an intro paragraph before its first section');
  return wholeSentences(plain(intro));
}

export function siteUrl(href: string, repository: string): string {
  if (/^([a-z][a-z0-9+.-]*:|#|\/)/i.test(href)) return href;
  const target = new URL(href, 'file:///docs/');
  const path = decodeURIComponent(target.pathname.slice(1));
  const page = /^docs\/([a-z0-9-]+)\.md$/.exec(path);
  if (page) return `/docs/${page[1]}${target.hash}`;
  if (path.startsWith('docs/screenshots/')) return `/${path}`;
  return `${repository}/${path}${target.hash}`;
}

const ALERTS: Record<string, { variant: string; label: string }> = {
  NOTE: { variant: 'note', label: 'Note' },
  TIP: { variant: 'tip', label: 'Tip' },
  IMPORTANT: { variant: 'info', label: 'Important' },
  WARNING: { variant: 'warning', label: 'Warning' },
  CAUTION: { variant: 'warning', label: 'Caution' },
};

function alerts(markdown: string): string {
  return markdown.replace(
    /^> \[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\n((?:^>.*(?:\n|$))+)/gm,
    (_, kind: string, quoted: string) => {
      const { variant, label } = ALERTS[kind] ?? { variant: 'note', label: 'Note' };
      const body = quoted.replace(/^> ?/gm, '').trim();
      return [
        `<aside class="ferr-aside ferr-aside--${variant}">`,
        `<p class="ferr-aside__title">${label}</p>`,
        '<div class="ferr-aside__body">',
        '',
        body,
        '',
        '</div>',
        '</aside>',
        '',
      ].join('\n');
    },
  );
}

function outsideFences(markdown: string, change: (prose: string) => string): string {
  return markdown
    .split(FENCE)
    .map((part) => (part.startsWith('```') ? part : change(part)))
    .join('');
}

function escapeAttribute(value: string): string {
  return value.replaceAll('&', '&amp;').replaceAll('"', '&quot;').replaceAll('<', '&lt;');
}

function sized(src: string, options: RenderOptions): string {
  const size = options.imageSize(src);
  return size ? ` width="${size.width}" height="${size.height}"` : '';
}

function candidates(srcset: string, repository: string): string {
  return srcset
    .split(',')
    .map((candidate) => {
      const [url = '', ...descriptors] = candidate.trim().split(/\s+/);
      return [siteUrl(url, repository), ...descriptors].join(' ');
    })
    .join(', ');
}

function lazyImage(tag: string, options: RenderOptions): string {
  const src = /\bsrc="([^"]+)"/.exec(tag)?.[1];
  if (!src || /\bwidth=/.test(tag)) return tag;
  const open = tag.slice(0, tag.endsWith('/>') ? -2 : -1).trimEnd();
  return `${open}${sized(src, options)} loading="lazy" decoding="async"${tag.slice(open.length)}`;
}

function rawHtml(html: string, options: RenderOptions): string {
  return html
    .replace(/\b(src|href)="([^"]+)"/g, (_, name: string, url: string) => {
      return `${name}="${siteUrl(url, options.repository)}"`;
    })
    .replace(/\bsrcset="([^"]+)"/g, (_, srcset: string) => {
      return `srcset="${candidates(srcset, options.repository)}"`;
    })
    .replace(/<img\b[^<>]*>/g, (tag) => lazyImage(tag, options));
}

function renderer(options: RenderOptions): Marked {
  return new Marked(gfmHeadingId(), {
    gfm: true,
    walkTokens(token: Token) {
      if (token.type === 'link') token.href = siteUrl(token.href, options.repository);
      if (token.type === 'html') token.text = rawHtml(token.text, options);
    },
    renderer: {
      image({ href, title: caption, text }) {
        const src = siteUrl(href, options.repository);
        const titled = caption ? ` title="${escapeAttribute(caption)}"` : '';
        const image = `<img src="${escapeAttribute(src)}" alt="${escapeAttribute(text)}"${titled}${sized(src, options)} loading="lazy" decoding="async">`;
        const dark = options.darkVariant(src);
        if (!dark) return image;
        return `<picture><source media="(prefers-color-scheme: dark)" srcset="${escapeAttribute(dark)}">${image}</picture>`;
      },
    },
    hooks: {
      postprocess: (html) =>
        html
          .replaceAll('<pre>', '<pre tabindex="0">')
          .replaceAll('<table>', '<div class="docs-table" tabindex="0"><table>')
          .replaceAll('</table>', '</table></div>'),
    },
  });
}

export function render(markdown: string, options: RenderOptions): RenderedDoc {
  const body = outsideFences(markdown.replace(HEADING, ''), alerts);
  return {
    title: title(markdown),
    description: description(markdown),
    html: renderer(options).parse(body, { async: false }).trim(),
  };
}

export function docLinks(html: string): string[] {
  return [...html.matchAll(/href="\/docs\/([^"#/]+)/g)].map((match) => match[1] ?? '');
}
