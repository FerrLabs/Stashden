import { cpSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { DOC_SLUGS } from '../src/app/docs/sections.ts';
import { collectDocs } from './docs-collect.ts';

const docs = fileURLToPath(new URL('../../docs', import.meta.url));
const generated = fileURLToPath(new URL('../src/app/docs/generated', import.meta.url));

const pages = collectDocs({
  docs,
  slugs: DOC_SLUGS,
  repository: 'https://github.com/FerrLabs/Stashden/blob/main',
});

rmSync(generated, { recursive: true, force: true });
mkdirSync(generated, { recursive: true });
writeFileSync(`${generated}/pages.json`, `${JSON.stringify(pages, null, 2)}\n`);
cpSync(`${docs}/screenshots`, `${generated}/screenshots`, { recursive: true });

console.log(`synced ${pages.length} doc pages from docs/`);
