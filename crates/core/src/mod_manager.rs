use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use walkdir::WalkDir;
use zip::ZipArchive;

use crate::db::{
    ModCatalogRepo, ModConflictRepo, ModDependencyRepo, ModDownloadRepo, ModFileBackupRepo,
    ModProfileEntryRepo, ModProfileRepo, ModRecordRepo,
};
use crate::error::CoreResult;
use crate::models::*;
use crate::timeutil::now_iso;

const MAX_ARCHIVE_SIZE: u64 = 2 * 1024 * 1024 * 1024;
const MAX_FILES_IN_ARCHIVE: usize = 10000;
const MAX_PATH_LENGTH: usize = 260;

#[derive(Debug, Clone)]
pub struct ModManager {
    db_path: PathBuf,
}

impl ModManager {
    pub fn new(db_path: PathBuf) -> Self {
        Self { db_path }
    }

    fn get_conn(&self) -> CoreResult<Arc<Mutex<Connection>>> {
        let conn = Connection::open_with_flags(
            &self.db_path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE
                | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX
                | rusqlite::OpenFlags::SQLITE_OPEN_URI,
        )?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        Ok(Arc::new(Mutex::new(conn)))
    }

    pub fn install_mod(&self, request: &InstallModRequest) -> CoreResult<ModInstallResult> {
        let conn = self.get_conn()?;
        let mod_record_repo = ModRecordRepo::new(&conn);
        let mod_catalog_repo = ModCatalogRepo::new(&conn);
        let mod_dependency_repo = ModDependencyRepo::new(&conn);
        let mod_conflict_repo = ModConflictRepo::new(&conn);
        let mod_download_repo = ModDownloadRepo::new(&conn);
        let installation_repo = crate::db::InstallationRepo::new(&conn);

        let installation = installation_repo
            .get(request.installation_id)?
            .ok_or_else(|| crate::error::CoreError::NotFound("Installation not found".into()))?;

        let catalog_entry = mod_catalog_repo
            .get(&request.mod_catalog_id)?
            .ok_or_else(|| {
                crate::error::CoreError::NotFound("Mod catalog entry not found".into())
            })?;

        let stored_path = self.get_mod_storage_path(&installation, &catalog_entry)?;

        self.extract_archive_safely(&catalog_entry, &stored_path)?;

        let installed_files = self.get_installed_files(&stored_path)?;

        let now = now_iso();
        let mod_record = ModRecord {
            id: 0,
            game_id: request.game_id.clone(),
            name: catalog_entry.name.clone(),
            version: catalog_entry.version.clone(),
            notes: catalog_entry.description.clone(),
            source_path: catalog_entry.download_url.clone().unwrap_or_default(),
            stored_path: stored_path.to_string_lossy().to_string(),
            enabled: request.auto_enable,
            executable_warning: false,
            online_ack: false,
            installed_files: installed_files.clone(),
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        let mod_record_id = mod_record_repo.insert(&mod_record)?;

        let mut backups_created = Vec::new();
        let mut warnings = Vec::new();
        let mut dependencies_resolved = Vec::new();
        let mut conflicts_detected = Vec::new();

        if request.auto_enable {
            let (backups, warn) =
                self.enable_mod_internal(&conn, mod_record_id, &installed_files)?;
            backups_created = backups;
            warnings = warn;
        }

        for dep_id in &catalog_entry.dependencies {
            let dep = ModDependency {
                id: 0,
                mod_record_id,
                required_mod_catalog_id: dep_id.clone(),
                required_version: None,
                is_optional: false,
                created_at: now_iso(),
            };
            mod_dependency_repo.insert(&dep)?;
            dependencies_resolved.push(dep);
        }

        let existing_mods = mod_record_repo.list_by_game(&request.game_id)?;
        for existing in existing_mods {
            if existing.id != mod_record_id && existing.enabled {
                for installed_file in &installed_files {
                    if existing.installed_files.contains(installed_file) {
                        let conflict = ModConflict {
                            id: 0,
                            mod_record_id,
                            conflicting_mod_record_id: existing.id,
                            conflict_type: "file".to_string(),
                            description: format!("Both mods modify: {}", installed_file),
                            severity: "warning".to_string(),
                            created_at: now_iso(),
                        };
                        mod_conflict_repo.insert(&conflict)?;
                        conflicts_detected.push(conflict);
                    }
                }
            }
        }

        let download = ModDownload {
            id: 0,
            mod_catalog_id: request.mod_catalog_id.clone(),
            game_id: request.game_id.clone(),
            installation_id: Some(request.installation_id),
            status: "completed".to_string(),
            progress_percent: 100,
            bytes_downloaded: installed_files.iter().map(|f| f.len() as i64).sum::<i64>(),
            total_bytes: Some(installed_files.iter().map(|f| f.len() as i64).sum::<i64>()),
            error_message: None,
            destination_path: Some(stored_path.to_string_lossy().to_string()),
            started_at: now_iso(),
            completed_at: Some(now_iso()),
        };
        mod_download_repo.insert(&download)?;

        if let Some(profile_id) = request.target_profile_id {
            let profile_entry = ModProfileEntry {
                id: 0,
                profile_id,
                mod_record_id,
                enabled: request.auto_enable,
                load_order: 0,
                created_at: now_iso(),
            };
            let entry_repo = ModProfileEntryRepo::new(&conn);
            entry_repo.insert(&profile_entry)?;
        }

        Ok(ModInstallResult {
            mod_record_id,
            installed_files,
            backups_created,
            warnings,
            dependencies_resolved,
            conflicts_detected,
        })
    }

    pub fn uninstall_mod(&self, mod_record_id: i64) -> CoreResult<()> {
        let conn = self.get_conn()?;
        let mod_record_repo = ModRecordRepo::new(&conn);
        let mod_file_backup_repo = ModFileBackupRepo::new(&conn);
        let mod_dependency_repo = ModDependencyRepo::new(&conn);
        let mod_conflict_repo = ModConflictRepo::new(&conn);
        let profile_entry_repo = ModProfileEntryRepo::new(&conn);

        let mod_record = mod_record_repo
            .get(mod_record_id)?
            .ok_or_else(|| crate::error::CoreError::NotFound("Mod record not found".into()))?;

        self.disable_mod_internal(&conn, mod_record_id)?;

        mod_record_repo.delete(mod_record_id)?;
        mod_file_backup_repo.delete_by_mod(mod_record_id)?;
        mod_dependency_repo.delete_by_mod(mod_record_id)?;
        mod_conflict_repo.delete_by_mod(mod_record_id)?;
        profile_entry_repo.delete_by_profile(mod_record_id)?;

        let stored_path = PathBuf::from(&mod_record.stored_path);
        if stored_path.exists() {
            fs::remove_dir_all(&stored_path).ok();
        }

        Ok(())
    }

    pub fn enable_mod(&self, mod_record_id: i64) -> CoreResult<Vec<ModFileBackup>> {
        let conn = self.get_conn()?;
        let mod_record_repo = ModRecordRepo::new(&conn);

        let mod_record = mod_record_repo
            .get(mod_record_id)?
            .ok_or_else(|| crate::error::CoreError::NotFound("Mod record not found".into()))?;

        let (backups, _) =
            self.enable_mod_internal(&conn, mod_record_id, &mod_record.installed_files)?;
        Ok(backups)
    }

    pub fn disable_mod(&self, mod_record_id: i64) -> CoreResult<()> {
        let conn = self.get_conn()?;
        self.disable_mod_internal(&conn, mod_record_id)
    }

    fn enable_mod_internal(
        &self,
        conn: &Arc<Mutex<Connection>>,
        mod_record_id: i64,
        installed_files: &[String],
    ) -> CoreResult<(Vec<ModFileBackup>, Vec<String>)> {
        let mod_record_repo = ModRecordRepo::new(conn);
        let mod_file_backup_repo = ModFileBackupRepo::new(conn);

        let mut mod_record = mod_record_repo
            .get(mod_record_id)?
            .ok_or_else(|| crate::error::CoreError::NotFound("Mod record not found".into()))?;

        if mod_record.enabled {
            return Ok((Vec::new(), vec!["Mod already enabled".to_string()]));
        }

        let mut backups = Vec::new();
        let warnings = Vec::new();

        for file in installed_files {
            let source_path = PathBuf::from(&mod_record.stored_path).join(file);
            let target_path = self.get_game_file_path(&mod_record, file)?;

            if target_path.exists() {
                let backup_dir = self.get_backup_dir(&mod_record)?;
                fs::create_dir_all(&backup_dir)?;

                let backup_filename = format!("{}.bak", file.replace('/', "_"));
                let backup_path = backup_dir.join(&backup_filename);

                fs::copy(&target_path, &backup_path)?;

                let file_hash = self.calculate_file_hash(&target_path)?;
                let file_size = fs::metadata(&target_path)?.len() as i64;

                let backup = ModFileBackup {
                    id: 0,
                    mod_record_id,
                    original_path: target_path.to_string_lossy().to_string(),
                    backup_path: backup_path.to_string_lossy().to_string(),
                    file_hash: Some(file_hash),
                    file_size_bytes: Some(file_size),
                    created_at: now_iso(),
                };

                mod_file_backup_repo.insert(&backup)?;
                backups.push(backup);
            }

            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&source_path, &target_path)?;
        }

        mod_record.enabled = true;
        mod_record.updated_at = now_iso();
        mod_record_repo.update(&mod_record)?;

        Ok((backups, warnings))
    }

    fn disable_mod_internal(
        &self,
        conn: &Arc<Mutex<Connection>>,
        mod_record_id: i64,
    ) -> CoreResult<()> {
        let mod_record_repo = ModRecordRepo::new(conn);
        let mod_file_backup_repo = ModFileBackupRepo::new(conn);

        let mut mod_record = mod_record_repo
            .get(mod_record_id)?
            .ok_or_else(|| crate::error::CoreError::NotFound("Mod record not found".into()))?;

        if !mod_record.enabled {
            return Ok(());
        }

        let backups = mod_file_backup_repo.list_by_mod(mod_record_id)?;

        for backup in backups {
            let backup_path = PathBuf::from(&backup.backup_path);
            let original_path = PathBuf::from(&backup.original_path);

            if backup_path.exists() {
                if let Some(parent) = original_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&backup_path, &original_path)?;
            }
        }

        mod_record.enabled = false;
        mod_record.updated_at = now_iso();
        mod_record_repo.update(&mod_record)?;

        Ok(())
    }

    pub fn create_mod_profile(&self, request: &CreateModProfileRequest) -> CoreResult<i64> {
        let conn = self.get_conn()?;
        let profile_repo = ModProfileRepo::new(&conn);

        let now = now_iso();
        let profile = ModProfile {
            id: 0,
            game_id: request.game_id.clone(),
            installation_id: request.installation_id,
            name: request.name.clone(),
            description: request.description.clone(),
            is_default: request.is_default,
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        let profile_id = profile_repo.insert(&profile)?;

        if request.is_default {
            profile_repo.set_default(request.installation_id, profile_id)?;
        }

        Ok(profile_id)
    }

    pub fn switch_mod_profile(&self, request: &SwitchModProfileRequest) -> CoreResult<()> {
        let conn = self.get_conn()?;
        let profile_repo = ModProfileRepo::new(&conn);
        let entry_repo = ModProfileEntryRepo::new(&conn);
        let mod_record_repo = ModRecordRepo::new(&conn);

        let profile = profile_repo
            .get(request.profile_id)?
            .ok_or_else(|| crate::error::CoreError::NotFound("Profile not found".into()))?;

        if profile.installation_id != request.installation_id {
            return Err(crate::error::CoreError::InvalidInput(
                "Profile does not belong to this installation".into(),
            ));
        }

        let all_profiles = profile_repo.list_by_installation(request.installation_id)?;
        for p in all_profiles {
            if p.id != request.profile_id && p.is_default {
                let mut p = p;
                p.is_default = false;
                p.updated_at = now_iso();
                profile_repo.update(&p)?;
            }
        }

        let mut target_profile = profile;
        target_profile.is_default = true;
        target_profile.updated_at = now_iso();
        profile_repo.update(&target_profile)?;

        let entries = entry_repo.list_by_profile(request.profile_id)?;

        let all_mods = mod_record_repo.list_by_game(&request.game_id)?;
        for mod_record in all_mods {
            let entry = entries.iter().find(|e| e.mod_record_id == mod_record.id);
            let should_enable = entry.map(|e| e.enabled).unwrap_or(false);

            if mod_record.enabled != should_enable {
                if should_enable {
                    self.enable_mod(mod_record.id)?;
                } else {
                    self.disable_mod(mod_record.id)?;
                }
            }
        }

        Ok(())
    }

    pub fn get_mod_profile_with_entries(
        &self,
        profile_id: i64,
    ) -> CoreResult<Option<ModProfileWithEntries>> {
        let conn = self.get_conn()?;
        let profile_repo = ModProfileRepo::new(&conn);
        let entry_repo = ModProfileEntryRepo::new(&conn);

        let profile = profile_repo.get(profile_id)?;
        if let Some(profile) = profile {
            let entries = entry_repo.list_by_profile(profile_id)?;
            Ok(Some(ModProfileWithEntries { profile, entries }))
        } else {
            Ok(None)
        }
    }

    pub fn add_mod_to_profile(
        &self,
        profile_id: i64,
        mod_record_id: i64,
        enabled: bool,
        load_order: i32,
    ) -> CoreResult<i64> {
        let conn = self.get_conn()?;
        let entry_repo = ModProfileEntryRepo::new(&conn);

        let entry = ModProfileEntry {
            id: 0,
            profile_id,
            mod_record_id,
            enabled,
            load_order,
            created_at: now_iso(),
        };

        entry_repo.insert(&entry)
    }

    pub fn remove_mod_from_profile(&self, profile_id: i64, mod_record_id: i64) -> CoreResult<()> {
        let conn = self.get_conn()?;
        let entry_repo = ModProfileEntryRepo::new(&conn);

        let entries = entry_repo.list_by_profile(profile_id)?;
        for entry in entries {
            if entry.mod_record_id == mod_record_id {
                entry_repo.delete(entry.id)?;
            }
        }
        Ok(())
    }

    pub fn get_installed_mods(&self, game_id: &str) -> CoreResult<Vec<ModRecord>> {
        let conn = self.get_conn()?;
        let mod_record_repo = ModRecordRepo::new(&conn);
        mod_record_repo.list_by_game(game_id)
    }

    pub fn get_mod_catalog(
        &self,
        filters: Option<&ModCatalogFilters>,
    ) -> CoreResult<Vec<ModCatalogEntry>> {
        let conn = self.get_conn()?;
        let mod_catalog_repo = ModCatalogRepo::new(&conn);
        mod_catalog_repo.list(filters)
    }

    pub fn get_mod_catalog_entry(&self, id: &str) -> CoreResult<Option<ModCatalogEntry>> {
        let conn = self.get_conn()?;
        let mod_catalog_repo = ModCatalogRepo::new(&conn);
        mod_catalog_repo.get(id)
    }

    pub fn get_mod_downloads(&self, game_id: &str, limit: usize) -> CoreResult<Vec<ModDownload>> {
        let conn = self.get_conn()?;
        let mod_download_repo = ModDownloadRepo::new(&conn);
        mod_download_repo.list_by_game(game_id, limit)
    }

    pub fn get_mod_conflicts(&self, game_id: &str) -> CoreResult<Vec<ModConflict>> {
        let conn = self.get_conn()?;
        let mod_conflict_repo = ModConflictRepo::new(&conn);
        mod_conflict_repo.list_all_for_game(game_id)
    }

    pub fn get_mod_file_backups(&self, mod_record_id: i64) -> CoreResult<Vec<ModFileBackup>> {
        let conn = self.get_conn()?;
        let mod_file_backup_repo = ModFileBackupRepo::new(&conn);
        mod_file_backup_repo.list_by_mod(mod_record_id)
    }

    fn get_mod_storage_path(
        &self,
        installation: &Installation,
        catalog_entry: &ModCatalogEntry,
    ) -> CoreResult<PathBuf> {
        let base_dir = installation.install_path.as_ref().ok_or_else(|| {
            crate::error::CoreError::InvalidInput("Installation path not set".into())
        })?;

        let mod_dir = PathBuf::from(base_dir).join("mods").join(&catalog_entry.id);
        fs::create_dir_all(&mod_dir)?;
        Ok(mod_dir)
    }

    fn get_game_file_path(&self, mod_record: &ModRecord, file: &str) -> CoreResult<PathBuf> {
        let conn = self.get_conn()?;
        let installation_repo = crate::db::InstallationRepo::new(&conn);

        let installation = installation_repo
            .list_by_game(&mod_record.game_id)?
            .into_iter()
            .find(|i| i.status == "installed")
            .ok_or_else(|| {
                crate::error::CoreError::NotFound("No installed installation found".into())
            })?;

        let base_dir = installation.install_path.ok_or_else(|| {
            crate::error::CoreError::InvalidInput("Installation path not set".into())
        })?;

        Ok(PathBuf::from(base_dir).join(file))
    }

    fn get_backup_dir(&self, mod_record: &ModRecord) -> CoreResult<PathBuf> {
        let conn = self.get_conn()?;
        let installation_repo = crate::db::InstallationRepo::new(&conn);

        let installation = installation_repo
            .list_by_game(&mod_record.game_id)?
            .into_iter()
            .find(|i| i.status == "installed")
            .ok_or_else(|| {
                crate::error::CoreError::NotFound("No installed installation found".into())
            })?;

        let base_dir = installation.install_path.ok_or_else(|| {
            crate::error::CoreError::InvalidInput("Installation path not set".into())
        })?;

        Ok(PathBuf::from(base_dir)
            .join("mods")
            .join(".backups")
            .join(mod_record.id.to_string()))
    }

    fn extract_archive_safely(
        &self,
        catalog_entry: &ModCatalogEntry,
        target_dir: &Path,
    ) -> CoreResult<()> {
        let download_url = catalog_entry.download_url.clone().ok_or_else(|| {
            crate::error::CoreError::InvalidInput("No download URL for mod".into())
        })?;

        let archive_path = self.download_archive(&download_url)?;

        let file = fs::File::open(&archive_path)?;
        let mut archive = ZipArchive::new(file)?;

        if archive.len() > MAX_FILES_IN_ARCHIVE {
            return Err(crate::error::CoreError::InvalidInput(format!(
                "Archive contains too many files: {} > {}",
                archive.len(),
                MAX_FILES_IN_ARCHIVE
            )));
        }

        let mut total_size: u64 = 0;
        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            total_size += file.size();
            if total_size > MAX_ARCHIVE_SIZE {
                return Err(crate::error::CoreError::InvalidInput(
                    "Archive size exceeds limit".into(),
                ));
            }

            let file_path = file.name();
            if file_path.len() > MAX_PATH_LENGTH {
                return Err(crate::error::CoreError::InvalidInput(
                    "File path too long".into(),
                ));
            }

            if file_path.contains("..") || Path::new(file_path).is_absolute() {
                return Err(crate::error::CoreError::InvalidInput(
                    "Path traversal attempt detected".into(),
                ));
            }

            if file_path.ends_with('/') {
                continue;
            }

            let extracted_path = target_dir.join(file_path);
            if let Some(parent) = extracted_path.parent() {
                fs::create_dir_all(parent)?;
            }

            let mut outfile = fs::File::create(&extracted_path)?;
            std::io::copy(&mut file, &mut outfile)?;
        }

        fs::remove_file(&archive_path).ok();
        Ok(())
    }

    fn download_archive(&self, url: &str) -> CoreResult<PathBuf> {
        let client = reqwest::blocking::Client::new();
        let response = client.get(url).send()?;

        if !response.status().is_success() {
            return Err(crate::error::CoreError::msg(format!(
                "Failed to download: {}",
                response.status()
            )));
        }

        let temp_dir = std::env::temp_dir();
        let filename = url.split('/').next_back().unwrap_or("mod.zip");
        let archive_path = temp_dir.join(filename);

        let mut file = fs::File::create(&archive_path)?;
        let mut content = response;
        std::io::copy(&mut content, &mut file)?;

        Ok(archive_path)
    }

    fn get_installed_files(&self, mod_dir: &Path) -> CoreResult<Vec<String>> {
        let mut files = Vec::new();
        for entry in WalkDir::new(mod_dir).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let path = entry.path();
                if let Ok(relative) = path.strip_prefix(mod_dir) {
                    files.push(relative.to_string_lossy().to_string());
                }
            }
        }
        Ok(files)
    }

    fn calculate_file_hash(&self, path: &Path) -> CoreResult<String> {
        use sha2::{Digest, Sha256};
        let mut file = fs::File::open(path)?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher)?;
        Ok(format!("{:x}", hasher.finalize()))
    }
}
