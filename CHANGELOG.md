# Changelog

All notable changes to SwiftClean are documented in this file.

## [0.2.3] - 2027-01-02

### Fixed

- **Debloater loading**: the Appx package list is now deduplicated by package name (keeping the
  newest version). Packages installed for multiple users/versions no longer produce duplicate
  keys in the Svelte table, which could abort the render and leave the page stuck on
  "Reading installed packages…". The table key also includes the package full name as a guard.
- **Privileged operations**: frontend helper calls are now serialized through a queue so pages
  that load two things at once (Debloater apps + telemetry) no longer collide with
  `err.helper_busy`; Debloater also loads telemetry after the package list.
- **Restore Points**: enabling System Protection now starts the VSS/SDRSVC services, clears
  blocking `DisableSR`/`DisableConfig` values, persists `RPSessionInterval = 1`, and falls back
  to the `SystemRestoreConfig.Enable` WMI method if `Enable-ComputerRestore` fails. Protection
  status now also treats policy/registry `DisableSR` as disabled.
- **Restore Points UI**: loading state is always reset, even if the helper request fails.

## [0.2.2] - 2027-01-02

### Fixed

- **License page encoding**: repaired double-encoded (mojibake) HWID strings across 9 locales
  (the HWID card, its button, the activation note and HWID toasts now display correctly).
- **slmgr.vbs output**: licensing commands now run `cscript //U` with UTF-16 output redirected
  to temp files, so `slmgr.vbs /ato`, `/dlv`, `/ipk` output shows real localized text instead of
  `????` on systems where the console code page cannot represent Cyrillic (e.g. CP437).
- **License status**: `EvaluationEndDate` values from the Windows 1601 epoch are treated as
  unset instead of showing "1 Jan 1601".

## [0.2.1] - 2027-01-02

### Fixed

- **Power plans**: the active-plan parser no longer panics on localized `powercfg /list`
  output (GUID scanning is now byte-safe), and restoring a saved core-parking value of `0`
  works again while manual input stays limited to `1..=100`.
- **Debloater telemetry**: a successful restore now removes `telemetry-backup.json`, so the
  next disable takes a fresh snapshot instead of reusing stale pre-restore values.
- **Startup Manager**: failed delay creation rolls back only items that were disabled in the
  same request (previously it could re-enable items the user had already disabled); XML and
  write errors during delay creation also roll back now. Pending delay records are persisted
  before enable/restore steps so failures cannot leave dangling state.
- **Startup Manager**: missing `.exe`/`.lnk`/`.bat` targets are detected again instead of
  always reporting as present.
- **Cleaner**: reparse points inside cleaning roots stop the folder from being reported as
  fully removed.
- **Disk Analyzer**: children already deleted together with a selected parent are no longer
  reported as failed.
- **Update dialog**: the update modal footer (install/view/dismiss buttons) is kept outside
  conditional branches so it always renders; the About page shows the real app version.
- **Frontend**: replaced deprecated `{@const}` tags with `$derived` declaration tags — the
  project now type-checks with zero warnings.

### Added

- Unit tests for localized power-plan GUID parsing, byte-level GUID validation and missing startup-target detection (24 tests total).

## [0.2.0] - 2027-01-02

### Fixed

- **Action log no longer contains product keys or PowerShell script bodies.** PowerShell steps run
  from temporary `.ps1` files with only a short operation label logged; `/ipk` passes the key via
  the environment only.
- **Hardened helper IPC**: every request must carry a per-session random token passed to the helper
  on startup (never logged), stale/unreadable request files are dropped, and the helper processes
  stop blocking UI status queries. Operations return `err.helper_busy` while another operation runs.
- **Faster helper event streaming**: the bridge reads only newly appended event bytes instead of
  re-reading the whole event file every 20 ms.
- **HWID activation**: already-activated Windows is detected before edition lookup (no more
  "unsupported" on unusual SKUs); per-step activation output is logged including `clipup` results;
  cleanup only touches `Genuine*` files instead of every XML in the ClipSVC migration folder.
- **Updater**: the elevated helper re-verifies the SHA-256 of the update archive before extraction.
- **License status**: prefers a permanent, non-dependent Windows product over arbitrary licensed ones.
- **Misc**: atomic settings writes use unique temp names, old action logs are pruned after 30 days,
  disk deletion rejects reparse points up front, thumbnail cache errors are counted, stricter backup
  id validation, CSP enabled in the Tauri configuration, update-check timer cleaned up on unmount.
- **Frontend cleanup**: migrated deprecated `class:` directives to Svelte 5 class expressions, fixed
  light-mode selectors, and added a shared `runPrivileged` helper in the store.

### Added

- **Windows License Manager: digital license (HWID) activation** - one click activates Windows
  permanently for the current device. SwiftClean installs the edition's generic product key,
  generates and signs a GenuineAuthorization ticket and hands it to the built-in ClipSVC service,
  then asks SPP to activate. Implemented natively in Rust + PowerShell/WMI, with every command
  logged; no downloaded scripts and no patched system files.

## [0.1.0] - First public release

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
