(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelStorage = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const SETTINGS_KEY = 'kiniffel.settings.v1';
  const HIGHSCORES_KEY = 'kiniffel.highscores.v1';
  const LANGS = ['de', 'en', 'fr', 'nl', 'es', 'pt', 'it'];
  const MAX_PER_KIND = 100;

  function defaultSlot(index) {
    return { name: '', kind: index === 1 ? 'computer' : 'human' };
  }

  function defaultSettings() {
    return {
      lang: null,
      compact: false,
      playerCount: 2,
      players: [defaultSlot(0), defaultSlot(1)],
    };
  }

  function safeGet(store, key) {
    try {
      return store && typeof store.getItem === 'function' ? store.getItem(key) : null;
    } catch {
      return null;
    }
  }

  function browserStore(scope) {
    const target = scope || (typeof window !== 'undefined' ? window : null);
    try {
      return target && target.localStorage ? target.localStorage : null;
    } catch {
      return null;
    }
  }

  function safeSet(store, key, value) {
    try {
      if (!store || typeof store.setItem !== 'function') return false;
      store.setItem(key, value);
      return true;
    } catch {
      return false;
    }
  }

  function normalizeSettings(raw) {
    const defaults = defaultSettings();
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return defaults;

    const lang = LANGS.includes(raw.lang) ? raw.lang : null;
    const playerCount =
      Number.isInteger(raw.playerCount) && raw.playerCount >= 1 && raw.playerCount <= 4
        ? raw.playerCount
        : 2;

    const rawPlayers = Array.isArray(raw.players) ? raw.players.slice(0, 4) : [];
    const target = Math.max(2, playerCount, rawPlayers.length);
    const players = [];
    for (let i = 0; i < target; i += 1) {
      const entry = rawPlayers[i];
      if (entry && typeof entry === 'object') {
        players.push({
          name: typeof entry.name === 'string' ? entry.name : '',
          kind: entry.kind === 'computer' ? 'computer' : 'human',
        });
      } else {
        players.push(defaultSlot(i));
      }
    }

    const compact = raw.compact === true;
    return { lang, playerCount, players, compact };
  }

  function loadSettings(store) {
    const text = safeGet(store, SETTINGS_KEY);
    if (!text) return defaultSettings();
    try {
      return normalizeSettings(JSON.parse(text));
    } catch {
      return defaultSettings();
    }
  }

  function saveSettings(store, settings) {
    return safeSet(store, SETTINGS_KEY, JSON.stringify(settings));
  }

  function validEntry(entry) {
    return Boolean(
      entry &&
        typeof entry === 'object' &&
        typeof entry.name === 'string' &&
        (entry.kind === 'human' || entry.kind === 'computer') &&
        Number.isInteger(entry.score) &&
        entry.score >= 0 &&
        typeof entry.date === 'string',
    );
  }

  function loadHighscores(store) {
    const text = safeGet(store, HIGHSCORES_KEY);
    if (!text) return [];
    try {
      const parsed = JSON.parse(text);
      if (!parsed || !Array.isArray(parsed.entries)) return [];
      return parsed.entries.filter(validEntry).map((entry) => ({
        name: entry.name,
        kind: entry.kind,
        score: entry.score,
        date: entry.date,
      }));
    } catch {
      return [];
    }
  }

  function compareEntries(a, b) {
    if (b.score !== a.score) return b.score - a.score;
    if (b.date !== a.date) return b.date.localeCompare(a.date);
    return a.name.localeCompare(b.name);
  }

  function pruneHighscores(entries) {
    const humans = entries.filter((entry) => entry.kind === 'human').sort(compareEntries).slice(0, MAX_PER_KIND);
    const computers = entries
      .filter((entry) => entry.kind === 'computer')
      .sort(compareEntries)
      .slice(0, MAX_PER_KIND);
    return humans.concat(computers);
  }

  function recordGame(store, results, dateString) {
    const entries = loadHighscores(store);
    for (const result of results) {
      const entry = {
        name: result && typeof result.name === 'string' ? result.name : '',
        kind: result && result.kind === 'computer' ? 'computer' : 'human',
        score: result && Number.isInteger(result.score) && result.score >= 0 ? result.score : 0,
        date: dateString,
      };
      entries.push(entry);
    }
    const pruned = pruneHighscores(entries);
    safeSet(store, HIGHSCORES_KEY, JSON.stringify({ entries: pruned }));
    return pruned;
  }

  function topEntries(entries, kind, limit = 10) {
    return entries
      .filter((entry) => kind === null || kind === undefined || entry.kind === kind)
      .slice()
      .sort(compareEntries)
      .slice(0, limit);
  }

  function localDateString(date = new Date()) {
    const year = date.getFullYear();
    const month = String(date.getMonth() + 1).padStart(2, '0');
    const day = String(date.getDate()).padStart(2, '0');
    return `${year}-${month}-${day}`;
  }

  return {
    SETTINGS_KEY,
    HIGHSCORES_KEY,
    defaultSettings,
    browserStore,
    loadSettings,
    saveSettings,
    loadHighscores,
    recordGame,
    topEntries,
    pruneHighscores,
    localDateString,
  };
});
