use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use stashden_core::grant::Access;

use crate::fake::{Reply, Request, Server};
use crate::remote::{Remote, RemoteError};
use crate::remote_tests::{NODE, call, calls};
use crate::sync::held::Held;
use crate::sync::path::RelPath;
use crate::sync::snapshot::Entry;
use crate::sync::transport::{Expect, Transport};

const UPLOAD: &str = "00000000-0000-0000-0000-0000000000aa";

struct Scratch(PathBuf);

impl std::ops::Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> Scratch {
    let directory =
        std::env::temp_dir().join(format!("stashden-transfer-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("scratch directory");
    Scratch(directory)
}

fn node(name: &str, kind: &str, size: i64) -> String {
    format!(
        r#"{{"id":"00000000-0000-0000-0000-000000000001","owner_id":"00000000-0000-0000-0000-000000000002","parent_id":null,"name":"{name}","kind":"{kind}","size":{size},"etag":"\"{name}\"","created_at":"2024-01-01T00:00:00Z","updated_at":"2024-01-01T00:00:00Z"}}"#
    )
}

fn remote_to(server: &Server) -> Remote {
    Remote::new(&server.url, "tok").expect("client")
}

fn rel(path: &str) -> RelPath {
    RelPath::parse(path).expect("a valid path")
}

fn progress(received: usize) -> Reply {
    Reply::json(
        200,
        &format!(r#"{{"id":"{UPLOAD}","received":{received}}}"#),
    )
}

#[tokio::test]
async fn a_small_upload_is_one_put_that_must_not_overwrite_when_nothing_was_expected_there() {
    let directory = scratch("put-absent");
    let source = directory.join("a.txt");
    std::fs::write(&source, b"hello").expect("source");
    let server = Server::start(|_| Reply::json(200, NODE)).await;
    let remote = remote_to(&server);

    remote
        .upload_from(&rel("docs/a.txt"), &source, &Expect::Absent)
        .await
        .expect("uploaded");

    let seen = &server.requests()[0];
    assert_eq!(
        (seen.method.as_str(), seen.target.as_str()),
        ("PUT", "/v1/files/docs/a.txt")
    );
    assert_eq!(seen.header("if-none-match"), Some("*"));
    assert_eq!(seen.header("if-match"), None);
    assert_eq!(seen.body, b"hello");
}

#[tokio::test]
async fn an_upload_over_a_known_version_carries_its_etag_and_a_stale_one_is_reported() {
    let directory = scratch("put-etag");
    let source = directory.join("a.txt");
    std::fs::write(&source, b"v2").expect("source");
    let server = Server::start(|request| match request.header("if-match") {
        Some("\"current\"") => Reply::json(200, NODE),
        _ => Reply::status(412),
    })
    .await;
    let remote = remote_to(&server);

    remote
        .upload_from(
            &rel("a.txt"),
            &source,
            &Expect::Etag("\"current\"".to_owned()),
        )
        .await
        .expect("accepted");
    let stale = remote
        .upload_from(&rel("a.txt"), &source, &Expect::Etag("\"old\"".to_owned()))
        .await
        .expect_err("stale");
    assert!(matches!(stale, RemoteError::Changed(path) if path == "a.txt"));
}

#[tokio::test]
async fn uploading_a_file_that_is_gone_is_an_io_error_naming_it_and_sends_nothing() {
    let server = Server::start(|_| Reply::json(200, NODE)).await;
    let remote = remote_to(&server);
    let folder = scratch("missing");
    let missing = folder.join("nope.txt");

    let error = remote.upload("a.txt", &missing).await.expect_err("error");
    assert!(matches!(&error, RemoteError::Io { path, .. } if *path == missing));
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn read_returns_the_bytes_and_a_missing_file_is_not_found() {
    let server = Server::start(|request| {
        if request.target == "/v1/files/a.txt" {
            Reply::status(200).body(b"contents")
        } else {
            Reply::status(404)
        }
    })
    .await;
    let remote = remote_to(&server);

    assert_eq!(
        remote.read("a.txt").await.expect("read").as_ref(),
        b"contents"
    );
    let missing = remote.read("b.txt").await.expect_err("error");
    assert!(matches!(missing, RemoteError::NotFound(path) if path == "b.txt"));
}

#[tokio::test]
async fn download_writes_the_body_and_a_failed_one_leaves_no_file_behind() {
    let directory = scratch("download");
    let server = Server::start(|request| {
        if request.target == "/v1/files/big.bin" {
            Reply::status(200).body(&vec![7_u8; 100_000])
        } else {
            Reply::status(404)
        }
    })
    .await;
    let remote = remote_to(&server);

    let saved = directory.join("big.bin");
    remote
        .download("big.bin", &saved)
        .await
        .expect("downloaded");
    assert_eq!(std::fs::read(&saved).expect("saved"), vec![7_u8; 100_000]);

    let absent = directory.join("absent.bin");
    assert!(remote.download("absent.bin", &absent).await.is_err());
    assert!(!absent.exists());
}

#[tokio::test]
async fn download_into_an_unwritable_place_is_an_io_error() {
    let server = Server::start(|_| Reply::status(200).body(b"x")).await;
    let remote = remote_to(&server);
    let folder = scratch("blocked");
    let blocked = folder.join("no-such-folder").join("x");

    let error = remote.download("a", &blocked).await.expect_err("error");
    assert!(matches!(error, RemoteError::Io { .. }));
}

#[tokio::test]
async fn an_archive_is_fetched_from_the_archive_endpoint() {
    let directory = scratch("archive");
    let server = Server::start(|_| Reply::status(200).body(b"zip")).await;
    let remote = remote_to(&server);

    let target = directory.join("out.zip");
    remote
        .download_archive("photos", &target)
        .await
        .expect("archive");
    assert_eq!(std::fs::read(&target).expect("saved"), b"zip");
    assert_eq!(server.requests()[0].target, "/v1/archive/photos");
}

#[tokio::test]
async fn the_signed_in_account_is_read_and_its_display_name_can_be_changed() {
    let user = r#"{"id":"00000000-0000-0000-0000-000000000005","email":"a@b.c","display_name":"Ann","role":"member","is_admin":false,"has_password":true,"created_at":"2024-01-01T00:00:00Z"}"#;
    let server = Server::start(move |request| match request.method.as_str() {
        "PUT" if request.body.windows(5).any(|window| window == b"\"Bob\"") => {
            Reply::json(200, user)
        }
        "PUT" => Reply::json(422, r#"{"error":"display name is empty"}"#),
        _ => Reply::json(200, user),
    })
    .await;
    let remote = remote_to(&server);

    assert_eq!(remote.me().await.expect("me").email, "a@b.c");
    remote.update_display_name("Bob").await.expect("renamed");
    let refused = remote.update_display_name("").await.expect_err("refused");
    assert_eq!(refused.to_string(), "display name is empty");
}

#[tokio::test]
async fn an_older_server_without_a_fingerprint_endpoint_simply_has_none() {
    let missing = Server::start(|_| Reply::status(404)).await;
    assert_eq!(
        remote_to(&missing).tree_fingerprint().await.expect("ok"),
        None
    );

    let present = Server::start(|_| Reply::json(200, r#"{"fingerprint":"abc"}"#)).await;
    assert_eq!(
        remote_to(&present).tree_fingerprint().await.expect("ok"),
        Some("abc".to_owned())
    );

    let broken = Server::start(|_| Reply::status(500)).await;
    assert!(remote_to(&broken).tree_fingerprint().await.is_err());
}

#[tokio::test]
async fn walk_descends_into_every_directory_and_records_files_with_their_etags() {
    let root = format!(
        "[{},{}]",
        node("docs", "directory", 0),
        node("top.txt", "file", 4)
    );
    let docs = format!(
        "[{},{}]",
        node("deep", "directory", 0),
        node("a.txt", "file", 10)
    );
    let deep = format!("[{}]", node("b.txt", "file", -5));
    let server = Server::start(move |request| match request.target.as_str() {
        "/v1/folders" => Reply::json(200, &root),
        "/v1/folders/docs" => Reply::json(200, &docs),
        "/v1/folders/docs/deep" => Reply::json(200, &deep),
        _ => Reply::status(404),
    })
    .await;

    let snapshot = remote_to(&server).walk().await.expect("walked");

    assert_eq!(snapshot.get(&rel("docs")), Some(&Entry::Directory));
    assert_eq!(snapshot.get(&rel("docs/deep")), Some(&Entry::Directory));
    assert_eq!(
        snapshot.get(&rel("top.txt")),
        Some(&Entry::File {
            etag: "\"top.txt\"".to_owned(),
            size: 4
        })
    );
    assert_eq!(
        snapshot.get(&rel("docs/a.txt")),
        Some(&Entry::File {
            etag: "\"a.txt\"".to_owned(),
            size: 10
        })
    );
    assert_eq!(
        snapshot.get(&rel("docs/deep/b.txt")),
        Some(&Entry::File {
            etag: "\"b.txt\"".to_owned(),
            size: 0
        }),
        "a negative size from the server is clamped"
    );
}

#[tokio::test]
async fn walk_skips_a_name_that_cannot_be_a_local_path_and_fails_when_a_listing_fails() {
    let root = format!("[{},{}]", node("..", "file", 1), node("ok.txt", "file", 1));
    let server = Server::start(move |_| Reply::json(200, &root)).await;
    let snapshot = remote_to(&server).walk().await.expect("walked");
    assert!(snapshot.contains_key(&rel("ok.txt")));
    assert_eq!(snapshot.len(), 1);

    let down = Server::start(|_| Reply::status(500)).await;
    assert!(remote_to(&down).walk().await.is_err());
}

#[tokio::test]
async fn held_reads_the_shares_received_and_an_older_server_holds_nothing_back() {
    let mounts =
        Server::start(|_| Reply::json(200, r#"[{"name":"archive","access":"read"}]"#)).await;
    let held = remote_to(&mounts).held().await.expect("held");
    assert_eq!(
        held,
        Held::from_mounts([("archive".to_owned(), Access::Read)])
    );
    assert_eq!(mounts.requests()[0].target, "/v1/grants/received");

    let older = Server::start(|_| Reply::status(404)).await;
    assert_eq!(
        remote_to(&older).held().await.expect("held"),
        Held::default()
    );

    let denied = Server::start(|_| Reply::status(401)).await;
    assert!(remote_to(&denied).held().await.is_err());
}

#[tokio::test]
async fn the_transport_removes_and_creates_through_the_file_and_folder_endpoints() {
    let server = Server::start(|request| match request.method.as_str() {
        "POST" => Reply::json(201, NODE),
        _ => Reply::status(204),
    })
    .await;
    let remote = remote_to(&server);

    remote.remove(&rel("gone.txt")).await.expect("removed");
    remote.create_directory(&rel("new")).await.expect("created");

    assert_eq!(
        calls(&server),
        [
            call("DELETE", "/v1/files/gone.txt"),
            call("POST", "/v1/folders/new"),
        ]
    );
}

#[tokio::test]
async fn the_transport_snapshot_and_fingerprint_come_from_the_server() {
    let server = Server::start(|request| match request.target.as_str() {
        "/v1/tree/fingerprint" => Reply::json(200, r#"{"fingerprint":"f1"}"#),
        _ => Reply::json(200, "[]"),
    })
    .await;
    let remote = remote_to(&server);

    assert!(remote.snapshot().await.expect("snapshot").is_empty());
    assert_eq!(
        remote.fingerprint().await.expect("fingerprint"),
        Some("f1".to_owned())
    );
}

fn only(path: &Path) -> Vec<u8> {
    std::fs::read(path).expect("readable")
}

fn big_file(name: &str, bytes: &[u8]) -> (Scratch, PathBuf) {
    let folder = scratch(name);
    let path = folder.join("big.bin");
    std::fs::write(&path, bytes).expect("source");
    (folder, path)
}

#[tokio::test]
async fn a_file_over_the_chunk_size_is_opened_sent_in_order_and_finished() {
    let (_folder, path) = big_file("chunks", b"0123456789");
    let server =
        Server::start(
            |request| match (request.method.as_str(), request.target.as_str()) {
                ("POST", "/v1/uploads") => progress(0),
                ("PATCH", _) => {
                    let at: usize = request
                        .header("upload-offset")
                        .expect("offset")
                        .parse()
                        .expect("number");
                    progress(at + request.body.len())
                }
                ("POST", _) => Reply::json(200, NODE),
                _ => Reply::status(500),
            },
        )
        .await;
    let remote = remote_to(&server);

    let node = remote
        .upload_chunked("docs/big.bin", &path, Some(&Expect::Absent), 4)
        .await
        .expect("uploaded");
    assert_eq!(node.name, "a.txt");

    let seen = server.requests();
    let open: serde_json::Value = serde_json::from_slice(&seen[0].body).expect("json");
    assert_eq!(
        open,
        serde_json::json!({"path": "docs/big.bin", "size": 10})
    );
    assert_eq!(seen[0].header("if-none-match"), Some("*"));

    let patches: Vec<(&str, &[u8])> = seen
        .iter()
        .filter(|request| request.method == "PATCH")
        .map(|request| {
            (
                request.header("upload-offset").expect("offset"),
                request.body.as_slice(),
            )
        })
        .collect();
    assert_eq!(patches, [("0", &b"0123"[..]), ("4", b"4567"), ("8", b"89")]);

    let last = seen.last().expect("a finish");
    assert_eq!(last.target, format!("/v1/uploads/{UPLOAD}/finish"));
    assert_eq!(last.header("if-none-match"), Some("*"));
}

#[tokio::test]
async fn a_file_exactly_the_chunk_size_still_goes_in_one_put() {
    let (_folder, path) = big_file("exact", b"0123");
    let server = Server::start(|_| Reply::json(200, NODE)).await;
    remote_to(&server)
        .upload_chunked("x", &path, None, 4)
        .await
        .expect("uploaded");
    let seen = server.requests();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].method, "PUT");
}

#[tokio::test]
async fn a_zero_chunk_size_means_the_default_not_an_endless_loop() {
    let (_folder, path) = big_file("zero", b"0123456789");
    let server = Server::start(|_| Reply::json(200, NODE)).await;
    remote_to(&server)
        .upload_chunked("x", &path, None, 0)
        .await
        .expect("uploaded");
    assert_eq!(server.requests()[0].method, "PUT");
}

#[tokio::test]
async fn an_upload_resumes_from_the_offset_the_server_asks_for() {
    let (_folder, path) = big_file("resume", b"0123456789");
    let first = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&first);
    let server =
        Server::start(
            move |request| match (request.method.as_str(), request.target.as_str()) {
                ("POST", "/v1/uploads") => progress(0),
                ("PATCH", _) => {
                    let at: usize = request
                        .header("upload-offset")
                        .expect("offset")
                        .parse()
                        .expect("number");
                    if counter.fetch_add(1, Ordering::SeqCst) == 0 {
                        Reply::status(409).header("upload-offset", "6")
                    } else {
                        progress(at + request.body.len())
                    }
                }
                ("POST", _) => Reply::json(200, NODE),
                _ => Reply::status(500),
            },
        )
        .await;

    remote_to(&server)
        .upload_chunked("x", &path, None, 4)
        .await
        .expect("uploaded");

    let offsets: Vec<String> = server
        .requests()
        .iter()
        .filter(|request| request.method == "PATCH")
        .map(|request| request.header("upload-offset").expect("offset").to_owned())
        .collect();
    assert_eq!(
        offsets,
        ["0", "6"],
        "after the 409 the next chunk starts where the server said"
    );
}

#[tokio::test]
async fn a_server_error_on_a_chunk_is_retried_from_the_offset_the_server_reports() {
    let (_folder, path) = big_file("retry", b"0123456789");
    let attempts = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&attempts);
    let server =
        Server::start(
            move |request| match (request.method.as_str(), request.target.as_str()) {
                ("POST", "/v1/uploads") | ("GET", _) => progress(0),
                ("PATCH", _) => {
                    let at: usize = request
                        .header("upload-offset")
                        .expect("offset")
                        .parse()
                        .expect("number");
                    if counter.fetch_add(1, Ordering::SeqCst) == 0 {
                        Reply::status(503)
                    } else {
                        progress(at + request.body.len())
                    }
                }
                ("POST", _) => Reply::json(200, NODE),
                _ => Reply::status(500),
            },
        )
        .await;

    let outcome = remote_to(&server).upload_chunked("x", &path, None, 5).await;
    assert!(outcome.is_ok(), "{outcome:?}");
    assert_eq!(attempts.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn a_fatal_chunk_error_abandons_the_upload_session() {
    let (_folder, path) = big_file("fatal", b"0123456789");
    let server =
        Server::start(
            |request| match (request.method.as_str(), request.target.as_str()) {
                ("POST", "/v1/uploads") => progress(0),
                ("PATCH", _) => Reply::status(404),
                _ => Reply::status(204),
            },
        )
        .await;

    let error = remote_to(&server)
        .upload_chunked("x", &path, None, 4)
        .await
        .expect_err("fatal");
    assert!(matches!(error, RemoteError::NotFound(_)));

    let last = server.requests().pop().expect("a request");
    assert_eq!(
        (last.method.as_str(), last.target),
        ("DELETE", format!("/v1/uploads/{UPLOAD}"))
    );
}

#[tokio::test]
async fn a_refused_open_is_reported_and_there_is_no_session_to_abandon() {
    let (_folder, path) = big_file("refused", b"0123456789");
    let server = Server::start(|_| Reply::json(422, r#"{"error":"too big"}"#)).await;

    let error = remote_to(&server)
        .upload_chunked("x", &path, None, 4)
        .await
        .expect_err("refused");
    assert_eq!(error.to_string(), "too big");
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn a_stale_precondition_at_finish_abandons_the_session_and_reports_the_change() {
    let (_folder, path) = big_file("finish", b"0123456789");
    let server =
        Server::start(
            |request| match (request.method.as_str(), request.target.as_str()) {
                ("POST", "/v1/uploads") => progress(0),
                ("PATCH", _) => {
                    let at: usize = request
                        .header("upload-offset")
                        .expect("offset")
                        .parse()
                        .expect("number");
                    progress(at + request.body.len())
                }
                ("POST", _) => Reply::status(412),
                _ => Reply::status(204),
            },
        )
        .await;

    let error = remote_to(&server)
        .upload_chunked("x", &path, Some(&Expect::Etag("\"e\"".to_owned())), 5)
        .await
        .expect_err("stale");
    assert!(matches!(error, RemoteError::Changed(_)));
    let seen = server.requests();
    assert_eq!(seen[0].header("if-match"), Some("\"e\""));
    assert_eq!(seen.last().expect("a request").method, "DELETE");
}

#[tokio::test]
async fn a_file_that_shrinks_during_the_upload_fails_instead_of_sending_garbage() {
    let (_folder, path) = big_file("shrinks", b"0123456789");
    let truncating = path.clone();
    let server =
        Server::start(
            move |request| match (request.method.as_str(), request.target.as_str()) {
                ("POST", "/v1/uploads") => {
                    std::fs::write(&truncating, b"01").expect("truncated");
                    progress(0)
                }
                _ => Reply::status(204),
            },
        )
        .await;

    let error = remote_to(&server)
        .upload_chunked("x", &path, None, 4)
        .await
        .expect_err("short read");
    assert!(matches!(error, RemoteError::Io { .. }));
    assert_eq!(only(&path), b"01");
    let patches = server
        .requests()
        .iter()
        .filter(|request: &&Request| request.method == "PATCH")
        .count();
    assert_eq!(patches, 0);
}
