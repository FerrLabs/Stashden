import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { type IsActiveMatchOptions, RouterLink, RouterLinkActive } from '@angular/router';
import { SiteLocalePickerComponent, type SiteLocaleOption, localeEntry } from '@ferrlabs/ui-ng';
import { Localisation } from '../localisation';

@Component({
  selector: 'rx-site-header',
  imports: [RouterLink, RouterLinkActive, SiteLocalePickerComponent],
  templateUrl: './site-header.html',
  styleUrl: './site-header.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SiteHeader {
  protected readonly localisation = inject(Localisation);
  protected readonly currentPage: IsActiveMatchOptions = {
    paths: 'exact',
    queryParams: 'ignored',
    matrixParams: 'ignored',
    fragment: 'ignored',
  };

  protected readonly chrome = computed(() => this.localisation.content().chrome);
  protected readonly languages = computed<SiteLocaleOption[]>(() =>
    this.localisation.translations().map(({ locale, url }) => ({
      code: locale,
      endonym: localeEntry(locale).endonym,
      href: url,
    })),
  );
}
