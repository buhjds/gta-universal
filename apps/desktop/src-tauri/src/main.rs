use gta_universal_core::{
    db::Database,
    detection::{DetectionEngine, DetectionResult},
    mod_manager::ModManager,
    models::{
        CatalogGame, CreateModProfileRequest, DetectedInstall, ImportRequest, InstallModRequest,
        Installation, LibraryStats, ModCatalogEntry, ModCatalogFilters, ModConflict, ModDownload,
        ModFileBackup, ModInstallResult, ModProfile, ModProfileWithEntries, ModRecord,
        SwitchModProfileRequest,
    },
    seed::seed_catalog_games,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use tauri_plugin_dialog::DialogExt;
use walkdir::WalkDir;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Welcome to GTA Universal, {}!", name)
}

const REMOTE_PLAY_URL: &str = "https://xbox.com/remoteplay";

#[tauri::command]
async fn open_remote_play() -> Result<String, String> {
    tauri_plugin_opener::open_url(REMOTE_PLAY_URL, None::<&str>)
        .map_err(|e| format!("Failed to open browser: {}", e))?;
    Ok(REMOTE_PLAY_URL.to_string())
}

#[tauri::command]
fn remote_play_url() -> String {
    REMOTE_PLAY_URL.to_string()
}

#[tauri::command]
async fn open_folder(path: String) -> Result<(), String> {
    tauri_plugin_opener::open_path(path, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
async fn open_remote_play_window(app: tauri::AppHandle) -> Result<String, String> {
    use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

    // Reuse the in-app window if it is already open.
    if let Some(win) = app.get_webview_window("remoteplay") {
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(REMOTE_PLAY_URL.to_string());
    }

    let url = REMOTE_PLAY_URL
        .parse()
        .map_err(|_| "Invalid Remote Play URL".to_string())?;

    WebviewWindowBuilder::new(&app, "remoteplay", WebviewUrl::External(url))
        .title("GTA VI — Xbox Remote Play")
        .inner_size(1280.0, 800.0)
        .min_inner_size(800.0, 600.0)
        .center()
        .build()
        .map_err(|e| format!("Failed to open in-app Remote Play window: {}", e))?;

    Ok(REMOTE_PLAY_URL.to_string())
}

#[tauri::command]
fn get_database_path() -> String {
    let mut path = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("gta-universal");
    std::fs::create_dir_all(&path).ok();
    path.push("gta-universal.db");
    path.to_string_lossy().to_string()
}

#[tauri::command]
async fn initialize_database(db_path: String) -> Result<(), String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let _ = db.connection();
    Ok(())
}

#[tauri::command]
async fn get_library_stats(db_path: String) -> Result<LibraryStats, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::LibraryStatsRepo::new(&conn);
    repo.get().map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_catalog_games(db_path: String) -> Result<Vec<CatalogGame>, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::CatalogGameRepo::new(&conn);
    repo.list().map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_installations(
    db_path: String,
    game_id: Option<String>,
) -> Result<Vec<Installation>, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::InstallationRepo::new(&conn);
    if let Some(id) = game_id {
        repo.list_by_game(&id).map_err(|e| e.to_string())
    } else {
        repo.list_all().map_err(|e| e.to_string())
    }
}

#[tauri::command]
async fn create_installation(db_path: String, installation: ImportRequest) -> Result<i64, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::InstallationRepo::new(&conn);

    let now = gta_universal_core::timeutil::now_iso();
    let inst = Installation {
        id: 0,
        game_id: installation.game_id,
        source: installation.source,
        install_path: installation.install_path,
        executable_path: installation.executable_path,
        working_directory: installation.working_directory,
        launch_method: installation.launch_method,
        runtime_path: installation.runtime_path,
        prefix_path: installation.prefix_path,
        steam_app_id: installation.steam_app_id.map(|v| v as i64),
        arguments: installation.arguments,
        env: installation.env,
        status: "installed".to_string(),
        favorite: false,
        notes: installation.notes,
        artwork_path: None,
        compatibility_rating: "not_tested".to_string(),
        user_modified: false,
        created_at: now.clone(),
        updated_at: now,
    };

    repo.insert(&inst).map_err(|e| e.to_string())
}

#[tauri::command]
async fn seed_catalog(db_path: String) -> Result<u32, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::CatalogGameRepo::new(&conn);

    let before = repo.list().map_err(|e| e.to_string())?.len();
    seed_catalog_games(&repo).map_err(|e| e.to_string())?;
    let after = repo.list().map_err(|e| e.to_string())?.len();

    Ok((after - before) as u32)
}

#[tauri::command]
async fn pick_folder(
    app: tauri::AppHandle,
    title: Option<String>,
) -> Result<Option<String>, String> {
    let dialog = app.dialog();
    let title = title.unwrap_or_else(|| "Select Game Installation Folder".to_string());

    let result = dialog.file().set_title(title).blocking_pick_folder();

    Ok(result.map(|p| p.to_string()))
}

#[tauri::command]
async fn pick_file(
    app: tauri::AppHandle,
    title: Option<String>,
    filters: Option<Vec<FileFilter>>,
) -> Result<Option<String>, String> {
    let dialog = app.dialog();
    let title = title.unwrap_or_else(|| "Select Executable".to_string());

    let mut file_dialog = dialog.file().set_title(title);

    if let Some(filters) = filters {
        for filter in filters {
            let extensions: Vec<&str> = filter.extensions.iter().map(|s| s.as_str()).collect();
            file_dialog = file_dialog.add_filter(filter.name, &extensions);
        }
    }

    let result = file_dialog.blocking_pick_file();

    Ok(result.map(|p| p.to_string()))
}

#[derive(serde::Deserialize, serde::Serialize)]
struct FileFilter {
    name: String,
    extensions: Vec<String>,
}

#[tauri::command]
async fn scan_for_games() -> Result<Vec<DetectedInstall>, String> {
    let engine = DetectionEngine::new();
    let mut detected = Vec::new();
    let mut seen_paths = HashSet::new();

    let scan_paths = get_default_scan_paths();

    for path in scan_paths {
        if !path.exists() {
            continue;
        }

        // Scan recursively with depth limit
        for entry in WalkDir::new(&path)
            .max_depth(4)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let entry_path = entry.path();
            if !entry_path.is_dir() {
                continue;
            }

            // Get canonical path to deduplicate (handles symlinks)
            let canonical = match fs::canonicalize(entry_path) {
                Ok(p) => p,
                Err(_) => continue,
            };

            // Skip if we've already seen this canonical path
            if !seen_paths.insert(canonical.clone()) {
                continue;
            }

            let result = engine.detect(&canonical);
            if result.confidence > 0.0 && result.game_id != "unknown" {
                detected.push(convert_detection_result(result));
            }
        }
    }

    // Sort by confidence (highest first), then by title
    detected.sort_by(|a, b| {
        let conf_a = match a.confidence.as_str() {
            "high" => 3,
            "medium" => 2,
            "low" => 1,
            _ => 0,
        };
        let conf_b = match b.confidence.as_str() {
            "high" => 3,
            "medium" => 2,
            "low" => 1,
            _ => 0,
        };
        conf_b.cmp(&conf_a).then_with(|| a.title.cmp(&b.title))
    });

    Ok(detected)
}

#[tauri::command]
async fn detect_game_from_path(path: String) -> Result<Option<DetectedInstall>, String> {
    let engine = DetectionEngine::new();
    let path = PathBuf::from(path);
    if path.is_dir() {
        let result = engine.detect(&path);
        if result.confidence > 0.0 && result.game_id != "unknown" {
            Ok(Some(convert_detection_result(result)))
        } else {
            Ok(None)
        }
    } else if path.is_file() {
        // For file detection, check the parent directory
        if let Some(parent) = path.parent() {
            let result = engine.detect(parent);
            if result.confidence > 0.0 && result.game_id != "unknown" {
                Ok(Some(convert_detection_result(result)))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    } else {
        Ok(None)
    }
}

fn convert_detection_result(result: DetectionResult) -> DetectedInstall {
    let game_id = result.game_id;
    let title = result.title;
    let install_path = result.install_path;
    let executable_path = result
        .executable_path
        .as_ref()
        .map(|p| p.to_string_lossy().to_string());
    let confidence = result.confidence;
    let evidence = result.evidence;

    DetectedInstall {
        game_id,
        title,
        source: detect_source_from_path(&install_path),
        install_path: install_path.to_string_lossy().to_string(),
        executable_path,
        steam_app_id: None,
        suggested_launch_method: if cfg!(target_os = "linux") {
            "wine".to_string()
        } else {
            "native".to_string()
        },
        confidence: format_confidence(confidence),
        detail: format_detection_detail_from_evidence(&evidence),
    }
}

fn format_detection_detail_from_evidence(
    evidence: &[gta_universal_core::detection::DetectionEvidence],
) -> String {
    let mut parts = Vec::new();
    let mut missing_optional = Vec::new();
    for e in evidence {
        if e.found && e.signal != "executable" {
            parts.push(e.description.clone());
        } else if !e.found && e.signal != "executable" {
            // Only show missing optional files, not required ones
            if e.description.contains("Optional") || e.description.contains("optional") {
                missing_optional.push(e.description.clone());
            }
        }
    }
    let mut result = if parts.is_empty() {
        "Detected via executable name".to_string()
    } else {
        parts.join("; ")
    };
    if !missing_optional.is_empty() {
        if !result.is_empty() && result != "Detected via executable name" {
            result.push_str("; ");
        }
        result.push_str(&format!(
            "Missing optional: {}",
            missing_optional.join(", ")
        ));
    }
    result
}

fn format_confidence(confidence: f32) -> String {
    if confidence >= 90.0 {
        "high".to_string()
    } else if confidence >= 60.0 {
        "medium".to_string()
    } else {
        "low".to_string()
    }
}

#[allow(dead_code)]
fn format_detection_detail(result: &DetectionResult) -> String {
    let mut parts = Vec::new();
    for e in &result.evidence {
        if e.found && e.signal != "executable" {
            parts.push(e.description.clone());
        }
    }
    if parts.is_empty() {
        "Detected via executable name".to_string()
    } else {
        parts.join("; ")
    }
}

#[tauri::command(rename_all = "snake_case")]
async fn add_game_installation(
    db_path: String,
    install_path: String,
    executable_path: Option<String>,
    game_id: Option<String>,
    source: Option<String>,
    launch_method: Option<String>,
) -> Result<i64, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::InstallationRepo::new(&conn);

    let install_path_buf = PathBuf::from(&install_path);

    // Validate that the installation path exists
    if !install_path_buf.exists() {
        return Err("Installation path does not exist.".to_string());
    }

    let detected_game_id = if let Some(gid) = game_id {
        gid
    } else {
        let engine = DetectionEngine::new();
        let result = engine.detect(&install_path_buf);
        if result.confidence > 0.0 && result.game_id != "unknown" {
            result.game_id
        } else {
            return Err("Could not detect game. Please specify game_id manually.".to_string());
        }
    };

    let detected_exe = executable_path.map(PathBuf::from).or_else(|| {
        let engine = DetectionEngine::new();
        let result = engine.detect(&install_path_buf);
        result.executable_path
    });

    let detected_source = source.unwrap_or_else(|| {
        if install_path.contains("steam") || install_path.contains("Steam") {
            "steam".to_string()
        } else if install_path.contains("epic") || install_path.contains("Epic") {
            "epic".to_string()
        } else if install_path.contains("gog") || install_path.contains("GOG") {
            "gog".to_string()
        } else if install_path.contains("rockstar") || install_path.contains("Rockstar") {
            "rockstar".to_string()
        } else {
            "custom".to_string()
        }
    });

    let detected_launch_method = launch_method.unwrap_or_else(|| {
        if cfg!(target_os = "linux") {
            "wine".to_string()
        } else {
            "native".to_string()
        }
    });

    let detected_exe_str = detected_exe
        .as_ref()
        .map(|p| p.to_string_lossy().to_string());

    // Check for existing installation with same path
    let existing = repo.list_all().map_err(|e| e.to_string())?;
    if let Some(existing_inst) = existing
        .iter()
        .find(|i| i.install_path.as_ref() == Some(&install_path))
    {
        // Update existing installation with detected information if it's incomplete
        let needs_update = existing_inst.game_id.is_empty()
            || existing_inst.executable_path.is_none()
            || existing_inst.game_id != detected_game_id
            || existing_inst.executable_path != detected_exe_str;

        if needs_update {
            let mut updated = existing_inst.clone();
            updated.game_id = detected_game_id;
            updated.executable_path = detected_exe.map(|p| p.to_string_lossy().to_string());
            updated.source = detected_source;
            updated.launch_method = detected_launch_method;
            updated.updated_at = gta_universal_core::timeutil::now_iso();
            updated.notes = "Updated via scan detection".to_string();

            repo.update(&updated).map_err(|e| e.to_string())?;
            return Ok(existing_inst.id);
        } else {
            return Err("This game is already in your library.".to_string());
        }
    }

    let now = gta_universal_core::timeutil::now_iso();
    let working_dir = install_path.clone();
    let inst = Installation {
        id: 0,
        game_id: detected_game_id,
        source: detected_source,
        install_path: Some(install_path),
        executable_path: detected_exe.map(|p| p.to_string_lossy().to_string()),
        working_directory: Some(working_dir),
        launch_method: detected_launch_method,
        runtime_path: None,
        prefix_path: None,
        steam_app_id: None,
        arguments: vec![],
        env: vec![],
        status: "installed".to_string(),
        favorite: false,
        notes: "Added via folder picker".to_string(),
        artwork_path: None,
        compatibility_rating: "not_tested".to_string(),
        user_modified: false,
        created_at: now.clone(),
        updated_at: now,
    };

    repo.insert(&inst).map_err(|e| e.to_string())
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

#[tauri::command]
async fn get_system_metrics() -> Result<SystemMetrics, String> {
    #[cfg(target_os = "linux")]
    {
        // CPU usage from /proc/stat (sampled twice with a short gap)
        let read_cpu = || -> Option<(u64, u64)> {
            let content = fs::read_to_string("/proc/stat").ok()?;
            let line = content.lines().find(|l| l.starts_with("cpu "))?;
            let parts: Vec<u64> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|v| v.parse::<u64>().ok())
                .collect();
            if parts.len() < 4 {
                return None;
            }
            let idle = parts[3] + parts.get(4).copied().unwrap_or(0);
            let total: u64 = parts.iter().sum();
            Some((idle, total))
        };

        let first = read_cpu();
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        let second = read_cpu();

        let cpu_usage_percent = match (first, second) {
            (Some((idle1, total1)), Some((idle2, total2))) => {
                let total_delta = total2.saturating_sub(total1) as f32;
                let idle_delta = idle2.saturating_sub(idle1) as f32;
                if total_delta > 0.0 {
                    ((total_delta - idle_delta) / total_delta * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                }
            }
            _ => 0.0,
        };

        // Memory from /proc/meminfo
        let (mem_used, mem_total) = fs::read_to_string("/proc/meminfo")
            .ok()
            .map(|content| {
                let mut total_kb = 0u64;
                let mut avail_kb = 0u64;
                for line in content.lines() {
                    if line.starts_with("MemTotal:") {
                        total_kb = line
                            .split_whitespace()
                            .nth(1)
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(0);
                    } else if line.starts_with("MemAvailable:") {
                        avail_kb = line
                            .split_whitespace()
                            .nth(1)
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(0);
                    }
                }
                (total_kb.saturating_sub(avail_kb) * 1024, total_kb * 1024)
            })
            .unwrap_or((0, 0));

        let memory_usage_percent = if mem_total > 0 {
            (mem_used as f32 / mem_total as f32 * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };

        // GPU info from lspci if available
        let gpu_info = std::process::Command::new("lspci")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .and_then(|out| {
                out.lines()
                    .find(|l| {
                        l.contains("VGA compatible controller")
                            || l.contains("3D controller")
                            || l.contains("Display controller")
                    })
                    .map(|l| l.trim().to_string())
            });

        Ok(SystemMetrics {
            cpu_usage_percent,
            memory_used_bytes: mem_used,
            memory_total_bytes: mem_total,
            memory_usage_percent,
            gpu_info,
            available: true,
            message: "Live system metrics (Linux /proc).".to_string(),
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(SystemMetrics {
            cpu_usage_percent: 0.0,
            memory_used_bytes: 0,
            memory_total_bytes: 0,
            memory_usage_percent: 0.0,
            gpu_info: None,
            available: false,
            message: "Live system metrics are only supported on Linux.".to_string(),
        })
    }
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
    for entry in WalkDir::new(dir)
        .max_depth(4)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.path().is_file() {
            files += 1;
            if let Ok(meta) = entry.metadata() {
                bytes += meta.len() as i64;
            }
        }
    }
    (files, bytes)
}

fn save_search_dirs(game_id: &str) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = dirs::home_dir() {
        let wine = home
            .join(".wine/drive_c/users")
            .join(std::env::var("USER").unwrap_or_else(|_| "steamuser".to_string()));
        match game_id {
            "gtasa" => {
                dirs.push(wine.join("AppData/Savegames/GTA San Andreas"));
                dirs.push(home.join(".local/share/gta-sand"));
            }
            "gta3" => {
                dirs.push(wine.join("AppData/Roaming/GTA3"));
            }
            "gtavc" => {
                dirs.push(wine.join("AppData/Roaming/GTA Vice City"));
            }
            "gta4" => {
                dirs.push(wine.join("AppData/Roaming/Rockstar Games/GTA IV"));
            }
            "gta5" => {
                dirs.push(wine.join("AppData/Local/Rockstar Games/GTA V"));
                dirs.push(home.join(".local/share/Steam/steamapps/compatdata/271590/pfx/drive_c/users/steamuser/AppData/Local/Rockstar Games/GTA V"));
            }
            _ => {}
        }
        dirs.push(home.join(format!(".local/share/gta-universal/saves/{}", game_id)));
    }
    dirs
}

#[tauri::command]
async fn discover_saves() -> Result<Vec<DiscoveredSave>, String> {
    let mut results = Vec::new();
    for game_id in ["gta3", "gtavc", "gtasa", "gta4", "gta5"] {
        for dir in save_search_dirs(game_id) {
            if dir.exists() && dir.is_dir() {
                let (files, bytes) = count_dir(&dir);
                if files > 0 {
                    results.push(DiscoveredSave {
                        game_id: game_id.to_string(),
                        path: dir.to_string_lossy().to_string(),
                        file_count: files,
                        bytes,
                    });
                }
            }
        }
    }
    Ok(results)
}

#[tauri::command]
async fn create_save_backup(
    db_path: String,
    game_id: String,
    source_dir: String,
) -> Result<i64, String> {
    let source = PathBuf::from(&source_dir);
    if !source.exists() || !source.is_dir() {
        return Err("Save source directory does not exist.".to_string());
    }

    let backup_root = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("gta-universal/save-backups")
        .join(&game_id);
    let stamp = gta_universal_core::timeutil::now_iso();
    let safe_stamp = stamp
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>();
    let dest = backup_root.join(&safe_stamp);
    fs::create_dir_all(&dest).map_err(|e| e.to_string())?;

    // Copy directory contents
    let (files, bytes) = copy_dir(&source, &dest)?;

    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::SaveBackupRepo::new(&conn);
    let backup = gta_universal_core::models::SaveBackup {
        id: 0,
        game_id,
        label: stamp,
        note: format!("Backup of {}", source.display()),
        directory: dest.to_string_lossy().to_string(),
        file_count: files,
        bytes,
        created_at: gta_universal_core::timeutil::now_iso(),
    };
    repo.insert(&backup).map_err(|e| e.to_string())
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(i64, i64), String> {
    let mut files = 0i64;
    let mut bytes = 0i64;
    for entry in WalkDir::new(src)
        .max_depth(6)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        let rel = path.strip_prefix(src).map_err(|e| e.to_string())?;
        let target = dst.join(rel);
        if path.is_dir() {
            fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else if path.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::copy(path, &target).map_err(|e| e.to_string())?;
            files += 1;
            if let Ok(meta) = entry.metadata() {
                bytes += meta.len() as i64;
            }
        }
    }
    Ok((files, bytes))
}

#[tauri::command]
async fn list_save_backups(
    db_path: String,
    game_id: String,
) -> Result<Vec<gta_universal_core::models::SaveBackup>, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::SaveBackupRepo::new(&conn);
    repo.list_by_game(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn restore_save_backup(
    db_path: String,
    backup_id: i64,
    target_dir: String,
) -> Result<(), String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::SaveBackupRepo::new(&conn);
    let backup = repo
        .get(backup_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Backup not found".to_string())?;

    let src = PathBuf::from(&backup.directory);
    let dst = PathBuf::from(&target_dir);
    if !src.exists() {
        return Err("Backup directory no longer exists.".to_string());
    }
    fs::create_dir_all(&dst).map_err(|e| e.to_string())?;
    copy_dir(&src, &dst)?;
    Ok(())
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateInstallationRequest {
    executable_path: Option<String>,
    working_directory: Option<String>,
    launch_method: Option<String>,
    runtime_path: Option<String>,
    prefix_path: Option<String>,
    arguments: Option<Vec<String>>,
    env: Option<Vec<gta_universal_core::models::EnvVar>>,
    notes: Option<String>,
    favorite: Option<bool>,
    compatibility_rating: Option<String>,
    artwork_path: Option<String>,
}

#[tauri::command]
async fn update_installation(
    db_path: String,
    installation_id: i64,
    request: UpdateInstallationRequest,
) -> Result<(), String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::InstallationRepo::new(&conn);

    let mut inst = repo
        .get(installation_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Installation not found".to_string())?;

    if let Some(v) = request.executable_path {
        inst.executable_path = if v.is_empty() { None } else { Some(v) };
    }
    if let Some(v) = request.working_directory {
        inst.working_directory = if v.is_empty() { None } else { Some(v) };
    }
    if let Some(v) = request.launch_method {
        if !v.is_empty() {
            inst.launch_method = v;
        }
    }
    if let Some(v) = request.runtime_path {
        inst.runtime_path = if v.is_empty() { None } else { Some(v) };
    }
    if let Some(v) = request.prefix_path {
        inst.prefix_path = if v.is_empty() { None } else { Some(v) };
    }
    if let Some(v) = request.arguments {
        inst.arguments = v;
    }
    if let Some(v) = request.env {
        inst.env = v;
    }
    if let Some(v) = request.notes {
        inst.notes = v;
    }
    if let Some(v) = request.favorite {
        inst.favorite = v;
    }
    if let Some(v) = request.compatibility_rating {
        inst.compatibility_rating = v;
    }
    if let Some(v) = request.artwork_path {
        inst.artwork_path = if v.is_empty() { None } else { Some(v) };
    }

    inst.user_modified = true;
    inst.updated_at = gta_universal_core::timeutil::now_iso();

    repo.update(&inst).map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_installation(db_path: String, installation_id: i64) -> Result<(), String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::InstallationRepo::new(&conn);
    repo.delete(installation_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn launch_game(db_path: String, installation_id: i64) -> Result<String, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::InstallationRepo::new(&conn);

    let inst = repo
        .get(installation_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Installation not found".to_string())?;

    let exe = inst.executable_path.clone().ok_or_else(|| {
        "No executable configured for this game. Edit the game to set one.".to_string()
    })?;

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

    for env_var in &inst.env {
        command.env(&env_var.key, &env_var.value);
    }

    // On Linux, Windows games need a compatibility layer; warn but still attempt.
    #[cfg(target_os = "linux")]
    let launch_note = {
        if inst.launch_method == "wine" || inst.launch_method == "proton" {
            format!(
                "Launching via {} is not yet fully configured; attempting native execution.",
                inst.launch_method
            )
        } else {
            String::new()
        }
    };
    #[cfg(not(target_os = "linux"))]
    let launch_note = String::new();

    command
        .spawn()
        .map_err(|e| format!("Failed to launch game: {}", e))?;

    Ok(if launch_note.is_empty() {
        "Game launched successfully.".to_string()
    } else {
        launch_note
    })
}

fn get_default_scan_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    if let Some(home) = dirs::home_dir() {
        paths.push(home.join(".steam/steam/steamapps/common"));
        paths.push(home.join(".local/share/Steam/steamapps/common"));
        paths.push(home.join("Games"));
        paths.push(home.join(".wine/drive_c/Program Files (x86)/Steam/steamapps/common"));
        paths.push(home.join(".wine/drive_c/Program Files/Steam/steamapps/common"));
        paths.push(home.join(".wine/drive_c/Games"));
        paths.push(home.join(".wine/drive_c/Program Files (x86)/Rockstar Games"));
        paths.push(home.join(".wine/drive_c/Program Files/Rockstar Games"));
        paths.push(home.join(".wine/drive_c/Program Files (x86)/Epic Games"));
        paths.push(home.join(".wine/drive_c/Program Files/Epic Games"));
        paths.push(home.join(".wine/drive_c/GOG Games"));
    }

    if let Some(data_dir) = dirs::data_dir() {
        paths.push(data_dir.join("Steam/steamapps/common"));
    }

    if cfg!(target_os = "windows") {
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            let pf = PathBuf::from(program_files);
            paths.push(pf.join("Steam/steamapps/common"));
            paths.push(pf.join("Rockstar Games"));
            paths.push(pf.join("Epic Games"));
            paths.push(pf.join("GOG Games"));
        }
        if let Ok(program_files_x86) = std::env::var("ProgramFiles(x86)") {
            let pf86 = PathBuf::from(program_files_x86);
            paths.push(pf86.join("Steam/steamapps/common"));
            paths.push(pf86.join("Rockstar Games"));
            paths.push(pf86.join("Epic Games"));
        }
    }

    paths.push("/opt/steam/steamapps/common".into());
    paths.push("/usr/games".into());
    paths.push("/mnt/games".into());

    paths
}

#[allow(dead_code)]
fn detect_game_in_dir(dir: &Path) -> Option<DetectedInstall> {
    const EXE_NAMES: &[(&str, &str, Option<u32>)] = &[
        ("gta5", "GTA5.exe", Some(271590)),
        ("gta5", "GrandTheftAutoV.exe", Some(271590)),
        ("gta4", "GTAIV.exe", Some(12210)),
        ("gta4", "GTA4.exe", Some(12210)),
        ("gtasa", "gta_sa.exe", Some(12120)),
        ("gtasa", "gta-sa.exe", Some(12120)),
        ("gtasa", "GTA_SA.exe", Some(12120)),
        ("gtasa", "GTASA.exe", Some(12120)),
        ("gtavc", "gta-vc.exe", Some(12110)),
        ("gtavc", "gtavc.exe", Some(12110)),
        ("gtavc", "GTA-VC.exe", Some(12110)),
        ("gtavc", "GTAVC.exe", Some(12110)),
        ("gta3", "gta3.exe", Some(12100)),
        ("gta3", "Gta3.exe", Some(12100)),
        ("gta3", "gta_iii.exe", Some(12100)),
        ("gta3", "GTA3.exe", Some(12100)),
        ("gta3", "GTA_III.exe", Some(12100)),
        ("gtalcs", "gta_lcs.exe", None),
        ("gtalcs", "GTA_LCS.exe", None),
        ("gtavcs", "gta_vcs.exe", None),
        ("gtavcs", "GTA_VCS.exe", None),
    ];

    // First check directly in the directory
    for (game_id, exe_name, steam_app_id) in EXE_NAMES {
        let exe_path = dir.join(exe_name);
        if exe_path.exists() {
            return Some(DetectedInstall {
                game_id: game_id.to_string(),
                title: get_game_title(game_id),
                source: detect_source_from_path(dir),
                install_path: dir.to_string_lossy().to_string(),
                executable_path: Some(exe_path.to_string_lossy().to_string()),
                steam_app_id: *steam_app_id,
                suggested_launch_method: if cfg!(target_os = "linux") {
                    "wine".to_string()
                } else {
                    "native".to_string()
                },
                confidence: "high".to_string(),
                detail: format!("Found {} in {}", exe_name, dir.display()),
            });
        }
    }

    // Recursively search subdirectories (max depth 3 to avoid excessive scanning)
    for entry in WalkDir::new(dir)
        .max_depth(3)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.is_file() {
            if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                for (game_id, exe_name, steam_app_id) in EXE_NAMES {
                    if file_name.eq_ignore_ascii_case(exe_name) {
                        let install_root = path.parent().unwrap_or(dir);
                        return Some(DetectedInstall {
                            game_id: game_id.to_string(),
                            title: get_game_title(game_id),
                            source: detect_source_from_path(install_root),
                            install_path: install_root.to_string_lossy().to_string(),
                            executable_path: Some(path.to_string_lossy().to_string()),
                            steam_app_id: *steam_app_id,
                            suggested_launch_method: if cfg!(target_os = "linux") {
                                "wine".to_string()
                            } else {
                                "native".to_string()
                            },
                            confidence: "high".to_string(),
                            detail: format!("Found {} in {}", exe_name, install_root.display()),
                        });
                    }
                }
            }
        }
    }

    None
}

#[allow(dead_code)]
fn detect_game_from_exe(exe_path: &Path) -> Option<DetectedInstall> {
    let file_name = exe_path.file_name().and_then(|n| n.to_str())?;
    let dir = exe_path.parent()?;

    const EXE_NAMES: &[(&str, &str, Option<u32>)] = &[
        ("gta5", "GTA5.exe", Some(271590)),
        ("gta5", "GrandTheftAutoV.exe", Some(271590)),
        ("gta4", "GTAIV.exe", Some(12210)),
        ("gta4", "GTA4.exe", Some(12210)),
        ("gtasa", "gta_sa.exe", Some(12120)),
        ("gtasa", "gta-sa.exe", Some(12120)),
        ("gtasa", "GTA_SA.exe", Some(12120)),
        ("gtasa", "GTASA.exe", Some(12120)),
        ("gtavc", "gta-vc.exe", Some(12110)),
        ("gtavc", "gtavc.exe", Some(12110)),
        ("gtavc", "GTA-VC.exe", Some(12110)),
        ("gtavc", "GTAVC.exe", Some(12110)),
        ("gta3", "gta3.exe", Some(12100)),
        ("gta3", "Gta3.exe", Some(12100)),
        ("gta3", "gta_iii.exe", Some(12100)),
        ("gta3", "GTA3.exe", Some(12100)),
        ("gta3", "GTA_III.exe", Some(12100)),
        ("gtalcs", "gta_lcs.exe", None),
        ("gtalcs", "GTA_LCS.exe", None),
        ("gtavcs", "gta_vcs.exe", None),
        ("gtavcs", "GTA_VCS.exe", None),
    ];

    for (game_id, exe_name, steam_app_id) in EXE_NAMES {
        if file_name.eq_ignore_ascii_case(exe_name) {
            return Some(DetectedInstall {
                game_id: game_id.to_string(),
                title: get_game_title(game_id),
                source: detect_source_from_path(dir),
                install_path: dir.to_string_lossy().to_string(),
                executable_path: Some(exe_path.to_string_lossy().to_string()),
                steam_app_id: *steam_app_id,
                suggested_launch_method: if cfg!(target_os = "linux") {
                    "wine".to_string()
                } else {
                    "native".to_string()
                },
                confidence: "high".to_string(),
                detail: format!("Found {} at {}", exe_name, exe_path.display()),
            });
        }
    }

    None
}

#[allow(dead_code)]
fn get_game_title(game_id: &str) -> String {
    match game_id {
        "gta3" => "Grand Theft Auto III",
        "gtavc" => "Grand Theft Auto: Vice City",
        "gtasa" => "Grand Theft Auto: San Andreas",
        "gta4" => "Grand Theft Auto IV",
        "gta5" => "Grand Theft Auto V",
        "gtalcs" => "Grand Theft Auto: Liberty City Stories",
        "gtavcs" => "Grand Theft Auto: Vice City Stories",
        "gtacw" => "Grand Theft Auto: Chinatown Wars",
        "gtaadv" => "Grand Theft Auto Advance",
        "gta6" => "Grand Theft Auto VI",
        _ => game_id,
    }
    .to_string()
}

fn detect_source_from_path(path: &Path) -> String {
    let path_str = path.to_string_lossy().to_lowercase();
    if path_str.contains("steam") {
        "steam"
    } else if path_str.contains("epic") {
        "epic"
    } else if path_str.contains("gog") {
        "gog"
    } else if path_str.contains("rockstar") {
        "rockstar"
    } else {
        "custom"
    }
    .to_string()
}

#[allow(dead_code)]
fn get_steam_app_id(game_id: &str) -> Option<u32> {
    match game_id {
        "gta3" => Some(12100),
        "gtavc" => Some(12110),
        "gtasa" => Some(12120),
        "gta4" => Some(12210),
        "gta5" => Some(271590),
        _ => None,
    }
}

#[tauri::command]
async fn install_mod(
    db_path: String,
    request: InstallModRequest,
) -> Result<ModInstallResult, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager.install_mod(&request).map_err(|e| e.to_string())
}

#[tauri::command]
async fn uninstall_mod(db_path: String, mod_record_id: i64) -> Result<(), String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .uninstall_mod(mod_record_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn enable_mod(db_path: String, mod_record_id: i64) -> Result<Vec<ModFileBackup>, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager.enable_mod(mod_record_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn disable_mod(db_path: String, mod_record_id: i64) -> Result<(), String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .disable_mod(mod_record_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_installed_mods(db_path: String, game_id: String) -> Result<Vec<ModRecord>, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .get_installed_mods(&game_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_mod_catalog(
    db_path: String,
    filters: Option<ModCatalogFilters>,
) -> Result<Vec<ModCatalogEntry>, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .get_mod_catalog(filters.as_ref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_mod_catalog_entry(
    db_path: String,
    id: String,
) -> Result<Option<ModCatalogEntry>, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .get_mod_catalog_entry(&id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_mod_profile(
    db_path: String,
    request: CreateModProfileRequest,
) -> Result<i64, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .create_mod_profile(&request)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn switch_mod_profile(
    db_path: String,
    request: SwitchModProfileRequest,
) -> Result<(), String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .switch_mod_profile(&request)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_mod_profile_with_entries(
    db_path: String,
    profile_id: i64,
) -> Result<Option<ModProfileWithEntries>, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .get_mod_profile_with_entries(profile_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_mod_profiles(
    db_path: String,
    installation_id: i64,
) -> Result<Vec<ModProfile>, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::ModProfileRepo::new(&conn);
    repo.list_by_installation(installation_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn add_mod_to_profile(
    db_path: String,
    profile_id: i64,
    mod_record_id: i64,
    enabled: bool,
    load_order: i32,
) -> Result<i64, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .add_mod_to_profile(profile_id, mod_record_id, enabled, load_order)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn remove_mod_from_profile(
    db_path: String,
    profile_id: i64,
    mod_record_id: i64,
) -> Result<(), String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .remove_mod_from_profile(profile_id, mod_record_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_mod_downloads(
    db_path: String,
    game_id: String,
    limit: usize,
) -> Result<Vec<ModDownload>, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .get_mod_downloads(&game_id, limit)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_mod_conflicts(db_path: String, game_id: String) -> Result<Vec<ModConflict>, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .get_mod_conflicts(&game_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_mod_file_backups(
    db_path: String,
    mod_record_id: i64,
) -> Result<Vec<ModFileBackup>, String> {
    let manager = ModManager::new(PathBuf::from(&db_path));
    manager
        .get_mod_file_backups(mod_record_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_mod_catalog_categories(db_path: String) -> Result<Vec<String>, String> {
    let db = Database::new(&db_path).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let repo = gta_universal_core::db::ModCatalogRepo::new(&conn);
    repo.list_categories().map_err(|e| e.to_string())
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            open_remote_play,
            open_remote_play_window,
            remote_play_url,
            open_folder,
            get_database_path,
            initialize_database,
            get_library_stats,
            list_catalog_games,
            list_installations,
            create_installation,
            seed_catalog,
            pick_folder,
            pick_file,
            scan_for_games,
            detect_game_from_path,
            add_game_installation,
            update_installation,
            delete_installation,
            launch_game,
            get_system_metrics,
            discover_saves,
            create_save_backup,
            list_save_backups,
            restore_save_backup,
            install_mod,
            uninstall_mod,
            enable_mod,
            disable_mod,
            list_installed_mods,
            list_mod_catalog,
            get_mod_catalog_entry,
            create_mod_profile,
            switch_mod_profile,
            get_mod_profile_with_entries,
            list_mod_profiles,
            add_mod_to_profile,
            remove_mod_from_profile,
            list_mod_downloads,
            list_mod_conflicts,
            list_mod_file_backups,
            get_mod_catalog_categories
        ])
        .setup(|app| {
            let _handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let db_path = get_database_path();
                if let Err(e) = initialize_database(db_path.clone()).await {
                    tracing::error!("Failed to initialize database: {}", e);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
