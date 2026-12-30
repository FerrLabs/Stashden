import { namespace } from '../namespace';

export const accounts = {
  ...namespace('accounts', {
    heading: 'Accounts',
    add: 'Add an account',
    loading: 'Loading the accounts',
    loadFailed: 'The accounts did not load.',
    you: 'you',
    disabled: 'disabled',
    roleOf: 'Role of {email}',
    quota: 'Quota',
    password: 'Password',
    unlock: 'Unlock',
    disable: 'Disable',
    enable: 'Enable',
    nothingStored: 'Nothing stored yet',
    usage: '{used} of {max}',
  }),
  ...namespace('accounts.reset', {
    heading: 'Reset the password of {email}',
    action: 'Reset',
  }),
  ...namespace('accounts.disable', {
    heading: 'Disable {email}?',
    body: 'Their sessions stop working on their next request, and they cannot sign in again until you enable them. Their files are untouched.',
  }),
  ...namespace('accounts.announce', {
    role: '{email} is now {role}',
    disabled: '{email} is disabled',
    enabled: '{email} can sign in again',
    deleted: '{email} is deleted',
    unlocked: '{email} may try again',
    quota: 'The quota of {email} is set',
  }),
  ...namespace('accounts.passwordFor', {
    reset: 'New password for {email}',
    created: 'Password for {email}',
  }),
  ...namespace('accounts.failed', {
    change: 'Changing {email} failed: {reason}',
    delete: 'Deleting {email} failed: {reason}',
    unlock: 'Unlocking {email} failed: {reason}',
    quota: 'Changing the quota of {email} failed: {reason}',
    reset: 'Resetting the password of {email} failed: {reason}',
    create: 'Creating {email} failed: {reason}',
  }),
  ...namespace('accounts.new', {
    heading: 'Add an account',
    displayName: 'Display name',
    role: 'Role',
    firstPassword: 'First password',
    hint: 'Generated here, and yours to change. It is shown once more after the account is made, and never again.',
    submit: 'Add',
  }),
  ...namespace('accounts.quota', {
    heading: 'Quota for {email}',
    gigabytes: 'Gigabytes',
    hint: 'What the account may hold. Lowering it below what is already stored refuses the next upload rather than deleting anything.',
    submit: 'Set',
    invalid: 'Enter a number of gigabytes above zero.',
  }),
  ...namespace('accounts.delete', {
    heading: 'Delete {email}?',
    files: 'Their files',
    withAccount: 'Delete them with the account',
    handTo: 'Hand them to {name} ({email})',
    hint: 'They hold {usage}. Handing them over puts everything in a folder named after this account in the other one’s files, and counts against that account’s quota. Their trash is emptied either way, and the links and shares they made stop working. This cannot be undone.',
    submit: 'Delete the account',
  }),
  ...namespace('accounts.password', {
    onlyOnce:
      'This is the only time it is shown. The server keeps only a hash of it, so hand it over now.',
    hint: 'Generated here, and yours to change. At least twelve characters. It is shown once more after it is set, and never again.',
  }),
} as const;
