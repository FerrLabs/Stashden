import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { ActivatedRoute, RouterLink } from '@angular/router';
import { CONTENT } from '../../content/content';
import { withLocale } from '../../content/locale';
import { routeLocale } from '../../content/route-locale';
import { Localisation } from '../../localisation';

@Component({
  selector: 'rx-not-found',
  imports: [RouterLink],
  templateUrl: './not-found.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NotFound {
  private readonly locale = routeLocale(inject(ActivatedRoute));

  protected readonly content = CONTENT[this.locale].notFound;
  protected readonly homeUrl = withLocale(this.locale, '/');

  constructor() {
    inject(Localisation).describe(this.content.documentTitle, this.content.description);
  }
}
