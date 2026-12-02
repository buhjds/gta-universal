import { useState, useEffect, useCallback } from 'react';
import { Sidebar } from './components/Sidebar';
import { Dashboard } from './pages/Dashboard';
import { Library } from './pages/Library';
import { Installations } from './pages/Installations';
import { Compatibility } from './pages/Compatibility';
import { Mods } from './pages/Mods';
import { Performance } from './pages/Performance';
import { Saves } from './pages/Saves';
import { RemotePlay } from './pages/RemotePlay';
import { Settings } from './pages/Settings';
import type { NavItem, LibraryStats } from './types';
import { getDatabasePath, initializeDatabase, getLibraryStats, listInstallations, listCatalogGames } from './api/tauri';

function App() {
  const [activeSection, setActiveSection] = useState<NavItem>('dashboard');
  const [dbPath, setDbPath] = useState<string>('');
  const [dbReady, setDbReady] = useState(false);
  const [stats, setStats] = useState<LibraryStats | null>(null);
  const [installationsCount, setInstallationsCount] = useState(0);
  const [catalogCount, setCatalogCount] = useState(0);
  const [libraryQuery, setLibraryQuery] = useState('');

  const initDatabase = useCallback(async () => {
    try {
      const path = await getDatabasePath();
      setDbPath(path);
      await initializeDatabase(path);
      setDbReady(true);
      await refreshStats(path);
    } catch (error) {
      console.error('Failed to initialize database:', error);
    }
  }, []);

  const refreshStats = useCallback(async (path: string) => {
    try {
      const [statsData, installations, games] = await Promise.all([
        getLibraryStats(path),
        listInstallations(path),
        listCatalogGames(path),
      ]);
      setStats(statsData);
      setInstallationsCount(installations.length);
      setCatalogCount(games.length);
    } catch (error) {
      console.error('Failed to refresh stats:', error);
    }
  }, []);

  useEffect(() => {
    initDatabase();
  }, [initDatabase]);

  const renderPage = () => {
    if (!dbReady) {
      return (
        <div className="flex-1 flex items-center justify-center">
          <div className="text-center animate-in">
            <div className="w-12 h-12 border-4 border-dark-accent border-t-transparent rounded-full animate-spin mx-auto mb-4"></div>
            <p className="text-dark-muted">Initializing GTA Universal...</p>
          </div>
        </div>
      );
    }

    switch (activeSection) {
      case 'dashboard':
        return <Dashboard stats={stats} catalogCount={catalogCount} installationsCount={installationsCount} dbPath={dbPath} onRefresh={() => refreshStats(dbPath)} onNavigate={setActiveSection} />;
      case 'library':
        return <Library dbPath={dbPath} onRefresh={() => refreshStats(dbPath)} initialQuery={libraryQuery} />;
      case 'installations':
        return <Installations dbPath={dbPath} />;
      case 'compatibility':
        return <Compatibility dbPath={dbPath} />;
      case 'mods':
        return <Mods />;
      case 'performance':
        return <Performance />;
      case 'saves':
        return <Saves dbPath={dbPath} />;
      case 'remoteplay':
        return <RemotePlay />;
      case 'settings':
        return <Settings dbPath={dbPath} />;
      default:
        return <Dashboard stats={stats} catalogCount={catalogCount} installationsCount={installationsCount} dbPath={dbPath} onRefresh={() => refreshStats(dbPath)} onNavigate={setActiveSection} />;
    }
  };

  return (
    <div className="min-h-screen bg-dark-bg flex">
      <Sidebar
        activeSection={activeSection}
        onNavigate={setActiveSection}
        stats={{
          installedCount: installationsCount,
          modsCount: 0,
          savesCount: 0,
        }}
      />
      <main className="flex-1 ml-[180px] flex flex-col min-w-0">
        <header className="sticky top-0 z-20 bg-dark-bg/85 backdrop-blur border-b border-dark-border px-6 py-3">
          <div className="max-w-7xl mx-auto flex items-center justify-between gap-4">
            <h2 className="font-display text-lg text-dark-text whitespace-nowrap">
              {activeSection.charAt(0).toUpperCase() + activeSection.slice(1)}
            </h2>
            <div className="flex-1 max-w-md">
              <div className="relative">
                <svg className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-dark-muted" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" /></svg>
                <input
                  type="text"
                  placeholder="Search games..."
                  value={libraryQuery}
                  onChange={(e) => { setLibraryQuery(e.target.value); setActiveSection('library'); }}
                  className="input pl-9 w-full"
                />
              </div>
            </div>
            <div className="flex items-center gap-3">
              <span className="text-xs text-dark-muted font-mono hidden lg:block">
                {dbPath ? `DB: ${dbPath.split('/').pop()}` : 'No database'}
              </span>
            </div>
          </div>
        </header>
        <div className="flex-1 p-6 overflow-y-auto">
          <div className="max-w-7xl mx-auto w-full">
            {renderPage()}
          </div>
        </div>
      </main>
    </div>
  );
}

export default App;