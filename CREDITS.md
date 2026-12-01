# Credits

KIniffel — Würfelspiel mit Bonusstatus.

## Assets

All in-game visuals are **procedural**: shapes, colours and pips are drawn at
runtime with macroquad. No external artwork, logos, photos, textures or sound
files are used.

## Window / application icon

- `assets/icons/kniffel.svg` — Kniffel die icon (a pre-generated Kniffel icon;
  used as the window title-bar / taskbar icon). Source kept unmodified.
- `assets/icons/kniffel-16.rgba`, `kniffel-32.rgba`, `kniffel-64.rgba` —
  locally produced 8-bit RGBA rasterizations of `kniffel.svg` at 16×16, 32×32
  and 64×64 px (via `rsvg-convert` + ImageMagick), embedded as the window icon.
  These are derivatives of the same icon, not new artwork.

No assets were generated with fal.ai in this build (asset budget $0.00 spent);
the icon above was generated earlier and is listed for completeness.

## Computer-player AI optimiser

- `kniffel-ai` (`src/bin/kniffel_ai.rs`) — separate program to optimise the computer player; reuses `src/ai.rs` + `src/rules.rs`. No external assets.

## Rules

Classic German **Kniffel** (Yahtzee-style) scoring rules, implemented from the
standard ruleset. The game's own displayed texts are original.

## macOS packaging

- `package-macos.sh` — original packaging script (builds `.app`, generates `AppIcon.icns`
  from `assets/icons/kniffel.svg` via `sips` + `iconutil`, ad-hoc signs, creates `dist/KIniffel.dmg`
  via `hdiutil`). No third-party artwork added; the app icon reuses the project's own
  `kniffel.svg`. No fal.ai assets used; budget spend $0.00.
- `.github/workflows/release.yml` — CI workflow to build the `.dmg` and attach it to a GitHub
  Release on `v*` tags (`softprops/action-gh-release`); not run in this environment.
- `dist/KIniffel.dmg`, `dist/KIniffel.app` — locally built outputs (not source assets).

## Windows packaging

- `package-windows.sh` — builds `dist/kiniffel-windows-x86_64.zip` (portable EXE,
  `kiniffel.ico`, `LIESMICH.txt`) and `dist/KIniffel-Setup.exe` via Inno Setup.
  The `.ico` is generated from the project's own RGBA icon files by
  `windows/make-icon.ps1`; no external artwork is added.
- `windows/kiniffel.iss` — Inno Setup definition; the installer is per-user
  (`PrivilegesRequired=lowest`) and creates Start-menu/optional desktop shortcuts.
- `.github/workflows/release.yml` — Windows CI job on `windows-latest` builds
  both Windows assets and attaches them to the GitHub Release on `v*` tags.
- `dist/KIniffel-Setup.exe`, `dist/kiniffel-windows-x86_64.zip` — locally built
  outputs (not source assets).

The application/window name "KIniffel" (capital K and I) is the product name
requested by the person; the classic German game itself remains "Kniffel".
No external brand logo or trademark artwork is copied.

## Language

The game is fully localized in German and English; both flag icons on the
language switch are drawn procedurally at runtime (shapes and colours only —
no flag images, no copyrighted artwork).
