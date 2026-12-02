import { useState, useEffect, useCallback } from 'react';
import type {
  LibraryStats,
  DetectedInstall,
  AddGameInstallationRequest,
  Installation,
  CatalogGame,
} from '../types';
import {
  pickFolder,
  scanForGames,
  addGameInstallation,
  seedCatalog,
  listInstallations,
  listCatalogGames,
  launchGame,
} from '../api/tauri';
import { GameArtworkImage } from '../components/GameArtworkImage';
import { getArtwork, getAccentColor } from '../artwork';

interface DashboardProps {
  stats: LibraryStats | null;
  catalogCount: number;
  installationsCount: number;
  dbPath: string;
  onRefresh: () => Promise<void>;
  onNavigate?: (section: 'library' | 'mods' | 'saves') => void;
}

export function Dashboard({ stats, catalogCount, installationsCount, dbPath, onRefresh, onNavigate }: DashboardProps) {
  const [addingGame, setAddingGame] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [scanResults, setScanResults] = useState<DetectedInstall[]>([]);
  const [showScanResults, setShowScanResults] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [installations, setInstallations] = useState<Installation[]>([]);
  const [catalog, setCatalog] = useState<CatalogGame[]>([]);
  const [launching, setLaunching] = useState(false);

  const handleLaunch = async (inst: Installation) => {
    setLaunching(true);
    setError(null);
    setSuccess(null);
    try {
      const msg = await launchGame(dbPath, inst.id);
      setSuccess(msg || 'Game launched.');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to launch game');
    } finally {
      setLaunching(false);
    }
  };

  const loadLocalData = useCallback(async () => {
    if (!dbPath) return;
    try {
      const [insts, games] = await Promise.all([
        listInstallations(dbPath),
        listCatalogGames(dbPath),
      ]);
      setInstallations(insts);
      setCatalog(games);
    } catch (err) {
      console.error('Failed to load dashboard data:', err);
    }
  }, [dbPath]);

  useEffect(() => {
    loadLocalData();
  }, [loadLocalData]);

  const formatPlaytime = (seconds: number | null | undefined) => {
    if (!seconds || isNaN(seconds) || seconds <= 0) return '0m';
    const hours = Math.floor(seconds / 3600);
    const mins = Math.floor((seconds % 3600) / 60);
    if (hours > 0) return `${hours}h ${mins}m`;
    return `${mins}m`;
  };

  // Featured game: first installed game, else first catalog game
  const featuredGameId =
    installations[0]?.game_id ?? catalog[0]?.id ?? 'gta5';
  const featuredArt = getArtwork(featuredGameId);
  const featuredInstalled = installations.find((i) => i.game_id === featuredGameId);
  const featuredAccent = getAccentColor(featuredGameId);

  const statCards = [
    {
      label: 'Installed Games',
      value: installationsCount,
      icon: (
        <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 10v6m0 0l-3-3m3 3l3-3m2 8H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
        </svg>
      ),
      color: 'text-green-400',
      bgColor: 'bg-green-400/10',
    },
    {
      label: 'Total Playtime',
      value: stats ? formatPlaytime(stats.playtime_seconds) : '0m',
      icon: (
        <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
        </svg>
      ),
      color: 'text-blue-400',
      bgColor: 'bg-blue-400/10',
    },
    {
      label: 'Catalog Games',
      value: catalogCount,
      icon: (
        <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6a2 2 0 012-2h2a2 2 0 012 2v12a2 2 0 01-2 2H6a2 2 0 01-2-2V6z" />
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M14 6a2 2 0 012-2h2a2 2 0 012 2v12a2 2 0 01-2 2h-2a2 2 0 01-2-2V6z" />
        </svg>
      ),
      color: 'text-dark-accent',
      bgColor: 'bg-dark-accent/10',
    },
    {
      label: 'Favorites',
      value: stats?.favorite_count ?? 0,
      icon: (
        <svg className="w-6 h-6" fill="currentColor" viewBox="0 0 24 24">
          <path d="M4.318 6.318a4.5 4.5 0 000 6.364L12 20.364l7.682-7.682a4.5 4.5 0 00-6.364-6.364L12 7.636l-1.318-1.318a4.5 4.5 0 00-6.364 0z" />
        </svg>
      ),
      color: 'text-red-400',
      bgColor: 'bg-red-400/10',
    },
  ];

  const handleAddGame = async () => {
    setError(null);
    setSuccess(null);
    setAddingGame(true);
    try {
      const folderPath = await pickFolder('Select GTA Game Installation Folder');
      if (!folderPath) {
        setAddingGame(false);
        return;
      }
      const request: AddGameInstallationRequest = { install_path: folderPath };
      const installationId = await addGameInstallation(dbPath, request);
      setSuccess(`Game added successfully (ID: ${installationId})`);
      await loadLocalData();
      await onRefresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to add game');
    } finally {
      setAddingGame(false);
    }
  };

  const handleScan = async () => {
    setError(null);
    setScanning(true);
    try {
      const results = await scanForGames();
      setScanResults(results);
      setShowScanResults(true);
      if (results.length === 0) {
        setSuccess('Scan complete. No GTA games found in common locations.');
      } else {
        setSuccess(`Scan complete. Found ${results.length} game(s).`);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Scan failed');
    } finally {
      setScanning(false);
    }
  };

  const handleAddScannedGame = async (detected: DetectedInstall) => {
    setError(null);
    try {
      const request: AddGameInstallationRequest = {
        install_path: detected.install_path,
        executable_path: detected.executable_path || undefined,
        game_id: detected.game_id,
        source: detected.source,
        launch_method: detected.suggested_launch_method,
      };
      const installationId = await addGameInstallation(dbPath, request);
      setSuccess(`${detected.title} added successfully (ID: ${installationId})`);
      await loadLocalData();
      await onRefresh();
      setShowScanResults(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to add scanned game');
    }
  };

  const handleSeedCatalog = async () => {
    setError(null);
    try {
      await seedCatalog(dbPath);
      setSuccess('Game catalog seeded successfully');
      await loadLocalData();
      await onRefresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to seed catalog');
    }
  };

  const dismissNotification = () => {
    setError(null);
    setSuccess(null);
  };

  return (
    <div className="space-y-6 animate-in">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-4">
        <div>
          <h1 className="font-display text-3xl md:text-4xl text-dark-text tracking-wide">
            GTA Universal
          </h1>
          <p className="text-dark-muted mt-1">
            Your Grand Theft Auto game management center
          </p>
        </div>
        <div className="flex items-center gap-3 flex-wrap">
          <button
            className="btn-primary"
            onClick={handleAddGame}
            disabled={addingGame || scanning}
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
            </svg>
            {addingGame ? 'Adding...' : 'Add Game'}
          </button>
          <button
            className="btn-secondary"
            onClick={handleScan}
            disabled={addingGame || scanning}
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
            {scanning ? 'Scanning...' : 'Scan'}
          </button>
          <button
            className="btn-secondary"
            onClick={handleSeedCatalog}
            disabled={addingGame || scanning}
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 4a1 1 0 011-1h16a1 1 0 011 1v2.586a1 1 0 01-.293.707l-6.414 6.414a1 1 0 00-.293.707V17l-4 4v-6.586a1 1 0 00-.293-.707L3.293 7.293A1 1 0 013 6.586V4z" />
            </svg>
            Seed Catalog
          </button>
        </div>
      </div>

      {(error || success) && (
        <div className="card p-4 flex items-center justify-between animate-in">
          <span className={error ? 'text-red-400' : 'text-green-400'}>{error || success}</span>
          <button onClick={dismissNotification} className="btn-ghost text-sm">Dismiss</button>
        </div>
      )}

      {/* Featured game */}
      <div className="card card-hover relative overflow-hidden animate-in">
        <div className="absolute inset-0">
          <GameArtworkImage gameId={featuredGameId} variant="hero" className="w-full h-full" />
          <div className="absolute inset-0 bg-gradient-to-r from-dark-bg via-dark-bg/85 to-dark-bg/20" />
          <div className="absolute inset-x-0 bottom-0 h-24 bg-gradient-to-t from-dark-card to-transparent" />
        </div>
        <div className="relative p-6 md:p-8 flex flex-col md:flex-row md:items-end gap-6 min-h-[280px]">
          <div className="w-32 h-48 flex-shrink-0 rounded-lg overflow-hidden shadow-2xl hidden md:block">
            <GameArtworkImage gameId={featuredGameId} variant="cover" className="w-full h-full" />
          </div>
          <div className="flex-1 max-w-xl">
            <span
              className="inline-block text-xs font-medium px-2 py-1 rounded mb-2"
              style={{ backgroundColor: `${featuredAccent}20`, color: featuredAccent }}
            >
              {featuredInstalled ? 'Installed' : 'Featured'}
            </span>
            <h2 className="font-display text-3xl md:text-5xl text-dark-text tracking-wide">
              {featuredArt.title}
            </h2>
            <p className="text-dark-muted mt-2 line-clamp-2">
              {catalog.find((g) => g.id === featuredGameId)?.short_description ??
                'Add this game to your library to get started.'}
            </p>
            <div className="flex items-center gap-3 mt-5">
              {featuredInstalled ? (
                <button
                  className="btn-primary"
                  style={{ backgroundColor: featuredAccent }}
                  onClick={() => handleLaunch(featuredInstalled)}
                  disabled={launching}
                >
                  <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 24 24">
                    <path d="M8 5v14l11-7z" />
                  </svg>
                  {launching ? 'Launching...' : 'Play'}
                </button>
              ) : (
                <button className="btn-primary" onClick={handleAddGame} disabled={addingGame}>
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
                  </svg>
                  Add Game
                </button>
              )}
              <button className="btn-secondary" onClick={() => onNavigate?.('library')}>Customize</button>
              {featuredInstalled && (
                <>
                  <button className="btn-ghost text-sm" onClick={() => onNavigate?.('mods')}>Mods</button>
                  <button className="btn-ghost text-sm" onClick={() => onNavigate?.('saves')}>Saves</button>
                </>
              )}
            </div>
          </div>
        </div>
      </div>

      {/* Statistics */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        {statCards.map((card, index) => (
          <div
            key={card.label}
            className="card card-hover p-5 animate-in"
            style={{ animationDelay: `${index * 50}ms` }}
          >
            <div className="flex items-start justify-between">
              <div>
                <p className="text-sm font-medium text-dark-muted">{card.label}</p>
                <p className={`font-display text-3xl md:text-4xl font-bold mt-1 ${card.color}`}>
                  {card.value}
                </p>
              </div>
              <div className={`p-3 rounded-xl ${card.bgColor} ${card.color}`}>
                {card.icon}
              </div>
            </div>
          </div>
        ))}
      </div>

      {/* Recent / installed games */}
      {installations.length > 0 && (
        <div className="card animate-in">
          <div className="p-5">
            <div className="flex items-center justify-between mb-4">
              <h3 className="font-medium text-dark-text">Your Games</h3>
              <span className="text-xs text-dark-muted">{installations.length} installed</span>
            </div>
            <div className="grid grid-cols-3 sm:grid-cols-4 md:grid-cols-6 lg:grid-cols-8 xl:grid-cols-9 2xl:grid-cols-10 gap-3">
              {installations.map((inst) => {
                const art = getArtwork(inst.game_id);
                return (
                  <div
                    key={inst.id}
                    onClick={() => onNavigate?.('library')}
                    className="group relative rounded-lg overflow-hidden bg-dark-bg border border-dark-border hover:border-dark-accent/50 transition-all cursor-pointer"
                  >
                    <div className="aspect-[3/4]">
                      <GameArtworkImage gameId={inst.game_id} variant="cover" className="w-full h-full" />
                    </div>
                    <div className="absolute inset-0 bg-gradient-to-t from-dark-bg via-dark-bg/20 to-transparent opacity-0 group-hover:opacity-100 transition-opacity flex items-end p-3">
                      <span
                        className="text-sm font-medium w-full text-center py-1.5 rounded"
                        style={{ backgroundColor: art.accentColor }}
                      >
                        Play
                      </span>
                    </div>
                    <div className="absolute bottom-0 left-0 right-0 p-2 bg-gradient-to-t from-dark-bg to-transparent">
                      <p className="text-xs font-medium text-dark-text truncate">{art.title}</p>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* Recent activity */}
      {(stats?.recent_title || stats?.running_title) && (
        <div className="card animate-in">
          <div className="p-5">
            <h3 className="font-medium text-dark-text mb-4">Recent Activity</h3>
            <div className="space-y-3">
              {stats.recent_title && (
                <div className="flex items-center gap-4 p-3 bg-dark-bg rounded-lg border border-dark-border">
                  <div className="p-2 bg-green-500/10 rounded-lg text-green-400">
                    <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
                    </svg>
                  </div>
                  <div className="flex-1 min-w-0">
                    <p className="text-sm font-medium text-dark-text">Last played</p>
                    <p className="text-sm text-dark-muted truncate">{stats.recent_title}</p>
                  </div>
                  <span className="text-xs text-dark-muted font-mono">
                    {formatPlaytime(stats.playtime_seconds)} total
                  </span>
                </div>
              )}
              {stats.running_title && (
                <div className="flex items-center gap-4 p-3 bg-dark-accent/10 rounded-lg border border-dark-accent/30">
                  <div className="p-2 bg-dark-accent/20 rounded-lg text-dark-accent animate-pulse-slow">
                    <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
                      <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm0 18c-4.41 0-8-3.59-8-8s3.59-8 8-8 8 3.59 8 8-3.59 8-8 8z" />
                    </svg>
                  </div>
                  <div className="flex-1">
                    <p className="text-sm font-medium text-dark-accent">Currently running</p>
                    <p className="text-sm text-dark-text">{stats.running_title}</p>
                  </div>
                  <span className="text-xs font-medium text-dark-accent px-2 py-1 bg-dark-accent/20 rounded">
                    LIVE
                  </span>
                </div>
              )}
            </div>
          </div>
        </div>
      )}

      {/* Scan results */}
      {showScanResults && (
        <div className="card animate-in">
          <div className="p-5">
            <div className="flex items-center justify-between mb-4">
              <h3 className="font-medium text-dark-text">Scan Results</h3>
              <button
                onClick={() => { setShowScanResults(false); setScanResults([]); }}
                className="btn-ghost p-2"
              >
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            </div>
            {scanResults.length === 0 ? (
              <div className="text-center py-8">
                <svg className="mx-auto w-12 h-12 text-dark-muted mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M9.172 16.172a4 4 0 015.656 0M9 10h.01M15 10h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
                <p className="text-dark-muted">No GTA games found in common locations.</p>
                <p className="text-sm text-dark-muted mt-2">Try adding a game manually or check custom install paths.</p>
              </div>
            ) : (
              <div className="space-y-3">
                {scanResults.map((detected, idx) => (
                  <div
                    key={`${detected.game_id}-${detected.install_path}-${idx}`}
                    className="card p-4 bg-dark-bg/50 flex items-center justify-between gap-4"
                  >
                    <div className="w-12 h-16 flex-shrink-0 rounded overflow-hidden">
                      <GameArtworkImage gameId={detected.game_id} variant="cover" className="w-full h-full" />
                    </div>
                    <div className="flex-1 min-w-0">
                      <h4 className="font-medium text-dark-text truncate">{detected.title}</h4>
                      <p className="text-xs text-dark-muted font-mono truncate">{detected.install_path}</p>
                      <p className="text-sm text-dark-muted line-clamp-1">{detected.detail}</p>
                      <div className="flex items-center gap-2 mt-1">
                        <span className="badge badge-outline badge-xs">{detected.source}</span>
                        <span className="badge badge-outline badge-xs">{detected.confidence}</span>
                      </div>
                    </div>
                    <button
                      onClick={() => handleAddScannedGame(detected)}
                      className="btn-primary text-sm flex-shrink-0"
                      disabled={addingGame}
                    >
                      Add
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      )}

      {/* Empty state */}
      {catalogCount === 0 && installationsCount === 0 && !showScanResults && (
        <div className="card animate-in">
          <div className="p-12 text-center">
            <div className="mx-auto w-20 h-20 rounded-2xl bg-dark-accent/10 flex items-center justify-center mb-6">
              <svg className="w-10 h-10 text-dark-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M12 6v6m0 0v6m0-6h6m-6 0H6" />
              </svg>
            </div>
            <h3 className="font-display text-xl text-dark-text mb-2">Welcome to GTA Universal</h3>
            <p className="text-dark-muted mb-6 max-w-md mx-auto">
              Start by adding your GTA games. Click "Add Game" to select a folder, or "Scan" to automatically detect games on your system.
            </p>
            <div className="flex items-center justify-center gap-3">
              <button className="btn-primary" onClick={handleAddGame} disabled={addingGame}>
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
                </svg>
                Add Game Manually
              </button>
              <button className="btn-secondary" onClick={handleScan} disabled={scanning}>
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
                </svg>
                Scan for Games
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}