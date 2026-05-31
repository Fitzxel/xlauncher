use minecraft_java_rs_core::models::minecraft::MojangVersionManifest;

use crate::{config, error::Result};

const VERSION_MANIFEST: &str =
    "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json";

pub async fn versions(snapshots: bool, limit: usize) -> Result<()> {
    let client = reqwest::Client::new();
    let manifest: MojangVersionManifest = client
        .get(VERSION_MANIFEST)
        .send()
        .await?
        .json()
        .await?;

    println!("Latest release:   {}", manifest.latest.release);
    println!("Latest snapshot:  {}", manifest.latest.snapshot);
    println!();

    let versions: Vec<_> = manifest
        .versions
        .iter()
        .filter(|v| snapshots || v.version_type == "release")
        .take(limit)
        .collect();

    println!("{:<12} {:<12} {}", "VERSION", "TYPE", "RELEASED");
    println!("{}", "-".repeat(50));
    for v in &versions {
        let date = v.release_time.get(..10).unwrap_or(&v.release_time);
        println!("{:<12} {:<12} {}", v.id, v.version_type, date);
    }

    Ok(())
}

pub async fn instances() -> Result<()> {
    let list = config::list_instances().await?;
    if list.is_empty() {
        println!("No instances found. Use `xlauncher add <version>` to create one.");
        return Ok(());
    }

    println!("{:<22} {:<14} {:<18} {:<12}", "NAME", "VERSION", "LOADER", "MEMORY");
    println!("{}", "-".repeat(70));
    for inst in list {
        let loader = inst
            .loader
            .as_deref()
            .map(|l| format!("{} ({})", l, inst.loader_build))
            .unwrap_or_else(|| "vanilla".into());
        let memory = format!("{}/{}", inst.memory_min, inst.memory_max);
        println!("{:<22} {:<14} {:<18} {:<12}", inst.name, inst.version, loader, memory);
    }

    Ok(())
}
