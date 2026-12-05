import { RESET_PATH } from './reset/reset-path';
import { SHARE_PREFIX } from './share';

export const standsAlone = (url: string): boolean =>
  url.startsWith(`${SHARE_PREFIX}/`) ||
  url === `/${RESET_PATH}` ||
  url.startsWith(`/${RESET_PATH}/`);
