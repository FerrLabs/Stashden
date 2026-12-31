# Install

Run Stashden on your own machine with Docker Compose, or on Kubernetes with the Helm chart. One container serves the web app, the REST API and WebDAV, and it needs a Postgres database and a place to keep the files.

## What you need

- Postgres 15 or later. The compose file brings its own, the chart does not.
- A `JWT_SECRET`, which signs the session tokens. Generate one with `openssl rand -hex 32`. The server
  warns at startup when it is shorter than 32 characters.
- An email address and a password of at least 12 characters for the first administrator.
- For anything beyond a trial, a host name with TLS in front of the server. See
  [TLS and a reverse proxy](reverse-proxy-and-tls.md).

## Docker Compose

The compose file runs Postgres, a one-shot `migrate` service and the server, and builds the image from the
checkout. Clone the repository and put the settings in `deploy/.env`:

```bash
git clone https://github.com/FerrLabs/Stashden.git
cd Stashden/deploy

cat > .env <<EOF
POSTGRES_PASSWORD=$(openssl rand -hex 32)
JWT_SECRET=$(openssl rand -hex 32)
BOOTSTRAP_ADMIN_EMAIL=you@example.com
BOOTSTRAP_ADMIN_PASSWORD=$(openssl rand -hex 16)
EOF
chmod 600 .env

docker compose up -d --build
```

Open `http://localhost:3001` and sign in with the address and password from `.env`.
[First login and accounts](first-login-and-accounts.md) takes it from there.

`POSTGRES_PASSWORD` ends up inside a connection URL, so keep it to letters and digits. Postgres only reads
it when it creates the database: changing it later in `.env` alone locks the server out.

The compose file reads these variables:

| Variable | Required | Purpose |
|---|---|---|
| `POSTGRES_PASSWORD` | yes | Password of the bundled database |
| `JWT_SECRET` | yes | Signs session tokens |
| `BOOTSTRAP_ADMIN_EMAIL` | no | First administrator, created while there are no accounts |
| `BOOTSTRAP_ADMIN_PASSWORD` | no | Its password |
| `SMTP_URL`, `MAIL_FROM`, `PUBLIC_URL` | no | Password reset by mail, all three together |

Files are kept in the `blobs` volume and the database in the `db` volume. The database, its user and the
path inside the container are still called `roxycloud`, the former name of the project.

### Settings the compose file does not pass

Any other variable from [Configuration](#configuration) has to reach the container through an override
file. Create `deploy/docker-compose.override.yml`:

```yaml
services:
  api:
    environment:
      TRASH_RETENTION_DAYS: "30"
      DEFAULT_QUOTA_BYTES: "53687091200"
```

Then run `docker compose up -d` again from `deploy/`.

Compose loads the override on its own only when you give no `-f`. The other guides use
`docker compose -f deploy/docker-compose.yml` from the root of the repository. With an override, run the same
commands from `deploy/` without `-f`, or name both files:

```bash
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.override.yml up -d
```

### Use the published image

Releases are published to `ghcr.io/ferrlabs/stashden-api` for amd64 and arm64, tagged with the exact version,
the minor version and `latest`. To run one instead of building, pin it in the override file. `!reset` needs
Compose 2.24.4 or later:

```yaml
services:
  migrate:
    image: ghcr.io/ferrlabs/stashden-api:0.65.0
    build: !reset null
  api:
    image: ghcr.io/ferrlabs/stashden-api:0.65.0
```

Start it with `docker compose up -d`, without `--build`. Keep both services on the same version.

## Kubernetes with Helm

The chart deploys the server with a volume for the files and an optional ingress. It does not run Postgres:
point it at a database you already have.

```yaml
# values.yaml
database:
  url: postgres://stashden:password@postgres/stashden
jwt:
  secret: paste-the-output-of-openssl-rand-hex-32
bootstrapAdmin:
  email: you@example.com
  password: at-least-twelve-characters
persistence:
  size: 100Gi
ingress:
  enabled: true
  className: nginx
  host: files.example.com
  tls:
    enabled: true
    secretName: stashden-tls
```

```bash
helm install stashden oci://ghcr.io/ferrlabs/charts/stashden --version 0.65.0 -f values.yaml
```

An ingress controller usually needs annotations before it lets large uploads through.
[TLS and a reverse proxy](reverse-proxy-and-tls.md#kubernetes) has the ones for ingress-nginx.

The values you are most likely to set:

| Value | Default | Purpose |
|---|---|---|
| `database.url` | none | Connection string, required unless `database.existingSecret` is set |
| `database.existingSecret`, `database.existingSecretKey` | none, `database-url` | Read it from a Secret you manage |
| `jwt.secret` | none | Required unless `jwt.existingSecret` is set |
| `jwt.existingSecret`, `jwt.existingSecretKey` | none, `jwt-secret` | Read it from a Secret you manage |
| `migration.existingSecret`, `migration.existingSecretKey` | none, `database-url` | Separate connection string for the migrations |
| `bootstrapAdmin.email`, `bootstrapAdmin.password` | none | First administrator, created while there are no accounts |
| `persistence.size` | `20Gi` | Size of the volume for the files |
| `persistence.storageClass` | cluster default | Its storage class |
| `persistence.existingClaim` | none | Use a claim you already have |
| `persistence.retain` | `true` | Keep the volume when the release is uninstalled |
| `config.defaultQuotaBytes` | 10 GiB | Storage each account gets |
| `config.sessionTtlSeconds` | 12 hours | How long a sign-in lasts |

The [chart README](https://github.com/FerrLabs/Stashden/blob/main/deploy/helm/stashden/README.md) lists the
rest.

Three limits of the chart as it is today:

- It has no value for the `OIDC_*`, `SMTP_URL`, `MAIL_FROM`, `PUBLIC_URL`, `TRASH_RETENTION_DAYS`,
  `VERSIONS_KEPT` and `METRICS_TOKEN` settings.
- `blobs.backend: s3` does not start. The server requires `UPLOAD_ROOT` with S3 and the chart does not set
  it. Use the default local volume.
- With the local volume it runs one replica, and refuses to render with more.

## Database migrations

The server never changes the database schema. A separate command, `stashden-api migrate`, applies the
migrations and exits. The server refuses to start while any are pending, and names them.

- With Compose, the `migrate` service runs before the server.
- With Helm, an init container runs it before the server.
- With a setup of your own, run it before each start of a new version:

```bash
docker run --rm -e DATABASE_URL='postgres://stashden:password@postgres/stashden' \
  ghcr.io/ferrlabs/stashden-api:0.65.0 migrate
```

It reads only `DATABASE_URL`, and that role has to own the schema. The server can use a second role limited to
reading and writing rows. [Upgrading](upgrading.md) has the routine for a new release.

## Health checks

| Path | Answers | Use it for |
|---|---|---|
| `/health` | 200 while the process is up, without touching anything else | Liveness |
| `/ready` | 200 when Postgres and the file store answer, 503 when one does not | Readiness, monitoring |
| `/metrics` | Prometheus text, only when `METRICS_TOKEN` is set, with that token as a bearer token | Metrics |

```bash
curl http://localhost:3001/ready
```

```json
{"blobs":true,"database":true,"status":"ok"}
```

The compose file and the chart already use them. When something does not come up, start with the logs:
`docker compose logs migrate api`.

## Configuration

The server is configured by environment variables only.

| Variable | Default | Purpose |
|---|---|---|
| `DATABASE_URL` | required | Postgres connection string |
| `JWT_SECRET` | required | Signs session tokens. Changing it signs everyone out |
| `PORT` | `3001` | Port to listen on |
| `BOOTSTRAP_ADMIN_EMAIL`, `BOOTSTRAP_ADMIN_PASSWORD` | none | First administrator, created while there are no accounts |
| `DEFAULT_QUOTA_BYTES` | 10 GiB | Storage an account gets until an administrator sets its quota |
| `VERSIONS_KEPT` | `10` | Previous versions kept per file, `0` keeps none |
| `TRASH_RETENTION_DAYS` | `0` | Days before the trash is deleted for good, `0` keeps it until someone empties it |
| `SESSION_TTL_SECONDS` | 12 hours | How long a sign-in lasts |
| `OIDC_ISSUER`, `OIDC_CLIENT_ID`, `OIDC_CLIENT_SECRET`, `OIDC_REDIRECT_URL` | none | [Identity provider](first-login-and-accounts.md#sign-in-with-an-identity-provider), all four together |
| `OIDC_CREATE_ACCOUNTS` | `false` | Create an account at the first provider sign-in |
| `SMTP_URL` | none | Mail server for password resets, `smtps://user:pass@host` or `smtp://host:25` |
| `MAIL_FROM`, `PUBLIC_URL` | none | Sender, and address of the web app used in the mail. Required with `SMTP_URL` |
| `BLOB_BACKEND` | `local` | `local` or `s3` |
| `BLOB_ROOT` | `./data`, `/var/lib/roxycloud` in the image | Directory for the files, with `local` |
| `UPLOAD_ROOT` | `uploads` inside `BLOB_ROOT` | Scratch space for uploads in progress. Required with `s3` |
| `BLOB_SWEEP_INTERVAL_SECONDS` | 1 hour | How often unused file data is collected, `0` turns it off |
| `BLOB_GRACE_PERIOD_SECONDS` | 24 hours | How long unused file data is kept before that |
| `METRICS_TOKEN` | none | Turns on `/metrics` |
| `WEB_ROOT` | none, set in the image | Directory of the web app to serve |
| `CORS_ALLOWED_ORIGINS` | none | Comma-separated origins, only when the web app is hosted elsewhere |

`TRASH_RETENTION_DAYS` needs the sweep: the server refuses to start with a retention and
`BLOB_SWEEP_INTERVAL_SECONDS=0`.

### Files in S3

Any S3-compatible store works in place of the local directory. In the compose override:

```yaml
services:
  api:
    environment:
      BLOB_BACKEND: s3
      S3_BUCKET: stashden
      S3_ENDPOINT: https://s3.example.com
      S3_REGION: us-east-1
      S3_ACCESS_KEY_ID: your-key
      S3_SECRET_ACCESS_KEY: your-secret
      UPLOAD_ROOT: /var/lib/roxycloud/uploads
```

Leave `S3_ENDPOINT` out for AWS, and both keys out to use the credentials the environment provides.
`S3_PREFIX` shares a bucket with something else. Choose the backend before storing anything: nothing moves
existing files from one to the other.

## Next steps

- [First login and accounts](first-login-and-accounts.md)
- [TLS and a reverse proxy](reverse-proxy-and-tls.md)
- [Backing up and restoring](backup-and-restore.md)
- [WebDAV and clients](webdav-and-clients.md)
