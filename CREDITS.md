# Credits

Kniffel — Würfelspiel mit Bonusstatus.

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
  from `assets/icons/kniffel.svg` via `sips` + `iconutil`, ad-hoc signs, creates `dist/Kniffel.dmg`
  via `hdiutil`). No third-party artwork added; the app icon reuses the project's own
  `kniffel.svg`. No fal.ai assets used; budget spend $0.00.
- `.github/workflows/release.yml` — CI workflow to build the `.dmg` and attach it to a GitHub
  Release on `v*` tags (`softprops/action-gh-release`); not run in this environment.
- `dist/Kniffel.dmg`, `dist/Kniffel.app` — locally built outputs (not source assets).

The application/window name "Kniffel" names the game being built at the person's request;
no external brand logo or trademark artwork is copied.

## Language

The game is fully localized in German and English; both flag icons on the
language switch are drawn procedurally at runtime (shapes and colours only —
no flag images, no copyrighted artwork).
