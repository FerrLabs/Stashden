import assert from 'node:assert/strict';
import { test } from 'node:test';
import { description, docLinks, render, siteUrl, title } from '../scripts/docs-transform.ts';

const REPOSITORY = 'https://github.com/FerrLabs/Stashden/blob/main';
const options = {
  repository: REPOSITORY,
  imageSize: (url: string) => (url.endsWith('files-light.webp') ? { width: 1800, height: 1053 } : undefined),
  darkVariant: (url: string) => (url.endsWith('sharing-light.webp') ? url.replace('light', 'dark') : undefined),
};

test('the title is the first heading as plain text', () => {
  assert.equal(title('# Install `stashden` **now**\n\nBody.'), 'Install stashden now');
  assert.throws(() => title('## Only a section\n\nBody.'), /needs a "# Title" line/);
});

test('the description is the intro paragraph, cut at a sentence', () => {
  const long = `${'A first sentence that is long enough to stand alone as a summary of the page. '.repeat(3)}`;
  assert.equal(
    description(`# Page\n\n${long}\n\n## Section\n\nLater.`),
    'A first sentence that is long enough to stand alone as a summary of the page. A first sentence that is long enough to stand alone as a summary of the page.',
  );
  assert.equal(
    description('# Page\n\nRun `stashden` behind [a proxy](reverse-proxy-and-tls.md).\n'),
    'Run stashden behind a proxy.',
  );
});

test('the description skips what is not prose and refuses a page without an intro', () => {
  assert.equal(
    description('# Page\n\n- a list\n\n| a | b |\n| - | - |\n\n```sh\nls\n```\n\nThe intro.\n'),
    'The intro.',
  );
  assert.throws(() => description('# Page\n\n## Section\n\nToo late.'), /needs an intro paragraph/);
});

test('a link to a sibling page becomes its route and keeps its anchor', () => {
  assert.equal(siteUrl('upgrading.md', REPOSITORY), '/docs/upgrading');
  assert.equal(siteUrl('./backup-and-restore.md#restoring', REPOSITORY), '/docs/backup-and-restore#restoring');
});

test('a link to another file of the repository goes to GitHub', () => {
  assert.equal(siteUrl('../README.md', REPOSITORY), `${REPOSITORY}/README.md`);
  assert.equal(siteUrl('../deploy/compose.yml#L3', REPOSITORY), `${REPOSITORY}/deploy/compose.yml#L3`);
  assert.equal(siteUrl('../docs/notes/design.md', REPOSITORY), `${REPOSITORY}/docs/notes/design.md`);
});

test('a screenshot is served from the site and other addresses are left alone', () => {
  assert.equal(siteUrl('screenshots/files-light.webp', REPOSITORY), '/docs/screenshots/files-light.webp');
  for (const url of ['https://example.com/a.md', 'mailto:a@example.com', '#section', '/install']) {
    assert.equal(siteUrl(url, REPOSITORY), url);
  }
});

test('rendering drops the title, gives sections an anchor and rewrites links', () => {
  const { html } = render(
    '# Page\n\nIntro, see [upgrading](upgrading.md#the-routine) and [the chart](../deploy/chart).\n\n## The routine\n\nText.\n',
    options,
  );
  assert.doesNotMatch(html, /<h1/);
  assert.match(html, /<h2 id="the-routine">The routine<\/h2>/);
  assert.match(html, /<a href="\/docs\/upgrading#the-routine">upgrading<\/a>/);
  assert.match(html, new RegExp(`<a href="${REPOSITORY}/deploy/chart">the chart</a>`));
});

test('rendering leaves code untouched and makes it reachable from the keyboard', () => {
  const { html } = render(
    '# Page\n\nIntro.\n\n```md\n> [!NOTE]\n> see [x](upgrading.md)\n```\n',
    options,
  );
  assert.match(html, /<pre tabindex="0"><code class="language-md">/);
  assert.match(html, /\[x\]\(upgrading\.md\)/);
  assert.doesNotMatch(html, /ferr-aside/);
});

test('rendering wraps a table in a box that scrolls on its own', () => {
  const { html } = render('# Page\n\nIntro.\n\n| Key | Value |\n| --- | --- |\n| a | b |\n', options);
  assert.match(html, /<div class="docs-table" tabindex="0"><table>[\s\S]*<\/table><\/div>/);
});

test('rendering turns a GitHub alert into an aside with its body rendered', () => {
  const { html } = render('# Page\n\nIntro.\n\n> [!WARNING]\n> Take a **backup** first.\n', options);
  assert.match(html, /<aside class="ferr-aside ferr-aside--warning">/);
  assert.match(html, /<p class="ferr-aside__title">Warning<\/p>/);
  assert.match(html, /<strong>backup<\/strong>/);
  assert.doesNotMatch(html, /\[!WARNING\]/);
});

test('rendering points pictures at the site and reserves their size', () => {
  const picture = [
    '<picture>',
    '  <source media="(prefers-color-scheme: dark)" srcset="screenshots/files-dark.webp">',
    '  <img src="screenshots/files-light.webp" alt="The file browser">',
    '</picture>',
  ].join('\n');
  const { html } = render(`# Page\n\nIntro.\n\n${picture}\n\n![Files](screenshots/files-light.webp)\n`, options);
  assert.match(html, /srcset="\/docs\/screenshots\/files-dark\.webp"/);
  assert.match(
    html,
    /<img src="\/docs\/screenshots\/files-light\.webp" alt="The file browser" width="1800" height="1053" loading="lazy" decoding="async">/,
  );
  assert.match(
    html,
    /<img src="\/docs\/screenshots\/files-light\.webp" alt="Files" width="1800" height="1053" loading="lazy" decoding="async">/,
  );
});

test('an image with a dark variant follows the colour scheme of the reader', () => {
  const { html } = render('# Page\n\nIntro.\n\n![Sharing](screenshots/sharing-light.webp)\n', options);
  assert.match(
    html,
    /<picture><source media="\(prefers-color-scheme: dark\)" srcset="\/docs\/screenshots\/sharing-dark\.webp"><img src="\/docs\/screenshots\/sharing-light\.webp" alt="Sharing" loading="lazy" decoding="async"><\/picture>/,
  );
});

test('the pages a rendered page links to are listed without their anchors', () => {
  assert.deepEqual(
    docLinks('<a href="/docs/upgrading#x">a</a> <a href="/docs/install">b</a> <a href="/install">c</a>'),
    ['upgrading', 'install'],
  );
});

test('a link keeps balanced parentheses out of the description', () => {
  assert.equal(
    description('# Page\n\nRead [the spec](https://example.com/WebDAV_(protocol)) first.\n'),
    'Read the spec first.',
  );
});

test('a title may be padded with tabs or spaces', () => {
  assert.equal(title('#\t  Padded title\n\nBody.'), 'Padded title');
  assert.throws(() => title('#   \n\nBody.'), /needs a "# Title" line/);
});

test('an image written as HTML keeps its own width and its closing form', () => {
  const images = [
    '<p>',
    '<img src="screenshots/files-light.webp" alt="Kept" width="10">',
    '<img src="screenshots/files-light.webp" alt="Closed" />',
    '</p>',
  ].join('\n');
  const { html } = render(`# Page\n\nIntro.\n\n${images}\n`, options);
  assert.match(html, /<img src="\/docs\/screenshots\/files-light\.webp" alt="Kept" width="10">/);
  assert.match(html, /alt="Closed" width="1800" height="1053" loading="lazy" decoding="async" \/>/);
});

test('hostile input is rendered without backtracking', { timeout: 5_000 }, () => {
  const size = 50_000;
  assert.throws(() => title(`#${' '.repeat(size)}`), /needs a "# Title" line/);
  description(`# Page\n\n${'['.repeat(size)}${'[a]('.repeat(size)}\n`);
  render(`# Page\n\nIntro.\n\n<div>${'<img '.repeat(size)}</div>\n`, options);
});

test('an image cannot break out of its attributes through its text or title', () => {
  const { html } = render('# Page\n\nIntro.\n\n![a "b" <c> & d](screenshots/a.webp \'"e" & <f>\')\n', options);
  assert.match(html, /alt="a &quot;b&quot; &lt;c> &amp; d" title="&quot;e&quot; &amp; &lt;f>"/);
});
