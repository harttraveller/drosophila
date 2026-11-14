//! The desktop app's backend: everything the app does, with no window.
//!
//! The frontend sends a command as JSON and gets a reply as JSON
//! ([`Backend::handle`]). The Tauri shell passes commands through; the `serve`
//! binary does the same over HTTP, so that the frontend can be worked on in a
//! browser and so that a run through the app's commands can be checked against
//! the same run made without it.
//!
//! Everything the backend makes is a file the bench already reads or writes:
//! experiments and screens are read from their folders, and each finished run
//! is saved as its report in the history folder.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use drosophila_core::bench::{Bench, Experiment, Keep, Protocol, Report, Screen, Variant, Watch};
use drosophila_core::data::GraphFile;
use drosophila_core::harness::Harness;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// What a film is kept under: the experiment's file, the arm and the seed.
type FilmKey = (String, String, u64);

/// Where the backend finds what it needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The graph file: the published one, with every connection in it.
    pub graph: PathBuf,
    pub harness: PathBuf,
    /// Folders of experiment files and of screen files.
    pub experiments: PathBuf,
    pub screens: PathBuf,
    /// Where finished runs are saved.
    pub history: PathBuf,
}

impl Config {
    /// The usual places: the graph and the history under `~/.drosophila`, and
    /// the harness, experiments and screens in the repository, found from the
    /// folder the app is started in. Each can be set by an environment
    /// variable: `DROSOPHILA_GRAPH`, `DROSOPHILA_HARNESS`,
    /// `DROSOPHILA_EXPERIMENTS`, `DROSOPHILA_SCREENS`, `DROSOPHILA_HISTORY`.
    pub fn discover() -> Self {
        let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
        let data = home.join(".drosophila");
        // The repository: the nearest folder above this one that has the core.
        let start = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let repository = start
            .ancestors()
            .find(|folder| folder.join("crates/drosophila-core/experiments").is_dir())
            .map_or(start.clone(), Path::to_path_buf);
        let core = repository.join("crates/drosophila-core");
        let set = |name: &str, usual: PathBuf| std::env::var_os(name).map_or(usual, PathBuf::from);
        Self {
            graph: set(
                "DROSOPHILA_GRAPH",
                data.join("graphs/malecns-v1.0.superclass-shiu-min1.graph"),
            ),
            harness: set(
                "DROSOPHILA_HARNESS",
                repository.join("python/drosophila/harnesses/literature-malecns-v1.0.json"),
            ),
            experiments: set("DROSOPHILA_EXPERIMENTS", core.join("experiments")),
            screens: set("DROSOPHILA_SCREENS", core.join("screens")),
            history: set("DROSOPHILA_HISTORY", data.join("history")),
        }
    }
}

/// What the frontend can ask for.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// What the app is running on: the graph, the harness, the presets.
    Status,
    /// Every experiment and screen in the library, each with its last run.
    Library,
    /// One experiment: its file, its arms resolved, and its last report.
    Experiment {
        path: String,
    },
    /// Puts an experiment in the queue. `seeds` overrides the file's.
    Run {
        path: String,
        #[serde(default)]
        seeds: Option<u64>,
    },
    /// Puts a screen in the queue.
    RunScreen {
        path: String,
    },
    /// What is running and what is waiting.
    Jobs,
    Cancel {
        job: u64,
    },
    /// One fly of one arm, simulated again, to draw.
    Film {
        path: String,
        arm: String,
        seed: u64,
    },
    /// Every saved run, newest first.
    History,
    /// A saved run's report, by the name of its folder.
    Report {
        run: String,
    },
}

/// How a job stands.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Standing {
    Waiting,
    Running,
    Done,
    Failed,
    Cancelled,
}

struct Job {
    id: u64,
    /// `experiment` or `screen`.
    kind: &'static str,
    path: PathBuf,
    name: String,
    seeds: Option<u64>,
    /// Simulated seconds of one fly, to turn flies done into a speed.
    seconds: f64,
    watch: Watch,
    state: Mutex<JobState>,
}

struct JobState {
    standing: Standing,
    started: Option<Instant>,
    /// Wall seconds it took, once it has ended.
    took: Option<f64>,
    message: String,
    /// The folder in the history its report was saved to.
    saved: Option<String>,
}

/// What is kept beside a saved report, so that the history can be listed
/// without reading every report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Meta {
    kind: String,
    name: String,
    /// The file the run was made from.
    path: String,
    /// Milliseconds since 1970.
    when: u64,
    seeds: u64,
    flies: u64,
    /// Expectations met and expected. Both 0 for a screen.
    met: u64,
    expected: u64,
    graph: String,
    harness: String,
    /// Wall seconds, and simulated seconds over all flies.
    took: f64,
    fly_seconds: f64,
}

/// The backend. See the crate's documentation.
pub struct Backend {
    config: Config,
    file: GraphFile,
    harness: Harness,
    queue: Mutex<VecDeque<Arc<Job>>>,
    wake: Condvar,
    jobs: Mutex<Vec<Arc<Job>>>,
    next: Mutex<u64>,
    /// The last few films.
    films: Mutex<VecDeque<(FilmKey, Arc<String>)>>,
}

fn failed(message: impl std::fmt::Display) -> String {
    message.to_string()
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    for letter in name.chars() {
        if letter.is_ascii_alphanumeric() {
            out.push(letter.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

impl Backend {
    /// Opens the graph file and the harness, and starts the thread that works
    /// through the queue.
    pub fn open(config: Config) -> Result<Arc<Self>, String> {
        let file = GraphFile::open(&config.graph)
            .map_err(|error| format!("{}: {error}", config.graph.display()))?;
        let harness = std::fs::read_to_string(&config.harness)
            .map_err(|error| format!("{}: {error}", config.harness.display()))
            .and_then(|json| Harness::from_json(&json).map_err(failed))?;
        std::fs::create_dir_all(&config.history)
            .map_err(|error| format!("{}: {error}", config.history.display()))?;
        let backend = Arc::new(Self {
            config,
            file,
            harness,
            queue: Mutex::new(VecDeque::new()),
            wake: Condvar::new(),
            jobs: Mutex::new(Vec::new()),
            next: Mutex::new(1),
            films: Mutex::new(VecDeque::new()),
        });
        let worker = Arc::clone(&backend);
        std::thread::Builder::new()
            .name("queue".to_owned())
            .spawn(move || worker.work())
            .map_err(failed)?;
        Ok(backend)
    }

    fn bench(&self) -> Bench<'_> {
        Bench {
            file: &self.file,
            harness: &self.harness,
        }
    }

    /// Answers one command. The request and the reply are JSON; the reply is
    /// `{"ok": ...}` or `{"error": "..."}`.
    pub fn handle(&self, request: &str) -> String {
        let reply = serde_json::from_str::<Command>(request)
            .map_err(|error| format!("not a command: {error}"))
            .and_then(|command| self.answer(command));
        match reply {
            Ok(value) => json!({ "ok": value }).to_string(),
            Err(message) => json!({ "error": message }).to_string(),
        }
    }

    fn answer(&self, command: Command) -> Result<Value, String> {
        match command {
            Command::Status => Ok(self.status()),
            Command::Library => self.library(),
            Command::Experiment { path } => self.experiment(&path),
            Command::Run { path, seeds } => self.enqueue("experiment", &path, seeds),
            Command::RunScreen { path } => self.enqueue("screen", &path, None),
            Command::Jobs => Ok(self.jobs()),
            Command::Cancel { job } => self.cancel(job),
            Command::Film { path, arm, seed } => self.film(&path, &arm, seed),
            Command::History => Ok(json!(self.history())),
            Command::Report { run } => self.report(&run),
        }
    }

    fn status(&self) -> Value {
        let manifest = self.file.manifest();
        json!({
            "dataset": manifest.dataset,
            "graph": self.file.id(),
            "graph_file": self.config.graph,
            "neurons": self.file.graph().neuron_count(),
            "connections": self.file.graph().edge_count(),
            "harness": self.harness.id(),
            "harness_name": self.harness.name,
            "harness_file": self.config.harness,
            "senses": self.harness.senses.len(),
            "actions": self.harness.actions.len(),
            "presets": Variant::presets().iter().map(|preset| json!({
                "name": preset.name,
                "about": preset.about,
                "changes": preset.changes(),
            })).collect::<Vec<_>>(),
            "experiments": self.config.experiments,
            "screens": self.config.screens,
            "history": self.config.history,
        })
    }

    /// The JSON files of a folder, in the order of their names.
    fn files(folder: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
            .collect();
        files.sort();
        files
    }

    fn library(&self) -> Result<Value, String> {
        let history = self.history();
        let last = |path: &Path| {
            let path = path.to_string_lossy();
            history
                .iter()
                .find(|(_, meta)| meta.path == path)
                .map(|(run, meta)| json!({ "run": run, "meta": meta }))
        };
        let experiments: Vec<Value> = Self::files(&self.config.experiments)
            .iter()
            .map(|path| match Experiment::from_file(path) {
                Ok(experiment) => json!({
                    "path": path,
                    "name": experiment.name,
                    "about": experiment.about,
                    "source": experiment.source,
                    "base": experiment.base,
                    "protocol": protocol(&experiment),
                    "seeds": experiment.seeds,
                    "arms": experiment.variants.len()
                        + usize::from(!experiment.variants.iter().any(|arm| arm.name == "intact")),
                    "expectations": experiment.expect.len(),
                    "held_out": experiment.held_out,
                    "last": last(path),
                }),
                Err(error) => json!({ "path": path, "error": error.to_string() }),
            })
            .collect();
        let screens: Vec<Value> = Self::files(&self.config.screens)
            .iter()
            .map(|path| match Screen::from_file(path) {
                Ok(screen) => json!({
                    "path": path,
                    "name": screen.name,
                    "about": screen.about,
                    "measure": screen.measure,
                    "on": screen.on,
                    "seeds": screen.seeds,
                    "last": last(path),
                }),
                Err(error) => json!({ "path": path, "error": error.to_string() }),
            })
            .collect();
        Ok(json!({ "experiments": experiments, "screens": screens }))
    }

    fn experiment(&self, path: &str) -> Result<Value, String> {
        let path = Path::new(path);
        let experiment = Experiment::from_file(path).map_err(failed)?;
        let base = Variant {
            extends: experiment.base.clone(),
            ..Variant::default()
        }
        .resolved(&[])
        .map_err(failed)?
        .changes();
        // Each arm as written, with what it changes beyond the base.
        let written: BTreeMap<&str, &Variant> = experiment
            .variants
            .iter()
            .map(|variant| (variant.name.as_str(), variant))
            .collect();
        let arms: Vec<Value> = experiment
            .arms()
            .map_err(failed)?
            .iter()
            .map(|arm| {
                let changes: Vec<String> = arm
                    .changes()
                    .into_iter()
                    .filter(|line| !base.contains(line))
                    .collect();
                json!({
                    "name": arm.name,
                    "about": arm.about,
                    "extends": written.get(arm.name.as_str()).map(|arm| arm.extends.clone()),
                    "changes": changes,
                })
            })
            .collect();
        let text = path.to_string_lossy();
        let last = self
            .history()
            .into_iter()
            .find(|(_, meta)| meta.path == text);
        let report = match &last {
            Some((run, _)) => Some(self.report(run)?),
            None => None,
        };
        Ok(json!({
            "path": path,
            "experiment": experiment,
            "protocol": protocol(&experiment),
            "base_changes": base,
            "arms": arms,
            "last": last.map(|(run, meta)| json!({ "run": run, "meta": meta })),
            "report": report,
        }))
    }

    fn enqueue(&self, kind: &'static str, path: &str, seeds: Option<u64>) -> Result<Value, String> {
        let file = PathBuf::from(path);
        // Read it now, so that a file that cannot run is refused when asked for.
        let (name, seconds) = if kind == "screen" {
            let screen = Screen::from_file(&file).map_err(failed)?;
            (screen.name.clone(), protocol_seconds(&screen.experiment))
        } else {
            let experiment = Experiment::from_file(&file).map_err(failed)?;
            (experiment.name.clone(), protocol_seconds(&experiment))
        };
        let id = {
            let mut next = self.next.lock().expect("no holder panics");
            *next += 1;
            *next - 1
        };
        let job = Arc::new(Job {
            id,
            kind,
            path: file,
            name,
            seeds,
            seconds,
            watch: Watch::default(),
            state: Mutex::new(JobState {
                standing: Standing::Waiting,
                started: None,
                took: None,
                message: String::new(),
                saved: None,
            }),
        });
        self.jobs
            .lock()
            .expect("no holder panics")
            .push(Arc::clone(&job));
        self.queue.lock().expect("no holder panics").push_back(job);
        self.wake.notify_one();
        Ok(json!({ "job": id }))
    }

    /// Works through the queue, one job at a time: a job already uses every
    /// core.
    fn work(&self) {
        loop {
            let job = {
                let mut queue = self.queue.lock().expect("no holder panics");
                loop {
                    if let Some(job) = queue.pop_front() {
                        break job;
                    }
                    queue = self.wake.wait(queue).expect("no holder panics");
                }
            };
            let cancelled = job.watch.cancel.load(Ordering::Relaxed);
            {
                let mut state = job.state.lock().expect("no holder panics");
                if cancelled {
                    state.standing = Standing::Cancelled;
                    continue;
                }
                state.standing = Standing::Running;
                state.started = Some(Instant::now());
            }
            let began = Instant::now();
            let result = self.run(&job);
            let took = began.elapsed().as_secs_f64();
            let mut state = job.state.lock().expect("no holder panics");
            state.took = Some(took);
            match result {
                Ok(saved) => {
                    state.standing = Standing::Done;
                    state.saved = Some(saved);
                }
                Err(message) => {
                    state.standing = if job.watch.cancel.load(Ordering::Relaxed) {
                        Standing::Cancelled
                    } else {
                        Standing::Failed
                    };
                    state.message = message;
                }
            }
        }
    }

    /// Runs one job and saves its report. Returns the folder it was saved to.
    fn run(&self, job: &Job) -> Result<String, String> {
        let began = Instant::now();
        let bench = self.bench();
        let when = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis() as u64);
        let (report, mut meta) = if job.kind == "screen" {
            let screen = Screen::from_file(&job.path).map_err(failed)?;
            let report = screen.run(&bench).map_err(failed)?;
            let flies = (report.rows.len() as u64 + 1) * screen.seeds;
            let meta = Meta {
                kind: "screen".to_owned(),
                name: screen.name.clone(),
                path: job.path.to_string_lossy().into_owned(),
                when,
                seeds: screen.seeds,
                flies,
                met: 0,
                expected: 0,
                graph: self.file.id(),
                harness: self.harness.id(),
                took: 0.0,
                fly_seconds: flies as f64 * job.seconds,
            };
            (report.to_json(), meta)
        } else {
            let mut experiment = Experiment::from_file(&job.path).map_err(failed)?;
            if let Some(seeds) = job.seeds {
                experiment.seeds = seeds;
            }
            let report: Report = bench
                .run_watched(&experiment, Keep::default(), None, &job.watch)
                .map_err(failed)?;
            let flies = report.arms.len() as u64 * report.seeds;
            let meta = Meta {
                kind: "experiment".to_owned(),
                name: report.experiment.clone(),
                path: job.path.to_string_lossy().into_owned(),
                when,
                seeds: report.seeds,
                flies,
                met: report.outcomes.iter().filter(|outcome| outcome.met).count() as u64,
                expected: report.outcomes.len() as u64,
                graph: report.graph.clone(),
                harness: report.harness.clone(),
                took: 0.0,
                fly_seconds: flies as f64 * job.seconds,
            };
            (report.to_json(), meta)
        };
        meta.took = began.elapsed().as_secs_f64();
        let run = format!("{when}-{}", slug(&meta.name));
        let folder = self.config.history.join(&run);
        let write = |name: &str, text: &str| {
            std::fs::write(folder.join(name), text)
                .map_err(|error| format!("{}: {error}", folder.display()))
        };
        std::fs::create_dir_all(&folder)
            .map_err(|error| format!("{}: {error}", folder.display()))?;
        write("report.json", &report)?;
        write(
            "meta.json",
            &serde_json::to_string_pretty(&meta).map_err(failed)?,
        )?;
        Ok(run)
    }

    fn jobs(&self) -> Value {
        let jobs = self.jobs.lock().expect("no holder panics");
        let listed: Vec<Value> = jobs
            .iter()
            .map(|job| {
                let state = job.state.lock().expect("no holder panics");
                let done = job.watch.done.load(Ordering::Relaxed);
                let total = job.watch.total.load(Ordering::Relaxed);
                let elapsed = state
                    .took
                    .or_else(|| state.started.map(|started| started.elapsed().as_secs_f64()));
                let speed = elapsed
                    .filter(|&elapsed| elapsed > 0.0 && done > 0)
                    .map(|elapsed| done as f64 * job.seconds / elapsed);
                let left = speed
                    .filter(|&speed| speed > 0.0 && total >= done)
                    .map(|speed| (total - done) as f64 * job.seconds / speed);
                json!({
                    "id": job.id,
                    "kind": job.kind,
                    "name": job.name,
                    "path": job.path,
                    "standing": state.standing,
                    "done": done,
                    "total": total,
                    "elapsed": elapsed,
                    "fly_seconds_per_second": speed,
                    "seconds_left": left,
                    "message": state.message,
                    "run": state.saved,
                })
            })
            .collect();
        json!(listed)
    }

    fn cancel(&self, id: u64) -> Result<Value, String> {
        let jobs = self.jobs.lock().expect("no holder panics");
        let job = jobs
            .iter()
            .find(|job| job.id == id)
            .ok_or_else(|| format!("no job {id}"))?;
        job.watch.cancel.store(true, Ordering::Relaxed);
        Ok(json!({ "job": id }))
    }

    fn film(&self, path: &str, arm: &str, seed: u64) -> Result<Value, String> {
        let key = (path.to_owned(), arm.to_owned(), seed);
        let held = self
            .films
            .lock()
            .expect("no holder panics")
            .iter()
            .find(|(known, _)| known == &key)
            .map(|(_, film)| Arc::clone(film));
        let text = match held {
            Some(film) => film,
            None => {
                let experiment = Experiment::from_file(Path::new(path)).map_err(failed)?;
                let film = self.bench().film(&experiment, arm, seed).map_err(failed)?;
                let text = Arc::new(film.to_json());
                let mut films = self.films.lock().expect("no holder panics");
                films.push_back((key, Arc::clone(&text)));
                while films.len() > 16 {
                    films.pop_front();
                }
                text
            }
        };
        serde_json::from_str(&text).map_err(failed)
    }

    /// Every saved run, newest first: its folder's name and what is kept
    /// beside its report.
    fn history(&self) -> Vec<(String, Meta)> {
        let mut runs: Vec<(String, Meta)> = std::fs::read_dir(&self.config.history)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let text = std::fs::read_to_string(entry.path().join("meta.json")).ok()?;
                let meta: Meta = serde_json::from_str(&text).ok()?;
                Some((entry.file_name().to_string_lossy().into_owned(), meta))
            })
            .collect();
        runs.sort_by(|a, b| b.1.when.cmp(&a.1.when).then_with(|| b.0.cmp(&a.0)));
        runs
    }

    fn report(&self, run: &str) -> Result<Value, String> {
        // A run is named by its folder, never by a path.
        if run.is_empty() || run.contains(['/', '\\']) || run.contains("..") {
            return Err(format!("{run} is not the name of a run"));
        }
        let path = self.config.history.join(run).join("report.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        serde_json::from_str(&text).map_err(failed)
    }
}

/// An experiment's protocol in a few words, for a list.
fn protocol(experiment: &Experiment) -> Value {
    match &experiment.protocol {
        Protocol::Brain {
            seconds, window, ..
        } => json!({ "kind": "brain", "seconds": seconds, "window": window }),
        Protocol::World {
            scenario,
            scenario_file,
        } => json!({
            "kind": "world",
            "seconds": scenario.as_ref().map(|scenario| scenario.seconds),
            "scenario": scenario.as_ref().map(|scenario| scenario.name.clone()),
            "scenario_file": scenario_file,
            "window": scenario.as_ref().and_then(|scenario| scenario.window),
        }),
    }
}

/// The simulated seconds of one fly of an experiment.
fn protocol_seconds(experiment: &Experiment) -> f64 {
    match &experiment.protocol {
        Protocol::Brain { seconds, .. } => *seconds,
        Protocol::World { scenario, .. } => {
            scenario.as_ref().map_or(0.0, |scenario| scenario.seconds)
        }
    }
}
