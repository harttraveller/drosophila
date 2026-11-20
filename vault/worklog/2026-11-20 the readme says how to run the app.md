The user asked for instructions in the repository's readme for running the desktop app.

- [README.md](../../README.md) has a section "Running the desktop app": what it needs (Rust 1.85 or newer, Node and pnpm, uv), the two commands that fetch the MaleCNS tables and build the graph file the app opens, the three commands that build the frontend and run the window, the browser mode for work on the frontend (the backend's `serve` binary and `pnpm dev`), the environment variables that point the app at other files, and the checks.
- The commands are the ones [[app design#8. What is built|section 8 of the app's design]] gives. Before writing them down, the frontend's install and build and the app's release build were run as written; all three succeeded. The window itself was not opened.
- The graph file's name was checked against the builder's default policy (neurons with a superclass, the published signs, every connection), which is what `uv run drosophila data build malecns-v1.0` writes.
