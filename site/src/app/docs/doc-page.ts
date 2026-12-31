import type { Type } from '@angular/core';

export type DocPage = {
  readonly slug: string;
  readonly title: string;
  readonly description: string;
  readonly component: Type<unknown>;
};
