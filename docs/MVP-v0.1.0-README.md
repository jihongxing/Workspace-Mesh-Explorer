# Workspace Mesh Explorer - MVP v0.1.0

## Overview

Workspace Mesh Explorer is a lightweight Rust desktop application for managing and viewing multiple local project workspaces.

## Features

- Multi-Project Management
- File Tree Navigation
- Read-Only File Viewer with syntax highlighting
- Real-Time File Monitoring
- Split Screen View
- Smart Filtering (ignores node_modules, target, .git)
- Safe file opening for unusual filenames
- Force-text fallback for non-standard content
- Hex preview for binary-like and oversized files

## System Requirements

- Windows 10 or later (64-bit)
- 100 MB RAM minimum
- 20 MB disk space

## Installation

1. Download workspace-mesh-explorer-v0.1.0-windows.zip
2. Extract to a location of your choice
3. Run workspace-mesh-explorer.exe

## Usage

### Adding a Project
1. Click "Add Project" button
2. Select a project directory
3. File tree loads automatically

### Viewing Files
1. Navigate the file tree
2. Click expand icon to open directories
3. Double-click a file to open it
4. If a file looks binary or too large, use the notice page actions to open hex preview or force text mode

### File Monitoring
- Automatically monitors all projects
- Modified files show warning status
- Click reload button to refresh content

## Known Limitations

- View-only (no editing)
- No search functionality
- No file operations from app
- Light mode only
- Embedded diagnostics, terminal, and AI workflow are not part of this MVP
- Rename handling still needs stronger end-to-end validation in the live watcher flow

## Version History

### v0.1.0 (MVP) - 2026-05-13
- Initial release
- Multi-project workspace management
- File tree navigation
- Read-only viewer with split view
- Real-time file monitoring
- Safe content-aware open behavior
- Hex preview and force-text fallback
