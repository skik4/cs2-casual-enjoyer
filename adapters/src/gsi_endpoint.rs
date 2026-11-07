//! The local HTTP endpoint CS2 posts its game state to (05 §4.2).

use std::convert::Infallible;
use std::io;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use casual_core::gsi::{GsiToken, HOST};
use casual_core::time::UnixMs;
use http_body_util::{BodyExt as _, Empty};
use hyper::body::{Bytes, Incoming};
use hyper::header::{CONNECTION, HeaderValue};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// The port tried first when `gsi.json` has none: 0.9.7's, with no recorded reason
/// (05 §4.1, S18). Kept, so that a cfg 0.9 wrote stays right.
pub const DEFAULT_PORT: u16 = 47731;

/// Ports tried in all, the preferred one and the next ones while each is taken: 0.9.7's,
/// with no recorded reason (05 §4.2, S18).
pub const PORT_ATTEMPTS: u16 = 10;

/// The largest post taken: 0.9.7's, with no recorded reason (05 §4.2, S18).
pub const MAX_BODY_BYTES: usize = 256 * 1024;

/// A game state CS2 posted, without its `auth` block, and when it came.
#[derive(Debug, Clone, PartialEq)]
pub struct Post {
    /// When the post came.
    pub at: UnixMs,
    /// The state.
    pub state: Value,
}

/// The endpoint, listening until dropped.
#[derive(Debug)]
pub struct GsiEndpoint {
    port: u16,
    task: JoinHandle<()>,
}

impl GsiEndpoint {
    /// Listens on 127.0.0.1 at `preferred`, or at the next port while one is taken, ten in
    /// all, and hands every accepted post to `posts` (05 §4.2).
    ///
    /// A port Windows keeps for itself, as Hyper-V does with whole ranges, counts as taken
    /// too: 0.9.7 failed the setup on it (1.0).
    ///
    /// # Errors
    ///
    /// Ten ports taken, or any other refusal to listen.
    pub async fn start(
        preferred: u16,
        token: GsiToken,
        posts: mpsc::UnboundedSender<Post>,
    ) -> io::Result<Self> {
        let (listener, port) = bind(preferred).await?;
        let token = Arc::new(token);
        let task = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let token = Arc::clone(&token);
                let posts = posts.clone();
                tokio::spawn(async move {
                    let service = service_fn(move |request| {
                        handle(request, Arc::clone(&token), posts.clone())
                    });
                    // A connection that breaks off harms nothing.
                    let _ = http1::Builder::new()
                        .serve_connection(TokioIo::new(stream), service)
                        .await;
                });
            }
        });
        Ok(Self { port, task })
    }

    /// The port it listens on, which the cfg names and `gsi.json` keeps.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// Stops listening, and returns once the port is free again. Dropping the endpoint
    /// stops it too, but frees the port only when its task next runs.
    pub async fn close(mut self) {
        self.task.abort();
        let _ = (&mut self.task).await;
    }
}

impl Drop for GsiEndpoint {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn bind(preferred: u16) -> io::Result<(TcpListener, u16)> {
    let mut last_error = None;
    for port in (0..PORT_ATTEMPTS).filter_map(|step| preferred.checked_add(step)) {
        let address = SocketAddrV4::new(Ipv4Addr::from(HOST), port);
        match TcpListener::bind(address).await {
            Ok(listener) => return Ok((listener, port)),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::AddrInUse | io::ErrorKind::PermissionDenied
                ) =>
            {
                last_error = Some(error);
            }
            Err(error) => return Err(error),
        }
    }
    Err(last_error.unwrap_or_else(|| io::Error::from(io::ErrorKind::AddrInUse)))
}

/// Checks a request in the order of 05 §4.2 and answers it.
async fn handle(
    request: Request<Incoming>,
    token: Arc<GsiToken>,
    posts: mpsc::UnboundedSender<Post>,
) -> Result<Response<Empty<Bytes>>, Infallible> {
    if request.method() != Method::POST {
        return Ok(answer(StatusCode::METHOD_NOT_ALLOWED));
    }
    let Some(body) = read_body(request.into_body()).await else {
        return Ok(too_big());
    };
    let Ok(mut state) = serde_json::from_slice::<Value>(&body) else {
        return Ok(answer(StatusCode::BAD_REQUEST));
    };
    if state["auth"]["token"].as_str() != Some(token.expose()) {
        return Ok(answer(StatusCode::UNAUTHORIZED));
    }
    if let Some(fields) = state.as_object_mut() {
        fields.remove("auth");
    }
    let _ = posts.send(Post { at: now(), state });
    Ok(answer(StatusCode::OK))
}

/// The body, or none when it is over [`MAX_BODY_BYTES`]. The rest of a body over the limit
/// is read and dropped, so that the sender gets its 413 rather than a broken connection.
/// A body that breaks off reads as what came of it, which is no JSON.
async fn read_body(mut body: Incoming) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut over = false;
    while let Some(Ok(frame)) = body.frame().await {
        let Ok(data) = frame.into_data() else {
            continue;
        };
        if over || bytes.len() + data.len() > MAX_BODY_BYTES {
            over = true;
            bytes = Vec::new();
        } else {
            bytes.extend_from_slice(&data);
        }
    }
    (!over).then_some(bytes)
}

fn answer(status: StatusCode) -> Response<Empty<Bytes>> {
    let mut response = Response::new(Empty::new());
    *response.status_mut() = status;
    response
}

/// 413, closing the connection, so the rest of the body goes nowhere (05 §4.2).
fn too_big() -> Response<Empty<Bytes>> {
    let mut response = answer(StatusCode::PAYLOAD_TOO_LARGE);
    response
        .headers_mut()
        .insert(CONNECTION, HeaderValue::from_static("close"));
    response
}

fn now() -> UnixMs {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    UnixMs(i64::try_from(since_epoch.as_millis()).unwrap_or(i64::MAX))
}

#[cfg(test)]
mod tests;
