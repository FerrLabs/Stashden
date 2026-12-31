import { cpSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { DOC_SLUGS } from '../src/app/docs/sections.ts';
import { collectDocs } from './docs-collect.ts';
import { docFiles } from './docs-template.ts';

const docs = fileURLToPath(new URL('../../docs', import.meta.url));
const generated = fileURLToPath(new URL('../src/app/docs/generated', import.meta.url));

const pages = collectDocs({
  docs,
  slugs: DOC_SLUGS,
  repository: 'https://github.com/FerrLabs/Stashden/blob/main',
});

rmSync(generated, { recursive: true, force: true });
mkdirSync(`${generated}/pages`, { recursive: true });
for (const { path, content } of docFiles(pages)) writeFileSync(`${generated}/${path}`, content);
cpSync(`${docs}/screenshots`, `${generated}/screenshots`, { recursive: true });

console.log(`synced ${pages.length} doc pages from docs/`);
