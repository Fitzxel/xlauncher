use chrono::Utc;
use minecraft_java_rs_core::models::minecraft::MojangVersionManifest;

use crate::{
    config::{self, InstanceConfig},
    error::{Error, Result},
};

const VALID_LOADERS: &[&str] = &["fabric", "forge", "neoforge", "quilt", "legacyfabric"];
const VERSION_MANIFEST: &str =
    "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json";

pub async fn add(
    name: String,
    version: Option<String>,
    loader: Option<String>,
    loader_build: String,
    memory_min: Option<String>,
    memory_max: Option<String>,
) -> Result<()> {
    if let Some(ref l) = loader {
        if !VALID_LOADERS.contains(&l.as_str()) {
            return Err(Error::Other(format!(
                "unknown loader '{}'. Valid options: {}",
                l,
                VALID_LOADERS.join(", ")
            )));
        }
    }

    let version = match version {
        Some(v) => v,
        None => {
            let client = reqwest::Client::new();
            let manifest: MojangVersionManifest = client
                .get(VERSION_MANIFEST)
                .send()
                .await?
                .json()
                .await?;
            let latest = manifest.latest.release.clone();
            println!("No version specified — using latest release: {latest}");
            latest
        }
    };

    let existing = config::instance_dir(&name).join("instance.json");
    if existing.exists() {
        return Err(Error::InstanceExists(name));
    }

    let global = config::load_global_config().await?;
    let memory_min = memory_min.unwrap_or(global.default_memory_min);
    let memory_max = memory_max.unwrap_or(global.default_memory_max);

    let inst = InstanceConfig {
        name: name.clone(),
        version: version.clone(),
        loader: loader.clone(),
        loader_build,
        memory_min,
        memory_max,
        created_at: Utc::now(),
        last_played: None,
    };

    config::save_instance(&inst).await?;

    let loader_info = loader
        .as_deref()
        .map(|l| format!(" + {l}"))
        .unwrap_or_default();
    println!("Created instance '{}' ({}{})", inst.name, version, loader_info);
    println!("Run `xlauncher play {}` to launch it.", inst.name);

    Ok(())
}
