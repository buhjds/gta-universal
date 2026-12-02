use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;

use gta_universal_core::db::{
    CatalogGameRepo, Database, InstallationRepo, LibraryStatsRepo, ModCatalogRepo, ModProfileRepo,
    SaveBackupRepo,
};
use gta_universal_core::detection::{DetectionEngine, DetectionResult};
use gta_universal_core::mod_manager::ModManager;
use gta_universal_core::models::{
    ImportRequest, InstallModRequest, Installation, ModCatalogFilters,
};
use tiny_http::{Header, Method, Response, Server, StatusCode};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddGameInstallationRequest {
    install_path: String,
    executable_path: Option<String>,
    game_id: Option<String>,
    source: Option<String>,
    launch_method: Option<String>,
}

fn json_response<T: serde::Serialize>(value: &T) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"null".to_vec());
    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
    Response::from_data(body)
        .with_status_code(StatusCode(200))
        .with_header(header)
}

fn error_response(message: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = serde_json::json!({ "error": message })
        .to_string()
        .into_bytes();
    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
    Response::from_data(body)
        .with_status_code(StatusCode(500))
        .with_header(header)
}

fn ok<T: serde::Serialize>(value: T) -> Response<std::io::Cursor<Vec<u8>>> {
    json_response(&serde_json::json!({ "ok": value }))
}

fn main() {
    let port = std::env::args()
        .nth(1)
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(8787);
    let addr = format!("127.0.0.1:{}", port);
    let server = match Server::http(&addr) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            eprintln!("sidecar: failed to bind {}: {}", addr, e);
            std::process::exit(1);
        }
    };
    println!("sidecar: listening on http://{}", addr);

    let server_clone = Arc::clone(&server);
    for request in server_clone.incoming_requests() {
        handle_request(request);
    }
}

fn handle_request(mut request: tiny_http::Request) {
    let method = request.method().clone();
    let url = request.url().to_string();

    if method == Method::Options {
        let _ = request.respond(empty_ok());
        return;
    }

    // Per-launch bearer token: reject anything without the matching token.
    let expected = std::env::var("SIDECAR_TOKEN").unwrap_or_default();
    let auth = request
        .headers()
        .iter()
        .find(|h| {
            h.field
                .as_str()
                .as_str()
                .eq_ignore_ascii_case("authorization")
        })
        .and_then(|h| {
            h.value
                .as_str()
                .strip_prefix("Bearer ")
                .map(|s| s.to_string())
        });
    if expected.is_empty() || !constant_time_eq(auth.as_deref().unwrap_or(""), &expected) {
        let _ = request.respond(error_response("Unauthorized"));
        return;
    }

    if method == Method::Get && url == "/health" {
        let _ = request.respond(ok(serde_json::json!({ "status": "ok" })));
        return;
    }

    if method != Method::Post || url != "/invoke" {
        let _ = request.respond(error_response("Not found"));
        return;
    }

    let mut body = String::new();
    if request.as_reader().read_to_string(&mut body).is_err() {
        let _ = request.respond(error_response("Failed to read body"));
        return;
    }

    let parsed: serde_json::Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(e) => {
            let _ = request.respond(error_response(&format!("Invalid JSON: {}", e)));
            return;
        }
    };

    let command = parsed.get("command").and_then(|c| c.as_str()).unwrap_or("");
    let args = parsed.get("args").cloned().unwrap_or(serde_json::json!({}));

    let result = dispatch(command, &args);
    let _ = request.respond(result);
}

fn empty_ok() -> Response<std::io::Cursor<Vec<u8>>> {
    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
    Response::from_data(b"{}".to_vec())
        .with_status_code(StatusCode(200))
        .with_header(header)
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn arg_str<'a>(args: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(|v| v.as_str())
}

fn arg_i64(args: &serde_json::Value, key: &str) -> Option<i64> {
    args.get(key).and_then(|v| v.as_i64())
}

fn db_path(args: &serde_json::Value) -> String {
    arg_str(args, "dbPath").unwrap_or("").to_string()
}

fn dispatch(command: &str, args: &serde_json::Value) -> Response<std::io::Cursor<Vec<u8>>> {
    let dbp = db_path(args);
    match command {
        "get_database_path" => ok(get_database_path()),
        "remote_play_url" => ok("https://xbox.com/remoteplay"),
        "initialize_database" => match Database::new(&dbp) {
            Ok(_) => ok(true),
            Err(e) => error_response(&e.to_string()),
        },
        "get_library_stats" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = LibraryStatsRepo::new(&conn);
            match repo.get() {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "list_catalog_games" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = CatalogGameRepo::new(&conn);
            match repo.list() {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "list_installations" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = InstallationRepo::new(&conn);
            let res = match arg_str(args, "gameId") {
                Some(id) => repo.list_by_game(id),
                None => repo.list_all(),
            };
            match res {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "create_installation" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = InstallationRepo::new(&conn);
            let req: ImportRequest = match serde_json::from_value(
                args.get("installation").cloned().unwrap_or(json_null()),
            ) {
                Ok(r) => r,
                Err(e) => return error_response(&e.to_string()),
            };
            let now = gta_universal_core::timeutil::now_iso();
            let inst = Installation {
                id: 0,
                game_id: req.game_id,
                source: req.source,
                install_path: req.install_path,
                executable_path: req.executable_path,
                working_directory: req.working_directory,
                launch_method: req.launch_method,
                runtime_path: req.runtime_path,
                prefix_path: req.prefix_path,
                steam_app_id: req.steam_app_id.map(|v| v as i64),
                arguments: req.arguments,
                env: req.env,
                status: "installed".to_string(),
                favorite: false,
                notes: req.notes,
                artwork_path: None,
                compatibility_rating: "not_tested".to_string(),
                user_modified: false,
                created_at: now.clone(),
                updated_at: now,
            };
            match repo.insert(&inst) {
                Ok(id) => ok(id),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "seed_catalog" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = CatalogGameRepo::new(&conn);
            match gta_universal_core::seed::seed_catalog_games(&repo) {
                Ok(_) => ok(true),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "add_game_installation" => match add_game_installation(&dbp, args) {
            Ok(id) => ok(id),
            Err(e) => error_response(&e),
        },
        "update_installation" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = InstallationRepo::new(&conn);
            let id = arg_i64(args, "installationId").unwrap_or(0);
            let req = args.get("request").cloned().unwrap_or(json_null());
            let mut inst = match repo.get(id) {
                Ok(Some(i)) => i,
                _ => return error_response("Installation not found"),
            };
            apply_update(&mut inst, &req);
            inst.user_modified = true;
            inst.updated_at = gta_universal_core::timeutil::now_iso();
            match repo.update(&inst) {
                Ok(_) => ok(true),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "delete_installation" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = InstallationRepo::new(&conn);
            match repo.delete(arg_i64(args, "installationId").unwrap_or(0)) {
                Ok(_) => ok(true),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "launch_game" => match launch_game(&dbp, arg_i64(args, "installationId").unwrap_or(0)) {
            Ok(msg) => ok(msg),
            Err(e) => error_response(&e),
        },
        "list_installed_mods" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.get_installed_mods(arg_str(args, "gameId").unwrap_or("")) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "list_mod_catalog" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            let filters: Option<ModCatalogFilters> = args
                .get("filters")
                .and_then(|f| serde_json::from_value(f.clone()).ok());
            match mgr.get_mod_catalog(filters.as_ref()) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "get_mod_catalog_categories" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = ModCatalogRepo::new(&conn);
            match repo.list_categories() {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "install_mod" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            let req: InstallModRequest =
                match serde_json::from_value(args.get("request").cloned().unwrap_or(json_null())) {
                    Ok(r) => r,
                    Err(e) => return error_response(&e.to_string()),
                };
            match mgr.install_mod(&req) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "uninstall_mod" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.uninstall_mod(arg_i64(args, "modRecordId").unwrap_or(0)) {
                Ok(_) => ok(true),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "enable_mod" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.enable_mod(arg_i64(args, "modRecordId").unwrap_or(0)) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "disable_mod" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.disable_mod(arg_i64(args, "modRecordId").unwrap_or(0)) {
                Ok(_) => ok(true),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "get_mod_catalog_entry" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.get_mod_catalog_entry(arg_str(args, "id").unwrap_or("")) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "list_mod_conflicts" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.get_mod_conflicts(arg_str(args, "gameId").unwrap_or("")) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "list_mod_downloads" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
            match mgr.get_mod_downloads(arg_str(args, "gameId").unwrap_or(""), limit) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "list_mod_file_backups" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.get_mod_file_backups(arg_i64(args, "modRecordId").unwrap_or(0)) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "create_mod_profile" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            let req = args.get("request").cloned().unwrap_or(json_null());
            let parsed = match serde_json::from_value(req) {
                Ok(v) => v,
                Err(e) => return error_response(&e.to_string()),
            };
            match mgr.create_mod_profile(&parsed) {
                Ok(id) => ok(id),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "switch_mod_profile" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            let req = args.get("request").cloned().unwrap_or(json_null());
            let parsed = match serde_json::from_value(req) {
                Ok(v) => v,
                Err(e) => return error_response(&e.to_string()),
            };
            match mgr.switch_mod_profile(&parsed) {
                Ok(_) => ok(true),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "get_mod_profile_with_entries" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.get_mod_profile_with_entries(arg_i64(args, "profileId").unwrap_or(0)) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "list_mod_profiles" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = ModProfileRepo::new(&conn);
            match repo.list_by_installation(arg_i64(args, "installationId").unwrap_or(0)) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "add_mod_to_profile" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            let enabled = args
                .get("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let load_order = args.get("loadOrder").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            match mgr.add_mod_to_profile(
                arg_i64(args, "profileId").unwrap_or(0),
                arg_i64(args, "modRecordId").unwrap_or(0),
                enabled,
                load_order,
            ) {
                Ok(id) => ok(id),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "remove_mod_from_profile" => {
            let mgr = ModManager::new(PathBuf::from(&dbp));
            match mgr.remove_mod_from_profile(
                arg_i64(args, "profileId").unwrap_or(0),
                arg_i64(args, "modRecordId").unwrap_or(0),
            ) {
                Ok(_) => ok(true),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "scan_for_games" => match scan_for_games() {
            Ok(v) => ok(v),
            Err(e) => error_response(&e),
        },
        "detect_game_from_path" => {
            let path = arg_str(args, "path").unwrap_or("");
            let engine = DetectionEngine::new();
            let p = PathBuf::from(path);
            let result = if p.is_dir() {
                let r = engine.detect(&p);
                if r.confidence > 0.0 && r.game_id != "unknown" {
                    Some(convert_detection(r))
                } else {
                    None
                }
            } else if let Some(parent) = p.parent() {
                let r = engine.detect(parent);
                if r.confidence > 0.0 && r.game_id != "unknown" {
                    Some(convert_detection(r))
                } else {
                    None
                }
            } else {
                None
            };
            ok(result)
        }
        "get_system_metrics" => match system_metrics() {
            Ok(v) => ok(v),
            Err(e) => error_response(&e),
        },
        "discover_saves" => match discover_saves() {
            Ok(v) => ok(v),
            Err(e) => error_response(&e),
        },
        "create_save_backup" => match create_save_backup(&dbp, args) {
            Ok(id) => ok(id),
            Err(e) => error_response(&e),
        },
        "list_save_backups" => {
            let db = match Database::new(&dbp) {
                Ok(d) => d,
                Err(e) => return error_response(&e.to_string()),
            };
            let conn = db.connection();
            let repo = SaveBackupRepo::new(&conn);
            match repo.list_by_game(arg_str(args, "gameId").unwrap_or("")) {
                Ok(v) => ok(v),
                Err(e) => error_response(&e.to_string()),
            }
        }
        "restore_save_backup" => match restore_save_backup(&dbp, args) {
            Ok(_) => ok(true),
            Err(e) => error_response(&e),
        },
        _ => error_response(&format!("Unknown command: {}", command)),
    }
}

fn json_null() -> serde_json::Value {
    serde_json::Value::Null
}

fn get_database_path() -> String {
    let mut path = dirs_data_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("gta-universal");
    fs::create_dir_all(&path).ok();
    path.push("gta-universal.db");
    path.to_string_lossy().to_string()
}

fn dirs_data_dir() -> Option<PathBuf> {
    std::env::var("XDG_DATA_HOME")
        .ok()
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")))
}

mod dirs {
    pub fn home_dir() -> Option<std::path::PathBuf> {
        std::env::var("HOME").ok().map(std::path::PathBuf::from)
    }
}

fn apply_update(inst: &mut Installation, req: &serde_json::Value) {
    if let Some(v) = req.get("executable_path").and_then(|v| v.as_str()) {
        inst.executable_path = if v.is_empty() {
            None
        } else {
            Some(v.to_string())
        };
    }
    if let Some(v) = req.get("working_directory").and_then(|v| v.as_str()) {
        inst.working_directory = if v.is_empty() {
            None
        } else {
            Some(v.to_string())
        };
    }
    if let Some(v) = req.get("launch_method").and_then(|v| v.as_str()) {
        if !v.is_empty() {
            inst.launch_method = v.to_string();
        }
    }
    if let Some(v) = req.get("prefix_path").and_then(|v| v.as_str()) {
        inst.prefix_path = if v.is_empty() {
            None
        } else {
            Some(v.to_string())
        };
    }
    if let Some(v) = req.get("runtime_path").and_then(|v| v.as_str()) {
        inst.runtime_path = if v.is_empty() {
            None
        } else {
            Some(v.to_string())
        };
    }
    if let Some(v) = req.get("arguments").and_then(|v| v.as_array()) {
        inst.arguments = v
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect();
    }
    if let Some(v) = req.get("notes").and_then(|v| v.as_str()) {
        inst.notes = v.to_string();
    }
    if let Some(v) = req.get("favorite").and_then(|v| v.as_bool()) {
        inst.favorite = v;
    }
    if let Some(v) = req.get("compatibility_rating").and_then(|v| v.as_str()) {
        inst.compatibility_rating = v.to_string();
    }
    if let Some(v) = req.get("artwork_path").and_then(|v| v.as_str()) {
        inst.artwork_path = if v.is_empty() {
            None
        } else {
            Some(v.to_string())
        };
    }
}

fn add_game_installation(db_path: &str, args: &serde_json::Value) -> Result<i64, String> {
    let req: AddGameInstallationRequest =
        serde_json::from_value(args.clone()).map_err(|e| e.to_string())?;
    let install_path_buf = PathBuf::from(&req.install_path);
    if !install_path_buf.exists() {
        return Err("Installation path does not exist.".to_string());
    }
    let engine = DetectionEngine::new();
    let detected = engine.detect(&install_path_buf);
    let game_id = req.game_id.clone().unwrap_or(
        if detected.confidence > 0.0 && detected.game_id != "unknown" {
            detected.game_id.clone()
        } else {
            return Err("Could not detect game. Please specify game_id manually.".to_string());
        },
    );
    let exe = req
        .executable_path
        .clone()
        .map(PathBuf::from)
        .or(detected.executable_path.clone());

    let db = Database::new(db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = InstallationRepo::new(&conn);

    let existing = repo.list_all().map_err(|e| e.to_string())?;
    if existing
        .iter()
        .any(|i| i.install_path.as_ref() == Some(&req.install_path))
    {
        return Err("An installation with this path already exists.".to_string());
    }

    let source = req.source.clone().unwrap_or_else(|| "custom".to_string());
    let launch_method = req.launch_method.clone().unwrap_or_else(|| {
        if cfg!(target_os = "linux") {
            "wine".to_string()
        } else {
            "native".to_string()
        }
    });
    let now = gta_universal_core::timeutil::now_iso();
    let inst = Installation {
        id: 0,
        game_id,
        source,
        install_path: Some(req.install_path.clone()),
        executable_path: exe.map(|p| p.to_string_lossy().to_string()),
        working_directory: Some(req.install_path.clone()),
        launch_method,
        runtime_path: None,
        prefix_path: None,
        steam_app_id: None,
        arguments: vec![],
        env: vec![],
        status: "installed".to_string(),
        favorite: false,
        notes: "Added via detection".to_string(),
        artwork_path: None,
        compatibility_rating: "not_tested".to_string(),
        user_modified: false,
        created_at: now.clone(),
        updated_at: now,
    };
    repo.insert(&inst).map_err(|e| e.to_string())
}

fn launch_game(db_path: &str, id: i64) -> Result<String, String> {
    let db = Database::new(db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = InstallationRepo::new(&conn);
    let inst = repo
        .get(id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Installation not found".to_string())?;
    let exe = inst
        .executable_path
        .clone()
        .ok_or_else(|| "No executable configured for this game.".to_string())?;
    let exe_path = PathBuf::from(&exe);
    if !exe_path.exists() {
        return Err(format!("Executable not found: {}", exe));
    }
    let mut command = std::process::Command::new(&exe_path);
    if let Some(wd) = &inst.working_directory {
        command.current_dir(wd);
    } else if let Some(parent) = exe_path.parent() {
        command.current_dir(parent);
    }
    for arg in &inst.arguments {
        command.arg(arg);
    }
    command
        .spawn()
        .map_err(|e| format!("Failed to launch: {}", e))?;
    Ok("Game launched.".to_string())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SystemMetrics {
    cpu_usage_percent: f32,
    memory_used_bytes: u64,
    memory_total_bytes: u64,
    memory_usage_percent: f32,
    gpu_info: Option<String>,
    available: bool,
    message: String,
}

fn system_metrics() -> Result<SystemMetrics, String> {
    let read_cpu = || -> Option<(u64, u64)> {
        let content = fs::read_to_string("/proc/stat").ok()?;
        let line = content.lines().find(|l| l.starts_with("cpu "))?;
        let parts: Vec<u64> = line
            .split_whitespace()
            .skip(1)
            .filter_map(|v| v.parse().ok())
            .collect();
        if parts.len() < 4 {
            return None;
        }
        let idle = parts[3] + parts.get(4).copied().unwrap_or(0);
        let total: u64 = parts.iter().sum();
        Some((idle, total))
    };
    let first = read_cpu();
    std::thread::sleep(std::time::Duration::from_millis(120));
    let second = read_cpu();
    let cpu = match (first, second) {
        (Some((i1, t1)), Some((i2, t2))) => {
            let td = t2.saturating_sub(t1) as f32;
            let id = i2.saturating_sub(i1) as f32;
            if td > 0.0 {
                ((td - id) / td * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            }
        }
        _ => 0.0,
    };
    let (used, total) = fs::read_to_string("/proc/meminfo")
        .ok()
        .map(|c| {
            let mut t = 0u64;
            let mut a = 0u64;
            for line in c.lines() {
                if line.starts_with("MemTotal:") {
                    t = line
                        .split_whitespace()
                        .nth(1)
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0);
                } else if line.starts_with("MemAvailable:") {
                    a = line
                        .split_whitespace()
                        .nth(1)
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0);
                }
            }
            (t.saturating_sub(a) * 1024, t * 1024)
        })
        .unwrap_or((0, 0));
    let mem_pct = if total > 0 {
        (used as f32 / total as f32 * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let gpu = std::process::Command::new("lspci")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .and_then(|out| {
            out.lines()
                .find(|l| l.contains("VGA compatible controller") || l.contains("3D controller"))
                .map(|l| l.trim().to_string())
        });
    Ok(SystemMetrics {
        cpu_usage_percent: cpu,
        memory_used_bytes: used,
        memory_total_bytes: total,
        memory_usage_percent: mem_pct,
        gpu_info: gpu,
        available: true,
        message: "Live system metrics (Linux /proc).".to_string(),
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct DiscoveredSave {
    game_id: String,
    path: String,
    file_count: i64,
    bytes: i64,
}

fn count_dir(dir: &Path) -> (i64, i64) {
    let mut files = 0i64;
    let mut bytes = 0i64;
    for entry in walkdir_limited(dir) {
        if entry.path().is_file() {
            files += 1;
            if let Ok(m) = entry.metadata() {
                bytes += m.len() as i64;
            }
        }
    }
    (files, bytes)
}

fn walkdir_limited(dir: &Path) -> Vec<fs::DirEntry> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    let depth = 0;
    while let Some(d) = stack.pop() {
        if depth > 4 {
            continue;
        }
        if let Ok(rd) = fs::read_dir(&d) {
            for e in rd.flatten() {
                out.push(e);
            }
        }
    }
    out
}

fn discover_saves() -> Result<Vec<DiscoveredSave>, String> {
    let home = dirs::home_dir().ok_or("No home dir")?;
    let mut results = Vec::new();
    for gid in ["gta3", "gtavc", "gtasa", "gta4", "gta5"] {
        let candidates = vec![
            home.join(format!(".local/share/gta-universal/saves/{}", gid)),
            home.join(".wine/drive_c/Games"),
        ];
        for c in candidates {
            if c.exists() {
                let (f, b) = count_dir(&c);
                if f > 0 {
                    results.push(DiscoveredSave {
                        game_id: gid.to_string(),
                        path: c.to_string_lossy().to_string(),
                        file_count: f,
                        bytes: b,
                    });
                }
            }
        }
    }
    Ok(results)
}

fn create_save_backup(db_path: &str, args: &serde_json::Value) -> Result<i64, String> {
    let game_id = arg_str(args, "gameId").unwrap_or("").to_string();
    let source = PathBuf::from(arg_str(args, "sourceDir").unwrap_or(""));
    if !source.exists() {
        return Err("Save source directory does not exist.".to_string());
    }
    let root = dirs_data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("gta-universal/save-backups")
        .join(&game_id);
    let stamp = gta_universal_core::timeutil::now_iso()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>();
    let dest = root.join(&stamp);
    fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    let (f, b) = copy_dir(&source, &dest)?;
    let db = Database::new(db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = SaveBackupRepo::new(&conn);
    let backup = gta_universal_core::models::SaveBackup {
        id: 0,
        game_id,
        label: stamp,
        note: format!("Backup of {}", source.display()),
        directory: dest.to_string_lossy().to_string(),
        file_count: f,
        bytes: b,
        created_at: gta_universal_core::timeutil::now_iso(),
    };
    repo.insert(&backup).map_err(|e| e.to_string())
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(i64, i64), String> {
    let mut files = 0i64;
    let mut bytes = 0i64;
    for entry in walkdir_limited(src) {
        let path = entry.path();
        if path.is_file() {
            if let Ok(rel) = path.strip_prefix(src) {
                let target = dst.join(rel);
                if let Some(p) = target.parent() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                fs::copy(path, &target).map_err(|e| e.to_string())?;
                files += 1;
                if let Ok(m) = entry.metadata() {
                    bytes += m.len() as i64;
                }
            }
        }
    }
    Ok((files, bytes))
}

fn restore_save_backup(db_path: &str, args: &serde_json::Value) -> Result<(), String> {
    let db = Database::new(db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = SaveBackupRepo::new(&conn);
    let id = arg_i64(args, "backupId").unwrap_or(0);
    let backup = repo
        .get(id)
        .map_err(|e| e.to_string())?
        .ok_or("Backup not found")?;
    let src = PathBuf::from(&backup.directory);
    let dst = PathBuf::from(arg_str(args, "targetDir").unwrap_or(""));
    if !src.exists() {
        return Err("Backup directory no longer exists.".to_string());
    }
    fs::create_dir_all(&dst).map_err(|e| e.to_string())?;
    copy_dir(&src, &dst)?;
    Ok(())
}

#[allow(dead_code)]
fn unused_mods(_: &Arc<Mutex<HashSet<String>>>) {}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct DetectedInstallOut {
    game_id: String,
    title: String,
    source: String,
    install_path: String,
    executable_path: Option<String>,
    steam_app_id: Option<u32>,
    suggested_launch_method: String,
    confidence: String,
    detail: String,
}

fn confidence_str(c: f32) -> String {
    if c >= 90.0 {
        "high".to_string()
    } else if c >= 60.0 {
        "medium".to_string()
    } else {
        "low".to_string()
    }
}

fn source_from_path(p: &Path) -> String {
    let s = p.to_string_lossy().to_lowercase();
    if s.contains("steam") {
        "steam"
    } else if s.contains("epic") {
        "epic"
    } else if s.contains("gog") {
        "gog"
    } else if s.contains("rockstar") {
        "rockstar"
    } else {
        "custom"
    }
    .to_string()
}

fn convert_detection(r: DetectionResult) -> DetectedInstallOut {
    let install_path = r.install_path.to_string_lossy().to_string();
    let source = source_from_path(&r.install_path);
    let exe = r
        .executable_path
        .as_ref()
        .map(|p| p.to_string_lossy().to_string());
    let launch = if cfg!(target_os = "linux") {
        "wine"
    } else {
        "native"
    }
    .to_string();
    let detail = {
        let found: Vec<String> = r
            .evidence
            .iter()
            .filter(|e| e.found && e.signal != "executable")
            .map(|e| e.description.clone())
            .collect();
        if found.is_empty() {
            "Detected via executable".to_string()
        } else {
            found.join("; ")
        }
    };
    DetectedInstallOut {
        game_id: r.game_id,
        title: r.title,
        source,
        install_path,
        executable_path: exe,
        steam_app_id: None,
        suggested_launch_method: launch,
        confidence: confidence_str(r.confidence),
        detail,
    }
}

fn scan_for_games() -> Result<Vec<DetectedInstallOut>, String> {
    let engine = DetectionEngine::new();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let home = dirs::home_dir().ok_or("No home dir")?;
    let mut roots = vec![
        home.join(".steam/steam/steamapps/common"),
        home.join(".local/share/Steam/steamapps/common"),
        home.join("Games"),
        home.join(".wine/drive_c/Games"),
    ];
    if let Ok(pf) = std::env::var("ProgramFiles") {
        roots.push(PathBuf::from(pf).join("Steam/steamapps/common"));
    }
    for root in roots {
        if !root.exists() {
            continue;
        }
        for entry in walkdir_limited(&root) {
            let p = entry.path().to_path_buf();
            if !p.is_dir() {
                continue;
            }
            let canon = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
            if !seen.insert(canon.clone()) {
                continue;
            }
            let r = engine.detect(&canon);
            if r.confidence > 0.0 && r.game_id != "unknown" {
                out.push(convert_detection(r));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confidence_str_buckets() {
        assert_eq!(confidence_str(95.0), "high");
        assert_eq!(confidence_str(70.0), "medium");
        assert_eq!(confidence_str(10.0), "low");
    }

    #[test]
    fn source_from_path_detects_storefronts() {
        assert_eq!(
            source_from_path(Path::new("/home/u/.steam/steamapps/common/GTA")),
            "steam"
        );
        assert_eq!(source_from_path(Path::new("/games/GOG/GTA")), "gog");
        assert_eq!(
            source_from_path(Path::new("/games/Rockstar/GTA")),
            "rockstar"
        );
        assert_eq!(source_from_path(Path::new("/home/u/Games/GTA")), "custom");
    }

    #[test]
    fn convert_detection_maps_fields() {
        let r = DetectionResult {
            game_id: "gtasa".to_string(),
            title: "Grand Theft Auto: San Andreas".to_string(),
            install_path: PathBuf::from("/games/GTA San Andreas"),
            executable_path: Some(PathBuf::from("/games/GTA San Andreas/gta_sa.exe")),
            version: None,
            confidence: 92.0,
            evidence: vec![],
            missing_required: vec![],
            completeness: gta_universal_core::detection::CompletenessStatus::Complete,
        };
        let out = convert_detection(r);
        assert_eq!(out.game_id, "gtasa");
        assert_eq!(out.confidence, "high");
        assert_eq!(out.source, "custom");
        assert!(out.executable_path.unwrap().ends_with("gta_sa.exe"));
    }
}

#[cfg(test)]
mod auth_tests {
    use super::constant_time_eq;

    #[test]
    fn constant_time_eq_matching() {
        assert!(constant_time_eq("abc123", "abc123"));
    }

    #[test]
    fn constant_time_eq_mismatch() {
        assert!(!constant_time_eq("abc123", "abc124"));
        assert!(!constant_time_eq("abc", "abcd"));
        assert!(!constant_time_eq("", "abc"));
    }
}
