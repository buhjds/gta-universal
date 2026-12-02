import { useState, useEffect } from 'react';
import { useTheme } from '../theme/ThemeContext';
import type { ThemeId } from '../theme';
import { openFolder } from '../api/tauri';

interface SettingsState {
  autoScan: boolean;
  notifications: boolean;
  minifyToTray: boolean;
  checkUpdates: boolean;
}

export function Settings({ dbPath: dbPathProp }: { dbPath?: string } = {}) {
  const defaultSettings: SettingsState = {
    autoScan: true,
    notifications: true,
    minifyToTray: false,
    checkUpdates: true,
  };

  const [settings, setSettings] = useState<SettingsState>(defaultSettings);
  const dbPath = dbPathProp ?? '';
  const { currentTheme, setTheme, availableThemes } = useTheme();

  useEffect(() => {
    // In a real app, load from Tauri store or database
  }, []);

  const handleChange = (key: keyof SettingsState, value: boolean) => {
    setSettings((prev) => ({ ...prev, [key]: value }));
  };

  return (
    <div className="space-y-6 animate-in max-w-3xl">
      <div>
        <h1 className="font-display text-3xl md:text-4xl text-dark-text tracking-wide">
          Settings
        </h1>
        <p className="text-dark-muted mt-1">
          Configure GTA Universal preferences
        </p>
      </div>

      <div className="card">
        <div className="p-6 border-b border-dark-border">
          <h2 className="font-display text-lg text-dark-text">Appearance</h2>
        </div>
        <div className="p-6 space-y-4">
          <label className="block text-sm font-medium text-dark-text mb-3">Theme</label>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            {availableThemes.map((theme) => (
              <button
                key={theme.id}
                onClick={() => setTheme(theme.id as ThemeId)}
                className={`p-4 rounded-lg border-2 text-left transition-all ${
                  currentTheme.id === theme.id
                    ? 'border-dark-accent bg-dark-accent/10'
                    : 'border-dark-border hover:border-dark-muted'
                }`}
              >
                <div className="flex items-center gap-3">
                  <span
                    className="w-8 h-8 rounded-full flex-shrink-0 border border-white/10"
                    style={{ background: `linear-gradient(135deg, ${theme.colors.accent}, ${theme.colors.bgCard})` }}
                  />
                  <div className="min-w-0">
                    <div className="font-medium text-dark-text truncate">{theme.name}</div>
                    <div className="text-xs text-dark-muted truncate">{theme.description}</div>
                  </div>
                </div>
              </button>
            ))}
          </div>
        </div>
      </div>

      <div className="card">
        <div className="p-6 border-b border-dark-border">
          <h2 className="font-display text-lg text-dark-text">General</h2>
        </div>
        <div className="p-6 space-y-4">
          <label className="flex items-center justify-between cursor-pointer">
            <div>
              <div className="font-medium text-dark-text">Auto-scan for games</div>
              <div className="text-sm text-dark-muted">Automatically detect new game installations on startup</div>
            </div>
            <input
              type="checkbox"
              checked={settings.autoScan}
              onChange={(e) => handleChange('autoScan', e.target.checked)}
              className="w-5 h-5 rounded border-dark-border bg-dark-card text-dark-accent focus:ring-dark-accent"
            />
          </label>
          <label className="flex items-center justify-between cursor-pointer">
            <div>
              <div className="font-medium text-dark-text">Notifications</div>
              <div className="text-sm text-dark-muted">Show desktop notifications for game events</div>
            </div>
            <input
              type="checkbox"
              checked={settings.notifications}
              onChange={(e) => handleChange('notifications', e.target.checked)}
              className="w-5 h-5 rounded border-dark-border bg-dark-card text-dark-accent focus:ring-dark-accent"
            />
          </label>
          <label className="flex items-center justify-between cursor-pointer">
            <div>
              <div className="font-medium text-dark-text">Minimize to tray</div>
              <div className="text-sm text-dark-muted">Keep running in system tray when window is closed</div>
            </div>
            <input
              type="checkbox"
              checked={settings.minifyToTray}
              onChange={(e) => handleChange('minifyToTray', e.target.checked)}
              className="w-5 h-5 rounded border-dark-border bg-dark-card text-dark-accent focus:ring-dark-accent"
            />
          </label>
          <label className="flex items-center justify-between cursor-pointer">
            <div>
              <div className="font-medium text-dark-text">Check for updates</div>
              <div className="text-sm text-dark-muted">Automatically check for application updates</div>
            </div>
            <input
              type="checkbox"
              checked={settings.checkUpdates}
              onChange={(e) => handleChange('checkUpdates', e.target.checked)}
              className="w-5 h-5 rounded border-dark-border bg-dark-card text-dark-accent focus:ring-dark-accent"
            />
          </label>
        </div>
      </div>

      <div className="card">
        <div className="p-6 border-b border-dark-border">
          <h2 className="font-display text-lg text-dark-text">Database</h2>
        </div>
        <div className="p-6 space-y-4">
          <div>
            <label className="block text-sm font-medium text-dark-text mb-2">Database Location</label>
            <div className="flex gap-2">
              <input
                type="text"
                value={dbPath || '~/.local/share/gta-universal/gta-universal.db (default)'}
                readOnly
                className="input flex-1 bg-dark-bg text-dark-muted"
              />
              <button
                className="btn-secondary"
                disabled={!dbPath}
                onClick={() => {
                  if (dbPath) openFolder(dbPath).catch(() => {});
                }}
              >
                Open Folder
              </button>
            </div>
          </div>
        </div>
      </div>

      <div className="card">
        <div className="p-6 border-b border-dark-border">
          <h2 className="font-display text-lg text-dark-text">About</h2>
        </div>
        <div className="p-6 space-y-4">
          <div className="flex items-center justify-between">
            <div>
              <div className="font-medium text-dark-text">Version</div>
              <div className="text-sm text-dark-muted">0.1.0-alpha</div>
            </div>
            <span className="px-3 py-1 text-xs font-medium bg-dark-accent/10 text-dark-accent rounded-full">
              Alpha
            </span>
          </div>
          <div className="flex items-center justify-between">
            <div>
              <div className="font-medium text-dark-text">Core Library</div>
              <div className="text-sm text-dark-muted">gta-universal-core v0.1.0</div>
            </div>
          </div>
          <div className="flex items-center justify-between">
            <div>
              <div className="font-medium text-dark-text">Framework</div>
              <div className="text-sm text-dark-muted">Tauri v2 + React + TypeScript</div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}