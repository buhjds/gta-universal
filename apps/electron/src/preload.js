const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('remotePlay', {
  open: () => ipcRenderer.invoke('remoteplay:open'),
  close: () => ipcRenderer.invoke('remoteplay:close'),
  url: () => ipcRenderer.invoke('remoteplay:url'),
});

contextBridge.exposeInMainWorld('gtaDialog', {
  pickFolder: (title) => ipcRenderer.invoke('dialog:pickFolder', title),
  pickFile: (opts) => ipcRenderer.invoke('dialog:pickFile', opts),
});

contextBridge.exposeInMainWorld('gtaWindow', {
  toggleMaximize: () => ipcRenderer.invoke('window:toggleMaximize'),
  isMaximized: () => ipcRenderer.invoke('window:isMaximized'),
  onMaximizeChange: (cb) => ipcRenderer.on('window:maximized', (_e, v) => cb(v)),
  toggleFullscreen: () => ipcRenderer.invoke('window:toggleFullscreen'),
  isFullscreen: () => ipcRenderer.invoke('window:isFullscreen'),
});

contextBridge.exposeInMainWorld('gtaSidecar', {
  getToken: () => ipcRenderer.invoke('sidecar:token'),
});

contextBridge.exposeInMainWorld('gtaShell', {
  openPath: (p) => ipcRenderer.invoke('shell:openPath', p),
});