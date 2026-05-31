use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

// ── Global config (~/.xlauncher/config.json) ──────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GlobalConfig {
    pub minecraft_dir: PathBuf,
    pub player: PlayerConfig,
    #[serde(default = "default_download_concurrency")]
    pub download_concurrency: u32,
    #[serde(default = "default_memory_min")]
    pub default_memory_min: String,
    #[serde(default = "default_memory_max")]
    pub default_memory_max: String,
    #[serde(default = "default_azure_client_id")]
    pub azure_client_id: Option<String>,
}

fn default_download_concurrency() -> u32 { 400 }
fn default_azure_client_id() -> Option<String> {
    Some("64d934a9-449a-4e81-aba8-c7473041b943".into())
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PlayerConfig {
    pub username: String,
    pub access_token: String,
    pub uuid: String,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            minecraft_dir: xlauncher_dir().join("minecraft"),
            player: PlayerConfig {
                username: "Player".into(),
                access_token: String::new(),
                uuid: "00000000-0000-0000-0000-000000000001".into(),
            },
            download_concurrency: default_download_concurrency(),
            default_memory_min: default_memory_min(),
            default_memory_max: default_memory_max(),
            azure_client_id: default_azure_client_id(),
        }
    }
}

// ── Instance config (~/.xlauncher/instances/<name>/instance.json) ─────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InstanceConfig {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub loader: Option<String>,
    #[serde(default = "default_loader_build")]
    pub loader_build: String,
    #[serde(default = "default_memory_min")]
    pub memory_min: String,
    #[serde(default = "default_memory_max")]
    pub memory_max: String,
    pub created_at: DateTime<Utc>,
    pub last_played: Option<DateTime<Utc>>,
}

fn default_loader_build() -> String { "latest".into() }
fn default_memory_min() -> String { "1G".into() }
fn default_memory_max() -> String { "2G".into() }

// ── Directory helpers ─────────────────────────────────────────────────────────

pub fn xlauncher_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".xlauncher")
}

pub fn instances_dir() -> PathBuf {
    xlauncher_dir().join("instances")
}

pub fn instance_dir(name: &str) -> PathBuf {
    instances_dir().join(name)
}

// ── I/O ───────────────────────────────────────────────────────────────────────

pub async fn load_global_config() -> Result<GlobalConfig> {
    let path = xlauncher_dir().join("config.json");
    if !path.exists() {
        return Ok(GlobalConfig::default());
    }
    let content = tokio::fs::read_to_string(&path).await?;
    Ok(serde_json::from_str(&content)?)
}

pub async fn save_global_config(cfg: &GlobalConfig) -> Result<()> {
    let dir = xlauncher_dir();
    tokio::fs::create_dir_all(&dir).await?;
    let content = serde_json::to_string_pretty(cfg)?;
    tokio::fs::write(dir.join("config.json"), content).await?;
    Ok(())
}

pub async fn load_instance(name: &str) -> Result<InstanceConfig> {
    let path = instance_dir(name).join("instance.json");
    if !path.exists() {
        return Err(Error::InstanceNotFound(name.to_string()));
    }
    let content = tokio::fs::read_to_string(&path).await?;
    Ok(serde_json::from_str(&content)?)
}

pub async fn save_instance(cfg: &InstanceConfig) -> Result<()> {
    let dir = instance_dir(&cfg.name);
    tokio::fs::create_dir_all(&dir).await?;
    let content = serde_json::to_string_pretty(cfg)?;
    tokio::fs::write(dir.join("instance.json"), content).await?;
    Ok(())
}

pub async fn list_instances() -> Result<Vec<InstanceConfig>> {
    let dir = instances_dir();
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut read_dir = tokio::fs::read_dir(&dir).await?;
    let mut instances = Vec::new();
    while let Some(entry) = read_dir.next_entry().await? {
        if entry.file_type().await?.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Ok(inst) = load_instance(&name).await {
                instances.push(inst);
            }
        }
    }
    instances.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    Ok(instances)
}
