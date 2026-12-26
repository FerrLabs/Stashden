import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  computed,
  inject,
  signal,
} from '@angular/core';
import { type IsActiveMatchOptions, RouterLink, RouterLinkActive } from '@angular/router';
import { Localisation } from '../localisation';

@Component({
  selector: 'rx-site-header',
  imports: [RouterLink, RouterLinkActive],
  templateUrl: './site-header.html',
  styleUrl: './site-header.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '(document:pointerdown)': 'closeUnlessInside($event)' },
})
export class SiteHeader {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly localisation = inject(Localisation);
  protected readonly currentPage: IsActiveMatchOptions = {
    paths: 'exact',
    queryParams: 'ignored',
    matrixParams: 'ignored',
    fragment: 'ignored',
  };

  protected readonly chrome = computed(() => this.localisation.content().chrome);
  protected readonly open = signal(false);

  protected dismiss(trigger: HTMLElement): void {
    if (!this.open()) return;
    this.open.set(false);
    trigger.focus();
  }

  protected closeUnlessInside(event: Event): void {
    const target = event instanceof FocusEvent ? event.relatedTarget : event.target;
    const picker = this.host.nativeElement.querySelector('.language');
    if (target instanceof Node && !picker?.contains(target)) this.open.set(false);
  }
}
