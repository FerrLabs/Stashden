import { NgComponentOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, effect, inject } from '@angular/core';
import { ActivatedRoute } from '@angular/router';
import { DocsLayoutComponent } from '@ferrlabs/ui-ng/docs';
import { CONTENT } from '../../content/content';
import { withLocale } from '../../content/locale';
import { routeLocale } from '../../content/route-locale';
import { currentDoc } from '../../docs/current-doc';
import { docsNav } from '../../docs/docs-nav';
import { DOC_PAGES } from '../../docs/generated/pages';
import { DOC_SECTIONS } from '../../docs/sections';
import { Localisation } from '../../localisation';

const NAV = docsNav(DOC_SECTIONS, DOC_PAGES);

@Component({
  selector: 'rx-docs',
  imports: [DocsLayoutComponent, NgComponentOutlet],
  templateUrl: './docs.html',
  styleUrl: './docs.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Docs {
  private readonly route = inject(ActivatedRoute);

  protected readonly locale = routeLocale(this.route);
  protected readonly content = CONTENT[this.locale].docs;
  protected readonly nav = NAV;
  protected readonly page = currentDoc(this.route, DOC_PAGES);
  protected readonly pageInputs = { base: withLocale(this.locale, '/docs') };

  constructor() {
    const localisation = inject(Localisation);
    effect(() => {
      const { title, description } = this.page();
      localisation.describe(`${title}, ${this.content.titleSuffix}`, description);
    });
  }
}
