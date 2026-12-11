use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use getrandom::SysRng;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use rsa::RsaPrivateKey;
use rsa::pkcs1::{EncodeRsaPrivateKey, LineEnding};
use rsa::traits::PublicKeyParts;
use serde_json::{Value, json};

use super::*;

const CLIENT: &str = "stashden-client";

struct TestKey {
    pem: String,
    modulus: String,
}

fn test_key() -> &'static TestKey {
    static KEY: OnceLock<TestKey> = OnceLock::new();
    KEY.get_or_init(|| {
        let private = RsaPrivateKey::new(&mut SysRng, 2048).expect("generating the test key");
        let pem = private
            .to_pkcs1_pem(LineEnding::LF)
            .expect("encoding the test key")
            .to_string();
        let modulus = URL_SAFE_NO_PAD.encode(private.n().to_be_bytes());
        TestKey { pem, modulus }
    })
}

fn modulus() -> &'static str {
    &test_key().modulus
}

#[derive(Default)]
struct Provider {
    issuer: Mutex<String>,
    keys: Mutex<Value>,
    token_response: Mutex<Option<String>>,
    form: Mutex<HashMap<String, String>>,
}

struct Idp {
    base: String,
    provider: Arc<Provider>,
}

impl Idp {
    async fn start() -> Self {
        let provider = Arc::new(Provider::default());
        let app = Router::new()
            .route("/.well-known/openid-configuration", get(discovery))
            .route("/token", post(token))
            .route("/jwks", get(jwks))
            .with_state(provider.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("binding the fake provider");
        let base = format!("http://{}", listener.local_addr().expect("address"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        *provider.issuer.lock().unwrap() = base.clone();
        *provider.keys.lock().unwrap() = json!([{"kid": "k1", "n": modulus(), "e": "AQAB"}]);
        Self { base, provider }
    }

    fn discovery(&self) -> Discovery {
        Discovery {
            issuer: self.base.clone(),
            authorization_endpoint: format!("{}/authorize", self.base),
            token_endpoint: format!("{}/token", self.base),
            jwks_uri: format!("{}/jwks", self.base),
        }
    }

    fn serve_token(&self, body: impl Into<String>) {
        *self.provider.token_response.lock().unwrap() = Some(body.into());
    }

    fn serve_id_token(&self, token: &str) {
        self.serve_token(json!({ "id_token": token }).to_string());
    }

    fn serve_keys(&self, keys: Value) {
        *self.provider.keys.lock().unwrap() = keys;
    }

    fn say_issuer_is(&self, issuer: &str) {
        *self.provider.issuer.lock().unwrap() = issuer.to_owned();
    }

    fn posted(&self) -> HashMap<String, String> {
        self.provider.form.lock().unwrap().clone()
    }
}

fn discovery_document(provider: &Provider, base: &str) -> Value {
    json!({
        "issuer": provider.issuer.lock().unwrap().clone(),
        "authorization_endpoint": format!("{base}/authorize"),
        "token_endpoint": format!("{base}/token"),
        "jwks_uri": format!("{base}/jwks"),
    })
}

async fn discovery(
    State(provider): State<Arc<Provider>>,
    headers: axum::http::HeaderMap,
) -> Json<Value> {
    let host = headers
        .get("host")
        .and_then(|host| host.to_str().ok())
        .unwrap_or_default();
    Json(discovery_document(&provider, &format!("http://{host}")))
}

async fn token(
    State(provider): State<Arc<Provider>>,
    Form(form): Form<HashMap<String, String>>,
) -> impl IntoResponse {
    *provider.form.lock().unwrap() = form;
    provider
        .token_response
        .lock()
        .unwrap()
        .clone()
        .unwrap_or_else(|| "{}".to_owned())
}

async fn jwks(State(provider): State<Arc<Provider>>) -> Json<Value> {
    Json(json!({ "keys": provider.keys.lock().unwrap().clone() }))
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn good_claims(issuer: &str) -> Value {
    json!({
        "sub": "subject-1",
        "iss": issuer,
        "aud": CLIENT,
        "exp": now() + 600,
        "email": "someone@example.com",
        "email_verified": true,
        "name": "Some One",
    })
}

fn sign(claims: &Value, kid: Option<&str>) -> String {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = kid.map(ToOwned::to_owned);
    jsonwebtoken::encode(
        &header,
        claims,
        &EncodingKey::from_rsa_pem(test_key().pem.as_bytes()).expect("test key"),
    )
    .expect("signing")
}

async fn exchange(idp: &Idp) -> Result<Claims, ApiError> {
    claims_for(
        &reqwest::Client::new(),
        &idp.discovery(),
        CLIENT,
        "the-secret",
        "https://files.example/callback",
        "the-code",
        "the-verifier",
    )
    .await
}

#[tokio::test]
async fn discovery_returns_the_endpoints_the_provider_advertises() {
    let idp = Idp::start().await;

    let found = discover(&reqwest::Client::new(), &idp.base)
        .await
        .expect("discovery");

    assert_eq!(found.token_endpoint, format!("{}/token", idp.base));
    assert_eq!(found.jwks_uri, format!("{}/jwks", idp.base));
}

#[tokio::test]
async fn a_trailing_slash_on_the_configured_issuer_still_matches() {
    let idp = Idp::start().await;

    let found = discover(&reqwest::Client::new(), &format!("{}/", idp.base)).await;

    assert!(found.is_ok(), "{found:?}");
}

#[tokio::test]
async fn a_document_naming_another_issuer_is_not_this_providers() {
    let idp = Idp::start().await;
    idp.say_issuer_is("https://evil.example");

    let found = discover(&reqwest::Client::new(), &idp.base).await;

    assert!(matches!(found, Err(ApiError::Unauthenticated)));
}

#[tokio::test]
async fn an_unreachable_provider_is_an_authentication_failure() {
    let found = discover(&reqwest::Client::new(), "http://127.0.0.1:1").await;

    assert!(matches!(found, Err(ApiError::Unauthenticated)));
}

#[tokio::test]
async fn a_discovery_document_that_is_not_json_is_an_authentication_failure() {
    let idp = Idp::start().await;

    let found = discover(
        &reqwest::Client::new(),
        &format!("{}/jwks/nothing", idp.base),
    )
    .await;

    assert!(matches!(found, Err(ApiError::Unauthenticated)));
}

#[tokio::test]
async fn a_valid_token_yields_its_claims_and_the_code_goes_out_with_the_verifier() {
    let idp = Idp::start().await;
    idp.serve_id_token(&sign(&good_claims(&idp.base), Some("k1")));

    let claims = exchange(&idp).await.expect("claims");

    assert_eq!(claims.sub, "subject-1");
    assert_eq!(claims.email.as_deref(), Some("someone@example.com"));
    assert!(claims.email_verified);
    let posted = idp.posted();
    assert_eq!(posted["grant_type"], "authorization_code");
    assert_eq!(posted["code"], "the-code");
    assert_eq!(posted["code_verifier"], "the-verifier");
    assert_eq!(posted["redirect_uri"], "https://files.example/callback");
    assert_eq!(posted["client_id"], CLIENT);
    assert_eq!(posted["client_secret"], "the-secret");
}

#[tokio::test]
async fn a_token_without_the_verified_claim_comes_back_unverified() {
    let idp = Idp::start().await;
    let mut claims = good_claims(&idp.base);
    claims.as_object_mut().unwrap().remove("email_verified");
    idp.serve_id_token(&sign(&claims, Some("k1")));

    let claims = exchange(&idp).await.expect("claims");

    assert!(!claims.email_verified);
}

#[tokio::test]
async fn a_token_for_another_client_is_refused() {
    let idp = Idp::start().await;
    let mut claims = good_claims(&idp.base);
    claims["aud"] = json!("somebody-elses-client");
    idp.serve_id_token(&sign(&claims, Some("k1")));

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_from_another_issuer_is_refused_even_with_a_key_from_this_jwks() {
    let idp = Idp::start().await;
    let mut claims = good_claims(&idp.base);
    claims["iss"] = json!("https://another-tenant.example");
    idp.serve_id_token(&sign(&claims, Some("k1")));

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn an_expired_token_is_refused() {
    let idp = Idp::start().await;
    let mut claims = good_claims(&idp.base);
    claims["exp"] = json!(now() - 3600);
    idp.serve_id_token(&sign(&claims, Some("k1")));

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_missing_a_required_claim_is_refused() {
    let idp = Idp::start().await;
    let mut claims = good_claims(&idp.base);
    claims.as_object_mut().unwrap().remove("aud");
    idp.serve_id_token(&sign(&claims, Some("k1")));

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_with_a_tampered_signature_is_refused() {
    let idp = Idp::start().await;
    let token = sign(&good_claims(&idp.base), Some("k1"));
    let (head, signature) = token.rsplit_once('.').unwrap();
    let flipped = if signature.starts_with('A') { 'B' } else { 'A' };
    idp.serve_id_token(&format!("{head}.{flipped}{}", &signature[1..]));

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_whose_payload_was_swapped_after_signing_is_refused() {
    let idp = Idp::start().await;
    let honest = sign(&good_claims(&idp.base), Some("k1"));
    let mut forged_claims = good_claims(&idp.base);
    forged_claims["email"] = json!("admin@example.com");
    let forged = sign(&forged_claims, Some("k1"));
    let swapped = format!(
        "{}.{}.{}",
        honest.split('.').next().unwrap(),
        forged.split('.').nth(1).unwrap(),
        honest.split('.').nth(2).unwrap()
    );
    idp.serve_id_token(&swapped);

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_signed_with_a_symmetric_algorithm_is_refused() {
    let idp = Idp::start().await;
    let token = jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &good_claims(&idp.base),
        &EncodingKey::from_secret(modulus().as_bytes()).expect("secret"),
    )
    .expect("signing");
    idp.serve_id_token(&token);

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_naming_a_key_the_provider_does_not_publish_is_refused() {
    let idp = Idp::start().await;
    idp.serve_id_token(&sign(&good_claims(&idp.base), Some("rotated-away")));

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_naming_no_key_uses_the_only_one_published() {
    let idp = Idp::start().await;
    idp.serve_id_token(&sign(&good_claims(&idp.base), None));

    assert!(exchange(&idp).await.is_ok());
}

#[tokio::test]
async fn a_token_naming_no_key_among_several_is_refused() {
    let idp = Idp::start().await;
    idp.serve_keys(json!([
        {"kid": "k1", "n": modulus(), "e": "AQAB"},
        {"kid": "k2", "n": modulus(), "e": "AQAB"},
    ]));
    idp.serve_id_token(&sign(&good_claims(&idp.base), None));

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn the_key_the_header_names_is_picked_out_of_several() {
    let idp = Idp::start().await;
    idp.serve_keys(json!([
        {"kid": "decoy", "n": "AQAB", "e": "AQAB"},
        {"kid": "k1", "n": modulus(), "e": "AQAB"},
    ]));
    idp.serve_id_token(&sign(&good_claims(&idp.base), Some("k1")));

    assert!(exchange(&idp).await.is_ok());
}

#[tokio::test]
async fn a_published_key_without_its_components_is_refused() {
    let idp = Idp::start().await;
    idp.serve_keys(json!([{"kid": "k1"}]));
    idp.serve_id_token(&sign(&good_claims(&idp.base), Some("k1")));

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_that_is_not_a_jwt_is_refused_before_the_keys_are_fetched() {
    let idp = Idp::start().await;
    idp.serve_id_token("not-a-jwt");

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn a_token_response_without_an_id_token_is_refused() {
    let idp = Idp::start().await;
    idp.serve_token(r#"{"access_token":"only"}"#);

    assert!(matches!(
        exchange(&idp).await,
        Err(ApiError::Unauthenticated)
    ));
}

#[tokio::test]
async fn an_unreachable_token_endpoint_is_an_authentication_failure() {
    let idp = Idp::start().await;
    let mut provider = idp.discovery();
    provider.token_endpoint = "http://127.0.0.1:1/token".to_owned();

    let outcome = claims_for(
        &reqwest::Client::new(),
        &provider,
        CLIENT,
        "secret",
        "https://files.example/callback",
        "code",
        "verifier",
    )
    .await;

    assert!(matches!(outcome, Err(ApiError::Unauthenticated)));
}

#[tokio::test]
async fn an_unreachable_jwks_is_an_authentication_failure() {
    let idp = Idp::start().await;
    idp.serve_id_token(&sign(&good_claims(&idp.base), Some("k1")));
    let mut provider = idp.discovery();
    provider.jwks_uri = "http://127.0.0.1:1/jwks".to_owned();

    let outcome = claims_for(
        &reqwest::Client::new(),
        &provider,
        CLIENT,
        "secret",
        "https://files.example/callback",
        "code",
        "verifier",
    )
    .await;

    assert!(matches!(outcome, Err(ApiError::Unauthenticated)));
}

#[test]
fn a_refusal_and_a_failure_keep_their_own_messages() {
    let refused: RefusedOrFailed = Refused::Unverified.into();
    assert_eq!(
        refused.to_string(),
        "the provider did not vouch for this address"
    );

    let failed: RefusedOrFailed = sqlx::Error::RowNotFound.into();
    assert!(matches!(
        failed,
        RefusedOrFailed::Failed(ApiError::Database(_))
    ));
}
