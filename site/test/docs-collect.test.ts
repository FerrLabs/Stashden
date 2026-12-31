import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test, type TestContext } from 'node:test';
import { collectDocs, webpSize } from '../scripts/docs-collect.ts';
import { DOC_SLUGS } from '../src/app/docs/sections.ts';

const REPOSITORY = 'https://github.com/FerrLabs/Stashden/blob/main';
const REAL_DOCS = fileURLToPath(new URL('../../docs', import.meta.url));

function docsWith(context: TestContext, pages: Record<string, string>): string {
  const docs = mkdtempSync(join(tmpdir(), 'stashden-docs-'));
  context.after(() => rmSync(docs, { recursive: true, force: true }));
  mkdirSync(join(docs, 'screenshots'));
  for (const [slug, body] of Object.entries(pages)) writeFileSync(join(docs, `${slug}.md`), body);
  return docs;
}

const page = (name: string, body = '') => `# ${name}\n\nAbout ${name}.\n\n${body}`;

test('pages come out in navigation order with their title and description', (context) => {
  const docs = docsWith(context, { b: page('Second'), a: page('First', 'See [b](b.md).') });
  const pages = collectDocs({ docs, slugs: ['a', 'b'], repository: REPOSITORY });
  assert.deepEqual(
    pages.map(({ slug, title, description }) => ({ slug, title, description })),
    [
      { slug: 'a', title: 'First', description: 'About First.' },
      { slug: 'b', title: 'Second', description: 'About Second.' },
    ],
  );
  assert.match(pages[0]?.html ?? '', /href="\/docs\/b"/);
});

test('a page that the navigation does not list stops the build', (context) => {
  const docs = docsWith(context, { a: page('First'), stray: page('Stray') });
  assert.throws(
    () => collectDocs({ docs, slugs: ['a'], repository: REPOSITORY }),
    /missing from the site navigation: stray/,
  );
});

test('a listed page that was never written stops the build', (context) => {
  const docs = docsWith(context, { a: page('First') });
  assert.throws(
    () => collectDocs({ docs, slugs: ['a', 'ghost'], repository: REPOSITORY }),
    /docs\/ does not have: ghost/,
  );
});

test('a link to a page that does not exist stops the build and names the file', (context) => {
  const docs = docsWith(context, { a: page('First', 'See [gone](gone.md).') });
  assert.throws(
    () => collectDocs({ docs, slugs: ['a'], repository: REPOSITORY }),
    /docs\/a\.md links to pages that do not exist: gone/,
  );
});

test('a screenshot that does not exist stops the build and names the file', (context) => {
  const docs = docsWith(context, { a: page('First', '![Missing](screenshots/missing.webp)') });
  assert.throws(
    () => collectDocs({ docs, slugs: ['a'], repository: REPOSITORY }),
    /docs\/a\.md: \/docs\/screenshots\/missing\.webp points at a screenshot that does not exist/,
  );
});

test('a light screenshot is paired with its dark variant only when the file exists', (context) => {
  const docs = docsWith(context, {
    a: page('First', '![Files](screenshots/files-light.png)\n\n![Share](screenshots/share-light.png)'),
  });
  for (const name of ['files-light.png', 'files-dark.png', 'share-light.png']) {
    writeFileSync(join(docs, 'screenshots', name), '');
  }
  const [first] = collectDocs({ docs, slugs: ['a'], repository: REPOSITORY });
  assert.match(first?.html ?? '', /srcset="\/docs\/screenshots\/files-dark\.png"/);
  assert.doesNotMatch(first?.html ?? '', /share-dark/);
});

test('a page without an intro stops the build and names the file', (context) => {
  const docs = docsWith(context, { a: '# First\n\n## Section\n\nText.\n' });
  assert.throws(
    () => collectDocs({ docs, slugs: ['a'], repository: REPOSITORY }),
    /docs\/a\.md: a doc page needs an intro paragraph/,
  );
});

test('the size of a screenshot is read from the file', () => {
  const size = webpSize(readFileSync(join(REAL_DOCS, 'screenshots/files-light.webp')));
  assert.ok(size.width >= 1200 && size.height >= 600, JSON.stringify(size));
  assert.throws(() => webpSize(Buffer.from('not an image, just some text')), /not a WebP file/);
});

test('the docs of the repository match the navigation and fit a search result', () => {
  const pages = collectDocs({ docs: REAL_DOCS, slugs: DOC_SLUGS, repository: REPOSITORY });
  assert.deepEqual(
    pages.map((page) => page.slug),
    DOC_SLUGS,
  );
  for (const { slug, title, description, html } of pages) {
    assert.ok(title.length > 0 && title.length <= 60, `${slug}: title "${title}"`);
    assert.ok(description.length >= 50 && description.length <= 300, `${slug}: description "${description}"`);
    assert.doesNotMatch(html, /href="[^"/#:]+\.md/, `${slug}: a relative link survived`);
    assert.doesNotMatch(html, /(src|srcset)="screenshots\//, `${slug}: a relative image survived`);
  }
});
