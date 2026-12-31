import '@angular/compiler';
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Component, provideZonelessChangeDetection } from '@angular/core';
import { bootstrapApplication } from '@angular/platform-browser';
import { provideServerRendering, renderApplication } from '@angular/platform-server';
import { docTemplate, localiseDocLinks } from '../scripts/docs-template.ts';
import { render } from '../scripts/docs-transform.ts';

async function compiled(markdown: string, base: string): Promise<string> {
  const { html } = render(markdown, {
    repository: 'https://example.com/repo',
    imageSize: () => undefined,
    darkVariant: () => undefined,
  });
  class Page {
    readonly base = () => base;
  }
  const page = Component({
    selector: 'rx-page',
    template: docTemplate(html, 'files'),
    preserveWhitespaces: true,
  })(Page) ?? Page;
  return renderApplication(
    (context) =>
      bootstrapApplication(
        page,
        { providers: [provideZonelessChangeDetection(), provideServerRendering()] },
        context,
      ),
    { document: '<rx-page></rx-page>', url: 'http://localhost/', allowedHosts: ['localhost'] },
  );
}

test('braces and at signs reach the reader as written', async () => {
  const markdown = [
    '# Page',
    '',
    'Mail you@example.com about {{ base() }} and @if (x) { y }, {a, plural, other {b}}.',
    '',
    '![{{ alt }} @x](https://example.com/a.png)',
    '',
    '```json',
    '{"a":{"b":"@for"}}',
    '```',
  ].join('\n');
  const html = await compiled(markdown, '/docs');
  assert.match(html, /Mail <a href="mailto:you@example\.com">you@example\.com<\/a> about \{\{ base\(\) \}\} and @if \(x\) \{ y \}, \{a, plural, other \{b\}\}\./);
  assert.match(html, /alt="\{\{ alt \}\} @x"/);
  assert.match(html, /\{(&quot;|")a(&quot;|"):\{(&quot;|")b(&quot;|"):(&quot;|")@for(&quot;|")\}\}/);
});

test('ids, anchors, spaces between inline elements and keyboard stops survive compilation', async () => {
  const html = await compiled(
    '# Page\n\nSee [below](#the-part) and [upgrading](upgrading.md#x), **a** *b*.\n\n## The part\n\n| a |\n| - |\n| b |\n',
    '/fr/docs',
  );
  assert.match(html, /<h2 id="the-part">The part<\/h2>/);
  assert.match(html, /href="\/fr\/docs\/files#the-part"/);
  assert.match(html, /href="\/fr\/docs\/upgrading#x"/);
  assert.match(html, /<strong>a<\/strong> <em>b<\/em>/);
  assert.match(html, /<div tabindex="0" class="docs-table">|<div class="docs-table" tabindex="0">/);
});

test('links between pages stay in the language of the reader', () => {
  const html = '<a href="/docs/upgrading#x">a</a><a href="/docs/screenshots/a.webp">s</a><img src="/docs/screenshots/a.webp"><a href="/install">b</a>';
  assert.equal(localiseDocLinks(html, '/docs'), html);
  assert.equal(
    localiseDocLinks(html, '/fr/docs'),
    '<a href="/fr/docs/upgrading#x">a</a><a href="/docs/screenshots/a.webp">s</a><img src="/docs/screenshots/a.webp"><a href="/install">b</a>',
  );
});
