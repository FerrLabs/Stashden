import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { LOCALES } from '../src/app/content/locale.ts';
import { SCREENSHOTS, screenshot } from '../src/app/pages/home/screenshots.ts';

function pixelSize(file: Buffer): { width: number; height: number } {
  assert.equal(file.toString('latin1', 0, 4), 'RIFF');
  assert.equal(file.toString('latin1', 8, 12), 'WEBP');
  const format = file.toString('latin1', 12, 16);
  if (format === 'VP8L') {
    const bits = file.readUInt32LE(21);
    return { width: (bits & 0x3fff) + 1, height: ((bits >>> 14) & 0x3fff) + 1 };
  }
  if (format === 'VP8 ') {
    return { width: file.readUInt16LE(26) & 0x3fff, height: file.readUInt16LE(28) & 0x3fff };
  }
  assert.equal(format, 'VP8X');
  return { width: file.readUIntLE(24, 3) + 1, height: file.readUIntLE(27, 3) + 1 };
}

test('every screenshot the homepage declares exists at twice the size it reserves', () => {
  for (const locale of LOCALES) {
    for (const name of SCREENSHOTS) {
      const declared = screenshot(locale, name);
      for (const path of [declared.light, declared.dark]) {
        const actual = pixelSize(readFileSync(new URL(`../public/${path}`, import.meta.url)));
        assert.deepEqual(actual, { width: declared.width * 2, height: declared.height * 2 }, path);
      }
    }
  }
});
