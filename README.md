# Drift 1.4 for Windows

A small, movable desktop notch built with Rust and the Windows desktop APIs. Designed for 64-bit Windows 10 1809 or newer and Windows 11. No installer, account, browser engine or runtime download is required. This personal build is unsigned.

## Launch and updates

Use the same local app every time. On a PC where Drift was installed in the workspace, press Win + R, enter `C:\workspace\Drift\Drift.exe` and press Enter. Pin that executable to Start if desired. If a previous copy is running, right-click its tray icon and choose Quit Drift first. The black Settings panel shows Drift 1.4 and the time in 12-hour format.

The portable ZIP is an optional backup and also runs on its own. Both editions use the same local data folder on your PC. Older copies in Downloads stay independent. Running Drift a second time toggles the existing app. No automatic startup or network updater is installed.

Updates built from this project can be published to the fixed launch path with publish-local.ps1. The app picks up a replacement on its next launch. With a running build, finish any active timer before quitting and reopening. The release script verifies the executable and keeps a backup on replacement. Cloud sync is not required.

## Visibility

Right-click the tray icon to open Settings. Visibility and position are separate options.

- **Smart** hides the strip when your active window overlaps it. To bring it back, hold either Ctrl key for about a fifth of a second with the pointer where the collapsed strip sits. This works with ordinary hover disabled. Release Ctrl after opening. Click the tray icon if you lose track of the strip.
- **Ghost** leaves the closed strip faint and passes mouse clicks through to the app underneath. Hold Ctrl over the strip to open the solid interactive panel. Press Esc or move away to return to Ghost. The tray icon also works. Full-screen hiding still applies.
- **Always** keeps the strip visible over ordinary windows. You can turn ordinary hover on or off.
- **Tray only** hides the strip and disables the hover gesture. Click the tray icon to open Drift.
- **Position** offers Top, Left, Right and Bottom on the primary display. Drag the handle at the bottom of any open panel to float it anywhere within the desktop work area. Click the same handle to collapse. Drift saves the position and grows inward from the chosen edge. Choose Top to restore the original position.

Click the pin explicitly to keep a panel open. The tray no longer pins it automatically. Ctrl + Alt + N also toggles Drift when Windows allows the shortcut. While hidden, the focus timer still works and can notify you. Wall clocks and focus deadlines use AM/PM. Player times and timer durations are elapsed times.

## Controls

- **Music** follows the current Windows media session. Previous, play/pause and next target that player. Click or drag the timeline when the player exposes seeking. Without an accessible session, the transport buttons send standard Windows media commands. Artwork, metadata, timeline and commands depend on player support. Some apps report incomplete data or ignore media commands.
- **Most used** appears below the Music controls. Enable tracking there or in Settings to see up to four apps ranked by active time over the last seven calendar days. Click a tile to switch to an available window. Closed apps stay closed. Drift no longer reads AI usage logs. Old manual entries remain untouched on disk.
- **Calendar** is between Inbox and Bluetooth. Use the arrows to browse months and click a day to select it. The accent ring marks today when another date is selected. Today jumps back to the current local date. The calendar is a local date picker with no account or event sync.
- **Focus** offers 15, 25, 45 and 60 minutes, plus single-minute adjustments from 1 to 180. Pause, resume or reset the session. Remaining time appears in the closed strip. The deadline survives sleep while the app is running. Quitting ends the countdown. Windows notification and sound settings can affect alerts.
- **Activity** is off by default. Enable it in Activity or Settings. The app samples foreground executable names and active seconds every few seconds, ignoring periods with no input for over a minute. The ring shows today's total or the seven-day total. Bars show the past seven days. Scroll the list and click a bell to set a 30-minute daily app alert. Turning tracking off stops collection. Click Clear activity twice to delete recorded totals and alerts.
- **Inbox** accepts file drops on the notch and multi-select via Add files. Drag an item into a compatible app to copy or attach it. Click a name or its magnifier to locate it in Explorer. The × removes only the saved path. If a file moves, remove its entry and add it again. Scroll to see more than four items. The shelf holds up to 200 unique paths.
- **Bluetooth** shows only devices Windows confirms are connected. Scroll for more than four devices. Click the circular arrow to refresh or Bluetooth settings to manage devices. Drift checks on opening and every 15 seconds while visible. Windows supplies the battery percentages. Some devices do not report a level. Levels of 20% or less appear in orange.
- **Settings** also controls hover, full-screen hiding, alert sound, motion, compact width and three accents. Pinned panels stay visible over full-screen apps.

## Privacy and removal

Drift keeps its settings, file references, manual usage entries and optional activity totals in %LOCALAPPDATA%\DriftNotch. Open the data folder from Settings. It makes no direct network requests. It does not store window titles, keystrokes or screenshots. The optional activity log retains up to seven calendar days of totals while tracking is active. To uninstall, quit Drift and remove the extracted folder. Delete the data folder too if you want to erase settings and history.

## Source and tests

To rebuild and publish the stable installation, run the included publish-local.ps1 with -Build from the release folder. The source subfolder contains the Rust implementation and build script. From that folder run `./build.ps1 -Test` in PowerShell with the x86_64-pc-windows-gnu Rust toolchain on PATH, including rust-lld. The build uses rustc directly with no third-party crates. The tests cover calendar dates, app rankings, media commands, activity, focus, file actions, settings, Bluetooth connection filtering, placement, visibility and Ctrl hover. Run Drift.exe --check from a project folder containing a work directory for a temporary window test with isolated preferences.
