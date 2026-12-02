# GTA Universal

A lightweight, open-source desktop launcher and management platform for Grand Theft Auto games on Linux and Windows.

GTA Universal helps you detect, organize, launch, and mod your legitimate GTA installations from a single polished interface.

## Architecture

GTA Universal has two interchangeable desktop shells that share the same React/TypeScript frontend and the same Rust core:

- **Electron (primary desktop shell)** — `apps/electron`. Uses Chromium, so the in-app Xbox Remote Play (Beta) view can render WebRTC/H.264 streams. The Rust core runs as a localhost **sidecar** (`apps/sidecar`, `gta-universal-sidecar`) over an authenticated HTTP bridge (per-launch bearer token).
- **Tauri v2 (preserved alternative)** — `apps/desktop/src-tauri`. Lightweight system-webview shell. Note: Linux WebKitGTK lacks WebRTC/H.264, so in-app Remote Play streaming is limited there.

The shared Rust core lives in `crates/core` (detection, SQLite, mod manager, saves, metrics).

## Features

- **Game Library** — Heroic-inspired library with cover artwork, grid/list views, search, and game detail pages.
- **Smart Detection** — Content-based detection engine that inspects executables, data files, and directory structures (not just filenames) with confidence scoring.
- **Launch Management** — Launch games with custom arguments, working directories, environment variables, and Wine/Proton compatibility settings.
- **Mod Hub** — Browse, install, enable/disable, and manage mods with backup and rollback support.
- **Save Management** — Discover save locations, create backups, and restore safely with confirmation.
- **Performance Monitoring** — Live CPU, memory, and GPU information read from the OS (no fabricated metrics).
- **Seven Themes** — GTA Universal Dark, GTA III, Vice City, San Andreas, GTA IV, GTA V, and Light.
- **Artwork System** — Centralized artwork registry with lazy loading and graceful fallbacks.

## Legal

GTA Universal is an independent project and is not affiliated with or endorsed by Rockstar Games or Take-Two Interactive.

This application does **not** bundle, distribute, or download copyrighted GTA game binaries or assets. You must own legitimate copies of the games you manage. Artwork shown is promotional material served from public storefront CDNs and is not redistributed by this project.

## Requirements

- Linux (tested on Fedora 45, Intel N200, 8 GB RAM)
- Rust (stable) and Cargo
- Node.js 18+ and npm
- Tauri v2 build dependencies for your distribution (e.g. `webkit2gtk4.1`, `libappindicator`, `librsvg`)

## Building & Packaging

### Electron (primary)
```bash
# 1. Build the Rust sidecar (release for packaging)
cargo build --release -p gta-universal-sidecar

# 2. Build the frontend
cd apps/desktop && npm install && npm run build

# 3. Run in development
cd apps/electron && npm install
SIDECAR_PATH=../../target/debug/gta-universal-sidecar npm start

# 4. Package installers (AppImage, deb, rpm, Windows portable exe)
npx electron-builder --linux AppImage --linux deb --linux rpm --win portable
```

### Tauri (alternative)
```bash
cd apps/desktop
npm install
npm run tauri dev      # development
npm run tauri build    # production bundles
```

### Rust checks (workspace root)
```bash
cargo fmt --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
```

## Remote Play (Beta)
Remote Play streams games from **your own Xbox console** inside an in-app Chromium window (Electron only). It requires a Microsoft account, an Xbox with Remote Features enabled, and a supported connection. Microsoft does not officially support Linux; no authentication/DRM/anti-cheat is bypassed. See the in-app Remote Play page for setup steps.

## Usage

1. Launch GTA Universal.
2. Click **Scan** to auto-detect GTA installations, or **Add Game** to select a folder manually.
3. Open **Library** to configure executables, launch arguments, and Wine/Proton settings, then press **Play**.
4. Use **Mod Hub** to install and manage mods (opt-in, with backups).
5. Use **Saves** to back up and restore save games.
6. Pick a theme in **Settings**.

## Mod Safety

- Mod installation is opt-in and validates downloads.
- Archives are inspected for path traversal and extraction limits.
- Files are backed up before replacement.
- Downloaded files are never executed silently.

## Known Limitations

- In-game FPS overlay is not implemented; the Performance page shows only OS-level metrics.
- Wine/Proton launching is detected and configured but full runner integration is still being completed.
- The built-in mod catalog is a local fallback; live provider integrations require documented API access.
- Save discovery covers common Wine/Proton and native locations; custom locations may need manual configuration.

## License

See [LICENSE](LICENSE).