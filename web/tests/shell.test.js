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
  const scripts = [...html.matchAll(/<script[^>]+src=["']([^"']+)["']/g)].map((m) => m[1]);
  assert.deepEqual(scripts, [
    'js/i18n.js',
    'js/rules.js',
    'js/ai.js',
    'js/storage.js',
    'js/game.js',
    'js/confetti.js',
    'js/app.js',
  ]);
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
