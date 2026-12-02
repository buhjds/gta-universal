export interface CatalogGame {
  id: string;
  title: string;
  alt_titles: string[];
  release_year: number | null;
  release_label: string;
  universe: string;
  generation: string;
  genre: string;
  developer: string;
  publisher: string;
  short_description: string;
  long_description: string;
  original_platforms: string[];
  pc_support: string;
  pc_notes: string;
  launch_notes: string;
  steam_app_ids: number[];
  exe_names: string[];
  folder_names: string[];
  online_multiplayer: boolean;
  sort_order: number;
}

export interface Installation {
  id: number;
  game_id: string;
  source: string;
  install_path: string | null;
  executable_path: string | null;
  working_directory: string | null;
  launch_method: string;
  runtime_path: string | null;
  prefix_path: string | null;
  steam_app_id: number | null;
  arguments: string[];
  env: EnvVar[];
  status: string;
  favorite: boolean;
  notes: string;
  artwork_path: string | null;
  compatibility_rating: string;
  user_modified: boolean;
  created_at: string;
  updated_at: string;
}

export interface EnvVar {
  key: string;
  value: string;
}

export interface LibraryStats {
  catalog_count: number;
  installed_count: number;
  favorite_count: number;
  playtime_seconds: number;
  recent_title: string | null;
  running_title: string | null;
}

export interface CompatProfile {
  id: number;
  game_id: string;
  installation_id: number | null;
  name: string;
  os: string;
  launch_method: string;
  runtime_path: string | null;
  prefix_path: string | null;
  arguments: string[];
  env: EnvVar[];
  graphics_api: string | null;
  use_dxvk: boolean;
  use_vkd3d: boolean;
  rating: string;
  notes: string;
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

export interface PerformanceProfile {
  id: number;
  game_id: string;
  name: string;
  resolution: string | null;
  window_mode: string | null;
  vsync: string | null;
  fps_limit: number | null;
  env: EnvVar[];
  arguments: string[];
  use_mangohud: boolean;
  notes: string;
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

export interface SaveBackup {
  id: number;
  game_id: string;
  label: string;
  note: string;
  directory: string;
  file_count: number;
  bytes: number;
  created_at: string;
}

export interface ModRecord {
  id: number;
  game_id: string;
  name: string;
  version: string;
  notes: string;
  source_path: string;
  stored_path: string;
  enabled: boolean;
  executable_warning: boolean;
  online_ack: boolean;
  installed_files: string[];
  created_at: string;
  updated_at: string;
}

export interface AppNotification {
  id: number;
  level: string;
  title: string;
  body: string;
  created_at: string;
  read: boolean;
}

export interface DetectedInstall {
  game_id: string;
  title: string;
  source: string;
  install_path: string;
  executable_path: string | null;
  steam_app_id: number | null;
  suggested_launch_method: string;
  confidence: string;
  detail: string;
}

export interface FileFilter {
  name: string;
  extensions: string[];
}

export interface AddGameInstallationRequest {
  install_path: string;
  executable_path?: string;
  game_id?: string;
  source?: string;
  launch_method?: string;
}

export interface UpdateInstallationRequest {
  executable_path?: string;
  working_directory?: string;
  launch_method?: string;
  runtime_path?: string;
  prefix_path?: string;
  arguments?: string[];
  env?: EnvVar[];
  notes?: string;
  favorite?: boolean;
  compatibility_rating?: string;
  artwork_path?: string;
}

export interface SystemMetrics {
  cpuUsagePercent: number;
  memoryUsedBytes: number;
  memoryTotalBytes: number;
  memoryUsagePercent: number;
  gpuInfo: string | null;
  available: boolean;
  message: string;
}

export interface DiscoveredSave {
  gameId: string;
  path: string;
  fileCount: number;
  bytes: number;
}

export interface SaveBackup {
  id: number;
  gameId: string;
  label: string;
  note: string;
  directory: string;
  fileCount: number;
  bytes: number;
  createdAt: string;
}

export interface ModCatalogEntry {
  id: string;
  name: string;
  description: string;
  author: string;
  version: string;
  category: string;
  supported_games: string[];
  supported_versions: string;
  preview_image: string | null;
  source_url: string;
  download_url: string | null;
  dependencies: string[];
  tags: string[];
  file_size_bytes: number | null;
  file_hash: string | null;
  is_official: boolean;
  created_at: string;
  updated_at: string;
}

export interface ModCatalogFilters {
  game_id?: string;
  category?: string;
  author?: string;
  search?: string;
  installed_only: boolean;
  official_only: boolean;
}

export interface ModRecord {
  id: number;
  game_id: string;
  name: string;
  version: string;
  notes: string;
  source_path: string;
  stored_path: string;
  enabled: boolean;
  executable_warning: boolean;
  online_ack: boolean;
  installed_files: string[];
  created_at: string;
  updated_at: string;
}

export interface ModProfile {
  id: number;
  game_id: string;
  installation_id: number;
  name: string;
  description: string;
  is_default: boolean;
  created_at: string;
  updated_at: string;
}

export interface ModProfileEntry {
  id: number;
  profile_id: number;
  mod_record_id: number;
  enabled: boolean;
  load_order: number;
  created_at: string;
}

export interface ModProfileWithEntries {
  profile: ModProfile;
  entries: ModProfileEntry[];
}

export interface CreateModProfileRequest {
  game_id: string;
  installation_id: number;
  name: string;
  description: string;
  is_default: boolean;
}

export interface SwitchModProfileRequest {
  profile_id: number;
  game_id: string;
  installation_id: number;
}

export interface InstallModRequest {
  mod_catalog_id: string;
  game_id: string;
  installation_id: number;
  target_profile_id?: number;
  auto_enable: boolean;
}

export interface ModFileBackup {
  id: number;
  mod_record_id: number;
  original_path: string;
  backup_path: string;
  file_hash: string | null;
  file_size_bytes: number | null;
  created_at: string;
}

export interface ModDownload {
  id: number;
  mod_catalog_id: string;
  game_id: string;
  installation_id: number | null;
  status: string;
  progress_percent: number;
  bytes_downloaded: number;
  total_bytes: number | null;
  error_message: string | null;
  destination_path: string | null;
  started_at: string;
  completed_at: string | null;
}

export interface ModConflict {
  id: number;
  mod_record_id: number;
  conflicting_mod_record_id: number;
  conflict_type: string;
  description: string;
  severity: string;
  created_at: string;
}

export interface ModInstallResult {
  mod_record_id: number;
  installed_files: string[];
  backups_created: ModFileBackup[];
  warnings: string[];
  dependencies_resolved: ModDependency[];
  conflicts_detected: ModConflict[];
}

export interface ModDependency {
  id: number;
  mod_record_id: number;
  required_mod_catalog_id: string;
  required_version: string | null;
  is_optional: boolean;
  created_at: string;
}

export interface ImportRequest {
  game_id: string;
  source: string;
  install_path: string | null;
  executable_path: string | null;
  working_directory: string | null;
  launch_method: string;
  runtime_path: string | null;
  prefix_path: string | null;
  steam_app_id: number | null;
  arguments: string[];
  env: EnvVar[];
  notes: string;
}

export type NavItem = 'dashboard' | 'library' | 'installations' | 'compatibility' | 'mods' | 'performance' | 'saves' | 'remoteplay' | 'settings';

export interface NavSection {
  id: NavItem;
  label: string;
  icon: React.ReactNode;
  badge?: number;
}