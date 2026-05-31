use minecraft_java_rs_core::utils::auth::offline_uuid;

use crate::{
    config,
    error::{Error, Result},
};

pub async fn show() -> Result<()> {
    let cfg = config::load_global_config().await?;
    let token_display: &str = if cfg.player.access_token.is_empty() {
        "(not set — offline mode)"
    } else {
        "****"
    };
    let azure_display = cfg
        .azure_client_id
        .as_deref()
        .unwrap_or("(not set)");

    println!("{:<24} {}", "KEY", "VALUE");
    println!("{}", "-".repeat(60));
    println!("{:<24} {}", "username",            cfg.player.username);
    println!("{:<24} {}", "uuid",                cfg.player.uuid);
    println!("{:<24} {}", "access-token",        token_display);
    println!("{:<24} {}", "minecraft-dir",       cfg.minecraft_dir.display());
    println!("{:<24} {}", "default-memory-min",  cfg.default_memory_min);
    println!("{:<24} {}", "default-memory-max",  cfg.default_memory_max);
    println!("{:<24} {}", "download-concurrency",cfg.download_concurrency);
    println!("{:<24} {}", "azure-client-id",     azure_display);

    Ok(())
}

pub async fn set(key: String, value: String) -> Result<()> {
    let mut cfg = config::load_global_config().await?;

    match key.as_str() {
        "username" => {
            cfg.player.username = value.clone();
            // Re-derive UUID when offline so it stays consistent with the name.
            if cfg.player.access_token.is_empty() {
                cfg.player.uuid = offline_uuid(&value);
            }
            println!("username → {value}");
        }
        "uuid" => {
            cfg.player.uuid = value.clone();
            println!("uuid → {value}");
        }
        "memory-min" | "min-mem" => {
            cfg.default_memory_min = value.clone();
            println!("default-memory-min → {value}");
        }
        "memory-max" | "max-mem" => {
            cfg.default_memory_max = value.clone();
            println!("default-memory-max → {value}");
        }
        "download-concurrency" => {
            let n: u32 = value
                .parse()
                .map_err(|_| Error::Other(format!("'{value}' is not a valid number")))?;
            cfg.download_concurrency = n;
            println!("download-concurrency → {n}");
        }
        "minecraft-dir" => {
            cfg.minecraft_dir = std::path::PathBuf::from(&value);
            println!("minecraft-dir → {value}");
        }
        "azure-client-id" => {
            cfg.azure_client_id = Some(value.clone());
            println!("azure-client-id → {value}");
        }
        other => {
            return Err(Error::Other(format!(
                "unknown config key '{other}'. Valid keys: username, uuid, memory-min, \
                 memory-max, download-concurrency, minecraft-dir, azure-client-id"
            )));
        }
    }

    config::save_global_config(&cfg).await?;
    Ok(())
}
