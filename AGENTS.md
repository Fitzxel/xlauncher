# xlauncher — Agent Context

This file is the entry point for AI agents working on xlauncher.
Read this before touching any code.

---

## What this project is

`xlauncher` is a Minecraft Java Edition launcher written in Rust.
It wraps `minecraft-java-rs-core` (local path dep `../minecraft-java-rs-core`)
and exposes three interaction surfaces: CLI, Web UI, and MCP server.

---

## Core dependency — minecraft-java-rs-core

| Symbol | Path |
|---|---|
| `Launcher` | `minecraft_java_rs_core::launcher::Launcher` |
| `LaunchOptions` | `minecraft_java_rs_core::launcher::options::LaunchOptions` |
| `LaunchEvent` | `minecraft_java_rs_core::launcher::LaunchEvent` |
| `MemoryConfig` | `minecraft_java_rs_core::launcher::options::MemoryConfig` |
| `LoaderConfig` | `minecraft_java_rs_core::launcher::options::LoaderConfig` |
| `LoaderType` | `minecraft_java_rs_core::models::loader::LoaderType` |
| `Authenticator` | `minecraft_java_rs_core::models::minecraft::Authenticator` |
| `MojangVersionManifest` | `minecraft_java_rs_core::models::minecraft::MojangVersionManifest` |

**Key API flow:**
```rust
let (tx, mut rx) = mpsc::channel(128);
let mut launcher = Launcher::new(options);
let handle = tokio::spawn(async move { launcher.start(tx).await });
while let Some(event) = rx.recv().await { /* handle progress + game log */ }
let mut child = handle.await??;
child.wait().await?;
```

`start()` = `download_game()` + `launch()`. It returns a `Child` immediately
after the game process is spawned. The channel closes naturally when the game
exits (stdout/stderr piping tasks drop their senders).

**Important:** `LaunchOptions.instance` maps to a sub-directory under `.path`.
Shared game files (libraries, assets, runtimes) live in `.path`.
Per-instance data (saves, mods, gameData.json) lives in `.path/instances/<name>`.

---

## Data layout

```
~/.xlauncher/
├── config.json              GlobalConfig
├── minecraft/               shared game files (LaunchOptions.path)
└── instances/<name>/
    └── instance.json        InstanceConfig
```

---

## Key types in this codebase

### `GlobalConfig` (`src/config.rs`)
```rust
pub struct GlobalConfig {
    pub minecraft_dir: PathBuf,   // → LaunchOptions.path
    pub player: PlayerConfig,
}
pub struct PlayerConfig {
    pub username: String,
    pub access_token: String,     // empty = offline mode
    pub uuid: String,
}
```

### `InstanceConfig` (`src/config.rs`)
```rust
pub struct InstanceConfig {
    pub name: String,
    pub version: String,          // e.g. "1.20.1", "latest_release"
    pub loader: Option<String>,   // "fabric" | "forge" | "neoforge" | "quilt" | "legacyfabric" | None
    pub loader_build: String,     // "latest" | "recommended" | exact version
    pub memory_min: String,       // e.g. "1G"
    pub memory_max: String,       // e.g. "4G"
    pub created_at: DateTime<Utc>,
    pub last_played: Option<DateTime<Utc>>,
}
```

---

## Current CLI surface

```
xlauncher list versions [--snapshots] [--limit N]
xlauncher list instances
xlauncher add <version> [--name NAME] [--loader LOADER] [--loader-build BUILD]
                        [--memory-min MIN] [--memory-max MAX]
xlauncher remove <name> [--force]
xlauncher play <name> [--username USERNAME]
```

---

## Phase roadmap

See `PLAN.md` for the full task list. Upcoming phases:
- **Phase 2**: auth + config subcommands
- **Phase 3**: instance management (edit, clone, import/export)
- **Phase 4**: mods/modpacks via Modrinth + CurseForge APIs
- **Phase 5**: web UI (Axum + Vite/React + HeroUI)
- **Phase 6**: MCP server for AI agent integration

---

## Conventions

- Async runtime: `tokio` (full features)
- Error type: `crate::error::Error` (see `src/error.rs`) — use `?` everywhere
- No comments unless the WHY is non-obvious
- No unwrap in non-test code; propagate with `?` or map to `Error::Other`
- Loader strings in InstanceConfig are lowercase: `"fabric"`, `"neoforge"`, etc.
- Config files are pretty-printed JSON
