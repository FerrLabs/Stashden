import '@angular/compiler';
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Injector, runInInjectionContext } from '@angular/core';
import { type ActivatedRoute, convertToParamMap } from '@angular/router';
import { BehaviorSubject } from 'rxjs';
import { currentDoc } from '../src/app/docs/current-doc.ts';

const doc = (slug: string) => ({ slug, title: slug, description: '', component: class {} });

test('the shown page follows the address while the component is reused', () => {
  const paramMap = new BehaviorSubject(convertToParamMap({ slug: 'upgrading' }));
  const route = { paramMap, snapshot: { paramMap: paramMap.value } } as unknown as ActivatedRoute;
  const page = runInInjectionContext(Injector.create({ providers: [] }), () =>
    currentDoc(route, [doc('install'), doc('upgrading')]),
  );
  assert.equal(page().slug, 'upgrading');
  paramMap.next(convertToParamMap({ slug: 'install' }));
  assert.equal(page().slug, 'install');
});
