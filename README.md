# Drift for Windows

Drift is a movable desktop notch that keeps your music, focus timer and files within reach. Dock it on any edge of your screen or drag it anywhere on the desktop.

**[Download Drift for Windows x64](https://github.com/Lakshhjain/Drift/releases/latest/download/Drift-Windows-x64.zip)** · [Release notes](https://github.com/Lakshhjain/Drift/releases/latest) · [Report a bug](https://github.com/Lakshhjain/Drift/issues/new)

<p>
  <img src="docs/music.png" alt="Music controls and four most-used apps with sample activity totals" width="48%" />
  <img src="docs/focus.png" alt="Focus timer set to 25 minutes with four duration presets" width="48%" />
</p>

## Get started

1. Download the ZIP for 64-bit Windows 10 (version 1809 or later) or Windows 11. Extract it and run `Drift.exe`. The app is unsigned, so Windows may show a warning.
2. Hover over the strip at the top of your screen or click the Drift icon in the system tray. **Ctrl + Alt + N** toggles the panel when the shortcut is available.
3. Right-click the tray icon to open **Settings**. Choose an edge under **Position**, or drag the bottom handle of the open panel to move it.

Drift starts in **Smart** mode. If a window covers the strip, hold **Ctrl** while hovering over its usual position to reveal it. You can also choose **Always**, **Ghost** for a faint click-through strip, or **Tray only**.

## Inside the panel

| Tab | What you can do |
| --- | --- |
| Music | Control the current media player and seek through supported tracks. With activity tracking enabled, switch to your most-used open apps. |
| Focus | Start a timer from 1 to 180 minutes. The collapsed strip shows the remaining time. Quitting Drift ends the session. |
| Activity | Review daily and weekly app usage and set a 30-minute daily alert per app. |
| Inbox | Drop files onto the notch, then drag them into another app. Removing a shortcut leaves the original file in place. |
| Calendar | Browse months, select a date or jump back to today. |
| Bluetooth | Check connected devices and battery levels when Windows reports them. |

## Privacy and updates

Activity tracking is **off by default**. If enabled, Drift records app names and active time for a seven-day view. Choose **Settings → Clear activity** twice to erase the totals and alerts.

Drift stores settings, file paths and optional activity data in `%LOCALAPPDATA%\DriftNotch`. It makes no direct network requests and has no automatic updater.

- **Update** by choosing **Quit Drift** in Settings and replacing `Drift.exe` with the latest download. Your preferences stay in place.
- **Uninstall** by quitting Drift and deleting the executable. To remove saved data as well, delete the `DriftNotch` data folder.

## Build from source

Use PowerShell on Windows with the **x86_64-pc-windows-gnu** Rust toolchain, including `rust-lld`. From the repository root, run the following commands with [rustup](https://rustup.rs/) installed.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
.\build.ps1 -Test
.\Drift.exe
```

The script runs the tests and builds an optimized `Drift.exe` with `rustc`. Omit `-Test` to build only. Drift uses the Windows desktop APIs directly and has no third-party Rust dependencies.
