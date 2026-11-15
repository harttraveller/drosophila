//! The desktop app: one window, whose page talks to the backend.
//!
//! The page sends a command as JSON text and gets the backend's reply as JSON
//! text, and fetches the live simulation's snapshots as bytes. Nothing else
//! crosses: the shell adds no behaviour of its own, so what
//! the app does can be tested through the backend with no window.
//!
//! With `DROSOPHILA_SELFTEST=1` the app checks itself and closes: once the page
//! has loaded it asks the backend for its status through the window's own
//! channel, reads what the page is showing, prints both and exits with 0 if the
//! page drew, the backend answered, the fly's figure came through, and a
//! simulation opened through the window with the jointed body gave a snapshot
//! of its second tick as bytes. This is the test that the window, its
//! content security policy and the page's way to the backend all work together.

use std::sync::Arc;

use drosophila_app_backend::{Backend, Config};
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, State};

/// Passes one command to the backend. Runs off the main thread, since a
/// command can take seconds.
#[tauri::command(async)]
fn command(backend: State<'_, Arc<Backend>>, request: String) -> String {
    backend.handle(&request)
}

/// The live simulation's latest snapshot, or the one of a tick it has made, as
/// bytes; empty if there is none. The one thing that does not cross as JSON, since it is asked
/// for many times a second.
#[tauri::command]
fn snapshot(backend: State<'_, Arc<Backend>>, tick: Option<u64>) -> tauri::ipc::Response {
    let bytes = match tick {
        Some(tick) => backend.snapshot_at(tick),
        None => backend.snapshot(),
    };
    tauri::ipc::Response::new(bytes.map_or_else(Vec::new, |bytes| bytes.to_vec()))
}

/// Ends a self-test: prints what the page found and closes the app.
#[tauri::command]
fn selftest(app: AppHandle, report: String) {
    println!("{report}");
    let passed = report.contains("\"answered\":true")
        && report.contains("\"drew\":true")
        && report.contains("\"snapshot\":2,")
        && report.contains("\"figure\":true")
        && report.contains("\"parts\":49,");
    app.exit(i32::from(!passed));
}

/// What the page runs for a self-test, two seconds after it has loaded.
const SELFTEST: &str = r#"
setTimeout(async () => {
  const { invoke } = window.__TAURI__.core;
  let answered = false;
  let dataset = null;
  try {
    const reply = JSON.parse(await invoke("command", { request: '{"cmd":"status"}' }));
    answered = reply.ok !== undefined;
    dataset = reply.ok ? reply.ok.dataset : null;
  } catch (error) {
    dataset = String(error);
  }
  // The fly as it is drawn, a simulation opened with the jointed body, and
  // one snapshot of it fetched, as bytes, with where its parts are.
  let snapshot = 0;
  let figure = false;
  let parts = 0;
  try {
    const ask = async (command) => JSON.parse(await invoke("command", { request: JSON.stringify(command) }));
    const drawn = (await ask({ cmd: "figure" })).ok;
    figure = drawn.figure.parts.length > 49 && drawn.stance.links.length === 48;
    const scenarios = (await ask({ cmd: "scenarios" })).ok;
    const opened = (await ask({ cmd: "open_session", path: scenarios[0].path, seed: 0, body: "jointed" })).ok;
    parts = opened.snapshot.sections.find((one) => one.name === "parts").count;
    await ask({ cmd: "step", ticks: 2 });
    await new Promise((done) => setTimeout(done, 1500));
    const bytes = await invoke("snapshot");
    const view = new DataView(bytes);
    snapshot = view.getUint32(0, true) === 0x594c4644 ? Number(view.getBigUint64(8, true)) : -1;
    await ask({ cmd: "close_session" });
  } catch (error) {
    snapshot = String(error);
  }
  const root = document.getElementById("root");
  const text = document.body.innerText.replace(/\s+/g, " ").slice(0, 160);
  const drew = root !== null && root.childElementCount > 0 && text.includes("drosophila");
  await invoke("selftest", { report: JSON.stringify({ answered, drew, figure, parts, snapshot, dataset, text }) });
}, 2000);
"#;

fn main() {
    let backend = Backend::open(Config::discover()).unwrap_or_else(|error| {
        eprintln!("drosophila: {error}");
        std::process::exit(1);
    });
    let testing = std::env::var_os("DROSOPHILA_SELFTEST").is_some();
    tauri::Builder::default()
        .manage(backend)
        .invoke_handler(tauri::generate_handler![command, snapshot, selftest])
        .on_page_load(move |webview, payload| {
            if testing && payload.event() == PageLoadEvent::Finished {
                let _ = webview.eval(SELFTEST);
            }
        })
        .run(tauri::generate_context!())
        .expect("the window opens");
}
