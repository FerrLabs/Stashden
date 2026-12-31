# WebDAV and clients

Reach your files from a file manager over WebDAV, keep folders in sync with the desktop app, or use the command line. They all see the same files as the web app.

## Connect over WebDAV

| Setting | Value |
|---|---|
| Address | `https://files.example.com/dav` |
| User name | your email address |
| Password | an [app password](first-login-and-accounts.md#app-passwords), not your account password |

Create the app password in the web app, from the menu under your name. The dialog shows all three values.

- **macOS Finder**: Go, then Connect to Server, and enter the address.
- **Windows Explorer**: Map network drive, and enter the address. It needs HTTPS, and Windows limits files to 50 MB
  by default. [Windows Explorer](reverse-proxy-and-tls.md#windows-explorer) explains how to raise it.
- **GNOME Files**: Other Locations, then `davs://files.example.com/dav`.

To check the address and the password without a client:

```bash
curl -u 'you@example.com:your-app-password' -X PROPFIND -H 'Depth: 1' https://files.example.com/dav/
```

A 207 answer with your files in XML means both are right. A 401 means the address or the app password is wrong, or the
app password was revoked. If only large files or renames fail, look at the
[reverse proxy](reverse-proxy-and-tls.md).

### What to expect

- Deleting moves to the trash, and replacing a file keeps the old content as a version, as in the web app.
- What others share with you is under `Shared with me`.
- Locking is supported. A lock lasts ten minutes unless the client asks for another duration, up to an hour. Another
  client that writes to a locked file gets a 423 until the lock is released or expires.
- Custom properties are not stored, so a client cannot set a file's modification time.

## Desktop app

The desktop app runs on Windows and Linux (x86_64). Download it from the
[latest release](https://github.com/FerrLabs/Stashden/releases/latest): the `-setup.exe` for Windows, the `.AppImage`
for Linux. There is no macOS build.

On Linux:

```bash
chmod +x Stashden_*_x86_64.AppImage
./Stashden_*_x86_64.AppImage
```

The AppImage needs FUSE, glibc 2.35 or later and a Vulkan driver. A `.sha256` file is published next to each
download.

### Sign in

Type the address of your server, then your email and password, or use the identity provider button if the server has
one. Without `http://` or `https://`, the app uses HTTPS.

The app creates an app password for the computer and keeps it in the system keychain, so it stays signed in. Signing
out revokes it. Without a keychain, the app stays signed in only until it closes. Changing your account password
revokes it too, and the app then asks you to sign in again.

### Sync folders

Open **Sync**, choose **Choose a folder**, and pick a local folder. It is kept in step with **all your files**, not with
one remote folder. You can add more than one local folder.

- Each folder has **Sync now**, **Pause**, **Resume** and **Stop**. Stopping keeps the files on both sides.
- While a folder syncs, closing the window leaves the app in the system tray. Without a tray icon, closing the window
  quits. Syncs start again when you next open the app.
- Conflicts and files that could not sync are listed under the folder. [How sync behaves](#how-sync-behaves) explains
  them.

The app also browses, uploads, shares, restores and previews files. It uploads files but not folders: sync the folder
or use the web app. It has no PDF preview. Downloads go to your Downloads folder.

### Update

**Check for updates** in the account menu looks for a newer release. It installs only when you accept, and restarts the
app.

## Command line

The `stashden` command is not part of the releases. Build it from a checkout with a Rust toolchain:

```bash
git clone https://github.com/FerrLabs/Stashden.git
cd Stashden
cargo install --locked --path cli
```

Tell it which server to use, then sign in. `login` prints a session token:

```bash
export STASHDEN_URL=https://files.example.com
export STASHDEN_TOKEN="$(STASHDEN_PASSWORD='your password' stashden login you@example.com)"
stashden ls
```

| Command | Does |
|---|---|
| `stashden login <email>` | Sign in and print a session token |
| `stashden login --browser` | The same through the browser, when the server has an identity provider |
| `stashden ls [path]` | List a folder, the top one by default |
| `stashden mv <from> <to>` | Rename or move, with full paths on both sides |
| `stashden rm <path>` | Move a file or folder to the trash |
| `stashden trash` | List the trash, with the id of each item |
| `stashden restore <id>` | Restore an item from the trash |
| `stashden purge <id>` | Delete an item from the trash for good |
| `stashden sync <folder>` | Sync a local folder once |
| `stashden sync <folder> --watch` | Keep syncing until you press Ctrl+C |

There is no command to upload or download a single file: use `sync` or WebDAV.

These variables have an equivalent option, which goes before the command (`stashden --server ... ls`), except
`--password`, which goes after `login`:

| Variable | Option | Purpose |
|---|---|---|
| `STASHDEN_URL` | `--server` | Server address, `http://localhost:3001` by default |
| `STASHDEN_TOKEN` | `--token` | Session token |
| `STASHDEN_EMAIL` | `--email` | Account of the app password |
| `STASHDEN_APP_PASSWORD` | `--app-password` | App password, used instead of the token when the email is set too |
| `STASHDEN_PASSWORD` | `--password` | Account password for `login` |

### Sync unattended

A session token expires after 12 hours by default. For a server or a NAS, create an app password, which does not
expire:

```bash
stashden login you@example.com --password 'your password' --create-app-password "sync on the NAS"
```

It prints `STASHDEN_EMAIL` and `STASHDEN_APP_PASSWORD`. Set both, along with `STASHDEN_URL`, where the sync runs:

```bash
stashden sync /srv/files --watch
```

The local folder has to exist. A single sync exits with an error when some files could not sync.

## How sync behaves

The desktop app and `stashden sync` work the same way, in both directions:

- Files are compared by content, not by date.
- Local changes go up shortly after you stop editing. Changes on the server arrive within about a minute.
- **Deleting a file or a folder on one side deletes it on the other.** On the server it goes to the trash.
- When a file changed on both sides, both copies are kept. The server's keeps the name, and yours becomes
  `name (conflict <timestamp>).ext`.

Some files are left out:

- system and temporary files: `.DS_Store`, `._*`, `Thumbs.db`, `ehthumbs.db`, `desktop.ini`, `~$*`, `.~lock.*#` and
  `*.stashpart`
- symbolic links
- names the computer cannot hold, such as `a:b.txt` on Windows, or two names that differ only in case on a system that
  ignores it

A sync reports what needs your attention:

| Label | Meaning |
|---|---|
| `conflict` | Changed on both sides, both copies were kept |
| `blocked` | A file on one side and a folder on the other. Rename one of them |
| `held` | Your change was not sent, because the share is view only or the item cannot be changed there |
| `not here` | This computer cannot hold that name. Rename it from the web app |
| `skipped` | Not a regular file, or its name is not usable |
| `failed` | An error, with the reason. The next sync tries again |

The sync state is kept in `.stashden-sync.json` inside the folder. It ties the folder to one account on one server, and
syncing it with another is refused. To switch accounts, delete that file: the next sync compares everything again and
deletes nothing.

## Next steps

- [Files and sharing](files-and-sharing.md)
- [TLS and a reverse proxy](reverse-proxy-and-tls.md)
