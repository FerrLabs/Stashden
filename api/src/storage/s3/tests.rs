use std::time::Duration;

use bytes::Bytes;
use tokio::io::AsyncReadExt;

use super::{LARGEST_SINGLE_COPY, PART_SIZE, S3BlobStore};
use crate::storage::tests::{S3Fixture, fake_store, stream_of, stream_of_size};
use crate::storage::{BlobStore, StorageError, upload};
use stashden_core::blob::BlobHash;

const HOUR: Duration = Duration::from_secs(3600);

fn fake(fixture: &S3Fixture) -> &crate::storage::fake_s3::FakeS3 {
    fixture.fake.as_ref().expect("a fake object store")
}

async fn slurp(store: &S3BlobStore, hash: BlobHash) -> Vec<u8> {
    let mut buf = Vec::new();
    store
        .read(hash)
        .await
        .expect("read")
        .read_to_end(&mut buf)
        .await
        .expect("read to end");
    buf
}

fn failing_after(bytes: usize) -> crate::storage::Upload {
    upload(futures::stream::iter(vec![
        Ok(Bytes::from(vec![b'x'; bytes])),
        Err(std::io::Error::other("connection reset")),
    ]))
}

#[test]
fn a_prefix_is_normalised_to_one_trailing_slash() {
    let client = aws_sdk_s3::Client::from_conf(aws_sdk_s3::Config::builder().build());
    let hash = BlobHash::from(blake3::hash(b"x"));

    let plain = S3BlobStore::new(client.clone(), "b".to_owned(), "a/b").key_for(hash);
    let slashed = S3BlobStore::new(client.clone(), "b".to_owned(), "a/b///").key_for(hash);
    let none = S3BlobStore::new(client, "b".to_owned(), "").key_for(hash);

    assert_eq!(plain, slashed);
    assert!(
        plain.starts_with("a/b/") && !plain.starts_with("a/b//"),
        "{plain}"
    );
    assert!(
        !none.starts_with('/'),
        "an empty prefix must not root the key at a slash: {none}"
    );
}

#[tokio::test]
async fn a_small_write_is_a_single_request_not_a_multipart() {
    let fixture = fake_store().await;

    let written = fixture
        .store
        .write(stream_of(&[b"tiny"]))
        .await
        .expect("write");

    let fake = fake(&fixture);
    assert_eq!(fake.count("put_object"), 1);
    assert_eq!(fake.count("create_multipart_upload"), 0);
    assert_eq!(slurp(&fixture.store, written.hash).await, b"tiny");
}

#[tokio::test]
async fn a_payload_past_one_part_is_sent_as_ordered_parts() {
    let fixture = fake_store().await;
    let size = PART_SIZE + 1024;

    let written = fixture
        .store
        .write(stream_of_size(size))
        .await
        .expect("write");

    let fake = fake(&fixture);
    assert_eq!(fake.count("create_multipart_upload"), 1);
    assert_eq!(fake.count("upload_part"), 2);
    assert_eq!(fake.count("complete_multipart_upload"), 1);
    assert_eq!(written.size, size as u64);
    assert_eq!(slurp(&fixture.store, written.hash).await.len(), size);
    assert_eq!(fake.pending_uploads(&fixture.bucket), 0);
}

#[tokio::test]
async fn a_payload_that_divides_into_whole_parts_sends_no_empty_trailing_part() {
    let fixture = fake_store().await;

    let written = fixture
        .store
        .write(stream_of_size(PART_SIZE * 2))
        .await
        .expect("write");

    let fake = fake(&fixture);
    assert_eq!(
        fake.count("upload_part"),
        2,
        "S3 refuses a zero-length part, so a third request here fails every exact multiple"
    );
    assert_eq!(
        slurp(&fixture.store, written.hash).await.len(),
        PART_SIZE * 2
    );
}

#[tokio::test]
async fn a_failed_put_surfaces_the_stores_message_and_leaves_nothing() {
    let fixture = fake_store().await;
    fake(&fixture).break_operation("put_object");

    let outcome = fixture.store.write(stream_of(&[b"doomed"])).await;

    match outcome {
        Err(StorageError::Remote(detail)) => {
            assert!(detail.contains("broken on purpose"), "{detail}");
        }
        other => panic!("expected a remote failure, got {other:?}"),
    }
    assert_eq!(fake(&fixture).keys(&fixture.bucket), Vec::<String>::new());
}

#[tokio::test]
async fn a_failed_complete_aborts_the_upload_and_removes_the_staging_key() {
    let fixture = fake_store().await;
    fake(&fixture).break_operation("complete_multipart_upload");

    let outcome = fixture.store.write(stream_of_size(PART_SIZE + 1)).await;

    assert!(matches!(outcome, Err(StorageError::Remote(_))));
    assert_eq!(fake(&fixture).count("abort_multipart_upload"), 1);
    assert_eq!(
        fake(&fixture).pending_uploads(&fixture.bucket),
        0,
        "a multipart nobody aborts keeps being billed"
    );
}

#[tokio::test]
async fn a_failed_part_aborts_the_upload() {
    let fixture = fake_store().await;
    fake(&fixture).break_operation("upload_part");

    let outcome = fixture.store.write(stream_of_size(PART_SIZE + 1)).await;

    assert!(matches!(outcome, Err(StorageError::Remote(_))));
    assert_eq!(fake(&fixture).pending_uploads(&fixture.bucket), 0);
}

#[tokio::test]
async fn a_failure_to_start_the_upload_is_reported_and_nothing_is_aborted() {
    let fixture = fake_store().await;
    fake(&fixture).break_operation("create_multipart_upload");

    let outcome = fixture.store.write(stream_of_size(PART_SIZE + 1)).await;

    assert!(matches!(outcome, Err(StorageError::Remote(_))));
    assert_eq!(fake(&fixture).count("abort_multipart_upload"), 0);
}

#[tokio::test]
async fn a_stream_that_dies_after_a_part_aborts_the_multipart() {
    let fixture = fake_store().await;

    let outcome = fixture.store.write(failing_after(PART_SIZE + 10)).await;

    assert!(matches!(outcome, Err(StorageError::Upstream(_))));
    assert_eq!(fake(&fixture).count("abort_multipart_upload"), 1);
    assert_eq!(fake(&fixture).pending_uploads(&fixture.bucket), 0);
    assert_eq!(fake(&fixture).keys(&fixture.bucket), Vec::<String>::new());
}

#[tokio::test]
async fn a_failed_copy_still_clears_the_staging_object() {
    let fixture = fake_store().await;
    fake(&fixture).break_operation("copy_object");

    let outcome = fixture.store.write(stream_of(&[b"stranded"])).await;

    assert!(matches!(outcome, Err(StorageError::Remote(_))));
    assert!(
        fake(&fixture).keys(&fixture.bucket).is_empty(),
        "a copy that failed would otherwise leave a staging object nobody can name"
    );
}

#[tokio::test]
async fn a_failed_existence_check_fails_the_write_instead_of_assuming_absent() {
    let fixture = fake_store().await;
    fake(&fixture).break_operation("head_object");

    let outcome = fixture.store.write(stream_of(&[b"unknown"])).await;

    assert!(matches!(outcome, Err(StorageError::Remote(_))));
    assert_eq!(fake(&fixture).count("copy_object"), 0);
}

#[tokio::test]
async fn a_range_read_returns_exactly_the_requested_bytes() {
    let fixture = fake_store().await;
    let written = fixture
        .store
        .write(stream_of(&[b"0123456789"]))
        .await
        .expect("write");

    let mut buf = Vec::new();
    fixture
        .store
        .read_range(written.hash, 2, 5)
        .await
        .expect("range")
        .read_to_end(&mut buf)
        .await
        .expect("read");

    assert_eq!(buf, b"2345");
}

#[tokio::test]
async fn a_range_read_of_an_absent_blob_is_not_found() {
    let fixture = fake_store().await;
    let missing = BlobHash::from(blake3::hash(b"nothing here"));

    assert!(matches!(
        fixture.store.read_range(missing, 0, 3).await,
        Err(StorageError::NotFound(hash)) if hash == missing
    ));
}

#[tokio::test]
async fn a_read_the_store_refuses_is_remote_not_missing() {
    let fixture = fake_store().await;
    let hash = BlobHash::from(blake3::hash(b"anything"));
    fake(&fixture).break_operation("get_object");

    assert!(matches!(
        fixture.store.read(hash).await,
        Err(StorageError::Remote(_))
    ));
    assert!(matches!(
        fixture.store.read_range(hash, 0, 1).await,
        Err(StorageError::Remote(_))
    ));
}

#[tokio::test]
async fn a_delete_the_store_refuses_is_reported_and_the_blob_stays() {
    let fixture = fake_store().await;
    let written = fixture
        .store
        .write(stream_of(&[b"keep me"]))
        .await
        .expect("write");
    fake(&fixture).break_operation("delete_object");

    assert!(matches!(
        fixture.store.remove(written.hash).await,
        Err(StorageError::Remote(_))
    ));
    assert!(fixture.store.read(written.hash).await.is_ok());
}

#[tokio::test]
async fn a_blob_older_than_the_grace_is_not_recent_and_an_unanswered_head_is() {
    let fixture = fake_store().await;
    let written = fixture
        .store
        .write(stream_of(&[b"aging"]))
        .await
        .expect("write");

    assert!(fixture.store.written_within(written.hash, HOUR).await);

    fake(&fixture).age_everything(Duration::from_secs(2 * 3600));
    assert!(!fixture.store.written_within(written.hash, HOUR).await);

    fake(&fixture).break_operation("head_object");
    assert!(
        fixture.store.written_within(written.hash, HOUR).await,
        "not being able to tell must read as recent, or a collector deletes live bytes"
    );
}

#[tokio::test]
async fn ping_reports_a_reachable_bucket_and_a_broken_one() {
    let fixture = fake_store().await;
    assert!(fixture.store.ping().await.is_ok());

    fake(&fixture).break_operation("head_bucket");
    assert!(matches!(
        fixture.store.ping().await,
        Err(StorageError::Remote(_))
    ));
}

#[tokio::test]
async fn ping_fails_when_the_bucket_does_not_exist() {
    let fixture = fake_store().await;
    let elsewhere = S3BlobStore::new(
        fixture.client.clone(),
        "no-such-bucket".to_owned(),
        &fixture.prefix,
    );

    assert!(elsewhere.ping().await.is_err());
}

async fn stage_orphan_objects(fixture: &S3Fixture, count: usize) {
    for index in 0..count {
        fixture
            .client
            .put_object()
            .bucket(&fixture.bucket)
            .key(format!("{}tmp/orphan-{index}", fixture.prefix))
            .body(aws_sdk_s3::primitives::ByteStream::from_static(b"staged"))
            .send()
            .await
            .expect("staging");
    }
}

async fn start_orphan_uploads(fixture: &S3Fixture, prefix: &str, count: usize) {
    for index in 0..count {
        fixture
            .client
            .create_multipart_upload()
            .bucket(&fixture.bucket)
            .key(format!("{prefix}tmp/orphan-{index}"))
            .send()
            .await
            .expect("starting an upload");
    }
}

#[tokio::test]
async fn a_sweep_follows_every_page_of_staging_objects() {
    let fixture = fake_store().await;
    stage_orphan_objects(&fixture, 5).await;
    fake(&fixture).age_everything(Duration::from_secs(2 * 3600));

    let cleared = fixture.store.sweep_staged(HOUR).await.expect("sweep");

    assert_eq!(
        cleared, 5,
        "a sweep that stops at the first page leaves the rest billed"
    );
    assert_eq!(fake(&fixture).keys(&fixture.bucket), Vec::<String>::new());
}

#[tokio::test]
async fn a_sweep_keeps_staging_objects_inside_the_grace() {
    let fixture = fake_store().await;
    stage_orphan_objects(&fixture, 3).await;

    let cleared = fixture.store.sweep_staged(HOUR).await.expect("sweep");

    assert_eq!(cleared, 0);
    assert_eq!(fake(&fixture).keys(&fixture.bucket).len(), 3);
}

#[tokio::test]
async fn a_sweep_does_not_count_a_delete_the_store_refused() {
    let fixture = fake_store().await;
    stage_orphan_objects(&fixture, 2).await;
    fake(&fixture).age_everything(Duration::from_secs(2 * 3600));
    fake(&fixture).break_operation("delete_object");

    let cleared = fixture.store.sweep_staged(HOUR).await.expect("sweep");

    assert_eq!(
        cleared, 0,
        "reporting bytes as cleared while they are still there and billed is worse than reporting nothing"
    );
}

#[tokio::test]
async fn a_sweep_follows_every_page_of_unfinished_uploads() {
    let fixture = fake_store().await;
    start_orphan_uploads(&fixture, &fixture.prefix, 5).await;
    fake(&fixture).age_everything(Duration::from_secs(2 * 3600));

    let cleared = fixture.store.sweep_staged(HOUR).await.expect("sweep");

    assert_eq!(cleared, 5);
    assert_eq!(fake(&fixture).pending_uploads(&fixture.bucket), 0);
}

#[tokio::test]
async fn a_sweep_leaves_uploads_under_somebody_elses_prefix() {
    let fixture = fake_store().await;
    start_orphan_uploads(&fixture, "someone-else/", 1).await;
    start_orphan_uploads(&fixture, &fixture.prefix, 1).await;
    fake(&fixture).age_everything(Duration::from_secs(2 * 3600));

    let cleared = fixture.store.sweep_staged(HOUR).await.expect("sweep");

    assert_eq!(cleared, 1);
    assert_eq!(fake(&fixture).pending_uploads(&fixture.bucket), 1);
}

#[tokio::test]
async fn a_sweep_keeps_an_upload_still_inside_the_grace() {
    let fixture = fake_store().await;
    start_orphan_uploads(&fixture, &fixture.prefix, 1).await;

    let cleared = fixture.store.sweep_staged(HOUR).await.expect("sweep");

    assert_eq!(cleared, 0);
    assert_eq!(fake(&fixture).pending_uploads(&fixture.bucket), 1);
}

#[tokio::test]
async fn a_sweep_reports_a_listing_the_store_refused() {
    let fixture = fake_store().await;

    fake(&fixture).break_operation("list_objects");
    assert!(matches!(
        fixture.store.sweep_staged(HOUR).await,
        Err(StorageError::Remote(_))
    ));

    let other = fake_store().await;
    fake(&other).break_operation("list_multipart_uploads");
    assert!(matches!(
        other.store.sweep_staged(HOUR).await,
        Err(StorageError::Remote(_))
    ));
}

#[tokio::test]
async fn a_copy_past_the_single_request_limit_goes_in_contiguous_ranges() {
    let fixture = fake_store().await;
    let from = format!("{}tmp/source", fixture.prefix);
    let to = format!("{}ab/cd/destination", fixture.prefix);
    let size = LARGEST_SINGLE_COPY * 2 + 7;

    fixture.store.copy(&from, &to, size).await.expect("copy");

    let span = LARGEST_SINGLE_COPY;
    assert_eq!(
        fake(&fixture).copy_ranges(),
        vec![
            format!("bytes=0-{}", span - 1),
            format!("bytes={span}-{}", span * 2 - 1),
            format!("bytes={}-{}", span * 2, span * 2 + 6),
        ],
        "a gap or an overlap here corrupts the blob silently"
    );
    assert_eq!(fake(&fixture).count("complete_multipart_upload"), 1);
    assert_eq!(fake(&fixture).pending_uploads(&fixture.bucket), 0);
}

#[tokio::test]
async fn a_copy_of_exactly_the_limit_is_still_one_request() {
    let fixture = fake_store().await;
    let from = format!("{}tmp/source", fixture.prefix);
    let to = format!("{}ab/cd/destination", fixture.prefix);
    fixture
        .client
        .put_object()
        .bucket(&fixture.bucket)
        .key(&from)
        .body(aws_sdk_s3::primitives::ByteStream::from_static(b"source"))
        .send()
        .await
        .expect("source");

    fixture
        .store
        .copy(&from, &to, LARGEST_SINGLE_COPY)
        .await
        .expect("copy");

    assert_eq!(fake(&fixture).count("copy_object"), 1);
    assert_eq!(fake(&fixture).count("upload_part_copy"), 0);
    assert_eq!(
        fake(&fixture).object(&fixture.bucket, &to),
        Some(Bytes::from_static(b"source"))
    );
}

#[tokio::test]
async fn a_failed_part_copy_aborts_the_upload_and_spares_the_destination() {
    let fixture = fake_store().await;
    let from = format!("{}tmp/source", fixture.prefix);
    let to = format!("{}ab/cd/destination", fixture.prefix);
    fixture
        .client
        .put_object()
        .bucket(&fixture.bucket)
        .key(&to)
        .body(aws_sdk_s3::primitives::ByteStream::from_static(
            b"placed by another writer",
        ))
        .send()
        .await
        .expect("destination");
    fake(&fixture).break_operation("upload_part_copy");

    let outcome = fixture
        .store
        .copy(&from, &to, LARGEST_SINGLE_COPY + 1)
        .await;

    assert!(matches!(outcome, Err(StorageError::Remote(_))));
    assert_eq!(fake(&fixture).pending_uploads(&fixture.bucket), 0);
    assert_eq!(
        fake(&fixture).object(&fixture.bucket, &to),
        Some(Bytes::from_static(b"placed by another writer")),
        "only the upload is aborted, never the key another writer may have filled"
    );
}
