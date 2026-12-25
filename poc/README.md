# Phase 4 test programs

These programs answer the [open questions of the architecture](../docs/architecture/ARCHITECTURE.md#phase-4-checks). **They are not the app and will be removed** when their results are in the engine.

| Folder | What it tests |
|---|---|
| `files/` | Safe moves, swaps during a move, Trash, speed, cloud files, browsers, recovery |
| `window/` | A window with a storage map, its speed, and the packages for each system |
| `run/` | Scripts that run everything on GitHub's throwaway computers. They refuse to start elsewhere |

## Safety

- Every program creates its own folder with a marker file and refuses every path outside it.
- All files are made up. No personal folder is searched. The browser check reads only the names of cache folders.
- The real Trash is used only with `--real-trash yes`. On Linux the test uses a made-up Trash.

## Run

```text
cd poc/files
cargo test
cargo run --release -- moves
cargo run --release -- race --n 100000
cargo run --release -- trash
cargo run --release -- crash
cargo run --release -- speed --n 1000000
```

`speed` creates 1 million small files without content in the temporary folder and removes them afterwards.
