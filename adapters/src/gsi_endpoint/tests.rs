use std::net::TcpListener as StdListener;

use serde_json::json;

use super::*;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn token() -> GsiToken {
    GsiToken::parse(TOKEN).unwrap()
}

/// A port nothing listens on right now.
fn free_port() -> u16 {
    StdListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

async fn endpoint() -> (GsiEndpoint, mpsc::UnboundedReceiver<Post>) {
    let (posts, received) = mpsc::unbounded_channel();
    let endpoint = GsiEndpoint::start(free_port(), token(), posts)
        .await
        .unwrap();
    (endpoint, received)
}

async fn post(port: u16, body: impl Into<reqwest::Body>) -> u16 {
    reqwest::Client::new()
        .post(format!("http://127.0.0.1:{port}/"))
        .header("Content-Type", "application/json")
        .body(body)
        .send()
        .await
        .unwrap()
        .status()
        .as_u16()
}

// spec: 05 §4.2
#[tokio::test]
async fn passes_on_a_state_carrying_the_token_without_the_token() {
    let (endpoint, mut received) = endpoint().await;
    let state = json!({
        "provider": { "steamid": "76561198000000001" },
        "map": { "name": "de_dust2", "mode": "casual" },
        "auth": { "token": TOKEN },
    });
    assert_eq!(post(endpoint.port(), state.to_string()).await, 200);
    let got = received.recv().await.unwrap();
    assert_eq!(
        got.state,
        json!({
            "provider": { "steamid": "76561198000000001" },
            "map": { "name": "de_dust2", "mode": "casual" },
        })
    );
    assert!(got.at.0 > 0);
}

// spec: 05 §4.2
#[tokio::test]
async fn rejects_a_wrong_token_no_token_and_what_is_not_json() {
    let (endpoint, mut received) = endpoint().await;
    let wrong = json!({ "auth": { "token": "ffffffffffffffffffffffffffffffff" } });
    assert_eq!(post(endpoint.port(), wrong.to_string()).await, 401);
    assert_eq!(
        post(endpoint.port(), json!({ "map": {} }).to_string()).await,
        401
    );
    assert_eq!(post(endpoint.port(), "{ not json").await, 400);
    assert_eq!(post(endpoint.port(), "[1, 2]").await, 401);
    drop(endpoint);
    assert!(received.recv().await.is_none(), "nothing went on");
}

// spec: 05 §4.2
#[tokio::test]
async fn rejects_other_methods() {
    let (endpoint, _received) = endpoint().await;
    let status = reqwest::get(format!("http://127.0.0.1:{}/", endpoint.port()))
        .await
        .unwrap()
        .status();
    assert_eq!(status.as_u16(), 405);
}

// spec: 05 §4.2
#[tokio::test]
async fn rejects_a_body_over_the_limit() {
    let (endpoint, mut received) = endpoint().await;
    let padding = "x".repeat(MAX_BODY_BYTES);
    let state = json!({ "auth": { "token": TOKEN }, "padding": padding });
    assert_eq!(post(endpoint.port(), state.to_string()).await, 413);
    drop(endpoint);
    assert!(received.recv().await.is_none());
}

/// Holds `count` free ports in a row, from a range of `bases` below the ports Windows hands
/// out on its own (from 49152), so that tests running beside it cannot take one between.
fn hold_ports_in_a_row(bases: std::ops::Range<u16>, count: u16) -> (u16, Vec<StdListener>) {
    bases
        .step_by(usize::from(PORT_ATTEMPTS) * 2)
        .find_map(|base| {
            let held: Option<Vec<StdListener>> = (0..count)
                .map(|step| StdListener::bind(("127.0.0.1", base + step)).ok())
                .collect();
            Some((base, held?))
        })
        .expect("free ports in a row")
}

// spec: 05 §4.2
#[tokio::test]
async fn moves_to_the_next_port_when_the_preferred_one_is_taken() {
    let (port, mut held) = hold_ports_in_a_row(30_000..40_000, 2);
    held.pop();
    let (posts, _received) = mpsc::unbounded_channel();
    let endpoint = GsiEndpoint::start(port, token(), posts).await.unwrap();
    assert_eq!(endpoint.port(), port + 1);
}

// spec: 05 §4.2, 05 §4.4
#[tokio::test]
async fn ten_ports_taken_in_a_row_fail_the_start() {
    let (port, _held) = hold_ports_in_a_row(40_000..49_000, PORT_ATTEMPTS);
    let (posts, _received) = mpsc::unbounded_channel();
    assert!(GsiEndpoint::start(port, token(), posts).await.is_err());
}
