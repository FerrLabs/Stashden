import { namespace } from '../namespace';

export const sharing = {
  ...namespace('access', {
    read: 'view only',
    write: 'can edit',
  }),
  ...namespace('share.link', {
    heading: 'Link to {name}',
    onlyOnce:
      'This is the only time the link is shown. The server keeps a fingerprint of it and cannot show it again.',
    passwordNote: 'Whoever opens it will be asked for the password you set.',
    copyFailed: 'Copying failed. Select the link and copy it by hand.',
    folderHint: 'Anyone holding the link can browse and download this folder without an account.',
    fileHint: 'Anyone holding the link can download this file without an account.',
    create: 'Create link',
    creating: 'Creating',
  }),
  ...namespace('share', {
    heading: 'Share {name}',
    stopBody: 'It will disappear from their {shelf}. Your files are kept.',
  }),
  ...namespace('share.mode', {
    label: 'How to share',
    link: 'With a link',
    account: 'With an account',
  }),
  ...namespace('share.expiry', {
    label: 'Expiry date',
    hint: 'Leave it empty for a link that does not expire.',
    invalid: 'Invalid date. Pick one from the calendar.',
  }),
  ...namespace('share.password', {
    hint: 'Optional, and at least six characters. It is not part of the link.',
  }),
  ...namespace('share.account', {
    hint: 'They find it under {shelf}. An address with no account yet receives it when one is made for it.',
    access: 'They can',
    read: 'View and download',
    write: 'Edit, add and delete',
    writeHint: 'What they add or change is stored in your files and counts against your storage.',
    people: 'Shared with',
    removeLabel: 'Stop sharing with {email}',
    remove: 'Remove',
    submit: 'Share',
    busy: 'Sharing',
    shared: 'Shared with {email}, {access}',
    withdrawn: '{email} no longer has access',
    stopHeading: 'Stop sharing {name} with {email}?',
  }),
  ...namespace('share.panel', {
    links: 'Links you have published',
    loadingLinks: 'Loading your links',
    linksFailed: 'Your links did not load.',
    noLinks: 'You have not published any links.',
    revokeLabel: 'Revoke the link to {name}',
    accounts: 'Shared with other accounts',
    loadingAccounts: 'Loading what you share',
    accountsFailed: 'What you share did not load.',
    noAccounts: 'You do not share anything with another account.',
    stopLabel: 'Stop sharing {name} with {email}',
    revokeHeading: 'Revoke the link to {name}?',
    revokeBody:
      'Anyone who has the link will no longer be able to open it. The file or folder is kept.',
    inTrash: 'in the trash',
  }),
  ...namespace('share.describe', {
    none: 'No expiry',
    unreadable: 'Expiry unreadable',
    expired: 'Expired {date}',
    expires: 'Expires {date}',
    never: 'Never opened',
    lastOpened: 'Last opened {date}',
    password: 'Password protected',
  }),
} as const;
