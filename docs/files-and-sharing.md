# Files and sharing

Upload and organise files in the web app, bring back what was deleted or overwritten, and share with people inside or outside your instance.

![File browser listing folders and files with their size and date, below buttons to search, share, open the trash, create a folder and upload](screenshots/files-light.webp)

## Browse and open

A click selects a row. A double-click, `Enter` or the **Open** button opens it, and on a touch screen a tap is
enough. Folders open in place. Files open in a preview:

- images: PNG, APNG, JPEG, GIF, WebP, AVIF, BMP, ICO and SVG
- PDF
- text: Markdown, CSV, JSON, YAML, TOML, XML, HTML, CSS, SQL, logs, plain text and a few source formats, shown as
  they are

Files above 16 MB and other formats have no preview, download them instead. A folder downloads as a zip, up to
100,000 entries.

An open file has its own address, which you can bookmark. It only works for someone who can already reach the
file. To give access to somebody else, [share it](#share-with-a-link).

**Search** looks for part of a name, in your files and in what others share with you. It does not search file
contents or the trash.

| Key | Action |
|---|---|
| Up, Down, Home, End | Move between rows |
| `Enter` | Open |
| Right arrow | Reach the row's buttons |
| `F2` | Rename |
| `Delete` | Delete |

## Upload

Use **Upload files** or **Upload folder**, or drop files and folders on the window. A folder keeps its layout, but
empty folders inside it are not sent.

Uploading a file whose name already exists in the folder replaces it, and the previous content is kept as a
[version](#previous-versions).

Files above 8 MiB go up in chunks. If the connection drops, the upload carries on from the last chunk that arrived.
Closing the page stops it, and the next attempt starts from the beginning.

An upload that does not fit in your quota is refused.

## Create, rename and move

- **New folder** accepts a path: `2026/receipts` creates both folders.
- **Rename** also moves. Type a path to move the item into an existing folder below the one you are in, such as
  `archive/report.pdf`.

The web app cannot move an item up or to an unrelated folder. Use a [WebDAV client](webdav-and-clients.md) or
`stashden mv` for that.

## Trash

Deleting moves a file or folder to the trash, which frees its share of your quota. Open **Trash** to restore an item,
delete it forever, or empty the trash. The last two cannot be undone.

- A restored item goes back where it was, with any parent folder it needs.
- If something else took its name, rename or move that first, then restore again.
- By default nothing leaves the trash on its own. If your administrator set a retention, each item shows when it will
  be deleted for good.

## Previous versions

Each time a file is replaced, from any client, its previous content is kept as a version. The history button on a file
lists them with their date and size, to download or restore. Restoring keeps the current content as a version too, so
it can be undone.

The server keeps 10 versions per file unless your administrator changed it. Versions count against the quota. When
space runs out, the oldest versions of the file being saved are dropped first.

## Share with a link

A link gives a file or a folder to someone without an account. Use the share button on a row, keep **With a link**, and
optionally set:

- an expiry date, the link works until the end of that day
- a password, at least six characters, which you send separately

Copy the link when it appears: it is shown only once. Whoever has it can browse and download, not change anything. A
shared folder can be downloaded as a zip.

A link stops working when you revoke it, when it expires, while the item is in the trash, and while your account is
disabled. After ten wrong passwords the link refuses attempts for a minute, then longer.

## Share with another account

To share with someone on the same instance, choose **With an account** in the same dialog and enter their email address.

![Dialog sharing the folder Garden plans with other accounts, one that can view only and one that can edit, with a second tab for sharing by link](screenshots/sharing-light.webp)

| Access | They can |
|---|---|
| View and download | Browse and download |
| Edit, add and delete | Also upload, replace, rename and delete inside it |

- They find it in a folder named `Shared with me`, in every client. An address without an account receives it when the
  account is created.
- What they add is stored in your files and counts against your quota. What they delete goes to your trash.
- They cannot rename, move, delete or share the shared folder itself, and items cannot be moved between their files and
  yours. Copy them instead.
- A read-only account stays read only, whatever access you give it.
- The same person cannot get a second share inside a folder you already share with them, or around it.

You can only share your own files, and read-only accounts cannot share.

## Stop sharing

**Sharing** lists your links, with their expiry and when each was last opened, and what you share with other accounts.
Revoke a link or stop a share there. Both take effect right away and keep the files.

If someone shares with you, **Leave** in `Shared with me` removes it from your side.

## Next steps

- [WebDAV and clients](webdav-and-clients.md)
- [First login and accounts](first-login-and-accounts.md)
