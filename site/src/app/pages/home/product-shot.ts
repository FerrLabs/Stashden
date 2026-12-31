import { ChangeDetectionStrategy, Component, booleanAttribute, input } from '@angular/core';
import type { Screenshot } from './screenshots';

@Component({
  selector: 'rx-product-shot',
  templateUrl: './product-shot.html',
  styleUrl: './product-shot.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProductShot {
  readonly shot = input.required<Screenshot>();
  readonly narrow = input<Screenshot>();
  readonly alt = input.required<string>();
  readonly priority = input(false, { transform: booleanAttribute });
}
