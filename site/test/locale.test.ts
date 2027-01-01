import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  alternatesOf,
  anchorOn,
  localeOf,
  translationsOf,
  withLocale,
  withoutLocale,
} from '../src/app/content/locale.ts';

test('a query or fragment does not change the locale of a page', () => {
  for (const url of ['/fr', '/fr?utm=1', '/fr#content', '/fr/install?x=1#content']) {
    assert.equal(localeOf(url), 'fr', url);
  }
  for (const url of ['/', '/?lang=/fr/', '/install#/fr', '/french']) {
    assert.equal(localeOf(url), 'en', url);
  }
});

test('the other language of a page is a plain path', () => {
  assert.equal(withLocale('en', withoutLocale('/fr?utm=1')), '/');
  assert.equal(withLocale('en', withoutLocale('/fr/install?x=1')), '/install');
  assert.equal(withLocale('fr', withoutLocale('/api#content')), '/fr/api');
  assert.equal(withLocale('fr', withoutLocale('/?utm=1')), '/fr');
});

test('an in-page anchor stays on the current page despite the base href', () => {
  const target = (url: string) => new URL(anchorOn(url, 'content'), 'https://site.test/').href;

  assert.equal(target('/fr/install'), 'https://site.test/fr/install#content');
  assert.equal(target('/fr/api?x=1'), 'https://site.test/fr/api?x=1#content');
  assert.equal(target('/install#content'), 'https://site.test/install#content');
  assert.equal(target('/'), 'https://site.test/#content');
});

test('every language of a page is offered, on the same page', () => {
  assert.deepEqual(translationsOf('/fr/docs/sharing?x=1#content'), [
    { locale: 'en', url: '/docs/sharing' },
    { locale: 'fr', url: '/fr/docs/sharing' },
  ]);
  assert.deepEqual(translationsOf('/'), [
    { locale: 'en', url: '/' },
    { locale: 'fr', url: '/fr' },
  ]);
});

test('a page names its translations and a default for crawlers', () => {
  const expected = [
    { hreflang: 'en', href: 'https://stashden.dev/install' },
    { hreflang: 'fr', href: 'https://stashden.dev/fr/install' },
    { hreflang: 'x-default', href: 'https://stashden.dev/install' },
  ];
  assert.deepEqual(alternatesOf('/install'), expected);
  assert.deepEqual(alternatesOf('/fr/install?utm=1'), expected);
  assert.deepEqual(alternatesOf('/fr'), [
    { hreflang: 'en', href: 'https://stashden.dev/' },
    { hreflang: 'fr', href: 'https://stashden.dev/fr' },
    { hreflang: 'x-default', href: 'https://stashden.dev/' },
  ]);
});
