use bytes::Bytes;
use stashden_core::blob::BlobHash;

use super::*;
use crate::storage::fake_s3::FakeS3;

pub(crate) async fn offline(oidc: Option<OidcConfig>) -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("tempdir");
    let state = AppState {
        db: sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(std::time::Duration::from_millis(500))
            .connect_lazy("postgres://nobody@127.0.0.1:1/none")
            .expect("lazy pool"),
        blobs: Arc::new(
            LocalBlobStore::open(dir.path().join("blobs"))
                .await
                .expect("blobs"),
        ),
        sessions: Arc::new(
            Sessions::new(
                "a-secret-long-enough-for-the-test",
                chrono::Duration::hours(1),
            )
            .expect("sessions"),
        ),
        staging: Arc::new(
            crate::uploads::Staging::open(dir.path().join("uploads"))
                .await
                .expect("staging"),
        ),
        decoders: Arc::new(tokio::sync::Semaphore::new(1)),
        oidc: oidc.map(Arc::new),
        http: reqwest::Client::new(),
        default_quota_bytes: 0,
        versions_kept: 0,
        trash_retention: None,
        metrics: Arc::new(crate::metrics::Metrics::default()),
        metrics_token: None,
        mail: None,
    };
    (state, dir)
}

fn upload_of(bytes: &'static [u8]) -> crate::storage::Upload {
    crate::storage::upload(futures::stream::iter(vec![Ok::<_, std::io::Error>(
        Bytes::from_static(bytes),
    )]))
}

fn s3_config(endpoint: &str, prefix: &str) -> S3Config {
    S3Config {
        bucket: "files".to_owned(),
        region: Some("eu-west-1".to_owned()),
        endpoint: Some(endpoint.to_owned()),
        prefix: prefix.to_owned(),
        access_key_id: Some("key".to_owned()),
        secret_access_key: Some("secret".to_owned()),
    }
}

#[tokio::test]
async fn a_local_backend_opens_a_store_that_round_trips() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().join("nested").join("blobs");

    let store = open_blobs(&BlobBackend::Local { root: root.clone() })
        .await
        .expect("opens");
    let written = store.write(upload_of(b"payload")).await.expect("write");
    store.settle(&written).await.expect("settle");

    assert_eq!(written.hash, BlobHash::from(blake3::hash(b"payload")));
    assert!(root.is_dir(), "the root is created on open");
}

#[tokio::test]
async fn a_local_root_that_cannot_be_created_names_the_path() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = dir.path().join("occupied");
    std::fs::write(&file, b"a file where a directory should be").expect("file");

    let outcome = open_blobs(&BlobBackend::Local {
        root: file.join("blobs"),
    })
    .await;

    let err = outcome.err().expect("a store cannot open under a file");
    assert!(
        format!("{err:#}").contains(&file.display().to_string()),
        "{err:#}"
    );
}

#[tokio::test]
async fn an_s3_backend_addresses_the_bucket_path_style_under_its_prefix() {
    let fake = FakeS3::start().await;
    fake.create_bucket("files");

    let store = open_blobs(&BlobBackend::S3(s3_config(&fake.endpoint, "team/archive/")))
        .await
        .expect("opens");
    let written = store.write(upload_of(b"payload")).await.expect("write");

    let keys = fake.keys("files");
    assert_eq!(keys.len(), 1, "{keys:?}");
    assert!(keys[0].starts_with("team/archive/"), "{keys:?}");
    assert!(keys[0].ends_with(&written.hash.to_string()), "{keys:?}");
    assert!(store.ping().await.is_ok());
}

#[tokio::test]
async fn an_s3_backend_pointed_at_a_missing_bucket_fails_its_ping() {
    let fake = FakeS3::start().await;

    let store = open_s3(&s3_config(&fake.endpoint, "")).await;

    assert!(store.ping().await.is_err());
}
