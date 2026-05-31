use minecraft_java_rs_core::models::minecraft::MojangVersionManifest;

use crate::{config, error::Result};

const VERSION_MANIFEST: &str =
    "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json";

pub async fn versions(
    filter: Option<String>,
    remote: bool,
    snapshots: bool,
    limit: usize,
) -> Result<()> {
    if remote {
        remote_versions(filter.as_deref(), snapshots, limit).await
    } else {
        local_versions(filter.as_deref()).await
    }
}

// ── Local ─────────────────────────────────────────────────────────────────────

async fn local_versions(filter: Option<&str>) -> Result<()> {
    let global = config::load_global_config().await?;
    let versions_dir = global.minecraft_dir.join("versions");

    if !versions_dir.exists() {
        println!("No versions installed. Use `xlauncher list versions --remote` to browse.");
        return Ok(());
    }

    let mut versions: Vec<String> = Vec::new();
    let mut read_dir = tokio::fs::read_dir(&versions_dir).await?;
    while let Some(entry) = read_dir.next_entry().await? {
        if entry.file_type().await?.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            // Only count it as installed if the jar is present.
            if entry.path().join(format!("{name}.jar")).exists() {
                versions.push(name);
            }
        }
    }

    versions.sort_by(|a, b| cmp_mc_version(b, a));

    if let Some(f) = filter {
        versions.retain(|v| matches_filter(v, f));
    }

    if versions.is_empty() {
        match filter {
            Some(f) => println!("No installed versions matching '{f}'."),
            None => println!("No versions installed. Use `xlauncher list versions --remote`."),
        }
        return Ok(());
    }

    println!("{:<14}", "VERSION");
    println!("{}", "-".repeat(14));
    for v in &versions {
        println!("{v}");
    }

    Ok(())
}

// ── Remote ────────────────────────────────────────────────────────────────────

async fn remote_versions(filter: Option<&str>, snapshots: bool, limit: usize) -> Result<()> {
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
        .filter(|v| filter.map_or(true, |f| matches_filter(&v.id, f)))
        .take(limit)
        .collect();

    if versions.is_empty() {
        if let Some(f) = filter {
            println!("No remote versions matching '{f}'.");
        }
        return Ok(());
    }

    println!("{:<12} {:<12} {}", "VERSION", "TYPE", "RELEASED");
    println!("{}", "-".repeat(50));
    for v in &versions {
        let date = v.release_time.get(..10).unwrap_or(&v.release_time);
        println!("{:<12} {:<12} {}", v.id, v.version_type, date);
    }

    Ok(())
}

// ── Instances ─────────────────────────────────────────────────────────────────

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

// ── Helpers ───────────────────────────────────────────────────────────────────

/// "1.20" matches "1.20" and "1.20.1", "1.20.4" — but not "1.200.1" or "1.21".
fn matches_filter(version: &str, filter: &str) -> bool {
    version == filter || version.starts_with(&format!("{filter}."))
}

/// Compare two Minecraft version strings numerically so "1.9" < "1.10".
fn cmp_mc_version(a: &str, b: &str) -> std::cmp::Ordering {
    parse_mc_version(a).cmp(&parse_mc_version(b))
}

fn parse_mc_version(v: &str) -> Vec<u32> {
    v.split('.').filter_map(|p| p.parse().ok()).collect()
}
