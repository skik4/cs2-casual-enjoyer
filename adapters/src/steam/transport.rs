//! The one way the app reaches the Steam Web API: a GET over HTTPS with a timeout (06 §2,
//! §6).

use std::future::Future;
use std::time::Duration;

/// How long a request may take before it counts as no answer (06 §6).
///
/// Steam answers in well under a second: 22 ids in about 0.3 s (measured 2026-10-25). So
/// this only ends a request that hangs, which before 0.9.7 held up the join loop or the
/// maps refresh until the connection broke (commit 4d53e73).
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// What Steam answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpAnswer {
    /// The HTTP status.
    pub status: u16,
    /// The body, unread.
    pub body: Vec<u8>,
}

/// No answer at all (06 §2). Which of the two it was only goes to the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoAnswer {
    /// Steam took longer than [`REQUEST_TIMEOUT`].
    TimedOut,
    /// Steam could not be reached: no network, DNS, TLS or a broken connection.
    Unreachable,
}

/// Sends a request to Steam. The app has one: [`HttpTransport`]; tests play Steam with their
/// own.
pub trait Transport: Send + Sync + 'static {
    /// Sends a GET to `url`, which holds the credential, and reads the whole answer.
    fn get(&self, url: &str) -> impl Future<Output = Result<HttpAnswer, NoAnswer>> + Send;
}

/// The transport over the network.
///
/// - Every call is a GET: Steam answers a POST to `GetPlayerLinkDetails` with 405
///   (measured 2026-10-30).
/// - HTTPS only, and no redirect is followed: the query holds the credential, and a
///   redirect would hand the whole URL on as its `Referer`.
/// - Failures keep only their kind: the HTTP library's errors name the URL.
#[derive(Debug, Clone)]
pub struct HttpTransport {
    client: reqwest::Client,
}

impl HttpTransport {
    /// The transport the app uses.
    ///
    /// # Errors
    ///
    /// When Windows' TLS cannot be set up.
    pub fn new() -> Result<Self, reqwest::Error> {
        Self::build(true)
    }

    fn build(https_only: bool) -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .referer(false)
            .https_only(https_only)
            .build()?;
        Ok(Self { client })
    }
}

impl Transport for HttpTransport {
    async fn get(&self, url: &str) -> Result<HttpAnswer, NoAnswer> {
        let response = self.client.get(url).send().await.map_err(no_answer)?;
        let status = response.status().as_u16();
        let body = response.bytes().await.map_err(no_answer)?;
        Ok(HttpAnswer {
            status,
            body: body.to_vec(),
        })
    }
}

/// The kind of a failure, and nothing else of it: its text names the URL, credential
/// included (06 §2, 07 S8).
#[allow(
    clippy::needless_pass_by_value,
    reason = "the error is dropped here on purpose, so its URL goes nowhere"
)]
fn no_answer(error: reqwest::Error) -> NoAnswer {
    if error.is_timeout() {
        NoAnswer::TimedOut
    } else {
        NoAnswer::Unreachable
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    /// A stand-in for Steam on 127.0.0.1. It answers every request with `reply`, a whole
    /// HTTP response, or holds it forever without one, and keeps each request's head.
    async fn fake_steam(reply: Option<&'static str>) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let heads = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&heads);
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let seen = Arc::clone(&seen);
                tokio::spawn(async move {
                    let mut head = Vec::new();
                    let mut buffer = [0; 1024];
                    while !head.windows(4).any(|window| window == b"\r\n\r\n") {
                        match socket.read(&mut buffer).await {
                            Ok(0) | Err(_) => return,
                            Ok(read) => head.extend_from_slice(&buffer[..read]),
                        }
                    }
                    seen.lock()
                        .unwrap()
                        .push(String::from_utf8_lossy(&head).into_owned());
                    match reply {
                        Some(reply) => {
                            let _ = socket.write_all(reply.as_bytes()).await;
                            let _ = socket.shutdown().await;
                        }
                        None => std::future::pending().await,
                    }
                });
            }
        });
        (base, heads)
    }

    fn plain_http() -> HttpTransport {
        HttpTransport::build(false).unwrap()
    }

    // spec: 06 §2
    #[tokio::test]
    async fn passes_steams_status_and_body_through() {
        let (base, heads) = fake_steam(Some(
            "HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\n\
             Content-Length: 10\r\nConnection: close\r\n\r\n{\"a\": \"b\"}",
        ))
        .await;
        let answer = plain_http().get(&format!("{base}/I/M/v1/?key=K&x=1")).await;
        assert_eq!(
            answer,
            Ok(HttpAnswer {
                status: 503,
                body: b"{\"a\": \"b\"}".to_vec()
            })
        );
        assert!(heads.lock().unwrap()[0].starts_with("GET /I/M/v1/?key=K&x=1 HTTP/1.1\r\n"));
    }

    // spec: 06 §6
    #[tokio::test(start_paused = true)]
    async fn a_request_that_hangs_is_no_answer_after_the_timeout() {
        let (base, _) = fake_steam(None).await;
        let start = tokio::time::Instant::now();
        let answer = plain_http().get(&format!("{base}/hang")).await;
        assert_eq!(answer, Err(NoAnswer::TimedOut));
        assert!(start.elapsed() >= REQUEST_TIMEOUT, "{:?}", start.elapsed());
    }

    // spec: 06 §2
    #[tokio::test]
    async fn steam_out_of_reach_is_no_answer() {
        // Port 0 cannot be connected to, so this fails at once; a closed port takes Windows
        // about 2 s of retries to give up on.
        let answer = plain_http().get("http://127.0.0.1:0/x").await;
        assert_eq!(answer, Err(NoAnswer::Unreachable));
    }

    // spec: 06 §2
    #[tokio::test]
    async fn a_redirect_is_not_followed() {
        let (base, heads) = fake_steam(Some(
            "HTTP/1.1 302 Found\r\nLocation: /elsewhere\r\nContent-Length: 0\r\n\
             Connection: close\r\n\r\n",
        ))
        .await;
        let answer = plain_http()
            .get(&format!("{base}/x?access_token=T"))
            .await
            .unwrap();
        assert_eq!(answer.status, 302);
        let heads = heads.lock().unwrap();
        assert_eq!(heads.len(), 1, "{heads:?}");
        assert!(!heads[0].to_ascii_lowercase().contains("referer"));
    }

    // spec: 06 §2
    #[tokio::test]
    async fn the_app_never_sends_a_request_in_the_clear() {
        let (base, heads) = fake_steam(Some("HTTP/1.1 200 OK\r\n\r\n")).await;
        let answer = HttpTransport::new()
            .unwrap()
            .get(&format!("{base}/x?key=K"))
            .await;
        assert_eq!(answer, Err(NoAnswer::Unreachable));
        assert!(heads.lock().unwrap().is_empty());
    }
}
