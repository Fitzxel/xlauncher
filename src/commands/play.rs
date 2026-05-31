use std::io::Write;

use minecraft_java_rs_core::{
    launcher::{
        options::{JavaOptions, LaunchOptions, LoaderConfig, MemoryConfig, ScreenConfig},
        LaunchEvent, Launcher,
    },
    models::{loader::LoaderType, minecraft::Authenticator},
    utils::auth::offline_uuid,
};
use tokio::sync::mpsc;

use crate::{
    config::{self, InstanceConfig},
    error::{Error, Result},
};

pub async fn play(name: String, username_override: Option<String>) -> Result<()> {
    let mut inst = config::load_instance(&name).await?;
    let global = config::load_global_config().await?;

    let username = username_override.unwrap_or_else(|| global.player.username.clone());

    let is_offline = global.player.access_token.is_empty();
    let (access_token, uuid, bypass_offline) = if is_offline {
        (String::from("offline"), offline_uuid(&username), true)
    } else {
        (global.player.access_token.clone(), global.player.uuid.clone(), false)
    };

    let options = LaunchOptions {
        path: global.minecraft_dir.clone(),
        version: inst.version.clone(),
        authenticator: Authenticator {
            access_token,
            name: username,
            uuid,
            xbox_account: None,
            user_properties: None,
            client_id: None,
            client_token: None,
        },
        timeout_secs: 30,
        download_concurrency: global.download_concurrency,
        verify_concurrency: 4,
        memory: MemoryConfig {
            min: inst.memory_min.clone(),
            max: inst.memory_max.clone(),
        },
        java: JavaOptions::default(),
        loader: build_loader_config(&inst)?,
        screen: ScreenConfig::default(),
        verify: false,
        game_args: vec![],
        jvm_args: vec![],
        instance: Some(inst.name.clone()),
        url: None,
        mcp: None,
        intel_enabled_mac: false,
        bypass_offline,
    };

    let (tx, mut rx) = mpsc::channel(128);
    let mut launcher = Launcher::new(options);

    let loader_label = inst.loader.as_deref().unwrap_or("vanilla");
    println!("Launching '{}' — MC {} [{}]", inst.name, inst.version, loader_label);

    // Run download+launch in a task; events stream through the channel.
    let handle = tokio::spawn(async move { launcher.start(tx).await });

    // Stream events until the channel closes (game exits, stdout/stderr tasks drop).
    while let Some(event) = rx.recv().await {
        match event {
            LaunchEvent::Progress { downloaded, total, kind } if total > 0 => {
                let pct = downloaded * 100 / total;
                print!("\r[{kind}] {pct}% ({downloaded}/{total})   ");
                let _ = std::io::stdout().flush();
            }
            LaunchEvent::Check { current, total, kind } => {
                print!("\r[verify/{kind}] {current}/{total}   ");
                let _ = std::io::stdout().flush();
            }
            LaunchEvent::GameDownloadFinished => {
                println!("\nStarting Minecraft...");
            }
            LaunchEvent::Data(line) => {
                println!("{line}");
            }
            LaunchEvent::Error(msg) => {
                eprintln!("\n[error] {msg}");
            }
            _ => {}
        }
    }

    match handle.await {
        Ok(Ok(mut child)) => {
            let status = child.wait().await?;
            let code = status.code().unwrap_or(-1);
            if code != 0 {
                eprintln!("Minecraft exited with code {code}");
            }
            inst.last_played = Some(chrono::Utc::now());
            let _ = config::save_instance(&inst).await;
        }
        Ok(Err(e)) => return Err(Error::Launch(e)),
        Err(e) => return Err(Error::Other(e.to_string())),
    }

    Ok(())
}

fn build_loader_config(inst: &InstanceConfig) -> Result<LoaderConfig> {
    let Some(ref loader_str) = inst.loader else {
        return Ok(LoaderConfig::default());
    };

    let loader_type = match loader_str.as_str() {
        "fabric" => LoaderType::Fabric,
        "forge" => LoaderType::Forge,
        "neoforge" => LoaderType::NeoForge,
        "quilt" => LoaderType::Quilt,
        "legacyfabric" => LoaderType::LegacyFabric,
        other => return Err(Error::Other(format!("unknown loader: {other}"))),
    };

    Ok(LoaderConfig {
        loader_type: Some(loader_type),
        build: inst.loader_build.clone(),
        enable: true,
        path: None,
        config: None,
    })
}
