import { namespace } from '../namespace';

export const files = {
  ...namespace('files.breadcrumb', {
    label: 'Folder path',
    root: 'All files',
  }),
  ...namespace('files', {
    search: 'Search',
    sharing: 'Sharing',
    trash: 'Trash',
    newFolder: 'New folder',
    dropHint: 'Drop to upload',
    loading: 'Loading this folder',
    loadFailed: 'This folder did not load.',
    emptyHint: 'Drop files here, or use the upload button.',
    receivedFailed:
      'Who shared this with you, and how, did not load, so nothing here can be changed for now.',
    origin: 'Shared by {owner}, {access}',
    open: 'Open',
    leave: 'Leave',
  }),
  ...namespace('files.upload', {
    files: 'Upload files',
    folder: 'Upload folder',
    pending: {
      one: 'Uploading {count} file',
      other: 'Uploading {count} files',
    },
    progress: 'Uploading {name}',
  }),
  ...namespace('files.sharedBy', {
    read: '{owner} shares this with you. You can view and download what is in it, and not change it.',
    write: '{owner} shares this with you. What you add or change here is stored in their files.',
  }),
  ...namespace('files.list', {
    label: 'Files in {folder}',
    labelRoot: 'Files',
    help: 'Enter opens. Right arrow reaches the actions.',
  }),
  ...namespace('files.column', {
    name: 'Name',
    size: 'Size',
    modified: 'Modified',
    actions: 'Actions',
  }),
  ...namespace('files.open', {
    missing: 'There is no file named "{name}" in this folder.',
  }),
  ...namespace('files.openWith', {
    preview: 'Preview',
  }),
  ...namespace('files.action', {
    open: 'Open {name}',
    openWith: 'Open {name} with',
    downloadZip: 'Download {name} as a zip',
    versions: 'Versions of {name}',
    share: 'Share {name}',
    leave: 'Leave {name}',
    rename: 'Rename {name}',
    delete: 'Delete {name}',
  }),
  ...namespace('files.delete', {
    heading: 'Delete {name}?',
    folderOwn: 'The folder and everything in it move to the trash, where you can restore them.',
    fileOwn: 'The file moves to the trash, where you can restore it.',
    folderShared:
      'The folder and everything in it move to the trash of the account that shares it with you.',
    fileShared: 'The file moves to the trash of the account that shares it with you.',
  }),
  ...namespace('files.leave', {
    heading: 'Leave {name}?',
    body: 'It disappears from {shelf}. {owner} keeps it, and can share it with you again.',
  }),
  ...namespace('files.rename', {
    heading: 'Rename {name}',
    label: 'New name',
    hint: 'Type a path with / to move it into a folder here.',
    action: 'Rename',
  }),
  ...namespace('files.newFolder', {
    label: 'Name',
    hint: 'Type a path with / to make folders inside folders.',
  }),
  ...namespace('files.announce', {
    left: 'Left {name}',
    saved: 'Saved {name} to {destination}',
    downloaded: 'Downloaded {name}',
    savedZip: 'Saved {name}.zip to {destination}',
    downloadedZip: 'Downloaded {name}.zip',
    moved: 'Moved {name} to {destination}',
    renamed: 'Renamed {name}',
    created: 'Created {name}',
    trashed: 'Moved {name} to the trash',
    uploaded: {
      one: 'Uploaded {count} file',
      other: 'Uploaded {count} files',
    },
  }),
  ...namespace('files.failed', {
    leave: 'Leaving {name} failed: {reason}',
    download: 'Downloading {name} failed: {reason}',
    rename: 'Renaming {name} failed: {reason}',
    create: 'Creating {name} failed: {reason}',
    delete: 'Deleting {name} failed: {reason}',
    upload: 'Uploading {name} failed: {reason}',
  }),
  ...namespace('files.preview', {
    close: 'Close the preview',
    loading: 'Loading the file',
    tooLarge: 'This file is {size}, too large to open here.',
    none: 'There is no preview for this kind of file.',
  }),
} as const;
