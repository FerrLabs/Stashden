import { ChangeDetectionStrategy, Component, input } from '@angular/core';

export type IconName =
  | 'folder'
  | 'file'
  | 'download'
  | 'history'
  | 'share'
  | 'rename'
  | 'trash'
  | 'chevron-down'
  | 'close'
  | 'translate';

@Component({
  selector: 'rx-icon',
  templateUrl: './icon.html',
  styleUrl: './icon.css',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Icon {
  readonly name = input.required<IconName>();
  readonly size = input<16 | 20>(20);
}
