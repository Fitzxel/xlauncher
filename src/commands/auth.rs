use std::time::Duration;

use minecraft_java_rs_core::utils::auth::offline_uuid;
use minecraft_msa_auth::MinecraftAuthorizationFlow;
use serde::Deserialize;

use crate::{
    config,
    error::{Error, Result},
};

const DEVICE_CODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const TOKEN_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const MC_PROFILE_URL: &str =
    "https://api.minecraftservices.com/minecraft/profile";

// ── Device code response ──────────────────────────────────────────────────────

#[derive(Deserialize)]
struct DeviceCodeResponse {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    interval: u64,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TokenResponse {
    Success { access_token: String },
    Pending { error: String },
}

#[derive(Deserialize)]
struct McProfile {
    id: String,
    name: String,
}

// ── Commands ──────────────────────────────────────────────────────────────────

pub async fn login() -> Result<()> {
    let mut cfg = config::load_global_config().await?;

    let client_id = cfg.azure_client_id.clone().ok_or_else(|| {
        Error::Other(concat!(
            "Azure client ID not configured. To use `auth login` you need to register an app:\n\n",
            "1. Go to https://portal.azure.com → App registrations → New registration\n",
            "   • Supported account types: \"Personal Microsoft accounts only\"\n\n",
            "2. Authentication tab:\n",
            "   • Add platform → Mobile and desktop applications\n",
            "   • Advanced settings → Allow public client flows: Yes\n\n",
            "3. Register your app with Mojang:\n",
            "   https://help.minecraft.net/hc/en-us/articles/16254801392141\n\n",
            "Then run:\n",
            "   xlauncher config set azure-client-id <your-client-id>\n",
        ).into())
    })?;

    let http = reqwest::Client::new();

    // ── Step 1: request device code ───────────────────────────────────────────
    let dc_resp = http
        .post(DEVICE_CODE_URL)
        .form(&[
            ("client_id", client_id.as_str()),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await?;

    if !dc_resp.status().is_success() {
        let status = dc_resp.status();
        let body = dc_resp.text().await.unwrap_or_default();
        return Err(Error::Other(format!(
            "Device code request failed ({status}).\n\
             Body: {body}\n\n\
             Check:\n\
             • App registration → Authentication → \"Allow public client flows\" = Yes\n\
             • Supported account types = \"Personal Microsoft accounts only\"\n\
             • App registered with Mojang API (https://help.minecraft.net/hc/en-us/articles/16254801392141)\n\
             • The client-id matches your app registration"
        )));
    }

    let dc: DeviceCodeResponse = dc_resp.json().await?;

    println!(
        "Open this URL in your browser:\n  {}\n\nEnter code: {}",
        dc.verification_uri, dc.user_code
    );
    println!("\nWaiting for login…");

    // ── Step 2: poll for MSA token ────────────────────────────────────────────
    let poll_interval = Duration::from_secs(dc.interval.max(5));
    let deadline = std::time::Instant::now() + Duration::from_secs(dc.expires_in);

    let msa_access_token = loop {
        tokio::time::sleep(poll_interval).await;

        if std::time::Instant::now() > deadline {
            return Err(Error::Other("Device code expired. Run `xlauncher auth login` again.".into()));
        }

        let resp: TokenResponse = http
            .post(TOKEN_URL)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", client_id.as_str()),
                ("device_code", dc.device_code.as_str()),
            ])
            .send()
            .await?
            .json()
            .await?;

        match resp {
            TokenResponse::Success { access_token } => break access_token,
            TokenResponse::Pending { error } if error == "authorization_pending" => continue,
            TokenResponse::Pending { error } => {
                return Err(Error::Other(format!("Auth error: {error}")));
            }
        }
    };

    // ── Step 3: MSA token → Minecraft token ──────────────────────────────────
    // minecraft-msa-auth uses reqwest 0.13; we alias it as reqwest_v13.
    let mc_http = reqwest_v13::Client::new();
    let flow = MinecraftAuthorizationFlow::new(mc_http);

    let mc_token = flow
        .exchange_microsoft_token(&msa_access_token)
        .await
        .map_err(|e| {
            let hint = if e.to_string().contains("403") {
                "\n\nThe Microsoft account used does not have a Minecraft: Java Edition \
                 entitlement.\nVerify ownership at https://minecraft.net — make sure you're \
                 logged in with the same account and Java Edition appears in your profile."
            } else if e.to_string().contains("xbox") || e.to_string().contains("Xbox") {
                "\n\nNo Xbox profile found. Create one at https://xbox.com before retrying."
            } else {
                ""
            };
            Error::Other(format!("Minecraft token exchange failed: {e}{hint}"))
        })?;

    let minecraft_access_token = mc_token.access_token().as_ref().to_owned();

    // ── Step 4: get Minecraft profile (real UUID + username) ──────────────────
    let profile_resp = http
        .get(MC_PROFILE_URL)
        .bearer_auth(&minecraft_access_token)
        .send()
        .await?;

    if !profile_resp.status().is_success() {
        let status = profile_resp.status();
        let body = profile_resp.text().await.unwrap_or_default();
        return Err(Error::Other(format!(
            "Minecraft profile fetch failed ({status}).\n\
             Body: {body}\n\n\
             The account may not own Minecraft Java Edition."
        )));
    }

    let profile: McProfile = profile_resp.json().await?;

    // Mojang returns UUID without dashes — add them back.
    let uuid = format_uuid(&profile.id);

    cfg.player.username = profile.name.clone();
    cfg.player.uuid = uuid;
    cfg.player.access_token = minecraft_access_token;

    config::save_global_config(&cfg).await?;
    println!("Logged in as {}.", profile.name);

    Ok(())
}

pub async fn logout() -> Result<()> {
    let mut cfg = config::load_global_config().await?;
    cfg.player.access_token = String::new();
    cfg.player.uuid = offline_uuid(&cfg.player.username);
    config::save_global_config(&cfg).await?;
    println!(
        "Logged out. Offline mode active (username: {}, uuid: {}).",
        cfg.player.username, cfg.player.uuid
    );
    Ok(())
}

pub async fn status() -> Result<()> {
    let cfg = config::load_global_config().await?;
    if cfg.player.access_token.is_empty() {
        println!(
            "Offline mode\n  username : {}\n  uuid     : {}",
            cfg.player.username, cfg.player.uuid
        );
    } else {
        println!(
            "Logged in\n  username : {}\n  uuid     : {}",
            cfg.player.username, cfg.player.uuid
        );
    }
    Ok(())
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn format_uuid(raw: &str) -> String {
    if raw.len() == 32 {
        format!(
            "{}-{}-{}-{}-{}",
            &raw[..8],
            &raw[8..12],
            &raw[12..16],
            &raw[16..20],
            &raw[20..]
        )
    } else {
        raw.to_owned()
    }
}
