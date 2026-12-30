import { signal } from '@angular/core';

export class Disclosure {
  private readonly shown = signal(false);

  readonly open = this.shown.asReadonly();

  private readonly contains: (target: EventTarget) => boolean;
  private readonly refocus: () => void;

  constructor(contains: (target: EventTarget) => boolean, refocus: () => void) {
    this.contains = contains;
    this.refocus = refocus;
  }

  toggle(): void {
    this.shown.update((open) => !open);
  }

  dismiss(): void {
    if (!this.shown()) {
      return;
    }
    this.shown.set(false);
    this.refocus();
  }

  closeUnlessInside(target: EventTarget | null): void {
    if (target !== null && !this.contains(target)) {
      this.shown.set(false);
    }
  }
}
