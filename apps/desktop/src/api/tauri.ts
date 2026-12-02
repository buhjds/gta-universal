import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import type {
  AddGameInstallationRequest,
  CatalogGame,
  CreateModProfileRequest,
  DetectedInstall,
  FileFilter,
  ImportRequest,
  InstallModRequest,
  Installation,
  LibraryStats,
  ModCatalogEntry,
  ModCatalogFilters,
  ModConflict,
  ModDownload,
  ModFileBackup,
  ModInstallResult,
  ModProfile,
  ModProfileWithEntries,
  ModRecord,
  SwitchModProfileRequest,
  UpdateInstallationRequest,
  SystemMetrics,
  DiscoveredSave,
  SaveBackup,
} from '../types';

declare global {
  interface Window {
    remotePlay?: {
      open: () => Promise<string>;
      close: () => Promise<boolean>;
      url: () => Promise<string>;
    };
    gtaSidecar?: {
      getToken: () => Promise<string>;
    };
    gtaShell?: {
      openPath: (p: string) => Promise<string>;
    };
    gtaDialog?: {
      pickFolder: (title?: string) => Promise<string | null>;
      pickFile: (opts?: { title?: string; filters?: FileFilter[] }) => Promise<string | null>;
    };
  }
}

const SIDECAR_URL = 'http://127.0.0.1:8787/invoke';
let cachedToken: string | null = null;

async function getSidecarToken(): Promise<string | null> {
  if (cachedToken) return cachedToken;
  if (typeof window !== 'undefined' && window.gtaSidecar) {
    try {
      cachedToken = await window.gtaSidecar.getToken();
      return cachedToken;
    } catch {
      return null;
    }
  }
  return null;
}

async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (typeof window !== 'undefined' && window.gtaSidecar) {
    const token = await getSidecarToken();
    const res = await fetch(SIDECAR_URL, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
      },
      body: JSON.stringify({ command, args: args ?? {} }),
    });
    const json = await res.json();
    if (json && json.error) throw new Error(json.error);
    return (json ? json.ok : null) as T;
  }
  return tauriInvoke<T>(command, args);
}

export async function getDatabasePath(): Promise<string> {
  return invoke('get_database_path');
}

export async function initializeDatabase(dbPath: string): Promise<void> {
  return invoke('initialize_database', { dbPath });
}

export async function getLibraryStats(dbPath: string): Promise<LibraryStats> {
  return invoke('get_library_stats', { dbPath });
}

export async function listCatalogGames(dbPath: string): Promise<CatalogGame[]> {
  return invoke('list_catalog_games', { dbPath });
}

export async function listInstallations(
  dbPath: string,
  gameId?: string
): Promise<Installation[]> {
  return invoke('list_installations', { dbPath, gameId });
}

export async function createInstallation(
  dbPath: string,
  installation: ImportRequest
): Promise<number> {
  return invoke('create_installation', { dbPath, installation });
}

export async function seedCatalog(dbPath: string): Promise<number> {
  return invoke('seed_catalog', { dbPath });
}

export async function pickFolder(title?: string): Promise<string | null> {
  if (typeof window !== 'undefined' && window.gtaDialog) {
    return window.gtaDialog.pickFolder(title);
  }
  return invoke('pick_folder', { title });
}

export async function pickFile(title?: string, filters?: FileFilter[]): Promise<string | null> {
  if (typeof window !== 'undefined' && window.gtaDialog) {
    return window.gtaDialog.pickFile({ title, filters });
  }
  return invoke('pick_file', { title, filters });
}

export async function scanForGames(): Promise<DetectedInstall[]> {
  return invoke('scan_for_games');
}

export async function detectGameFromPath(path: string): Promise<DetectedInstall | null> {
  return invoke('detect_game_from_path', { path });
}

export async function addGameInstallation(
  dbPath: string,
  request: AddGameInstallationRequest
): Promise<number> {
  return invoke('add_game_installation', {
    db_path: dbPath,
    install_path: request.install_path,
    executable_path: request.executable_path,
    game_id: request.game_id,
    source: request.source,
    launch_method: request.launch_method,
  });
}

export async function installMod(
  dbPath: string,
  request: InstallModRequest
): Promise<ModInstallResult> {
  return invoke('install_mod', { dbPath, request });
}

export async function uninstallMod(dbPath: string, modRecordId: number): Promise<void> {
  return invoke('uninstall_mod', { dbPath, modRecordId });
}

export async function enableMod(dbPath: string, modRecordId: number): Promise<ModFileBackup[]> {
  return invoke('enable_mod', { dbPath, modRecordId });
}

export async function disableMod(dbPath: string, modRecordId: number): Promise<void> {
  return invoke('disable_mod', { dbPath, modRecordId });
}

export async function listInstalledMods(dbPath: string, gameId: string): Promise<ModRecord[]> {
  return invoke('list_installed_mods', { dbPath, gameId });
}

export async function listModCatalog(
  dbPath: string,
  filters?: ModCatalogFilters
): Promise<ModCatalogEntry[]> {
  return invoke('list_mod_catalog', { dbPath, filters });
}

export async function getModCatalogEntry(
  dbPath: string,
  id: string
): Promise<ModCatalogEntry | null> {
  return invoke('get_mod_catalog_entry', { dbPath, id });
}

export async function createModProfile(
  dbPath: string,
  request: CreateModProfileRequest
): Promise<number> {
  return invoke('create_mod_profile', { dbPath, request });
}

export async function switchModProfile(
  dbPath: string,
  request: SwitchModProfileRequest
): Promise<void> {
  return invoke('switch_mod_profile', { dbPath, request });
}

export async function getModProfileWithEntries(
  dbPath: string,
  profileId: number
): Promise<ModProfileWithEntries | null> {
  return invoke('get_mod_profile_with_entries', { dbPath, profileId });
}

export async function listModProfiles(
  dbPath: string,
  installationId: number
): Promise<ModProfile[]> {
  return invoke('list_mod_profiles', { dbPath, installationId });
}

export async function addModToProfile(
  dbPath: string,
  profileId: number,
  modRecordId: number,
  enabled: boolean,
  loadOrder: number
): Promise<number> {
  return invoke('add_mod_to_profile', { dbPath, profileId, modRecordId, enabled, loadOrder });
}

export async function removeModFromProfile(
  dbPath: string,
  profileId: number,
  modRecordId: number
): Promise<void> {
  return invoke('remove_mod_from_profile', { dbPath, profileId, modRecordId });
}

export async function listModDownloads(
  dbPath: string,
  gameId: string,
  limit: number
): Promise<ModDownload[]> {
  return invoke('list_mod_downloads', { dbPath, gameId, limit });
}

export async function listModConflicts(
  dbPath: string,
  gameId: string
): Promise<ModConflict[]> {
  return invoke('list_mod_conflicts', { dbPath, gameId });
}

export async function listModFileBackups(
  dbPath: string,
  modRecordId: number
): Promise<ModFileBackup[]> {
  return invoke('list_mod_file_backups', { dbPath, modRecordId });
}

export async function getModCatalogCategories(dbPath: string): Promise<string[]> {
  return invoke('get_mod_catalog_categories', { dbPath });
}

export async function openFolder(path: string): Promise<void> {
  if (typeof window !== 'undefined' && window.gtaShell) {
    await window.gtaShell.openPath(path);
    return;
  }
  await invoke('open_folder', { path });
}

export async function launchGame(dbPath: string, installationId: number): Promise<string> {
  return invoke('launch_game', { dbPath, installationId });
}

export async function updateInstallation(
  dbPath: string,
  installationId: number,
  request: UpdateInstallationRequest
): Promise<void> {
  return invoke('update_installation', { dbPath, installationId, request });
}

export async function deleteInstallation(dbPath: string, installationId: number): Promise<void> {
  return invoke('delete_installation', { dbPath, installationId });
}

export async function pickExecutable(title?: string): Promise<string | null> {
  return invoke('pick_file', {
    title: title ?? 'Select Game Executable',
    filters: [{ name: 'Executables', extensions: ['exe', 'bat', 'cmd', 'sh', ''] }],
  });
}

export async function getSystemMetrics(): Promise<SystemMetrics> {
  return invoke('get_system_metrics');
}

export async function openRemotePlay(): Promise<string> {
  if (typeof window !== 'undefined' && window.remotePlay) {
    return window.remotePlay.open();
  }
  return invoke('open_remote_play');
}

export async function openRemotePlayWindow(): Promise<string> {
  if (typeof window !== 'undefined' && window.remotePlay) {
    return window.remotePlay.open();
  }
  return invoke('open_remote_play_window');
}

export async function getRemotePlayUrl(): Promise<string> {
  if (typeof window !== 'undefined' && window.remotePlay) {
    return window.remotePlay.url();
  }
  return invoke('remote_play_url');
}

export async function discoverSaves(): Promise<DiscoveredSave[]> {
  return invoke('discover_saves');
}

export async function createSaveBackup(
  dbPath: string,
  gameId: string,
  sourceDir: string
): Promise<number> {
  return invoke('create_save_backup', { dbPath, gameId, sourceDir });
}

export async function listSaveBackups(dbPath: string, gameId: string): Promise<SaveBackup[]> {
  return invoke('list_save_backups', { dbPath, gameId });
}

export async function restoreSaveBackup(
  dbPath: string,
  backupId: number,
  targetDir: string
): Promise<void> {
  return invoke('restore_save_backup', { dbPath, backupId, targetDir });
}