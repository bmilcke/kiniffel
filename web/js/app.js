(function () {
  const I18n = window.KIniffelI18n;
  const Rules = window.KIniffelRules;
  const Game = window.KIniffelGame;
  const Storage = window.KIniffelStorage;
  const Dice = window.KIniffelDice;
  const DiceCanvas = window.KIniffelDiceCanvas;
  // These namespaces are referenced by the setup flow and later screens.
  const AI = window.KIniffelAI;
  void AI;
  void Rules;

  const store = Storage.browserStore();
  const saved = Storage.loadSettings(store);
  const slots = [];
  for (let i = 0; i < 4; i += 1) {
    const player = saved.players[i];
    slots.push(player ? { name: player.name, kind: player.kind } : { name: '', kind: i === 1 ? 'computer' : 'human' });
  }

  const state = {
    lang: I18n.detectLang(navigator.languages, saved.lang),
    settings: saved,
    compact: Boolean(saved.compact),
    setup: { playerCount: saved.playerCount, players: slots },
    game: null,
    overlay: null,
    highscores: [],
    animating: false,
    dieAngles: [],
    dieTargets: [],
    dieRollFrom: [],
    diceMode: 'flat',
    diceView: null,
    diceHover: [false, false, false, false, false],
    diceLifts: [0, 0, 0, 0, 0],
    rollToken: 0,
    pendingAiEvent: null,
    aiEvent: null,
    peekIndex: null,
    highscoresRecorded: false,
    highscoreTab: 'all',
    scrollToCategory: null,
    lastRenderedActive: null,
    lastPlayerStripActive: null,
    sheetSwapTimer: 0,
  };

  const SUPPORTS_3D = Dice.supports3d(window);
  state.diceMode = DiceCanvas && DiceCanvas.supports(window)
    ? 'canvas'
    : SUPPORTS_3D
      ? 'css3d'
      : 'flat';

  const confetti = window.KIniffelConfetti.create(document.getElementById('confetti-canvas'));

  const PIP_POSITIONS = {
    1: [4],
    2: [0, 8],
    3: [0, 4, 8],
    4: [0, 2, 6, 8],
    5: [0, 2, 4, 6, 8],
    6: [0, 2, 3, 5, 6, 8],
  };

  function t(key, values) {
    return I18n.t(state.lang, key, values);
  }

  function persistSetup() {
    state.settings = {
      lang: state.lang,
      compact: state.compact,
      playerCount: state.setup.playerCount,
      players: state.setup.players.slice(0, 4),
    };
    Storage.saveSettings(store, state.settings);
  }

  function applyStaticTranslations(root = document) {
    document.documentElement.lang = state.lang;
    document.title = t('title');
    for (const element of root.querySelectorAll('[data-i18n]')) {
      element.textContent = t(element.dataset.i18n);
    }
    for (const element of root.querySelectorAll('[data-i18n-label]')) {
      element.setAttribute('aria-label', t(element.dataset.i18nLabel));
    }
  }

  function showScreen(id) {
    for (const screen of document.querySelectorAll('.screen')) {
      screen.classList.toggle('hidden', screen.id !== id);
    }
  }

  function setOverlay(id) {
    state.overlay = id || null;
    if (state.game) Game.setPaused(state.game, Boolean(state.overlay));
  }

  function renderRulesContent() {
    const content = document.getElementById('rules-content');
    content.innerHTML = '';
    const sections = [
      ['rules_flow_h', ['rules_flow1', 'rules_flow2', 'rules_flow3', 'rules_flow4']],
      ['rules_upper_h', ['rules_upper1', 'rules_upper2', 'rules_upper3', 'rules_upper4', 'rules_upper5']],
      ['rules_lower_h', ['rules_lower1', 'rules_lower2', 'rules_lower3', 'rules_lower4', 'rules_lower5', 'rules_lower6', 'rules_lower7', 'rules_joker']],
    ];
    for (const [heading, lines] of sections) {
      const h = document.createElement('h3');
      h.textContent = t(heading);
      content.append(h);
      for (const line of lines) {
        const p = document.createElement('p');
        p.textContent = t(line);
        content.append(p);
      }
    }
  }

  function renderLanguageSheet() {
    const options = document.getElementById('language-options');
    options.innerHTML = '';
    for (const lang of I18n.LANGS) {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'language-option secondary-button';
      button.textContent = I18n.languageName(lang);
      button.setAttribute('aria-pressed', String(lang === state.lang));
      button.addEventListener('click', () => setLanguage(lang));
      options.append(button);
    }
  }

  function renderPeek() {
    if (state.peekIndex === null || !state.game) return;
    const player = state.game.players[state.peekIndex];
    document.getElementById('peek-title').textContent = t('peek_title', [player.name]);

    const picker = document.getElementById('peek-players');
    picker.innerHTML = '';
    state.game.players.forEach((entry, index) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'player-chip';
      if (index === state.peekIndex) button.classList.add('active');
      button.textContent = `${entry.name} ${Game.playerTotal(state.game, index)}`;
      button.addEventListener('click', () => {
        state.peekIndex = index;
        renderPeek();
      });
      picker.append(button);
    });

    renderScorecard(player.card, {
      container: document.getElementById('peek-scorecard'),
      interactive: false,
      dice: state.game.dice,
      rollsUsed: 0,
      selected: null,
      compact: false,
    });
  }

  function openOverlay(id) {
    applyStaticTranslations();
    for (const overlay of document.querySelectorAll('.overlay')) {
      overlay.classList.add('hidden');
    }
    const overlay = document.getElementById(id);
    if (!overlay) return;
    overlay.classList.remove('hidden');
    setOverlay(id);
    for (const screen of document.querySelectorAll('.screen')) screen.inert = true;
    if (id === 'rules-sheet') renderRulesContent();
    if (id === 'language-sheet') renderLanguageSheet();
    if (id === 'peek-sheet') renderPeek();
    if (id === 'highscores-sheet') renderHighscores();
    const focusable = overlay.querySelector('button');
    if (focusable) focusable.focus();
  }

  function closeOverlay() {
    for (const overlay of document.querySelectorAll('.overlay')) {
      overlay.classList.add('hidden');
    }
    for (const screen of document.querySelectorAll('.screen')) screen.inert = false;
    setOverlay(null);
    state.peekIndex = null;
  }

  function openPeek(index) {
    state.peekIndex = index;
    openOverlay('peek-sheet');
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

  function setLanguage(next) {
    if (!I18n.LANGS.includes(next)) return;
    const old = state.lang;
    if (old === next) {
      closeOverlay();
      return;
    }
    state.lang = next;
    for (let i = 0; i < state.setup.players.length; i += 1) {
      const player = state.setup.players[i];
      if (player.name === I18n.defaultPlayerName(old, player.kind, i)) {
        player.name = I18n.defaultPlayerName(next, player.kind, i);
      }
    }
    if (state.game) {
      state.game.players.forEach((player, i) => {
        if (player.name === I18n.defaultPlayerName(old, player.kind, i)) {
          player.name = I18n.defaultPlayerName(next, player.kind, i);
        }
      });
    }
    persistSetup();
    closeOverlay();
    if (state.game) renderGame();
    else renderSetup();
  }

  function resetDiceAnimation() {
    state.dieAngles = [];
    state.dieTargets = [];
    state.dieRollFrom = [];
    state.diceLifts = [0, 0, 0, 0, 0];
    state.rollToken += 1;
    state.animating = false;
    state.pendingAiEvent = null;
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
    resetDiceAnimation();
    state.aiEvent = null;
    state.highscoresRecorded = false;
    state.scrollToCategory = null;
    state.lastRenderedActive = null;
    confetti.stop();
    showScreen('game-screen');
    renderGame();
  }

  function pipGrid(face) {
    const positions = PIP_POSITIONS[face] || [];
    const grid = document.createElement('span');
    grid.className = 'pip-grid';
    for (let i = 0; i < 9; i += 1) {
      const pip = document.createElement('span');
      pip.className = 'pip';
      if (positions.includes(i)) pip.classList.add('on');
      grid.append(pip);
    }
    return grid;
  }

  function prefersReducedMotion() {
    return Boolean(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
  }

  function ensureDieAngles() {
    if (!state.game) return;
    if (state.dieAngles.length !== 5) {
      state.dieAngles = state.game.dice.map((value, index) => Dice.restRotation(value, index));
      state.dieTargets = state.dieAngles.map((angle) => ({ ...angle }));
      state.dieRollFrom = state.dieAngles.map((angle) => ({ ...angle }));
    }
  }

  function setRestAngles(cube, angle) {
    cube.style.setProperty('--rx', `${angle.x}deg`);
    cube.style.setProperty('--ry', `${angle.y}deg`);
    cube.style.setProperty('--rz', `${angle.z}deg`);
  }

  function setRollAngles(cube, from, to) {
    cube.style.setProperty('--from-x', `${from.x}deg`);
    cube.style.setProperty('--from-y', `${from.y}deg`);
    cube.style.setProperty('--from-z', `${from.z}deg`);
    cube.style.setProperty('--to-x', `${to.x}deg`);
    cube.style.setProperty('--to-y', `${to.y}deg`);
    cube.style.setProperty('--to-z', `${to.z}deg`);
  }

  function dieFace(value) {
    const face = document.createElement('span');
    face.className = `die-face face-${value}`;
    face.append(pipGrid(value));
    return face;
  }

  function createDie3d(index) {
    const die = document.createElement('button');
    die.type = 'button';
    die.className = 'die die-3d';
    const cube = document.createElement('span');
    cube.className = 'die-cube';
    if (state.animating && !state.game.held[index]) {
      die.classList.add('die-rolling');
      setRollAngles(cube, state.dieRollFrom[index], state.dieAngles[index]);
    } else {
      setRestAngles(cube, state.dieAngles[index]);
    }
    for (let value = 1; value <= 6; value += 1) cube.append(dieFace(value));
    die.append(cube);
    return die;
  }

  function createDieFlat(index) {
    const die = document.createElement('button');
    die.type = 'button';
    die.className = 'die die-flat';
    die.append(pipGrid(state.game.dice[index]));
    return die;
  }

  function createDieCanvas(index) {
    const die = document.createElement('button');
    die.type = 'button';
    die.className = 'die die-canvas';
    void index;
    return die;
  }

  function diceDisabled(game, index) {
    const humanTurn = game.players[game.active].kind === 'human';
    void index;
    return (
      !humanTurn ||
      state.animating ||
      game.rollsUsed === 0 ||
      game.rollsUsed >= 3 ||
      game.screen !== 'playing'
    );
  }

  function layoutDiceCanvas(canvas, buttons) {
    const view = state.diceView;
    if (!view) return;
    const canvasRect = canvas.getBoundingClientRect();
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    view.resize(canvasRect.width, canvasRect.height, dpr);
    view.setRects(
      buttons.map((button) => {
        const rect = button.getBoundingClientRect();
        return {
          x: rect.left - canvasRect.left,
          y: rect.top - canvasRect.top,
          width: rect.width,
          height: rect.height,
        };
      }),
    );
  }

  function paintDice(angles = state.dieAngles, lifts = state.diceLifts) {
    const view = state.diceView;
    const game = state.game;
    if (!view || !game) return;
    view.draw({
      values: game.dice,
      held: game.held,
      hovered: state.diceHover,
      dimmed: game.dice.map((_, index) => diceDisabled(game, index)),
      angles,
      lifts,
    });
  }

  function relayoutDice() {
    if (state.animating) return;
    const row = document.getElementById('dice-row');
    const canvas = row.querySelector('.dice-canvas');
    if (!canvas || !state.diceView) return;
    const buttons = Array.from(row.querySelectorAll('.die'));
    if (buttons.length !== 5) return;
    layoutDiceCanvas(canvas, buttons);
    paintDice();
  }

  if (typeof ResizeObserver === 'function') {
    const diceResizeObserver = new ResizeObserver(() => relayoutDice());
    diceResizeObserver.observe(document.getElementById('dice-row'));
  }
  window.addEventListener('resize', relayoutDice);

  function renderDice() {
    ensureDieAngles();
    const row = document.getElementById('dice-row');
    if (
      state.animating &&
      (row.querySelector('.die-rolling') || row.classList.contains('rolling'))
    ) {
      return;
    }
    row.innerHTML = '';
    row.classList.toggle('rolling', state.animating && state.diceMode === 'flat');
    row.classList.toggle('dice-canvas-mode', state.diceMode === 'canvas');
    state.diceHover = [false, false, false, false, false];
    const game = state.game;
    const buttons = [];
    let canvas = null;
    if (state.diceMode === 'canvas') {
      canvas = document.createElement('canvas');
      canvas.className = 'dice-canvas';
      canvas.setAttribute('aria-hidden', 'true');
      row.append(canvas);
    }
    for (let i = 0; i < 5; i += 1) {
      const die = state.diceMode === 'canvas'
        ? createDieCanvas(i)
        : state.diceMode === 'css3d'
          ? createDie3d(i)
          : createDieFlat(i);
      if (game.held[i]) die.classList.add('held');
      die.setAttribute('aria-pressed', String(Boolean(game.held[i])));
      die.setAttribute('aria-label', `${i + 1}: ${game.dice[i]}`);
      if (game.held[i]) {
        const label = document.createElement('span');
        label.className = 'held-label';
        label.textContent = t('held');
        die.append(label);
      }
      die.disabled = diceDisabled(game, i);
      die.addEventListener('click', () => {
        if (Game.toggleHold(game, i)) renderGame();
      });
      if (state.diceMode === 'canvas') {
        die.addEventListener('pointerenter', () => {
          if (diceDisabled(game, i)) return;
          state.diceHover[i] = true;
          paintDice();
        });
        die.addEventListener('pointerleave', () => {
          state.diceHover[i] = false;
          paintDice();
        });
      }
      row.append(die);
      buttons.push(die);
    }
    if (state.diceMode !== 'canvas') {
      state.diceView = null;
      return;
    }
    state.diceView = DiceCanvas.create(canvas);
    if (!state.diceView) {
      state.diceMode = SUPPORTS_3D ? 'css3d' : 'flat';
      renderDice();
      return;
    }
    layoutDiceCanvas(canvas, buttons);
    paintDice();
  }

  function signed(value) {
    if (value > 0) return `+${value}`;
    if (value < 0) return `${value}`;
    return '±0';
  }

  function appendRow(container, options) {
    const row = document.createElement('button');
    row.type = 'button';
    row.className = `score-row ${options.className || ''}`.trim();
    if (options.disabled) row.disabled = true;
    if (options.category !== undefined) row.dataset.category = String(options.category);
    if (options.onClick) row.addEventListener('click', options.onClick);

    const label = document.createElement('span');
    label.className = 'score-label';
    label.textContent = options.label;
    if (options.hint) {
      const hint = document.createElement('small');
      hint.textContent = options.hint;
      label.append(' ', hint);
    }

    const value = document.createElement('span');
    value.className = 'score-value';
    value.textContent = options.value;
    if (options.sub) {
      const sub = document.createElement('small');
      sub.textContent = options.sub;
      value.append(' ', sub);
    }

    row.append(label, value);
    container.append(row);
    return row;
  }

  function renderScorecard(card, options) {
    const container = options.container || document.getElementById('scorecard');
    container.innerHTML = '';
    const interactive = Boolean(options.interactive) && state.game.screen === 'playing';
    const selected = options.selected;
    const compact = Boolean(options.compact);
    const highlightCategory = options.highlightCategory === undefined
      ? null
      : options.highlightCategory;
    const preview = selected === null ? null : Game.previewSelection(state.game);
    const enterable = new Map();
    let best = new Set();
    if (options.rollsUsed > 0) {
      for (const entry of Rules.enterableValues(card, options.dice)) enterable.set(entry.category, entry.value);
      if (interactive) best = new Set(Rules.bestCategories(card, options.dice));
    }

    for (const cat of Rules.ALL) {
      const info = Rules.meta(cat);
      const filled = Rules.isFilled(card, cat);
      if (compact && filled && cat !== highlightCategory) continue;
      const value = Rules.get(card, cat);
      const isBest = best.has(cat);
      const isSelected = selected === cat;
      const previewValue = isSelected && preview ? preview.points : null;
      const displayValue = filled ? String(value) : isSelected ? String(previewValue) : enterable.has(cat) ? String(enterable.get(cat)) : '';

      let sub = '';
      if (isSelected && preview && preview.parDelta !== null) sub = signed(preview.parDelta);
      if (isSelected && preview) sub = sub ? `${sub} ${t('preview')}` : t('preview');
      if (isBest) sub = sub ? `${sub} ▸` : '▸';

      const classes = [];
      if (filled) classes.push('filled');
      if (!filled && enterable.has(cat) && enterable.get(cat) > 0) classes.push('enterable');
      if (isBest) classes.push('best');
      if (isSelected) classes.push('selected');

      appendRow(container, {
        label: t(info.labelKey),
        hint: info.hintKey ? t(info.hintKey) : '',
        value: displayValue,
        sub,
        category: cat,
        className: classes.join(' '),
        disabled: !interactive || filled,
        onClick: () => {
          if (Game.selectCategory(state.game, cat)) renderGame();
        },
      });
    }

    const upper = Rules.upperSum(card);
    if (compact) {
      const compactRow = appendRow(container, {
        label: t('total'),
        hint: `${t('upper_total')} ${upper}/63 · `,
        value: String(Rules.grandTotal(card)),
        className: 'summary-row total-row compact-summary',
        disabled: true,
      });
      const status = Rules.bonusStatus(card);
      const bonus = document.createElement('span');
      bonus.className = `bonus-status ${status < 0 ? 'negative' : 'positive'}`;
      bonus.textContent = `${t('bonus_status')} ${signed(status)}`;
      compactRow.querySelector('.score-label small').append(bonus);
    } else {
      appendRow(container, {
        label: t('upper_total'),
        hint: t('target_63'),
        value: String(upper),
        className: 'summary-row',
        disabled: true,
      });
      appendRow(container, {
        label: t('bonus_status'),
        value: signed(Rules.bonusStatus(card)),
        className: `summary-row ${Rules.bonusStatus(card) < 0 ? 'negative' : 'positive'}`,
        disabled: true,
      });
      appendRow(container, {
        label: t('bonus'),
        hint: t('at_63_35'),
        value: String(Rules.upperBonus(card)),
        className: 'summary-row',
        disabled: true,
      });
      appendRow(container, {
        label: t('upper_bonus'),
        value: String(Rules.upperTotalWithBonus(card)),
        className: 'summary-row',
        disabled: true,
      });
      appendRow(container, {
        label: t('lower_total'),
        value: String(Rules.lowerSum(card)),
        className: 'summary-row',
        disabled: true,
      });
      appendRow(container, {
        label: t('total'),
        hint: t('total_hint'),
        value: String(Rules.grandTotal(card)),
        className: 'summary-row total-row',
        disabled: true,
      });
    }
  }

  function setStatus() {
    const game = state.game;
    const player = game.players[game.active];
    const human = player.kind === 'human';
    const status = document.getElementById('game-status');
    const meta = document.getElementById('game-meta');
    meta.textContent = `${t('round', [game.round])} · ${game.rollsUsed > 0 ? t('roll', [game.rollsUsed]) : t('ready')}`;

    if (game.screen === 'gameover') {
      status.textContent = t('status_all_rounds');
    } else if (!human) {
      switch (game.phase) {
        case 'ai-wait-roll':
          status.textContent = t('status_ai_cup', [player.name]);
          break;
        case 'ai-thinking':
          if (state.aiEvent && state.aiEvent.type === 'rolled') {
            status.textContent = t('status_ai_rolling', [player.name, game.rollsUsed]);
          } else if (state.aiEvent && state.aiEvent.type === 'held') {
            const count = game.held.filter(Boolean).length;
            status.textContent = count > 0
              ? t('status_ai_holds', [player.name, count])
              : t('status_ai_reroll_all', [player.name]);
          } else {
            status.textContent = t('ai_thinking');
          }
          break;
        case 'ai-wait-hold': {
          const count = game.held.filter(Boolean).length;
          status.textContent = count > 0
            ? t('status_ai_holds', [player.name, count])
            : t('status_ai_reroll_all', [player.name]);
          break;
        }
        case 'ai-highlight': {
          if (game.selected === null) {
            status.textContent = t('ai_thinking');
            break;
          }
          const points = Rules.scoreCategory(
            game.dice,
            game.selected,
            Rules.kniffelScored50(player.card),
          );
          status.textContent = t('status_ai_scores', [
            player.name,
            points,
            t(Rules.meta(game.selected).labelKey),
          ]);
          break;
        }
        case 'ai-end': {
          const scored = game.lastScored;
          status.textContent = scored
            ? t('status_ai_scores', [
              player.name,
              scored.points,
              t(Rules.meta(scored.category).labelKey),
            ])
            : t('ai_playing', [player.name]);
          break;
        }
        default:
          status.textContent = t('ai_playing', [player.name]);
      }
    } else if (game.rollsUsed === 0) {
      status.textContent = t('status_your_turn', [player.name]);
    } else if (game.rollsUsed < 3) {
      status.textContent = t('status_roll_n', [game.rollsUsed]);
    } else {
      status.textContent = t('status_rolls_done');
    }
  }

  function setRollButton() {
    const game = state.game;
    const button = document.getElementById('roll-button');
    const player = game.players[game.active];
    const human = player.kind === 'human';
    button.disabled = true;
    if (game.screen !== 'playing') {
      button.textContent = t('game_over_label');
      return;
    }
    if (!human) {
      button.textContent = t('ai_playing', [player.name]);
      return;
    }
    if (state.animating) {
      button.textContent = t('roll_btn');
      return;
    }
    if (game.rollsUsed === 0) {
      button.textContent = t('roll_btn');
      button.disabled = false;
    } else if (game.rollsUsed >= 3) {
      button.textContent = t('select_category');
    } else if (Game.allHeld(game)) {
      button.textContent = t('all_held');
    } else {
      button.textContent = t('reroll_left', [3 - game.rollsUsed]);
      button.disabled = false;
    }
  }

  function renderSummary() {
    const game = state.game;
    const card = game.players[game.active].card;
    const summary = document.getElementById('game-summary');
    summary.innerHTML = '';
    const upper = document.createElement('span');
    upper.textContent = `${t('summary_upper')} ${Rules.upperSum(card)}/63`;
    const bonus = document.createElement('span');
    const status = Rules.bonusStatus(card);
    bonus.textContent = `${t('summary_bonus')} ${signed(status)}`;
    bonus.className = status < 0 ? 'negative' : 'positive';
    const total = document.createElement('strong');
    total.textContent = `${t('summary_total')} ${Rules.grandTotal(card)}`;
    summary.append(upper, bonus, total);
  }

  function renderConfirmBar() {
    const bar = document.getElementById('confirm-bar');
    const game = state.game;
    const human = game.players[game.active].kind === 'human';
    const preview = !state.animating && human ? Game.previewSelection(game) : null;
    const suggestion = !state.animating && human
      ? Game.suggestedCategory(game)
      : null;
    const showSuggestion = suggestion !== null && preview === null;

    if (!preview && suggestion === null) {
      bar.classList.add('hidden');
      return;
    }

    bar.classList.remove('hidden');
    document.getElementById('confirm-actions').classList.toggle('hidden', !preview);

    if (preview) {
      const confirm = document.getElementById('confirm-score');
      confirm.textContent = preview.points === 0
        ? t('strike')
        : t('enter_score', [preview.points]);
      confirm.disabled = false;
    }

    const suggestionButton = document.getElementById('suggest-score');
    suggestionButton.classList.toggle('hidden', !showSuggestion);
    suggestionButton.disabled = !showSuggestion;
    if (showSuggestion) {
      suggestionButton.textContent = t('enter_suggestion', [t(Rules.meta(suggestion).labelKey)]);
    }
  }

  function renderPlayerStrip() {
    const strip = document.getElementById('player-strip');
    const activeChanged = state.lastPlayerStripActive !== state.game.active;
    state.lastPlayerStripActive = state.game.active;
    strip.innerHTML = '';
    state.game.players.forEach((entry, index) => {
      const chip = document.createElement('button');
      chip.type = 'button';
      chip.className = 'player-chip';
      if (index === state.game.active) chip.classList.add('active');
      const name = document.createElement('span');
      name.textContent = entry.name;
      const total = document.createElement('strong');
      total.textContent = String(Game.playerTotal(state.game, index));
      chip.append(name, total);
      if (index === state.game.active) {
        const turn = document.createElement('small');
        turn.textContent = t('active');
        chip.append(turn);
        chip.setAttribute('aria-current', 'true');
      } else {
        chip.addEventListener('click', () => openPeek(index));
      }
      strip.append(chip);
    });

    if (activeChanged) {
      const chip = strip.querySelector('.player-chip.active');
      if (chip) {
        const chipRect = chip.getBoundingClientRect();
        const stripRect = strip.getBoundingClientRect();
        const margin = 6;
        if (chipRect.left < stripRect.left + margin) {
          strip.scrollLeft -= stripRect.left + margin - chipRect.left;
        } else if (chipRect.right > stripRect.right - margin) {
          strip.scrollLeft += chipRect.right - (stripRect.right - margin);
        }
      }
    }
  }

  function renderSheetHeaders() {
    const game = state.game;
    const active = game.players[game.active];
    document.getElementById('active-sheet-name').textContent = active.name;
    document.getElementById('active-sheet-total').textContent = String(Game.playerTotal(game, game.active));
    document.getElementById('active-sheet-badge').textContent = t('active');
    document.getElementById('compact-toggle').checked = state.compact;

    const index = Game.secondaryPlayerIndex(game);
    const panel = document.getElementById('secondary-sheet');
    const sheets = document.querySelector('.game-sheets');
    sheets.classList.toggle('single', index === null);
    if (index === null) {
      panel.classList.add('hidden');
      return;
    }
    panel.classList.remove('hidden');
    document.getElementById('secondary-sheet-name').textContent = game.players[index].name;
    document.getElementById('secondary-sheet-total').textContent = String(Game.playerTotal(game, index));
  }

  function renderSecondarySheet() {
    const index = Game.secondaryPlayerIndex(state.game);
    if (index === null) return;
    renderScorecard(state.game.players[index].card, {
      container: document.getElementById('secondary-scorecard'),
      interactive: false,
      dice: state.game.dice,
      rollsUsed: 0,
      selected: null,
      compact: false,
    });
  }

  function updateSheetSwap() {
    const game = state.game;
    const previous = state.lastRenderedActive;
    state.lastRenderedActive = game.active;
    if (previous === null || previous === game.active) return false;
    if (!window.matchMedia || !window.matchMedia('(min-width: 760px)').matches) return false;
    if (Game.secondaryPlayerIndex(game) === null) return false;
    return !prefersReducedMotion();
  }

  function triggerSheetSwap() {
    const sheets = document.querySelector('.game-sheets');
    if (!sheets) return;
    sheets.classList.remove('swapping');
    void sheets.offsetWidth;
    sheets.classList.add('swapping');
    window.clearTimeout(state.sheetSwapTimer);
    state.sheetSwapTimer = window.setTimeout(() => {
      sheets.classList.remove('swapping');
    }, 360);
  }

  function renderGame() {
    const game = state.game;
    if (!game) return;
    const swapping = updateSheetSwap();
    applyStaticTranslations();
    if (game.screen === 'gameover') {
      renderGameOver();
      return;
    }
    showScreen('game-screen');
    renderPlayerStrip();
    renderSheetHeaders();
    setStatus();
    renderDice();
    setRollButton();
    const player = game.players[game.active];
    const computerEntry = player.kind === 'computer'
      && game.phase === 'ai-end'
      && game.lastScored
      ? game.lastScored.category
      : null;
    renderScorecard(player.card, {
      interactive: player.kind === 'human' && !state.animating,
      dice: game.dice,
      rollsUsed: state.animating ? 0 : game.rollsUsed,
      selected: state.animating ? null : game.selected,
      compact: state.compact,
      highlightCategory: computerEntry,
    });
    renderSecondarySheet();
    renderSummary();
    renderConfirmBar();
    scrollCategoryIntoView();
    if (swapping) triggerSheetSwap();
  }

  function currentFocusCategory() {
    const game = state.game;
    if (!game) return null;
    if (game.selected !== null) return game.selected;
    const player = game.players[game.active];
    if (player.kind === 'computer' && game.phase === 'ai-end' && game.lastScored) {
      return game.lastScored.category;
    }
    return null;
  }

  function scrollRowIntoView(category) {
    if (category === null || category === undefined) return;
    const container = document.getElementById('scorecard');
    const row = container.querySelector(`.score-row[data-category="${category}"]`);
    if (!row) return;

    const containerRect = container.getBoundingClientRect();
    const rowRect = row.getBoundingClientRect();
    const margin = 8;
    const fullyVisible =
      rowRect.top >= containerRect.top + margin &&
      rowRect.bottom <= containerRect.bottom - margin;
    if (fullyVisible) return;

    const reduced = prefersReducedMotion();
    row.scrollIntoView({ block: 'center', behavior: reduced ? 'auto' : 'smooth' });
  }

  function scrollCategoryIntoView() {
    if (state.scrollToCategory === null) return;
    const category = state.scrollToCategory;
    state.scrollToCategory = null;
    scrollRowIntoView(category);
  }

  function renderGameOver() {
    applyStaticTranslations();
    showScreen('gameover-screen');
    const players = state.game.players;
    const ranked = players
      .map((player, index) => ({
        player,
        total: Game.playerTotal(state.game, index),
      }))
      .sort((a, b) => b.total - a.total);
    const top = ranked[0].total;
    const winners = ranked.filter((entry) => entry.total === top);

    const firstEntry = !state.highscoresRecorded;
    if (firstEntry) {
      const results = players.map((player, index) => ({
        name: player.name,
        kind: player.kind,
        score: Game.playerTotal(state.game, index),
      }));
      Storage.recordGame(store, results, Storage.localDateString());
      state.highscoresRecorded = true;
      if (Game.shouldCelebrate(players)) confetti.trigger();
      else confetti.stop();
    }

    const content = document.getElementById('gameover-content');
    content.innerHTML = '';
    const headline = document.createElement('p');
    headline.className = 'gameover-winner';
    if (players.length === 1) headline.textContent = t('game_over_solo', [top]);
    else if (winners.length > 1) headline.textContent = t('tie', [top]);
    else headline.textContent = t('winner', [winners[0].player.name]);
    content.append(headline);

    const list = document.createElement('ol');
    list.className = 'ranking';
    for (const entry of ranked) {
      const row = document.createElement('li');
      const name = document.createElement('span');
      name.className = 'ranking-name';
      name.textContent = entry.player.name;
      const kind = document.createElement('small');
      kind.textContent = t(entry.player.kind);
      name.append(' ', kind);
      const score = document.createElement('strong');
      score.textContent = String(entry.total);
      row.append(name, score);
      list.append(row);
    }
    content.append(list);
  }

  function renderHighscores() {
    const entries = Storage.loadHighscores(store);
    const kind = state.highscoreTab === 'all' ? null : state.highscoreTab;
    const top = Storage.topEntries(entries, kind, 10);
    for (const tab of document.querySelectorAll('.highscore-tab')) {
      tab.setAttribute('aria-pressed', String(tab.dataset.tab === state.highscoreTab));
    }
    const content = document.getElementById('highscores-content');
    content.innerHTML = '';
    if (top.length === 0) {
      const empty = document.createElement('p');
      empty.className = 'muted';
      empty.textContent = t('hs_empty');
      content.append(empty);
      return;
    }
    const table = document.createElement('div');
    table.className = 'highscore-table';
    const header = document.createElement('div');
    header.className = 'highscore-row highscore-head';
    for (const key of ['hs_name', 'hs_points', 'hs_date']) {
      const cell = document.createElement('span');
      cell.textContent = t(key);
      header.append(cell);
    }
    table.append(header);
    top.forEach((entry, index) => {
      const row = document.createElement('div');
      row.className = 'highscore-row';
      const name = document.createElement('span');
      name.textContent = `${index + 1}. ${entry.name}`;
      const score = document.createElement('strong');
      score.textContent = String(entry.score);
      const date = document.createElement('span');
      date.textContent = entry.date;
      row.append(name, score, date);
      table.append(row);
    });
    content.append(table);
  }

  function finishRoll(token, autoScroll) {
    if (token !== state.rollToken) return;
    const game = state.game;
    state.animating = false;
    state.diceLifts = [0, 0, 0, 0, 0];
    if (state.diceMode !== 'flat') state.dieAngles = state.dieTargets.map((angle) => ({ ...angle }));
    state.scrollToCategory = autoScroll && game ? Game.autoScrollCategory(game) : null;
    renderGame();
    if (state.pendingAiEvent) {
      const event = state.pendingAiEvent;
      state.pendingAiEvent = null;
      handleAiEvent(event);
    }
  }

  function animateRoll(options) {
    const game = state.game;
    if (!game) return;
    ensureDieAngles();
    const token = ++state.rollToken;
    const autoScroll = Boolean(options && options.autoScroll);
    const reduced = prefersReducedMotion();
    const from = state.dieAngles.map((angle) => ({ ...angle }));
    const rolling = state.dieAngles.map((angle) => ({ ...angle }));
    const targets = state.dieAngles.map((angle) => ({ ...angle }));

    if (state.diceMode !== 'flat') {
      for (let i = 0; i < 5; i += 1) {
        if (game.held[i]) continue;
        const roll = Dice.rollTo(from[i], game.dice[i], i, Math.random);
        rolling[i] = roll.to;
        targets[i] = roll.target;
      }
      state.dieRollFrom = from;
      state.dieTargets = targets;
    }

    if (reduced) {
      state.dieAngles = targets.map((angle) => ({ ...angle }));
      state.diceLifts = [0, 0, 0, 0, 0];
      state.animating = false;
      state.scrollToCategory = autoScroll ? Game.autoScrollCategory(game) : null;
      renderGame();
      return;
    }

    if (state.diceMode === 'canvas') {
      state.dieAngles = from.map((angle) => ({ ...angle }));
      state.diceLifts = [0, 0, 0, 0, 0];
      state.animating = true;
      renderGame();
      const started = performance.now();
      const step = (now) => {
        if (token !== state.rollToken) return;
        const t = Math.min(1, (now - started) / 800);
        const angles = from.map((angle, i) => (
          game.held[i] ? angle : DiceCanvas.interpolateAngles(angle, rolling[i], t)
        ));
        const lifts = game.held.map((held, i) => (
          held ? 0 : DiceCanvas.bounceHeight(t) * 0.35
        ));
        paintDice(angles, lifts);
        if (t < 1) {
          window.requestAnimationFrame(step);
          return;
        }
        finishRoll(token, autoScroll);
      };
      window.requestAnimationFrame(step);
      return;
    }

    state.dieAngles = rolling.map((angle) => ({ ...angle }));
    state.animating = true;
    renderGame();
    window.setTimeout(
      () => finishRoll(token, autoScroll),
      state.diceMode === 'css3d' ? 800 : 300,
    );
  }

  function handleAiEvent(event) {
    state.aiEvent = event;
    if (event.type === 'rolled') {
      animateRoll({ autoScroll: false });
      return;
    }
    if (event.type === 'committed') {
      if (event.gameOver) {
        renderGameOver();
        return;
      }
      state.scrollToCategory = event.category;
    }
    renderGame();
  }

  document.getElementById('player-count').addEventListener('change', (event) => {
    state.setup.playerCount = Number(event.target.value);
    persistSetup();
    renderSetup();
  });
  document.getElementById('language-button').addEventListener('click', () => openOverlay('language-sheet'));
  document.getElementById('menu-button').addEventListener('click', () => openOverlay('menu-sheet'));
  document.getElementById('menu-rules').addEventListener('click', () => openOverlay('rules-sheet'));
  document.getElementById('menu-language').addEventListener('click', () => openOverlay('language-sheet'));
  document.getElementById('menu-highscores').addEventListener('click', () => openOverlay('highscores-sheet'));
  document.getElementById('menu-new-game').addEventListener('click', () => openOverlay('confirm-sheet'));
  document.getElementById('confirm-new-game').addEventListener('click', () => {
    closeOverlay();
    state.game = null;
    resetDiceAnimation();
    state.aiEvent = null;
    renderSetup();
  });
  for (const button of document.querySelectorAll('.sheet-close')) {
    button.addEventListener('click', closeOverlay);
  }
  for (const overlay of document.querySelectorAll('.overlay')) {
    overlay.addEventListener('click', (event) => {
      if (event.target === overlay) closeOverlay();
    });
  }
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && state.overlay) closeOverlay();
  });
  window.addEventListener('resize', () => confetti.resize());
  document.getElementById('start-button').addEventListener('click', startGame);
  document.getElementById('compact-toggle').addEventListener('change', (event) => {
    state.compact = event.target.checked;
    persistSetup();
    const focus = currentFocusCategory();
    renderGame();
    if (focus === null) {
      document.getElementById('scorecard').scrollTop = 0;
    } else {
      scrollRowIntoView(focus);
    }
  });
  document.getElementById('setup-highscores-button').addEventListener('click', () => openOverlay('highscores-sheet'));
  document.getElementById('gameover-highscores').addEventListener('click', () => openOverlay('highscores-sheet'));
  document.getElementById('inspect-board').addEventListener('click', () => openPeek(0));
  document.getElementById('new-selection').addEventListener('click', () => {
    confetti.stop();
    state.game = null;
    resetDiceAnimation();
    state.aiEvent = null;
    state.highscoresRecorded = false;
    renderSetup();
  });
  document.getElementById('play-again').addEventListener('click', () => {
    if (!state.game) return;
    const players = state.game.players.map((player) => ({ name: player.name, kind: player.kind }));
    state.game = Game.createGame({ players });
    resetDiceAnimation();
    state.aiEvent = null;
    state.highscoresRecorded = false;
    state.scrollToCategory = null;
    state.lastRenderedActive = null;
    confetti.stop();
    showScreen('game-screen');
    renderGame();
  });
  for (const tab of document.querySelectorAll('.highscore-tab')) {
    tab.addEventListener('click', () => {
      state.highscoreTab = tab.dataset.tab;
      renderHighscores();
    });
  }
  document.getElementById('roll-button').addEventListener('click', () => {
    if (!state.game || !Game.canRoll(state.game)) return;
    if (!Game.rollUnheld(state.game)) return;
    animateRoll({ autoScroll: true });
  });
  document.getElementById('confirm-score').addEventListener('click', () => {
    if (!state.game) return;
    const result = Game.commitSelected(state.game);
    if (result.gameOver) {
      renderGameOver();
      return;
    }
    renderGame();
  });
  document.getElementById('suggest-score').addEventListener('click', () => {
    if (!state.game) return;
    const suggestion = Game.suggestedCategory(state.game);
    if (suggestion === null) return;
    if (!Game.selectCategory(state.game, suggestion)) return;
    const result = Game.commitSelected(state.game);
    if (result.gameOver) {
      renderGameOver();
      return;
    }
    renderGame();
  });
  document.getElementById('cancel-score').addEventListener('click', () => {
    if (!state.game) return;
    state.game.selected = null;
    renderGame();
  });

  let lastFrame = performance.now();
  function frame(now) {
    const dt = Math.min(0.25, (now - lastFrame) / 1000);
    lastFrame = now;
    if (state.game && !state.overlay && state.game.screen === 'playing') {
      const event = Game.tickAI(state.game, dt);
      if (event) {
        if (state.animating) state.pendingAiEvent = event;
        else handleAiEvent(event);
      }
    }
    requestAnimationFrame(frame);
  }

  renderSetup();
  requestAnimationFrame(frame);

  if ('serviceWorker' in navigator && (location.protocol === 'http:' || location.protocol === 'https:')) {
    navigator.serviceWorker.register('sw.js').catch(() => {});
  }
})();
