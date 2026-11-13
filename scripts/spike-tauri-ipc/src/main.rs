// Spike: can Tauri 2 IPC carry a simulation stream from Rust to the web view?
//
// Measures, for raw binary payloads of 2 KB .. 8 MB pushed from a Rust thread to
// the page (macOS / WKWebView):
//   (a) `tauri::ipc::Channel<InvokeResponseBody>` sending `InvokeResponseBody::Raw`,
//   (b) a command returning `tauri::ipc::Response` (raw bytes), called from JS,
//   (c) a loopback WebSocket (tungstenite on 127.0.0.1, random port),
// as paced streams (30/60/100/200 Hz), unpaced floods, with and without a busy
// requestAnimationFrame loop, and with the window hidden. The page (dist/main.js)
// drives everything on load, hands the results to the `finish` command, which
// writes `results.json` next to Cargo.toml and exits the app.
//
// Every stream message is: [0..8] send time, u64 LE microseconds since the Unix
// epoch; [8..12] u32 LE sequence number; [12..16] u32 LE run id; the rest is
// filled with (seq & 0xff).
//
// Run (opens a small window for about two minutes, then closes by itself):
//
//   cd scripts/spike-tauri-ipc
//   CARGO_TARGET_DIR=/tmp/drosophila-spike-tauri \
//     cargo run --release
//
// Optional environment:
//   SPIKE_MODE=main    (default) the benchmark described above, about 110 s;
//   SPIKE_MODE=stress  paced streams far above the planned rates, to find where
//                      each path saturates, a 10 s soak of the planned mix, and
//                      8 s streams with the window hidden, about 80 s;
//   SPIKE_MODE=csp     type probes and a short run only, to compare builds with
//                      different `app.security.csp` values, about 5 s;
//   SPIKE_QUICK=1      shorten everything (smoke test);
//   SPIKE_OUT=<path>   write the results there instead of ./results.json.
// A CSP can be tried without editing tauri.conf.json by building with e.g.
//   TAURI_CONFIG='{"app":{"security":{"csp":"default-src 'self'; connect-src ipc: http://ipc.localhost ws://127.0.0.1:*"}}}'
// (the configuration is embedded at build time).
//
// The `custom-protocol` cargo feature of `tauri` is enabled so that this is a
// production-mode build (`tauri::is_dev()` is false), as the tauri CLI would make.
// Reading tauri-codegen 2.7.4, the feature is only strictly needed when
// `build.devUrl` is set (dev mode then loads that URL and embeds no assets); with
// no devUrl, as here, `frontendDist` is embedded either way. Not tested without it.

use std::{
    collections::HashMap,
    net::TcpListener,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tauri::{
    ipc::{Channel, InvokeResponseBody, Response},
    AppHandle, Manager, State, WebviewWindow,
};
use tungstenite::Message;

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct SendStats {
    sent: u32,
    errors: u32,
    first_error: Option<String>,
    /// Wall time from the first to the end of the last send call.
    elapsed_us: u64,
    mean_send_call_us: f64,
    max_send_call_us: u64,
    /// Paced runs only: how late the sender woke up relative to its schedule.
    max_late_us: u64,
}

type StatsMap = Arc<Mutex<HashMap<u32, SendStats>>>;

struct Shared {
    stats: StatsMap,
    ws_port: u16,
    finished: Arc<AtomicBool>,
}

fn now_us() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_micros() as u64
}

fn make_payload(run: u32, seq: u32, size: usize) -> Vec<u8> {
    let mut buf = vec![(seq & 0xff) as u8; size.max(16)];
    buf[8..12].copy_from_slice(&seq.to_le_bytes());
    buf[12..16].copy_from_slice(&run.to_le_bytes());
    // Timestamp last, so that it is as close to the send call as possible.
    buf[0..8].copy_from_slice(&now_us().to_le_bytes());
    buf
}

/// Sleep until `deadline`. macOS overshoots `thread::sleep` by an amount that
/// grows with the requested duration (timer coalescing: about 5 ms on a 33 ms
/// sleep), so sleep in halving steps and spin for the last stretch.
fn sleep_until(deadline: Instant) {
    loop {
        let now = Instant::now();
        if now >= deadline {
            return;
        }
        let left = deadline - now;
        if left > Duration::from_micros(1500) {
            thread::sleep(left / 2);
        } else {
            std::hint::spin_loop();
        }
    }
}

/// Send `count` messages of `size` bytes, paced at `hz` (0 = as fast as possible).
fn run_stream(
    run: u32,
    size: usize,
    hz: f64,
    count: u32,
    mut send: impl FnMut(Vec<u8>) -> Result<(), String>,
) -> SendStats {
    let mut st = SendStats::default();
    let period = (hz > 0.0).then(|| Duration::from_secs_f64(1.0 / hz));
    let start = Instant::now();
    let mut call_total = Duration::ZERO;
    for seq in 0..count {
        if let Some(p) = period {
            let deadline = start + p.mul_f64(seq as f64);
            sleep_until(deadline);
            st.max_late_us = st
                .max_late_us
                .max((Instant::now() - deadline).as_micros() as u64);
        }
        let buf = make_payload(run, seq, size);
        let t = Instant::now();
        let res = send(buf);
        let call = t.elapsed();
        call_total += call;
        st.max_send_call_us = st.max_send_call_us.max(call.as_micros() as u64);
        match res {
            Ok(()) => st.sent += 1,
            Err(e) => {
                st.errors += 1;
                st.first_error.get_or_insert(e);
            }
        }
    }
    st.elapsed_us = start.elapsed().as_micros() as u64;
    st.mean_send_call_us = call_total.as_micros() as f64 / count.max(1) as f64;
    st
}

// ---------------------------------------------------------------- (a) Channel

/// Starts a sender thread (stands in for the simulation thread) and returns at once.
#[tauri::command]
fn start_stream(
    state: State<'_, Shared>,
    run: u32,
    size: usize,
    hz: f64,
    count: u32,
    channel: Channel<InvokeResponseBody>,
) {
    let stats = state.stats.clone();
    thread::spawn(move || {
        let st = run_stream(run, size, hz, count, |buf| {
            channel
                .send(InvokeResponseBody::Raw(buf))
                .map_err(|e| e.to_string())
        });
        stats.lock().unwrap().insert(run, st);
    });
}

/// Type probes: what does JS get for a small raw message (< 1024 bytes goes
/// through a different code path in tauri), a larger raw message, and a
/// `Channel<Vec<u8>>` (serde, so JSON)?
#[tauri::command]
fn probe(channel_raw: Channel<InvokeResponseBody>, channel_json: Channel<Vec<u8>>) {
    let _ = channel_raw.send(InvokeResponseBody::Raw(make_payload(0, 0, 512)));
    let _ = channel_raw.send(InvokeResponseBody::Raw(make_payload(0, 1, 2048)));
    let _ = channel_json.send(make_payload(0, 0, 2048));
}

// ------------------------------------------------- (b) command returning bytes

#[tauri::command]
fn get_bytes(size: usize, seq: u32) -> Response {
    Response::new(make_payload(0, seq, size))
}

/// The trap: `Vec<u8>` is `Serialize`, so this is a JSON array of numbers.
#[tauri::command]
fn get_bytes_json(size: usize, seq: u32) -> Vec<u8> {
    make_payload(0, seq, size)
}

// -------------------------------------------------------------- (c) WebSocket

#[derive(Deserialize)]
struct WsRequest {
    run: u32,
    size: usize,
    hz: f64,
    count: u32,
}

fn ws_server(listener: TcpListener, stats: StatsMap) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let stats = stats.clone();
        thread::spawn(move || {
            let _ = stream.set_nodelay(true);
            let Ok(mut ws) = tungstenite::accept(stream) else {
                return;
            };
            // One text request -> one stream of binary messages, repeat.
            while let Ok(msg) = ws.read() {
                match msg {
                    Message::Text(text) => {
                        let Ok(req) = serde_json::from_str::<WsRequest>(text.as_str()) else {
                            continue;
                        };
                        let st = run_stream(req.run, req.size, req.hz, req.count, |buf| {
                            ws.send(Message::Binary(buf.into()))
                                .map_err(|e| e.to_string())
                        });
                        stats.lock().unwrap().insert(req.run, st);
                    }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
        });
    }
}

// ------------------------------------------------------------------- plumbing

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    ws_port: u16,
    quick: bool,
    mode: String,
}

#[tauri::command]
fn config(state: State<'_, Shared>) -> Config {
    Config {
        ws_port: state.ws_port,
        quick: std::env::var("SPIKE_QUICK").is_ok_and(|v| v == "1"),
        mode: std::env::var("SPIKE_MODE").unwrap_or_else(|_| "main".into()),
    }
}

#[tauri::command]
fn now_micros() -> f64 {
    now_us() as f64
}

#[tauri::command]
fn take_stats(state: State<'_, Shared>, run: u32) -> Option<SendStats> {
    state.stats.lock().unwrap().remove(&run)
}

#[tauri::command]
fn log(msg: String) {
    eprintln!("[page] {msg}");
}

#[tauri::command]
fn set_visible(window: WebviewWindow, visible: bool) -> Result<(), String> {
    if visible {
        window.show().map_err(|e| e.to_string())
    } else {
        // Safety net: never leave the window hidden if the page stalls.
        let w = window.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(20));
            let _ = w.show();
        });
        window.hide().map_err(|e| e.to_string())
    }
}

fn locked_version(name: &str) -> String {
    // Cargo.lock is embedded so that the results record what was really built.
    let lock = include_str!("../Cargo.lock");
    let needle = format!("name = \"{name}\"\nversion = \"");
    lock.find(&needle)
        .map(|i| &lock[i + needle.len()..])
        .and_then(|rest| rest.split('"').next())
        .unwrap_or("?")
        .to_string()
}

fn sh(cmd: &str, args: &[&str]) -> String {
    std::process::Command::new(cmd)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

#[tauri::command]
fn finish(app: AppHandle, state: State<'_, Shared>, results: String) {
    let page: serde_json::Value =
        serde_json::from_str(&results).unwrap_or(serde_json::Value::String(results));
    let out = serde_json::json!({
        "versions": {
            "tauri": tauri::VERSION,
            "tauriLocked": locked_version("tauri"),
            "tauriRuntimeWry": locked_version("tauri-runtime-wry"),
            "wry": locked_version("wry"),
            "tao": locked_version("tao"),
            "tungstenite": locked_version("tungstenite"),
            "webview": tauri::webview_version().unwrap_or_default(),
            "macos": sh("sw_vers", &["-productVersion"]),
            "macosBuild": sh("sw_vers", &["-buildVersion"]),
            "cpu": sh("sysctl", &["-n", "machdep.cpu.brand_string"]),
            "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
            "loadavgAtEnd": sh("sysctl", &["-n", "vm.loadavg"]),
            "csp": format!("{:?}", app.config().app.security.csp),
            "mode": std::env::var("SPIKE_MODE").unwrap_or_else(|_| "main".into()),
        },
        "page": page,
    });
    let path = std::env::var("SPIKE_OUT")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/results.json").to_string());
    match std::fs::write(&path, serde_json::to_string_pretty(&out).unwrap()) {
        Ok(()) => eprintln!("[spike] wrote {path}"),
        Err(e) => eprintln!("[spike] could not write {path}: {e}"),
    }
    state.finished.store(true, Ordering::SeqCst);
    app.exit(0);
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let ws_port = listener.local_addr().unwrap().port();
    let stats: StatsMap = Default::default();
    let finished = Arc::new(AtomicBool::new(false));

    {
        let stats = stats.clone();
        thread::spawn(move || ws_server(listener, stats));
    }
    {
        // Watchdog: a hung page must not leave a window on the screen.
        let finished = finished.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(240));
            if !finished.load(Ordering::SeqCst) {
                eprintln!("[spike] watchdog: page did not finish in 240 s, exiting");
                std::process::exit(3);
            }
        });
    }

    tauri::Builder::default()
        .manage(Shared {
            stats,
            ws_port,
            finished,
        })
        .invoke_handler(tauri::generate_handler![
            start_stream,
            probe,
            get_bytes,
            get_bytes_json,
            config,
            now_micros,
            take_stats,
            log,
            set_visible,
            finish
        ])
        .setup(|app| {
            eprintln!(
                "[spike] tauri {} webview {:?} ws port {}",
                tauri::VERSION,
                tauri::webview_version(),
                app.state::<Shared>().ws_port
            );
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the spike");
}
