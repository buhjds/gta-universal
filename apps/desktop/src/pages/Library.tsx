import { useState, useEffect, useCallback, useMemo } from 'react';
import type { Installation, CatalogGame, UpdateInstallationRequest } from '../types';
import {
  listInstallations,
  listCatalogGames,
  launchGame,
  updateInstallation,
  deleteInstallation,
  pickFolder,
  pickExecutable,
  addGameInstallation,
} from '../api/tauri';
import { GameArtworkImage } from '../components/GameArtworkImage';
import { getArtwork } from '../artwork';

interface LibraryProps {
  dbPath: string;
  onRefresh?: () => Promise<void>;
  initialQuery?: string;
}

type ViewMode = 'grid' | 'list';

export function Library({ dbPath, onRefresh, initialQuery }: LibraryProps) {
  const [installations, setInstallations] = useState<Installation[]>([]);
  const [catalog, setCatalog] = useState<CatalogGame[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [search, setSearch] = useState(initialQuery ?? '');
  const [viewMode, setViewMode] = useState<ViewMode>('grid');
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [editing, setEditing] = useState(false);

  useEffect(() => {
    if (initialQuery !== undefined) setSearch(initialQuery);
  }, [initialQuery]);
  const [launching, setLaunching] = useState(false);

  const load = useCallback(async () => {
    if (!dbPath) return;
    setLoading(true);
    setError(null);
    try {
      const [insts, games] = await Promise.all([
        listInstallations(dbPath),
        listCatalogGames(dbPath),
      ]);
      setInstallations(insts);
      setCatalog(games);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load library');
    } finally {
      setLoading(false);
    }
  }, [dbPath]);

  useEffect(() => {
    load();
  }, [load]);

  const catalogMap = useMemo(() => {
    const m = new Map<string, CatalogGame>();
    catalog.forEach((g) => m.set(g.id, g));
    return m;
  }, [catalog]);

  const filtered = useMemo(() => {
    const q = search.toLowerCase();
    return installations.filter((inst) => {
      const title = catalogMap.get(inst.game_id)?.title ?? inst.game_id;
      return title.toLowerCase().includes(q) || inst.game_id.toLowerCase().includes(q);
    });
  }, [installations, search, catalogMap]);

  const selected = installations.find((i) => i.id === selectedId) ?? null;
  const selectedTitle = selected
    ? catalogMap.get(selected.game_id)?.title ?? selected.game_id
    : '';

  const handleLaunch = async (inst: Installation) => {
    setLaunching(true);
    setError(null);
    try {
      const msg = await launchGame(dbPath, inst.id);
      setError(null);
      // Show launch message as a transient banner via error slot reuse
      setLaunchMessage(msg);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to launch game');
    } finally {
      setLaunching(false);
    }
  };

  const [launchMessage, setLaunchMessage] = useState<string | null>(null);

  const handleDelete = async (inst: Installation) => {
    if (!confirm(`Remove "${selectedTitle || inst.game_id}" from your library? This does not delete game files.`)) {
      return;
    }
    try {
      await deleteInstallation(dbPath, inst.id);
      setSelectedId(null);
      await load();
      await onRefresh?.();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to remove game');
    }
  };

  const handleAddGame = async () => {
    setError(null);
    try {
      const folderPath = await pickFolder('Select GTA Game Folder');
      if (!folderPath) return;
      await addGameInstallation(dbPath, { install_path: folderPath });
      await load();
      await onRefresh?.();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to add game');
    }
  };

  const handlePickExecutable = async () => {
    const exe = await pickExecutable();
    if (exe && selected) {
      await saveEdits({ executable_path: exe });
    }
  };

  const saveEdits = async (patch: UpdateInstallationRequest) => {
    if (!selected) return;
    try {
      await updateInstallation(dbPath, selected.id, patch);
      await load();
      await onRefresh?.();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to save changes');
    }
  };

  return (
    <div className="space-y-6 animate-in">
      <div className="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-4">
        <div>
          <h1 className="font-display text-3xl md:text-4xl text-dark-text tracking-wide">Library</h1>
          <p className="text-dark-muted mt-1">{installations.length} game(s) in your library</p>
        </div>
        <div className="flex items-center gap-3 flex-wrap">
          <div className="relative">
            <svg className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-dark-muted" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
            <input
              type="text"
              placeholder="Search games..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              className="input pl-9 w-full sm:w-64"
            />
          </div>
          <div className="flex items-center bg-dark-card border border-dark-border rounded-lg overflow-hidden">
            <button
              onClick={() => setViewMode('grid')}
              className={`p-2 ${viewMode === 'grid' ? 'bg-dark-accent/20 text-dark-accent' : 'text-dark-muted hover:text-dark-text'}`}
              title="Grid view"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2V6zM14 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2v-2zM14 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z" />
              </svg>
            </button>
            <button
              onClick={() => setViewMode('list')}
              className={`p-2 ${viewMode === 'list' ? 'bg-dark-accent/20 text-dark-accent' : 'text-dark-muted hover:text-dark-text'}`}
              title="List view"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6h16M4 12h16M4 18h16" />
              </svg>
            </button>
          </div>
          <button className="btn-primary" onClick={handleAddGame}>
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
            </svg>
            Add Game
          </button>
        </div>
      </div>

      {(error || launchMessage) && (
        <div className="card p-4 flex items-center justify-between animate-in">
          <span className={error ? 'text-red-400' : 'text-green-400'}>{error || launchMessage}</span>
          <button onClick={() => { setError(null); setLaunchMessage(null); }} className="btn-ghost text-sm">Dismiss</button>
        </div>
      )}

      {loading ? (
        <div className="grid grid-cols-3 sm:grid-cols-4 md:grid-cols-6 lg:grid-cols-8 xl:grid-cols-9 2xl:grid-cols-10 gap-3">
          {[...Array(5)].map((_, i) => (
            <div key={i} className="card animate-pulse">
              <div className="aspect-[3/4] bg-dark-bg" />
            </div>
          ))}
        </div>
      ) : filtered.length === 0 ? (
        <div className="card p-12 text-center">
          <div className="mx-auto w-20 h-20 rounded-2xl bg-dark-accent/10 flex items-center justify-center mb-6">
            <svg className="w-10 h-10 text-dark-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M12 6v6m0 0v6m0-6h6m-6 0H6" />
            </svg>
          </div>
          <h3 className="font-display text-xl text-dark-text mb-2">
            {search ? 'No matching games' : 'Your library is empty'}
          </h3>
          <p className="text-dark-muted mb-6 max-w-md mx-auto">
            {search ? 'Try a different search term.' : 'Add a game manually or scan your system to detect GTA installations.'}
          </p>
          {!search && (
            <button className="btn-primary" onClick={handleAddGame}>
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
              </svg>
              Add Game
            </button>
          )}
        </div>
      ) : (
        <div className="flex gap-6">
          {/* Main content */}
          <div className="flex-1 min-w-0">
            {viewMode === 'grid' ? (
              <div className="grid grid-cols-3 sm:grid-cols-4 md:grid-cols-6 lg:grid-cols-8 xl:grid-cols-9 2xl:grid-cols-10 gap-3">
                {filtered.map((inst) => {
                  const art = getArtwork(inst.game_id);
                  const title = catalogMap.get(inst.game_id)?.title ?? art.title;
                  return (
                    <button
                      key={inst.id}
                      onClick={() => { setSelectedId(inst.id); setEditing(false); }}
                      className={`group relative rounded-lg overflow-hidden bg-dark-bg border transition-all text-left ${
                        selectedId === inst.id ? 'border-dark-accent ring-2 ring-dark-accent/40' : 'border-dark-border hover:border-dark-accent/50'
                      }`}
                    >
                      <div className="aspect-[3/4]">
                        <GameArtworkImage gameId={inst.game_id} variant="cover" className="w-full h-full" />
                      </div>
                      <div className="absolute inset-0 bg-gradient-to-t from-dark-bg via-dark-bg/10 to-transparent" />
                      <div className="absolute bottom-0 left-0 right-0 p-3">
                        <p className="text-sm font-medium text-dark-text truncate">{title}</p>
                        <p className="text-xs text-dark-muted truncate">{inst.launch_method}</p>
                      </div>
                    </button>
                  );
                })}
              </div>
            ) : (
              <div className="space-y-2">
                {filtered.map((inst) => {
                  const art = getArtwork(inst.game_id);
                  const title = catalogMap.get(inst.game_id)?.title ?? art.title;
                  return (
                    <button
                      key={inst.id}
                      onClick={() => { setSelectedId(inst.id); setEditing(false); }}
                      className={`w-full flex items-center gap-4 p-3 rounded-lg border transition-all text-left ${
                        selectedId === inst.id ? 'border-dark-accent bg-dark-accent/10' : 'border-dark-border bg-dark-card hover:border-dark-accent/40'
                      }`}
                    >
                      <div className="w-12 h-16 flex-shrink-0 rounded overflow-hidden">
                        <GameArtworkImage gameId={inst.game_id} variant="cover" className="w-full h-full" />
                      </div>
                      <div className="flex-1 min-w-0">
                        <p className="font-medium text-dark-text truncate">{title}</p>
                        <p className="text-xs text-dark-muted truncate">{inst.install_path ?? 'No path'}</p>
                      </div>
                      <span className="badge badge-outline badge-xs flex-shrink-0">{inst.launch_method}</span>
                    </button>
                  );
                })}
              </div>
            )}
          </div>

          {/* Detail panel */}
          {selected && (
            <div className="w-80 flex-shrink-0 hidden lg:block">
              <div className="card sticky top-6 overflow-hidden">
                <div className="aspect-[16/9] relative">
                  <GameArtworkImage gameId={selected.game_id} variant="header" className="w-full h-full" />
                  <button
                    onClick={() => setSelectedId(null)}
                    className="absolute top-2 right-2 p-1.5 bg-dark-bg/80 rounded-full text-dark-muted hover:text-dark-text"
                  >
                    <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                    </svg>
                  </button>
                </div>
                <div className="p-4 space-y-3">
                  <h3 className="font-display text-xl text-dark-text">{selectedTitle}</h3>
                  <button
                    className="btn-primary w-full"
                    onClick={() => handleLaunch(selected)}
                    disabled={launching || !selected.executable_path}
                  >
                    <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 24 24">
                      <path d="M8 5v14l11-7z" />
                    </svg>
                    {launching ? 'Launching...' : 'Play'}
                  </button>
                  {!selected.executable_path && (
                    <p className="text-xs text-dark-warning">Set an executable to enable Play.</p>
                  )}

                  <div className="space-y-2 text-sm">
                    <DetailRow label="Path" value={selected.install_path ?? 'Not set'} mono />
                    <DetailRow label="Executable" value={selected.executable_path ?? 'Not set'} mono />
                    <DetailRow label="Launch Method" value={selected.launch_method} />
                    <DetailRow label="Source" value={selected.source} />
                  </div>

                  <div className="flex gap-2 pt-2">
                    <button
                      className="btn-secondary flex-1 text-sm"
                      onClick={() => setEditing(!editing)}
                    >
                      {editing ? 'Cancel' : 'Edit'}
                    </button>
                    <button
                      className="btn-danger text-sm"
                      onClick={() => handleDelete(selected)}
                    >
                      Remove
                    </button>
                  </div>

                  {editing && (
                    <EditForm
                      installation={selected}
                      onPickExecutable={handlePickExecutable}
                      onSave={saveEdits}
                    />
                  )}
                </div>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function DetailRow({ label, value, mono }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="flex flex-col">
      <span className="text-xs text-dark-muted">{label}</span>
      <span className={`text-dark-text truncate ${mono ? 'font-mono text-xs' : ''}`} title={value}>
        {value}
      </span>
    </div>
  );
}

function EditForm({
  installation,
  onPickExecutable,
  onSave,
}: {
  installation: Installation;
  onPickExecutable: () => void;
  onSave: (patch: UpdateInstallationRequest) => void;
}) {
  const [args, setArgs] = useState(installation.arguments.join(' '));
  const [workingDir, setWorkingDir] = useState(installation.working_directory ?? '');
  const [launchMethod, setLaunchMethod] = useState(installation.launch_method);
  const [prefix, setPrefix] = useState(installation.prefix_path ?? '');
  const [notes, setNotes] = useState(installation.notes);

  return (
    <div className="space-y-3 pt-2 border-t border-dark-border">
      <div>
        <label className="text-xs text-dark-muted">Executable</label>
        <button className="btn-secondary w-full text-sm mt-1" onClick={onPickExecutable}>
          Choose .exe / binary
        </button>
      </div>
      <div>
        <label className="text-xs text-dark-muted">Working Directory</label>
        <input className="input mt-1 text-sm" value={workingDir} onChange={(e) => setWorkingDir(e.target.value)} />
      </div>
      <div>
        <label className="text-xs text-dark-muted">Launch Method</label>
        <select className="input mt-1 text-sm" value={launchMethod} onChange={(e) => setLaunchMethod(e.target.value)}>
          <option value="native">Native</option>
          <option value="wine">Wine</option>
          <option value="proton">Proton</option>
        </select>
      </div>
      <div>
        <label className="text-xs text-dark-muted">Wine/Proton Prefix (optional)</label>
        <input className="input mt-1 text-sm" value={prefix} onChange={(e) => setPrefix(e.target.value)} placeholder="~/.wine" />
      </div>
      <div>
        <label className="text-xs text-dark-muted">Launch Arguments</label>
        <input className="input mt-1 text-sm" value={args} onChange={(e) => setArgs(e.target.value)} placeholder="-windowed -novsync" />
      </div>
      <div>
        <label className="text-xs text-dark-muted">Notes</label>
        <textarea className="input mt-1 text-sm" rows={2} value={notes} onChange={(e) => setNotes(e.target.value)} />
      </div>
      <button
        className="btn-primary w-full text-sm"
        onClick={() =>
          onSave({
            arguments: args.split(/\s+/).filter(Boolean),
            working_directory: workingDir,
            launch_method: launchMethod,
            prefix_path: prefix,
            notes,
          })
        }
      >
        Save Changes
      </button>
    </div>
  );
}