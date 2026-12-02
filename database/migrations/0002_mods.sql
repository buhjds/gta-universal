-- Migration 0002: Mod Ecosystem Tables
-- Adds tables for mod catalog, profiles, backups, dependencies, and conflicts

PRAGMA foreign_keys = ON;

-- Mod catalog (discoverable mods from sources like GTA5-Mods, Nexus Mods, ModDB)
CREATE TABLE IF NOT EXISTS mod_catalog (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    author TEXT,
    version TEXT,
    category TEXT NOT NULL,
    supported_games TEXT NOT NULL, -- JSON array of game_ids
    supported_versions TEXT,
    preview_image TEXT,
    source_url TEXT,
    download_url TEXT,
    dependencies TEXT, -- JSON array of mod_catalog ids
    tags TEXT, -- JSON array of strings
    file_size_bytes INTEGER,
    file_hash TEXT,
    is_official INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_mod_catalog_category ON mod_catalog(category);
CREATE INDEX IF NOT EXISTS idx_mod_catalog_game ON mod_catalog(supported_games);

-- Mod profiles per installation
CREATE TABLE IF NOT EXISTS mod_profiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id TEXT NOT NULL,
    installation_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    is_default INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (installation_id) REFERENCES installations(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_mod_profiles_installation ON mod_profiles(installation_id);
CREATE INDEX IF NOT EXISTS idx_mod_profiles_game ON mod_profiles(game_id);

-- Profile entries (which mods are in a profile, in what order, enabled state)
CREATE TABLE IF NOT EXISTS mod_profile_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    profile_id INTEGER NOT NULL REFERENCES mod_profiles(id) ON DELETE CASCADE,
    mod_record_id INTEGER NOT NULL REFERENCES mods(id) ON DELETE CASCADE,
    enabled INTEGER NOT NULL DEFAULT 1,
    load_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    UNIQUE(profile_id, mod_record_id)
);

CREATE INDEX IF NOT EXISTS idx_mod_profile_entries_profile ON mod_profile_entries(profile_id);
CREATE INDEX IF NOT EXISTS idx_mod_profile_entries_mod ON mod_profile_entries(mod_record_id);

-- File backups for safe enable/disable/restore
CREATE TABLE IF NOT EXISTS mod_file_backups (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    mod_record_id INTEGER NOT NULL REFERENCES mods(id) ON DELETE CASCADE,
    original_path TEXT NOT NULL,
    backup_path TEXT NOT NULL,
    file_hash TEXT,
    file_size_bytes INTEGER,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_mod_file_backups_mod ON mod_file_backups(mod_record_id);

-- Mod dependencies (mod_record -> required mod_catalog entry)
CREATE TABLE IF NOT EXISTS mod_dependencies (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    mod_record_id INTEGER NOT NULL REFERENCES mods(id) ON DELETE CASCADE,
    required_mod_catalog_id TEXT NOT NULL,
    required_version TEXT,
    is_optional INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    UNIQUE(mod_record_id, required_mod_catalog_id)
);

CREATE INDEX IF NOT EXISTS idx_mod_dependencies_mod ON mod_dependencies(mod_record_id);

-- Mod conflicts
CREATE TABLE IF NOT EXISTS mod_conflicts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    mod_record_id INTEGER NOT NULL REFERENCES mods(id) ON DELETE CASCADE,
    conflicting_mod_record_id INTEGER NOT NULL REFERENCES mods(id) ON DELETE CASCADE,
    conflict_type TEXT NOT NULL, -- 'file', 'memory', 'logic', 'dependency'
    description TEXT,
    severity TEXT NOT NULL DEFAULT 'warning', -- 'warning', 'error'
    created_at TEXT NOT NULL,
    UNIQUE(mod_record_id, conflicting_mod_record_id)
);

CREATE INDEX IF NOT EXISTS idx_mod_conflicts_mod ON mod_conflicts(mod_record_id);
CREATE INDEX IF NOT EXISTS idx_mod_conflicts_conflicting ON mod_conflicts(conflicting_mod_record_id);

-- Mod download history
CREATE TABLE IF NOT EXISTS mod_downloads (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    mod_catalog_id TEXT NOT NULL,
    game_id TEXT NOT NULL,
    installation_id INTEGER REFERENCES installations(id) ON DELETE SET NULL,
    status TEXT NOT NULL, -- 'pending', 'downloading', 'completed', 'failed', 'cancelled'
    progress_percent INTEGER NOT NULL DEFAULT 0,
    bytes_downloaded INTEGER NOT NULL DEFAULT 0,
    total_bytes INTEGER,
    error_message TEXT,
    destination_path TEXT,
    started_at TEXT NOT NULL,
    completed_at TEXT,
    FOREIGN KEY (mod_catalog_id) REFERENCES mod_catalog(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_mod_downloads_catalog ON mod_downloads(mod_catalog_id);
CREATE INDEX IF NOT EXISTS idx_mod_downloads_game ON mod_downloads(game_id);
CREATE INDEX IF NOT EXISTS idx_mod_downloads_status ON mod_downloads(status);