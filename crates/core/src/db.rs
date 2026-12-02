use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OpenFlags, OptionalExtension};

use crate::error::CoreResult;
use crate::models::*;
use crate::timeutil::now_iso;

const MIGRATION_SQL: &str = include_str!("../../../database/migrations/0001_init.sql");
const MIGRATION_002_SQL: &str = include_str!("../../../database/migrations/0002_mods.sql");

pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> CoreResult<Self> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX
                | OpenFlags::SQLITE_OPEN_URI,
        )?;

        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.run_migrations()?;
        Ok(db)
    }

    pub fn in_memory() -> CoreResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.run_migrations()?;
        Ok(db)
    }

    fn run_migrations(&self) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            )",
            [],
        )?;

        let applied: i64 = conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )?;

        // Migration 1: Initial schema
        if applied < 1 {
            conn.execute_batch(MIGRATION_SQL)?;
            conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?)",
                params![now_iso()],
            )?;
        }

        // Migration 2: Mod ecosystem tables
        if applied < 2 {
            conn.execute_batch(MIGRATION_002_SQL)?;
            conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (2, ?)",
                params![now_iso()],
            )?;
        }

        Ok(())
    }

    pub fn connection(&self) -> Arc<Mutex<Connection>> {
        Arc::clone(&self.conn)
    }
}

macro_rules! json_vec {
    ($vec:expr) => {
        serde_json::to_string($vec).unwrap_or_default()
    };
}

macro_rules! parse_json_vec {
    ($string:expr, $default:expr) => {
        serde_json::from_str(&$string).unwrap_or($default)
    };
}

pub struct CatalogGameRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> CatalogGameRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, game: &CatalogGame) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO catalog_games (
                id, title, alt_titles, release_year, release_label, universe, generation,
                genre, developer, publisher, short_description, long_description,
                original_platforms, pc_support, pc_notes, launch_notes,
                steam_app_ids, exe_names, folder_names, online_multiplayer, sort_order
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                game.id,
                game.title,
                json_vec!(&game.alt_titles),
                game.release_year,
                game.release_label,
                game.universe,
                game.generation,
                game.genre,
                game.developer,
                game.publisher,
                game.short_description,
                game.long_description,
                json_vec!(&game.original_platforms),
                game.pc_support,
                game.pc_notes,
                game.launch_notes,
                json_vec!(&game.steam_app_ids),
                json_vec!(&game.exe_names),
                json_vec!(&game.folder_names),
                game.online_multiplayer as i64,
                game.sort_order,
            ],
        )?;
        Ok(())
    }

    pub fn get(&self, id: &str) -> CoreResult<Option<CatalogGame>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, alt_titles, release_year, release_label, universe, generation,
                    genre, developer, publisher, short_description, long_description,
                    original_platforms, pc_support, pc_notes, launch_notes,
                    steam_app_ids, exe_names, folder_names, online_multiplayer, sort_order
             FROM catalog_games WHERE id = ?",
        )?;
        let game = stmt
            .query_row(params![id], |row| {
                Ok(CatalogGame {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    alt_titles: parse_json_vec!(row.get::<_, String>(2)?, Vec::new()),
                    release_year: row.get(3)?,
                    release_label: row.get(4)?,
                    universe: row.get(5)?,
                    generation: row.get(6)?,
                    genre: row.get(7)?,
                    developer: row.get(8)?,
                    publisher: row.get(9)?,
                    short_description: row.get(10)?,
                    long_description: row.get(11)?,
                    original_platforms: parse_json_vec!(row.get::<_, String>(12)?, Vec::new()),
                    pc_support: row.get(13)?,
                    pc_notes: row.get(14)?,
                    launch_notes: row.get(15)?,
                    steam_app_ids: parse_json_vec!(row.get::<_, String>(16)?, Vec::new()),
                    exe_names: parse_json_vec!(row.get::<_, String>(17)?, Vec::new()),
                    folder_names: parse_json_vec!(row.get::<_, String>(18)?, Vec::new()),
                    online_multiplayer: row.get::<_, i64>(19)? != 0,
                    sort_order: row.get(20)?,
                })
            })
            .optional()?;
        Ok(game)
    }

    pub fn list(&self) -> CoreResult<Vec<CatalogGame>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, alt_titles, release_year, release_label, universe, generation,
                    genre, developer, publisher, short_description, long_description,
                    original_platforms, pc_support, pc_notes, launch_notes,
                    steam_app_ids, exe_names, folder_names, online_multiplayer, sort_order
             FROM catalog_games ORDER BY sort_order",
        )?;
        let games = stmt
            .query_map([], |row| {
                Ok(CatalogGame {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    alt_titles: parse_json_vec!(row.get::<_, String>(2)?, Vec::new()),
                    release_year: row.get(3)?,
                    release_label: row.get(4)?,
                    universe: row.get(5)?,
                    generation: row.get(6)?,
                    genre: row.get(7)?,
                    developer: row.get(8)?,
                    publisher: row.get(9)?,
                    short_description: row.get(10)?,
                    long_description: row.get(11)?,
                    original_platforms: parse_json_vec!(row.get::<_, String>(12)?, Vec::new()),
                    pc_support: row.get(13)?,
                    pc_notes: row.get(14)?,
                    launch_notes: row.get(15)?,
                    steam_app_ids: parse_json_vec!(row.get::<_, String>(16)?, Vec::new()),
                    exe_names: parse_json_vec!(row.get::<_, String>(17)?, Vec::new()),
                    folder_names: parse_json_vec!(row.get::<_, String>(18)?, Vec::new()),
                    online_multiplayer: row.get::<_, i64>(19)? != 0,
                    sort_order: row.get(20)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(games)
    }

    pub fn update(&self, game: &CatalogGame) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE catalog_games SET
                title = ?, alt_titles = ?, release_year = ?, release_label = ?,
                universe = ?, generation = ?, genre = ?, developer = ?, publisher = ?,
                short_description = ?, long_description = ?, original_platforms = ?,
                pc_support = ?, pc_notes = ?, launch_notes = ?, steam_app_ids = ?,
                exe_names = ?, folder_names = ?, online_multiplayer = ?, sort_order = ?
             WHERE id = ?"#,
            params![
                game.title,
                json_vec!(&game.alt_titles),
                game.release_year,
                game.release_label,
                game.universe,
                game.generation,
                game.genre,
                game.developer,
                game.publisher,
                game.short_description,
                game.long_description,
                json_vec!(&game.original_platforms),
                game.pc_support,
                game.pc_notes,
                game.launch_notes,
                json_vec!(&game.steam_app_ids),
                json_vec!(&game.exe_names),
                json_vec!(&game.folder_names),
                game.online_multiplayer as i64,
                game.sort_order,
                game.id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM catalog_games WHERE id = ?", params![id])?;
        Ok(())
    }
}

pub struct InstallationRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> InstallationRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, inst: &Installation) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            r#"INSERT INTO installations (
                game_id, source, install_path, executable_path, working_directory,
                launch_method, runtime_path, prefix_path, steam_app_id,
                arguments_json, env_json, status, favorite, notes,
                artwork_path, compatibility_rating, user_modified, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                inst.game_id,
                inst.source,
                inst.install_path,
                inst.executable_path,
                inst.working_directory,
                inst.launch_method,
                inst.runtime_path,
                inst.prefix_path,
                inst.steam_app_id,
                json_vec!(&inst.arguments),
                json_vec!(&inst.env),
                inst.status,
                inst.favorite as i64,
                inst.notes,
                inst.artwork_path,
                inst.compatibility_rating,
                inst.user_modified as i64,
                now,
                now,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<Installation>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, source, install_path, executable_path, working_directory,
                    launch_method, runtime_path, prefix_path, steam_app_id,
                    arguments_json, env_json, status, favorite, notes,
                    artwork_path, compatibility_rating, user_modified, created_at, updated_at
             FROM installations WHERE id = ?",
        )?;
        let inst = stmt
            .query_row(params![id], |row| {
                Ok(Installation {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    source: row.get(2)?,
                    install_path: row.get(3)?,
                    executable_path: row.get(4)?,
                    working_directory: row.get(5)?,
                    launch_method: row.get(6)?,
                    runtime_path: row.get(7)?,
                    prefix_path: row.get(8)?,
                    steam_app_id: row.get(9)?,
                    arguments: parse_json_vec!(row.get::<_, String>(10)?, Vec::new()),
                    env: parse_json_vec!(row.get::<_, String>(11)?, Vec::new()),
                    status: row.get(12)?,
                    favorite: row.get::<_, i64>(13)? != 0,
                    notes: row.get(14)?,
                    artwork_path: row.get(15)?,
                    compatibility_rating: row.get(16)?,
                    user_modified: row.get::<_, i64>(17)? != 0,
                    created_at: row.get(18)?,
                    updated_at: row.get(19)?,
                })
            })
            .optional()?;
        Ok(inst)
    }

    pub fn list_by_game(&self, game_id: &str) -> CoreResult<Vec<Installation>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, source, install_path, executable_path, working_directory,
                    launch_method, runtime_path, prefix_path, steam_app_id,
                    arguments_json, env_json, status, favorite, notes,
                    artwork_path, compatibility_rating, user_modified, created_at, updated_at
             FROM installations WHERE game_id = ? ORDER BY created_at DESC",
        )?;
        let insts = stmt
            .query_map(params![game_id], |row| {
                Ok(Installation {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    source: row.get(2)?,
                    install_path: row.get(3)?,
                    executable_path: row.get(4)?,
                    working_directory: row.get(5)?,
                    launch_method: row.get(6)?,
                    runtime_path: row.get(7)?,
                    prefix_path: row.get(8)?,
                    steam_app_id: row.get(9)?,
                    arguments: parse_json_vec!(row.get::<_, String>(10)?, Vec::new()),
                    env: parse_json_vec!(row.get::<_, String>(11)?, Vec::new()),
                    status: row.get(12)?,
                    favorite: row.get::<_, i64>(13)? != 0,
                    notes: row.get(14)?,
                    artwork_path: row.get(15)?,
                    compatibility_rating: row.get(16)?,
                    user_modified: row.get::<_, i64>(17)? != 0,
                    created_at: row.get(18)?,
                    updated_at: row.get(19)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(insts)
    }

    pub fn list_all(&self) -> CoreResult<Vec<Installation>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, source, install_path, executable_path, working_directory,
                    launch_method, runtime_path, prefix_path, steam_app_id,
                    arguments_json, env_json, status, favorite, notes,
                    artwork_path, compatibility_rating, user_modified, created_at, updated_at
             FROM installations ORDER BY created_at DESC",
        )?;
        let insts = stmt
            .query_map([], |row| {
                Ok(Installation {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    source: row.get(2)?,
                    install_path: row.get(3)?,
                    executable_path: row.get(4)?,
                    working_directory: row.get(5)?,
                    launch_method: row.get(6)?,
                    runtime_path: row.get(7)?,
                    prefix_path: row.get(8)?,
                    steam_app_id: row.get(9)?,
                    arguments: parse_json_vec!(row.get::<_, String>(10)?, Vec::new()),
                    env: parse_json_vec!(row.get::<_, String>(11)?, Vec::new()),
                    status: row.get(12)?,
                    favorite: row.get::<_, i64>(13)? != 0,
                    notes: row.get(14)?,
                    artwork_path: row.get(15)?,
                    compatibility_rating: row.get(16)?,
                    user_modified: row.get::<_, i64>(17)? != 0,
                    created_at: row.get(18)?,
                    updated_at: row.get(19)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(insts)
    }

    pub fn update(&self, inst: &Installation) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE installations SET
                game_id = ?, source = ?, install_path = ?, executable_path = ?,
                working_directory = ?, launch_method = ?, runtime_path = ?,
                prefix_path = ?, steam_app_id = ?, arguments_json = ?, env_json = ?,
                status = ?, favorite = ?, notes = ?, artwork_path = ?,
                compatibility_rating = ?, user_modified = ?, updated_at = ?
             WHERE id = ?"#,
            params![
                inst.game_id,
                inst.source,
                inst.install_path,
                inst.executable_path,
                inst.working_directory,
                inst.launch_method,
                inst.runtime_path,
                inst.prefix_path,
                inst.steam_app_id,
                json_vec!(&inst.arguments),
                json_vec!(&inst.env),
                inst.status,
                inst.favorite as i64,
                inst.notes,
                inst.artwork_path,
                inst.compatibility_rating,
                inst.user_modified as i64,
                now_iso(),
                inst.id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM installations WHERE id = ?", params![id])?;
        Ok(())
    }
}

pub struct LaunchSessionRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> LaunchSessionRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, session: &LaunchSession) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO launch_sessions (
                installation_id, game_id, game_title, started_at, ended_at, exit_code,
                pid, executable_path, launch_method, runtime_path, success, error, running, log_excerpt
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                session.installation_id,
                session.game_id,
                session.game_title,
                session.started_at,
                session.ended_at,
                session.exit_code,
                session.pid,
                session.executable_path,
                session.launch_method,
                session.runtime_path,
                session.success.map(|b| b as i64),
                session.error,
                session.running as i64,
                session.error.as_deref().unwrap_or(""),
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<LaunchSession>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, installation_id, game_id, game_title, started_at, ended_at,
                    exit_code, pid, executable_path, launch_method, runtime_path, success, error, running
             FROM launch_sessions WHERE id = ?"
        )?;
        let session = stmt
            .query_row(params![id], |row| {
                Ok(LaunchSession {
                    id: row.get(0)?,
                    installation_id: row.get(1)?,
                    game_id: row.get(2)?,
                    game_title: row.get(3)?,
                    started_at: row.get(4)?,
                    ended_at: row.get(5)?,
                    exit_code: row.get(6)?,
                    pid: row.get(7)?,
                    executable_path: row.get(8)?,
                    launch_method: row.get(9)?,
                    runtime_path: row.get(10)?,
                    success: row.get::<_, Option<i64>>(11)?.map(|v| v != 0),
                    error: row.get(12)?,
                    running: row.get(13)?,
                })
            })
            .optional()?;
        Ok(session)
    }

    pub fn list_by_game(&self, game_id: &str, limit: usize) -> CoreResult<Vec<LaunchSession>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, installation_id, game_id, game_title, started_at, ended_at,
                    exit_code, pid, executable_path, launch_method, runtime_path, success, error, running
             FROM launch_sessions WHERE game_id = ? ORDER BY started_at DESC LIMIT ?"
        )?;
        let sessions = stmt
            .query_map(params![game_id, limit as i64], |row| {
                Ok(LaunchSession {
                    id: row.get(0)?,
                    installation_id: row.get(1)?,
                    game_id: row.get(2)?,
                    game_title: row.get(3)?,
                    started_at: row.get(4)?,
                    ended_at: row.get(5)?,
                    exit_code: row.get(6)?,
                    pid: row.get(7)?,
                    executable_path: row.get(8)?,
                    launch_method: row.get(9)?,
                    runtime_path: row.get(10)?,
                    success: row.get::<_, Option<i64>>(11)?.map(|v| v != 0),
                    error: row.get(12)?,
                    running: row.get(13)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(sessions)
    }

    pub fn update(&self, session: &LaunchSession) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE launch_sessions SET
                installation_id = ?, game_id = ?, game_title = ?, started_at = ?,
                ended_at = ?, exit_code = ?, pid = ?, executable_path = ?,
                launch_method = ?, runtime_path = ?, success = ?, error = ?, running = ?
             WHERE id = ?"#,
            params![
                session.installation_id,
                session.game_id,
                session.game_title,
                session.started_at,
                session.ended_at,
                session.exit_code,
                session.pid,
                session.executable_path,
                session.launch_method,
                session.runtime_path,
                session.success.map(|b| b as i64),
                session.error,
                session.running as i64,
                session.id,
            ],
        )?;
        Ok(())
    }
}

pub struct CompatProfileRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> CompatProfileRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, profile: &CompatProfile) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            r#"INSERT INTO compatibility_profiles (
                game_id, installation_id, name, os, launch_method, runtime_path, prefix_path,
                arguments_json, env_json, graphics_api, use_dxvk, use_vkd3d,
                rating, notes, is_active, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                profile.game_id,
                profile.installation_id,
                profile.name,
                profile.os,
                profile.launch_method,
                profile.runtime_path,
                profile.prefix_path,
                json_vec!(&profile.arguments),
                json_vec!(&profile.env),
                profile.graphics_api,
                profile.use_dxvk as i64,
                profile.use_vkd3d as i64,
                profile.rating,
                profile.notes,
                profile.is_active as i64,
                now,
                now,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<CompatProfile>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, installation_id, name, os, launch_method, runtime_path,
                    prefix_path, arguments_json, env_json, graphics_api, use_dxvk, use_vkd3d,
                    rating, notes, is_active, created_at, updated_at
             FROM compatibility_profiles WHERE id = ?",
        )?;
        let profile = stmt
            .query_row(params![id], |row| {
                Ok(CompatProfile {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    installation_id: row.get(2)?,
                    name: row.get(3)?,
                    os: row.get(4)?,
                    launch_method: row.get(5)?,
                    runtime_path: row.get(6)?,
                    prefix_path: row.get(7)?,
                    arguments: parse_json_vec!(row.get::<_, String>(8)?, Vec::new()),
                    env: parse_json_vec!(row.get::<_, String>(9)?, Vec::new()),
                    graphics_api: row.get(10)?,
                    use_dxvk: row.get::<_, i64>(11)? != 0,
                    use_vkd3d: row.get::<_, i64>(12)? != 0,
                    rating: row.get(13)?,
                    notes: row.get(14)?,
                    is_active: row.get::<_, i64>(15)? != 0,
                    created_at: row.get(16)?,
                    updated_at: row.get(17)?,
                })
            })
            .optional()?;
        Ok(profile)
    }

    pub fn list_by_game(&self, game_id: &str) -> CoreResult<Vec<CompatProfile>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, installation_id, name, os, launch_method, runtime_path,
                    prefix_path, arguments_json, env_json, graphics_api, use_dxvk, use_vkd3d,
                    rating, notes, is_active, created_at, updated_at
             FROM compatibility_profiles WHERE game_id = ? ORDER BY is_active DESC, created_at DESC"
        )?;
        let profiles = stmt
            .query_map(params![game_id], |row| {
                Ok(CompatProfile {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    installation_id: row.get(2)?,
                    name: row.get(3)?,
                    os: row.get(4)?,
                    launch_method: row.get(5)?,
                    runtime_path: row.get(6)?,
                    prefix_path: row.get(7)?,
                    arguments: parse_json_vec!(row.get::<_, String>(8)?, Vec::new()),
                    env: parse_json_vec!(row.get::<_, String>(9)?, Vec::new()),
                    graphics_api: row.get(10)?,
                    use_dxvk: row.get::<_, i64>(11)? != 0,
                    use_vkd3d: row.get::<_, i64>(12)? != 0,
                    rating: row.get(13)?,
                    notes: row.get(14)?,
                    is_active: row.get::<_, i64>(15)? != 0,
                    created_at: row.get(16)?,
                    updated_at: row.get(17)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(profiles)
    }

    pub fn update(&self, profile: &CompatProfile) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE compatibility_profiles SET
                game_id = ?, installation_id = ?, name = ?, os = ?, launch_method = ?,
                runtime_path = ?, prefix_path = ?, arguments_json = ?, env_json = ?,
                graphics_api = ?, use_dxvk = ?, use_vkd3d = ?, rating = ?, notes = ?,
                is_active = ?, updated_at = ?
             WHERE id = ?"#,
            params![
                profile.game_id,
                profile.installation_id,
                profile.name,
                profile.os,
                profile.launch_method,
                profile.runtime_path,
                profile.prefix_path,
                json_vec!(&profile.arguments),
                json_vec!(&profile.env),
                profile.graphics_api,
                profile.use_dxvk as i64,
                profile.use_vkd3d as i64,
                profile.rating,
                profile.notes,
                profile.is_active as i64,
                now_iso(),
                profile.id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM compatibility_profiles WHERE id = ?",
            params![id],
        )?;
        Ok(())
    }
}

pub struct PerformanceProfileRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> PerformanceProfileRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, profile: &PerformanceProfile) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            r#"INSERT INTO performance_profiles (
                game_id, name, resolution, window_mode, vsync, fps_limit,
                env_json, arguments_json, use_mangohud, notes, is_active, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                profile.game_id,
                profile.name,
                profile.resolution,
                profile.window_mode,
                profile.vsync,
                profile.fps_limit,
                json_vec!(&profile.env),
                json_vec!(&profile.arguments),
                profile.use_mangohud as i64,
                profile.notes,
                profile.is_active as i64,
                now,
                now,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<PerformanceProfile>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, name, resolution, window_mode, vsync, fps_limit,
                    env_json, arguments_json, use_mangohud, notes, is_active, created_at, updated_at
             FROM performance_profiles WHERE id = ?",
        )?;
        let profile = stmt
            .query_row(params![id], |row| {
                Ok(PerformanceProfile {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    name: row.get(2)?,
                    resolution: row.get(3)?,
                    window_mode: row.get(4)?,
                    vsync: row.get(5)?,
                    fps_limit: row.get(6)?,
                    env: parse_json_vec!(row.get::<_, String>(7)?, Vec::new()),
                    arguments: parse_json_vec!(row.get::<_, String>(8)?, Vec::new()),
                    use_mangohud: row.get::<_, i64>(9)? != 0,
                    notes: row.get(10)?,
                    is_active: row.get::<_, i64>(11)? != 0,
                    created_at: row.get(12)?,
                    updated_at: row.get(13)?,
                })
            })
            .optional()?;
        Ok(profile)
    }

    pub fn list_by_game(&self, game_id: &str) -> CoreResult<Vec<PerformanceProfile>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, name, resolution, window_mode, vsync, fps_limit,
                    env_json, arguments_json, use_mangohud, notes, is_active, created_at, updated_at
             FROM performance_profiles WHERE game_id = ? ORDER BY is_active DESC, created_at DESC",
        )?;
        let profiles = stmt
            .query_map(params![game_id], |row| {
                Ok(PerformanceProfile {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    name: row.get(2)?,
                    resolution: row.get(3)?,
                    window_mode: row.get(4)?,
                    vsync: row.get(5)?,
                    fps_limit: row.get(6)?,
                    env: parse_json_vec!(row.get::<_, String>(7)?, Vec::new()),
                    arguments: parse_json_vec!(row.get::<_, String>(8)?, Vec::new()),
                    use_mangohud: row.get::<_, i64>(9)? != 0,
                    notes: row.get(10)?,
                    is_active: row.get::<_, i64>(11)? != 0,
                    created_at: row.get(12)?,
                    updated_at: row.get(13)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(profiles)
    }

    pub fn update(&self, profile: &PerformanceProfile) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE performance_profiles SET
                game_id = ?, name = ?, resolution = ?, window_mode = ?, vsync = ?,
                fps_limit = ?, env_json = ?, arguments_json = ?, use_mangohud = ?,
                notes = ?, is_active = ?, updated_at = ?
             WHERE id = ?"#,
            params![
                profile.game_id,
                profile.name,
                profile.resolution,
                profile.window_mode,
                profile.vsync,
                profile.fps_limit,
                json_vec!(&profile.env),
                json_vec!(&profile.arguments),
                profile.use_mangohud as i64,
                profile.notes,
                profile.is_active as i64,
                now_iso(),
                profile.id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM performance_profiles WHERE id = ?", params![id])?;
        Ok(())
    }
}

pub struct SaveBackupRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> SaveBackupRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, backup: &SaveBackup) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO save_backups (
                game_id, label, note, directory, file_count, bytes, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?)"#,
            params![
                backup.game_id,
                backup.label,
                backup.note,
                backup.directory,
                backup.file_count,
                backup.bytes,
                backup.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<SaveBackup>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, label, note, directory, file_count, bytes, created_at
             FROM save_backups WHERE id = ?",
        )?;
        let backup = stmt
            .query_row(params![id], |row| {
                Ok(SaveBackup {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    label: row.get(2)?,
                    note: row.get(3)?,
                    directory: row.get(4)?,
                    file_count: row.get(5)?,
                    bytes: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })
            .optional()?;
        Ok(backup)
    }

    pub fn list_by_game(&self, game_id: &str) -> CoreResult<Vec<SaveBackup>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, label, note, directory, file_count, bytes, created_at
             FROM save_backups WHERE game_id = ? ORDER BY created_at DESC",
        )?;
        let backups = stmt
            .query_map(params![game_id], |row| {
                Ok(SaveBackup {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    label: row.get(2)?,
                    note: row.get(3)?,
                    directory: row.get(4)?,
                    file_count: row.get(5)?,
                    bytes: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(backups)
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM save_backups WHERE id = ?", params![id])?;
        Ok(())
    }
}

pub struct ModRecordRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModRecordRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, mod_record: &ModRecord) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            r#"INSERT INTO mods (
                game_id, name, version, notes, source_path, stored_path,
                enabled, executable_warning, online_ack, installed_files_json,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                mod_record.game_id,
                mod_record.name,
                mod_record.version,
                mod_record.notes,
                mod_record.source_path,
                mod_record.stored_path,
                mod_record.enabled as i64,
                mod_record.executable_warning as i64,
                mod_record.online_ack as i64,
                json_vec!(&mod_record.installed_files),
                now,
                now,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<ModRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, name, version, notes, source_path, stored_path,
                    enabled, executable_warning, online_ack, installed_files_json,
                    created_at, updated_at
             FROM mods WHERE id = ?",
        )?;
        let mod_record = stmt
            .query_row(params![id], |row| {
                Ok(ModRecord {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    name: row.get(2)?,
                    version: row.get(3)?,
                    notes: row.get(4)?,
                    source_path: row.get(5)?,
                    stored_path: row.get(6)?,
                    enabled: row.get::<_, i64>(7)? != 0,
                    executable_warning: row.get::<_, i64>(8)? != 0,
                    online_ack: row.get::<_, i64>(9)? != 0,
                    installed_files: parse_json_vec!(row.get::<_, String>(10)?, Vec::new()),
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                })
            })
            .optional()?;
        Ok(mod_record)
    }

    pub fn list_by_game(&self, game_id: &str) -> CoreResult<Vec<ModRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, name, version, notes, source_path, stored_path,
                    enabled, executable_warning, online_ack, installed_files_json,
                    created_at, updated_at
             FROM mods WHERE game_id = ? ORDER BY created_at DESC",
        )?;
        let mods = stmt
            .query_map(params![game_id], |row| {
                Ok(ModRecord {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    name: row.get(2)?,
                    version: row.get(3)?,
                    notes: row.get(4)?,
                    source_path: row.get(5)?,
                    stored_path: row.get(6)?,
                    enabled: row.get::<_, i64>(7)? != 0,
                    executable_warning: row.get::<_, i64>(8)? != 0,
                    online_ack: row.get::<_, i64>(9)? != 0,
                    installed_files: parse_json_vec!(row.get::<_, String>(10)?, Vec::new()),
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(mods)
    }

    pub fn update(&self, mod_record: &ModRecord) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE mods SET
                game_id = ?, name = ?, version = ?, notes = ?, source_path = ?,
                stored_path = ?, enabled = ?, executable_warning = ?, online_ack = ?,
                installed_files_json = ?, updated_at = ?
             WHERE id = ?"#,
            params![
                mod_record.game_id,
                mod_record.name,
                mod_record.version,
                mod_record.notes,
                mod_record.source_path,
                mod_record.stored_path,
                mod_record.enabled as i64,
                mod_record.executable_warning as i64,
                mod_record.online_ack as i64,
                json_vec!(&mod_record.installed_files),
                now_iso(),
                mod_record.id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM mods WHERE id = ?", params![id])?;
        Ok(())
    }
}

pub struct ModCatalogRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModCatalogRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, entry: &ModCatalogEntry) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO mod_catalog (
                id, name, description, author, version, category, supported_games,
                supported_versions, preview_image, source_url, download_url,
                dependencies, tags, file_size_bytes, file_hash, is_official,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                entry.id,
                entry.name,
                entry.description,
                entry.author,
                entry.version,
                entry.category,
                json_vec!(&entry.supported_games),
                entry.supported_versions,
                entry.preview_image,
                entry.source_url,
                entry.download_url,
                json_vec!(&entry.dependencies),
                json_vec!(&entry.tags),
                entry.file_size_bytes,
                entry.file_hash,
                entry.is_official as i64,
                entry.created_at,
                entry.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get(&self, id: &str) -> CoreResult<Option<ModCatalogEntry>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, description, author, version, category, supported_games,
                    supported_versions, preview_image, source_url, download_url,
                    dependencies, tags, file_size_bytes, file_hash, is_official,
                    created_at, updated_at
             FROM mod_catalog WHERE id = ?",
        )?;
        let entry = stmt
            .query_row(params![id], |row| {
                Ok(ModCatalogEntry {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    author: row.get(3)?,
                    version: row.get(4)?,
                    category: row.get(5)?,
                    supported_games: parse_json_vec!(row.get::<_, String>(6)?, Vec::new()),
                    supported_versions: row.get(7)?,
                    preview_image: row.get(8)?,
                    source_url: row.get(9)?,
                    download_url: row.get(10)?,
                    dependencies: parse_json_vec!(row.get::<_, String>(11)?, Vec::new()),
                    tags: parse_json_vec!(row.get::<_, String>(12)?, Vec::new()),
                    file_size_bytes: row.get(13)?,
                    file_hash: row.get(14)?,
                    is_official: row.get::<_, i64>(15)? != 0,
                    created_at: row.get(16)?,
                    updated_at: row.get(17)?,
                })
            })
            .optional()?;
        Ok(entry)
    }

    pub fn list(&self, filters: Option<&ModCatalogFilters>) -> CoreResult<Vec<ModCatalogEntry>> {
        let conn = self.conn.lock().unwrap();
        let mut query = String::from(
            "SELECT id, name, description, author, version, category, supported_games,
                    supported_versions, preview_image, source_url, download_url,
                    dependencies, tags, file_size_bytes, file_hash, is_official,
                    created_at, updated_at
             FROM mod_catalog WHERE 1=1",
        );
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(f) = filters {
            if let Some(ref game_id) = f.game_id {
                query.push_str(" AND json_each.value = ?");
                params_vec.push(Box::new(game_id.clone()));
            }
            if let Some(ref category) = f.category {
                query.push_str(" AND category = ?");
                params_vec.push(Box::new(category.clone()));
            }
            if let Some(ref author) = f.author {
                query.push_str(" AND author = ?");
                params_vec.push(Box::new(author.clone()));
            }
            if let Some(ref search) = f.search {
                query.push_str(" AND (name LIKE ? OR description LIKE ? OR author LIKE ?)");
                let search_term = format!("%{}%", search);
                params_vec.push(Box::new(search_term.clone()));
                params_vec.push(Box::new(search_term.clone()));
                params_vec.push(Box::new(search_term));
            }
            if f.official_only {
                query.push_str(" AND is_official = 1");
            }
        }

        query.push_str(" ORDER BY created_at DESC");

        let mut stmt = conn.prepare(&query)?;
        let params_slice: Vec<&dyn rusqlite::ToSql> =
            params_vec.iter().map(|b| b.as_ref()).collect();
        let entries = stmt
            .query_map(params_slice.as_slice(), |row| {
                Ok(ModCatalogEntry {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    author: row.get(3)?,
                    version: row.get(4)?,
                    category: row.get(5)?,
                    supported_games: parse_json_vec!(row.get::<_, String>(6)?, Vec::new()),
                    supported_versions: row.get(7)?,
                    preview_image: row.get(8)?,
                    source_url: row.get(9)?,
                    download_url: row.get(10)?,
                    dependencies: parse_json_vec!(row.get::<_, String>(11)?, Vec::new()),
                    tags: parse_json_vec!(row.get::<_, String>(12)?, Vec::new()),
                    file_size_bytes: row.get(13)?,
                    file_hash: row.get(14)?,
                    is_official: row.get::<_, i64>(15)? != 0,
                    created_at: row.get(16)?,
                    updated_at: row.get(17)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    pub fn list_by_game(&self, game_id: &str) -> CoreResult<Vec<ModCatalogEntry>> {
        let filters = ModCatalogFilters {
            game_id: Some(game_id.to_string()),
            category: None,
            author: None,
            search: None,
            installed_only: false,
            official_only: false,
        };
        self.list(Some(&filters))
    }

    pub fn list_categories(&self) -> CoreResult<Vec<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT DISTINCT category FROM mod_catalog ORDER BY category")?;
        let categories = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(categories)
    }

    pub fn update(&self, entry: &ModCatalogEntry) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE mod_catalog SET
                name = ?, description = ?, author = ?, version = ?, category = ?,
                supported_games = ?, supported_versions = ?, preview_image = ?,
                source_url = ?, download_url = ?, dependencies = ?, tags = ?,
                file_size_bytes = ?, file_hash = ?, is_official = ?, updated_at = ?
             WHERE id = ?"#,
            params![
                entry.name,
                entry.description,
                entry.author,
                entry.version,
                entry.category,
                json_vec!(&entry.supported_games),
                entry.supported_versions,
                entry.preview_image,
                entry.source_url,
                entry.download_url,
                json_vec!(&entry.dependencies),
                json_vec!(&entry.tags),
                entry.file_size_bytes,
                entry.file_hash,
                entry.is_official as i64,
                entry.updated_at,
                entry.id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM mod_catalog WHERE id = ?", params![id])?;
        Ok(())
    }

    pub fn count(&self) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        let count: i64 =
            conn.query_row("SELECT COUNT(*) FROM mod_catalog", [], |row| row.get(0))?;
        Ok(count)
    }
}

pub struct ModProfileRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModProfileRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, profile: &ModProfile) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            r#"INSERT INTO mod_profiles (
                game_id, installation_id, name, description, is_default, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?)"#,
            params![
                profile.game_id,
                profile.installation_id,
                profile.name,
                profile.description,
                profile.is_default as i64,
                now,
                now,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<ModProfile>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, installation_id, name, description, is_default, created_at, updated_at
             FROM mod_profiles WHERE id = ?",
        )?;
        let profile = stmt
            .query_row(params![id], |row| {
                Ok(ModProfile {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    installation_id: row.get(2)?,
                    name: row.get(3)?,
                    description: row.get(4)?,
                    is_default: row.get::<_, i64>(5)? != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            })
            .optional()?;
        Ok(profile)
    }

    pub fn list_by_installation(&self, installation_id: i64) -> CoreResult<Vec<ModProfile>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, installation_id, name, description, is_default, created_at, updated_at
             FROM mod_profiles WHERE installation_id = ? ORDER BY is_default DESC, name ASC",
        )?;
        let profiles = stmt
            .query_map(params![installation_id], |row| {
                Ok(ModProfile {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    installation_id: row.get(2)?,
                    name: row.get(3)?,
                    description: row.get(4)?,
                    is_default: row.get::<_, i64>(5)? != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(profiles)
    }

    pub fn list_by_game(&self, game_id: &str) -> CoreResult<Vec<ModProfile>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, installation_id, name, description, is_default, created_at, updated_at
             FROM mod_profiles WHERE game_id = ? ORDER BY is_default DESC, name ASC",
        )?;
        let profiles = stmt
            .query_map(params![game_id], |row| {
                Ok(ModProfile {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    installation_id: row.get(2)?,
                    name: row.get(3)?,
                    description: row.get(4)?,
                    is_default: row.get::<_, i64>(5)? != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(profiles)
    }

    pub fn get_default(&self, installation_id: i64) -> CoreResult<Option<ModProfile>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, game_id, installation_id, name, description, is_default, created_at, updated_at
             FROM mod_profiles WHERE installation_id = ? AND is_default = 1 LIMIT 1",
        )?;
        let profile = stmt
            .query_row(params![installation_id], |row| {
                Ok(ModProfile {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    installation_id: row.get(2)?,
                    name: row.get(3)?,
                    description: row.get(4)?,
                    is_default: row.get::<_, i64>(5)? != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            })
            .optional()?;
        Ok(profile)
    }

    pub fn update(&self, profile: &ModProfile) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE mod_profiles SET
                game_id = ?, installation_id = ?, name = ?, description = ?,
                is_default = ?, updated_at = ?
             WHERE id = ?"#,
            params![
                profile.game_id,
                profile.installation_id,
                profile.name,
                profile.description,
                profile.is_default as i64,
                now_iso(),
                profile.id,
            ],
        )?;
        Ok(())
    }

    pub fn set_default(&self, installation_id: i64, profile_id: i64) -> CoreResult<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        tx.execute(
            "UPDATE mod_profiles SET is_default = 0 WHERE installation_id = ?",
            params![installation_id],
        )?;
        tx.execute(
            "UPDATE mod_profiles SET is_default = 1, updated_at = ? WHERE id = ?",
            params![now_iso(), profile_id],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM mod_profiles WHERE id = ?", params![id])?;
        Ok(())
    }
}

pub struct ModProfileEntryRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModProfileEntryRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, entry: &ModProfileEntry) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO mod_profile_entries (
                profile_id, mod_record_id, enabled, load_order, created_at
            ) VALUES (?, ?, ?, ?, ?)"#,
            params![
                entry.profile_id,
                entry.mod_record_id,
                entry.enabled as i64,
                entry.load_order,
                entry.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_by_profile(&self, profile_id: i64) -> CoreResult<Vec<ModProfileEntry>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, profile_id, mod_record_id, enabled, load_order, created_at
             FROM mod_profile_entries WHERE profile_id = ? ORDER BY load_order ASC",
        )?;
        let entries = stmt
            .query_map(params![profile_id], |row| {
                Ok(ModProfileEntry {
                    id: row.get(0)?,
                    profile_id: row.get(1)?,
                    mod_record_id: row.get(2)?,
                    enabled: row.get::<_, i64>(3)? != 0,
                    load_order: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    pub fn update(&self, entry: &ModProfileEntry) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"UPDATE mod_profile_entries SET
                enabled = ?, load_order = ?
             WHERE id = ?"#,
            params![entry.enabled as i64, entry.load_order, entry.id],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM mod_profile_entries WHERE id = ?", params![id])?;
        Ok(())
    }

    pub fn delete_by_profile(&self, profile_id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM mod_profile_entries WHERE profile_id = ?",
            params![profile_id],
        )?;
        Ok(())
    }

    pub fn bulk_insert(&self, entries: &[ModProfileEntry]) -> CoreResult<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        for entry in entries {
            tx.execute(
                r#"INSERT INTO mod_profile_entries (
                    profile_id, mod_record_id, enabled, load_order, created_at
                ) VALUES (?, ?, ?, ?, ?)"#,
                params![
                    entry.profile_id,
                    entry.mod_record_id,
                    entry.enabled as i64,
                    entry.load_order,
                    entry.created_at,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}

pub struct ModFileBackupRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModFileBackupRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, backup: &ModFileBackup) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO mod_file_backups (
                mod_record_id, original_path, backup_path, file_hash, file_size_bytes, created_at
            ) VALUES (?, ?, ?, ?, ?, ?)"#,
            params![
                backup.mod_record_id,
                backup.original_path,
                backup.backup_path,
                backup.file_hash,
                backup.file_size_bytes,
                backup.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_by_mod(&self, mod_record_id: i64) -> CoreResult<Vec<ModFileBackup>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, mod_record_id, original_path, backup_path, file_hash, file_size_bytes, created_at
             FROM mod_file_backups WHERE mod_record_id = ? ORDER BY created_at DESC",
        )?;
        let backups = stmt
            .query_map(params![mod_record_id], |row| {
                Ok(ModFileBackup {
                    id: row.get(0)?,
                    mod_record_id: row.get(1)?,
                    original_path: row.get(2)?,
                    backup_path: row.get(3)?,
                    file_hash: row.get(4)?,
                    file_size_bytes: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(backups)
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM mod_file_backups WHERE id = ?", params![id])?;
        Ok(())
    }

    pub fn delete_by_mod(&self, mod_record_id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM mod_file_backups WHERE mod_record_id = ?",
            params![mod_record_id],
        )?;
        Ok(())
    }
}

pub struct ModDependencyRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModDependencyRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, dep: &ModDependency) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO mod_dependencies (
                mod_record_id, required_mod_catalog_id, required_version, is_optional, created_at
            ) VALUES (?, ?, ?, ?, ?)"#,
            params![
                dep.mod_record_id,
                dep.required_mod_catalog_id,
                dep.required_version,
                dep.is_optional as i64,
                dep.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_by_mod(&self, mod_record_id: i64) -> CoreResult<Vec<ModDependency>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, mod_record_id, required_mod_catalog_id, required_version, is_optional, created_at
             FROM mod_dependencies WHERE mod_record_id = ?",
        )?;
        let deps = stmt
            .query_map(params![mod_record_id], |row| {
                Ok(ModDependency {
                    id: row.get(0)?,
                    mod_record_id: row.get(1)?,
                    required_mod_catalog_id: row.get(2)?,
                    required_version: row.get(3)?,
                    is_optional: row.get::<_, i64>(4)? != 0,
                    created_at: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(deps)
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM mod_dependencies WHERE id = ?", params![id])?;
        Ok(())
    }

    pub fn delete_by_mod(&self, mod_record_id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM mod_dependencies WHERE mod_record_id = ?",
            params![mod_record_id],
        )?;
        Ok(())
    }
}

pub struct ModConflictRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModConflictRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, conflict: &ModConflict) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO mod_conflicts (
                mod_record_id, conflicting_mod_record_id, conflict_type, description, severity, created_at
            ) VALUES (?, ?, ?, ?, ?, ?)"#,
            params![
                conflict.mod_record_id,
                conflict.conflicting_mod_record_id,
                conflict.conflict_type,
                conflict.description,
                conflict.severity,
                conflict.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_by_mod(&self, mod_record_id: i64) -> CoreResult<Vec<ModConflict>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, mod_record_id, conflicting_mod_record_id, conflict_type, description, severity, created_at
             FROM mod_conflicts WHERE mod_record_id = ?",
        )?;
        let conflicts = stmt
            .query_map(params![mod_record_id], |row| {
                Ok(ModConflict {
                    id: row.get(0)?,
                    mod_record_id: row.get(1)?,
                    conflicting_mod_record_id: row.get(2)?,
                    conflict_type: row.get(3)?,
                    description: row.get(4)?,
                    severity: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(conflicts)
    }

    pub fn list_all_for_game(&self, game_id: &str) -> CoreResult<Vec<ModConflict>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            r#"SELECT c.id, c.mod_record_id, c.conflicting_mod_record_id, c.conflict_type, c.description, c.severity, c.created_at
             FROM mod_conflicts c
             JOIN mods m ON c.mod_record_id = m.id
             WHERE m.game_id = ?"#,
        )?;
        let conflicts = stmt
            .query_map(params![game_id], |row| {
                Ok(ModConflict {
                    id: row.get(0)?,
                    mod_record_id: row.get(1)?,
                    conflicting_mod_record_id: row.get(2)?,
                    conflict_type: row.get(3)?,
                    description: row.get(4)?,
                    severity: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(conflicts)
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM mod_conflicts WHERE id = ?", params![id])?;
        Ok(())
    }

    pub fn delete_by_mod(&self, mod_record_id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM mod_conflicts WHERE mod_record_id = ?",
            params![mod_record_id],
        )?;
        Ok(())
    }
}

pub struct ModDownloadRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModDownloadRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, download: &ModDownload) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO mod_downloads (
                mod_catalog_id, game_id, installation_id, status, progress_percent,
                bytes_downloaded, total_bytes, error_message, destination_path,
                started_at, completed_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                download.mod_catalog_id,
                download.game_id,
                download.installation_id,
                download.status,
                download.progress_percent,
                download.bytes_downloaded,
                download.total_bytes,
                download.error_message,
                download.destination_path,
                download.started_at,
                download.completed_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<ModDownload>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, mod_catalog_id, game_id, installation_id, status, progress_percent,
                    bytes_downloaded, total_bytes, error_message, destination_path,
                    started_at, completed_at
             FROM mod_downloads WHERE id = ?",
        )?;
        let download = stmt
            .query_row(params![id], |row| {
                Ok(ModDownload {
                    id: row.get(0)?,
                    mod_catalog_id: row.get(1)?,
                    game_id: row.get(2)?,
                    installation_id: row.get(3)?,
                    status: row.get(4)?,
                    progress_percent: row.get(5)?,
                    bytes_downloaded: row.get(6)?,
                    total_bytes: row.get(7)?,
                    error_message: row.get(8)?,
                    destination_path: row.get(9)?,
                    started_at: row.get(10)?,
                    completed_at: row.get(11)?,
                })
            })
            .optional()?;
        Ok(download)
    }

    pub fn list_by_game(&self, game_id: &str, limit: usize) -> CoreResult<Vec<ModDownload>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, mod_catalog_id, game_id, installation_id, status, progress_percent,
                    bytes_downloaded, total_bytes, error_message, destination_path,
                    started_at, completed_at
             FROM mod_downloads WHERE game_id = ? ORDER BY started_at DESC LIMIT ?",
        )?;
        let downloads = stmt
            .query_map(params![game_id, limit as i64], |row| {
                Ok(ModDownload {
                    id: row.get(0)?,
                    mod_catalog_id: row.get(1)?,
                    game_id: row.get(2)?,
                    installation_id: row.get(3)?,
                    status: row.get(4)?,
                    progress_percent: row.get(5)?,
                    bytes_downloaded: row.get(6)?,
                    total_bytes: row.get(7)?,
                    error_message: row.get(8)?,
                    destination_path: row.get(9)?,
                    started_at: row.get(10)?,
                    completed_at: row.get(11)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(downloads)
    }

    pub fn update_status(
        &self,
        id: i64,
        status: &str,
        progress: Option<i32>,
        error: Option<&str>,
    ) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        let completed_at = if status == "completed" || status == "failed" || status == "cancelled" {
            Some(now_iso())
        } else {
            None
        };
        conn.execute(
            r#"UPDATE mod_downloads SET
                status = ?, progress_percent = ?, error_message = ?, completed_at = ?
             WHERE id = ?"#,
            params![status, progress, error, completed_at, id],
        )?;
        Ok(())
    }

    pub fn update_progress(&self, id: i64, progress: i32, bytes: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE mod_downloads SET progress_percent = ?, bytes_downloaded = ? WHERE id = ?",
            params![progress, bytes, id],
        )?;
        Ok(())
    }
}

pub struct NotificationRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> NotificationRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, notification: &AppNotification) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO notifications (level, title, body, created_at, read)
             VALUES (?, ?, ?, ?, ?)"#,
            params![
                notification.level,
                notification.title,
                notification.body,
                notification.created_at,
                notification.read as i64,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get(&self, id: i64) -> CoreResult<Option<AppNotification>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, level, title, body, created_at, read FROM notifications WHERE id = ?",
        )?;
        let notif = stmt
            .query_row(params![id], |row| {
                Ok(AppNotification {
                    id: row.get(0)?,
                    level: row.get(1)?,
                    title: row.get(2)?,
                    body: row.get(3)?,
                    created_at: row.get(4)?,
                    read: row.get::<_, i64>(5)? != 0,
                })
            })
            .optional()?;
        Ok(notif)
    }

    pub fn list_unread(&self) -> CoreResult<Vec<AppNotification>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, level, title, body, created_at, read FROM notifications WHERE read = 0 ORDER BY id DESC"
        )?;
        let notifs = stmt
            .query_map([], |row| {
                Ok(AppNotification {
                    id: row.get(0)?,
                    level: row.get(1)?,
                    title: row.get(2)?,
                    body: row.get(3)?,
                    created_at: row.get(4)?,
                    read: row.get::<_, i64>(5)? != 0,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(notifs)
    }

    pub fn list_all(&self, limit: usize) -> CoreResult<Vec<AppNotification>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, level, title, body, created_at, read FROM notifications ORDER BY id DESC LIMIT ?"
        )?;
        let notifs = stmt
            .query_map(params![limit as i64], |row| {
                Ok(AppNotification {
                    id: row.get(0)?,
                    level: row.get(1)?,
                    title: row.get(2)?,
                    body: row.get(3)?,
                    created_at: row.get(4)?,
                    read: row.get::<_, i64>(5)? != 0,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(notifs)
    }

    pub fn mark_read(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE notifications SET read = 1 WHERE id = ?",
            params![id],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM notifications WHERE id = ?", params![id])?;
        Ok(())
    }
}

pub struct SettingsRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> SettingsRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn get(&self, key: &str) -> CoreResult<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?")?;
        let value = stmt.query_row(params![key], |row| row.get(0)).optional()?;
        Ok(value)
    }

    pub fn set(&self, key: &str, value: &str) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO settings (key, value) VALUES (?, ?)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn delete(&self, key: &str) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM settings WHERE key = ?", params![key])?;
        Ok(())
    }

    pub fn list(&self) -> CoreResult<Vec<(String, String)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
        let pairs = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(pairs)
    }
}

pub struct ScanLocationRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ScanLocationRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, path: &str) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO scan_locations (path, enabled) VALUES (?, 1)",
            params![path],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list(&self) -> CoreResult<Vec<(i64, String, bool)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, path, enabled FROM scan_locations ORDER BY id")?;
        let locations = stmt
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get::<_, i64>(2)? != 0))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(locations)
    }

    pub fn set_enabled(&self, id: i64, enabled: bool) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE scan_locations SET enabled = ? WHERE id = ?",
            params![enabled as i64, id],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM scan_locations WHERE id = ?", params![id])?;
        Ok(())
    }
}

pub struct SaveLocationRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> SaveLocationRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn set(&self, game_id: &str, directory: &str) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO save_locations (game_id, directory, updated_at)
             VALUES (?, ?, ?)
             ON CONFLICT(game_id) DO UPDATE SET directory = excluded.directory, updated_at = excluded.updated_at"#,
            params![game_id, directory, now_iso()],
        )?;
        Ok(())
    }

    pub fn get(&self, game_id: &str) -> CoreResult<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT directory FROM save_locations WHERE game_id = ?")?;
        let dir = stmt
            .query_row(params![game_id], |row| row.get(0))
            .optional()?;
        Ok(dir)
    }

    pub fn delete(&self, game_id: &str) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM save_locations WHERE game_id = ?",
            params![game_id],
        )?;
        Ok(())
    }
}

pub struct ModTargetRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> ModTargetRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn set(&self, game_id: &str, directory: &str) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO mod_targets (game_id, directory)
             VALUES (?, ?)
             ON CONFLICT(game_id) DO UPDATE SET directory = excluded.directory"#,
            params![game_id, directory],
        )?;
        Ok(())
    }

    pub fn get(&self, game_id: &str) -> CoreResult<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT directory FROM mod_targets WHERE game_id = ?")?;
        let dir = stmt
            .query_row(params![game_id], |row| row.get(0))
            .optional()?;
        Ok(dir)
    }

    pub fn delete(&self, game_id: &str) -> CoreResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM mod_targets WHERE game_id = ?",
            params![game_id],
        )?;
        Ok(())
    }
}

pub struct DiagnosticEventRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> DiagnosticEventRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn insert(&self, event: &DiagnosticEvent) -> CoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"INSERT INTO diagnostic_events (action, game_id, runtime, exit_code, message, detail, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)"#,
            params![
                event.action,
                event.game_id,
                event.runtime,
                event.exit_code,
                event.message,
                event.detail,
                event.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_recent(&self, limit: usize) -> CoreResult<Vec<DiagnosticEvent>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, action, game_id, runtime, exit_code, message, detail, created_at
             FROM diagnostic_events ORDER BY created_at DESC LIMIT ?",
        )?;
        let events = stmt
            .query_map(params![limit as i64], |row| {
                Ok(DiagnosticEvent {
                    id: row.get(0)?,
                    action: row.get(1)?,
                    game_id: row.get(2)?,
                    runtime: row.get(3)?,
                    exit_code: row.get(4)?,
                    message: row.get(5)?,
                    detail: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(events)
    }
}

pub struct LibraryStatsRepo<'a> {
    conn: &'a Arc<Mutex<Connection>>,
}

impl<'a> LibraryStatsRepo<'a> {
    pub fn new(conn: &'a Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    pub fn get(&self) -> CoreResult<LibraryStats> {
        let conn = self.conn.lock().unwrap();

        let catalog_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM catalog_games", [], |row| row.get(0))?;

        let installed_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM installations", [], |row| row.get(0))?;

        let favorite_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM installations WHERE favorite = 1",
            [],
            |row| row.get(0),
        )?;

        let playtime_seconds: i64 = conn.query_row(
            "SELECT COALESCE(SUM(
                CAST(ROUND((julianday(ended_at) - julianday(started_at)) * 86400) AS INTEGER)
            ), 0) FROM launch_sessions WHERE ended_at IS NOT NULL",
            [],
            |row| row.get(0),
        )?;

        let recent_title: Option<String> = conn.query_row(
            "SELECT game_title FROM launch_sessions WHERE ended_at IS NOT NULL ORDER BY ended_at DESC LIMIT 1", [], |row| row.get(0)
        ).optional()?;

        let running_title: Option<String> = conn.query_row(
            "SELECT game_title FROM launch_sessions WHERE running = 1 ORDER BY started_at DESC LIMIT 1", [], |row| row.get(0)
        ).optional()?;

        Ok(LibraryStats {
            catalog_count,
            installed_count,
            favorite_count,
            playtime_seconds,
            recent_title,
            running_title,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn create_test_db() -> Database {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.db");
        Database::new(path).unwrap()
    }

    fn sample_game() -> CatalogGame {
        CatalogGame {
            id: "gta5".into(),
            title: "Grand Theft Auto V".into(),
            alt_titles: vec!["GTA 5".into(), "GTA V".into()],
            release_year: Some(2013),
            release_label: "Standard".into(),
            universe: "HD".into(),
            generation: "Gen 4".into(),
            genre: "Action-Adventure".into(),
            developer: "Rockstar North".into(),
            publisher: "Rockstar Games".into(),
            short_description: "Open world crime game".into(),
            long_description: "Long description here".into(),
            original_platforms: vec![
                "PS3".into(),
                "Xbox 360".into(),
                "PS4".into(),
                "Xbox One".into(),
                "PC".into(),
            ],
            pc_support: "native".into(),
            pc_notes: "Requires Social Club".into(),
            launch_notes: "Launch via launcher".into(),
            steam_app_ids: vec![271590],
            exe_names: vec!["GTA5.exe".into()],
            folder_names: vec!["Grand Theft Auto V".into()],
            online_multiplayer: true,
            sort_order: 1,
        }
    }

    fn sample_installation(game_id: &str) -> Installation {
        Installation {
            id: 0,
            game_id: game_id.into(),
            source: "steam".into(),
            install_path: Some("/games/gta5".into()),
            executable_path: Some("/games/gta5/GTA5.exe".into()),
            working_directory: Some("/games/gta5".into()),
            launch_method: "native".into(),
            runtime_path: None,
            prefix_path: None,
            steam_app_id: Some(271590),
            arguments: vec!["-windowed".into()],
            env: vec![EnvVar {
                key: "DXVK_HUD".into(),
                value: "1".into(),
            }],
            status: "installed".into(),
            favorite: true,
            notes: "Test install".into(),
            artwork_path: None,
            compatibility_rating: "gold".into(),
            user_modified: false,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    fn sample_compat_profile(game_id: &str) -> CompatProfile {
        CompatProfile {
            id: 0,
            game_id: game_id.into(),
            installation_id: None,
            name: "Default Wine".into(),
            os: "linux".into(),
            launch_method: "wine".into(),
            runtime_path: Some("/usr/bin/wine".into()),
            prefix_path: Some("/home/user/.wine".into()),
            arguments: vec!["-dx11".into()],
            env: vec![EnvVar {
                key: "VKD3D_CONFIG".into(),
                value: "dxr11".into(),
            }],
            graphics_api: Some("vulkan".into()),
            use_dxvk: true,
            use_vkd3d: true,
            rating: "gold".into(),
            notes: "Works well".into(),
            is_active: true,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    fn sample_performance_profile(game_id: &str) -> PerformanceProfile {
        PerformanceProfile {
            id: 0,
            game_id: game_id.into(),
            name: "High FPS".into(),
            resolution: Some("1920x1080".into()),
            window_mode: Some("borderless".into()),
            vsync: Some("off".into()),
            fps_limit: Some(144),
            env: vec![EnvVar {
                key: "MANGOHUD".into(),
                value: "1".into(),
            }],
            arguments: vec!["-novid".into()],
            use_mangohud: true,
            notes: "For competitive play".into(),
            is_active: true,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn test_database_creation_and_migrations() {
        let db = Database::in_memory().unwrap();
        let conn = db.connection();
        let conn = conn.lock().unwrap();

        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        assert!(tables.contains(&"catalog_games".into()));
        assert!(tables.contains(&"installations".into()));
        assert!(tables.contains(&"launch_sessions".into()));
        assert!(tables.contains(&"compatibility_profiles".into()));
        assert!(tables.contains(&"performance_profiles".into()));
        assert!(tables.contains(&"save_backups".into()));
        assert!(tables.contains(&"mods".into()));
        assert!(tables.contains(&"settings".into()));
        assert!(tables.contains(&"scan_locations".into()));
        assert!(tables.contains(&"notifications".into()));
        assert!(tables.contains(&"diagnostic_events".into()));
        assert!(tables.contains(&"save_locations".into()));
        assert!(tables.contains(&"mod_targets".into()));
        assert!(tables.contains(&"schema_migrations".into()));
    }

    #[test]
    fn test_database_file_creation() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.db");
        let db = Database::new(&path).unwrap();
        assert!(path.exists());
        drop(db);
        assert!(path.exists());
    }

    #[test]
    fn test_catalog_game_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = CatalogGameRepo::new(&conn);

        let game = sample_game();
        repo.insert(&game).unwrap();

        let fetched = repo.get("gta5").unwrap().unwrap();
        assert_eq!(fetched.id, "gta5");
        assert_eq!(fetched.title, "Grand Theft Auto V");
        assert_eq!(fetched.alt_titles, vec!["GTA 5", "GTA V"]);
        assert_eq!(fetched.release_year, Some(2013));
        assert_eq!(fetched.steam_app_ids, vec![271590]);
        assert_eq!(fetched.exe_names, vec!["GTA5.exe"]);

        let games = repo.list().unwrap();
        assert_eq!(games.len(), 1);

        let mut updated = fetched.clone();
        updated.title = "GTA V Updated".into();
        repo.update(&updated).unwrap();

        let fetched = repo.get("gta5").unwrap().unwrap();
        assert_eq!(fetched.title, "GTA V Updated");

        repo.delete("gta5").unwrap();
        assert!(repo.get("gta5").unwrap().is_none());
    }

    #[test]
    fn test_installation_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let game_repo = CatalogGameRepo::new(&conn);
        let inst_repo = InstallationRepo::new(&conn);

        game_repo.insert(&sample_game()).unwrap();

        let mut inst = sample_installation("gta5");
        let id = inst_repo.insert(&inst).unwrap();
        inst.id = id;

        let fetched = inst_repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.game_id, "gta5");
        assert_eq!(fetched.source, "steam");
        assert_eq!(fetched.executable_path, Some("/games/gta5/GTA5.exe".into()));
        assert_eq!(fetched.arguments, vec!["-windowed"]);
        assert_eq!(fetched.env.len(), 1);
        assert!(fetched.favorite);

        let insts = inst_repo.list_by_game("gta5").unwrap();
        assert_eq!(insts.len(), 1);

        let all_insts = inst_repo.list_all().unwrap();
        assert_eq!(all_insts.len(), 1);

        inst.notes = "Updated notes".into();
        inst_repo.update(&inst).unwrap();
        let fetched = inst_repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.notes, "Updated notes");

        inst_repo.delete(id).unwrap();
        assert!(inst_repo.get(id).unwrap().is_none());
    }

    #[test]
    fn test_launch_session_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = LaunchSessionRepo::new(&conn);

        let session = LaunchSession {
            id: 0,
            installation_id: None,
            game_id: "gta5".into(),
            game_title: "Grand Theft Auto V".into(),
            started_at: "2024-01-01T12:00:00Z".into(),
            ended_at: Some("2024-01-01T13:00:00Z".into()),
            exit_code: Some(0),
            pid: Some(1234),
            executable_path: Some("/games/gta5/GTA5.exe".into()),
            launch_method: "native".into(),
            runtime_path: None,
            success: Some(true),
            error: None,
            running: false,
        };

        let id = repo.insert(&session).unwrap();
        let fetched = repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.game_id, "gta5");
        assert_eq!(fetched.pid, Some(1234));
        assert_eq!(fetched.success, Some(true));

        let sessions = repo.list_by_game("gta5", 10).unwrap();
        assert_eq!(sessions.len(), 1);

        let mut running_session = session.clone();
        running_session.running = true;
        running_session.ended_at = None;
        running_session.exit_code = None;
        running_session.success = None;
        let id2 = repo.insert(&running_session).unwrap();

        let running = repo.list_by_game("gta5", 10).unwrap();
        assert_eq!(running.len(), 2);
        assert!(running.iter().any(|s| s.running));

        repo.update(&LaunchSession {
            id: id2,
            running: false,
            ended_at: Some("2024-01-01T14:00:00Z".into()),
            exit_code: Some(0),
            success: Some(true),
            ..running_session
        })
        .unwrap();
    }

    #[test]
    fn test_compat_profile_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = CompatProfileRepo::new(&conn);

        let profile = sample_compat_profile("gta5");
        let id = repo.insert(&profile).unwrap();

        let fetched = repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.name, "Default Wine");
        assert_eq!(fetched.os, "linux");
        assert_eq!(fetched.launch_method, "wine");
        assert!(fetched.use_dxvk);
        assert!(fetched.use_vkd3d);
        assert!(fetched.is_active);

        let profiles = repo.list_by_game("gta5").unwrap();
        assert_eq!(profiles.len(), 1);

        let mut updated = fetched.clone();
        updated.rating = "silver".into();
        repo.update(&updated).unwrap();
        let fetched = repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.rating, "silver");

        repo.delete(id).unwrap();
        assert!(repo.get(id).unwrap().is_none());
    }

    #[test]
    fn test_performance_profile_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = PerformanceProfileRepo::new(&conn);

        let profile = sample_performance_profile("gta5");
        let id = repo.insert(&profile).unwrap();

        let fetched = repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.name, "High FPS");
        assert_eq!(fetched.resolution, Some("1920x1080".into()));
        assert_eq!(fetched.fps_limit, Some(144));
        assert!(fetched.use_mangohud);
        assert!(fetched.is_active);

        let profiles = repo.list_by_game("gta5").unwrap();
        assert_eq!(profiles.len(), 1);

        repo.delete(id).unwrap();
        assert!(repo.get(id).unwrap().is_none());
    }

    #[test]
    fn test_save_backup_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = SaveBackupRepo::new(&conn);

        let backup = SaveBackup {
            id: 0,
            game_id: "gta5".into(),
            label: "Before modding".into(),
            note: "Clean save".into(),
            directory: "/home/user/.steam/steam/userdata/123/271590".into(),
            file_count: 42,
            bytes: 1024 * 1024 * 50,
            created_at: "2024-01-01T12:00:00Z".into(),
        };

        let id = repo.insert(&backup).unwrap();
        let fetched = repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.label, "Before modding");
        assert_eq!(fetched.file_count, 42);

        let backups = repo.list_by_game("gta5").unwrap();
        assert_eq!(backups.len(), 1);

        repo.delete(id).unwrap();
        assert!(repo.get(id).unwrap().is_none());
    }

    #[test]
    fn test_mod_record_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = ModRecordRepo::new(&conn);

        let mod_record = ModRecord {
            id: 0,
            game_id: "gta5".into(),
            name: "VisualV".into(),
            version: "1.2".into(),
            notes: "Graphics overhaul".into(),
            source_path: "/downloads/VisualV.zip".into(),
            stored_path: "/mods/gta5/VisualV".into(),
            enabled: true,
            executable_warning: false,
            online_ack: true,
            installed_files: vec!["common/data/visualsettings.dat".into()],
            created_at: String::new(),
            updated_at: String::new(),
        };

        let id = repo.insert(&mod_record).unwrap();
        let fetched = repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.name, "VisualV");
        assert_eq!(fetched.version, "1.2");
        assert!(fetched.enabled);
        assert!(!fetched.executable_warning);
        assert!(fetched.online_ack);
        assert_eq!(fetched.installed_files.len(), 1);

        let mods = repo.list_by_game("gta5").unwrap();
        assert_eq!(mods.len(), 1);

        let mut updated = fetched.clone();
        updated.enabled = false;
        repo.update(&updated).unwrap();
        let fetched = repo.get(id).unwrap().unwrap();
        assert!(!fetched.enabled);

        repo.delete(id).unwrap();
        assert!(repo.get(id).unwrap().is_none());
    }

    #[test]
    fn test_notification_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = NotificationRepo::new(&conn);

        let notif = AppNotification {
            id: 0,
            level: "info".into(),
            title: "Test".into(),
            body: "Test notification".into(),
            created_at: "2024-01-01T12:00:00Z".into(),
            read: false,
        };

        let id = repo.insert(&notif).unwrap();
        let fetched = repo.get(id).unwrap().unwrap();
        assert_eq!(fetched.level, "info");
        assert!(!fetched.read);

        let unread = repo.list_unread().unwrap();
        assert_eq!(unread.len(), 1);

        repo.mark_read(id).unwrap();
        let fetched = repo.get(id).unwrap().unwrap();
        assert!(fetched.read);

        let unread = repo.list_unread().unwrap();
        assert_eq!(unread.len(), 0);

        repo.delete(id).unwrap();
        assert!(repo.get(id).unwrap().is_none());
    }

    #[test]
    fn test_settings_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = SettingsRepo::new(&conn);

        repo.set("theme", "dark").unwrap();
        let value = repo.get("theme").unwrap().unwrap();
        assert_eq!(value, "dark");

        repo.set("theme", "light").unwrap();
        let value = repo.get("theme").unwrap().unwrap();
        assert_eq!(value, "light");

        let all = repo.list().unwrap();
        assert!(all.iter().any(|(k, v)| k == "theme" && v == "light"));

        repo.delete("theme").unwrap();
        assert!(repo.get("theme").unwrap().is_none());
    }

    #[test]
    fn test_scan_location_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = ScanLocationRepo::new(&conn);

        let id = repo.insert("/games").unwrap();
        let locations = repo.list().unwrap();
        assert_eq!(locations.len(), 1);
        assert_eq!(locations[0].1, "/games");
        assert!(locations[0].2);

        repo.set_enabled(id, false).unwrap();
        let locations = repo.list().unwrap();
        assert!(!locations[0].2);

        repo.delete(id).unwrap();
        let locations = repo.list().unwrap();
        assert_eq!(locations.len(), 0);
    }

    #[test]
    fn test_save_location_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = SaveLocationRepo::new(&conn);

        repo.set("gta5", "/saves/gta5").unwrap();
        let dir = repo.get("gta5").unwrap().unwrap();
        assert_eq!(dir, "/saves/gta5");

        repo.set("gta5", "/new/saves/gta5").unwrap();
        let dir = repo.get("gta5").unwrap().unwrap();
        assert_eq!(dir, "/new/saves/gta5");

        repo.delete("gta5").unwrap();
        assert!(repo.get("gta5").unwrap().is_none());
    }

    #[test]
    fn test_mod_target_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = ModTargetRepo::new(&conn);

        repo.set("gta5", "/mods/gta5").unwrap();
        let dir = repo.get("gta5").unwrap().unwrap();
        assert_eq!(dir, "/mods/gta5");

        repo.delete("gta5").unwrap();
        assert!(repo.get("gta5").unwrap().is_none());
    }

    #[test]
    fn test_diagnostic_event_crud() {
        let db = create_test_db();
        let conn = db.connection();
        let repo = DiagnosticEventRepo::new(&conn);

        let event = DiagnosticEvent {
            id: 0,
            action: "launch".into(),
            game_id: Some("gta5".into()),
            runtime: Some("wine".into()),
            exit_code: Some(0),
            message: "Launched successfully".into(),
            detail: Some("PID: 1234".into()),
            created_at: "2024-01-01T12:00:00Z".into(),
        };

        let _id = repo.insert(&event).unwrap();
        let events = repo.list_recent(10).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].action, "launch");
        assert_eq!(events[0].game_id, Some("gta5".into()));
    }

    #[test]
    fn test_library_stats() {
        let db = create_test_db();
        let conn = db.connection();
        let game_repo = CatalogGameRepo::new(&conn);
        let inst_repo = InstallationRepo::new(&conn);
        let session_repo = LaunchSessionRepo::new(&conn);
        let stats_repo = LibraryStatsRepo::new(&conn);

        let game = sample_game();
        game_repo.insert(&game).unwrap();

        let mut inst = sample_installation("gta5");
        inst.favorite = true;
        inst_repo.insert(&inst).unwrap();

        let session = LaunchSession {
            id: 0,
            installation_id: Some(1),
            game_id: "gta5".into(),
            game_title: "Grand Theft Auto V".into(),
            started_at: "2024-01-01T12:00:00Z".into(),
            ended_at: Some("2024-01-01T13:00:00Z".into()),
            exit_code: Some(0),
            pid: Some(1234),
            executable_path: Some("/games/gta5/GTA5.exe".into()),
            launch_method: "native".into(),
            runtime_path: None,
            success: Some(true),
            error: None,
            running: false,
        };
        session_repo.insert(&session).unwrap();

        let stats = stats_repo.get().unwrap();
        assert_eq!(stats.catalog_count, 1);
        assert_eq!(stats.installed_count, 1);
        assert_eq!(stats.favorite_count, 1);
        assert_eq!(stats.playtime_seconds, 3600);
        assert_eq!(stats.recent_title, Some("Grand Theft Auto V".into()));
        assert_eq!(stats.running_title, None);
    }

    #[test]
    fn test_migration_idempotent() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.db");

        let db1 = Database::new(&path).unwrap();
        drop(db1);

        let db2 = Database::new(&path).unwrap();
        let conn = db2.connection();
        let conn = conn.lock().unwrap();

        let version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(version, 2);

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    fn test_concurrent_access() {
        use std::sync::Arc;
        use std::thread;

        let db = Database::in_memory().unwrap();
        let conn = Arc::clone(&db.connection());

        let handles: Vec<_> = (0..10)
            .map(|i| {
                let conn = Arc::clone(&conn);
                thread::spawn(move || {
                    let repo = CatalogGameRepo::new(&conn);
                    let game = CatalogGame {
                        id: format!("game{}", i),
                        title: format!("Game {}", i),
                        alt_titles: vec![],
                        release_year: Some(2020),
                        release_label: "Test".into(),
                        universe: "Test".into(),
                        generation: "Test".into(),
                        genre: "Test".into(),
                        developer: "Test".into(),
                        publisher: "Test".into(),
                        short_description: "Test".into(),
                        long_description: "Test".into(),
                        original_platforms: vec![],
                        pc_support: "native".into(),
                        pc_notes: "".into(),
                        launch_notes: "".into(),
                        steam_app_ids: vec![],
                        exe_names: vec![],
                        folder_names: vec![],
                        online_multiplayer: false,
                        sort_order: i,
                    };
                    repo.insert(&game).unwrap();
                })
            })
            .collect();

        for h in handles {
            h.join().unwrap();
        }

        let repo = CatalogGameRepo::new(&conn);
        let games = repo.list().unwrap();
        assert_eq!(games.len(), 10);
    }
}
