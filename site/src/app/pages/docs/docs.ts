import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { DomSanitizer } from '@angular/platform-browser';
import { ActivatedRoute } from '@angular/router';
import { DocsLayoutComponent } from '@ferrlabs/ui-ng/docs';
import { CONTENT } from '../../content/content';
import { withLocale } from '../../content/locale';
import { routeLocale } from '../../content/route-locale';
import type { DocPage } from '../../docs/doc-page';
import { docsNav, localiseDocLinks } from '../../docs/docs-nav';
import generated from '../../docs/generated/pages.json' with { type: 'json' };
import { DOC_SECTIONS } from '../../docs/sections';
import { Localisation } from '../../localisation';

const PAGES: readonly DocPage[] = generated;
const NAV = docsNav(DOC_SECTIONS, PAGES);

@Component({
  selector: 'rx-docs',
  imports: [DocsLayoutComponent],
  templateUrl: './docs.html',
  styleUrl: './docs.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Docs {
  private readonly route = inject(ActivatedRoute);

  protected readonly locale = routeLocale(this.route);
  protected readonly content = CONTENT[this.locale].docs;
  protected readonly nav = NAV;
  protected readonly page =
    PAGES.find((page) => page.slug === this.route.snapshot.paramMap.get('slug')) ?? PAGES[0]!;
  protected readonly body = inject(DomSanitizer).bypassSecurityTrustHtml(
    localiseDocLinks(this.page.html, withLocale(this.locale, '/docs')),
  );

  constructor() {
    inject(Localisation).describe(
      `${this.page.title}, ${this.content.titleSuffix}`,
      this.page.description,
    );
  }
}
