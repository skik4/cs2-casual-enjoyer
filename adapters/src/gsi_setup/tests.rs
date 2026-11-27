use std::fs;
use std::net::TcpListener as StdListener;
use std::path::PathBuf;

use casual_core::gsi::CFG_FILE_NAME;
use serde_json::{Value, json};

use super::*;
use crate::locate::find_cs2_dir;
use crate::test_dir::TestDir;

/// A Steam folder with CS2 in it, its `cfg` folder made when `with_cfg_folder`.
fn steam_with_cs2(dir: &TestDir, with_cfg_folder: bool) -> (PathBuf, PathBuf) {
    let steam = dir.path().join("Steam");
    let steamapps = steam.join("steamapps");
    let cs2 = steamapps
        .join("common")
        .join("Counter-Strike Global Offensive");
    fs::create_dir_all(cs2.join("game").join("csgo")).unwrap();
    if with_cfg_folder {
        fs::create_dir_all(cs2.join("game").join("csgo").join("cfg")).unwrap();
    }
    fs::write(
        steamapps.join("appmanifest_730.acf"),
        "\"AppState\" { \"installdir\" \"Counter-Strike Global Offensive\" }",
    )
    .unwrap();
    (steam, cs2)
}

/// A data folder whose `gsi.json` names a port free right now, outside the ranges other
/// tests and Windows hand out, and no token.
fn data_with_free_port(dir: &TestDir) -> PathBuf {
    let port = (20_000..30_000)
        .step_by(17)
        .find(|port| StdListener::bind(("127.0.0.1", *port)).is_ok())
        .unwrap();
    let data = dir.path().join("data");
    fs::create_dir_all(&data).unwrap();
    fs::write(data.join("gsi.json"), json!({ "port": port }).to_string()).unwrap();
    data
}

fn stored(data: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(data.join("gsi.json")).unwrap()).unwrap()
}

// spec: 05 §4.4, 05 §4.1, 05 §4.3
#[tokio::test]
async fn starts_the_endpoint_writes_the_cfg_and_forwards_states() {
    let dir = TestDir::new();
    let (steam, cs2) = steam_with_cs2(&dir, true);
    let data = data_with_free_port(&dir);
    let (posts, mut received) = mpsc::unbounded_channel();
    let running = set_up(&data, find_cs2_dir(&steam).as_deref(), posts).await;
    assert_eq!(running.setup, Setup::Ready { changed: true });
    let port = running.endpoint.as_ref().unwrap().port();

    let saved = stored(&data);
    assert_eq!(saved["port"], json!(port));
    let token = GsiToken::parse(saved["token"].as_str().unwrap()).unwrap();
    let cfg = fs::read_to_string(
        cs2.join("game")
            .join("csgo")
            .join("cfg")
            .join(CFG_FILE_NAME),
    )
    .unwrap();
    assert_eq!(cfg, cfg_text(port, &token));

    let state = json!({ "provider": { "steamid": "76561198000000001" }, "auth": { "token": token.expose() } });
    let status = reqwest::Client::new()
        .post(format!("http://127.0.0.1:{port}/"))
        .body(state.to_string())
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status.as_u16(), 200);
    assert_eq!(
        received.recv().await.unwrap().state,
        json!({ "provider": { "steamid": "76561198000000001" } })
    );
}

// spec: 05 §4.1, 05 §4.4
#[tokio::test]
async fn keeps_the_token_and_port_across_restarts_so_the_cfg_stays_valid() {
    let dir = TestDir::new();
    let (steam, _) = steam_with_cs2(&dir, true);
    let data = data_with_free_port(&dir);
    let (posts, _received) = mpsc::unbounded_channel();
    let first = set_up(&data, find_cs2_dir(&steam).as_deref(), posts.clone()).await;
    let first_port = first.endpoint.as_ref().unwrap().port();
    let first_saved = stored(&data);
    first.endpoint.unwrap().close().await;
    let second = set_up(&data, find_cs2_dir(&steam).as_deref(), posts).await;
    assert_eq!(second.setup, Setup::Ready { changed: false });
    assert_eq!(second.endpoint.as_ref().unwrap().port(), first_port);
    assert_eq!(stored(&data), first_saved);
}

// spec: 05 §4.4, 05 §3
#[tokio::test]
async fn reports_a_missing_cs2_installation_and_listens_anyway() {
    let dir = TestDir::new();
    let data = data_with_free_port(&dir);
    let (posts, _received) = mpsc::unbounded_channel();
    for steam in [None, Some(dir.path().join("Empty Steam"))] {
        let running = set_up(
            &data,
            steam.as_deref().and_then(find_cs2_dir).as_deref(),
            posts.clone(),
        )
        .await;
        assert_eq!(running.setup, Setup::Cs2NotFound);
        assert!(running.endpoint.is_some());
    }
}

// spec: 05 §4.4, 05 §4.3
#[tokio::test]
async fn reports_an_error_instead_of_failing_when_the_cfg_cannot_be_written() {
    let dir = TestDir::new();
    let (steam, _) = steam_with_cs2(&dir, false);
    let data = data_with_free_port(&dir);
    let (posts, _received) = mpsc::unbounded_channel();
    let running = set_up(&data, find_cs2_dir(&steam).as_deref(), posts).await;
    assert_eq!(running.setup, Setup::Error);
    assert!(
        running.endpoint.is_some(),
        "a CS2 on an older cfg may still post"
    );
}
