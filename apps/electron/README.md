# GTA Universal — Electron Shell

Electron-based shell for GTA Universal. Reuses the existing React frontend and runs the Rust core as a localhost sidecar. Uses Chromium (Electron) so the in-app Xbox Remote Play view can render WebRTC/H.264 streams.

## Architecture
- **Renderer**: existing React app (`apps/desktop`), with `api/tauri.ts` auto-routing `invoke()` to the sidecar when `window.remotePlay` is present.
- **Sidecar**: `gta-universal-sidecar` (Rust) exposes the real core over `http://127.0.0.1:8787/invoke`.
- **Native dialogs**: Electron `dialog` for folder/file pickers (`window.gtaDialog`).
- **Remote Play**: Electron `WebContentsView` loading `https://xbox.com/remoteplay` (official Microsoft page; user signs in themselves).

## Run (dev)
```bash
cargo build -p gta-universal-sidecar
cd apps/desktop && npm run build
cd apps/electron && SIDECAR_PATH=../../target/debug/gta-universal-sidecar npm start
```

## Package (Fedora)
```bash
npm run build:sidecar      # release sidecar
npm run build:frontend
npm run pack               # produces rpm + AppImage in apps/electron/release
```

## Notes
- Linux WebKitGTK is not used here; Electron's Chromium provides WebRTC + H.264/AAC.
- Remote Play is an external-browser/in-app-window integration; Microsoft authentication stays in its official flow. No DRM/anti-cheat bypass.
- The sidecar must be built for the target (release for packaging).