# Workspace Mesh Explorer (WME)

A Rust desktop workspace viewer for browsing multiple local code projects with live file-state awareness.

## Current Status

The project is currently in a usable MVP state.

- Three-panel desktop workspace built with `egui` / `eframe`
- Multi-project switching with live project status
- File tree with custom vector icons and broad file-type coverage
- Multi-tab viewer with split view
- Live file watching with reload flow
- Safer file opening for unknown names, large files, and binary-like files
- Hex preview and force-text fallback for non-standard files

For the latest implementation snapshot, see [docs/current-project-status.md](docs/current-project-status.md).

## What It Does

Workspace Mesh Explorer focuses on local multi-project visibility rather than full IDE editing. It is useful when you want to:

- keep several repositories open at once
- inspect file trees and source files quickly
- notice external file changes without leaving the app
- preview unusual files without crashing into hard extension-based rules

## Core Features

- Multi-project management
- Expandable file tree with custom folder and file icons
- Broad file-type detection for mainstream, second-tier, and ecosystem-specific files
- Read-only viewer with tabs and horizontal / vertical split modes
- External file change detection with reload prompts
- Graceful open strategy:
  - regular text opens directly
  - binary-like files show a safe notice page
  - large files can be force-opened or inspected in hex preview

## Requirements

- Rust 1.70+
- Cargo
- Windows is the primary verified platform for the current MVP

## Run

```bash
cargo run
```

## Build

```bash
cargo build
cargo build --release
```

## Verify

```bash
cargo fmt
cargo test
cargo build
```

## Project Structure

```text
src/
├── app/    # workspace state and tab management
├── core/   # shared models and events
├── fs/     # indexing, watching, reading, debouncing
├── ui/     # layout, panels, icons, syntax helpers
└── main.rs
```

## Key Docs

- [docs/requirements.md](docs/requirements.md)
- [docs/technical-solution.md](docs/technical-solution.md)
- [docs/implementation-plan.md](docs/implementation-plan.md)
- [docs/executable-task-list.md](docs/executable-task-list.md)
- [docs/current-project-status.md](docs/current-project-status.md)

## Known Limitations

- The viewer is still read-only
- Diagnostics, terminal, patch review, and agent workflow are not built into the UI yet
- File rename handling is planned in the architecture, but the current watcher path still needs stronger end-to-end coverage
- The project has a number of non-blocking `dead_code` warnings that do not prevent use

## Long-Term Direction

This project now has the shape of an AI coding workspace foundation. The planned next-stage direction has already been documented in the project docs:

- editable buffers
- diff / patch / accept-reject workflow
- terminal and task running
- diagnostics surfaced in the UI
- agent panel
- JiSpec-driven `spec -> task -> code -> verify`
- session memory, semantic index, and cross-file navigation

## Built With

- [egui](https://github.com/emilk/egui)
- [eframe](https://github.com/emilk/egui/tree/master/crates/eframe)
- [notify](https://github.com/notify-rs/notify)
