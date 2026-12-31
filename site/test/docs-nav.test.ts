import assert from 'node:assert/strict';
import { test } from 'node:test';
import { docsNav } from '../src/app/docs/docs-nav.ts';

const doc = (slug: string, title: string) => ({ slug, title, description: '', component: class {} });

test('the navigation keeps the order of the sections and labels pages by their title', () => {
  const nav = docsNav(
    [
      { label: 'Start', slugs: ['install'] },
      { label: 'Run', slugs: ['upgrading', 'backup'] },
    ],
    [doc('backup', 'Backing up'), doc('install', 'Install'), doc('upgrading', 'Upgrading')],
  );
  assert.deepEqual(nav, [
    { label: 'Start', items: [{ slug: 'install', label: 'Install' }] },
    {
      label: 'Run',
      items: [
        { slug: 'upgrading', label: 'Upgrading' },
        { slug: 'backup', label: 'Backing up' },
      ],
    },
  ]);
});
