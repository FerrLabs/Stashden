import { namespace } from '../namespace';

export const history = {
  ...namespace('trash', {
    heading: 'Trash',
    empty: 'Empty the trash',
    loading: 'Loading the trash',
    loadFailed: 'The trash did not load.',
    isEmpty: 'The trash is empty.',
    restoreLabel: 'Restore {name}',
    purge: 'Delete forever',
    purgeLabel: 'Delete {name} for good',
    deleted: 'deleted {moment}',
    expires: 'permanent deletion {moment}',
    restoreConflict: '{reason}. Rename or move the existing item, then restore again.',
    emptyHeading: 'Empty the trash?',
    emptyBody: 'Everything in it is deleted for good, with its versions. This cannot be undone.',
    purgeHeading: 'Delete {name} for good?',
    purgeFolder:
      'The folder and everything in it are deleted, with their versions. This cannot be undone.',
    purgeFile: 'The file is deleted, with its versions. This cannot be undone.',
  }),
  ...namespace('trash.announce', {
    emptied: 'Emptied the trash',
    restored: 'Restored {name} to where it was',
    purged: 'Deleted {name} for good',
  }),
  ...namespace('versions', {
    heading: 'Versions of {name}',
    hint: 'Each time the file is replaced, what it held before is kept here. The oldest go first when the list is full or the account runs out of room.',
    loading: 'Loading the versions',
    loadFailed: 'The versions did not load.',
    none: 'No earlier versions. This file has not been replaced yet.',
    downloadLabel: 'Download the version from {moment}',
    restoreLabel: 'Restore the version from {moment}',
    restoreHeading: 'Restore {name}?',
    restoreBody:
      'It goes back to the version from {moment}. The current content is kept as a version, so this can be undone.',
  }),
  ...namespace('versions.announce', {
    downloaded: 'Downloaded the version from {moment}.',
    saved: 'Saved the version from {moment} to {destination}.',
    restored: 'Restored the version from {moment}. What it replaced is now a version too.',
  }),
} as const;
