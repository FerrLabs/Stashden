import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { docLinks, render, type ImageSize, type RenderedDoc } from './docs-transform.ts';

export type CollectedDoc = RenderedDoc & { readonly slug: string };

export type CollectOptions = {
  readonly docs: string;
  readonly slugs: readonly string[];
  readonly repository: string;
};

export function webpSize(file: Buffer): ImageSize {
  const format = file.toString('latin1', 12, 16);
  if (file.toString('latin1', 0, 4) !== 'RIFF' || file.toString('latin1', 8, 12) !== 'WEBP') {
    throw new Error('not a WebP file');
  }
  if (format === 'VP8L') {
    const bits = file.readUInt32LE(21);
    return { width: (bits & 0x3fff) + 1, height: ((bits >>> 14) & 0x3fff) + 1 };
  }
  if (format === 'VP8 ') {
    return { width: file.readUInt16LE(26) & 0x3fff, height: file.readUInt16LE(28) & 0x3fff };
  }
  return { width: file.readUIntLE(24, 3) + 1, height: file.readUIntLE(27, 3) + 1 };
}

function screenshotSize(docs: string, url: string): ImageSize | undefined {
  const prefix = '/docs/';
  if (!url.startsWith(`${prefix}screenshots/`)) return undefined;
  const file = join(docs, url.slice(prefix.length));
  if (!existsSync(file)) throw new Error(`${url} points at a screenshot that does not exist`);
  return url.endsWith('.webp') ? webpSize(readFileSync(file)) : undefined;
}

function darkScreenshot(docs: string, url: string): string | undefined {
  const dark = url.replace(/-light(\.[a-z0-9]+)$/, '-dark$1');
  const isScreenshot = url.startsWith('/docs/screenshots/') && dark !== url;
  return isScreenshot && existsSync(join(docs, dark.slice('/docs/'.length))) ? dark : undefined;
}

export function collectDocs({ docs, slugs, repository }: CollectOptions): CollectedDoc[] {
  const written = readdirSync(docs)
    .filter((name) => name.endsWith('.md'))
    .map((name) => name.slice(0, -'.md'.length));

  const unlisted = written.filter((slug) => !slugs.includes(slug));
  if (unlisted.length > 0) {
    throw new Error(`docs pages missing from the site navigation: ${unlisted.join(', ')}`);
  }
  const unwritten = slugs.filter((slug) => !written.includes(slug));
  if (unwritten.length > 0) {
    throw new Error(`the site navigation lists pages docs/ does not have: ${unwritten.join(', ')}`);
  }

  const pages = slugs.map((slug) => {
    try {
      const rendered = render(readFileSync(join(docs, `${slug}.md`), 'utf8'), {
        repository,
        imageSize: (url) => screenshotSize(docs, url),
        darkVariant: (url) => darkScreenshot(docs, url),
      });
      return { slug, ...rendered };
    } catch (cause) {
      throw new Error(`docs/${slug}.md: ${cause instanceof Error ? cause.message : String(cause)}`);
    }
  });

  for (const page of pages) {
    const broken = docLinks(page.html).filter((slug) => !slugs.includes(slug) && slug !== 'screenshots');
    if (broken.length > 0) {
      throw new Error(`docs/${page.slug}.md links to pages that do not exist: ${broken.join(', ')}`);
    }
  }

  return pages;
}
