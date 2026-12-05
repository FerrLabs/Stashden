use std::process::{Command, Stdio};
use std::time::Duration;

use percent_encoding::percent_decode_str;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use uuid::Uuid;

use crate::remote::{Remote, RemoteError, Session};

const WAIT: Duration = Duration::from_secs(300);
const REQUEST_LIMIT: usize = 16 * 1024;

const DONE: &str = "<!doctype html><meta charset=\"utf-8\"><title>Stashden</title>\
<p>Signed in. You can close this tab and go back to Stashden.</p>";

struct Handoff {
    listener: TcpListener,
    nonce: String,
}

impl Handoff {
    async fn bind() -> Result<Self, RemoteError> {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .await
            .map_err(|error| browser(&error))?;
        Ok(Self {
            listener,
            nonce: Uuid::now_v7().simple().to_string(),
        })
    }

    fn address(&self, base: &str) -> Result<String, RemoteError> {
        let port = self
            .listener
            .local_addr()
            .map_err(|error| browser(&error))?
            .port();
        Ok(format!(
            "{base}/?loopback_port={port}&loopback_nonce={}",
            self.nonce
        ))
    }

    async fn session(self) -> Result<Session, RemoteError> {
        timeout(WAIT, self.accept())
            .await
            .map_err(|_| RemoteError::Browser("nothing came back from the browser".to_owned()))?
    }

    async fn accept(&self) -> Result<Session, RemoteError> {
        loop {
            let (mut stream, _) = self
                .listener
                .accept()
                .await
                .map_err(|error| browser(&error))?;
            let Some(line) = request_line(&mut stream).await else {
                continue;
            };
            match session_in(&line, &self.nonce) {
                Some(session) => {
                    respond(&mut stream, "200 OK", DONE).await;
                    return Ok(session);
                }
                None => respond(&mut stream, "404 Not Found", "").await,
            }
        }
    }
}

async fn request_line(stream: &mut TcpStream) -> Option<String> {
    let mut received = Vec::new();
    let mut chunk = [0_u8; 1024];
    while !received.contains(&b'\n') && received.len() < REQUEST_LIMIT {
        let read = timeout(Duration::from_secs(5), stream.read(&mut chunk))
            .await
            .ok()?
            .ok()?;
        if read == 0 {
            break;
        }
        received.extend_from_slice(&chunk[..read]);
    }
    let end = received.iter().position(|byte| *byte == b'\n')?;
    String::from_utf8(received[..end].to_vec())
        .ok()
        .map(|line| line.trim_end().to_owned())
}

async fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    let message = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(message.as_bytes()).await;
    let _ = stream.shutdown().await;
}

fn session_in(line: &str, nonce: &str) -> Option<Session> {
    let mut parts = line.split(' ');
    if parts.next()? != "GET" {
        return None;
    }
    let (_, query) = parts.next()?.split_once('?')?;

    let mut token = None;
    let mut expires_in = None;
    let mut carried = None;
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=')?;
        let value = percent_decode_str(value).decode_utf8().ok()?.into_owned();
        match key {
            "token" => token = Some(value),
            "expires_in" => expires_in = value.parse::<i64>().ok(),
            "nonce" => carried = Some(value),
            _ => {}
        }
    }

    if carried.as_deref() != Some(nonce) {
        return None;
    }
    Some(Session {
        token: token.filter(|token| !token.is_empty())?,
        expires_in: expires_in?,
    })
}

fn browser(source: &std::io::Error) -> RemoteError {
    RemoteError::Browser(source.to_string())
}

fn open_in_browser(address: &str) -> bool {
    let mut command = if cfg!(target_os = "windows") {
        let mut command = Command::new("rundll32");
        command.args(["url.dll,FileProtocolHandler", address]);
        command
    } else if cfg!(target_os = "macos") {
        let mut command = Command::new("open");
        command.arg(address);
        command
    } else {
        let mut command = Command::new("xdg-open");
        command.arg(address);
        command
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

impl Remote {
    pub async fn login_in_browser(
        base_url: &str,
        announce: impl FnOnce(&str),
    ) -> Result<(Self, Session), RemoteError> {
        let base = base_url.trim_end_matches('/');
        let handoff = Handoff::bind().await?;
        let address = handoff.address(base)?;
        announce(&address);
        open_in_browser(&address);

        let session = handoff.session().await?;
        let remote = Self::new(base, session.token.clone())?;
        Ok((remote, session))
    }

    pub fn reset_password_in_browser(base_url: &str) -> Result<(), RemoteError> {
        let address = reset_address(base_url);
        if open_in_browser(&address) {
            Ok(())
        } else {
            Err(RemoteError::Browser(format!(
                "no browser could be opened, visit {address}"
            )))
        }
    }
}

fn reset_address(base_url: &str) -> String {
    format!("{}/#/reset-password", base_url.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONCE: &str = "0123456789abcdef";

    #[test]
    fn the_reset_page_is_the_web_app_route_on_the_server_whatever_its_trailing_slash() {
        assert_eq!(
            reset_address("https://files.example.com"),
            "https://files.example.com/#/reset-password"
        );
        assert_eq!(
            reset_address("https://files.example.com/"),
            "https://files.example.com/#/reset-password"
        );
    }

    #[test]
    fn a_request_carrying_the_nonce_yields_the_session() {
        let line = format!("GET /?token=abc.def.ghi&expires_in=3600&nonce={NONCE} HTTP/1.1");
        let session = session_in(&line, NONCE).expect("a session");
        assert_eq!(session.token, "abc.def.ghi");
        assert_eq!(session.expires_in, 3600);
    }

    #[test]
    fn a_request_with_another_nonce_is_not_a_session() {
        let line = "GET /?token=abc&expires_in=60&nonce=somebody-elses HTTP/1.1";
        assert!(session_in(line, NONCE).is_none());
    }

    #[test]
    fn a_request_without_a_nonce_is_not_a_session() {
        assert!(session_in("GET /?token=abc&expires_in=60 HTTP/1.1", NONCE).is_none());
    }

    #[test]
    fn a_favicon_request_is_not_a_session() {
        assert!(session_in("GET /favicon.ico HTTP/1.1", NONCE).is_none());
    }

    #[test]
    fn an_empty_token_is_not_a_session() {
        let line = format!("GET /?token=&expires_in=60&nonce={NONCE} HTTP/1.1");
        assert!(session_in(&line, NONCE).is_none());
    }

    #[test]
    fn only_a_get_counts() {
        let line = format!("POST /?token=abc&expires_in=60&nonce={NONCE} HTTP/1.1");
        assert!(session_in(&line, NONCE).is_none());
    }

    #[test]
    fn a_token_is_percent_decoded() {
        let line = format!("GET /?token=a%2Bb%3D%3D&expires_in=60&nonce={NONCE} HTTP/1.1");
        assert_eq!(session_in(&line, NONCE).expect("a session").token, "a+b==");
    }

    #[test]
    fn a_missing_or_unreadable_lifetime_is_not_a_session() {
        let without = format!("GET /?token=abc&nonce={NONCE} HTTP/1.1");
        let words = format!("GET /?token=abc&expires_in=soon&nonce={NONCE} HTTP/1.1");
        assert!(session_in(&without, NONCE).is_none());
        assert!(session_in(&words, NONCE).is_none());
    }

    #[test]
    fn a_missing_token_is_not_a_session() {
        let line = format!("GET /?expires_in=60&nonce={NONCE} HTTP/1.1");
        assert!(session_in(&line, NONCE).is_none());
    }

    #[test]
    fn a_parameter_without_a_value_or_with_invalid_utf8_spoils_the_request() {
        let bare = format!("GET /?token=abc&expires_in=60&nonce={NONCE}&flag HTTP/1.1");
        let invalid = format!("GET /?token=%ff&expires_in=60&nonce={NONCE} HTTP/1.1");
        assert!(session_in(&bare, NONCE).is_none());
        assert!(session_in(&invalid, NONCE).is_none());
    }

    #[test]
    fn the_nonce_must_arrive_under_its_own_name() {
        let line = format!("GET /?token=abc&expires_in=60&state={NONCE} HTTP/1.1");
        assert!(session_in(&line, NONCE).is_none());
    }

    #[test]
    fn an_empty_request_line_is_not_a_session() {
        assert!(session_in("", NONCE).is_none());
        assert!(session_in("GET", NONCE).is_none());
    }

    #[tokio::test]
    async fn the_address_points_the_web_app_at_the_loopback_listener_with_a_fresh_nonce() {
        let first = Handoff::bind().await.expect("bound");
        let second = Handoff::bind().await.expect("bound");
        let port = first.listener.local_addr().expect("address").port();

        let address = first.address("https://files.example.com").expect("address");
        assert_eq!(
            address,
            format!(
                "https://files.example.com/?loopback_port={port}&loopback_nonce={}",
                first.nonce
            )
        );
        assert_eq!(first.nonce.len(), 32);
        assert!(first.nonce.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(first.nonce, second.nonce);
    }

    async fn line_from(chunks: &[&[u8]]) -> Option<String> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bound");
        let port = listener.local_addr().expect("address").port();
        let pieces: Vec<Vec<u8>> = chunks.iter().map(|chunk| chunk.to_vec()).collect();
        let writer = tokio::spawn(async move {
            let mut client = TcpStream::connect(("127.0.0.1", port))
                .await
                .expect("connected");
            for piece in pieces {
                let _ = client.write_all(&piece).await;
                let _ = client.flush().await;
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        });
        let (mut stream, _) = listener.accept().await.expect("accepted");
        let line = request_line(&mut stream).await;
        writer.await.expect("joined");
        line
    }

    #[tokio::test]
    async fn the_request_line_is_read_even_when_it_arrives_in_pieces() {
        let line = line_from(&[b"GET /?tok", b"en=abc HTTP/1.1\r", b"\nHost: x\r\n\r\n"]).await;
        assert_eq!(line.as_deref(), Some("GET /?token=abc HTTP/1.1"));
    }

    #[tokio::test]
    async fn a_connection_that_closes_before_a_full_line_yields_nothing() {
        assert_eq!(line_from(&[b"GET /?tok"]).await, None);
        assert_eq!(line_from(&[]).await, None);
    }

    #[tokio::test]
    async fn a_line_that_is_not_utf8_yields_nothing() {
        assert_eq!(line_from(&[b"GET /\xff\xfe HTTP/1.1\r\n"]).await, None);
    }

    #[tokio::test]
    async fn an_endless_line_is_cut_off_at_the_request_limit() {
        let flood = vec![b'a'; REQUEST_LIMIT + 2048];
        assert_eq!(line_from(&[&flood]).await, None);
    }

    #[tokio::test]
    async fn the_listener_waits_past_a_stray_request_for_the_real_one() {
        let handoff = Handoff::bind().await.expect("bound");
        let port = handoff.listener.local_addr().expect("address").port();
        let nonce = handoff.nonce.clone();

        let waiting = tokio::spawn(handoff.session());

        let mut stray = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connected");
        stray
            .write_all(b"GET /favicon.ico HTTP/1.1\r\n\r\n")
            .await
            .expect("sent");
        let mut answer = String::new();
        stray.read_to_string(&mut answer).await.expect("answered");
        assert!(answer.starts_with("HTTP/1.1 404"));

        let mut real = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connected");
        let request = format!(
            "GET /?token=the-token&expires_in=900&nonce={nonce} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"
        );
        real.write_all(request.as_bytes()).await.expect("sent");
        let mut answer = String::new();
        real.read_to_string(&mut answer).await.expect("answered");
        assert!(answer.starts_with("HTTP/1.1 200"));

        let session = waiting.await.expect("joined").expect("a session");
        assert_eq!(session.token, "the-token");
        assert_eq!(session.expires_in, 900);
    }
}
