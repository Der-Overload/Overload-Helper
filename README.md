# Overload Optimizer

Lightweight native Windows 10 and Windows 11 optimizer written in Rust with a rounded Liquid Glass interface.

## Highlights

- Native single-binary Rust app (`eframe`/`egui` Glow + Win32 DWM), zero WebView2 dependency
- Supports all Windows 10 (1809-22H2) and Windows 11 (21H2-25H2+) builds
- Adaptive Dark and Light Liquid Glass UI (Win11 Mica/Acrylic DWM backdrop with automatic solid fallback when Windows Transparency is disabled)
- Automatic JSON backup of registry values, services, SDDL ACLs, power plans and scheduled tasks before any change, with per-item and full restore
- Real-time system detection on launch
- 6 languages: Portuguese (BR), English, Spanish, German, Russian, Simplified Chinese
- Auto-saved preferences, JSON profile export/import and keyboard shortcuts (`Ctrl+F`, `Ctrl+R`, `F5`, `Ctrl+Z`, `Ctrl+T`, `Ctrl+1..8`)

## Modules

- **One-Click Profiles**: Safe Essentials, Low-End PC, Gaming
- **AI & Copilot**: Remove Microsoft Copilot (Appx + official policy), disable Windows Recall, Click to Do, and Edge Copilot sidebar
- **Windows Update**: Safe Pause (policies + UX pause timestamps for Home/Pro) and Complete Block (`wuauserv`, `UsoSvc`, `WaaSMedicSvc` with SDDL backup + scheduled tasks)
- **Privacy**: Telemetry (`DiagTrack`, `dmwappushservice`, `AllowTelemetry`), Advertising ID, Activity History, Feedback prompts, telemetry tasks
- **Debloat & UI**: Full root removal of Microsoft OneDrive (preserving local user files), Widgets/News & Interests (Win10 & Win11), Start Menu Bing search, Win11 classic context menu, ads/suggestions, Edge background boost, curated Appx bloatware cleaner
- **Performance**: Ultimate Performance power plan, Game Mode, Hibernation, Fast Startup, background Store apps, SysMain
- **Cleanup**: User & System Temp, Windows Update cache, Recycle Bin, safe WinSxS DISM cleanup, System Restore Point
- **Network & DNS**: Cloudflare, Google, Quad9 and DHCP quick switch (IPv4 + IPv6), P2P Delivery Optimization off, Flush DNS, Winsock/TCP-IP reset

## Build

```powershell
cargo build --release
```
