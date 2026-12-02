use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSignature {
    pub game_id: String,
    pub title: String,
    pub steam_app_ids: Vec<u32>,
    pub executable_names: Vec<String>,
    pub executable_product_names: Vec<String>,
    pub required_directories: Vec<String>,
    pub required_files: Vec<String>,
    pub optional_directories: Vec<String>,
    pub optional_files: Vec<String>,
    pub resource_archives: Vec<String>,
    pub executable_descriptions: Vec<String>,
}

impl GameSignature {
    pub fn all() -> Vec<Self> {
        vec![
            Self {
                game_id: "gta3".to_string(),
                title: "Grand Theft Auto III".to_string(),
                steam_app_ids: vec![12100],
                executable_names: vec![
                    "gta3.exe".to_string(),
                    "Gta3.exe".to_string(),
                    "GTA3.exe".to_string(),
                    "gta_iii.exe".to_string(),
                    "GTA_III.exe".to_string(),
                ],
                executable_product_names: vec![
                    "Grand Theft Auto III".to_string(),
                    "GTA III".to_string(),
                ],
                required_directories: vec![
                    "models".to_string(),
                    "data".to_string(),
                    "audio".to_string(),
                    "anim".to_string(),
                ],
                required_files: vec![
                    "default.dat".to_string(),
                    "gta.dat".to_string(),
                    "handling.cfg".to_string(),
                    "data/carcols.dat".to_string(),
                    "data/ped.dat".to_string(),
                ],
                optional_directories: vec!["text".to_string(), "scripts".to_string()],
                optional_files: vec!["vehicles.ide".to_string(), "peds.ide".to_string()],
                resource_archives: vec![
                    "models/gta3.img".to_string(),
                    "models/gta_int.img".to_string(),
                    "txd.img".to_string(),
                ],
                executable_descriptions: vec!["Grand Theft Auto III".to_string()],
            },
            Self {
                game_id: "gtavc".to_string(),
                title: "Grand Theft Auto: Vice City".to_string(),
                steam_app_ids: vec![12110],
                executable_names: vec![
                    "gta-vc.exe".to_string(),
                    "gtavc.exe".to_string(),
                    "GTA-VC.exe".to_string(),
                    "GTAVC.exe".to_string(),
                ],
                executable_product_names: vec![
                    "Grand Theft Auto: Vice City".to_string(),
                    "GTA Vice City".to_string(),
                ],
                required_directories: vec![
                    "models".to_string(),
                    "data".to_string(),
                    "audio".to_string(),
                    "anim".to_string(),
                ],
                required_files: vec![
                    "default.dat".to_string(),
                    "gta.dat".to_string(),
                    "handling.cfg".to_string(),
                    "data/carcols.dat".to_string(),
                    "data/ped.dat".to_string(),
                ],
                optional_directories: vec!["text".to_string(), "scripts".to_string()],
                optional_files: vec!["vehicles.ide".to_string(), "peds.ide".to_string()],
                resource_archives: vec![
                    "models/gta_vc.img".to_string(),
                    "models/gta_int.img".to_string(),
                    "txd.img".to_string(),
                ],
                executable_descriptions: vec!["Grand Theft Auto: Vice City".to_string()],
            },
            Self {
                game_id: "gtasa".to_string(),
                title: "Grand Theft Auto: San Andreas".to_string(),
                steam_app_ids: vec![12120],
                executable_names: vec![
                    "gta_sa.exe".to_string(),
                    "gta-sa.exe".to_string(),
                    "GTA_SA.exe".to_string(),
                    "GTASA.exe".to_string(),
                ],
                executable_product_names: vec![
                    "Grand Theft Auto: San Andreas".to_string(),
                    "GTA San Andreas".to_string(),
                ],
                required_directories: vec![
                    "models".to_string(),
                    "data".to_string(),
                    "audio".to_string(),
                    "anim".to_string(),
                ],
                required_files: vec![
                    "default.dat".to_string(),
                    "gta.dat".to_string(),
                    "handling.cfg".to_string(),
                    "data/carcols.dat".to_string(),
                    "data/ped.dat".to_string(),
                    "data/weapon.dat".to_string(),
                    "data/shopping.dat".to_string(),
                    "data/uniquejumps.dat".to_string(),
                ],
                optional_directories: vec![
                    "text".to_string(),
                    "scripts".to_string(),
                    "models/collision".to_string(),
                    "models/peds".to_string(),
                    "models/generic".to_string(),
                ],
                optional_files: vec![
                    "vehicles.ide".to_string(),
                    "peds.ide".to_string(),
                    "data/object.dat".to_string(),
                ],
                resource_archives: vec![
                    "models/gta3.img".to_string(),
                    "models/gta_int.img".to_string(),
                    "txd.img".to_string(),
                    "models/player.img".to_string(),
                ],
                executable_descriptions: vec!["Grand Theft Auto: San Andreas".to_string()],
            },
            Self {
                game_id: "gta4".to_string(),
                title: "Grand Theft Auto IV".to_string(),
                steam_app_ids: vec![12210],
                executable_names: vec!["GTAIV.exe".to_string(), "GTA4.exe".to_string()],
                executable_product_names: vec![
                    "Grand Theft Auto IV".to_string(),
                    "GTA IV".to_string(),
                ],
                required_directories: vec!["pc".to_string(), "common".to_string()],
                required_files: vec![
                    "common/data/default.dat".to_string(),
                    "common/data/gta.dat".to_string(),
                ],
                optional_directories: vec!["pc/data".to_string(), "pc/models".to_string()],
                optional_files: vec![],
                resource_archives: vec!["pc/models/cdimages".to_string()],
                executable_descriptions: vec!["Grand Theft Auto IV".to_string()],
            },
            Self {
                game_id: "gta5".to_string(),
                title: "Grand Theft Auto V".to_string(),
                steam_app_ids: vec![271590],
                executable_names: vec!["GTA5.exe".to_string(), "GrandTheftAutoV.exe".to_string()],
                executable_product_names: vec![
                    "Grand Theft Auto V".to_string(),
                    "GTA V".to_string(),
                ],
                required_directories: vec!["common.rpf".to_string(), "x64".to_string()],
                required_files: vec![],
                optional_directories: vec!["update".to_string(), "dlcpacks".to_string()],
                optional_files: vec![],
                resource_archives: vec![
                    "x64/a.rpf".to_string(),
                    "x64/b.rpf".to_string(),
                    "update/update.rpf".to_string(),
                ],
                executable_descriptions: vec!["Grand Theft Auto V".to_string()],
            },
            Self {
                game_id: "gtalcs".to_string(),
                title: "Grand Theft Auto: Liberty City Stories".to_string(),
                steam_app_ids: vec![],
                executable_names: vec!["gta_lcs.exe".to_string(), "GTA_LCS.exe".to_string()],
                executable_product_names: vec!["Grand Theft Auto: Liberty City Stories".to_string()],
                required_directories: vec![
                    "models".to_string(),
                    "data".to_string(),
                    "audio".to_string(),
                ],
                required_files: vec!["default.dat".to_string()],
                optional_directories: vec![],
                optional_files: vec![],
                resource_archives: vec!["models/gta_lcs.img".to_string()],
                executable_descriptions: vec!["Grand Theft Auto: Liberty City Stories".to_string()],
            },
            Self {
                game_id: "gtavcs".to_string(),
                title: "Grand Theft Auto: Vice City Stories".to_string(),
                steam_app_ids: vec![],
                executable_names: vec!["gta_vcs.exe".to_string(), "GTA_VCS.exe".to_string()],
                executable_product_names: vec!["Grand Theft Auto: Vice City Stories".to_string()],
                required_directories: vec![
                    "models".to_string(),
                    "data".to_string(),
                    "audio".to_string(),
                ],
                required_files: vec!["default.dat".to_string()],
                optional_directories: vec![],
                optional_files: vec![],
                resource_archives: vec!["models/gta_vcs.img".to_string()],
                executable_descriptions: vec!["Grand Theft Auto: Vice City Stories".to_string()],
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionEvidence {
    pub signal: String,
    pub description: String,
    pub weight: f32,
    pub found: bool,
    pub details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    pub game_id: String,
    pub title: String,
    pub install_path: PathBuf,
    pub executable_path: Option<PathBuf>,
    pub version: Option<String>,
    pub confidence: f32,
    pub evidence: Vec<DetectionEvidence>,
    pub missing_required: Vec<String>,
    pub completeness: CompletenessStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CompletenessStatus {
    Complete,
    Incomplete,
    Unknown,
}

impl DetectionResult {
    pub fn unknown(install_path: PathBuf) -> Self {
        Self {
            game_id: "unknown".to_string(),
            title: "Unknown Game".to_string(),
            install_path,
            executable_path: None,
            version: None,
            confidence: 0.0,
            evidence: vec![],
            missing_required: vec![],
            completeness: CompletenessStatus::Unknown,
        }
    }
}

pub struct DetectionEngine {
    signatures: Vec<GameSignature>,
}

impl DetectionEngine {
    pub fn new() -> Self {
        Self {
            signatures: GameSignature::all(),
        }
    }

    pub fn detect(&self, dir: &Path) -> DetectionResult {
        let mut best_result = DetectionResult::unknown(dir.to_path_buf());
        let mut best_confidence = 0.0;
        let mut best_evidence_score = 0.0;

        for signature in &self.signatures {
            let result = self.detect_for_signature(dir, signature);
            if result.confidence <= 0.0 {
                continue;
            }
            let evidence_score: f32 = result
                .evidence
                .iter()
                .filter(|e| e.found)
                .map(|e| e.weight)
                .sum();
            if result.confidence > best_confidence
                || (result.confidence == best_confidence && evidence_score > best_evidence_score)
            {
                best_confidence = result.confidence;
                best_evidence_score = evidence_score;
                best_result = result;
            }
        }

        best_result
    }

    fn detect_for_signature(&self, dir: &Path, signature: &GameSignature) -> DetectionResult {
        let mut evidence = Vec::new();
        let mut missing_required = Vec::new();

        let exe_result = self.check_executable(dir, signature);
        evidence.push(exe_result.0);
        let executable_path = exe_result.1;

        let dirs_result = self.check_directories(dir, signature);
        evidence.extend(dirs_result.0);
        missing_required.extend(dirs_result.1);

        let files_result = self.check_files(dir, signature);
        evidence.extend(files_result.0);
        missing_required.extend(files_result.1);

        let archives_result = self.check_resource_archives(dir, signature);
        evidence.extend(archives_result.0);
        missing_required.extend(archives_result.1);

        let confidence = self.calculate_confidence(&evidence, &missing_required, signature);

        let completeness = if missing_required.is_empty() {
            CompletenessStatus::Complete
        } else {
            CompletenessStatus::Incomplete
        };

        DetectionResult {
            game_id: signature.game_id.clone(),
            title: signature.title.clone(),
            install_path: dir.to_path_buf(),
            executable_path,
            version: None,
            confidence,
            evidence,
            missing_required,
            completeness,
        }
    }

    fn check_executable(
        &self,
        dir: &Path,
        signature: &GameSignature,
    ) -> (DetectionEvidence, Option<PathBuf>) {
        let mut best_match = None;
        let mut best_weight = 0.0;

        for exe_name in &signature.executable_names {
            let exe_path = dir.join(exe_name);
            if exe_path.exists() {
                let (weight, metadata) = self.analyze_executable(&exe_path, signature);
                if weight > best_weight {
                    best_weight = weight;
                    best_match = Some((exe_path, metadata));
                }
            }
        }

        if let Some((path, metadata)) = best_match {
            let mut details = String::new();
            if let Some(product_name) = &metadata.product_name {
                details.push_str(&format!("Product: {}", product_name));
            }
            if let Some(file_desc) = &metadata.file_description {
                if !details.is_empty() {
                    details.push_str("; ");
                }
                details.push_str(&format!("Description: {}", file_desc));
            }
            if let Some(file_version) = &metadata.file_version {
                if !details.is_empty() {
                    details.push_str("; ");
                }
                details.push_str(&format!("Version: {}", file_version));
            }

            (
                DetectionEvidence {
                    signal: "executable".to_string(),
                    description: format!(
                        "Found executable: {}",
                        path.file_name().unwrap().to_string_lossy()
                    ),
                    weight: best_weight,
                    found: true,
                    details: if details.is_empty() {
                        None
                    } else {
                        Some(details)
                    },
                },
                Some(path),
            )
        } else {
            (
                DetectionEvidence {
                    signal: "executable".to_string(),
                    description: "No known executable found".to_string(),
                    weight: 0.0,
                    found: false,
                    details: None,
                },
                None,
            )
        }
    }

    fn analyze_executable(
        &self,
        exe_path: &Path,
        signature: &GameSignature,
    ) -> (f32, ExecutableMetadata) {
        let mut weight: f32 = 0.0;
        let metadata = ExecutableMetadata::read(exe_path);

        if let Some(product_name) = &metadata.product_name {
            for expected in &signature.executable_product_names {
                if product_name
                    .to_lowercase()
                    .contains(&expected.to_lowercase())
                {
                    weight += 3.0;
                    break;
                }
            }
        }

        if let Some(file_desc) = &metadata.file_description {
            for expected in &signature.executable_descriptions {
                if file_desc.to_lowercase().contains(&expected.to_lowercase()) {
                    weight += 2.0;
                    break;
                }
            }
        }

        if let Some(file_name) = exe_path.file_name().and_then(|n| n.to_str()) {
            for expected in &signature.executable_names {
                if file_name.eq_ignore_ascii_case(expected) {
                    weight += 0.5;
                    break;
                }
            }
        }

        (weight.min(5.0), metadata)
    }

    fn check_directories(
        &self,
        dir: &Path,
        signature: &GameSignature,
    ) -> (Vec<DetectionEvidence>, Vec<String>) {
        let mut evidence = Vec::new();
        let mut missing = Vec::new();

        for required_dir in &signature.required_directories {
            let dir_path = dir.join(required_dir);
            if dir_path.exists() && dir_path.is_dir() {
                let entry_count = std::fs::read_dir(&dir_path)
                    .map(|it| it.count())
                    .unwrap_or(0);
                evidence.push(DetectionEvidence {
                    signal: "directory".to_string(),
                    description: format!("Required directory found: {}", required_dir),
                    weight: 1.5,
                    found: true,
                    details: Some(format!("{} entries", entry_count)),
                });
            } else {
                missing.push(format!("Required directory missing: {}", required_dir));
                evidence.push(DetectionEvidence {
                    signal: "directory".to_string(),
                    description: format!("Required directory missing: {}", required_dir),
                    weight: 0.0,
                    found: false,
                    details: None,
                });
            }
        }

        for optional_dir in &signature.optional_directories {
            let dir_path = dir.join(optional_dir);
            if dir_path.exists() && dir_path.is_dir() {
                let entry_count = std::fs::read_dir(&dir_path)
                    .map(|it| it.count())
                    .unwrap_or(0);
                evidence.push(DetectionEvidence {
                    signal: "directory".to_string(),
                    description: format!("Optional directory found: {}", optional_dir),
                    weight: 0.5,
                    found: true,
                    details: Some(format!("{} entries", entry_count)),
                });
            }
        }

        (evidence, missing)
    }

    fn check_files(
        &self,
        dir: &Path,
        signature: &GameSignature,
    ) -> (Vec<DetectionEvidence>, Vec<String>) {
        let mut evidence = Vec::new();
        let mut missing = Vec::new();

        for required_file in &signature.required_files {
            let file_path = dir.join(required_file);
            if file_path.exists() && file_path.is_file() {
                let size = std::fs::metadata(&file_path).map(|m| m.len()).unwrap_or(0);
                evidence.push(DetectionEvidence {
                    signal: "file".to_string(),
                    description: format!("Required file found: {}", required_file),
                    weight: 1.0,
                    found: true,
                    details: Some(format!("{} bytes", size)),
                });
            } else {
                missing.push(format!("Required file missing: {}", required_file));
                evidence.push(DetectionEvidence {
                    signal: "file".to_string(),
                    description: format!("Required file missing: {}", required_file),
                    weight: 0.0,
                    found: false,
                    details: None,
                });
            }
        }

        for optional_file in &signature.optional_files {
            let file_path = dir.join(optional_file);
            if file_path.exists() && file_path.is_file() {
                let size = std::fs::metadata(&file_path).map(|m| m.len()).unwrap_or(0);
                evidence.push(DetectionEvidence {
                    signal: "file".to_string(),
                    description: format!("Optional file found: {}", optional_file),
                    weight: 0.3,
                    found: true,
                    details: Some(format!("{} bytes", size)),
                });
            }
        }

        (evidence, missing)
    }

    fn check_resource_archives(
        &self,
        dir: &Path,
        signature: &GameSignature,
    ) -> (Vec<DetectionEvidence>, Vec<String>) {
        let mut evidence = Vec::new();
        let mut missing = Vec::new();

        for archive in &signature.resource_archives {
            let archive_path = dir.join(archive);
            if archive_path.exists() && archive_path.is_file() {
                let size = std::fs::metadata(&archive_path)
                    .map(|m| m.len())
                    .unwrap_or(0);
                evidence.push(DetectionEvidence {
                    signal: "archive".to_string(),
                    description: format!("Resource archive found: {}", archive),
                    weight: 2.0,
                    found: true,
                    details: Some(format!("{} bytes", size)),
                });
            } else {
                missing.push(format!("Resource archive missing: {}", archive));
                evidence.push(DetectionEvidence {
                    signal: "archive".to_string(),
                    description: format!("Resource archive missing: {}", archive),
                    weight: 0.0,
                    found: false,
                    details: None,
                });
            }
        }

        (evidence, missing)
    }

    fn calculate_confidence(
        &self,
        evidence: &[DetectionEvidence],
        missing_required: &[String],
        _signature: &GameSignature,
    ) -> f32 {
        let mut score = 0.0;
        let mut max_possible = 0.0;
        let mut has_structural_evidence = false;

        for e in evidence {
            max_possible += e.weight;
            if e.found {
                score += e.weight;
                if e.signal != "executable" {
                    has_structural_evidence = true;
                }
            }
        }

        if !has_structural_evidence {
            return 0.0;
        }

        if missing_required.is_empty() && max_possible > 0.0 {
            (score / max_possible * 100.0).min(100.0)
        } else {
            let base = if max_possible > 0.0 {
                score / max_possible
            } else {
                0.0
            };
            (base * 50.0).min(50.0)
        }
    }
}

#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
struct ExecutableMetadata {
    product_name: Option<String>,
    file_description: Option<String>,
    file_version: Option<String>,
    original_filename: Option<String>,
    internal_name: Option<String>,
}

impl ExecutableMetadata {
    fn read(exe_path: &Path) -> Self {
        #[cfg(target_os = "windows")]
        {
            Self::read_windows(exe_path)
        }
        #[cfg(not(target_os = "windows"))]
        {
            Self::read_generic(exe_path)
        }
    }

    #[cfg(target_os = "windows")]
    fn read_windows(exe_path: &Path) -> Self {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        let mut result = Self::default();
        let path_wide: Vec<u16> = OsStr::new(exe_path).encode_wide().chain(Some(0)).collect();

        unsafe {
            let size = winapi::um::winver::GetFileVersionInfoSizeW(
                path_wide.as_ptr(),
                std::ptr::null_mut(),
            );
            if size > 0 {
                let mut buffer = vec![0u8; size as usize];
                if winapi::um::winver::GetFileVersionInfoW(
                    path_wide.as_ptr(),
                    0,
                    size,
                    buffer.as_mut_ptr() as *mut _,
                ) != 0
                {
                    let mut len = 0;
                    let mut ptr = std::ptr::null_mut();

                    let query = |name: &str| -> Option<String> {
                        let name_wide: Vec<u16> =
                            OsStr::new(name).encode_wide().chain(Some(0)).collect();
                        if winapi::um::winver::VerQueryValueW(
                            buffer.as_ptr() as *mut _,
                            name_wide.as_ptr(),
                            &mut ptr,
                            &mut len,
                        ) != 0
                            && !ptr.is_null()
                            && len > 0
                        {
                            let slice =
                                std::slice::from_raw_parts(ptr as *const u16, len as usize / 2);
                            Some(String::from_utf16_lossy(slice))
                        } else {
                            None
                        }
                    };

                    result.product_name = query(r"\StringFileInfo\040904B0\ProductName");
                    result.file_description = query(r"\StringFileInfo\040904B0\FileDescription");
                    result.file_version = query(r"\StringFileInfo\040904B0\FileVersion");
                    result.original_filename = query(r"\StringFileInfo\040904B0\OriginalFilename");
                    result.internal_name = query(r"\StringFileInfo\040904B0\InternalName");
                }
            }
        }

        result
    }

    #[cfg(not(target_os = "windows"))]
    fn read_generic(exe_path: &Path) -> Self {
        let mut result = Self::default();

        if let Ok(output) = std::process::Command::new("file").arg(exe_path).output() {
            let output_str = String::from_utf8_lossy(&output.stdout);
            if output_str.to_lowercase().contains("pe32")
                || output_str.to_lowercase().contains("pe64")
            {
                result.product_name = Some("Windows Executable".to_string());
            }
        }

        result
    }
}

impl Default for DetectionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_gta3(dir: &Path) {
        fs::create_dir_all(dir.join("models")).unwrap();
        fs::create_dir_all(dir.join("data")).unwrap();
        fs::create_dir_all(dir.join("audio")).unwrap();
        fs::create_dir_all(dir.join("anim")).unwrap();
        fs::write(dir.join("default.dat"), b"test").unwrap();
        fs::write(dir.join("gta.dat"), b"test").unwrap();
        fs::write(dir.join("handling.cfg"), b"test").unwrap();
        fs::write(dir.join("data/carcols.dat"), b"test").unwrap();
        fs::write(dir.join("data/ped.dat"), b"test").unwrap();
        fs::write(dir.join("models/gta3.img"), b"test").unwrap();
        fs::write(dir.join("models/gta_int.img"), b"test").unwrap();
        fs::write(dir.join("txd.img"), b"test").unwrap();
    }

    fn create_test_gtavc(dir: &Path) {
        fs::create_dir_all(dir.join("models")).unwrap();
        fs::create_dir_all(dir.join("data")).unwrap();
        fs::create_dir_all(dir.join("audio")).unwrap();
        fs::create_dir_all(dir.join("anim")).unwrap();
        fs::write(dir.join("default.dat"), b"test").unwrap();
        fs::write(dir.join("gta.dat"), b"test").unwrap();
        fs::write(dir.join("handling.cfg"), b"test").unwrap();
        fs::write(dir.join("data/carcols.dat"), b"test").unwrap();
        fs::write(dir.join("data/ped.dat"), b"test").unwrap();
        fs::write(dir.join("models/gta_vc.img"), b"test").unwrap();
        fs::write(dir.join("models/gta_int.img"), b"test").unwrap();
        fs::write(dir.join("txd.img"), b"test").unwrap();
    }

    fn create_test_gtasa(dir: &Path) {
        fs::create_dir_all(dir.join("models")).unwrap();
        fs::create_dir_all(dir.join("data")).unwrap();
        fs::create_dir_all(dir.join("audio")).unwrap();
        fs::create_dir_all(dir.join("anim")).unwrap();
        fs::create_dir_all(dir.join("models/collision")).unwrap();
        fs::create_dir_all(dir.join("models/peds")).unwrap();
        fs::create_dir_all(dir.join("models/generic")).unwrap();
        fs::write(dir.join("default.dat"), b"test").unwrap();
        fs::write(dir.join("gta.dat"), b"test").unwrap();
        fs::write(dir.join("handling.cfg"), b"test").unwrap();
        fs::write(dir.join("data/carcols.dat"), b"test").unwrap();
        fs::write(dir.join("data/ped.dat"), b"test").unwrap();
        fs::write(dir.join("data/weapon.dat"), b"test").unwrap();
        fs::write(dir.join("data/shopping.dat"), b"test").unwrap();
        fs::write(dir.join("data/uniquejumps.dat"), b"test").unwrap();
        fs::write(dir.join("models/gta3.img"), b"test").unwrap();
        fs::write(dir.join("models/gta_int.img"), b"test").unwrap();
        fs::write(dir.join("txd.img"), b"test").unwrap();
        fs::write(dir.join("models/player.img"), b"test").unwrap();
    }

    #[test]
    fn test_gta3_detection() {
        let temp = TempDir::new().unwrap();
        create_test_gta3(temp.path());

        let engine = DetectionEngine::new();
        let result = engine.detect(temp.path());

        assert_eq!(result.game_id, "gta3");
        assert!(result.confidence > 50.0);
        assert_eq!(result.completeness, CompletenessStatus::Complete);
    }

    #[test]
    fn test_gtavc_detection() {
        let temp = TempDir::new().unwrap();
        create_test_gtavc(temp.path());

        let engine = DetectionEngine::new();
        let result = engine.detect(temp.path());

        assert_eq!(result.game_id, "gtavc");
        assert!(result.confidence > 50.0);
        assert_eq!(result.completeness, CompletenessStatus::Complete);
    }

    #[test]
    fn test_gtasa_detection() {
        let temp = TempDir::new().unwrap();
        create_test_gtasa(temp.path());

        let engine = DetectionEngine::new();
        let result = engine.detect(temp.path());

        assert_eq!(result.game_id, "gtasa");
        assert!(result.confidence > 50.0);
        assert_eq!(result.completeness, CompletenessStatus::Complete);
    }

    #[test]
    fn test_unknown_detection() {
        let temp = TempDir::new().unwrap();
        fs::write(temp.path().join("random.txt"), b"test").unwrap();

        let engine = DetectionEngine::new();
        let result = engine.detect(temp.path());

        assert_eq!(result.game_id, "unknown");
        assert_eq!(result.confidence, 0.0);
    }

    #[test]
    fn test_incomplete_detection() {
        let temp = TempDir::new().unwrap();
        fs::create_dir_all(temp.path().join("models")).unwrap();
        fs::write(temp.path().join("default.dat"), b"test").unwrap();

        let engine = DetectionEngine::new();
        let result = engine.detect(temp.path());

        assert_eq!(result.game_id, "gta3");
        assert!(result.confidence < 100.0);
        assert_eq!(result.completeness, CompletenessStatus::Incomplete);
        assert!(!result.missing_required.is_empty());
    }

    #[test]
    fn test_executable_case_insensitive() {
        let temp = TempDir::new().unwrap();
        create_test_gta3(temp.path());
        fs::write(temp.path().join("GTA3.EXE"), b"fake exe").unwrap();

        let engine = DetectionEngine::new();
        let result = engine.detect(temp.path());

        assert_eq!(result.game_id, "gta3");
    }

    #[test]
    fn test_modded_installation() {
        let temp = TempDir::new().unwrap();
        create_test_gta3(temp.path());
        fs::create_dir_all(temp.path().join("modloader")).unwrap();
        fs::create_dir_all(temp.path().join("CLEO")).unwrap();
        fs::write(temp.path().join("modloader/README.txt"), b"mods").unwrap();

        let engine = DetectionEngine::new();
        let result = engine.detect(temp.path());

        assert_eq!(result.game_id, "gta3");
        assert_eq!(result.completeness, CompletenessStatus::Complete);
    }

    #[test]
    fn test_no_false_positive_renamed_exe() {
        let temp = TempDir::new().unwrap();
        fs::write(temp.path().join("GTA5.exe"), b"not gta5").unwrap();
        fs::create_dir_all(temp.path().join("random")).unwrap();

        let engine = DetectionEngine::new();
        let result = engine.detect(temp.path());

        assert_eq!(result.game_id, "unknown");
        assert_eq!(result.confidence, 0.0);
    }
}
