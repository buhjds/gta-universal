use std::process::Command;
use crate::error::CoreResult;
use crate::models::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GreenlightStatus {
    pub installed: bool,
    pub version: Option<String>,
    pub flatpak_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XboxConsole {
    pub id: String,
    pub name: String,
    pub ip_address: Option<String>,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemotePlayConfig {
    pub greenlight_installed: bool,
    pub greenlight_version: Option<String>,
    pub consoles: Vec<XboxConsole>,
    pub default_console_id: Option<String>,
    pub setup_complete: bool,
}

pub fn detect_greenlight() -> CoreResult<GreenlightStatus> {
    let flatpak_available = is_flatpak_available();
    
    let mut installed = false;
    let mut version = None;
    
    if flatpak_available {
        let output = Command::new("flatpak")
            .args(["info", "io.github.unknownskl.greenlight"])
            .output();
        
        if let Ok(output) = output {
            if output.status.success() {
                installed = true;
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if line.starts_with("Version:") {
                        version = Some(line.trim_start_matches("Version:").trim().to_string());
                        break;
                    }
                }
            }
        }
    }
    
    Ok(GreenlightStatus {
        installed,
        version,
        flatpak_available,
    })
}

pub fn install_greenlight() -> CoreResult<()> {
    if !is_flatpak_available() {
        return Err("Flatpak is not available. Please install Flatpak first.".into());
    }
    
    let status = Command::new("flatpak")
        .args(["install", "-y", "flathub", "io.github.unknownskl.greenlight"])
        .status()?;
    
    if !status.success() {
        return Err("Failed to install Greenlight via Flatpak".into());
    }
    
    Ok(())
}

pub fn launch_greenlight(console_id: Option<String>, fullscreen: bool) -> CoreResult<()> {
    let mut args = vec!["run", "io.github.unknownskl.greenlight"];
    
    if fullscreen {
        args.push("--fullscreen");
    }
    
    if let Some(id) = console_id {
        args.push(&format!("--connect={}", id));
    }
    
    let status = Command::new("flatpak")
        .args(&args)
        .status()?;
    
    if !status.success() {
        return Err("Failed to launch Greenlight".into());
    }
    
    Ok(())
}

fn is_flatpak_available() -> bool {
    Command::new("flatpak")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub struct RemotePlayRepo<'a> {
    conn: &'a crate::db::Database,
}

impl<'a> RemotePlayRepo<'a> {
    pub fn new(conn: &'a crate::db::Database) -> Self {
        Self { conn }
    }
    
    pub fn get_config(&self) -> CoreResult<RemotePlayConfig> {
        let conn = self.conn.connection();
        let conn = conn.lock().unwrap();
        
        let consoles_json: Option<String> = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'remote_play_consoles'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        
        let default_console: Option<String> = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'remote_play_default_console'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        
        let consoles: Vec<XboxConsole> = consoles_json
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        
        let greenlight = detect_greenlight()?;
        
        Ok(RemotePlayConfig {
            greenlight_installed: greenlight.installed,
            greenlight_version: greenlight.version,
            consoles,
            default_console_id: default_console,
            setup_complete: greenlight.installed && !consoles.is_empty(),
        })
    }
    
    pub fn save_consoles(&self, consoles: &[XboxConsole]) -> CoreResult<()> {
        let conn = self.conn.connection();
        let conn = conn.lock().unwrap();
        let json = serde_json::to_string(consoles)?;
        
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('remote_play_consoles', ?)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [json],
        )?;
        
        Ok(())
    }
    
    pub fn set_default_console(&self, console_id: &str) -> CoreResult<()> {
        let conn = self.conn.connection();
        let conn = conn.lock().unwrap();
        
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('remote_play_default_console', ?)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [console_id],
        )?;
        
        Ok(())
    }
    
    pub fn clear_config(&self) -> CoreResult<()> {
        let conn = self.conn.connection();
        let conn = conn.lock().unwrap();
        
        conn.execute("DELETE FROM settings WHERE key IN ('remote_play_consoles', 'remote_play_default_console')", [])?;
        
        Ok(())
    }
}