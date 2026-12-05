use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use axum::Router;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, Method, Request, Response, StatusCode, header};
use bytes::Bytes;

const PAGE: usize = 2;

#[derive(Default)]
struct Bucket {
    objects: BTreeMap<String, Stored>,
    uploads: BTreeMap<String, Pending>,
}

struct Stored {
    bytes: Bytes,
    at: SystemTime,
}

struct Pending {
    key: String,
    at: SystemTime,
    parts: BTreeMap<i32, Bytes>,
}

#[derive(Default)]
struct Inner {
    buckets: BTreeMap<String, Bucket>,
    broken: HashSet<&'static str>,
    copy_ranges: Vec<String>,
    requests: Vec<&'static str>,
    next_upload: u64,
}

pub(crate) struct FakeS3 {
    pub endpoint: String,
    inner: Arc<Mutex<Inner>>,
}

impl FakeS3 {
    pub async fn start() -> Self {
        let inner = Arc::new(Mutex::new(Inner::default()));
        let app = Router::new()
            .fallback(handle)
            .layer(DefaultBodyLimit::disable())
            .with_state(inner.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("binding the fake object store");
        let endpoint = format!("http://{}", listener.local_addr().expect("local address"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Self { endpoint, inner }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().expect("fake store lock")
    }

    pub fn create_bucket(&self, bucket: &str) {
        self.lock().buckets.entry(bucket.to_owned()).or_default();
    }

    pub fn break_operation(&self, operation: &'static str) {
        self.lock().broken.insert(operation);
    }

    pub fn age_everything(&self, by: Duration) {
        let mut inner = self.lock();
        for bucket in inner.buckets.values_mut() {
            for object in bucket.objects.values_mut() {
                object.at -= by;
            }
            for upload in bucket.uploads.values_mut() {
                upload.at -= by;
            }
        }
    }

    pub fn copy_ranges(&self) -> Vec<String> {
        self.lock().copy_ranges.clone()
    }

    pub fn count(&self, operation: &'static str) -> usize {
        self.lock()
            .requests
            .iter()
            .filter(|seen| **seen == operation)
            .count()
    }

    pub fn object(&self, bucket: &str, key: &str) -> Option<Bytes> {
        self.lock()
            .buckets
            .get(bucket)?
            .objects
            .get(key)
            .map(|stored| stored.bytes.clone())
    }

    pub fn keys(&self, bucket: &str) -> Vec<String> {
        self.lock()
            .buckets
            .get(bucket)
            .map(|bucket| bucket.objects.keys().cloned().collect())
            .unwrap_or_default()
    }

    pub fn pending_uploads(&self, bucket: &str) -> usize {
        self.lock()
            .buckets
            .get(bucket)
            .map_or(0, |bucket| bucket.uploads.len())
    }
}

type Shared = State<Arc<Mutex<Inner>>>;

async fn handle(State(inner): Shared, request: Request<Body>) -> Response<Body> {
    let (parts, body) = request.into_parts();
    let body = axum::body::to_bytes(body, usize::MAX)
        .await
        .unwrap_or_default();
    let body = if is_chunked(&parts.headers) {
        unchunk(&body)
    } else {
        body
    };

    let path = percent_encoding::percent_decode_str(parts.uri.path())
        .decode_utf8_lossy()
        .into_owned();
    let query = Query::of(parts.uri.query().unwrap_or_default());
    let (bucket, key) = match path.trim_start_matches('/').split_once('/') {
        Some((bucket, key)) if !key.is_empty() => (bucket.to_owned(), Some(key.to_owned())),
        _ => (path.trim_matches('/').to_owned(), None),
    };

    let operation = classify(&parts.method, key.is_some(), &query, &parts.headers);
    let mut inner = inner.lock().expect("fake store lock");
    inner.requests.push(operation);
    if inner.broken.contains(operation) {
        return failure(
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            "broken on purpose",
        );
    }

    let call = Call {
        bucket,
        key,
        query,
        headers: parts.headers,
        body,
    };
    dispatch(&mut inner, operation, &call)
}

struct Call {
    bucket: String,
    key: Option<String>,
    query: Query,
    headers: HeaderMap,
    body: Bytes,
}

struct Query(Vec<(String, String)>);

impl Query {
    fn of(raw: &str) -> Self {
        let decode = |text: &str| {
            percent_encoding::percent_decode_str(&text.replace('+', " "))
                .decode_utf8_lossy()
                .into_owned()
        };
        Self(
            raw.split('&')
                .filter(|pair| !pair.is_empty())
                .map(|pair| {
                    let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
                    (decode(name), decode(value))
                })
                .collect(),
        )
    }

    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|(key, _)| key == name)
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

fn classify(method: &Method, has_key: bool, query: &Query, headers: &HeaderMap) -> &'static str {
    let copies = headers.contains_key("x-amz-copy-source");
    match (method.as_str(), has_key) {
        ("PUT", false) => "create_bucket",
        ("HEAD", false) => "head_bucket",
        ("GET", false) if query.has("uploads") => "list_multipart_uploads",
        ("GET", false) => "list_objects",
        ("PUT", true) if query.has("partNumber") && copies => "upload_part_copy",
        ("PUT", true) if query.has("partNumber") => "upload_part",
        ("PUT", true) if copies => "copy_object",
        ("PUT", true) => "put_object",
        ("GET", true) => "get_object",
        ("HEAD", true) => "head_object",
        ("DELETE", true) if query.has("uploadId") => "abort_multipart_upload",
        ("DELETE", true) => "delete_object",
        ("POST", true) if query.has("uploads") => "create_multipart_upload",
        ("POST", true) if query.has("uploadId") => "complete_multipart_upload",
        _ => "unsupported",
    }
}

fn dispatch(inner: &mut Inner, operation: &'static str, call: &Call) -> Response<Body> {
    if operation == "create_bucket" {
        inner.buckets.entry(call.bucket.clone()).or_default();
        return empty(StatusCode::OK);
    }
    if !inner.buckets.contains_key(&call.bucket) {
        return failure(StatusCode::NOT_FOUND, "NoSuchBucket", "no such bucket");
    }

    match (operation, call.key.as_deref()) {
        ("head_bucket", _) => empty(StatusCode::OK),
        ("list_objects", _) => list_objects(inner, call),
        ("list_multipart_uploads", _) => list_uploads(inner, call),
        (_, Some(key)) => on_key(inner, operation, call, key),
        _ => failure(StatusCode::BAD_REQUEST, "InvalidRequest", "unsupported"),
    }
}

fn on_key(inner: &mut Inner, operation: &str, call: &Call, key: &str) -> Response<Body> {
    match operation {
        "put_object" => {
            store(inner, call, key, call.body.clone());
            with_etag("\"put\"")
        }
        "get_object" => get_object(inner, call, key),
        "head_object" => match inner.buckets[&call.bucket].objects.get(key) {
            Some(stored) => Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_LENGTH, stored.bytes.len())
                .header(header::LAST_MODIFIED, httpdate(stored.at))
                .body(Body::empty())
                .expect("response"),
            None => empty(StatusCode::NOT_FOUND),
        },
        "delete_object" => {
            if let Some(bucket) = inner.buckets.get_mut(&call.bucket) {
                bucket.objects.remove(key);
            }
            empty(StatusCode::NO_CONTENT)
        }
        "copy_object" => copy_object(inner, call, key),
        "create_multipart_upload" => {
            inner.next_upload += 1;
            let id = format!("upload-{:04}", inner.next_upload);
            inner
                .buckets
                .get_mut(&call.bucket)
                .expect("bucket")
                .uploads
                .insert(
                    id.clone(),
                    Pending {
                        key: key.to_owned(),
                        at: SystemTime::now(),
                        parts: BTreeMap::new(),
                    },
                );
            xml(&format!(
                "<InitiateMultipartUploadResult><Bucket>{}</Bucket><Key>{key}</Key><UploadId>{id}</UploadId></InitiateMultipartUploadResult>",
                call.bucket
            ))
        }
        "upload_part" | "upload_part_copy" => upload_part(inner, operation, call),
        "complete_multipart_upload" => complete(inner, call, key),
        "abort_multipart_upload" => {
            let id = call.query.get("uploadId").unwrap_or_default();
            let removed = inner
                .buckets
                .get_mut(&call.bucket)
                .and_then(|bucket| bucket.uploads.remove(id));
            match removed {
                Some(_) => empty(StatusCode::NO_CONTENT),
                None => failure(StatusCode::NOT_FOUND, "NoSuchUpload", "no such upload"),
            }
        }
        _ => failure(StatusCode::BAD_REQUEST, "InvalidRequest", "unsupported"),
    }
}

fn store(inner: &mut Inner, call: &Call, key: &str, bytes: Bytes) {
    inner
        .buckets
        .get_mut(&call.bucket)
        .expect("bucket")
        .objects
        .insert(
            key.to_owned(),
            Stored {
                bytes,
                at: SystemTime::now(),
            },
        );
}

fn get_object(inner: &Inner, call: &Call, key: &str) -> Response<Body> {
    let Some(stored) = inner.buckets[&call.bucket].objects.get(key) else {
        return failure(StatusCode::NOT_FOUND, "NoSuchKey", "no such key");
    };
    let range = call
        .headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("bytes="))
        .and_then(|value| value.split_once('-'))
        .and_then(|(from, to)| Some((from.parse::<usize>().ok()?, to.parse::<usize>().ok()?)));

    match range {
        Some((from, to)) if from < stored.bytes.len() => {
            let to = to.min(stored.bytes.len() - 1);
            Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(
                    header::CONTENT_RANGE,
                    format!("bytes {from}-{to}/{}", stored.bytes.len()),
                )
                .header(header::LAST_MODIFIED, httpdate(stored.at))
                .body(Body::from(stored.bytes.slice(from..=to)))
                .expect("response")
        }
        Some(_) => failure(
            StatusCode::RANGE_NOT_SATISFIABLE,
            "InvalidRange",
            "the requested range is not satisfiable",
        ),
        None => Response::builder()
            .status(StatusCode::OK)
            .header(header::LAST_MODIFIED, httpdate(stored.at))
            .body(Body::from(stored.bytes.clone()))
            .expect("response"),
    }
}

fn copy_source(call: &Call) -> Option<(String, String)> {
    let raw = call.headers.get("x-amz-copy-source")?.to_str().ok()?;
    let decoded = percent_encoding::percent_decode_str(raw.trim_start_matches('/'))
        .decode_utf8_lossy()
        .into_owned();
    let (bucket, key) = decoded.split_once('/')?;
    Some((bucket.to_owned(), key.to_owned()))
}

fn copy_object(inner: &mut Inner, call: &Call, key: &str) -> Response<Body> {
    let source = copy_source(call).and_then(|(bucket, from)| {
        inner
            .buckets
            .get(&bucket)
            .and_then(|bucket| bucket.objects.get(&from))
            .map(|stored| stored.bytes.clone())
    });
    match source {
        Some(bytes) => {
            store(inner, call, key, bytes);
            xml("<CopyObjectResult><ETag>\"copy\"</ETag></CopyObjectResult>")
        }
        None => failure(StatusCode::NOT_FOUND, "NoSuchKey", "no such source"),
    }
}

fn upload_part(inner: &mut Inner, operation: &str, call: &Call) -> Response<Body> {
    let id = call.query.get("uploadId").unwrap_or_default().to_owned();
    let number = call
        .query
        .get("partNumber")
        .and_then(|number| number.parse::<i32>().ok())
        .unwrap_or(0);

    let copying = operation == "upload_part_copy";
    if copying {
        let range = call
            .headers
            .get("x-amz-copy-source-range")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        inner.copy_ranges.push(range);
    }

    let bytes = if copying {
        Bytes::new()
    } else {
        call.body.clone()
    };
    let Some(pending) = inner
        .buckets
        .get_mut(&call.bucket)
        .and_then(|bucket| bucket.uploads.get_mut(&id))
    else {
        return failure(StatusCode::NOT_FOUND, "NoSuchUpload", "no such upload");
    };
    pending.parts.insert(number, bytes);

    let etag = format!("\"part-{number}\"");
    if copying {
        xml(&format!(
            "<CopyPartResult><ETag>{etag}</ETag></CopyPartResult>"
        ))
    } else {
        with_etag(&etag)
    }
}

fn complete(inner: &mut Inner, call: &Call, key: &str) -> Response<Body> {
    let id = call.query.get("uploadId").unwrap_or_default();
    let Some(pending) = inner
        .buckets
        .get_mut(&call.bucket)
        .and_then(|bucket| bucket.uploads.remove(id))
    else {
        return failure(StatusCode::NOT_FOUND, "NoSuchUpload", "no such upload");
    };

    let listed = String::from_utf8_lossy(&call.body)
        .matches("<Part>")
        .count();
    if listed != pending.parts.len() {
        return failure(
            StatusCode::BAD_REQUEST,
            "InvalidPart",
            "a part was not listed or never uploaded",
        );
    }

    let whole: Vec<u8> = pending
        .parts
        .values()
        .flat_map(|part| part.iter().copied())
        .collect();
    store(inner, call, key, Bytes::from(whole));
    xml(&format!(
        "<CompleteMultipartUploadResult><Bucket>{}</Bucket><Key>{key}</Key><ETag>\"whole\"</ETag></CompleteMultipartUploadResult>",
        call.bucket
    ))
}

fn list_objects(inner: &Inner, call: &Call) -> Response<Body> {
    let prefix = call.query.get("prefix").unwrap_or_default();
    let after = call.query.get("continuation-token");
    let matching: Vec<_> = inner.buckets[&call.bucket]
        .objects
        .iter()
        .filter(|(key, _)| key.starts_with(prefix))
        .filter(|(key, _)| after.is_none_or(|token| key.as_str() > token))
        .collect();

    let truncated = matching.len() > PAGE;
    let page = &matching[..matching.len().min(PAGE)];
    let mut out = format!("<ListBucketResult><IsTruncated>{truncated}</IsTruncated>");
    for (key, stored) in page {
        let _ = write!(
            out,
            "<Contents><Key>{key}</Key><LastModified>{}</LastModified><Size>{}</Size></Contents>",
            iso(stored.at),
            stored.bytes.len()
        );
    }
    if let (true, Some((last, _))) = (truncated, page.last()) {
        let _ = write!(out, "<NextContinuationToken>{last}</NextContinuationToken>");
    }
    out.push_str("</ListBucketResult>");
    xml(&out)
}

fn list_uploads(inner: &Inner, call: &Call) -> Response<Body> {
    let after = call.query.get("upload-id-marker");
    let matching: Vec<_> = inner.buckets[&call.bucket]
        .uploads
        .iter()
        .filter(|(id, _)| after.is_none_or(|marker| id.as_str() > marker))
        .collect();

    let truncated = matching.len() > PAGE;
    let page = &matching[..matching.len().min(PAGE)];
    let mut out = format!("<ListMultipartUploadsResult><IsTruncated>{truncated}</IsTruncated>");
    for (id, pending) in page {
        let _ = write!(
            out,
            "<Upload><Key>{}</Key><UploadId>{id}</UploadId><Initiated>{}</Initiated></Upload>",
            pending.key,
            iso(pending.at)
        );
    }
    if let (true, Some((id, pending))) = (truncated, page.last()) {
        let _ = write!(
            out,
            "<NextKeyMarker>{}</NextKeyMarker><NextUploadIdMarker>{id}</NextUploadIdMarker>",
            pending.key
        );
    }
    out.push_str("</ListMultipartUploadsResult>");
    xml(&out)
}

fn is_chunked(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("aws-chunked"))
}

fn unchunk(raw: &[u8]) -> Bytes {
    let mut out = Vec::new();
    let mut rest = raw;
    while let Some(line_end) = rest.windows(2).position(|pair| pair == b"\r\n") {
        let header = String::from_utf8_lossy(&rest[..line_end]).into_owned();
        let size = usize::from_str_radix(header.split(';').next().unwrap_or("0"), 16).unwrap_or(0);
        rest = &rest[line_end + 2..];
        if size == 0 || rest.len() < size {
            break;
        }
        out.extend_from_slice(&rest[..size]);
        rest = rest.get(size + 2..).unwrap_or_default();
    }
    Bytes::from(out)
}

fn httpdate(at: SystemTime) -> String {
    chrono::DateTime::<chrono::Utc>::from(at)
        .format("%a, %d %b %Y %H:%M:%S GMT")
        .to_string()
}

fn iso(at: SystemTime) -> String {
    chrono::DateTime::<chrono::Utc>::from(at)
        .format("%Y-%m-%dT%H:%M:%S.000Z")
        .to_string()
}

fn empty(status: StatusCode) -> Response<Body> {
    Response::builder()
        .status(status)
        .body(Body::empty())
        .expect("response")
}

fn with_etag(etag: &str) -> Response<Body> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::ETAG, etag)
        .body(Body::empty())
        .expect("response")
}

fn xml(body: &str) -> Response<Body> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/xml")
        .body(Body::from(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>{body}"
        )))
        .expect("response")
}

fn failure(status: StatusCode, code: &str, message: &str) -> Response<Body> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/xml")
        .body(Body::from(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Error><Code>{code}</Code><Message>{message}</Message></Error>"
        )))
        .expect("response")
}
