<div align="center">

<img src="assets/branding/swiftclean-master-1024.png" width="140" alt="SwiftClean logo" />

# SwiftClean

**A modern, transparent cleaner, optimizer and system manager for Windows 10/11 x64.**

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-0078D6.svg)](#requirements)
[![Latest release](https://img.shields.io/github/v/release/MrZidez/SwiftClean?include_prereleases&sort=semver)](https://github.com/MrZidez/SwiftClean/releases/latest)
[![Built with Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB.svg)](https://tauri.app)
[![Frontend: Svelte 5](https://img.shields.io/badge/Svelte-5-FF3E00.svg)](https://svelte.dev)
[![Languages](https://img.shields.io/badge/languages-10-8B5CF6.svg)](#languages)

[Features](#features) · [Screenshots](#screenshots) · [Safety](#safety--transparency) · [Download](#download) · [Donate](#donate) · [Build from source](#build-from-source)

</div>

---

SwiftClean keeps your PC clean and fast without tricks, hidden background activity or scary
"registry optimizers". It combines everyday maintenance tools in one polished, game-launcher-style
interface — and logs every command and system change in a live console you can watch.

## Features

| | |
|---|---|
| **Smart Cleaner** | Scans temporary files, Windows and browser caches, Windows Update logs, Delivery Optimization cache, error reports and old-installation leftovers such as `windows.old`. Locked or in-use files are skipped and reported. |
| **Disk Analyzer** | Finds the heaviest folders and files plus large files you have not touched for a long time. Each item is marked **safe**, **review** or **protected**, and only validated safe paths can be deleted. |
| **Restore Points** | Creates, lists and deletes system restore points, enables System Protection and launches a rollback with Windows' own tooling. |
| **Optimization Presets** | Gaming, Max Battery, Balanced and Basic — one click applies a curated set of reversible tweaks. Every preset snapshots the original values first so a backup can be reverted exactly. |
| **Power & Performance** | Detects desktops, laptops and battery state; shows power plans, core parking and heavy startup entries with tailored recommendations. Core parking overrides are reversible. |
| **Debloater** | Lists preinstalled UWP/Appx packages and classifies them as recommended, optional or protected. System, Store and framework packages are never offered for removal. Includes five documented telemetry tweaks with backup and restore. |
| **Uninstaller** | Runs a program's own uninstaller, waits for it to finish, then proposes `AppData` / `ProgramData` leftovers for optional cleanup. |
| **Startup Manager** | Manages Run keys, Startup folders, auto-start services and non-Microsoft scheduled tasks. Items can be disabled reversibly or delayed at sign-in through per-user scheduled tasks. |
| **License Manager** | Shows Windows activation status and drives Microsoft's own `slmgr.vbs` (`/ipk`, `/ato`, `/dlv`) and `slui.exe`. It never bypasses activation. |
| **Self-updater** | Checks GitHub Releases, downloads the portable archive, verifies its SHA-256 against `SHA256SUMS.txt`, swaps the binaries via the elevated helper and restarts. |
| **Personalization** | Dark, Light, Cyberpunk, Minimalism and Anime/Neon themes; custom accent color, corner radius, Mica/Acrylic/solid backdrops, theme backgrounds, a built-in ambient/lo-fi player and UI click sounds. |

## Screenshots

All screenshots show the real application (interface language: Russian — every screen is also available in the other nine languages).

| Dashboard | Smart Cleaner |
|---|---|
| ![Dashboard](docs/screenshots/dashboard.png) | ![Smart Cleaner](docs/screenshots/cleaner.png) |
| **Disk Analyzer** | **Optimization Presets** |
| ![Disk Analyzer](docs/screenshots/disk.png) | ![Optimization Presets](docs/screenshots/presets.png) |
| **Startup Manager** | **Settings & Personalization** |
| ![Startup Manager](docs/screenshots/startup.png) | ![Settings](docs/screenshots/settings.png) |

## Safety & transparency

SwiftClean is built around a few strict rules:

- **No aggressive registry cleaning.** SwiftClean never "cleans" the registry. Registry changes are
  limited to documented, reversible optimization and privacy settings, each stored in a backup.
- **No timed `EmptyWorkingSet` RAM "optimization".** Memory tricks that only make Task Manager look
  good are not included.
- **No hidden activity.** Every operation, every PowerShell/CMD command and every system change is
  streamed to the in-app console and appended to
  `%APPDATA%\SwiftClean\logs\actions-YYYY-MM-DD.log`.
- **Least privilege.** The main app `swiftclean.exe` runs as a normal user. System changes are
  performed by a separate elevated sidecar, `swiftclean-helper.exe`, which is started with a UAC
  prompt only when you ask for a privileged action. The helper accepts only a fixed whitelist of
  operations and re-validates every request (for example, protected UWP packages, unsafe disk paths
  and non-allowlisted URLs are refused).
- **Reversible by design.** Presets, telemetry tweaks, core parking overrides, startup items and
  services save their original state in `%APPDATA%\SwiftClean\backups` or
  `%ProgramData%\SwiftClean\state` before changing anything.
- **Sensitive locations are off-limits.** SwiftClean never deletes `C:\Windows\Installer`,
  `ProgramData\Package Cache`, user documents or anything outside its vetted category roots.
- **Open source and unobfuscated.** The full source is in this repository under GPL-3.0-or-later.

Where does my data live?

| Path | Contents |
|---|---|
| `%APPDATA%\SwiftClean\settings.json` | UI settings |
| `%APPDATA%\SwiftClean\logs\actions-YYYY-MM-DD.log` | Daily action and command log |
| `%APPDATA%\SwiftClean\backups\` | Preset and telemetry backups (revert data) |
| `%LOCALAPPDATA%\SwiftClean\ipc\` | Per-session helper IPC files (removed when closed) |
| `%LOCALAPPDATA%\SwiftClean\updates\` | Downloaded and verified update archives |
| `%ProgramData%\SwiftClean\state\` | Machine-wide state: original core parking values, disabled/delayed startup records |

## Download

Grab the latest build from the [Releases](https://github.com/MrZidez/SwiftClean/releases/latest) page:

| Asset | Description |
|---|---|
| `SwiftClean_<version>_x64-setup.exe` | Installer (per-user install, no admin needed to install) |
| `SwiftClean_<version>_x64-portable.zip` | Portable build — unpack and run `swiftclean.exe` |
| `SHA256SUMS.txt` | SHA-256 checksums for both downloads |

The portable archive contains `swiftclean.exe` and `swiftclean-helper.exe`; keep them in the same
folder. Verify downloads with:

```powershell
Get-FileHash .\SwiftClean_0.2.2_x64-portable.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

### Requirements

- Windows 10 or Windows 11, x64
- Microsoft Edge WebView2 Runtime (preinstalled on Windows 11 and current Windows 10)
- Internet access only for update checks

### Self-update

SwiftClean checks the GitHub Releases feed of `MrZidez/SwiftClean`. When a newer release exists,
it downloads the `*_x64-portable.zip` asset, verifies its SHA-256 against the release's
`SHA256SUMS.txt`, then asks the elevated helper to rename the running binaries to `*.old`, place the
new files and restart the app. Leftover `*.old` files are removed on the next start.

## Donate

SwiftClean is free and open source. If you find it useful and want to support development,
you can send a donation to one of the addresses below. Thank you.

### USDT — BEP20 (BNB Smart Chain)

```text
0x90ec80E37d844121f9ef35D6417cA1d2257681a8
```

### USDT — TRC20 (Tron)

```text
TKqsbdcH5J5tz8VigsKmP8GrzgoHkwafCb
```

### SOL (Solana)

```text
E3Rf4p56RR27s9LVCJ9iX7VmH5uDLjmw5uLJdDBkabP1
```

### TON (Gram)

```text
UQBI04LJnQ7zB54E0fvGco0MAWjdCOPK6NBpPy9KpsKOksPH
```

> Send only the matching asset and network to each address. Transactions on the wrong network
> cannot be recovered.

## Languages

English · Русский · 简体中文 · Español · Deutsch · Français · Português · 日本語 · 한국어 · Türkçe

The interface language is detected from Windows on first launch (falling back to English) and can
be switched instantly in Settings.

## Build from source

### Prerequisites

- Windows 10/11 x64
- [Rust](https://rustup.rs/) stable with the `x86_64-pc-windows-msvc` target
- MSVC C++ build tools (Visual Studio Build Tools with the "Desktop development with C++" workload)
- Node.js 20.19+ (Node 24 recommended) and npm
- WebView2 Runtime

### Commands

```powershell
npm ci                  # install frontend dependencies
npm run check:i18n      # verify all 10 locale files have identical keys
npm run check           # svelte-check + TypeScript diagnostics
npm run build           # build the Svelte frontend into dist/
npm run build:helper    # build swiftclean-helper.exe into src-tauri/binaries/
npm run app:build       # build helper + frontend + NSIS installer
```

`npm run app:build` produces:

- `target/release/swiftclean.exe`
- `target/release/bundle/nsis/SwiftClean_<version>_x64-setup.exe`

For development with hot reload:

```powershell
npm run app:dev
```

Cargo workspace checks:

```powershell
cargo check --workspace
```

### Project structure

```
crates/core/        Shared Rust library: safety rules, system operations, types
crates/helper/      Elevated helper sidecar (requireAdministrator manifest, whitelisted ops)
src-tauri/          Tauri 2 shell: commands, helper bridge, updater, capabilities, icons
src/                Svelte 5 + TypeScript frontend
  lib/              API bindings, stores, types, reusable components, theme engine
  pages/            Dashboard, Cleaner, Disk Analyzer, Restore Points, Presets, Power,
                    Debloater, Uninstaller, Startup, License, Settings
  i18n/locales/     10 locale files (flat JSON keys)
assets/             Branding, flags, backgrounds, music and UI sounds
scripts/            Asset generators, i18n check, helper build script
docs/               Asset specification and screenshots
.github/workflows/  Release pipeline (Windows x64 build + GitHub Release)
```

### How the elevated helper works

1. The frontend calls a Tauri command such as `priv_op("clean.delete", { categories })`.
2. In-process code validates the request against an operation whitelist.
3. The main app creates a session folder under `%LOCALAPPDATA%\SwiftClean\ipc\` and launches
   `swiftclean-helper.exe --session <dir> --parent <pid>` with `ShellExecuteExW` + `runas`.
4. Requests and results are exchanged as files (`*.req.json`, `*.events.ndjson`). Log events are
   streamed back live; a final `done` entry carries the result.
5. The helper re-validates every parameter, performs the operation, appends all commands to the
   event stream, and exits when the app closes or the `shutdown.flag` file appears.

See [`docs/ASSETS.md`](docs/ASSETS.md) for the asset specification and
[`assets/audio/CREDITS.md`](assets/audio/CREDITS.md) for audio credits.

## Credits

- Design, code and maintenance: [MrZidez](https://github.com/MrZidez)
- Music tracks: see [`assets/audio/CREDITS.md`](assets/audio/CREDITS.md)
- Built with [Tauri](https://tauri.app), [Svelte](https://svelte.dev), [Vite](https://vite.dev) and
  [Rust](https://www.rust-lang.org)

## License

SwiftClean is free software licensed under the
[GNU General Public License v3.0 or later](LICENSE).
