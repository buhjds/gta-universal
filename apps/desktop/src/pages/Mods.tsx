import { useState, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type {
  ModCatalogEntry,
  ModRecord,
  ModProfile,
  ModDownload,
  ModConflict,
  ModFileBackup,
  InstallModRequest,
  ModCatalogFilters,
} from '../types';
import { GameArtworkImage } from '../components/GameArtworkImage';

type ModTab = 'discover' | 'installed' | 'profiles' | 'downloads' | 'backups' | 'conflicts' | 'cheats';

export function Mods() {
  const [activeTab, setActiveTab] = useState<ModTab>('discover');
  const [gameId, setGameId] = useState<string>('gta5');
  const [catalogMods, setCatalogMods] = useState<ModCatalogEntry[]>([]);
  const [installedMods, setInstalledMods] = useState<ModRecord[]>([]);
  const [profiles, setProfiles] = useState<ModProfile[]>([]);
  const [downloads, setDownloads] = useState<ModDownload[]>([]);
  const [conflicts, setConflicts] = useState<ModConflict[]>([]);
  const [backups] = useState<ModFileBackup[]>([]);
  const [categories, setCategories] = useState<string[]>([]);
  const [selectedCategory, setSelectedCategory] = useState<string>('');
  const [searchQuery, setSearchQuery] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const dbPath = '/home/user/.local/share/gta-universal/gta-universal.db';

  const loadData = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const filters: ModCatalogFilters = {
        game_id: gameId,
        category: selectedCategory || undefined,
        search: searchQuery || undefined,
        installed_only: false,
        official_only: false,
      };
      const [catalog, installed, profilesData, downloadsData, conflictsData, cats] = await Promise.all([
        invoke('list_mod_catalog', { dbPath, filters }) as Promise<ModCatalogEntry[]>,
        invoke('list_installed_mods', { dbPath, gameId }) as Promise<ModRecord[]>,
        invoke('list_mod_profiles', { dbPath, installationId: 1 }) as Promise<ModProfile[]>,
        invoke('list_mod_downloads', { dbPath, gameId, limit: 50 }) as Promise<ModDownload[]>,
        invoke('list_mod_conflicts', { dbPath, gameId }) as Promise<ModConflict[]>,
        invoke('get_mod_catalog_categories', { dbPath }) as Promise<string[]>,
      ]);
      setCatalogMods(catalog);
      setInstalledMods(installed);
      setProfiles(profilesData);
      setDownloads(downloadsData);
      setConflicts(conflictsData);
      setCategories(cats);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to load data');
    } finally {
      setLoading(false);
    }
  }, [gameId, selectedCategory, searchQuery]);

  useEffect(() => {
    loadData();
  }, [loadData]);

  const handleInstallMod = async (catalogEntry: ModCatalogEntry) => {
    try {
      const request: InstallModRequest = {
        mod_catalog_id: catalogEntry.id,
        game_id: gameId,
        installation_id: 1,
        target_profile_id: undefined,
        auto_enable: true,
      };
      await invoke('install_mod', { dbPath, request });
      loadData();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to install mod');
    }
  };

  const handleToggleMod = async (mod: ModRecord) => {
    try {
      if (mod.enabled) {
        await invoke('disable_mod', { dbPath, modRecordId: mod.id });
      } else {
        await invoke('enable_mod', { dbPath, modRecordId: mod.id });
      }
      loadData();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to toggle mod');
    }
  };

  const handleUninstallMod = async (modId: number) => {
    if (!confirm('Are you sure you want to uninstall this mod?')) return;
    try {
      await invoke('uninstall_mod', { dbPath, modRecordId: modId });
      loadData();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to uninstall mod');
    }
  };

  const handleCreateProfile = async () => {
    const name = prompt('Enter profile name:');
    if (!name) return;
    try {
      await invoke('create_mod_profile', { dbPath, request: { game_id: gameId, installation_id: 1, name, description: '', is_default: false } });
      loadData();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to create profile');
    }
  };

  const handleSwitchProfile = async (profileId: number) => {
    try {
      await invoke('switch_mod_profile', { dbPath, request: { profile_id: profileId, game_id: gameId, installation_id: 1 } });
      loadData();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to switch profile');
    }
  };

  const tabs: { id: ModTab; label: string; icon: React.ReactNode }[] = [
    { id: 'discover', label: 'Discover', icon: <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" /></svg> },
    { id: 'installed', label: 'Installed', icon: <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16l4 5 8-9m-8 9h18m-8-9v18m0 0l-4-5m4 5l4-5" /></svg> },
    { id: 'profiles', label: 'Profiles', icon: <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" /></svg> },
    { id: 'downloads', label: 'Downloads', icon: <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" /></svg> },
    { id: 'backups', label: 'Backups', icon: <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 19l-7-7m0 0l7-7m-7 7h18" /></svg> },
    { id: 'conflicts', label: 'Conflicts', icon: <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" /></svg> },
    { id: 'cheats', label: 'Cheats & Gameplay', icon: <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" /></svg> },
  ];

  const renderDiscover = () => (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row gap-4">
        <div className="relative flex-1">
          <svg className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-dark-muted" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" /></svg>
          <input
            type="text"
            placeholder="Search mods..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="input pl-10 w-full"
          />
        </div>
        <select
          value={selectedCategory}
          onChange={(e) => setSelectedCategory(e.target.value)}
          className="input w-full sm:w-48"
        >
          <option value="">All Categories</option>
          {categories.map(cat => (
            <option key={cat} value={cat}>{cat}</option>
          ))}
        </select>
      </div>

      {loading ? (
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
          {[...Array(8)].map((_, i) => (
            <div key={i} className="card p-4 animate-pulse">
              <div className="h-32 bg-dark-bg rounded-lg mb-3" />
              <div className="h-4 bg-dark-bg rounded w-3/4 mb-2" />
              <div className="h-3 bg-dark-bg rounded w-1/2" />
            </div>
          ))}
        </div>
      ) : (
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
          {catalogMods.map(mod => {
            const fallbackGameId = mod.supported_games?.[0] ?? 'gta5';
            return (
            <div key={mod.id} className="card p-4 hover:border-dark-accent/50 transition-colors group">
              <div className="aspect-video bg-dark-bg rounded-lg mb-3 relative overflow-hidden">
                {mod.preview_image ? (
                  <img src={mod.preview_image} alt={mod.name} className="w-full h-full object-cover" loading="lazy" />
                ) : (
                  <div className="absolute inset-0">
                    <GameArtworkImage gameId={fallbackGameId} variant="header" className="w-full h-full opacity-40 group-hover:opacity-60 transition-opacity" />
                    <div className="absolute inset-0 flex items-center justify-center">
                      <svg className="w-10 h-10 text-dark-text/70" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M4 16l4 5 8-9m-8 9h18m-8-9v18m0 0l-4-5m4 5l4-5" /></svg>
                    </div>
                  </div>
                )}
                <div className="absolute top-2 left-2 flex gap-1">
                  <span className="badge badge-xs bg-dark-bg/80 text-dark-text border-dark-border">{mod.category}</span>
                  {mod.is_official && <span className="badge badge-xs bg-dark-accent/80 text-dark-bg">Official</span>}
                </div>
              </div>
              <h3 className="font-medium text-dark-text mb-1 truncate">{mod.name}</h3>
              <p className="text-sm text-dark-muted mb-2 line-clamp-2">{mod.description}</p>
              <div className="flex items-center justify-between">
                <span className="text-sm text-dark-muted truncate">{mod.author}</span>
                <button
                  onClick={() => handleInstallMod(mod)}
                  className="btn-primary text-sm px-3 py-1 flex-shrink-0"
                  disabled={installedMods.some(m => m.name === mod.name)}
                >
                  {installedMods.some(m => m.name === mod.name) ? 'Installed' : 'Install'}
                </button>
              </div>
            </div>
            );
          })}
        </div>
      )}
    </div>
  );

  const renderInstalled = () => (
    <div className="space-y-4">
      {loading ? (
        <div className="space-y-3">
          {[...Array(5)].map((_, i) => (
            <div key={i} className="card p-4 animate-pulse">
              <div className="flex items-center gap-4">
                <div className="h-12 w-12 bg-dark-bg rounded" />
                <div className="flex-1">
                  <div className="h-4 bg-dark-bg rounded w-1/4 mb-2" />
                  <div className="h-3 bg-dark-bg rounded w-1/2" />
                </div>
              </div>
            </div>
          ))}
        </div>
      ) : installedMods.length === 0 ? (
        <div className="card p-12 text-center">
          <svg className="mx-auto w-16 h-16 text-dark-muted mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M4 16l4 5 8-9m-8 9h18m-8-9v18m0 0l-4-5m4 5l4-5" /></svg>
          <h3 className="font-display text-xl text-dark-text mb-2">No mods installed</h3>
          <p className="text-dark-muted mb-6">Install mods from the Discover tab to see them here.</p>
        </div>
      ) : (
        <div className="space-y-3">
          {installedMods.map(mod => (
            <div key={mod.id} className="card p-4 flex items-center justify-between gap-4">
              <div className="flex items-center gap-4 flex-1 min-w-0">
                <div className="w-12 h-12 bg-dark-bg rounded-lg flex items-center justify-center flex-shrink-0">
                  <svg className="w-6 h-6 text-dark-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16l4 5 8-9m-8 9h18m-8-9v18m0 0l-4-5m4 5l4-5" /></svg>
                </div>
                <div className="min-w-0">
                  <h3 className="font-medium text-dark-text truncate">{mod.name}</h3>
                  <p className="text-sm text-dark-muted">v{mod.version} • {mod.installed_files.length} files</p>
                </div>
              </div>
              <div className="flex items-center gap-3 flex-shrink-0">
                <label className="relative inline-flex items-center cursor-pointer">
                  <input
                    type="checkbox"
                    checked={mod.enabled}
                    onChange={() => handleToggleMod(mod)}
                    className="sr-only peer"
                  />
                  <div className="w-11 h-6 bg-dark-border peer-focus:outline-none peer-focus:ring-2 peer-focus:ring-dark-accent rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-dark-accent"></div>
                </label>
                <button
                  onClick={() => handleUninstallMod(mod.id)}
                  className="btn-ghost text-sm text-dark-error hover:text-dark-error"
                >
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" /></svg>
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );

  const renderProfiles = () => (
    <div className="space-y-4">
      <div className="flex justify-between items-center">
        <h3 className="font-display text-lg text-dark-text">Mod Profiles</h3>
        <button onClick={handleCreateProfile} className="btn-primary">
          <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" /></svg>
          New Profile
        </button>
      </div>

      {loading ? (
        <div className="space-y-3">
          {[...Array(3)].map((_, i) => (
            <div key={i} className="card p-4 animate-pulse">
              <div className="h-4 bg-dark-bg rounded w-1/4 mb-2" />
              <div className="h-3 bg-dark-bg rounded w-1/2" />
            </div>
          ))}
        </div>
      ) : profiles.length === 0 ? (
        <div className="card p-12 text-center">
          <svg className="mx-auto w-16 h-16 text-dark-muted mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" /></svg>
          <h3 className="font-display text-xl text-dark-text mb-2">No profiles created</h3>
          <p className="text-dark-muted mb-6">Create a profile to manage mod configurations.</p>
          <button onClick={handleCreateProfile} className="btn-primary">
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" /></svg>
            Create Profile
          </button>
        </div>
      ) : (
        <div className="space-y-3">
          {profiles.map(profile => (
            <div key={profile.id} className="card p-4 flex items-center justify-between gap-4">
              <div className="flex items-center gap-4 flex-1 min-w-0">
                <div className="w-12 h-12 bg-dark-bg rounded-lg flex items-center justify-center flex-shrink-0">
                  <svg className="w-6 h-6 text-dark-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" /></svg>
                </div>
                <div className="min-w-0">
                  <h3 className="font-medium text-dark-text truncate">{profile.name}</h3>
                  <p className="text-sm text-dark-muted">{profile.is_default ? 'Default' : 'Custom'} profile</p>
                </div>
              </div>
              <div className="flex items-center gap-3 flex-shrink-0">
                {!profile.is_default && (
                  <button
                    onClick={() => handleSwitchProfile(profile.id)}
                    className="btn-primary text-sm"
                  >
                    Switch
                  </button>
                )}
                {profile.is_default && <span className="badge badge-accent text-sm">Active</span>}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );

  const renderDownloads = () => (
    <div className="space-y-4">
      <h3 className="font-display text-lg text-dark-text">Download History</h3>

      {loading ? (
        <div className="space-y-3">
          {[...Array(5)].map((_, i) => (
            <div key={i} className="card p-4 animate-pulse">
              <div className="flex items-center gap-4">
                <div className="h-12 w-12 bg-dark-bg rounded" />
                <div className="flex-1">
                  <div className="h-4 bg-dark-bg rounded w-1/4 mb-2" />
                  <div className="h-3 bg-dark-bg rounded w-1/2" />
                </div>
              </div>
            </div>
          ))}
        </div>
      ) : downloads.length === 0 ? (
        <div className="card p-12 text-center">
          <svg className="mx-auto w-16 h-16 text-dark-muted mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" /></svg>
          <h3 className="font-display text-xl text-dark-text mb-2">No downloads yet</h3>
          <p className="text-dark-muted">Mod downloads will appear here.</p>
        </div>
      ) : (
        <div className="space-y-3">
          {downloads.map(download => (
            <div key={download.id} className="card p-4 flex items-center justify-between gap-4">
              <div className="flex items-center gap-4 flex-1 min-w-0">
                <div className="w-12 h-12 bg-dark-bg rounded-lg flex items-center justify-center flex-shrink-0">
                  <svg className="w-6 h-6 text-dark-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" /></svg>
                </div>
                <div className="min-w-0">
                  <h3 className="font-medium text-dark-text truncate">{download.mod_catalog_id}</h3>
                  <p className="text-sm text-dark-muted">{download.status} • {download.progress_percent}%</p>
                </div>
              </div>
              <span className={`badge ${download.status === 'completed' ? 'badge-success' : download.status === 'failed' ? 'badge-error' : 'badge-outline'}`}>
                {download.status}
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );

  const renderBackups = () => (
    <div className="space-y-4">
      <h3 className="font-display text-lg text-dark-text">File Backups</h3>
      <p className="text-dark-muted">Select a mod from the Installed tab to view its backups.</p>

      {loading ? (
        <div className="space-y-3">
          {[...Array(3)].map((_, i) => (
            <div key={i} className="card p-4 animate-pulse">
              <div className="h-4 bg-dark-bg rounded w-1/4 mb-2" />
              <div className="h-3 bg-dark-bg rounded w-1/2" />
            </div>
          ))}
        </div>
      ) : backups.length === 0 ? (
        <div className="card p-12 text-center">
          <svg className="mx-auto w-16 h-16 text-dark-muted mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M10 19l-7-7m0 0l7-7m-7 7h18" /></svg>
          <h3 className="font-display text-xl text-dark-text mb-2">No backups</h3>
          <p className="text-dark-muted">Backups are created when enabling mods that overwrite game files.</p>
        </div>
      ) : (
        <div className="space-y-3">
          {backups.map(backup => (
            <div key={backup.id} className="card p-4 flex items-center justify-between gap-4">
              <div className="flex items-center gap-4 flex-1 min-w-0">
                <div className="w-12 h-12 bg-dark-bg rounded-lg flex items-center justify-center flex-shrink-0">
                  <svg className="w-6 h-6 text-dark-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 19l-7-7m0 0l7-7m-7 7h18" /></svg>
                </div>
                <div className="min-w-0">
                  <h3 className="font-medium text-dark-text truncate">{backup.original_path}</h3>
                  <p className="text-sm text-dark-muted">{backup.file_size_bytes ? `${(backup.file_size_bytes / 1024).toFixed(1)} KB` : 'Unknown size'}</p>
                </div>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );

  const renderConflicts = () => (
    <div className="space-y-4">
      <h3 className="font-display text-lg text-dark-text">Mod Conflicts</h3>

      {loading ? (
        <div className="space-y-3">
          {[...Array(3)].map((_, i) => (
            <div key={i} className="card p-4 animate-pulse">
              <div className="h-4 bg-dark-bg rounded w-1/4 mb-2" />
              <div className="h-3 bg-dark-bg rounded w-1/2" />
            </div>
          ))}
        </div>
      ) : conflicts.length === 0 ? (
        <div className="card p-12 text-center">
          <svg className="mx-auto w-16 h-16 text-dark-muted mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" /></svg>
          <h3 className="font-display text-xl text-dark-text mb-2">No conflicts detected</h3>
          <p className="text-dark-muted">Conflicts between mods will appear here.</p>
        </div>
      ) : (
        <div className="space-y-3">
          {conflicts.map(conflict => (
            <div key={conflict.id} className="card p-4 border-l-4 border-dark-error">
              <div className="flex items-start justify-between gap-4">
                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-2 mb-1">
                    <h3 className="font-medium text-dark-text">Conflict: {conflict.conflict_type}</h3>
                    <span className={`badge ${conflict.severity === 'error' ? 'badge-error' : 'badge-warning'}`}>
                      {conflict.severity}
                    </span>
                  </div>
                  <p className="text-sm text-dark-muted">{conflict.description}</p>
                  <p className="text-xs text-dark-muted mt-1">Mod: {conflict.mod_record_id} vs {conflict.conflicting_mod_record_id}</p>
                </div>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );

  const renderCheats = () => (
    <div className="space-y-6">
      <div className="card p-6">
        <h3 className="font-display text-xl text-dark-text mb-4">Cheats & Gameplay Modifications</h3>
        <p className="text-dark-muted mb-6">
          This section provides access to gameplay modifications, trainers, and cheat features
          for supported single-player GTA titles. All modifications are applied locally and do not
          affect GTA Online or multiplayer modes.
        </p>
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {[
            { title: 'Infinite Money', desc: 'Unlimited in-game currency', supported: ['gta3', 'gtavc', 'gtasa', 'gta4', 'gta5'] },
            { title: 'God Mode', desc: 'Invincibility / infinite health', supported: ['gta3', 'gtavc', 'gtasa', 'gta4', 'gta5'] },
            { title: 'Unlimited Ammo', desc: 'Never run out of ammunition', supported: ['gta3', 'gtavc', 'gtasa', 'gta4', 'gta5'] },
            { title: 'Vehicle Spawning', desc: 'Spawn any vehicle instantly', supported: ['gta3', 'gtavc', 'gtasa', 'gta4', 'gta5'] },
            { title: 'Wanted Level Control', desc: 'Set/clear wanted level', supported: ['gta3', 'gtavc', 'gtasa', 'gta4', 'gta5'] },
            { title: 'Weapon Unlocks', desc: 'Unlock all weapons', supported: ['gta3', 'gtavc', 'gtasa', 'gta4', 'gta5'] },
            { title: 'Player Stat Editor', desc: 'Modify player stats/skills', supported: ['gtasa', 'gta5'] },
            { title: 'Save Game Editor', desc: 'Edit save game files', supported: ['gta3', 'gtavc', 'gtasa', 'gta4', 'gta5'] },
            { title: 'In-Game Trainer Menu', desc: 'Real-time cheat menu', supported: ['gta5'] },
          ].map(cheat => (
            <div key={cheat.title} className="card p-4 bg-dark-bg/50">
              <h4 className="font-medium text-dark-text mb-1">{cheat.title}</h4>
              <p className="text-sm text-dark-muted mb-3">{cheat.desc}</p>
              <div className="flex flex-wrap gap-1">
                {cheat.supported.map(game => (
                  <span key={game} className="badge badge-outline badge-xs text-xs">{game.toUpperCase()}</span>
                ))}
              </div>
            </div>
          ))}
        </div>
      </div>

      <div className="card p-6 border-dark-warning">
        <h4 className="font-medium text-dark-text mb-2 flex items-center gap-2">
          <svg className="w-5 h-5 text-dark-warning" fill="currentColor" viewBox="0 0 20 20"><path fillRule="evenodd" d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z" clipRule="evenodd" /></svg>
          Important Notice
        </h4>
        <ul className="space-y-1 text-sm text-dark-muted list-disc list-inside">
          <li>Cheats only work in single-player/offline modes</li>
          <li>Do not use cheats in GTA Online - risk of ban</li>
          <li>Back up your save games before using cheats</li>
          <li>Some cheats require script hook libraries (ScriptHookV, CLEO, etc.)</li>
          <li>Disable cheats before launching multiplayer</li>
        </ul>
      </div>
    </div>
  );

  const renderTab = () => {
    switch (activeTab) {
      case 'discover': return renderDiscover();
      case 'installed': return renderInstalled();
      case 'profiles': return renderProfiles();
      case 'downloads': return renderDownloads();
      case 'backups': return renderBackups();
      case 'conflicts': return renderConflicts();
      case 'cheats': return renderCheats();
    }
  };

  return (
    <div className="space-y-6 animate-in">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h1 className="font-display text-3xl md:text-4xl text-dark-text tracking-wide">
            Mod Hub
          </h1>
          <p className="text-dark-muted mt-1">
            Discover, install, and manage game modifications
          </p>
        </div>
        <div className="flex items-center gap-3">
          <select
            value={gameId}
            onChange={(e) => setGameId(e.target.value)}
            className="input w-full sm:w-48"
          >
            <option value="gta3">GTA III</option>
            <option value="gtavc">GTA Vice City</option>
            <option value="gtasa">GTA San Andreas</option>
            <option value="gta4">GTA IV</option>
            <option value="gta5">GTA V</option>
          </select>
        </div>
      </div>

      <div className="card p-1">
        <div className="flex overflow-x-auto" role="tablist">
          {tabs.map(tab => (
            <button
              key={tab.id}
              role="tab"
              aria-selected={activeTab === tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`flex items-center gap-2 px-4 py-3 text-sm font-medium transition-colors whitespace-nowrap ${
                activeTab === tab.id
                  ? 'text-dark-accent border-b-2 border-dark-accent bg-dark-bg/50'
                  : 'text-dark-muted hover:text-dark-text'
              }`}
            >
              {tab.icon}
              {tab.label}
            </button>
          ))}
        </div>
      </div>

      {error && (
        <div className="card p-4 border-dark-error bg-dark-error/10 flex items-center justify-between">
          <span className="text-dark-error">{error}</span>
          <button onClick={() => setError(null)} className="btn-ghost text-sm">Dismiss</button>
        </div>
      )}

      <div className="card p-6">
        {renderTab()}
      </div>
    </div>
  );
}