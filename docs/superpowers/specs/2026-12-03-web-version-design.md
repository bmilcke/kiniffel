# KIniffel Web — Browser Version for iPhone

## Intent

KIniffel should be playable on an iPhone 12 mini without an Apple Developer
account and without installing a native app. A static browser version hosted on
GitHub Pages gives the person a URL they can open in Safari and add to the home
screen.

The desktop app stays the reference implementation for rules, scoring, AI
strength and wording. The web version is a faithful port with a touch-first
layout, not a reduced demo.

## Why

- No Apple Developer account is available, so App Store / TestFlight distribution
  is not an option.
- The existing game is a desktop Rust/macroquad application; its binaries do not
  run in iOS Safari.
- GitHub already hosts the project, so GitHub Pages is the shortest path from a
  repository push to a playable URL on the phone.

## Goals

- Play a complete 13-round Kniffel game in Safari on an iPhone 12 mini
  (375 × 812 CSS px, safe areas included).
- Support 1–4 players, each human or computer. Two players are the common case;
  the same layout must scale to four without shrinking text or touch targets.
- Port the scoring rules exactly, including upper bonus, Bonusstatus,
  Kniffel-Joker, extra-Kniffel +100 in the Kniffel row, and end-of-game totals.
- Allow a human to score at any time after the first roll, not only after the
  third, exactly as the desktop app does.
- Port the existing expected-value computer AI (same weights, same hold search,
  same category utility), not a weaker replacement.
- Keep all six languages already present in `src/i18n.rs` (`de`, `en`, `fr`,
  `nl`, `es`, `pt`). German is the default for a German browser; English is the
  fallback for everyone else.
- Persist player names, language and highscores in `localStorage`.
- Ship as a static site with no build step and no runtime dependencies.
- Deploy automatically to GitHub Pages on pushes to `main`.
- Work offline after the first visit through a small service worker.
- Keep the existing desktop game untouched: no behaviour, UI or release-binary
  changes. The only Rust change is an optional fixture-export mode on the
  existing dev-only `probe` tool.

## Non-goals

- Native iOS app, App Store distribution, TestFlight, provisioning profiles or
  code signing.
- Online multiplayer, user accounts, cloud sync or shared leaderboards.
- Porting the `kniffel-ai` optimiser, AI parameter tuning UI or `ai_optimized.json`
  loading. The web AI uses the built-in benchmark-tuned baseline.
- 3D dice, OpenGL, WebGL or a Rust-to-WASM port of the renderer.
- Sound effects, music, speech or haptics.
- Desktop keyboard shortcuts such as `Enter` auto-fill, `Space` rolling or
  arrow-key navigation. A few keyboard conveniences may be added, but they are
  not required.
- The `--screenshot`, `--self-test`, `--preview-*` CLI modes.
- Changing the desktop UI, rules or AI.
- End-to-end browser automation. Logic is tested in Node; the touch UI is
  verified manually on the target phone.

## Anti-goals

A technically working port that fails these is not done:

- A shrunken desktop scorecard with tiny cells, horizontal scrolling or
  hover-only interactions.
- Rules, scoring or AI behaviour that silently differs from the desktop app.
- A version that needs `npm install`, a bundler or a local dev server just to
  play.
- An AI turn that blocks rendering, freezes the page or feels unpredictable.
- Losing names or highscores on reload.

## Constraints

- Target device: iPhone 12 mini, Safari, portrait, 375 × 812 CSS px. The layout
  should also work from 320 px to desktop widths, but the phone is the design
  target.
- Touch only: no hover state may carry meaning. Every interactive element needs
  a visible pressed/selected state and at least a 44 × 44 px hit area.
- Safari safe areas: top notch/home indicator insets must be respected with
  `env(safe-area-inset-*)`.
- No external fonts, CDNs, analytics or network calls at runtime.
- Static hosting under a repository subpath (`https://bmilcke.github.io/kiniffel/`),
  so all asset paths must be relative.
- All UI strings live in one translation table; no hard-coded visible text in
  the rendering code.

## Approaches Considered

### Mobile layout

- **A — Focus card (chosen).** Show the active player's scorecard as one wide
  column; keep all players visible in a compact header strip with totals. Tap a
  non-active player to peek at their card. This was chosen by the person.
- **B — Two columns side by side for two players, switch to A for 3–4.**
  Rejected: the 375 px width leaves ~100 px per column, producing small text and
  small touch targets.
- **C — Full scorecard with all players and horizontal scrolling.** Rejected:
  constant swiping, sticky labels and small cells make scoring error-prone.

### Implementation vehicle

- **A — Vanilla HTML/CSS/JavaScript static site (chosen).** No build step, no
  dependencies, loads directly from GitHub Pages. The game logic is small enough
  for plain JS, and UMD-style modules can be tested in Node.
- **B — Rust-to-WASM with macroquad.** Rejected: reuses rendering code, but the
  desktop UI and keyboard model are wrong for touch, and the toolchain and
  canvas scaling add risk for little benefit.
- **C — React/Vite or another framework.** Rejected: introduces a build pipeline
  and dependency surface for a single-screen game.

### AI

- **A — Port the existing expected-value search (chosen).** Same `AiParams`
  baseline, same hand tables, same 32 hold masks and category utility. Keeps the
  measured AI strength.
- **B — Rewrite a simple heuristic AI.** Rejected: cheaper, but would quietly
  make the computer opponent weaker and diverge from the desktop reference.

### Delivery

- **A — Static multi-file site + GitHub Pages + home-screen install (chosen).**
  `web/` contains HTML, CSS, JS and assets. A workflow deploys it. A service
  worker caches the app shell for offline play.
- **B — One monolithic `index.html`.** Rejected: simplest to copy, but untestable
  as separate modules and hard to maintain.
- **C — Native wrapper / PWA store distribution.** Rejected: still needs an
  Apple account for distribution and is unnecessary for browser play.

## Design

### Deliverable and hosting

- New `web/` directory at the repository root contains the whole browser game.
- `.github/workflows/pages.yml` deploys `web/` to GitHub Pages on every push to
  `main` and on manual dispatch. The repository's Pages source must be set to
  "GitHub Actions" once in the GitHub settings; the site URL is
  `https://bmilcke.github.io/kiniffel/`.
- Local play uses any static file server, e.g.
  `python3 -m http.server -d web 8080`.
- `web/README.md` explains local play, deployment and the iPhone home-screen
  steps.

### File structure

```
web/
  index.html                  app shell + screen containers + meta tags
  styles.css                  mobile-first layout, safe areas, motion rules
  manifest.webmanifest        home-screen name, colors, icons
  sw.js                       versioned app-shell cache
  icon-180.png                Apple touch icon
  icon-512.png                manifest icon
  js/i18n.js                  all six languages + placeholder formatting
  js/rules.js                 categories, scoring, scorecard, best-category logic
  js/ai.js                    AiParams baseline, category utility, hold search
  js/storage.js               settings + highscores in localStorage
  js/confetti.js              canvas confetti with the human-winner rule
  js/app.js                   state machine, rendering, events, AI timing
  tests/rules.test.js         Node test runner
  tests/ai.test.js
  tests/i18n.test.js
  tests/storage.test.js
  tests/fixtures/ai.json      generated from the Rust engine for parity checks
```

- `i18n.js`, `rules.js`, `ai.js` and `storage.js` are pure/UMD-style: they attach
  a namespace to `window` in the browser and export the same namespace through
  `module.exports` in Node. No DOM access in these files.
- Script order in `index.html`: `i18n`, `rules`, `ai`, `storage`, `confetti`,
  `app`. Classic scripts, not ES modules, so the page also works from `file://`.

### Screen structure (Variant A)

```
┌─────────────────────────────┐
│ KIniffel        [Anna 128] [Max 96] [☰] │  compact player strip
├─────────────────────────────┤
│  Runde 4 / 13      Wurf 2 / 3│  small status line
│                             │
│     ⚄   ⚂   ⚄   ⚀   ⚅      │  five large 2D dice
│                             │  tap a die to hold/release
│  [   Würfeln (noch 2)   ]   │  primary thumb button
├─────────────────────────────┤
│ Einser (1)              3   │
│ Zweier (2)              6   │  active player's scorecard
│ ...                         │  (one wide column)
│ Chance                 19   │
│ ─────────────────────────── │
│ Oben 26 · Bonus −1 · 128    │  summary, sticky at the bottom
└─────────────────────────────┘
```

- **Header strip:** app name, round/roll status, player chips with name and
  grand total. The active chip is gold/accented and marked "Am Zug". With four
  players the strip scrolls horizontally; names truncate but totals stay
  visible. Tapping a non-active chip opens a read-only card overlay for that
  player.
- **Dice area:** five simple 2D dice drawn with CSS pips or inline SVG. No 3D,
  no OpenGL. Held dice are lifted/outlined and labelled "Gehalten". Tapping a
  die after roll 1 or 2 toggles hold; tapping before the first roll does
  nothing. A short tumble/shake animation on roll is decorative only; it must
  not delay input for more than ~350 ms, and is disabled under
  `prefers-reduced-motion`.
- **Primary action:** one full-width, 56 px tall button. Before the first roll:
  "Würfeln". After rolls with rerolls left: "Neu würfeln (noch N)". When no
  rerolls remain: "Kategorie wählen" (disabled; the person now scores). If all
  five dice are held and rerolls remain, it is disabled and reads "Alle Würfel
  gehalten". Disabled while dice animate or during an AI turn.
- **Early scoring:** scoring is legal after roll 1, 2 or 3, as on the desktop.
  The primary button never forces a reroll; selecting and confirming a row is
  always available once at least one roll has happened. With all dice held, the
  person can score immediately or release a die to reroll later.
- **Scorecard:** only the active player's card is rendered in the main view.
  All 13 categories plus upper/lower/bonus summaries are visible in a vertically
  scrollable card. Row height stays at least 34 px; rows have a 44 px effective
  hit area. Filled rows are muted and not tappable.
- **Enterable highlighting:** after a roll, open rows where the current dice
  would score > 0 get the same greenish underlay as the desktop. The best
  row(s), computed by the ported `best_categories` rules, get the stronger green
  tone plus bold text and a small arrow, so the meaning is not color-only.
- **Scoring interaction:** tapping an open row selects it and shows a preview
  with the points and the Bonusstatus delta (for upper rows) or the category
  value. A confirmation bar appears above the summary: "Eintragen: 24" and
  "Abbrechen". Only the confirm action commits; tapping a different row moves
  the selection. Zero-score rows can be selected and confirmed ("streichen").
  There is no hover dependency and no double-tap commit.
- **Summary:** sticky bottom line with upper total / 63, current Bonusstatus and
  grand total. The bonus status uses the same formula and colour semantics as
  the desktop.
- **Computer turn:** the dice area plays the AI's rolls with short delays
  (roughly 0.45–0.65 s per step), the status shows "Max denkt…" / "Max würfelt…",
  and the scorecard shows the computer's card read-only. Human input is
  disabled. The AI computation runs after a paint (e.g. `setTimeout(0)`), so the
  page never appears frozen.
- **AI pause:** any blocking overlay (menu, rules, language, highscores, player
  peek, confirmation dialog) pauses the AI timer. The AI resumes when the
  overlay closes. No score may be committed behind an overlay. Timers are
  tick-driven and only advance while the playing screen is active and no
  blocking overlay is open.
- **Setup screen:** 1–4 slots. Each slot has an editable name and a
  Human/Computer toggle. Default: two players, first human, second computer.
  The language selector (six languages) and a Highscores button live here too.
  "Spiel starten" begins the game. Browser language determines the initial
  language; the last explicit choice wins on later visits.
- **Menu:** a small sheet from the header with Regeln, Sprache, Highscores and
  Neues Spiel. "Neues Spiel" asks for confirmation during a running game.
- **Rules overlay:** ported text from the desktop rules overlay, including the
  Bonusstatus explanation, Joker rule and lower-section requirements.
- **Game over:** ranking card with all players, totals and winner/tie text.
  Confetti only when at least one human shares the top score, matching the
  desktop rule. Buttons: "Nochmal spielen" (same players), "Neue Auswahl",
  "Spielblock ansehen", "Highscores".
- **Overlays:** selection, player peek, menu, rules, language and highscores are
  modal sheets that block the screen below and close via a visible button or
  `Escape`.

### Rules fidelity

The web implementation mirrors `src/rules.rs`:

- 5 dice, up to 3 rolls per turn, 13 categories per player, 13 rounds.
- Upper categories score `count × face`.
- Upper bonus: +35 when the upper sum is at least 63.
- Bonusstatus: `sum(scored − 3 × face)` over filled upper categories; final
  status `upper sum − 63`.
- Lower section values: Dreierpasch/Viererpasch = sum of all dice when the
  count requirement is met, Full House 25, Kleine Straße 30, Große Straße 40,
  Kniffel 50, Chance = sum.
- Kniffel-Joker: once Kniffel is scored at 50 or more, a later Kniffel scores
  Full House 25 / Kleine Straße 30 / Große Straße 40 on an open cell.
- Extra Kniffel: every further Kniffel adds +100 to the Kniffel row itself
  (50 → 150 → 250 …); there is no separate bonus row.
- Grand total = upper sum + upper bonus + all 13 cells (including accumulated
  extra-Kniffel points).
- Turn order and game-over detection follow `GameState::commit_score`: next
  player, round increments after the last player, game over when all cards are
  complete.
- Best-category marking follows `rules::best_categories`, including the
  three/four-identical upper preference, Full House/Kniffel exceptions, Chance
  restriction and Viererpasch-before-Dreierpasch tie rule.

### AI fidelity

The web AI mirrors `src/ai.rs` with the built-in `AiParams::baseline()` values:

- `score_category`, `category_utility`, `choose_best_category`,
  `best_open_utility`, `choose_hold_or_score`.
- Exact expected-value hold search (`ev_hold_search = true`): all 32 hold masks,
  the 252 sorted five-dice hands, and the precomputed reroll outcome
  distributions.
- Sorted dice are mapped back to the original physical dice positions by face
  value, as in `mask_to_original_flags`, so duplicates do not hold the wrong
  die.
- Category ties resolve in canonical category order; hold ties prefer more held
  dice, matching the Rust implementation.
- The AI is deterministic for a given dice/card state and uses no hidden
  information.
- The V0/V1 tables may be cached per card and per remaining rolls within a turn.
  The first computation may take a few milliseconds; it must not block a paint.
- The legacy KI.md rule cascade is not needed for play, but porting it is
  optional. `ev_hold_search` stays on.

Parity is verified by fixtures generated from the Rust implementation: for a
set of dice/card states, the chosen category and hold mask must match. The
fixtures are generated once with a new `--fixtures <file>` mode on the existing
dev-only `src/bin/probe.rs` binary and committed as
`web/tests/fixtures/ai.json`. The Pages workflow does not build Rust; it only
runs the committed JS tests. Regeneration is documented in `web/README.md`.
This adds a development tool, not a change to the game binary or its behaviour.
If the exact port proves too slow on the iPhone, optimize with typed
arrays/precomputed tables; do not replace it with a weaker heuristic.

### Internationalisation

- Port all strings from `src/i18n.rs` for `de`, `en`, `fr`, `nl`, `es`, `pt`.
- The web table may rewrite existing values for touch: remove keyboard hints
  such as `[Leertaste]`, `[Enter]` and "Tasten 1–5", and replace "click" with
  "tap". The desktop table is not changed. New UI needs new keys.
- Add the mobile-only strings needed by this design (menu, confirm, cancel,
  player peek, install hint, etc.) in all six languages.
- A Node test enforces that every key exists in every language and that `{}`
  placeholder counts match across translations.
- Language detection order: saved `localStorage` choice → `navigator.languages`
  → English.
- Names of untouched default players follow the desktop convention
  (`Spieler N` / `Player N` / localised equivalents) when the language changes.
- The HTML `lang` attribute and page title update with the selected language.

### Persistence

`localStorage` keys are versioned:

- `kiniffel.settings.v1`: `{ lang, playerCount, players: [{ name, kind: "human"|"computer" }] }`.
- `kiniffel.highscores.v1`: `{ entries: [{ name, kind: "human"|"computer", score, date }] }`.

- Player names **and** Human/Computer kinds are restored, so a saved
  three-human lineup does not come back as a mixed lineup.
- Reading is defensive: missing, corrupt or unavailable storage must never
  break the game; fall back to defaults.
- Highscores: top 10 humans, top 10 computers, top 10 combined. One entry per
  player per completed game. Keep at most 100 entries per kind. Sort by score
  descending, then date descending, then name ascending. Dates are local
  `YYYY-MM-DD`.
- Highscores are recorded only when a game truly reaches game over, not when
  the person opens the setup, previews a board or abandons a game.
- Settings are written on start, on language change and when a name is edited.

### Visual and interaction details

- Dark felt/wood-inspired palette from the desktop app, but tuned for a phone:
  deep green table, warm cream scorecard, gold accent, red for negative bonus.
- System font stack only; no downloaded fonts.
- Safe-area padding at the top and bottom; the primary button stays above the
  home indicator.
- `touch-action: manipulation` on interactive elements to avoid the 300 ms
  double-tap zoom delay. Zoom remains allowed for accessibility.
- `prefers-reduced-motion`: no tumble animation, no confetti, instant dice
  changes.
- Buttons and rows expose accessible names; dice use `aria-pressed` for hold
  state; scorecard rows announce category and prospective points.
- Visible focus styles for keyboard/switch-control users.
- No page scroll while an overlay is open; the underlying screen is inert.
- The layout is centered with a max width around 520 px on desktop browsers, so
  the GitHub Pages link is also usable on a laptop.

### Deployment and PWA

- `manifest.webmanifest`: name, short name, `display: standalone`,
  `background_color`, `theme_color`, icons 180 and 512.
- `index.html` includes `viewport-fit=cover`, `apple-mobile-web-app-capable`,
  `apple-mobile-web-app-status-bar-style`, `theme-color` and the Apple touch
  icon.
- `sw.js` caches the app shell with a version constant. It is registered only
  on `http(s)`, never on `file://`. A new deploy must invalidate the old cache.
- `.github/workflows/pages.yml`:
  - test job: run the Node tests on push and pull request,
  - deploy job on `main`: `actions/upload-pages-artifact` with `path: web`,
    then `actions/deploy-pages`,
  - permissions: `contents: read`, `pages: write`, `id-token: write`.
- No GitHub token or repository secret is needed beyond the built-in Pages
  permissions.
- The root `README.md` gets a short "Im Browser spielen" / "Play in the browser"
  section with the Pages URL and the add-to-home-screen steps.

## Verification

Automated (Node's built-in test runner, no dependencies):

- Scoring table for every category, including edge cases (0, joker, five of a
  kind in Full House without joker, small/large straight boundaries).
- Upper bonus, Bonusstatus, upper/lower totals, extra-Kniffel accumulation and
  grand total.
- `best_categories` rules A–D from `src/rules.rs`.
- AI parity fixtures against the Rust engine (category and hold mask). The
  fixture file is checked in; CI runs the JS tests only.
- i18n key/placeholder parity across all six languages.
- Storage round-trip, pruning, sorting and corrupt-data fallback, including
  restoring player kinds.

Manual on iPhone 12 mini Safari:

- Load the Pages URL, add to home screen, launch standalone.
- Full 13-round game with 2 players (human + computer) without horizontal scroll
  or zoom.
- 4-player game: header strip and active-card layout remain usable; peeking at
  other cards works.
- Human scoring: selection, preview, confirm, cancel, zero-score row.
- AI turn: visible thinking state, no frozen UI, correct score committed.
- Game over ranking, confetti only when a human is top, replay actions.
- Language switch updates all visible text immediately and survives reload.
- Reload restores names, language and highscores; a completed game appears in
  highscores.
- Offline reload after the first visit (service worker) works from the Pages
  HTTPS origin.
- Reduced-motion mode removes tumble/confetti.
- Desktop browser: centered phone-width layout remains usable.

## What Is Left to the Builder

- Exact CSS values, spacing, colour tokens and animation timing.
- The German/English/French/Dutch/Spanish/Portuguese wording of new mobile-only
  strings.
- Icon PNG generation from `assets/icons/kniffel.svg`.
- The precise structure of the UMD wrappers and test helper.
- Whether confetti is implemented with canvas rectangles or CSS particles.
- Service-worker cache strategy details, as long as stale deploys are avoided.
- Any performance optimisation of the AI search that preserves exact decisions.
- The setup defaults for names (e.g. "Spieler 1" / "Computer 1").
- Whether the player peek is a full sheet or a compact bottom sheet.
