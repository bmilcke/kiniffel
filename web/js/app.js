(function () {
  const I18n = window.KIniffelI18n;
  const Rules = window.KIniffelRules;
  const Game = window.KIniffelGame;
  const Storage = window.KIniffelStorage;
  // These namespaces are referenced by the setup flow and later screens.
  const AI = window.KIniffelAI;
  void AI;
  void Rules;

  const saved = Storage.loadSettings(localStorage);
  const slots = [];
  for (let i = 0; i < 4; i += 1) {
    const player = saved.players[i];
    slots.push(player ? { name: player.name, kind: player.kind } : { name: '', kind: i === 1 ? 'computer' : 'human' });
  }

  const state = {
    lang: I18n.detectLang(navigator.languages, saved.lang),
    settings: saved,
    setup: { playerCount: saved.playerCount, players: slots },
    game: null,
    overlay: null,
    highscores: [],
  };

  function t(key, values) {
    return I18n.t(state.lang, key, values);
  }

  function persistSetup() {
    state.settings = {
      lang: state.lang,
      playerCount: state.setup.playerCount,
      players: state.setup.players.slice(0, 4),
    };
    Storage.saveSettings(localStorage, state.settings);
  }

  function applyStaticTranslations(root = document) {
    document.documentElement.lang = state.lang;
    document.title = t('title');
    for (const element of root.querySelectorAll('[data-i18n]')) {
      element.textContent = t(element.dataset.i18n);
    }
  }

  function showScreen(id) {
    for (const screen of document.querySelectorAll('.screen')) {
      screen.classList.toggle('hidden', screen.id !== id);
    }
  }

  function renderSetup() {
    applyStaticTranslations();
    const count = document.getElementById('player-count');
    count.innerHTML = '';
    for (let n = 1; n <= 4; n += 1) {
      const option = document.createElement('option');
      option.value = String(n);
      option.textContent = t(n === 1 ? 'one_player' : 'n_players', [n]);
      count.append(option);
    }
    count.value = String(state.setup.playerCount);

    const container = document.getElementById('setup-slots');
    container.innerHTML = '';
    for (let i = 0; i < 4; i += 1) {
      const player = state.setup.players[i];
      const row = document.createElement('div');
      row.className = 'setup-slot';
      row.hidden = i >= state.setup.playerCount;
      row.dataset.slot = String(i);

      const top = document.createElement('div');
      top.className = 'slot-top';

      const number = document.createElement('span');
      number.className = 'slot-number';
      number.textContent = String(i + 1);

      const segmented = document.createElement('div');
      segmented.className = 'segmented';
      segmented.setAttribute('role', 'group');
      segmented.setAttribute('aria-label', t('player_kind'));
      for (const kind of ['human', 'computer']) {
        const button = document.createElement('button');
        button.type = 'button';
        button.className = 'segment-button';
        button.textContent = t(kind);
        button.dataset.kind = kind;
        button.setAttribute('aria-pressed', String(player.kind === kind));
        button.addEventListener('click', () => {
          player.kind = kind;
          persistSetup();
          renderSetup();
        });
        segmented.append(button);
      }

      const input = document.createElement('input');
      input.className = 'name-input';
      input.type = 'text';
      input.autocomplete = 'off';
      input.maxLength = 24;
      input.value = player.name;
      input.placeholder = I18n.defaultPlayerName(state.lang, player.kind, i);
      input.setAttribute('aria-label', input.placeholder);
      input.addEventListener('input', () => {
        player.name = input.value;
        persistSetup();
      });

      top.append(number, segmented);
      row.append(top, input);
      container.append(row);
    }
    showScreen('setup-screen');
  }

  function switchLanguage() {
    const index = I18n.LANGS.indexOf(state.lang);
    const next = I18n.LANGS[(index + 1) % I18n.LANGS.length];
    const old = state.lang;
    state.lang = next;
    for (let i = 0; i < 4; i += 1) {
      const player = state.setup.players[i];
      if (player.name === I18n.defaultPlayerName(old, player.kind, i)) {
        player.name = I18n.defaultPlayerName(next, player.kind, i);
      }
    }
    persistSetup();
    renderSetup();
  }

  function startGame() {
    const players = [];
    for (let i = 0; i < state.setup.playerCount; i += 1) {
      const player = state.setup.players[i];
      const name = player.name.trim() || I18n.defaultPlayerName(state.lang, player.kind, i);
      players.push({ name, kind: player.kind });
    }
    persistSetup();
    state.game = Game.createGame({ players });
    showScreen('game-screen');
    renderGame();
  }

  function renderGame() {
    if (!state.game) return;
    applyStaticTranslations();
    const player = state.game.players[state.game.active];
    const strip = document.getElementById('player-strip');
    strip.innerHTML = '';
    for (const entry of state.game.players) {
      const chip = document.createElement('div');
      chip.className = 'player-chip';
      chip.textContent = `${entry.name} ${Game.playerTotal(state.game, state.game.players.indexOf(entry))}`;
      strip.append(chip);
    }
    const status = document.getElementById('game-status');
    status.textContent = t('status_your_turn', [player.name]);
    const roll = document.getElementById('roll-button');
    roll.textContent = t('roll_btn');
    roll.disabled = true;
    document.getElementById('scorecard').innerHTML = '';
    document.getElementById('game-summary').textContent = '';
  }

  document.getElementById('player-count').addEventListener('change', (event) => {
    state.setup.playerCount = Number(event.target.value);
    persistSetup();
    renderSetup();
  });
  document.getElementById('language-button').addEventListener('click', switchLanguage);
  document.getElementById('start-button').addEventListener('click', startGame);
  document.getElementById('setup-highscores-button').addEventListener('click', () => {
    // Highscores are wired in Task 13.
  });

  renderSetup();
})();
