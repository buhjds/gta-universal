# GTA Universal

A lightweight, open-source desktop launcher and management platform for Grand Theft Auto games on Linux. Built with Rust, Tauri v2, React, and TypeScript.

GTA Universal helps you detect, organize, launch, and mod your legitimate GTA installations from a single polished interface.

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

## Building

```bash
# Install frontend dependencies
cd apps/desktop
npm install

# Development run
npm run tauri dev

# Production build
npm run tauri build
```

The Rust workspace can be checked/tested from the repository root:

```bash
cargo fmt --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
```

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