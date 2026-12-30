# Architecture

> **Status:** this is the planned design. The engine runs as `glimpseekd` and `glimpseek` can search names and text through it; models, the launcher and Windows sockets are not done. Progress is tracked in the [milestones](https://github.com/go3-14/glimpseek/milestones).

The engine's storage, scanning and job rules are in [ENGINE.md](ENGINE.md).

## Overview

Glimpseek has a resident engine and thin clients. The engine owns all data and models. The launcher and the command line only send queries and show results.

```
launcher (Tauri) ──┐
                   ├── JSON lines over a local socket ──> engine (glimpseekd)
CLI (glimpseek) ───┘                                        ├── SQLite database
                                                            ├── background job queue
                                                            └── ONNX models
```

## Crates

| Crate | Responsibility |
|---|---|
| `glimpseek-proto` | Message types shared by the engine and its clients |
| `glimpseek-core` | Storage, scanning, watching, extraction, search and ranking |
| `glimpseek-models` | Image, text and OCR models |
| `glimpseek-platform` | Code that differs by operating system |
| `glimpseek-engine` | The `glimpseekd` background service |
| `glimpseek-cli` | The `glimpseek` command |
| `app/src-tauri` (`glimpseek-launcher`) | The launcher window (Tauri, React page in `app/`), controlled over its own socket; see [LAUNCHER.md](LAUNCHER.md) |

`glimpseek-core` does not depend on `glimpseek-models`. It defines the interfaces it needs, and the engine connects the two. Storage and search can then be tested without downloading a model.

Only `glimpseek-platform` may contain operating-system-specific code, apart from the socket type in the engine and CLI.

## Indexing

1. The scanner or file watcher finds a new or changed file.
2. The file's details are written to SQLite, so it can be found by name straight away.
3. Slower work is queued: text extraction, then embeddings, then OCR where enabled.
4. Each finished job saves its results and its completed state in the same transaction.

If the engine stops at any point, unfinished jobs are still queued when it starts again. An error in one file is recorded and the queue moves on.

## Searching

1. Name and keyword results are returned first.
2. The query is turned into vectors, then compared with stored text and photo vectors.
3. Results are merged and sent again as each list arrives.
4. A newer query cancels an older one from the same client.

## Speed and memory targets

These are goals, not measurements. Measured results will be published in `eval/reports/`.

| Target | Goal |
|---|---|
| Hotkey to visible launcher | under 100 ms |
| Name and keyword results | under 50 ms |
| Meaning and photo results | under 200 ms |
| Idle engine memory, excluding index data | under 300 MB |

## Privacy and safety

- Files are opened read-only. Glimpseek never changes, moves or deletes them.
- Searches and file contents never leave the computer. The only network use is downloading models, which are checked against known checksums.
- The socket is accessible only to the current user. There is no network listener.
- SSH keys, browser profiles and similar locations are skipped by default.
- Logs never contain file contents or search text.
