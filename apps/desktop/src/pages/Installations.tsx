import { useState, useEffect, useCallback } from 'react';
import type { Installation } from '../types';
import { listInstallations, launchGame, deleteInstallation, pickFolder, addGameInstallation } from '../api/tauri';
import { GameArtworkImage } from '../components/GameArtworkImage';
import { getArtwork } from '../artwork';

export function Installations({ dbPath }: { dbPath: string }) {
  const [installations, setInstallations] = useState<Installation[]>([]);
  const [loading, setLoading] = useState(true);
  const [showAddDialog, setShowAddDialog] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const loadInstallations = useCallback(async () => {
    try {
      const data = await listInstallations(dbPath);
      setInstallations(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load installations');
    } finally {
      setLoading(false);
    }
  }, [dbPath]);

  useEffect(() => {
    loadInstallations();
  }, [loadInstallations]);

  const handlePlay = async (inst: Installation) => {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const msg = await launchGame(dbPath, inst.id);
      setMessage(msg);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to launch');
    } finally {
      setBusy(false);
    }
  };

  const handleRemove = async (inst: Installation) => {
    if (!confirm(`Remove "${getArtwork(inst.game_id).title}" from your library? Game files are not deleted.`)) return;
    setBusy(true);
    setError(null);
    try {
      await deleteInstallation(dbPath, inst.id);
      setMessage('Game removed from library.');
      await loadInstallations();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to remove');
    } finally {
      setBusy(false);
    }
  };

  const handleAddFolder = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const folder = await pickFolder('Select GTA game folder');
      if (!folder) { setBusy(false); return; }
      await addGameInstallation(dbPath, { install_path: folder });
      setMessage('Game added.');
      setShowAddDialog(false);
      await loadInstallations();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to add game');
    } finally {
      setBusy(false);
    }
  };

  const getStatusColor = (status: string) => {
    switch (status) {
      case 'installed': return 'text-green-400 bg-green-500/10';
      case 'missing': return 'text-red-400 bg-red-500/10';
      case 'updating': return 'text-blue-400 bg-blue-500/10';
      default: return 'text-dark-muted bg-dark-border';
    }
  };

  const getLaunchMethodLabel = (method: string) => {
    const labels: Record<string, string> = {
      native: 'Native',
      steam: 'Steam',
      wine: 'Wine',
      proton: 'Proton',
      lutris: 'Lutris',
      heroic: 'Heroic',
      custom: 'Custom',
    };
    return labels[method] || method;
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="w-10 h-10 border-4 border-dark-accent border-t-transparent rounded-full animate-spin"></div>
      </div>
    );
  }

  return (
    <div className="space-y-6 animate-in">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h1 className="font-display text-3xl md:text-4xl text-dark-text tracking-wide">
            Installations
          </h1>
          <p className="text-dark-muted mt-1">
            {installations.length} game installations
          </p>
        </div>
        <button
          onClick={() => setShowAddDialog(true)}
          className="btn-primary"
        >
          <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
          </svg>
          Add Installation
        </button>
      </div>

      {(message || error) && (
        <div className="card p-4 flex items-center justify-between animate-in">
          <span className={error ? 'text-red-400' : 'text-green-400'}>{error || message}</span>
          <button onClick={() => { setMessage(null); setError(null); }} className="btn-ghost text-sm">Dismiss</button>
        </div>
      )}

      {installations.length === 0 ? (
        <div className="card p-12 text-center">
          <div className="mx-auto w-20 h-20 rounded-2xl bg-dark-accent/10 flex items-center justify-center mb-6">
            <svg className="w-10 h-10 text-dark-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M12 10v6m0 0l-3-3m3 3l3-3m2 8H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
            </svg>
          </div>
          <h3 className="font-display text-xl text-dark-text mb-2">No installations yet</h3>
          <p className="text-dark-muted mb-6 max-w-md mx-auto">
            Add your first game installation to get started. You can manually specify the install path, executable, and launch method.
          </p>
          <button
            onClick={() => setShowAddDialog(true)}
            className="btn-primary"
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
            </svg>
            Add Installation
          </button>
        </div>
      ) : (
        <div className="card overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full">
              <thead>
                <tr className="border-b border-dark-border bg-dark-bg/50">
                  <th className="px-4 py-3 text-left text-xs font-semibold text-dark-muted uppercase tracking-wider">Game</th>
                  <th className="px-4 py-3 text-left text-xs font-semibold text-dark-muted uppercase tracking-wider">Source</th>
                  <th className="px-4 py-3 text-left text-xs font-semibold text-dark-muted uppercase tracking-wider">Launch Method</th>
                  <th className="px-4 py-3 text-left text-xs font-semibold text-dark-muted uppercase tracking-wider">Status</th>
                  <th className="px-4 py-3 text-left text-xs font-semibold text-dark-muted uppercase tracking-wider">Compatibility</th>
                  <th className="px-4 py-3 text-left text-xs font-semibold text-dark-muted uppercase tracking-wider">Path</th>
                  <th className="px-4 py-3 text-right text-xs font-semibold text-dark-muted uppercase tracking-wider">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-dark-border">
                {installations.map((inst) => (
                  <tr key={inst.id} className="hover:bg-dark-hover transition-colors">
                    <td className="px-4 py-4">
                      <div className="flex items-center gap-3">
                        <div className="w-10 h-14 flex-shrink-0 rounded overflow-hidden">
                          <GameArtworkImage gameId={inst.game_id} variant="cover" className="w-full h-full" />
                        </div>
                        <div className="min-w-0">
                          <div className="font-medium text-dark-text truncate">{getArtwork(inst.game_id).title}</div>
                          <div className="text-sm text-dark-muted font-mono truncate max-w-xs">
                            {inst.install_path || 'Not set'}
                          </div>
                        </div>
                      </div>
                    </td>
                    <td className="px-4 py-4">
                      <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium bg-dark-bg border border-dark-border text-dark-text capitalize">
                        {inst.source}
                      </span>
                    </td>
                    <td className="px-4 py-4">
                      <span className="text-sm text-dark-text">{getLaunchMethodLabel(inst.launch_method)}</span>
                    </td>
                    <td className="px-4 py-4">
                      <span className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium ${getStatusColor(inst.status)}`}>
                        {inst.status}
                      </span>
                    </td>
                    <td className="px-4 py-4">
                      <span className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium ${
                        inst.compatibility_rating === 'gold' ? 'text-yellow-400 bg-yellow-500/10' :
                        inst.compatibility_rating === 'silver' ? 'text-gray-400 bg-gray-500/10' :
                        inst.compatibility_rating === 'bronze' ? 'text-amber-400 bg-amber-500/10' :
                        'text-dark-muted bg-dark-border'
                      }`}>
                        {inst.compatibility_rating}
                      </span>
                    </td>
                    <td className="px-4 py-4">
                      <div className="text-sm text-dark-muted font-mono truncate max-w-xs">
                        {inst.executable_path || 'Not configured'}
                      </div>
                    </td>
                    <td className="px-4 py-4 text-right">
                      <div className="flex items-center justify-end gap-2">
                        <button
                          className="btn-primary text-sm px-3 py-1"
                          onClick={() => handlePlay(inst)}
                          disabled={busy || !inst.executable_path}
                          title={inst.executable_path ? 'Play' : 'Set executable in Library to play'}
                        >
                          <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 24 24">
                            <path d="M8 5v14l11-7z" />
                          </svg>
                          Play
                        </button>
                        <button
                          className="btn-ghost p-2 text-red-400 hover:bg-red-500/10"
                          onClick={() => handleRemove(inst)}
                          disabled={busy}
                          title="Remove"
                        >
                          <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                          </svg>
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {showAddDialog && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-sm animate-in">
          <div className="card w-full max-w-2xl mx-4 max-h-[90vh] overflow-y-auto">
            <div className="p-6 border-b border-dark-border flex items-center justify-between">
              <h2 className="font-display text-xl text-dark-text">Add Installation</h2>
              <button
                onClick={() => setShowAddDialog(false)}
                className="btn-ghost p-2"
              >
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            </div>
            <div className="p-6 space-y-4">
              <p className="text-dark-muted text-sm">
                Select the folder where your GTA game is installed. GTA Universal will detect the game automatically.
              </p>
              <div className="flex justify-end gap-3 pt-4 border-t border-dark-border">
                <button
                  onClick={() => setShowAddDialog(false)}
                  className="btn-secondary"
                >
                  Cancel
                </button>
                <button
                  onClick={handleAddFolder}
                  className="btn-primary"
                  disabled={busy}
                >
                  {busy ? 'Adding...' : 'Select Folder'}
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}