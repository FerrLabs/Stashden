import assert from 'node:assert/strict';
import { test } from 'node:test';
import { namespace } from '../src/app/i18n/namespace.ts';

test('every message is filed under the prefix, plurals included', () => {
  const plural = { one: '{count} file', other: '{count} files' };

  assert.deepEqual(namespace('files.upload', { hint: 'Drop to upload', pending: plural }), {
    'files.upload.hint': 'Drop to upload',
    'files.upload.pending': plural,
  });
});
