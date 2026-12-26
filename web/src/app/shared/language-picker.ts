import { NgTemplateOutlet } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  computed,
  inject,
  input,
  viewChild,
} from '@angular/core';
import { chooseLocale, locale, t } from '../i18n/language';
import { LANGUAGE_NAMES, LOCALES } from '../i18n/locale';
import { Disclosure } from './disclosure';

@Component({
  selector: 'rx-language-picker',
  imports: [NgTemplateOutlet],
  templateUrl: './language-picker.html',
  styleUrl: './language-picker.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: {
    '(document:pointerdown)': 'choices.closeUnlessInside($event.target)',
    '(focusout)': 'choices.closeUnlessInside($event.relatedTarget)',
    '(keydown.escape)': 'choices.dismiss()',
  },
})
export class LanguagePicker {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly trigger = viewChild<ElementRef<HTMLElement>>('trigger');

  readonly inMenu = input(false);

  protected readonly t = t;
  protected readonly current = locale;
  protected readonly currentName = computed(() => LANGUAGE_NAMES[locale()]);
  protected readonly choose = chooseLocale;
  protected readonly options = LOCALES.map((code) => ({ code, name: LANGUAGE_NAMES[code] }));
  protected readonly choices = new Disclosure(
    (target) => target instanceof Node && this.host.nativeElement.contains(target),
    () => this.trigger()?.nativeElement.focus(),
  );
}
