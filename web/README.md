# KIniffel Web

Static browser version of KIniffel for iPhone Safari and desktop browsers.
No build step and no runtime dependencies.

## Play locally

```sh
python3 -m http.server -d web 8080
```

Open <http://localhost:8080>. The service worker is registered only on
`http(s)` origins, so use this local server rather than opening `index.html`
from the file system when testing offline behaviour.

## Tablet and dice

On screens 760px and wider the game uses a two-column layout: dice and actions
on the left, the active player's sheet plus the previous player's sheet on the
right. One-player games show only the active sheet.

Dice are CSS 3D cubes where the browser supports `transform-style: preserve-3d`.
Other browsers, and users who prefer reduced motion, get flat dice without the
tumble. The roll animation lasts about 0.8s and deliberately shows several
faces even when the result does not change.

## Deploy

Push to `main`. The workflow `.github/workflows/pages.yml` runs the tests and
deploys `web/` to GitHub Pages. Before upload it stamps the commit SHA into the
service-worker cache name and into the CSS/JS asset URLs, so a new deploy
invalidates the old shell cache. When testing a service-worker change locally,
bump `kiniffel-v1` in `sw.js` manually or clear the site data.

In the repository settings, set **Pages → Source** to **GitHub Actions** once.
The site is then available at <https://bmilcke.github.io/kiniffel/>.

## iPhone

1. Open <https://bmilcke.github.io/kiniffel/> in Safari.
2. Tap Share → **Add to Home Screen**.
3. Launch KIniffel from the home screen. The first visit caches the app shell;
   later launches work offline.

## Tests

```sh
node --test web/tests/*.test.js
```

## Regenerate AI parity fixtures

The fixtures compare the JavaScript AI against the Rust reference engine.

```sh
cargo run --bin probe -- --fixtures web/tests/fixtures/ai.json
```

Then rerun `node --test web/tests/ai.test.js`.
