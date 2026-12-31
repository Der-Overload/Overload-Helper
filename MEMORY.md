# Project Memory — Overload Optimizer

## User Preferences & Hard Rules
- Never run `cargo build`, `cargo check`, `cargo test` or any build command unless explicitly asked.
- Never write code comments (`//`, `/* */`, `#` in TOML) in any source or config file.
- Never use emojis anywhere (UI, code, docs, replies).
- Never include AI/model attributions in git commits or PRs; commits must be short, direct, English, on `main`, staging only files edited by this agent.
- Subagents always run on Opus 5.5 (`claude-opus-5-5`), effort xhigh for review and high for implementation. The user rejected Opus 4.8 and 4.7: never pick an older Opus rung, not even as a [cyber] fallback, without asking first.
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
12. The Ultimate Performance template `e9a42b02-d5df-448d-aa00-03f14749eb61` cannot be activated directly ("configuração sem suporte"). Run `powercfg -duplicatescheme` first, activate the copy, and detect it by the registry FriendlyName containing `,-19,`.
13. Console tools (powercfg, cmd, PowerShell errors) write in the OEM code page (CP850 on PT-BR), so `from_utf8_lossy` shows "??". Decode with `MultiByteToWideChar(CP_OEMCP)` when bytes are not UTF-8, and set `[Console]::OutputEncoding` to UTF-8 in scripts that print names.
14. Persist the original state before the first system write. Retain the backup if a change or its restoration may be partial. Report the detected state separately from backup availability.
15. Scripted edits through a Git Bash heredoc collapsed `\\` to `\` inside Rust string literals twice (`\u{...}` and registry paths). Make Rust edits with the Edit tool, or grep the result for single backslashes after any scripted edit.
16. Store app logos in AppxManifest are unqualified. Real files are `name.targetsize-N_altform-unplated.png` or `name.scale-N.png`, with qualifiers in any order. Microsoft codec extensions ship only white glyphs, even the unplated ones, so draw them on the manifest BackgroundColor plate or they vanish in the light theme.
17. MSI apps without DisplayIcon keep their icon in `Installer\Products\{packed GUID}\ProductIcon` (REG_EXPAND_SZ, often `%APPDATA%`). The screenshot harness overrides APPDATA, so per-user MSI icons fall back there. That is not an app bug.
18. eframe 0.31: `IconData::default()` makes eframe set no icon. Set `WM_SETICON` from exe icon resource 1 at `GetSystemMetricsForDpi` sizes so the title bar and taskbar icon stay crisp.
19. The test binary also embeds requireAdministrator. Run `cargo test` and the screenshot harness with `__COMPAT_LAYER=RunAsInvoker`.
20. Repeated mistake: the screenshot harness sent hotkeys without `AttachThreadInput`, so keys went to another window and shots showed the wrong page. To shoot a page, write `active_category` into the isolated settings.json instead of sending hotkeys.
21. PCI vendor/device IDs can appear in `CompatibleIds` when a subsystem ID exists. Match those model-specific IDs, including for Broadcom BCM4360, while excluding class-only IDs. Treat the active match as model-specific too, so older packages are not offered as upgrades.
22. The Microsoft Update Catalog can list several architectures for one driver and its table date may be one day earlier than the INF date. Check all listed architectures and compare the actual driver date from the detail page.
23. `pnputil /add-driver /install` can update every matching device. Stage the package, then check and install the Windows-ranked driver on the selected device. Roll back through `DiRollbackDriver` without deleting driver packages shared by other devices.
24. Check .NET Desktop Runtime updates per channel and architecture. Merging x86 and x64 versions can hide an outdated runtime.
25. An empty instance ID passed to SetupAPI can yield a fallback device icon. Reject empty IDs before requesting an icon.
26. Check both device rows and Game components when updating icon coverage in the Drivers tab. Each section has its own row renderer.
27. Keep the existing 3650-day Windows Update pause. A full-block rollback must preserve an independently configured pause, including when both backups are from older versions.
28. Preview profile deltas before applying them. A false value without a local backup must never reset registry policies or launch a reinstall.
29. Verify Appx removals by rechecking installed and provisioned packages in the requested scope. Keep results partial when the requested scope cannot be verified.
30. Keep machine-wide startup backups in a protected system directory. Preserve the registry value type and shortcut file streams, and refuse to overwrite a live startup entry during restoration.
31. Never map an edition limit to `TweakStatus::Partial`. Partial makes `applied()` false, so the toggle shows off after a successful apply, the toast warns and profiles reapply forever. Keep the status On and show a muted info tag instead.
32. `rg` is not on the PowerShell PATH here. Use the Grep tool or `grep` in Bash. Each PowerShell call is a new session, so `Add-Type` helpers must be dot-sourced from a script file in every call.
33. Some game components ship only low resolution icons: VC++ redist 32px 8 bit, OpenAL 32px 4 bit, dxdiag 48px. Embed the official icons as PNG in `assets/component-*.png` so missing components still show the right icon.
34. Windows skips a new restore point when one exists within `SystemRestorePointCreationFrequency` minutes (default 1440), and `Checkpoint-Computer` only warns. Set the value to 0 just for the call, restore or delete it afterwards, and use WMI `CreateRestorePoint` so the return code is visible.
35. `aka.ms/vc14` can lag behind the newest VC++ redist listed in winget-pkgs, so an install from it still looks outdated. Install from the winget installer manifest `InstallerUrl` per arch and detect the version from `vcruntime140.dll` and `msvcp140.dll` file versions. The `WOW6432Node` x86 Runtimes key can stay stale.
36. ACPI hardware IDs come as `ACPI\VEN_INT&DEV_33A0`. The Catalog only finds the short form `ACPI\INT33A0`, and generic vendors such as PNP must be checked on that short form.
37. Windows 10 `tar.exe` has no liblzma and cannot unpack the NVIDIA 7z installer. Check `tar --version` for liblzma before offering the NVIDIA direct source.
38. Every failure shown to the user must carry a typed reason rendered in all 6 languages. Never surface `format!("{:?}", id)`, raw tool output or an empty reason as the error text.
39. `src/i18n.rs` and `src/ui/views.rs` are CRLF in the working tree. Git Bash `awk`/`sed` drop the CR and rewrite every line. Use `awk -v BINMODE=3`, build replacement text by string concatenation instead of `sub()` with `&`, and compare CR and line counts before copying a generated file over the original.
40. Every option row passes `info` in `RowSpec`. A new option needs its "what it is / what it does / downsides" text in all 6 languages through `tweak_info`, `action_info`, `component_info` or a dedicated `*_info` function.
41. Segoe MDL2/Fluent icon codepoints: E72E is Lock, E713 is Setting, EA18 is Shield, E83D is DefenderApp. Verify glyphs against the Microsoft MDL2 table before use; a web-search summary once mislabeled E72E as "Setting".
42. Git Bash mangles `reg query` flags (`/v` and `/s` get MSYS path-converted into "invalid syntax"). Query the registry through PowerShell `Get-ItemProperty` with single-quoted arguments instead.
43. Tamper Protection state lives in DWORD `TamperProtection` under `HKLM\SOFTWARE\Microsoft\Windows Defender\Features`: on = {1,5}, off = {0,4}, missing = treat as off (verified value 4 on build 26300). With TP on, Defender silently ignores policy writes and protected-service reconfig fails (Event 5013), so the Defender tab shows a warning strip whenever it is on.
44. Line-ending checks in Git Bash lie two ways: `grep -c $'\r'` inside a loop matched every line of LF files, and `sed -n 'Np' file | od -c` hid the CR of CRLF files. Trust `tr -cd '\r' < file | wc -c` versus `wc -l`, or `git ls-files --eol`. Working tree: src/i18n.rs, src/tweaks/mod.rs, src/ui/views.rs are CRLF; src/app.rs, src/system/info.rs, src/ui/widgets.rs, src/tweaks/defender.rs, build.rs are LF. The Edit tool preserves each file's endings.
45. `onedrive_warning_body` PT-BR/ES/RU/ZH was `?`-corrupted and has been rewritten. After any i18n edit, grep for stray `?` inside non-EN strings.
46. Unsigned-exe false positives have no full in-app fix for first-download flagging: PE version info is only anecdotal, Artifact Signing is closed to individuals since Apr 2025, and cert keys need hardware tokens. The app silently adds its own exe to Defender exclusions on every background rescan (skipped when WinDefend Start=4); the supported external path is a WDSI Microsoft review submission, per hash.
47. A Bash call that starts with `cat > file` and no heredoc waits on stdin until the 120 s timeout. Never chain a bare `cat >` before another command; write files with the Write tool.
48. A child started through `run_powershell_timeout` or any captured `run_process` inherits the pipes and the job object. A process that must outlive the script, such as Explorer or OneDriveSetup children, must be started with capture off or from Rust after the script exits, or the timeout kills it.
49. The app is single instance (mutex `Local\OverloadOptimizer`). A second launch brings the running window to front and exits, so the screenshot harness must close the user's instance first or it shoots the wrong window.
50. Hotkeys: Ctrl+1..9 and Ctrl+0 follow `Category::all()`, Ctrl+- opens Drivers with exact modifiers, and egui `zoom_with_keyboard` is off so number keys never zoom.
51. Catalog driver extensions: decide by the class segment of the title ("Vendor - Extension - Version") or WU `DriverClass`, and at install by the INF Class/ClassGuid. Never by `driverModel`, which is the device name (Intel SGX and PROSet were hidden by that mistake). The Catalog detail page shows OtherHardware even for extensions.
52. Never let a first-change backup be skipped or a revert be routed through apply_tweak(false) for tweaks whose default state is "on" (Game Mode): toggle writes the explicit value, revert restores the exact original via restore_entry.
53. Destructive one-click actions (Revert all, Empty Recycle Bin, Reset network) and Overview chips must go through the confirmation modal and must never revert or reinstall. Chips are apply-only.
54. Repeated mistake: delegated children were briefed on claude-opus-4-8 because of an old MEMORY rule. The user wants Opus 5.5 for every child.

## Design Mistakes (user rejected v1 UI as "horrível e bugado")
1. Never use real OS transparency (`with_transparent(true)` + `DwmExtendFrameIntoClientArea(-1)` + Mica/Acrylic) with eframe/glow: the window rendered see-through and unblurred. Glass must be painted by the app on an opaque window.
2. Never paint decorative background blobs/circles ("bolas no fundo"). User wants extremely minimalist liquid glass: flat calm background, translucent panels, thin specular rim, nothing decorative.
3. Never duplicate navigation (icon rail + text list with the same categories). One sidebar only; settings (theme, language, export/import, backups, shortcuts) live in a Settings page, never crammed in a footer.
4. Never use a generic blue/purple palette. Product palette is monochrome graphite/white with the logo red `#FF233C` only on what matters (toggle on, active item indicator, primary button).
5. `egui::Visuals::window_fill` must be opaque, otherwise tooltips, combo popups and menus render transparent.
6. `RichText::strong()` only changes color; real weight needs a separate Semibold font family (`seguisb.ttf`), and every named `FontFamily` must always be bound (fallback to regular) or egui panics.
7. `Color32::from_rgba_unmultiplied` / `from_white_alpha` premultiply in linear space, so low-alpha white overlays come out far too bright (alpha 7 looks like ~46) and the glass turns gray. Translucent white overlays must use `Color32::from_rgba_premultiplied(a, a, a, a)`.
8. Window-to-front for screenshots: `SetForegroundWindow` alone is refused; use `AttachThreadInput` with the foreground thread first, and abort the capture if the app is not foreground.
9. Loading the CJK font (`msyh.ttc`) costs ~38 MB of private RAM (measured 87 -> 125 MB). Never load it on page open; only when the language is Chinese or the language menu is hovered/focused.

## Copy Mistakes (user said the text "looked AI-written")
1. Never use em/en dashes, parenthetical asides, semicolons, Title Case, "100%" hype or trailing ellipsis in UI text. Sentence case only (German nouns capitalized normally).
2. Option names in plain words; technical terms (SysMain, Winsock, WinSxS, DISM, telemetria) go in the one-line description so search still finds them.
3. One short line per description. Single sentence has no final period; two sentences end with a period.
4. Address: PT-BR você, ES tú, DE Sie, RU вы. Use official Windows terms per language (ID de publicidade, Modo de Jogo, Lixeira, Otimização de Entrega). PT-BR says "atualizações", never "updates".
5. Toasts must not contradict titles: "Aplicado: Desativar X", never "Ativado: Desativar X".
6. Never promise "tudo pode ser desfeito": Copilot removal revert does not reinstall the app.
7. After any copy change, screenshot RU and DE: sidebar labels clip at ~134px when a count badge shows.

55. Defender full removal on Windows 11 26300 cannot delete or modify Defender service keys, Start values, or Platform/Program Files binaries while WdFilter and WinDefend are running, even elevated with TokenPrivileges and TamperProtection=4 (WdFilter kernel callback and PPL self-protection deny access). Rename driver sys files directly with SeRestorePrivilege, and schedule remaining binaries by appending pairs directly to `PendingFileRenameOperations` as `*1\??\src` plus `*1!\??\dst` (MoveFileExW delayed rename returns access denied on protected files). Session Manager renames them before Defender loads on boot. Log raw failure details to `%APPDATA%\OverloadOptimizer\logs\defender.log`; never join raw errors into a toast.

## Scan and release checks

- Keep the Windows compatibility and DPI manifest in test builds. A missing compatibility declaration can make Windows report version 6.2. Verify that a GNU release contains only one application manifest.
- Give the QA package its own Cargo package name and target directory when it has a different build script. Check the embedded manifest before distributing the binary.
- Keep test profiles, backups and history in isolated folders. Finish the live test process before relinking the same test binary on Windows.
- Measure first visible results and final status separately. A fast partial response is still incomplete. Compare identical scan coverage and record unavailable sources.
- Do not replace a pending confirmation with a worker result. Test cancellation, out-of-order replies, partial reads and exit with writes in progress.
- An unreadable registry value is different from an absent value. Preserve the original data on read failure. Masked defaults and unconfirmed operations must not appear as verified results.
- Check idle repaint requests as well as frame times. An animated spinner can redraw the entire window while the catalog is idle.
