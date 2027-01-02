# Drift for Windows

Drift is a movable desktop notch for Windows. The small strip shows the time, your current track, or a focus countdown. Open it to control playback, switch apps, check Bluetooth batteries, or drag files between windows.

**[Download Drift for Windows x64](https://github.com/Lakshhjain/Drift/releases/latest/download/Drift-Windows-x64.zip)** · [Release notes](https://github.com/Lakshhjain/Drift/releases/latest) · [MIT license](LICENSE)

Windows 11 or Windows 10 version 1809 and later · x64 · Portable · No installer required

[Setup](#setup) · [Shortcuts](#shortcuts-and-controls) · [Features](#features) · [Settings](#settings) · [Privacy](#privacy-and-local-data) · [Troubleshooting](#troubleshooting) · [Updates](#update-or-uninstall)

<p>
  <img src="docs/music.png" alt="Music controls with four most-used apps and sample activity totals" width="48%" />
  <img src="docs/focus.png" alt="Focus timer set to 25 minutes with four presets and the Start focus button" width="48%" />
</p>

## Setup

1. [Download **Drift-Windows-x64.zip**](https://github.com/Lakshhjain/Drift/releases/latest/download/Drift-Windows-x64.zip). If you're on the Releases page, choose this file under **Assets**. The **Source code** archives are for developers.
2. Right-click the ZIP, choose **Extract All**, and pick a folder where you want to keep Drift.
3. Open the extracted folder and double-click **Drift.exe**. The build is unsigned, so Windows may show a publisher warning.
4. **Settings** opens on first launch. Leave **Smart** selected to hide the strip when another window covers it, or choose **Always** to keep it visible during normal use.

**Try it now.** Hover over the strip at the top center of your screen. Select **Focus → 25 min → Start focus**, then press <kbd>Esc</kbd>. The timer keeps running in the strip.

> **Can't find Drift?** Click the Drift icon near the clock on the Windows taskbar. Check the **^** menu for hidden icons. Right-click the icon to go straight to **Settings**.

<details>
<summary>Start Drift automatically when you sign in (optional)</summary>

1. Press <kbd>Win</kbd> + <kbd>R</kbd>, type `shell:startup`, and press <kbd>Enter</kbd>.
2. In the folder that opens, right-click an empty area and choose **New → Shortcut**.
3. Browse to the extracted `Drift.exe`, select **Next**, then **Finish**.

Remove that shortcut to stop launching Drift at sign-in. [Windows startup guide](https://support.microsoft.com/en-us/windows/experience/startup-boot/configure-startup-applications-in-windows)

</details>

## Shortcuts and controls

| To do this | Use this |
| --- | --- |
| Open or collapse Drift from another app | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>N</kbd> or click the tray icon |
| Reveal a hidden or click-through strip | Hold <kbd>Ctrl</kbd> and briefly hover over the strip's usual position in **Smart** or **Ghost** mode |
| Collapse the panel without quitting | Press <kbd>Esc</kbd> or click the bottom handle |
| Keep the panel open when you move away | Click the pin in the upper right. Click it again to unpin |
| Move the notch | Drag the bottom handle of the open panel |
| Open Settings | Click the gear, or right-click the panel or tray icon |
| Scroll a long list | Use the mouse wheel in **Activity**, **Inbox**, or **Bluetooth** |
| Exit completely | Choose **Settings → Quit Drift** |

Check the upper-right corner of **Settings** for the keyboard shortcut. If it says **Use the tray icon**, Windows couldn't assign the shortcut to Drift.

## Features

### Music and app switching

Start playback in a media app, then open **Music**. Use previous, play/pause, or next. Drag the progress bar to seek when the player supports it.

Choose **Enable tracking** under **Most used** to see up to four apps ranked by active time over the last seven days. Click a tile to switch to an existing window. If the app is closed, launch it first.

### Focus timer

Choose **15**, **25**, **45**, or **60 min**, or use **−** and **+** to set any duration from 1 to 180 minutes. Select **Start focus**. You can **Pause**, **Resume**, or **Reset** the timer. Drift sends a Windows notification when time is up. Quitting Drift ends the session.

### Inbox and activity

<p>
  <img src="docs/inbox.png" alt="Inbox with two sample files, Add files, locate and remove controls" width="48%" />
  <img src="docs/activity.png" alt="Activity with sample daily usage, a seven-day chart and a bell beside each app" width="48%" />
</p>

- **Inbox** keeps up to 200 file shortcuts. Drop files onto the notch or choose **+ Add files**. Drag a file from the list into another app, or click its name to locate it in File Explorer. The **×** removes only the shortcut. The original file stays in place.
- **Activity** is off by default. Choose **Enable tracking** to compare **Today** and **7 days**. Click the bell beside an app for a daily notification at 30 minutes of use. Click it again to turn the alert off.

### Calendar and Bluetooth

The two icons between **Inbox** and the gear open these tools. Hover over an icon to see its name.

- **Calendar** lets you browse months, select a date, and jump back to **Today**.
- **Bluetooth** shows connected devices and battery percentages when Windows provides them. The list refreshes about every 15 seconds while open. Use the refresh icon to check immediately or **Bluetooth settings** to manage devices in Windows.

## Settings

Right-click the tray icon to change how Drift appears.

| Visibility | What happens |
| --- | --- |
| **Smart** (default) | The strip hides when a window covers it. Hold **Ctrl** over its position to reveal it. |
| **Always** | The strip stays visible over other windows. **Hide in full screen** still applies. |
| **Tray only** | The strip disappears. Use the tray icon or keyboard shortcut to open Drift. |
| **Ghost** | The strip is faint and clicks pass through it. Hold **Ctrl** over it to interact. |

<img src="docs/settings.png" alt="Settings showing Smart visibility, Top position, six switches, accent colors and data controls" width="430" />

- **Position** docks Drift at the **Top**, **Left**, **Right**, or **Bottom**. Drag the handle to set a floating position. Drift remembers your choice.
- **Open on hover** and **Hide in full screen** control when the panel appears.
- **Compact width** narrows the collapsed strip. **Reduce motion** limits animations. **Accent** changes the highlight color.
- **Play alert sounds** controls the sound for focus and app usage notifications.

## Privacy and local data

**Track app activity** is off by default. When enabled, Drift records foreground app names and active seconds by day for a seven-day view. Turning tracking off stops new measurements. To erase saved totals and app alerts, click **Settings → Clear activity** twice within three seconds.

Drift makes no direct network requests. Choose **Settings → Data folder** to open `%LOCALAPPDATA%\DriftNotch`.

| File | Contents |
| --- | --- |
| `settings.txt` | Preferences, position, and selected timer duration |
| `shelf.txt` | Paths to Inbox items |
| `activity.tsv` | Daily app usage totals |
| `alerts.txt` | Apps with a usage alert enabled |

## Troubleshooting

| Problem | What to try |
| --- | --- |
| The strip disappeared | Right-click the tray icon, choose **Always** and **Top**, then check **Hide in full screen**. |
| The panel closes before I finish | Click the pin in the upper right to keep it open. |
| Music says **Nothing playing** or seeking fails | Start a track in a player that supports Windows media controls. Available commands depend on the player. |
| An Inbox item is unavailable | If the original moved or was renamed, remove the old shortcut and add the file again. |
| Bluetooth shows **No battery data** | Reconnect the device and refresh. Some devices report a connection without a battery level. |

[Report a bug](https://github.com/Lakshhjain/Drift/issues/new) with your Windows version, Drift version, and the steps to reproduce it. Hide private file paths and app names in screenshots.

## Update or uninstall

Drift has no automatic updater. Choose **Settings → Quit Drift** before updating or uninstalling.

- **Update** by extracting the [latest ZIP](https://github.com/Lakshhjain/Drift/releases/latest/download/Drift-Windows-x64.zip), replacing the old `Drift.exe`, and launching it again. Your settings and Inbox stay in place.
- **Uninstall** by deleting `Drift.exe` and any startup shortcut you created. To erase saved data too, delete `%LOCALAPPDATA%\DriftNotch`. This leaves your original Inbox files alone.

## Build from source

<details>
<summary>Developer setup and tests on Windows x64</summary>

Install [Git](https://git-scm.com/downloads/win) and [rustup](https://rustup.rs/), then open PowerShell. The build uses the GNU Rust toolchain with `rust-lld`.

```powershell
git clone https://github.com/Lakshhjain/Drift.git
Set-Location Drift
rustup toolchain install stable-x86_64-pc-windows-gnu
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
.\build.ps1 -Test
.\Drift.exe
```

The [build script](build.ps1) runs the tests and compiles an optimized `Drift.exe` with `rustc`. Omit `-Test` to build only. Drift uses Windows desktop APIs directly and has no third-party Rust dependencies.

</details>

## License

Drift is released under the [MIT License](LICENSE). Copyright © 2027 Laksh Jain.
