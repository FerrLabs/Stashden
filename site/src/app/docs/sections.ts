export type DocSectionOutline = {
  readonly label: string;
  readonly slugs: readonly string[];
};

export const DOC_SECTIONS: readonly DocSectionOutline[] = [
  { label: 'Getting started', slugs: ['install', 'first-login-and-accounts'] },
  { label: 'Using Stashden', slugs: ['files-and-sharing', 'webdav-and-clients'] },
  {
    label: 'Operating',
    slugs: ['reverse-proxy-and-tls', 'backup-and-restore', 'upgrading', 'sync-only-mode'],
  },
];

export const DOC_SLUGS: readonly string[] = DOC_SECTIONS.flatMap((section) => section.slugs);
