# xlauncher

CLI-first Minecraft launcher powered by [`minecraft-java-rs-core`](https://github.com/minecraft-rs/minecraft-java-rs-core).

```
xlauncher list versions
xlauncher add my-instance
xlauncher play my-instance
```

## Build & install

```bash
cargo install --path .
```

## Commands

| Command | Description |
|---|---|
| `list versions [filter]` | Show installed versions (`--remote` to fetch from Mojang, `--snapshots`) |
| `list instances` | Show all instances |
| `add <name>` | Create a new instance (`-v 1.21.4`, `--loader fabric`, `--min-mem 2G`, `--max-mem 4G`); defaults to latest release |
| `remove <name>` | Delete an instance (`--force` skips confirmation) |
| `play <name>` | Download (if needed) and launch an instance |
| `config show` | Show all settings |
| `config set <key> <value>` | Change a setting (see keys below) |
| `auth login` | Log in with a Microsoft account (device code flow) |
| `auth logout` | Switch to offline mode |
| `auth status` | Show current auth state |

### Config keys

`username`, `uuid`, `memory-min`, `memory-max`, `download-concurrency`, `minecraft-dir`, `azure-client-id`

## Authentication

xlauncher supports both **online** (Microsoft account) and **offline** (cracked) modes.

### Offline mode

Works out of the box — no setup needed. A deterministic UUID is derived from your username.

```bash
xlauncher config set username Steve
xlauncher play my-instance
```

### Online mode (Microsoft account)

You need to register an Azure app and link it to Mojang's API.

#### 1. Register an Azure app

Go to [portal.azure.com](https://portal.azure.com) → **App registrations** → **New registration**:

- **Name**: anything (e.g. `xlauncher`)
- **Supported account types**: _Personal Microsoft accounts only_

#### 2. Enable public client flows

In your app → **Authentication** tab:

- **Add a platform** → **Mobile and desktop applications**
- **Advanced settings** → **Allow public client flows**: **Yes**

This is required for the device code flow (no client secret needed).

#### 3. Register with Mojang's API

Follow the steps at:
[https://help.minecraft.net/hc/en-us/articles/16254801392141](https://help.minecraft.net/hc/en-us/articles/16254801392141)

This links your Azure app to Minecraft's authentication services.

#### 4. Configure and log in

```bash
xlauncher config set azure-client-id <your-application-id>
xlauncher auth login
```

A URL and a short code will be printed. Open the URL in your browser, enter the code, and sign in with the Microsoft account that owns Minecraft: Java Edition.

## Data layout

```
~/.xlauncher/
├── config.json          global config (username, token, memory defaults…)
├── minecraft/           shared game files (libraries, assets, runtimes, versions)
└── instances/
    └── <name>/
        ├── instance.json
        ├── saves/
        └── mods/
```
