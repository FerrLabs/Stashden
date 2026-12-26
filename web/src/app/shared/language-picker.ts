import { NgTemplateOutlet } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  computed,
  inject,
  input,
  signal,
  viewChild,
} from '@angular/core';
import { chooseLocale, locale, t } from '../i18n/language';
import { LANGUAGE_NAMES, LOCALES, type Locale } from '../i18n/locale';

@Component({
  selector: 'rx-language-picker',
  imports: [NgTemplateOutlet],
  templateUrl: './language-picker.html',
  styleUrl: './language-picker.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: {
    '(document:pointerdown)': 'closeUnlessInside($event.target)',
    '(focusout)': 'closeUnlessInside($event.relatedTarget)',
    '(keydown.escape)': 'dismiss()',
  },
})
export class LanguagePicker {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly trigger = viewChild<ElementRef<HTMLElement>>('trigger');

  readonly inMenu = input(false);

  protected readonly t = t;
  protected readonly current = locale;
  protected readonly currentName = computed(() => LANGUAGE_NAMES[locale()]);
  protected readonly options = LOCALES.map((code) => ({ code, name: LANGUAGE_NAMES[code] }));
  protected readonly open = signal(false);

  protected pick(code: Locale): void {
    chooseLocale(code);
    this.dismiss();
  }

  protected dismiss(): void {
    if (!this.open()) return;
    this.open.set(false);
    this.trigger()?.nativeElement.focus();
  }

  protected closeUnlessInside(target: EventTarget | null): void {
    if (target instanceof Node && !this.host.nativeElement.contains(target)) this.open.set(false);
  }
}
