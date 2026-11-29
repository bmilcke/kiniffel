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
