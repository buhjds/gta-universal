use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogGame {
    pub id: String,
    pub title: String,
    pub alt_titles: Vec<String>,
    pub release_year: Option<i32>,
    pub release_label: String,
    pub universe: String,
    pub generation: String,
    pub genre: String,
    pub developer: String,
    pub publisher: String,
    pub short_description: String,
    pub long_description: String,
    pub original_platforms: Vec<String>,
    pub pc_support: String,
    pub pc_notes: String,
    pub launch_notes: String,
    pub steam_app_ids: Vec<u32>,
    pub exe_names: Vec<String>,
    pub folder_names: Vec<String>,
    pub online_multiplayer: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Installation {
    pub id: i64,
    pub game_id: String,
    pub source: String,
    pub install_path: Option<String>,
    pub executable_path: Option<String>,
    pub working_directory: Option<String>,
    pub launch_method: String,
    pub runtime_path: Option<String>,
    pub prefix_path: Option<String>,
    pub steam_app_id: Option<i64>,
    pub arguments: Vec<String>,
    pub env: Vec<EnvVar>,
    pub status: String,
    pub favorite: bool,
    pub notes: String,
    pub artwork_path: Option<String>,
    pub compatibility_rating: String,
    pub user_modified: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EnvVar {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEntry {
    pub game: CatalogGame,
    pub installation: Option<Installation>,
    pub playtime_seconds: i64,
    pub last_played: Option<String>,
    pub can_launch: bool,
    pub launch_label: String,
    pub launch_block_reason: Option<String>,
    pub availability: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchSession {
    pub id: i64,
    pub installation_id: Option<i64>,
    pub game_id: String,
    pub game_title: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub exit_code: Option<i32>,
    pub pid: Option<i64>,
    pub executable_path: Option<String>,
    pub launch_method: String,
    pub runtime_path: Option<String>,
    pub success: Option<bool>,
    pub error: Option<String>,
    pub running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatProfile {
    pub id: i64,
    pub game_id: String,
    pub installation_id: Option<i64>,
    pub name: String,
    pub os: String,
    pub launch_method: String,
    pub runtime_path: Option<String>,
    pub prefix_path: Option<String>,
    pub arguments: Vec<String>,
    pub env: Vec<EnvVar>,
    pub graphics_api: Option<String>,
    pub use_dxvk: bool,
    pub use_vkd3d: bool,
    pub rating: String,
    pub notes: String,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceProfile {
    pub id: i64,
    pub game_id: String,
    pub name: String,
    pub resolution: Option<String>,
    pub window_mode: Option<String>,
    pub vsync: Option<String>,
    pub fps_limit: Option<i64>,
    pub env: Vec<EnvVar>,
    pub arguments: Vec<String>,
    pub use_mangohud: bool,
    pub notes: String,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBackup {
    pub id: i64,
    pub game_id: String,
    pub label: String,
    pub note: String,
    pub directory: String,
    pub file_count: i64,
    pub bytes: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModRecord {
    pub id: i64,
    pub game_id: String,
    pub name: String,
    pub version: String,
    pub notes: String,
    pub source_path: String,
    pub stored_path: String,
    pub enabled: bool,
    pub executable_warning: bool,
    pub online_ack: bool,
    pub installed_files: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppNotification {
    pub id: i64,
    pub level: String,
    pub title: String,
    pub body: String,
    pub created_at: String,
    pub read: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub catalog_count: i64,
    pub installed_count: i64,
    pub favorite_count: i64,
    pub playtime_seconds: i64,
    pub recent_title: Option<String>,
    pub running_title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedInstall {
    pub game_id: String,
    pub title: String,
    pub source: String,
    pub install_path: String,
    pub executable_path: Option<String>,
    pub steam_app_id: Option<u32>,
    pub suggested_launch_method: String,
    pub confidence: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub kind: String,
    pub name: String,
    pub path: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemReport {
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub cpu_model: String,
    pub logical_cpus: usize,
    pub memory_total_bytes: Option<u64>,
    pub memory_available_bytes: Option<u64>,
    pub gpus: Vec<String>,
    pub vulkan: String,
    pub directx: String,
    pub runtimes: Vec<RuntimeInfo>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceSample {
    pub sampled_at: String,
    pub cpu_percent: Option<f64>,
    pub memory_used_bytes: Option<u64>,
    pub memory_total_bytes: Option<u64>,
    pub process_rss_bytes: Option<u64>,
    pub game_pid: Option<i64>,
    pub game_title: Option<String>,
    pub session_seconds: Option<i64>,
    pub fps: Option<f64>,
    pub fps_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureStatus {
    pub area: String,
    pub state: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRequest {
    pub game_id: String,
    pub source: String,
    pub install_path: Option<String>,
    pub executable_path: Option<String>,
    pub working_directory: Option<String>,
    pub launch_method: String,
    pub runtime_path: Option<String>,
    pub prefix_path: Option<String>,
    pub steam_app_id: Option<u32>,
    pub arguments: Vec<String>,
    pub env: Vec<EnvVar>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchOutcome {
    pub session_id: i64,
    pub pid: u32,
    pub game_title: String,
    pub launch_method: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticEvent {
    pub id: i64,
    pub action: String,
    pub game_id: Option<String>,
    pub runtime: Option<String>,
    pub exit_code: Option<i32>,
    pub message: String,
    pub detail: Option<String>,
    pub created_at: String,
}
