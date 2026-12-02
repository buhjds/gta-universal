const { app, BrowserWindow, WebContentsView, ipcMain, session, dialog, Menu, shell } = require('electron');
const path = require('path');
const { spawn } = require('child_process');
const crypto = require('crypto');

const REMOTE_PLAY_URL = 'https://xbox.com/remoteplay';
const isDev = process.argv.includes('--dev');

let mainWindow = null;
let remoteView = null;
let sidecar = null;
let healthTimer = null;

const SIDECAR_PORT = 8787;
// Per-launch secret so only this app instance can call the sidecar.
const SIDECAR_TOKEN = crypto.randomBytes(24).toString('hex');

// Only the main app renderer (our preload) may call privileged IPC.
function isTrustedSender(event) {
  return (
    mainWindow &&
    !mainWindow.isDestroyed() &&
    event &&
    event.sender === mainWindow.webContents
  );
}

function sidecarFetch(pathname, opts = {}) {
  return fetch(`http://127.0.0.1:${SIDECAR_PORT}${pathname}`, {
    ...opts,
    headers: { ...(opts.headers || {}), Authorization: `Bearer ${SIDECAR_TOKEN}` },
  });
}

async function checkSidecarHealth() {
  try {
    const res = await sidecarFetch('/health');
    return res.ok;
  } catch {
    return false;
  }
}

async function ensureSidecar() {
  const healthy = await checkSidecarHealth();
  if (!healthy) {
    console.error('sidecar unhealthy; restarting');
    stopSidecar();
    startSidecar();
  }
}

function startSidecar() {
  // In packaged mode, resolve ONLY the bundled binary (no dev-path fallback).
  // In dev, allow SIDECAR_PATH override then local target dirs.
  let candidates;
  if (app.isPackaged) {
    candidates = [
      process.env.SIDECAR_PATH,
      path.join(process.resourcesPath, 'gta-universal-sidecar'),
    ].filter(Boolean);
  } else {
    candidates = [
      process.env.SIDECAR_PATH,
      path.join(__dirname, '../../../target/release/gta-universal-sidecar'),
      path.join(__dirname, '../../../target/debug/gta-universal-sidecar'),
    ].filter(Boolean);
  }
  const sidecarPath = candidates.find((p) => require('fs').existsSync(p));
  if (!sidecarPath) {
    console.error('sidecar binary not found; tried:', candidates);
    return;
  }
  try {
    sidecar = spawn(sidecarPath, [String(SIDECAR_PORT)], {
      stdio: 'inherit',
      env: { ...process.env, SIDECAR_TOKEN },
    });
    sidecar.on('error', (err) => console.error('sidecar spawn error:', err.message));
    sidecar.on('exit', (code) => {
      console.error('sidecar exited with code', code);
      sidecar = null;
    });
  } catch (e) {
    console.error('sidecar start failed:', e.message);
  }
}

function stopSidecar() {
  if (sidecar) {
    try { sidecar.kill('SIGTERM'); } catch {}
    sidecar = null;
  }
  if (healthTimer) {
    clearInterval(healthTimer);
    healthTimer = null;
  }
}

function createMainWindow() {
  mainWindow = new BrowserWindow({
    width: 1280,
    height: 800,
    minWidth: 1024,
    minHeight: 700,
    title: 'GTA Universal',
    backgroundColor: '#050914',
    icon: app.isPackaged
      ? path.join(process.resourcesPath, 'icons/icon-256.png')
      : path.join(__dirname, '../build/icon-256.png'),
    show: false,
    maximizable: true,
    resizable: true,
    fullscreenable: true,
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
    },
  });

  // Track maximize state so any custom control reflects reality.
  mainWindow.on('maximize', () => {
    if (mainWindow) mainWindow.webContents.send('window:maximized', true);
  });
  mainWindow.on('unmaximize', () => {
    if (mainWindow) mainWindow.webContents.send('window:maximized', false);
  });

  // Open external links in the default browser; never open untrusted windows in-app.
  mainWindow.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//i.test(url)) shell.openExternal(url);
    return { action: 'deny' };
  });
  // Keep the main window on the app's own content.
  mainWindow.webContents.on('will-navigate', (event, url) => {
    const current = mainWindow.webContents.getURL();
    const sameOrigin = (u) => {
      try {
        return new URL(u).origin === new URL(current).origin;
      } catch {
        return false;
      }
    };
    if (!sameOrigin(url)) {
      event.preventDefault();
      if (/^https?:\/\//i.test(url)) shell.openExternal(url);
    }
  });

  mainWindow.once('ready-to-show', () => mainWindow.show());

  // Keep the Remote Play child view sized to the window content area.
  const syncRemoteBounds = () => {
    if (remoteView && mainWindow && !mainWindow.isDestroyed()) {
      remoteView.setBounds(mainWindow.getContentBounds());
    }
  };
  mainWindow.on('resize', syncRemoteBounds);
  mainWindow.on('maximize', syncRemoteBounds);
  mainWindow.on('unmaximize', syncRemoteBounds);
  mainWindow.on('enter-full-screen', syncRemoteBounds);
  mainWindow.on('leave-full-screen', syncRemoteBounds);

  if (isDev) {
    mainWindow.loadURL('http://localhost:1420');
  } else if (app.isPackaged) {
    // Packaged: frontend is shipped as an extraResource at resources/desktop/dist.
    mainWindow.loadFile(path.join(process.resourcesPath, 'desktop/dist/index.html'));
  } else {
    // Dev (non --dev): load the local build output.
    mainWindow.loadFile(path.join(__dirname, '../../desktop/dist/index.html'));
  }

  mainWindow.on('closed', () => {
    // Tear down the child view before dropping the window reference.
    if (remoteView) {
      try { remoteView.webContents.close(); } catch {}
      remoteView = null;
    }
    mainWindow = null;
  });
}

function openRemotePlayView() {
  if (!mainWindow) return;
  if (remoteView) {
    // Already open: just raise it (do not add a duplicate child view).
    if (!mainWindow.isDestroyed()) {
      mainWindow.contentView.addChildView(remoteView);
      remoteView.setBounds(mainWindow.getContentBounds());
    }
    return;
  }

  const bounds = mainWindow.getContentBounds();
  remoteView = new WebContentsView({
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
      partition: 'persist:remoteplay',
    },
  });

  // Chromium (Electron) supports WebRTC + H.264/AAC, so the stream can render in-app.
  remoteView.webContents.loadURL(REMOTE_PLAY_URL);
  mainWindow.contentView.addChildView(remoteView);
  remoteView.setBounds(bounds);

  remoteView.webContents.on('did-fail-load', (_e, code, desc) => {
    console.error('Remote Play load failed', code, desc);
  });
}

function closeRemotePlayView() {
  if (remoteView) {
    try { remoteView.webContents.close(); } catch {}
    if (mainWindow && !mainWindow.isDestroyed()) {
      try { mainWindow.contentView.removeChildView(remoteView); } catch {}
    }
    remoteView = null;
  }
}

ipcMain.handle('remoteplay:open', (event) => {
  if (!isTrustedSender(event)) return REMOTE_PLAY_URL;
  openRemotePlayView();
  return REMOTE_PLAY_URL;
});

ipcMain.handle('remoteplay:close', (event) => {
  if (!isTrustedSender(event)) return false;
  closeRemotePlayView();
  return true;
});

ipcMain.handle('remoteplay:url', () => REMOTE_PLAY_URL);

ipcMain.handle('sidecar:token', (event) => (isTrustedSender(event) ? SIDECAR_TOKEN : ''));

ipcMain.handle('shell:openPath', (event, p) => {
  if (!isTrustedSender(event)) return 'unauthorized';
  return shell.openPath(p);
});

ipcMain.handle('window:toggleMaximize', (event) => {
  if (!isTrustedSender(event) || !mainWindow) return false;
  if (mainWindow.isMaximized()) {
    mainWindow.unmaximize();
    return false;
  }
  mainWindow.maximize();
  return true;
});

ipcMain.handle('window:isMaximized', () => (mainWindow ? mainWindow.isMaximized() : false));

ipcMain.handle('window:toggleFullscreen', (event) => {
  if (!isTrustedSender(event) || !mainWindow) return false;
  mainWindow.setFullScreen(!mainWindow.isFullScreen());
  return mainWindow.isFullScreen();
});

ipcMain.handle('window:isFullscreen', () => (mainWindow ? mainWindow.isFullScreen() : false));

ipcMain.handle('dialog:pickFolder', async (event, title) => {
  if (!isTrustedSender(event)) return null;
  const res = await dialog.showOpenDialog(mainWindow, {
    title: title || 'Select Folder',
    properties: ['openDirectory'],
  });
  return res.canceled ? null : res.filePaths[0];
});

ipcMain.handle('dialog:pickFile', async (event, opts) => {
  if (!isTrustedSender(event)) return null;
  const filters = (opts && opts.filters) || [];
  const res = await dialog.showOpenDialog(mainWindow, {
    title: (opts && opts.title) || 'Select File',
    properties: ['openFile'],
    filters: filters.map((f) => ({ name: f.name, extensions: f.extensions })),
  });
  return res.canceled ? null : res.filePaths[0];
});

app.whenReady().then(() => {
  startSidecar();
  createMainWindow();
  // Native menu so F11 (toggle fullscreen) and standard shortcuts work.
  Menu.setApplicationMenu(
    Menu.buildFromTemplate([
      { label: 'File', submenu: [{ role: 'quit' }] },
      {
        label: 'View',
        submenu: [
          { label: 'Toggle Full Screen', accelerator: 'F11', click: () => { if (mainWindow) mainWindow.setFullScreen(!mainWindow.isFullScreen()); } },
          { type: 'separator' },
          { role: 'resetZoom' },
          { role: 'zoomIn' },
          { role: 'zoomOut' },
          { type: 'separator' },
          { role: 'toggleDevTools' },
        ],
      },
    ])
  );
  // Health-check the sidecar every 10s; restart if it dies.
  healthTimer = setInterval(() => { ensureSidecar(); }, 10000);

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createMainWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') {
    stopSidecar();
    app.quit();
  }
});

app.on('before-quit', () => {
  stopSidecar();
});