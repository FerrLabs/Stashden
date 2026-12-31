import type { Signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import type { ActivatedRoute } from '@angular/router';
import { map } from 'rxjs';
import type { DocPage } from './doc-page';

export function currentDoc(route: ActivatedRoute, pages: readonly DocPage[]): Signal<DocPage> {
  return toSignal(
    route.paramMap.pipe(map((params) => pages.find((page) => page.slug === params.get('slug')) ?? pages[0]!)),
    { requireSync: true },
  );
}
