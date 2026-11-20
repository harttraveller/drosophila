# drosophila

<!-- 
## Agent Setup

I recommend opening the repository in obsidian, and registering `obsidian` [command line interface](https://obsidian.md/cli) via Settings > General > Command line interface, so that agents can interact with the obsidian vault programmatically. 
-->

## Running the desktop app

The app lives in `tauri/`. It runs experiments and live simulations on the brain and draws what the simulation computed. Run every command below from the repository's root.

### What it needs

- [Rust](https://rustup.rs) 1.85 or newer.
- [Node](https://nodejs.org) and [pnpm](https://pnpm.io/installation), for the frontend.
- [uv](https://docs.astral.sh/uv/), for fetching the connectome.

### The brain's data, once

The app opens the graph file `~/.drosophila/graphs/malecns-v1.0.superclass-shiu-min1.graph`. Fetch the MaleCNS tables and build it:

```sh
uv run drosophila data download
uv run drosophila data build malecns-v1.0
```

### Build and run

```sh
pnpm --dir tauri/ui install
pnpm --dir tauri/ui build
cargo run --release --manifest-path tauri/Cargo.toml -p drosophila-app
```

The window embeds the built frontend, so build the frontend again after changing anything under `tauri/ui/`, before the `cargo run`. The first `cargo run` compiles several hundred crates and takes a few minutes.

Runs, recordings and scenarios saved from the app go under `~/.drosophila/` (`history/`, `scenarios/`).

### Working on the frontend in a browser

The backend has no window of its own and can be served over HTTP, with the frontend reloading as it is edited. In two terminals:

```sh
cargo run --release --manifest-path tauri/Cargo.toml -p drosophila-app-backend --bin serve
pnpm --dir tauri/ui dev
```

Then open <http://127.0.0.1:5173>. The backend listens on port 7878 of this machine only.

### Other files and folders

Each place the app reads from can be set with an environment variable: `DROSOPHILA_GRAPH` (another graph file, for instance one built with `--sign cautious`), `DROSOPHILA_HARNESS`, `DROSOPHILA_EXPERIMENTS`, `DROSOPHILA_SCREENS`, `DROSOPHILA_SCENARIOS`, `DROSOPHILA_SAVED_SCENARIOS` and `DROSOPHILA_HISTORY`.

### Checks

`uv run check app` runs the frontend's type check, build and tests, and rustfmt, clippy and the tests of `tauri/`. `DROSOPHILA_SELFTEST=1` before the `cargo run` opens the window, has it check itself, and closes it.

What is built so far, and what is not, is in `vault/design/app design.md`, section 8.