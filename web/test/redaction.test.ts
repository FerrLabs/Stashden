import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CAPABILITY_PATHS } from '../src/app/telemetry-paths.ts';
import { stubBrowser } from './browser.ts';
import { stemLength } from '../src/app/shared/stem.ts';

stubBrowser('en');
const { standsAlone } = await import('../src/app/stands-alone.ts');

function redact(text: string): string {
  return CAPABILITY_PATHS.reduce((current, [pattern, replacement]) => {
    return current.replace(pattern, replacement);
  }, text);
}

test('public link token and path are both hidden', () => {
  assert.equal(
    redact('GET https://x.test/v1/public/SECRET/content/private/report.pdf?pw=1'),
    'GET https://x.test/v1/public/:token/content/:path?pw=1',
  );
  assert.equal(
    redact('/v1/public/SECRET/entries/a/b'),
    '/v1/public/:token/entries/:path',
  );
  assert.equal(redact('/v1/public/SECRET/archive/a'), '/v1/public/:token/archive/:path');
});

test('a public token without a sub-path is still hidden', () => {
  assert.equal(redact('/v1/public/SECRET'), '/v1/public/:token');
  assert.equal(redact('/v1/public/SECRET?x=1'), '/v1/public/:token?x=1');
});

test('file, folder, archive, version and thumbnail paths are hidden but the query stays', () => {
  for (const area of ['files', 'folders', 'archive', 'versions', 'thumbnails']) {
    assert.equal(redact(`/v1/${area}/secret/doc.txt?w=2`), `/v1/${area}/:path?w=2`);
  }
});

test('a single version id and its path are hidden', () => {
  assert.equal(redact('/v1/version/abc123/secret/doc.txt'), '/v1/version/:id/:path');
  assert.equal(redact('/v1/version/abc123'), '/v1/version/:id/:path');
});

test('share and password reset tokens are hidden', () => {
  assert.equal(redact('https://x.test/s/TOKEN123'), 'https://x.test/s/:token');
  assert.equal(redact('https://x.test/reset-password/TOKEN123?a=1'), 'https://x.test/reset-password/:token?a=1');
});

test('urls inside quoted log text stop at the quote', () => {
  assert.equal(redact('failed "/s/TOKEN" again'), 'failed "/s/:token" again');
});

test('paths that carry no capability are left untouched', () => {
  assert.equal(redact('/v1/auth/session'), '/v1/auth/session');
  assert.equal(redact('/browse/docs'), '/browse/docs');
});

test('share links and the reset page stand alone, nothing else does', () => {
  assert.equal(standsAlone('/s/abc'), true);
  assert.equal(standsAlone('/reset-password'), true);
  assert.equal(standsAlone('/reset-password/token'), true);
  assert.equal(standsAlone('/s'), false);
  assert.equal(standsAlone('/shared/abc'), false);
  assert.equal(standsAlone('/reset-passwords'), false);
  assert.equal(standsAlone('/docs/s/abc'), false);
  assert.equal(standsAlone('/'), false);
});

test('the rename selection stops before the extension', () => {
  assert.equal(stemLength('report.pdf'), 6);
  assert.equal(stemLength('archive.tar.gz'), 11);
  assert.equal(stemLength('README'), 6);
  assert.equal(stemLength('.env'), 4);
  assert.equal(stemLength(''), 0);
});
