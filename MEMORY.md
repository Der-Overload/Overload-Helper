# Project Memory — Overload Optimizer

## User Preferences & Hard Rules
- Never run `cargo build`, `cargo check`, `cargo test` or any build command unless explicitly asked.
- Never write code comments (`//`, `/* */`, `#` in TOML) in any source or config file.
- Never use emojis anywhere (UI, code, docs, replies).
- Never include AI/model attributions in git commits or PRs; commits must be short, direct, English, on `main`, staging only files edited by this agent.
- For subagents, use Gemini Neon / Hydrogen models (do not invoke Opus 5.5).
- Natural everyday wording in all 6 languages (PT-BR, EN, ES, DE, RU, ZH-CN).

## Technical Pitfalls Caught & Prevented
1. `windows-sys 0.59` `DwmSetWindowAttribute` expects `u32` for `dwattribute`, while `DWMWA_*` constants are `i32` (`DWMWINDOWATTRIBUTE`) — always cast `as u32`.
2. `egui 0.31` `Color32::gamma_multiply(factor)` panics on `debug_assert!(factor <= 1.0)` — never use `> 1.0`; define explicit hover colors in `GlassPalette`.
3. `egui::Area::interactable(false)` disables all child `ui.interact` calls — implement frameless window resize borders directly via `ctx.input` (`hover_pos` + `primary_pressed` + `ViewportCommand::BeginResize`).
4. `sc.exe config` requires `"start="` and the mode (`"disabled"`/`"auto"`/`"demand"`) as two separate arguments, not a single `"start= disabled"` string.
5. Taking ownership and restoring SDDL on protected services (`WaaSMedicSvc`) requires enabling `SeTakeOwnershipPrivilege` and `SeRestorePrivilege` on the process token and using the language-invariant SID `S-1-5-32-544` instead of `'BUILTIN\Administrators'`.
6. Never parse `powercfg /list` or `schtasks` localized text (fails on OEM codepages in PT-BR/RU/ZH); read power schemes directly from Registry and query scheduled tasks via PowerShell `(Get-ScheduledTask ...).State`.
7. Never use `PathBuf::from("C:").join("\\Sub")` on Windows (leading backslash overrides drive path); use `format!("{}\\Sub", sys_drive)`.
8. On Windows 10, disabling News & Interests requires `HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds\EnableFeeds = 0` in addition to Win11's `Dsh\AllowNewsAndInterests = 0`.
9. Undo (`Ctrl+Z`) must dispatch a dedicated `UndoTweak` command that does not push back onto `undo_stack`, preventing infinite ping-pong.
10. Load CJK font (`msyh.ttc`) lazily only when `Language::Zh` is active to keep idle RAM minimal on low-end PCs, and prioritize `segoeui.ttf` (Regular) over `seguisb.ttf` (Semibold).
11. The remote GitHub repo `Der-Overload/Overload-Helper` uses `object-format=sha256`; always initialize/keep the local repo in SHA-256 format.
