import '@angular/compiler';
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Component, inject, provideZonelessChangeDetection } from '@angular/core';
import { bootstrapApplication } from '@angular/platform-browser';
import { provideServerRendering, renderApplication } from '@angular/platform-server';
import { ActivatedRoute, RouterOutlet, provideRouter } from '@angular/router';
import { siteRoutes } from '../src/app/route-table.ts';

function page(name: string) {
  class Page {
    readonly shown = `${name}:${inject(ActivatedRoute).snapshot.data['locale']}`;
  }
  return Component({ selector: 'rx-page', template: '{{ shown }}' })(Page) ?? Page;
}

function docPage() {
  class DocPage {
    private readonly route = inject(ActivatedRoute).snapshot;
    readonly shown = `docs/${this.route.paramMap.get('slug')}:${this.route.data['locale']}`;
  }
  return Component({ selector: 'rx-page', template: '{{ shown }}' })(DocPage) ?? DocPage;
}

const routes = siteRoutes(
  {
    home: page('home'),
    install: page('install'),
    api: page('api'),
    notFound: page('notFound'),
    docs: () => Promise.resolve(docPage()),
  },
  ['install', 'upgrading'],
);

const Root = Component({
  selector: 'rx-root',
  imports: [RouterOutlet],
  template: '<router-outlet />',
})(class {});

async function shownAt(url: string): Promise<string | undefined> {
  const html = await renderApplication(
    (context) =>
      bootstrapApplication(
        Root,
        { providers: [provideZonelessChangeDetection(), provideServerRendering(), provideRouter(routes)] },
        context,
      ),
    { document: '<rx-root></rx-root>', url: `http://localhost${url}`, allowedHosts: ['localhost'] },
  );
  return /<rx-page>([^<]*)</.exec(html)?.[1];
}

test('each address renders its page in its language', async () => {
  const expected = {
    '/': 'home:en',
    '/install': 'install:en',
    '/api': 'api:en',
    '/fr': 'home:fr',
    '/fr/install': 'install:fr',
    '/fr/api': 'api:fr',
  };
  for (const [url, shown] of Object.entries(expected)) {
    assert.equal(await shownAt(url), shown, url);
  }
});

test('an unknown address renders the not found page in its language', async () => {
  for (const url of ['/nope', '/install/nope', '/french']) {
    assert.equal(await shownAt(url), 'notFound:en', url);
  }
  for (const url of ['/fr/nope', '/fr/install/nope']) {
    assert.equal(await shownAt(url), 'notFound:fr', url);
  }
});

test('each doc page renders in its language', async () => {
  const expected = {
    '/docs/install': 'docs/install:en',
    '/docs/upgrading': 'docs/upgrading:en',
    '/docs/upgrading/': 'docs/upgrading:en',
    '/fr/docs/install': 'docs/install:fr',
    '/fr/docs/upgrading': 'docs/upgrading:fr',
  };
  for (const [url, shown] of Object.entries(expected)) {
    assert.equal(await shownAt(url), shown, url);
  }
});

test('the docs address leads to the first doc page', async () => {
  assert.equal(await shownAt('/docs'), 'docs/install:en');
  assert.equal(await shownAt('/fr/docs'), 'docs/install:fr');
});

test('an unknown doc page renders the not found page in its language', async () => {
  for (const url of ['/docs/nope', '/docs/install/nope', '/docs/screenshots']) {
    assert.equal(await shownAt(url), 'notFound:en', url);
  }
  assert.equal(await shownAt('/fr/docs/nope'), 'notFound:fr');
});
