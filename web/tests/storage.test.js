const assert = require('node:assert/strict');
const test = require('node:test');
const Storage = require('../js/storage.js');

function memoryStore(initial = {}) {
  const data = new Map(Object.entries(initial));
  return {
    getItem: (k) => (data.has(k) ? data.get(k) : null),
    setItem: (k, v) => data.set(k, String(v)),
    removeItem: (k) => data.delete(k),
  };
}

test('default settings describe two players, human first', () => {
  const settings = Storage.defaultSettings();
  assert.equal(settings.playerCount, 2);
  assert.equal(settings.lang, null);
  assert.equal(settings.compact, false);
  assert.deepEqual(settings.players, [
    { name: '', kind: 'human' },
    { name: '', kind: 'computer' },
  ]);
});

test('settings round-trip through storage', () => {
  const store = memoryStore();
  const settings = {
    lang: 'fr',
    compact: true,
    playerCount: 3,
    players: [
      { name: 'Ana', kind: 'human' },
      { name: 'Bot', kind: 'computer' },
      { name: 'Cid', kind: 'human' },
    ],
  };
  assert.equal(Storage.saveSettings(store, settings), true);
  assert.deepEqual(Storage.loadSettings(store), settings);
});

test('compact settings default to false and ignore non-booleans', () => {
  assert.equal(Storage.defaultSettings().compact, false);

  const off = memoryStore({
    [Storage.SETTINGS_KEY]: JSON.stringify({ compact: 'yes' }),
  });
  assert.equal(Storage.loadSettings(off).compact, false);

  const on = memoryStore({
    [Storage.SETTINGS_KEY]: JSON.stringify({ compact: true }),
  });
  assert.equal(Storage.loadSettings(on).compact, true);
});

test('corrupt settings return defaults without throwing', () => {
  const store = memoryStore({ [Storage.SETTINGS_KEY]: '{not json' });
  assert.deepEqual(Storage.loadSettings(store), Storage.defaultSettings());
});

test('saveSettings reports a failing storage', () => {
  const store = {
    getItem: () => null,
    setItem: () => {
      throw new Error('quota');
    },
  };
  assert.equal(Storage.saveSettings(store, Storage.defaultSettings()), false);
});

test('recordGame stores one entry per player', () => {
  const store = memoryStore();
  Storage.recordGame(
    store,
    [
      { name: 'A', kind: 'human', score: 10 },
      { name: 'B', kind: 'computer', score: 20 },
    ],
    '2026-12-04',
  );
  const entries = Storage.loadHighscores(store);
  assert.equal(entries.length, 2);
  assert.deepEqual(entries[0], { name: 'A', kind: 'human', score: 10, date: '2026-12-04' });
  assert.deepEqual(entries[1], { name: 'B', kind: 'computer', score: 20, date: '2026-12-04' });
});

test('recordGame prunes to 100 entries per kind', () => {
  const store = memoryStore();
  for (let i = 1; i <= 101; i += 1) {
    Storage.recordGame(store, [{ name: `H${i}`, kind: 'human', score: i }], '2026-12-04');
    Storage.recordGame(store, [{ name: `C${i}`, kind: 'computer', score: i }], '2026-12-04');
  }
  const entries = Storage.loadHighscores(store);
  assert.equal(entries.filter((entry) => entry.kind === 'human').length, 100);
  assert.equal(entries.filter((entry) => entry.kind === 'computer').length, 100);
  assert.ok(entries.some((entry) => entry.name === 'H101'));
  assert.ok(!entries.some((entry) => entry.name === 'H1'));
});

test('topEntries filters, sorts and limits', () => {
  const entries = [
    { name: 'B', kind: 'human', score: 20, date: '2026-12-01' },
    { name: 'A', kind: 'human', score: 20, date: '2026-12-02' },
    { name: 'C', kind: 'human', score: 20, date: '2026-12-02' },
    { name: 'D', kind: 'computer', score: 30, date: '2026-12-03' },
    { name: 'E', kind: 'human', score: 10, date: '2026-12-04' },
  ];
  assert.deepEqual(
    Storage.topEntries(entries, 'human').map((entry) => entry.name),
    ['A', 'C', 'B', 'E'],
  );
  assert.deepEqual(
    Storage.topEntries(entries, null, 2).map((entry) => entry.name),
    ['D', 'A'],
  );
});

test('localDateString uses local date components', () => {
  assert.equal(Storage.localDateString(new Date(2026, 11, 3)), '2026-12-03');
  assert.equal(Storage.localDateString(new Date(2027, 0, 9)), '2027-01-09');
});

test('corrupt highscores and malformed entries are ignored', () => {
  const store = memoryStore({ [Storage.HIGHSCORES_KEY]: '{not json' });
  assert.deepEqual(Storage.loadHighscores(store), []);

  const malformed = memoryStore({
    [Storage.HIGHSCORES_KEY]: JSON.stringify({
      entries: [
        { name: 'ok', kind: 'human', score: 5, date: '2026-12-04' },
        { name: 'bad kind', kind: 'alien', score: 5, date: '2026-12-04' },
        { name: 'bad score', kind: 'human', score: -1, date: '2026-12-04' },
        { kind: 'human', score: 5, date: '2026-12-04' },
      ],
    }),
  });
  assert.deepEqual(Storage.loadHighscores(malformed), [
    { name: 'ok', kind: 'human', score: 5, date: '2026-12-04' },
  ]);
});

test('browserStore survives a throwing localStorage getter', () => {
  const scope = {};
  Object.defineProperty(scope, 'localStorage', {
    get() {
      throw new Error('blocked');
    },
  });
  assert.equal(Storage.browserStore(scope), null);
});

test('browserStore returns a working localStorage', () => {
  const store = memoryStore();
  assert.equal(Storage.browserStore({ localStorage: store }), store);
  assert.equal(Storage.browserStore({}), null);
});
