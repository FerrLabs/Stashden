import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  computed,
  inject,
  viewChild,
} from '@angular/core';
import { type IsActiveMatchOptions, RouterLink, RouterLinkActive } from '@angular/router';
import { Localisation } from '../localisation';
import { Disclosure } from './disclosure';

@Component({
  selector: 'rx-site-header',
  imports: [RouterLink, RouterLinkActive],
  templateUrl: './site-header.html',
  styleUrl: './site-header.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '(document:pointerdown)': 'choices.closeUnlessInside($event.target)' },
})
export class SiteHeader {
  private readonly picker = viewChild.required<ElementRef<HTMLElement>>('picker');
  private readonly trigger = viewChild.required<ElementRef<HTMLElement>>('trigger');
  protected readonly localisation = inject(Localisation);
  protected readonly currentPage: IsActiveMatchOptions = {
    paths: 'exact',
    queryParams: 'ignored',
    matrixParams: 'ignored',
    fragment: 'ignored',
  };

  protected readonly chrome = computed(() => this.localisation.content().chrome);
  protected readonly choices = new Disclosure(
    (target) => target instanceof Node && this.picker().nativeElement.contains(target),
    () => this.trigger().nativeElement.focus(),
  );
}
