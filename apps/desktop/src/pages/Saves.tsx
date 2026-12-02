import { useState, useEffect, useCallback } from 'react';
import type { DiscoveredSave, SaveBackup } from '../types';
import { discoverSaves, createSaveBackup, listSaveBackups, restoreSaveBackup } from '../api/tauri';
import { getArtwork } from '../artwork';
import { GameArtworkImage } from '../components/GameArtworkImage';

export function Saves({ dbPath }: { dbPath: string }) {
  const [discovered, setDiscovered] = useState<DiscoveredSave[]>([]);
  const [backups, setBackups] = useState<SaveBackup[]>([]);
  const [selectedGame, setSelectedGame] = useState<string>('gtasa');
  const [loading, setLoading] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [saves, backs] = await Promise.all([
        discoverSaves(),
        listSaveBackups(dbPath, selectedGame),
      ]);
      setDiscovered(saves);
      setBackups(backs);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load saves');
    } finally {
      setLoading(false);
    }
  }, [dbPath, selectedGame]);

  useEffect(() => {
    load();
  }, [load]);

  const handleBackup = async (save: DiscoveredSave) => {
    setError(null);
    setMessage(null);
    try {
      await createSaveBackup(dbPath, save.gameId, save.path);
      setMessage('Backup created successfully.');
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Backup failed');
    }
  };

  const handleRestore = async (backup: SaveBackup, targetDir: string) => {
    if (!confirm('Restore this backup? This will overwrite current save files in the target directory.')) return;
    setError(null);
    setMessage(null);
    try {
      await restoreSaveBackup(dbPath, backup.id, targetDir);
      setMessage('Save restored successfully.');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Restore failed');
    }
  };

  const formatBytes = (bytes: number) => {
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${bytes} B`;
  };

  return (
    <div className="space-y-6 animate-in">
      <div className="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-4">
        <div>
          <h1 className="font-display text-3xl md:text-4xl text-dark-text tracking-wide">Saves</h1>
          <p className="text-dark-muted mt-1">Discover, back up, and restore game saves</p>
        </div>
        <div className="flex items-center gap-3">
          <select
            value={selectedGame}
            onChange={(e) => setSelectedGame(e.target.value)}
            className="input w-full sm:w-48"
          >
            <option value="gta3">GTA III</option>
            <option value="gtavc">GTA Vice City</option>
            <option value="gtasa">GTA San Andreas</option>
            <option value="gta4">GTA IV</option>
            <option value="gta5">GTA V</option>
          </select>
          <button className="btn-secondary" onClick={load} disabled={loading}>
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.11-3.37C20.9 7.7 21 9 21 12a9 9 0 11-18 0c0-3 1-4.3 1.5-6.37M4 4l3 3m13-3l-3 3" />
            </svg>
            Rescan
          </button>
        </div>
      </div>

      {(message || error) && (
        <div className="card p-4 flex items-center justify-between animate-in">
          <span className={error ? 'text-red-400' : 'text-green-400'}>{error || message}</span>
          <button onClick={() => { setMessage(null); setError(null); }} className="btn-ghost text-sm">Dismiss</button>
        </div>
      )}

      {/* Discovered saves */}
      <div className="card">
        <div className="p-6 border-b border-dark-border">
          <h2 className="font-display text-lg text-dark-text">Discovered Saves</h2>
        </div>
        <div className="p-6">
          {loading ? (
            <div className="space-y-3">
              {[...Array(3)].map((_, i) => <div key={i} className="h-16 bg-dark-bg rounded animate-pulse" />)}
            </div>
          ) : discovered.filter((s) => s.gameId === selectedGame).length === 0 ? (
            <div className="text-center py-8">
              <svg className="mx-auto w-12 h-12 text-dark-muted mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M8 7h12m0 0l-4-4m4 4l-4 4m0 6H4m0 0l4 4m-4-4l4-4" />
              </svg>
              <p className="text-dark-muted">No saves found for {getArtwork(selectedGame).title}.</p>
              <p className="text-sm text-dark-muted mt-2">Save files are searched in standard Wine/Proton and native locations.</p>
            </div>
          ) : (
            <div className="space-y-3">
              {discovered.filter((s) => s.gameId === selectedGame).map((save) => (
                <div key={save.path} className="flex items-center justify-between gap-4 p-4 bg-dark-bg rounded-lg border border-dark-border">
                  <div className="flex items-center gap-3 flex-1 min-w-0">
                    <div className="w-10 h-14 flex-shrink-0 rounded overflow-hidden">
                      <GameArtworkImage gameId={save.gameId} variant="cover" className="w-full h-full" />
                    </div>
                    <div className="min-w-0">
                      <p className="font-mono text-xs text-dark-text truncate">{save.path}</p>
                      <p className="text-sm text-dark-muted">{save.fileCount} files • {formatBytes(save.bytes)}</p>
                    </div>
                  </div>
                  <button className="btn-primary text-sm flex-shrink-0" onClick={() => handleBackup(save)}>
                    Back Up
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Backups */}
      <div className="card">
        <div className="p-6 border-b border-dark-border">
          <h2 className="font-display text-lg text-dark-text">Backup History</h2>
        </div>
        <div className="p-6">
          {backups.length === 0 ? (
            <p className="text-center text-dark-muted py-8">No backups yet for {getArtwork(selectedGame).title}.</p>
          ) : (
            <div className="space-y-3">
              {backups.map((backup) => {
                const target = discovered.find((s) => s.gameId === backup.gameId)?.path ?? '';
                return (
                  <div key={backup.id} className="flex items-center justify-between gap-4 p-4 bg-dark-bg rounded-lg border border-dark-border">
                    <div className="min-w-0">
                      <p className="font-medium text-dark-text">{backup.label}</p>
                      <p className="text-sm text-dark-muted">{backup.fileCount} files • {formatBytes(backup.bytes)}</p>
                    </div>
                    <button
                      className="btn-secondary text-sm flex-shrink-0"
                      onClick={() => handleRestore(backup, target)}
                      disabled={!target}
                      title={target ? 'Restore to discovered location' : 'No target save location found'}
                    >
                      Restore
                    </button>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </div>

      <p className="text-xs text-dark-muted">
        Saves are never overwritten without confirmation. Backups are stored in your application data directory.
      </p>
    </div>
  );
}