# First login and accounts

Create the first administrator, sign in, and add accounts for other people. This page also covers identity providers, app passwords, quotas and getting back into a locked account.

## The first administrator

There is no sign-up page. While the database has no accounts, the server creates an administrator from
`BOOTSTRAP_ADMIN_EMAIL` and `BOOTSTRAP_ADMIN_PASSWORD` when it starts. [Install](install.md) shows where to
set them.

- The password needs at least 12 characters. With a shorter one the server stops with an error.
- The address needs a domain with a dot, so `admin@localhost` is refused.
- If you started without them, set both and start the server again. It works until the first account exists.
- Once an account exists they are ignored, so changing them later does not change the password.

Open the web app, sign in, then use the menu under your name to change the display name ("Administrator") and
the password.

## Add an account

As an administrator, open the menu under your name and choose **Accounts**, then **Add an account**. Enter an
email address, a display name and a role. The app generates a first password, which you can replace. It is
shown once more after the account is created and never again, so pass it on then.

![Accounts page listing four accounts with their role and storage used, and buttons to set a quota, reset a password, unlock, delete or disable](screenshots/accounts-light.webp)

| Role | Can do |
|---|---|
| Administrator | Everything a member can, and manage accounts |
| Member | Upload, change, delete and share files |
| Read only | List and download files, nothing else |

The role applies to every client: the web app, the desktop app, the command line and WebDAV.

## Manage accounts

From the same page an administrator can:

- **Change the role**, except their own.
- **Set a quota**, in gigabytes. Each account starts with 10 GiB (shown as 11 GB) unless
  `DEFAULT_QUOTA_BYTES` says otherwise. A quota below what is already stored deletes nothing, it refuses the next
  upload.
- **Reset a password**. This signs the account out everywhere and revokes its app passwords.
- **Unlock** an account blocked by too many wrong passwords.
- **Disable** an account. Its sessions and its share links stop working right away, and its files stay. Enable it
  to undo.
- **Delete** an account. Its files are either deleted with it or handed to another account, where they arrive in
  a folder named after the deleted one and count against that quota. Its trash is emptied and its links and
  shares stop working. This cannot be undone.

Two more actions exist in the API only: changing an account's email address and signing it out everywhere. Get a
session token and the account's `id` first:

```bash
URL=https://files.example.com
TOKEN=$(curl -s "$URL/v1/auth/login" -H 'Content-Type: application/json' \
  -d '{"email":"you@example.com","password":"your password"}' | jq -r .token)

curl -s "$URL/v1/users" -H "Authorization: Bearer $TOKEN" | jq '.[] | {id, email}'

curl -X PUT "$URL/v1/users/<id>/email" -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' -d '{"email":"new@example.com"}'

curl -X DELETE "$URL/v1/users/<id>/sessions" -H "Authorization: Bearer $TOKEN"
```

## Your own account

The menu under your name also has:

- **Change password**. It asks for the current one. Your other sessions are signed out and all your app passwords
  are revoked, so the desktop app, syncs and WebDAV clients have to sign in again.
- **App passwords**, described below.
- **Delete account**, with the option to hand your files to someone else. The only administrator cannot delete
  their account.
- The language, English or French.

A sign-in lasts 12 hours, unless `SESSION_TTL_SECONDS` says otherwise.

## App passwords

A WebDAV client or an unattended sync signs in with an app password, never with your account password. It gives
access to files but cannot manage the account, and you can revoke each one separately.

1. Open the menu under your name and choose **App passwords**.
2. Name it after the device or client, and choose **Add**.
3. Copy the password. It is shown once, next to the WebDAV address and the user name to give the client.

The list shows when each one was last used. Revoking takes effect on the client's next request. The desktop app
creates its own when you sign in, named after the computer.

## Sign in with an identity provider

Stashden signs people in through any OpenID Connect provider that signs its ID tokens with RS256, RS384 or RS512.
Register a client with the provider, with the address of the web app and its trailing slash as the redirect URL,
then set:

```yaml
OIDC_ISSUER: https://id.example.com
OIDC_CLIENT_ID: stashden
OIDC_CLIENT_SECRET: your-client-secret
OIDC_REDIRECT_URL: https://files.example.com/
```

With Compose these go in the
[override file](install.md#settings-the-compose-file-does-not-pass). The chart has no value for them yet.

All four are needed: with one missing, the provider is off and nothing is logged about it. Once they are set, the
sign-in page shows **Sign in with your identity provider** next to the password form.

- People are matched by email address. The provider has to send `email` and `email_verified: true`, otherwise the
  sign-in is refused.
- An address with no account is refused, unless `OIDC_CREATE_ACCOUNTS=true`. New accounts are created as members.
- An account created this way has no password. Its owner can set one from **Change password** after signing in
  again.

### Turn password sign-in off

First check that an administrator can sign in through the provider. Then, with an administrator's session token:

```bash
curl -X PUT https://files.example.com/v1/auth/methods \
  -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
  -d '{"password":false}'
```

Send `{"password":true}` to turn it back on. The server refuses to turn it off when no provider is configured. App
passwords keep working either way.

## Forgotten passwords and lockouts

With `SMTP_URL`, `MAIL_FROM` and `PUBLIC_URL` set, the sign-in page offers **Forgot your password?** and mails a link
that works once, within the hour. Without them, an administrator resets the password from the Accounts page.

If the only administrator is locked out, reset the password on the server. The new one is read from standard input:

```bash
printf '%s\n' 'a new password of twelve characters or more' \
  | docker compose -f deploy/docker-compose.yml exec -T api stashden-api reset-password you@example.com
```

On Kubernetes, for a release named `stashden`:

```bash
printf '%s\n' 'a new password of twelve characters or more' \
  | kubectl exec -i deploy/stashden -c api -- stashden-api reset-password you@example.com
```

It signs the account out everywhere, revokes its app passwords and clears a lockout.

After ten wrong passwords an address is blocked for a minute, and each further failure doubles the wait, up to an
hour. A correct password clears the count, and so does **Unlock**.

## Next steps

- [Files and sharing](files-and-sharing.md)
- [WebDAV and clients](webdav-and-clients.md)
