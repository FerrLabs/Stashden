import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { ActivatedRoute, RouterLink } from '@angular/router';
import { CONTENT } from '../../content/content';
import { withLocale } from '../../content/locale';
import { routeLocale } from '../../content/route-locale';
import { Localisation } from '../../localisation';
import { ProductShot } from './product-shot';
import { screenshot } from './screenshots';

@Component({
  selector: 'rx-home',
  imports: [RouterLink, ProductShot],
  templateUrl: './home.html',
  styleUrl: './home.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Home {
  private readonly locale = routeLocale(inject(ActivatedRoute));

  protected readonly sourceUrl = STASHDEN_SOURCE_URL;
  protected readonly content = CONTENT[this.locale].home;
  protected readonly installUrl = withLocale(this.locale, '/install');
  protected readonly apiUrl = withLocale(this.locale, '/api');

  protected readonly browser = screenshot(this.locale, 'browser');
  protected readonly browserPhone = screenshot(this.locale, 'browser-phone');
  protected readonly accounts = screenshot(this.locale, 'accounts');
  protected readonly features = (['preview', 'share', 'versions'] as const).map((name) => ({
    ...this.content.features[name],
    shot: screenshot(this.locale, name),
  }));

  constructor() {
    inject(Localisation).describe(this.content.documentTitle, this.content.description);
  }
}
