PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS catalog_games (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    alt_titles TEXT NOT NULL,
    release_year INTEGER,
    release_label TEXT NOT NULL,
    universe TEXT NOT NULL,
    generation TEXT NOT NULL,
    genre TEXT NOT NULL,
    developer TEXT NOT NULL,
    publisher TEXT NOT NULL,
    short_description TEXT NOT NULL,
    long_description TEXT NOT NULL,
    original_platforms TEXT NOT NULL,
    pc_support TEXT NOT NULL,
    pc_notes TEXT NOT NULL,
    launch_notes TEXT NOT NULL,
    steam_app_ids TEXT NOT NULL,
    exe_names TEXT NOT NULL,
    folder_names TEXT NOT NULL,
    online_multiplayer INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS installations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id TEXT NOT NULL REFERENCES catalog_games(id),
    source TEXT NOT NULL,
    install_path TEXT,
    executable_path TEXT,
    working_directory TEXT,
    launch_method TEXT NOT NULL,
    runtime_path TEXT,
    prefix_path TEXT,
    steam_app_id INTEGER,
    arguments_json TEXT NOT NULL DEFAULT '[]',
    env_json TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL,
    favorite INTEGER NOT NULL DEFAULT 0,
    notes TEXT NOT NULL DEFAULT '',
    artwork_path TEXT,
    compatibility_rating TEXT NOT NULL DEFAULT 'not_tested',
    user_modified INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS installations_game_exe
    ON installations(game_id, IFNULL(executable_path, ''), IFNULL(steam_app_id, 0), source);

CREATE TABLE IF NOT EXISTS launch_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    installation_id INTEGER REFERENCES installations(id) ON DELETE SET NULL,
    game_id TEXT NOT NULL,
    game_title TEXT NOT NULL,
    started_at TEXT NOT NULL,
    ended_at TEXT,
    exit_code INTEGER,
    pid INTEGER,
    executable_path TEXT,
    launch_method TEXT NOT NULL,
    runtime_path TEXT,
    success INTEGER,
    error TEXT,
    running INTEGER NOT NULL DEFAULT 0,
    log_excerpt TEXT
);

CREATE TABLE IF NOT EXISTS compatibility_profiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id TEXT NOT NULL,
    installation_id INTEGER,
    name TEXT NOT NULL,
    os TEXT NOT NULL,
    launch_method TEXT NOT NULL,
    runtime_path TEXT,
    prefix_path TEXT,
    arguments_json TEXT NOT NULL DEFAULT '[]',
    env_json TEXT NOT NULL DEFAULT '{}',
    graphics_api TEXT,
    use_dxvk INTEGER NOT NULL DEFAULT 0,
    use_vkd3d INTEGER NOT NULL DEFAULT 0,
    rating TEXT NOT NULL DEFAULT 'not_tested',
    notes TEXT NOT NULL DEFAULT '',
    is_active INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS performance_profiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id TEXT NOT NULL,
    name TEXT NOT NULL,
    resolution TEXT,
    window_mode TEXT,
    vsync TEXT,
    fps_limit INTEGER,
    env_json TEXT NOT NULL DEFAULT '{}',
    arguments_json TEXT NOT NULL DEFAULT '[]',
    use_mangohud INTEGER NOT NULL DEFAULT 0,
    notes TEXT NOT NULL DEFAULT '',
    is_active INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS save_locations (
    game_id TEXT PRIMARY KEY,
    directory TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS save_backups (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id TEXT NOT NULL,
    label TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    directory TEXT NOT NULL,
    file_count INTEGER NOT NULL,
    bytes INTEGER NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS mod_targets (
    game_id TEXT PRIMARY KEY,
    directory TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS mods (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id TEXT NOT NULL,
    name TEXT NOT NULL,
    version TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    source_path TEXT NOT NULL,
    stored_path TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 0,
    executable_warning INTEGER NOT NULL DEFAULT 0,
    online_ack INTEGER NOT NULL DEFAULT 0,
    installed_files_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS scan_locations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT NOT NULL UNIQUE,
    enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS notifications (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    level TEXT NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    created_at TEXT NOT NULL,
    read INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS diagnostic_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    action TEXT NOT NULL,
    game_id TEXT,
    runtime TEXT,
    exit_code INTEGER,
    message TEXT NOT NULL,
    detail TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sessions_game ON launch_sessions(game_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_installations_game ON installations(game_id);
CREATE INDEX IF NOT EXISTS idx_notifications_read ON notifications(read, id DESC);
