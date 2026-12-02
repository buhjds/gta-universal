import { useState, useEffect, useCallback } from 'react';
import type { Installation } from '../types';
import { listInstallations, updateInstallation } from '../api/tauri';
import { GameArtworkImage } from '../components/GameArtworkImage';
import { getArtwork } from '../artwork';

interface CompatibilityProps {
  dbPath: string;
}

export function Compatibility({ dbPath }: CompatibilityProps) {
  const [installations, setInstallations] = useState<Installation[]>([]);
  const [loading, setLoading] = useState(true);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [editingId, setEditingId] = useState<number | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      setInstallations(await listInstallations(dbPath));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load games');
    } finally {
      setLoading(false);
    }
  }, [dbPath]);

  useEffect(() => {
    load();
  }, [load]);

  const save = async (inst: Installation, patch: { launch_method?: string; prefix_path?: string; runtime_path?: string; compatibility_rating?: string }) => {
    setError(null);
    setMessage(null);
    try {
      await updateInstallation(dbPath, inst.id, patch);
      setMessage(`Compatibility updated for ${getArtwork(inst.game_id).title}.`);
      setEditingId(null);
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Update failed');
    }
  };

  return (
    <div className="space-y-6 animate-in">
      <div className="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-4">
        <div>
          <h1 className="font-display text-3xl md:text-4xl text-dark-text tracking-wide">Compatibility</h1>
          <p className="text-dark-muted mt-1">Configure Wine/Proton runners per game</p>
        </div>
        <button className="btn-secondary" onClick={load} disabled={loading}>
          <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.11-3.37C20.9 7.7 21 9 21 12a9 9 0 11-18 0c0-3 1-4.3 1.5-6.37M4 4l3 3m13-3l-3 3" />
          </svg>
          Refresh
        </button>
      </div>

      {(message || error) && (
        <div className="card p-4 flex items-center justify-between animate-in">
          <span className={error ? 'text-red-400' : 'text-green-400'}>{error || message}</span>
          <button onClick={() => { setMessage(null); setError(null); }} className="btn-ghost text-sm">Dismiss</button>
        </div>
      )}

      {loading ? (
        <div className="space-y-3">
          {[...Array(3)].map((_, i) => <div key={i} className="h-24 bg-dark-card rounded animate-pulse" />)}
        </div>
      ) : installations.length === 0 ? (
        <div className="card p-12 text-center">
          <div className="mx-auto w-20 h-20 rounded-2xl bg-dark-accent/10 flex items-center justify-center mb-6">
            <svg className="w-10 h-10 text-dark-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
            </svg>
          </div>
          <h3 className="font-display text-xl text-dark-text mb-2">No games to configure</h3>
          <p className="text-dark-muted">Add games to your library first, then configure their compatibility here.</p>
        </div>
      ) : (
        <div className="space-y-3">
          {installations.map((inst) => {
            const art = getArtwork(inst.game_id);
            const isEditing = editingId === inst.id;
            return (
              <div key={inst.id} className="card p-4">
                <div className="flex items-center gap-4">
                  <div className="w-12 h-16 flex-shrink-0 rounded overflow-hidden">
                    <GameArtworkImage gameId={inst.game_id} variant="cover" className="w-full h-full" />
                  </div>
                  <div className="flex-1 min-w-0">
                    <h3 className="font-medium text-dark-text truncate">{art.title}</h3>
                    <div className="flex items-center gap-2 mt-1 flex-wrap">
                      <span className="badge badge-outline badge-xs">{inst.launch_method}</span>
                      <span className={`badge badge-xs ${
                        inst.compatibility_rating === 'gold' ? 'bg-yellow-500/20 text-yellow-400' :
                        inst.compatibility_rating === 'silver' ? 'bg-gray-500/20 text-gray-400' :
                        inst.compatibility_rating === 'bronze' ? 'bg-amber-500/20 text-amber-400' :
                        'bg-dark-border text-dark-muted'
                      }`}>{inst.compatibility_rating}</span>
                      {inst.prefix_path && <span className="text-xs text-dark-muted font-mono truncate">prefix: {inst.prefix_path}</span>}
                    </div>
                  </div>
                  <button
                    className="btn-secondary text-sm flex-shrink-0"
                    onClick={() => setEditingId(isEditing ? null : inst.id)}
                  >
                    {isEditing ? 'Cancel' : 'Configure'}
                  </button>
                </div>

                {isEditing && (
                  <CompatibilityForm
                    installation={inst}
                    onSave={(patch) => save(inst, patch)}
                  />
                )}
              </div>
            );
          })}
        </div>
      )}

      <p className="text-xs text-dark-muted">
        Wine/Proton settings are stored per game. Native launch is used when no runner is configured.
      </p>
    </div>
  );
}

function CompatibilityForm({
  installation,
  onSave,
}: {
  installation: Installation;
  onSave: (patch: { launch_method?: string; prefix_path?: string; runtime_path?: string; compatibility_rating?: string }) => void;
}) {
  const [launchMethod, setLaunchMethod] = useState(installation.launch_method);
  const [prefix, setPrefix] = useState(installation.prefix_path ?? '');
  const [runtime, setRuntime] = useState(installation.runtime_path ?? '');
  const [rating, setRating] = useState(installation.compatibility_rating);

  return (
    <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 mt-4 pt-4 border-t border-dark-border">
      <div>
        <label className="text-xs text-dark-muted">Runner</label>
        <select className="input mt-1 text-sm" value={launchMethod} onChange={(e) => setLaunchMethod(e.target.value)}>
          <option value="native">Native</option>
          <option value="wine">Wine</option>
          <option value="proton">Proton</option>
        </select>
      </div>
      <div>
        <label className="text-xs text-dark-muted">Compatibility Rating</label>
        <select className="input mt-1 text-sm" value={rating} onChange={(e) => setRating(e.target.value)}>
          <option value="not_tested">Not Tested</option>
          <option value="gold">Gold</option>
          <option value="silver">Silver</option>
          <option value="bronze">Bronze</option>
          <option value="broken">Broken</option>
        </select>
      </div>
      <div>
        <label className="text-xs text-dark-muted">Wine/Proton Prefix</label>
        <input className="input mt-1 text-sm" value={prefix} onChange={(e) => setPrefix(e.target.value)} placeholder="~/.wine" />
      </div>
      <div>
        <label className="text-xs text-dark-muted">Runtime Path (DXVK/VKD3D)</label>
        <input className="input mt-1 text-sm" value={runtime} onChange={(e) => setRuntime(e.target.value)} placeholder="Path to runner" />
      </div>
      <div className="sm:col-span-2">
        <button
          className="btn-primary text-sm w-full"
          onClick={() => onSave({ launch_method: launchMethod, prefix_path: prefix, runtime_path: runtime, compatibility_rating: rating })}
        >
          Save Configuration
        </button>
      </div>
    </div>
  );
}