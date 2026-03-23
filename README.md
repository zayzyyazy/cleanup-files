# Cleanup Native

A native macOS app wrapper around a local Flask cleanup tool. It scans folders, groups files into meaningful categories, generates cleanup suggestions, and lets you act on them — with everything moving to Trash, not permanent delete.

---

## What It Does (V1)

- Scans a folder and groups files into typed buckets (images, documents, archives, code, etc.)
- Surfaces smart cleanup suggestions based on file type, size, and age
- Supports batch trash actions — select and move multiple files at once
- Finds and flags duplicate files for cleanup
- Organizes the Desktop into typed subfolders

---

## Core Features

- Folder scanning with categorized file grouping
- Cleanup suggestions with context (type, size, last modified)
- Batch select and trash
- Duplicate detection
- Desktop organization into labeled folders
- Dark UI styled for macOS

---

## Tech Stack

| Layer | Tech |
|---|---|
| Backend | Python / Flask |
| Frontend | Vanilla HTML/CSS/JS (single file) |
| Native wrapper | Tauri 2 (Rust) |
| Packaging | Tauri bundler (macOS `.app`) |

---

## How It Works

The Tauri app launches on startup and immediately spawns the local Flask server (`app.py`). It then polls port 5001 until Flask is ready (up to 15 seconds), and loads the UI from `http://127.0.0.1:5001` inside the native window.

The Flask backend does all the real work — scanning, grouping, suggesting, and moving files. The frontend is a single `index.html` that talks to the Flask API directly. The Tauri layer is purely a native shell: window management, app lifecycle, and process launch.

---

## Folder Structure

```
cleanup-native/
  src/
    index.html          # Full frontend — UI, styles, and API calls in one file
  src-tauri/
    src/
      lib.rs            # Launches Flask, waits for ready, starts Tauri window
      main.rs           # Entry point
    icons/              # App icons for bundling
    capabilities/       # Tauri permission config
    tauri.conf.json     # App config — window size, URL, bundle settings
    Cargo.toml          # Rust dependencies
  package.json          # Tauri CLI wrapper
```

The Flask backend (`app.py`) lives separately at `~/cleanup_tool/` and is not included in this repo.

---

## How to Run

### Flask only (no native wrapper)

```bash
cd ~/cleanup_tool
python3 app.py
```

Then open `http://127.0.0.1:5001` in a browser.

### Native Tauri wrapper (dev mode)

Make sure Flask is running or will be auto-launched by the Rust backend.

```bash
npm install
npm run tauri dev
```

This builds the Rust layer, launches the app window, and loads the UI from the running Flask server.

---

## How to Build

```bash
npm run tauri build
```

Produces a macOS `.app` bundle in `src-tauri/target/release/bundle/macos/`.

Prerequisites:
- Rust (via [rustup](https://rustup.rs))
- Node.js
- Python 3 with Flask (`pip install flask`)
- Xcode Command Line Tools

---

## Safety

All file actions move items to the macOS Trash. Nothing is permanently deleted. You can recover anything from Trash before emptying it.

---

## Known Limitations

- The Flask backend path (`~/cleanup_tool/app.py`) is currently hardcoded in `src-tauri/src/lib.rs`
- No bundled backend — Python and Flask must be installed separately
- Tauri window title and identifier are still at defaults from project scaffolding
- No preferences, no persistent scan history

---

## Version

**V1** — first working release.

The core loop works: scan, review, act. Future versions will improve tagging accuracy, grouping intelligence, file-type understanding, and the overall organization workflow. V1 is intentionally minimal.

---

## Future Versions

- Smarter file tagging and category detection
- Better duplicate grouping (not just name/size matching)
- Project-aware file intelligence (detect related files, group by project)
- Configurable rules and ignore lists
- Bundled backend — no external Python install required
- More polished organization workflows for Desktop and Downloads
