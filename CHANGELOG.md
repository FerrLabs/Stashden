# Changelog

All notable changes to `roxycloud` will be documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [0.67.3] - 2027-01-02

### Bug Fixes

- fix(site): clear the new SonarQube findings (#728)

## [0.67.2] - 2027-01-01

### Bug Fixes

- fix(deps): update dependency @ferrlabs/ui-ng to ^2.10.1 (#724)

## [0.67.1] - 2027-01-01

### Bug Fixes

- fix(site): keep the document when switching language (#723)

## [0.67.0] - 2027-01-01

### Features

- feat(site): use the ui-ng language picker (#721)

## [0.66.1] - 2026-12-31

### Bug Fixes

- fix(deps): update dependency @ferrlabs/ui-ng to ^2.8.4 (#716)

## [0.66.0] - 2026-12-31

### Features

- feat(site): add user documentation at /docs (#712)

## [0.65.0] - 2026-12-31

### Features

- feat(site): rebuild the homepage around real product screenshots (#700)

## [0.64.7] - 2026-12-30

### Refactoring

- refactor(web): declare english message keys by namespace (#702)

## [0.64.6] - 2026-12-30

### Bug Fixes

- fix(deps): update rust crate gpui-kit to v1 (#665)

## [0.64.5] - 2026-12-30

### Bug Fixes

- fix(deps): update dependency @ferrlabs/archtest to ^0.1.3 (#704)

## [0.64.4] - 2026-12-28

### Bug Fixes

- fix(deps): update dependency @fontsource-variable/fraunces to v6 (#697)

## [0.64.3] - 2026-12-28

### Bug Fixes

- fix(deps): update rust crate quick-xml to 0.43 (#676)
- fix(deps): update rust crate tray-icon to 0.29 (#679)

## [0.64.2] - 2026-12-28

### Bug Fixes

- fix(deps): update dependency @ferrlabs/archtest to ^0.1.2 (#690)

## [0.64.1] - 2026-12-26

### Bug Fixes

- fix(deps): update dependency @ferrlabs/archtest to ^0.1.1 (#683)

## [0.64.0] - 2026-12-26

### Features

- feat: open the language choices from a translate icon (#682)

## [0.63.2] - 2026-12-12

### Bug Fixes

- fix(sonar): drop the committed test key and the backtracking locale regexes (#655)

## [0.63.1] - 2026-12-11

### Bug Fixes

- fix(deps): update dependency @ferrlabs/telemetry to ^0.6.5 (#656)

## [0.63.0] - 2026-12-09

### Features

- feat(site): publish the marketing site as a container image (#647)

## [0.62.15] - 2026-12-08

### Bug Fixes

- fix(desktop): ship the AppImage AppRun with mode 0755 so appimagetool accepts it (#640)

## [0.62.14] - 2026-12-08

### Bug Fixes

- fix(web): style the provider sign-in, zip download and retry buttons like the rest of the app (#613)
- fix(web): align the accounts page with the shell and remove its horizontal scroll (#612)

### Refactoring

- refactor(web): render inline icons from one component at 16 or 20 px with a single stroke width (#611)
- refactor(web): move the scrim, menu shadow, monospace stack and primary hover to tokens (#610)

## [0.62.13] - 2026-12-07

### Bug Fixes

- fix(site): keep the page and its language on skip link, query and fragment (#636)
- fix(site): render a not found page for unknown URLs (#637)

## [0.62.12] - 2026-12-05

### Bug Fixes

- fix(web): clear the three new Sonar violations (#625)

## [0.62.11] - 2026-12-05

### Bug Fixes

- fix(deps): update rust crate tray-icon to 0.28 (#619)

## [0.62.10] - 2026-12-05

### Bug Fixes

- fix(deps): update dependency @ferrlabs/telemetry to ^0.6.4 (#620)

## [0.62.9] - 2026-12-02

### Bug Fixes

- fix(site): bring light-theme accent text to AA and fix nav semantics (#603)
- fix(site): remove horizontal scroll at 320px and keep table descriptions readable on phones (#602)
- fix(site): render inline code in copy instead of literal backticks (#601)

## [0.62.8] - 2026-12-01

### Bug Fixes

- fix(deps): update rust crate gpui-kit to 0.12.0 (#592)

## [0.62.7] - 2026-12-01

### Bug Fixes

- fix(deps): update rust crate tray-icon to 0.27 (#505)

## [0.62.6] - 2026-11-29

### Bug Fixes

- fix(deps): update dependency @ferrlabs/telemetry to ^0.6.3 (#583)

## [0.62.5] - 2026-11-28

### Refactoring

- refactor(web): move French and site catalogs to JSON and share the account dialog base (#578)

## [0.62.4] - 2026-11-28

### Bug Fixes

- fix(web): resolve new Sonar violations with native table, fieldset and output elements (#577)

## [0.62.3] - 2026-11-28

### Bug Fixes

- fix(deps): update dependency @ferrlabs/telemetry to ^0.6.2 (#576)

## [0.62.2] - 2026-11-27

### Bug Fixes

- fix(api): close the browser sign-in approve race and tighten inputs (#574)

## [0.62.1] - 2026-11-27

### Bug Fixes

- fix(client): bind a synced folder to the account it syncs with (#566)

## [0.62.0] - 2026-11-27

### Features

- feat(api): add browser sign-in requests that end in an app password (#568)

## [0.61.2] - 2026-11-27

### Bug Fixes

- fix(app): build the Windows app for the graphical subsystem (#551)

## [0.61.1] - 2026-11-27

### Bug Fixes

- fix(app): embed the application icon in the Windows executable (#550)

## [0.61.0] - 2026-11-27

### Features

- feat(web): open a file through one table of openers, addressable by link (#543)

## [0.60.1] - 2026-11-27

### Bug Fixes

- fix(web): show translated sign-in errors and correct the French copy (#541)

## [0.60.0] - 2026-11-27

### Features

- feat(api): serve the web app with a Content-Security-Policy (#528)

## [0.59.0] - 2026-11-27

### Features

- feat(web): translate the web app into English and French (#531)

## [0.58.0] - 2026-11-27

### Features

- feat(api): answer a failed precondition with the current ETag (#529)

## [0.57.1] - 2026-11-27

### Bug Fixes

- fix(web): bring light-theme text and primary buttons up to WCAG AA contrast (#527)

## [0.57.0] - 2026-11-24

### Features

- feat(api): add a migrate command and stop migrating at startup (#499)

## [0.56.10] - 2026-11-24

### Bug Fixes

- fix(deps): update rust crate gpui-kit to 0.11.0 (#498)

## [0.56.9] - 2026-11-19

### Bug Fixes

- fix(deps): update dependency @ferrlabs/telemetry to ^0.6.1 (#479)

## [0.56.8] - 2026-11-18

### Bug Fixes

- fix(docker): pin corepack in the image build (#473)

## [0.56.7] - 2026-11-18

### Bug Fixes

- fix(deps): update rust crate jsonwebtoken to v12 (#458)

## [0.56.6] - 2026-11-17

### Bug Fixes

- fix(deps): update rust crate gpui-kit to 0.10.0 (#469)

## [0.56.5] - 2026-11-16

### Bug Fixes

- fix(deps): update dependency @ferrlabs/telemetry to ^0.5.1 (#465)

## [0.56.4] - 2026-11-14

### Refactoring

- refactor(telemetry): use @ferrlabs/telemetry (#450)

## [0.56.3] - 2026-11-12

### Bug Fixes

- fix(telemetry): fail closed on code and state keys and keep colliding redacted keys (#446)

## [0.56.2] - 2026-11-12

### Bug Fixes

- fix(deps): update dependency @grafana/faro-web-sdk to ~2.14.0 (#449)

## [0.56.1] - 2026-11-11

### Bug Fixes

- fix(telemetry): bring redaction to v6.27 (#443)

## [0.56.0] - 2026-11-11

### Features

- feat(telemetry): report site errors and keep the host when a query contains @ (#439)

## [0.55.2] - 2026-11-11

### Bug Fixes

- fix(desktop): load the key script from the workflow commit, not the tag (#440)

## [0.55.1] - 2026-11-10

### Bug Fixes

- fix(desktop): decrypt the tauri update key before cargo-packager signs (#438)

## [0.55.0] - 2026-11-10

### Features

- feat(web): report frontend errors and performance to Grafana Faro (#436)

## [0.54.0] - 2026-11-10

### Features

- feat(app): replace the Tauri shell with a native GPUI client (#428)

## [0.53.5] - 2026-11-10

### Bug Fixes

- fix: sonar security findings and quick wins (#430)

## [0.53.4] - 2026-11-03

### Bug Fixes

- fix(deps): bump source-map-js to 1.2.2 (#415)

## [0.53.3] - 2026-10-31

### Bug Fixes

- fix(deps): drop legacy rustls 0.21 stack and bump flagged crates (#403)

## [0.53.2] - 2026-10-25

### Bug Fixes

- fix(grants): stop serving folders granted by a disabled account (#386)

## [0.53.1] - 2026-10-25

### Bug Fixes

- fix(auth): revoke app passwords on password change and reset (#385)

## [0.53.0] - 2026-10-20

### Features

- feat(accounts): reset a forgotten password through a mailed link (#362)

## [0.52.0] - 2026-10-20

### Features

- feat(desktop): keep syncing in the background, several folders, resumed on launch (#361)

## [0.51.1] - 2026-10-16

### Bug Fixes

- fix(deps): update rustls to 0.23.46 for RUSTSEC-2026-0346 to 0349 (#350)

## [0.51.0] - 2026-10-14

### Features

- feat(accounts): let a provider-created account set a password and confirm leaving by its address (#344)

## [0.50.0] - 2026-10-14

### Features

- feat(accounts): let an account delete itself, handing its files to someone (#343)

## [0.49.0] - 2026-10-14

### Features

- feat(desktop): download a folder as a zip into the downloads folder (#339)

## [0.48.0] - 2026-10-11

### Features

- feat(sync): skip the remote walk while the tree fingerprint is unchanged (#325)

## [0.47.0] - 2026-10-11

### Features

- feat(api): download a folder as a zip, streamed (#324)

## [0.46.1] - 2026-10-11

### Bug Fixes

- fix(api): probe readiness concurrently, narrow the held-share lookup and drain before shutdown (#322)

## [0.46.0] - 2026-10-11

### Features

- feat(api): serve byte ranges and answer a current ETag with 304 (#321)

## [0.45.0] - 2026-10-11

### Features

- feat(api): readiness check, graceful shutdown and a token-gated metrics endpoint (#320)

## [0.44.1] - 2026-10-11

### Bug Fixes

- fix(accounts): fold a moved share into an overlapping one when an address is renamed (#319)

## [0.44.0] - 2026-10-11

### Features

- feat(web): sign in with the identity provider from the web app, the desktop and the CLI (#318)

## [0.43.0] - 2026-10-10

### Features

- feat(ops): document backups and add a check for blobs, counts and usage (#314)

## [0.42.2] - 2026-10-10

### Refactoring

- refactor(accounts): derive the hand-over folder name limit from the node name limit (#313)

## [0.42.1] - 2026-10-10

### Bug Fixes

- fix(accounts): cut the hand-over folder name by bytes, not characters (#312)

## [0.42.0] - 2026-10-10

### Features

- feat(accounts): edit your display name, change an address, reset a password from the server (#309)

## [0.41.0] - 2026-10-10

### Features

- feat(accounts): delete an account and release or hand over its files (#310)

## [0.40.1] - 2026-10-10

### Bug Fixes

- fix(client): a chunk size of zero means the default chunk (#308)

## [0.40.0] - 2026-10-10

### Features

- feat(web): upload in resumable chunks with progress, upload folders, stream downloads (#305)

## [0.39.1] - 2026-10-10

### Bug Fixes

- fix(client): clamp the chunk size and name the file when a chunk cannot be read (#306)

## [0.39.0] - 2026-10-10

### Features

- feat(client): upload large files in resumable chunks (#303)

## [0.38.1] - 2026-10-10

### Bug Fixes

- fix(sync): hold everything under a shelf folder that is not a share (#302)

## [0.38.0] - 2026-10-10

### Features

- feat(sync): create a new local folder on the server, empty or not (#301)

## [0.37.0] - 2026-10-10

### Features

- feat(web): create folders and search from the file manager (#300)

## [0.36.4] - 2026-10-10

### Refactoring

- refactor(auth): parse Basic credentials in auth with the base64 crate (#299)

## [0.36.3] - 2026-10-10

### Bug Fixes

- fix(sync): leave alone the names a local folder cannot hold (#298)

## [0.36.2] - 2026-10-10

### Bug Fixes

- fix(sync): leave the junk operating systems and editors drop out of the sync (#297)

## [0.36.1] - 2026-10-10

### Bug Fixes

- fix(sync): refuse an upload over a server version the pass never saw (#296)

## [0.36.0] - 2026-10-10

### Features

- feat(auth): revoke sessions on sign-out, password change and by an admin (#294)

## [0.35.1] - 2026-10-10

### Bug Fixes

- fix(api): check room and access before an upload reaches the disk (#293)

## [0.35.0] - 2026-10-06

### Features

- feat(app): keep the desktop signed in with an app password in the system keychain (#280)
- feat(cli): sign in with an app password for unattended sync (#279)

## [0.34.0] - 2026-10-06

### Features

- feat(auth): accept app passwords on the file and sync routes, never on account management (#278)

## [0.33.1] - 2026-10-06

### Bug Fixes

- fix(sync): bring down server changes while watching, with a pass on start and every minute (#275)

## [0.33.0] - 2026-10-03

### Features

- feat: call the product Stashden in the app, the site and the docs (#251)
- feat(desktop): ship as Stashden and replace an installed RoxyCloud instead of sitting beside it (#250)
- feat(cli): answer to stashden and STASHDEN_*, still reading ROXYCLOUD_* with a warning (#247)
- feat(sync): write state under the Stashden names and carry the old ones over (#246)

### Refactoring

- refactor: rename crates, modules, npm scope and build constants to Stashden (#248)

## [0.32.0] - 2026-09-25

### Features

- feat(desktop): upload from the file picker and from files dropped on the window (#206)
- feat(desktop): share by link and with other accounts (#205)
- feat(desktop): list, download and restore the versions of a file (#204)
- feat(desktop): the trash, and a harness that drives the client against the real API (#203)

## [0.31.2] - 2026-09-25

### Bug Fixes

- fix(desktop): let the window's CSP show image and PDF previews (#211)

## [0.31.1] - 2026-09-25

### Bug Fixes

- fix(desktop): let the window's CSP apply the app's styles (#210)

## [0.31.0] - 2026-09-24

### Features

- feat: empty the trash, and purge it after TRASH_RETENTION_DAYS (#201)

## [0.30.1] - 2026-09-24

### Bug Fixes

- fix(web): open folders under /files so none can collide with an app page (#199)

## [0.30.0] - 2026-09-24

### Features

- feat(web): list the trash and restore or delete what is in it (#197)

## [0.29.0] - 2026-09-24

### Features

- feat(web): list, download and restore the versions of a file (#192)
- feat(api): keep the previous versions of a file when it is overwritten (#191)

## [0.28.1] - 2026-09-24

### Bug Fixes

- fix(ci): run the S3 tests against RustFS now that MinIO images are gone (#195)

## [0.28.0] - 2026-09-22

### Features

- feat(app): sync a folder from the desktop app (#178)

## [0.27.0] - 2026-09-20

### Features

- feat(app): update the desktop app from its own menu (#161)
- feat(web): ask the desktop app which server to sign in to (#159)

## [0.26.0] - 2026-09-20

### Features

- feat(web): account administration for an administrator (#156)
- feat(web): mint and revoke app passwords from the account menu (#155)
- feat(web): an account menu in the header, with sign out and a password change (#154)

## [0.25.2] - 2026-09-20

### Bug Fixes

- fix(cli): state what a held path means without naming a permission (#148)

## [0.25.1] - 2026-09-19

### Bug Fixes

- fix(client): set a read-only conflict aside and still bring the owner's version down (#147)

## [0.25.0] - 2026-09-19

### Features

- feat(web): share with another account, and find what was shared under Shared with me (#144)
- feat(client): hold back what a share does not let the account change (#143)
- feat(dav): reach folders shared with the account over WebDAV (#142)
- feat(api): share a file or folder with another account on the instance (#141)

## [0.24.4] - 2026-09-18

### Bug Fixes

- fix(deps): update quick-xml to 0.42, whose names are str rather than bytes (#128)

## [0.24.3] - 2026-09-18

### Bug Fixes

- fix(deps): update rust crate base64 to 0.23 (#130)

## [0.24.2] - 2026-09-18

### Bug Fixes

- fix(deps): update rust crate sha2 to 0.11 (#131)

## [0.24.1] - 2026-09-17

### Bug Fixes

- fix(deps): update rustls to 0.23.45 (#127)

## [0.24.0] - 2026-09-17

### Features

- feat(api): resumable uploads (#107)

## [0.23.0] - 2026-09-07

### Features

- feat(auth): let an administrator unlock an account somebody shut out (#105)

### Bug Fixes

- fix(storage): sweep what an upload left staged and nobody came back for (#104)

## [0.22.0] - 2026-09-07

### Features

- feat(web): publish and open share links from the app (#103)

## [0.21.0] - 2026-09-07

### Features

- feat(storage): S3-compatible backend, and the trait it justifies (#100)

## [0.20.0] - 2026-09-06

### Features

- feat(api): search nodes by name (#94)

## [0.19.1] - 2026-09-06

### Bug Fixes

- fix(api): limit how fast a password may be guessed (#93)

## [0.19.0] - 2026-09-06

### Features

- feat(api): share a file or a folder by link (#90)

## [0.18.0] - 2026-09-06

### Features

- feat(api): user administration beyond the bootstrap account (#83)

## [0.17.0] - 2026-09-05

### Features

- feat(dav): real LOCK and UNLOCK, not a stub that always grants (#80)

## [0.16.0] - 2026-09-05

### Features

- feat(dav): the WebDAV methods clients need to mount a drive (#78)

## [0.15.1] - 2026-09-05

### Bug Fixes

- fix(deps): update rust crate getrandom to 0.4 (#79)

## [0.15.0] - 2026-09-04

### Features

- feat(auth): app passwords for WebDAV clients (#76)

## [0.14.1] - 2026-09-04

### Bug Fixes

- fix(api): user bytes never render on the app's origin (#75)

## [0.14.0] - 2026-09-04

### Features

- feat(api): serve the web app from the image (#73)

## [0.13.2] - 2026-09-04

### Bug Fixes

- fix(ci): label the image with the commit it was built from (#71)

## [0.13.1] - 2026-09-04

### Bug Fixes

- fix(deploy): put the chart version in step with the release (#69)

## [0.13.0] - 2026-09-04

### Features

- feat(client): remove a remote directory the user removed locally (#66)

## [0.12.0] - 2026-09-04

### Features

- feat(web): rename and move from the file browser (#65)

## [0.11.0] - 2026-09-04

### Features

- feat(api): collect orphaned blobs after a grace period (#64)

## [0.10.0] - 2026-09-04

### Features

- feat(api): restore and purge from the trash (#63)

## [0.9.5] - 2026-09-04

### Bug Fixes

- fix(api): cascade a trashed directory over its subtree (#61)

## [0.9.4] - 2026-09-04

### Bug Fixes

- fix(deps): update rust crate sqlx to 0.9 (#50)

## [0.9.3] - 2026-09-04

### Bug Fixes

- fix(deps): update rust crate jsonwebtoken to v11 (#7)

## [0.9.2] - 2026-09-04

### Bug Fixes

- fix(deps): update rust crate tower-http to 0.7 (#51)

## [0.9.1] - 2026-09-04

### Bug Fixes

- fix(api): answer 409 when a concurrent write takes the name (#60)

## [0.9.0] - 2026-09-04

### Features

- feat(api): rename and move nodes (#57)

## [0.8.0] - 2026-09-03

### Features

- feat(web): hide what a reader cannot do (#53)

## [0.7.0] - 2026-09-03

### Features

- feat(auth): give an account a role, and refuse a reader that writes (#52)

## [0.6.0] - 2026-09-03

### Features

- feat(web): open a file instead of downloading it (#46)

## [0.5.0] - 2026-09-03

### Features

- feat(web): a file manager, not a list (#45)

## [0.4.1] - 2026-09-03

### Bug Fixes

- fix(api): let the root node keep its empty name (#42)

## [0.4.0] - 2026-09-03

### Features

- feat(client): watch the folder and sync as it changes (#41)

## [0.3.0] - 2026-09-03

### Features

- feat(client): reconcile a local folder against the server (#39)

## [0.2.3] - 2026-09-03

### Bug Fixes

- fix: outline the cloud mark (#37)

## [0.2.2] - 2026-09-03

### Bug Fixes

- fix: use a plain cloud as the mark (#36)

## [0.2.1] - 2026-09-03

### Bug Fixes

- fix: redraw the crab claws as pincers (#35)

## [0.2.0] - 2026-09-03

### Features

- feat(site): the marketing and documentation site (#30)
- feat: add the RoxyCloud server, client, CLI and desktop shell

### Bug Fixes

- fix(deploy): serve the real binary and own the blob volume

### Refactoring

- refactor(web): move the web app from React to Angular (#29)
