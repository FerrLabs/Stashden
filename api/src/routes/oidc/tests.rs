use super::*;
use crate::config::OidcConfig;
use crate::state::tests::offline;
use stashden_core::role::Role;
use stashden_core::user::User;

fn provider(issuer: &str) -> OidcConfig {
    OidcConfig {
        issuer: issuer.to_owned(),
        client_id: "client".to_owned(),
        client_secret: "secret".to_owned(),
        redirect_url: "https://files.example/callback".to_owned(),
        create_accounts: false,
    }
}

fn headers_with(cookie: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
    headers
}

fn admin() -> Admin {
    Admin {
        user: User {
            id: uuid::Uuid::now_v7(),
            email: "root@example.com".to_owned(),
            display_name: "Root".to_owned(),
            role: Role::Admin,
            is_admin: true,
            password_hash: String::new(),
            has_password: true,
            created_at: chrono::Utc::now(),
            disabled_at: None,
        },
    }
}

#[test]
fn a_cookie_is_found_among_several() {
    let headers = headers_with("theme=dark; stashden_oidc=abc123; other=1");

    assert_eq!(cookie(&headers, FLOW_COOKIE), Some("abc123"));
}

#[test]
fn a_cookie_whose_name_only_ends_the_same_is_not_the_cookie() {
    let headers = headers_with("not_stashden_oidc=abc123");

    assert_eq!(cookie(&headers, FLOW_COOKIE), None);
}

#[test]
fn no_cookie_header_or_a_malformed_pair_yields_nothing() {
    assert_eq!(cookie(&HeaderMap::new(), FLOW_COOKIE), None);
    assert_eq!(cookie(&headers_with("stashden_oidc"), FLOW_COOKIE), None);
}

#[test]
fn a_value_containing_an_equals_sign_is_kept_whole() {
    let headers = headers_with("stashden_oidc=a=b=");

    assert_eq!(cookie(&headers, FLOW_COOKIE), Some("a=b="));
}

#[test]
fn everything_outside_the_unreserved_set_is_escaped_in_the_authorize_url() {
    assert_eq!(
        urlencoding("https://files.example/cb?x=1&y=a b"),
        "https%3A%2F%2Ffiles%2Eexample%2Fcb%3Fx%3D1%26y%3Da%20b"
    );
    assert_eq!(urlencoding("plain123"), "plain123");
}

#[tokio::test]
async fn password_reset_is_offered_only_with_a_password_and_a_mailer() {
    let (state, _dir) = offline(None).await;

    let without_mailer = Methods::of(&state, true);

    assert!(without_mailer.password);
    assert!(!without_mailer.password_reset);
    assert!(!without_mailer.oidc);
    assert!(without_mailer.browser);
}

#[tokio::test]
async fn a_configured_provider_is_advertised_and_a_disabled_password_hides_reset() {
    let (state, _dir) = offline(Some(provider("https://idp.example"))).await;

    let methods = Methods::of(&state, false);

    assert!(methods.oidc);
    assert!(!methods.password);
    assert!(!methods.password_reset);
}

#[tokio::test]
async fn beginning_without_a_provider_is_not_found() {
    let (state, _dir) = offline(None).await;

    assert!(matches!(begin(State(state)).await, Err(ApiError::NotFound)));
}

#[tokio::test]
async fn beginning_against_an_unreachable_provider_is_refused_before_a_flow_is_stored() {
    let (state, _dir) = offline(Some(provider("http://127.0.0.1:1"))).await;

    assert!(matches!(
        begin(State(state)).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_callback_without_a_provider_is_not_found() {
    let (state, _dir) = offline(None).await;
    let returned = Returned {
        code: "c".to_owned(),
        state: "s".to_owned(),
    };

    let outcome = callback(State(state), HeaderMap::new(), Json(returned)).await;

    assert!(matches!(outcome, Err(ApiError::NotFound)));
}

#[tokio::test]
async fn a_callback_from_a_browser_that_did_not_start_the_flow_is_refused() {
    let (state, _dir) = offline(Some(provider("https://idp.example"))).await;
    let returned = || Returned {
        code: "c".to_owned(),
        state: "attackers-state".to_owned(),
    };

    let no_cookie = callback(State(state.clone()), HeaderMap::new(), Json(returned())).await;
    let other_flow = callback(
        State(state),
        headers_with("stashden_oidc=victims-state"),
        Json(returned()),
    )
    .await;

    assert!(matches!(no_cookie, Err(ApiError::Unauthenticated)));
    assert!(
        matches!(other_flow, Err(ApiError::Unauthenticated)),
        "a live code and state in somebody else's browser must not finish the flow"
    );
}

#[tokio::test]
async fn a_matching_cookie_gets_past_the_browser_check_to_the_flow_lookup() {
    let (state, _dir) = offline(Some(provider("https://idp.example"))).await;
    let returned = Returned {
        code: "c".to_owned(),
        state: "mine".to_owned(),
    };

    let outcome = callback(
        State(state),
        headers_with("stashden_oidc=mine"),
        Json(returned),
    )
    .await;

    assert!(
        matches!(outcome, Err(ApiError::Database(_))),
        "the cookie check passed, so the next thing asked for is the stored flow"
    );
}

#[tokio::test]
async fn passwords_cannot_be_turned_off_while_no_provider_is_configured() {
    let (state, _dir) = offline(None).await;

    let outcome = set_methods(State(state), admin(), Json(NewMethods { password: false })).await;

    assert!(
        matches!(outcome, Err(ApiError::WrongKind { .. })),
        "turning the only way in off locks everybody out"
    );
}
