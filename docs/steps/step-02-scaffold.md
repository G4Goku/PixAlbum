# Step 2 — Dev environment & app skeleton

Goal: an empty but real app that builds, tests and packages on Windows (macOS in CI).
Done when: `pnpm tauri dev` opens the branded shell (splash → main window), `pnpm check` and `cargo test` pass locally, CI is green, and `pnpm tauri build` makes an NSIS installer. Size: M.

## Decisions
- **Identifiers:** product name `PixAlbum`, bundle id `com.pixalbum.desktop`, Rust crates `album-*`, npm scope `@pixalbum/*`.
- **Versions:** latest stable when scaffolded, pinned in `Cargo.lock` / `pnpm-lock.yaml`; Rust channel pinned in `rust-toolchain.toml`.
- **Layout:** follows `architecture/system-design.md` §2. Only the folders this step needs are created; the others appear in their own steps.
- **Rust ⇄ TS:** tauri-specta exports `packages/bindings/src/bindings.ts` on debug builds. The UI imports commands only from `@pixalbum/bindings`. With rc.30 + Tauri 2.13, commands need only `#[tauri::command]` (no `#[specta::specta]`). A command returning `Err` rejects its promise with `IpcError`, so callers use try/catch (`errorMessage()` in `lib/app.ts`).
- **Errors and logs:** one `album_core::Error` (thiserror) that serialises to `{ code, message }`; `tracing` to stdout plus a rolling file in the app log folder.
- **Splash:** `apps/desktop/public/splash.html` is copied from `brand/splash/splash.html`. A frameless 920×430 `splash` window shows first; the hidden `main` window is shown and the splash closed once the UI reports ready.
- **Icons:** `tauri icon brand/icon/app-icon-1024.png`, then `icons/icon.ico` is replaced with `brand/icon/app.ico` (flat icon at ≤ 48 px).
- **Theme:** Tailwind v4 CSS variables from the brand palette. Photo-neutral greys for surfaces, gold only for accents and focus. UI font: Poppins (bundled woff2, OFL).
- **Disk:** D: has about 20 GB free. Cargo `target/` stays in the repo for now; move it with `CARGO_TARGET_DIR` if space gets tight (Skia arrives in Step 5).

## Increments (each ends green)
1. **Toolchain:** VS 2022 Build Tools (VC tools + Windows 11 SDK), rustup stable MSVC, pnpm via corepack. Check: `rustc -V`, `cargo -V`, `pnpm -v`, `link.exe` found.
2. **Repo base:** `git init`, `.gitignore`, `.editorconfig`, `.gitattributes`, root `package.json` + `pnpm-workspace.yaml`, Cargo workspace `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `biome.json`.
3. **Desktop app:** `apps/desktop` (Tauri 2 + React 19 + TS strict + Vite) builds and opens a window.
4. **Core crate + typed commands:** `crates/album-core` (error type, `AppInfo`, logging init), command `app_info` through tauri-specta → `packages/bindings`. One Rust test, one Vitest test.
5. **UI shell:** Tailwind v4 + theme tokens; sidebar (Library · Cull · Design · Export) with empty-state pages; status bar showing the version from `app_info`; command palette (cmdk, Ctrl+K); settings dialog (theme accent, log folder link). Zustand for UI state.
6. **Brand in the app:** splash window flow, app icons, window title and min size.
7. **Quality gates:** `pnpm check` (Biome + `tsc --noEmit` + Vitest); `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`; GitHub Actions `ci.yml` on windows-latest + macos-latest; `release.yml` (tauri-action, manual trigger) drafted.
8. **Claude Code setup:** fill "Commands" and "Repo map" in `CLAUDE.md`; `.claude/settings.json` (allow the scoped build/test commands, deny reads of `target/`, `node_modules/`, `dist/`, `models/`); library table in `architecture/licenses.md`.
9. **Package:** `pnpm tauri build` produces the NSIS installer; smoke-test install and launch.

## Tasks
- [x] 1 Toolchain installed and verified
- [x] 2 Repo base files
- [x] 3 Tauri + React app opens
- [x] 4 `album-core`, `app_info` command, generated bindings, first tests
- [x] 5 App shell UI (sidebar, pages, palette, settings, status bar)
- [x] 6 Splash window + icons
- [x] 7 Lint/test scripts + CI workflows (green locally; CI runs once a GitHub repo exists)
- [x] 8 CLAUDE.md commands/repo map, `.claude/settings.json`, licence table
- [x] 9 Installer builds and launches (NSIS 2.2 MB + MSI 3.0 MB; release exe launched directly, not installed)

## Deviations from the plan
- **pnpm:** installed with `npm i -g pnpm@12.30.1`, not corepack. CI does the same, because `pnpm/action-setup` covers pnpm ≤ 10 only.
- **TypeScript 6.0**, not 7: the official create-tauri-app template still targets 6. Revisit later.
- **Main window** 1280×800 (min 960×600) instead of 1440×900 (min 1100×700), so it fits 1366×768 laptops.
- **CSP** is `null` until Step 3 adds the `pxa://` protocol; set a strict CSP then.
- **`.claude/settings.json`:** written after the owner approved it (auto mode blocks Claude from changing its own permissions unasked).
- **Splash focus:** a launch from a background process opened the splash behind the active app; `splash::start` now calls `set_focus` (verified with screenshots).
- **Bundles:** `targets: "all"` gives NSIS + MSI on Windows. The MSI build downloads WiX 3.14 and NSIS on first run.

## Out of scope (later steps)
Photo import, SQLite, the `pxa://` protocol and the MCP server (Step 3); album model (Step 4); CanvasKit/Skia (Steps 5–6); code signing and the updater (Step 12).
