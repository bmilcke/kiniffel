const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const I18n = require('../js/i18n.js');

const webRoot = path.resolve(__dirname, '..');
const html = fs.readFileSync(path.join(webRoot, 'index.html'), 'utf8');

test('viewport covers the iPhone safe area', () => {
  const viewport = html.match(/<meta[^>]+name=["']viewport["'][^>]*>/i);
  assert.ok(viewport, 'viewport meta tag');
  assert.match(viewport[0], /viewport-fit=cover/);
});

test('scripts load in dependency order', () => {
  const scripts = [...html.matchAll(/<script[^>]+src=["']([^"']+)["']/g)].map((m) => m[1].split('?')[0]);
  assert.deepEqual(scripts, [
    'js/i18n.js',
    'js/rules.js',
    'js/ai.js',
    'js/storage.js',
    'js/game.js',
    'js/dice.js',
    'js/dicecanvas.js',
    'js/confetti.js',
    'js/app.js',
  ]);
});

test('assets carry a build stamp that the deploy workflow replaces', () => {
  assert.match(html, /styles\.css\?v=__BUILD__/);
  assert.match(html, /js\/app\.js\?v=__BUILD__/);
  const workflow = fs.readFileSync(path.join(webRoot, '..', '.github', 'workflows', 'pages.yml'), 'utf8');
  assert.match(workflow, /sed .*__BUILD__/);
});

test('assets use relative paths for GitHub Pages', () => {
  const urls = [...html.matchAll(/(?:src|href)=["']([^"']+)["']/g)].map((m) => m[1]);
  for (const url of urls) {
    if (url === '#' || url.startsWith('data:')) continue;
    assert.ok(!url.startsWith('/'), `absolute asset URL: ${url}`);
  }
});

test('every data-i18n key exists in German', () => {
  const keys = [...html.matchAll(/data-i18n=["']([^"']+)["']/g)].map((m) => m[1]);
  for (const key of keys) assert.ok(I18n.hasKey('de', key), `missing translation: ${key}`);
});

test('setup screen containers and app module exist', () => {
  assert.match(html, /id=["']setup-screen["']/);
  assert.match(html, /id=["']game-screen["']/);
  assert.match(html, /id=["']gameover-screen["']/);
  assert.match(html, /id=["']setup-slots["']/);

  const appPath = path.join(webRoot, 'js', 'app.js');
  assert.ok(fs.existsSync(appPath), 'web/js/app.js exists');
  const app = fs.readFileSync(appPath, 'utf8');
  for (const name of ['KIniffelI18n', 'KIniffelRules', 'KIniffelAI', 'KIniffelStorage', 'KIniffelGame']) {
    assert.match(app, new RegExp(name), `app.js references ${name}`);
  }
});

test('UMD modules initialize in a browser-like context', () => {
  const vm = require('node:vm');
  const context = vm.createContext({});
  for (const file of ['i18n.js', 'rules.js', 'ai.js', 'storage.js', 'game.js', 'dice.js', 'dicecanvas.js']) {
    const source = fs.readFileSync(path.join(webRoot, 'js', file), 'utf8');
    vm.runInContext(source, context, { filename: file });
  }
  assert.equal(typeof context.KIniffelI18n, 'object');
  assert.equal(typeof context.KIniffelRules, 'object');
  assert.equal(typeof context.KIniffelAI, 'object');
  assert.equal(typeof context.KIniffelStorage, 'object');
  assert.equal(typeof context.KIniffelGame, 'object');
  assert.equal(typeof context.KIniffelDice, 'object');
  assert.equal(typeof context.KIniffelDiceCanvas, 'object');
});

test('canvas dice sit behind the accessible buttons with CSS fallbacks', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  const sw = fs.readFileSync(path.join(webRoot, 'sw.js'), 'utf8');
  assert.match(app, /KIniffelDiceCanvas/);
  assert.match(app, /state\.diceMode/);
  assert.match(app, /DiceCanvas\.create/);
  assert.match(app, /dice-canvas-mode/);
  assert.match(app, /aria-pressed/);
  assert.match(app, /state\.diceMode = SUPPORTS_3D \? 'css3d' : 'flat'/);
  assert.match(app, /ResizeObserver/);
  assert.match(app, /devicePixelRatio/);
  assert.match(app, /Math\.min\(2/);
  assert.match(css, /\.dice-canvas\s*\{[^}]*pointer-events:\s*none/s);
  assert.match(css, /\.dice-canvas-mode \.die\s*\{[^}]*z-index:\s*1/s);
  assert.match(css, /\.dice-canvas-mode \.die:disabled\s*\{[^}]*opacity:\s*1/s);
  assert.match(sw, /\.\/js\/dicecanvas\.js/);
});

test('app bootstraps storage defensively', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /Storage\.browserStore\(/);
  assert.doesNotMatch(app, /\blocalStorage\b/);
});

test('pages workflow stamps the service-worker cache version', () => {
  const workflow = fs.readFileSync(path.join(webRoot, '..', '.github', 'workflows', 'pages.yml'), 'utf8');
  assert.match(workflow, /GITHUB_SHA/);
  assert.match(workflow, /sed .*kiniffel-v1/);
});

test('game screen has a control rail and two sheet panels', () => {
  assert.match(html, /class=["'][^"']*game-table/);
  assert.match(html, /class=["'][^"']*game-sheets/);
  assert.match(html, /id=["']secondary-sheet["']/);
  assert.match(html, /id=["']secondary-scorecard["']/);
  assert.match(html, /id=["']active-sheet-name["']/);
  assert.match(html, /id=["']active-sheet-total["']/);
});

test('wide layout uses a two-column breakpoint', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /@media\s*\(min-width:\s*760px\)/);
  assert.match(css, /\.game-sheets\s*\{[^}]*grid-template-columns/);
});

test('app renders the secondary sheet and uses the scroll helper', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /secondary-scorecard/);
  assert.match(app, /Game\.secondaryPlayerIndex/);
  assert.match(app, /Game\.autoScrollCategory/);
  assert.match(app, /dataset\.category/);
});

test('the web shell ships CSS 3D dice with a flat fallback', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(css, /preserve-3d/);
  assert.match(css, /\.die-cube/);
  assert.match(css, /@keyframes\s+die-3d-tumble/);
  assert.match(css, /\.die-flat/);
  assert.match(app, /KIniffelDice/);
});

test('app shields the scorecard and existing dice during a roll', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /state\.rollToken/);
  assert.match(app, /rollsUsed:\s*state\.animating\s*\?\s*0\s*:\s*game\.rollsUsed/);
  assert.match(app, /interactive:\s*player\.kind === 'human' && !state\.animating/);
  assert.match(app, /querySelector\('\.die-rolling'\)/);
});

test('service worker falls back to the shell only for navigation', () => {
  const sw = fs.readFileSync(path.join(webRoot, 'sw.js'), 'utf8');
  assert.match(sw, /request\.mode === 'navigate'/);
});

test('confirm bar offers a dynamically labelled suggestion shortcut', () => {
  assert.match(html, /id=["']confirm-actions["']/);
  assert.match(html, /id=["']suggest-score["']/);
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /Game\.suggestedCategory/);
  assert.match(app, /suggest-score/);
  assert.match(css, /\.confirm-actions/);
});

test('suggestion button hides when a category is selected', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /showSuggestion/);
  assert.match(app, /suggestionButton\.classList\.toggle\('hidden', !showSuggestion\)/);
  assert.doesNotMatch(app, /enter_suggestion_none/);
});

test('wide layouts animate the two sheets exchanging places', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /lastRenderedActive/);
  assert.match(app, /classList\.add\('swapping'\)/);
  assert.match(app, /min-width:\s*760px/);
  assert.match(css, /@keyframes\s+sheet-swap-from-right/);
  assert.match(css, /@keyframes\s+sheet-swap-from-left/);
  assert.match(css, /\.game-sheets\.swapping\s+\.active-sheet/);
  assert.match(css, /\.game-sheets\.swapping\s+#secondary-sheet/);
});

test('the app scrolls the active sheet to a computer entry', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /scrollToCategory/);
  assert.match(app, /scrollRowIntoView/);
  assert.match(app, /state\.scrollToCategory = event\.category/);
});

test('auto-scroll keeps category id 0 instead of converting it to a boolean', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /state\.scrollToCategory = autoScroll \? Game\.autoScrollCategory\(game\) : null/);
  assert.doesNotMatch(app, /Boolean\(Game\.autoScrollCategory/);
});

test('compact toggle hides filled rows and is persisted', () => {
  assert.match(html, /id=["']compact-toggle["']/);
  assert.match(html, /data-i18n=["']compact_label["']/);
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /compact:\s*Boolean\(saved\.compact\)/);
  assert.match(app, /compact:\s*state\.compact/);
  assert.match(app, /compact && filled && cat !== highlightCategory/);
  assert.match(app, /compact:\s*false/);
  assert.match(css, /\.compact-toggle/);
});

test('compact scorecard collapses the summary rows', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /compact-summary/);
  assert.match(app, /if \(compact\)/);
  assert.match(css, /\.compact-summary/);
});

test('confirm bar buttons are compact but usable', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /\.confirm-bar\s*\{[^}]*gap:\s*6px/s);
  assert.match(css, /\.confirm-bar \.primary-button,[\s\S]*?min-height:\s*36px/);
  assert.match(css, /\.confirm-bar \.primary-button,[\s\S]*?font-size:\s*0\.82rem/);
});

test('compact toggle keeps the selected or AI row in view', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /compact-toggle'\)\.addEventListener\('change',[\s\S]*currentFocusCategory\(\)/);
  assert.match(app, /compact-toggle'\)\.addEventListener\('change',[\s\S]*scrollRowIntoView\(/);
});

test('compact toggle wraps at the tight two-sheet breakpoint', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /@media \(min-width: 760px\) and \(max-width: 900px\)/);
  assert.match(css, /\.compact-toggle\s*\{[^}]*flex:\s*1 1 100%/s);
});

test('compact summary colors only the bonus status', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /bonus-status/);
  assert.match(css, /\.compact-summary \.bonus-status\.negative/);
  assert.match(css, /\.compact-summary \.bonus-status\.positive/);
});

test('compact bonus status uses the high-contrast summary colors', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /--ok-light:\s*#8fe0b0/);
  assert.match(css, /--danger-light:\s*#ff9b8f/);
  assert.match(css, /\.compact-summary \.bonus-status\.negative\s*\{[^}]*var\(--danger-light\)/s);
  assert.match(css, /\.compact-summary \.bonus-status\.positive\s*\{[^}]*var\(--ok-light\)/s);
});

test('menu shows the home screen tip and hides it in standalone mode', () => {
  assert.match(html, /homescreen-tip/);
  assert.match(html, /data-i18n=["']homescreen_tip["']/);
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /@media \(display-mode: standalone\)/);
  assert.match(css, /\.homescreen-tip/);
});

test('game screen uses a player bar and a burger menu', () => {
  assert.match(html, /class=["'][^"']*player-bar/);
  assert.match(html, /id=["']menu-button["']/);
  assert.match(html, /data-i18n-label=["']menu["']/);
  assert.match(html, /☰/);
  assert.doesNotMatch(html, /id=["']game-title["']/);
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /data-i18n-label/);
  assert.match(css, /\.player-bar/);
  assert.doesNotMatch(css, /"topbar topbar"/);
  assert.match(css, /\.player-bar\s*\{[^}]*grid-area:\s*strip/s);
});

test('bottom summary is a single compact line', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /summary_upper/);
  assert.match(app, /summary_bonus/);
  assert.match(app, /summary_total/);
  assert.match(css, /\.game-summary\s*\{[^}]*font-size:\s*0\.7rem/s);
  assert.match(css, /\.game-summary\s*\{[^}]*white-space:\s*nowrap/s);
});

test('dice box and app bottom padding are compact', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /\.dice-row\s*\{[^}]*padding:\s*8px 4px/s);
  assert.match(css, /\.dice-row\s*\{[^}]*min-height:\s*76px/s);
  assert.match(css, /\.app-frame\s*\{[^}]*calc\(4px \+ var\(--safe-bottom\)\)/s);
});

test('zero-point selections use the strike label', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /preview\.points === 0/);
  assert.match(app, /t\('strike'\)/);
});

test('player strip reveals the active player after a turn change', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /lastPlayerStripActive/);
  assert.match(app, /scrollLeft/);
});

test('canvas rolls tumble with CSS easing and the Rust bounce', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /state\.diceMode === 'canvas'/);
  assert.match(app, /DiceCanvas\.interpolateAngles/);
  assert.match(app, /DiceCanvas\.bounceHeight/);
  assert.match(app, /window\.requestAnimationFrame\(step\)/);
  assert.match(app, /state\.dieAngles = from\.map/);
});

test('reduced motion draws the final dice without a frame loop', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /if \(reduced\)[\s\S]{0,240}state\.dieAngles = targets\.map/);
  assert.match(app, /state\.diceLifts = \[0, 0, 0, 0, 0\]/);
});

test('hover is ignored on disabled dice', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /pointerenter[\s\S]{0,120}if \(diceDisabled\(game, i\)\) return;[\s\S]{0,120}state\.diceHover\[i\] = true/);
});
