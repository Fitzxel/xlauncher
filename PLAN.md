# xlauncher — Project Plan

## Vision

CLI-first Minecraft launcher powered by `minecraft-java-rs-core`.
The same binary eventually exposes three interaction surfaces:

1. **CLI** — primary UX (`xlauncher list versions`, `xlauncher play <name>`, …)
2. **Web UI** — local Vite dev server + browser interface (optional, on-demand)
3. **MCP server** — interact with xlauncher from AI agents

---

## Architecture

```
xlauncher/
├── src/
│   ├── main.rs              entry point + tokio runtime
│   ├── cli.rs               clap command definitions
│   ├── config.rs            GlobalConfig + InstanceConfig + I/O helpers
│   ├── error.rs             unified Error / Result types
│   └── commands/
│       ├── list.rs          list versions (Mojang API) / list instances
│       ├── add.rs           create instance
│       ├── remove.rs        delete instance
│       └── play.rs          download + launch via minecraft-java-rs-core
└── PLAN.md / AGENTS.md
```

**Data layout on disk:**
```
~/.xlauncher/
├── config.json              GlobalConfig (player name, UUID, MC dir)
├── minecraft/               shared game files (libraries, assets, runtimes)
│   ├── libraries/
│   ├── assets/
│   └── versions/
└── instances/
    └── <name>/
        ├── instance.json    InstanceConfig (version, loader, memory, …)
        ├── saves/           per-instance world saves
        └── mods/            per-instance mods folder
```

---

## Tasks

### Phase 1 — Core CLI (base)
- [x] Project scaffolding (Cargo.toml, module layout)
- [x] `xlauncher list versions [--snapshots] [--limit N]`
- [x] `xlauncher list instances`
- [x] `xlauncher add <version> [--name] [--loader] [--memory-min] [--memory-max]`
- [x] `xlauncher remove <name> [--force]`
- [x] `xlauncher play <name> [--username]`

### Phase 2 — Auth & Config CLI
- [ ] `xlauncher config set username <name>`
- [ ] `xlauncher config set memory-max <value>`
- [ ] `xlauncher config show`
- [ ] Microsoft OAuth flow (`xlauncher auth login` / `xlauncher auth logout`)
- [ ] Offline UUID derivation from username (Java name-UUID algorithm)

### Phase 3 — Instance Management
- [ ] `xlauncher instance edit <name>` — edit loader/memory/version
- [ ] `xlauncher instance info <name>` — detailed view incl. last-played
- [ ] `xlauncher instance clone <name> <new-name>`
- [ ] `xlauncher instance import <zip>` / `xlauncher instance export <name>`

### Phase 4 — Mods & Modpacks (Modrinth / CurseForge)
- [ ] `xlauncher search <query> [--loader fabric] [--version 1.20.1]`
- [ ] `xlauncher mod add <slug/id> --instance <name>`
- [ ] `xlauncher mod list --instance <name>`
- [ ] `xlauncher mod remove <slug> --instance <name>`
- [ ] `xlauncher modpack add <slug> [--name <name>]` — create instance from modpack
- [ ] `xlauncher modpack update --instance <name>`
- [ ] Modrinth API client (`src/api/modrinth.rs`)
- [ ] CurseForge API client (`src/api/curseforge.rs`)

### Phase 5 — Web UI
- [ ] `xlauncher web` — start local Vite/Axum server + open browser
- [ ] REST API layer (`src/web/`) wrapping existing commands
- [ ] WebSocket endpoint for real-time launch events
- [ ] React frontend (HeroUI components) in `web/`

### Phase 6 — MCP Server
- [ ] `xlauncher mcp` — start MCP server (stdio transport)
- [ ] Tools: `list_instances`, `add_instance`, `play_instance`, `search_mods`, `add_mod`
- [ ] Resources: active instance state, launch log
- [ ] MCP server impl in `src/mcp/` using `rmcp` or custom stdio handler
