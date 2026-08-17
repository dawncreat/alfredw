# AlfredW

An Alfred-like launcher for **Windows**, built with [Tauri 2](https://tauri.app) (Rust) and React/TypeScript. It can also be built and run on macOS, which is handy for development.

Press **Alt+Space** and just type.

## Features

- **App launcher** — indexes Start Menu shortcuts, Microsoft Store (UWP) apps and registry App Paths (on macOS: `/Applications`), with fuzzy search that learns from your usage (frecency ranking).
- **File search** — a background file index with a live filesystem watcher.
  - `open <name>` search files, `find <name>` reveal in the file manager, `in <text>` search file contents
  - Start with `/`, `~` or `C:\` to navigate the filesystem; `Tab` autocompletes, `→` opens the file-actions panel (open, reveal, copy path, terminal here, large type).
- **Calculator** — type `2+2*10` inline, or `=sqrt(16)+sin(0)` for advanced functions. Enter copies the result.
- **Web search** — `g rust`, `yt lofi`, `wiki tauri`, `gh alfredw`... plus your own custom searches with `{query}` URL templates and fallback searches when nothing matches. URLs open directly.
- **Clipboard history** — text, images and file paths, searchable, with pinning and retention control. Open with `Alt+Shift+V` or by typing `clip`. Enter pastes into the app you came from.
- **Snippets** — collections, keywords, placeholders (`{date}`, `{time}`, `{datetime}`, `{clipboard}`, `{cursor}`), pasted from the launcher (`snip`) or auto-expanded as you type anywhere (Windows keyboard hook).
- **System commands** — lock, sleep, restart, shut down, log out, empty trash, volume up/down/mute.
- **Terminal** — `> ipconfig` runs commands in Windows Terminal/PowerShell (Terminal.app on macOS).
- **Bookmarks** — searches Chrome, Edge, Brave and Firefox bookmarks.
- **Contacts** — searches `.vcf` (vCard) files from a folder you pick; Enter copies the email/phone.
- **Music** — `play`, `next`, `previous` media-key controls.
- **Large Type** — `⌘/Ctrl+L` displays the selected result huge on screen.
- **Workflows** — a visual node editor (triggers → inputs → actions → outputs) with hotkey and keyword triggers, Script Filters using **Alfred's JSON protocol**, script actions in PowerShell/cmd/bash/Python/Node, notifications, clipboard and Large Type outputs. Import/export as `.alfredwworkflow` bundles.
- **Themes** — three built-in themes plus a full appearance editor (colors, font, radius, opacity, blur) with import/export.
- **Hotkeys** — every viewer and workflow can get its own global shortcut.
- **Usage dashboard**, **launch at login**, **system tray**, single-instance.

## Development

Prerequisites: [Node.js](https://nodejs.org) ≥ 20, [Rust](https://rustup.rs) stable, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS (on Windows: WebView2 + MSVC build tools).

```bash
npm install
npm run tauri dev     # run the app with hot reload
```

Run the Rust test suite:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

## Building installers

```bash
npm run tauri build
```

On Windows this produces an `.msi` (WiX) and `.exe` (NSIS) installer under `src-tauri/target/release/bundle/`. CI (`.github/workflows/build.yml`) builds Windows and macOS bundles on every push and attaches installers to a draft GitHub release for `v*` tags. Updates are shipped through the Releases page.

## Architecture

- `src-tauri/` — Rust backend
  - `platform/` — OS abstraction trait with Windows and macOS implementations (app indexing, launching, system commands, terminals, bookmark locations)
  - `indexer/` — app index and file index (walkdir + notify watcher)
  - `features/` — calculator, web search, system commands, clipboard monitor, snippets (+ Windows low-level keyboard hook), bookmarks, contacts
  - `workflow/` — workflow schema, script runners, graph execution engine
  - `router.rs` — routes a query to every provider and ranks results (fuzzy score + frecency from SQLite)
- `src/` — React frontend: launcher window (`search/`), preferences window (`prefs/`) with the React Flow workflow editor and theme editor

Data lives in the per-user app-data directory (`%APPDATA%/com.alfredw.app` on Windows): `settings.json`, `alfredw.db` (SQLite: clipboard, snippets, usage), `themes/`, `workflows/`.

## Default keyboard reference

| Keys | Action |
| --- | --- |
| `Alt+Space` | Summon / dismiss AlfredW |
| `Alt+Shift+V` | Clipboard history |
| `↑ ↓` / `Enter` | Navigate / action result |
| `Tab` | Autocomplete |
| `→` | File actions panel |
| `⌘/Ctrl+1..9` | Action the nth result |
| `⌘/Ctrl+L` | Large Type |
| `⌘/Ctrl+,` | Preferences |
| `Esc` | Back / close |
