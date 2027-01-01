# Changelog

All notable changes to SwiftClean are documented in this file.

## [0.1.0] — First public release

SwiftClean is a modern, transparent Windows 10/11 x64 cleaner, optimizer and system manager.

### Added

- **Smart Cleaner** — scans and removes temporary files, Windows and browser caches, Windows Update
  logs, Delivery Optimization cache, error reports and old-installation leftovers (for example
  `Windows.old`). In-use or locked files are skipped and reported, never forced.
- **Disk Analyzer** — finds the largest folders and files plus heavy files untouched for a long
  time, with `safe`, `review` and `protected` recommendations. Deletion is limited to validated
  safe paths.
- **Restore Point Manager** — lists, creates, enables and deletes restore points via Windows' own
  `Checkpoint-Computer` / VSS tooling, and starts a system rollback when you ask for it.
- **Optimization Presets** — Gaming, Max Battery, Balanced and Basic with one click. Every change
  is snapshotted first, and every preset backup can be reverted exactly.
- **Power & Performance** — detects desktop/laptop/battery state and shows scheme, core parking
  and heavy startup entries with device-specific recommendations. Core parking overrides are
  reversible.
- **Debloater** — lists preinstalled UWP/Appx packages with recommended / optional / protected
  classification. Protected system, framework and Store components are never offered for removal.
  Includes five documented telemetry-reduction registry tweaks with backup and restore.
- **Uninstaller** — uninstalls classic desktop programs through their own uninstallers and
  proposes `AppData` / `ProgramData` leftovers for cleanup after the uninstaller has finished.
- **Startup Manager** — manages Run keys, Startup folders, auto-start services and non-Microsoft
  scheduled tasks. Items can be disabled reversibly or delayed via per-user scheduled tasks.
- **Windows License Manager** — reads activation status and drives Microsoft's own
  `slmgr.vbs` (`/ipk`, `/ato`, `/dlv`) and `slui.exe`. It never bypasses activation.
- **Self-updater** — checks GitHub Releases, downloads the portable archive, verifies its SHA-256
  against `SHA256SUMS.txt`, then swaps binaries through the elevated helper and restarts.
- **Transparent action log** — every operation, PowerShell/CMD command and system change is shown
  in the live in-app console and appended to `%APPDATA%\SwiftClean\logs\actions-YYYY-MM-DD.log`.
- **Design & personalization** — five themes (Dark, Light, Cyberpunk, Minimalism, Anime/Neon),
  custom accent color, corner radius, Mica / Acrylic / solid backdrop, theme backgrounds, built-in
  ambient/lo-fi player and UI sounds.
- **Ten languages** — English, Русский, 简体中文, Español, Deutsch, Français, Português, 日本語,
  한국어, Türkçe. Language is auto-detected from Windows and can be changed instantly.

### Safety model

- **No aggressive registry cleaning.**
- **No timed `EmptyWorkingSet` RAM "optimization".**
- **No hidden activity** — all elevated actions go through a whitelisted helper whose commands are
  logged in the in-app console.
- **Elevation only when needed** — the main app runs non-elevated; privileged work happens in a
  separate `swiftclean-helper.exe` started with a UAC prompt.
- **Reversible changes** — presets, telemetry tweaks, core parking, startup items and services
  store the original values before changing anything.

### Downloads

| Asset | Description |
|---|---|
| `SwiftClean_0.1.0_x64-setup.exe` | Windows x64 installer |
| `SwiftClean_0.1.0_x64-portable.zip` | Portable build (`swiftclean.exe` + `swiftclean-helper.exe`) |
| `SHA256SUMS.txt` | SHA-256 checksums for both downloads |

### Known limitations

- Windows 10/11 x64 only.
- Mica/Acrylic transparency depends on the Windows version and graphics configuration; themes
  fall back to solid backgrounds gracefully.
- Self-update requires access to GitHub Releases.
