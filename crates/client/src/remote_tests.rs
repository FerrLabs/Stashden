use std::path::Path;

use reqwest::StatusCode;
use stashden_core::name::InvalidNodeName;
use uuid::Uuid;

use crate::fake::{Reply, Request, Server};
use crate::remote::{Remote, RemoteError, check};

pub(crate) const NODE: &str = r#"{"id":"00000000-0000-0000-0000-000000000001","owner_id":"00000000-0000-0000-0000-000000000002","parent_id":null,"name":"a.txt","kind":"file","size":3,"etag":"\"e\"","created_at":"2024-01-01T00:00:00Z","updated_at":"2024-01-01T00:00:00Z"}"#;

async fn answering(reply: fn(&Request) -> Reply) -> (Server, Remote) {
    let server = Server::start(reply).await;
    let remote = Remote::new(&format!("{}/", server.url), "tok").expect("client");
    (server, remote)
}

pub(crate) fn calls(server: &Server) -> Vec<(String, String)> {
    server
        .requests()
        .into_iter()
        .map(|request| (request.method, request.target))
        .collect()
}

pub(crate) fn call(method: &str, target: &str) -> (String, String) {
    (method.to_owned(), target.to_owned())
}

#[tokio::test]
async fn login_posts_the_credentials_and_hands_back_a_remote_signed_with_the_token() {
    let server = Server::start(|request| match request.target.as_str() {
        "/v1/auth/login" => Reply::json(200, r#"{"token":"fresh","expires_in":900}"#),
        _ => Reply::json(200, "[]"),
    })
    .await;

    let (remote, session) = Remote::login(&format!("{}/", server.url), "a@b.c", "pw")
        .await
        .expect("signed in");
    assert_eq!(session.token, "fresh");
    assert_eq!(session.expires_in, 900);

    remote.list("/").await.expect("listed");
    let seen = server.requests();
    let sent: serde_json::Value = serde_json::from_slice(&seen[0].body).expect("json body");
    assert_eq!(
        sent,
        serde_json::json!({"email": "a@b.c", "password": "pw"})
    );
    assert_eq!(seen[1].header("authorization"), Some("Bearer fresh"));
}

#[tokio::test]
async fn a_rejected_login_is_unauthenticated() {
    let server = Server::start(|_| Reply::status(401)).await;
    let outcome = Remote::login(&server.url, "a@b.c", "wrong").await;
    assert!(matches!(outcome, Err(RemoteError::Unauthenticated)));
}

#[tokio::test]
async fn the_sign_in_methods_are_read_and_a_failure_is_reported_with_its_status() {
    let server = Server::start(|_| Reply::json(200, r#"{"password":true,"oidc":false}"#)).await;
    let methods = Remote::methods(&format!("{}/", server.url))
        .await
        .expect("methods");
    assert!(methods.password && !methods.oidc);
    assert!(!methods.password_reset, "an older server omits the field");
    assert_eq!(server.requests()[0].target, "/v1/auth/methods");

    let broken = Server::start(|_| Reply::status(500)).await;
    let outcome = Remote::methods(&broken.url).await;
    assert_eq!(
        outcome.err().and_then(|error| error.status()),
        Some(StatusCode::INTERNAL_SERVER_ERROR)
    );
}

#[tokio::test]
async fn an_app_password_signs_requests_with_basic_auth() {
    let server = Server::start(|_| Reply::json(200, "[]")).await;
    let remote = Remote::with_app_password(&server.url, "a@b.c", "secret").expect("client");
    remote.list("/").await.expect("listed");
    assert_eq!(
        server.requests()[0].header("authorization"),
        Some("Basic YUBiLmM6c2VjcmV0")
    );
}

#[tokio::test]
async fn list_decodes_nodes_and_names_the_missing_folder() {
    let (server, remote) = answering(|request| {
        if request.target == "/v1/folders/docs" {
            Reply::json(200, &format!("[{NODE}]"))
        } else {
            Reply::status(404)
        }
    })
    .await;

    let nodes = remote.list("docs").await.expect("listed");
    assert_eq!(nodes[0].name, "a.txt");
    assert_eq!(nodes[0].size, 3);
    assert_eq!(
        server.requests()[0].header("authorization"),
        Some("Bearer tok")
    );

    let missing = remote.list("gone").await.expect_err("an error");
    assert!(matches!(missing, RemoteError::NotFound(path) if path == "gone"));
}

#[tokio::test]
async fn a_rename_onto_an_existing_name_is_a_conflict_on_the_destination() {
    let (server, remote) = answering(|_| Reply::status(409)).await;
    let outcome = remote.rename("a.txt", "b.txt").await;
    assert!(matches!(outcome, Err(RemoteError::Conflict(to)) if to == "b.txt"));

    let sent: serde_json::Value =
        serde_json::from_slice(&server.requests()[0].body).expect("json body");
    assert_eq!(sent, serde_json::json!({"from": "a.txt", "to": "b.txt"}));
}

#[tokio::test]
async fn a_rename_of_something_missing_names_both_paths() {
    let (_server, remote) = answering(|_| Reply::status(404)).await;
    let outcome = remote.rename("a.txt", "b.txt").await;
    assert!(matches!(outcome, Err(RemoteError::NotFound(subject)) if subject == "a.txt or b.txt"));
}

#[tokio::test]
async fn a_rename_returns_the_moved_node() {
    let (_server, remote) = answering(|_| Reply::json(200, NODE)).await;
    let node = remote.rename("x", "a.txt").await.expect("moved");
    assert_eq!(node.name, "a.txt");
}

#[tokio::test]
async fn a_refusal_carries_the_servers_own_explanation() {
    let (_server, remote) =
        answering(|_| Reply::json(422, r#"{"error":"name is too long"}"#)).await;
    let error = remote.create_folder("x").await.expect_err("refused");
    assert_eq!(error.to_string(), "name is too long");
    assert_eq!(error.status(), Some(StatusCode::UNPROCESSABLE_ENTITY));
}

#[tokio::test]
async fn a_refusal_without_an_explanation_falls_back_to_the_status() {
    let (_server, remote) = answering(|_| Reply::status(403).body(b"<html>")).await;
    let error = remote.delete("x").await.expect_err("refused");
    assert_eq!(error.to_string(), "the server answered 403 Forbidden");
}

#[tokio::test]
async fn a_precondition_failure_means_the_file_changed() {
    let (_server, remote) = answering(|_| Reply::status(412)).await;
    let error = remote.delete("x").await.expect_err("failed");
    assert!(matches!(error, RemoteError::Changed(path) if path == "x"));
}

#[tokio::test]
async fn create_folder_posts_to_the_folder_endpoint_and_decodes_the_node() {
    let (server, remote) = answering(|_| Reply::json(201, NODE)).await;
    let node = remote.create_folder("my docs/new").await.expect("created");
    assert_eq!(node.name, "a.txt");
    assert_eq!(calls(&server), [call("POST", "/v1/folders/my%20docs/new")]);
}

#[tokio::test]
async fn a_search_term_is_encoded_so_it_cannot_inject_parameters() {
    let (server, remote) = answering(|_| Reply::json(200, "[]")).await;
    let hits = remote.search("a b&admin=1").await.expect("searched");
    assert!(hits.is_empty());
    assert_eq!(
        server.requests()[0].target,
        "/v1/search?q=a%20b%26admin%3D1"
    );
}

#[tokio::test]
async fn the_trash_calls_use_the_right_verbs_and_paths() {
    let id = Uuid::from_u128(9);
    let (server, remote) = answering(|request| match request.method.as_str() {
        "GET" => Reply::json(200, "[]"),
        "POST" => Reply::json(200, NODE),
        _ => Reply::status(204),
    })
    .await;

    assert!(remote.trash().await.expect("trash").is_empty());
    assert_eq!(remote.restore(id).await.expect("restored").name, "a.txt");
    remote.purge(id).await.expect("purged");
    remote.empty_trash().await.expect("emptied");

    assert_eq!(
        calls(&server),
        [
            call("GET", "/v1/trash"),
            call("POST", &format!("/v1/trash/{id}/restore")),
            call("DELETE", &format!("/v1/trash/{id}")),
            call("DELETE", "/v1/trash"),
        ]
    );
}

#[tokio::test]
async fn app_passwords_and_sessions_are_revoked_on_their_own_endpoints() {
    let id = Uuid::from_u128(3);
    let (server, remote) = answering(|_| Reply::status(204)).await;

    remote.revoke_app_password(id).await.expect("revoked");
    remote.revoke_own_app_password().await.expect("revoked");
    remote.logout().await.expect("logged out");

    assert_eq!(
        calls(&server),
        [
            call("DELETE", &format!("/v1/app-passwords/{id}")),
            call("DELETE", "/v1/app-passwords/current"),
            call("POST", "/v1/auth/logout"),
        ]
    );
}

#[tokio::test]
async fn minting_an_app_password_sends_the_name_and_reports_a_refusal() {
    let (server, remote) = answering(|_| Reply::json(403, r#"{"error":"no more"}"#)).await;
    let error = remote
        .mint_app_password("laptop")
        .await
        .expect_err("refused");
    assert_eq!(error.to_string(), "no more");
    let sent: serde_json::Value =
        serde_json::from_slice(&server.requests()[0].body).expect("json body");
    assert_eq!(sent, serde_json::json!({"name": "laptop"}));
}

#[test]
fn every_error_reports_the_status_it_stands_for() {
    let cases = [
        (RemoteError::Unauthenticated, Some(StatusCode::UNAUTHORIZED)),
        (
            RemoteError::NotFound(String::new()),
            Some(StatusCode::NOT_FOUND),
        ),
        (
            RemoteError::Conflict(String::new()),
            Some(StatusCode::CONFLICT),
        ),
        (
            RemoteError::Changed(String::new()),
            Some(StatusCode::PRECONDITION_FAILED),
        ),
        (
            RemoteError::Status(StatusCode::BAD_GATEWAY),
            Some(StatusCode::BAD_GATEWAY),
        ),
        (
            RemoteError::Refused {
                status: StatusCode::FORBIDDEN,
                message: String::new(),
            },
            Some(StatusCode::FORBIDDEN),
        ),
        (RemoteError::Browser(String::new()), None),
        (
            RemoteError::io(Path::new("x"), std::io::Error::other("e")),
            None,
        ),
        (RemoteError::Path(InvalidNodeName::Empty), None),
    ];
    for (error, status) in cases {
        assert_eq!(error.status(), status, "{error}");
    }
}

#[test]
fn check_maps_each_status_to_its_own_error() {
    assert!(check(StatusCode::NO_CONTENT, "p").is_ok());
    assert!(matches!(
        check(StatusCode::UNAUTHORIZED, "p"),
        Err(RemoteError::Unauthenticated)
    ));
    assert!(matches!(
        check(StatusCode::CONFLICT, "p"),
        Err(RemoteError::Conflict(_))
    ));
    assert!(matches!(
        check(StatusCode::SERVICE_UNAVAILABLE, "p"),
        Err(RemoteError::Status(StatusCode::SERVICE_UNAVAILABLE))
    ));
}
