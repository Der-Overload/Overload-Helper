# Overload Optimizer

Overload is a native Windows 10 and 11 utility built with Rust, egui and Win32. It uses a graphite and soft blue interface with light, dark and system themes.

## Getting started

Home shows the Windows edition and build, memory use, active settings and available backups. Select a profile to review its changes or open a category for individual controls. The first checks appear while slower Windows queries run in the background.

- **Settings** cover privacy, Copilot, Recall, updates, Explorer, performance, power and networking. Availability depends on your Windows edition, installed features and permissions.
- **Applications** lists desktop and Store apps, startup entries and removable Windows packages. Review the account scope before removing packages.
- **Drivers** starts a full search when opened. Verified offers appear as they arrive. The counter tracks catalog entries separately from completed checks. Installation is a separate action. A blocked source, timeout or incomplete response leaves the search marked incomplete.
- **Security** reads Microsoft Defender status and opens Windows Security. It does not change protection settings or create exclusions.
- **History** keeps the last 100 events on this PC. Each entry contains a local timestamp, an action and a result. You can clear this list independently of backups.

Review any change that affects Windows Update, network access, installed apps or drivers. Blocking Windows Update can prevent security fixes. A saved setting can be restored when its backup is available. Cleanup and software removal can require separate recovery or reinstallation.

## Data and languages

Preferences are saved automatically. Settings and backups use `%APPDATA%\OverloadOptimizer`. Activity history uses `%LOCALAPPDATA%\OverloadOptimizer\history.json` and excludes file names, IP addresses and command output. Driver rollback data is separate. Driver and component searches contact external catalogs and can send hardware model identifiers.

The interface supports Brazilian Portuguese, English, Spanish, German, Russian and Simplified Chinese.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| Ctrl+F | Focus search |
| F5 or Ctrl+R | Refresh the current view |
| Ctrl+Z | Undo the last supported change |
| Ctrl+T | Cycle themes |
| Ctrl+1 through Ctrl+9, then Ctrl+0 | Open the first ten sections |
| Ctrl+Minus | Open Drivers |
| Ctrl+H | Open History |
| Ctrl+Comma | Open Settings |
| Escape | Dismiss a dialog or clear search |

## Build

Use a stable Rust toolchain for Windows x64 with the corresponding Windows SDK or MinGW resource compiler.

```powershell
cargo build --release
```

The executable is written to `target\release\overload-optimizer.exe`. It requests administrator privileges when launched. Use a disposable Windows environment for tests that apply changes or install packages.
