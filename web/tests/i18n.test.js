const assert = require('node:assert/strict');
const test = require('node:test');
const I18n = require('../js/i18n.js');

test('all languages have exactly the same keys', () => {
  const reference = Object.keys(I18n.STRINGS.de).sort();
  for (const lang of I18n.LANGS) {
    assert.deepEqual(Object.keys(I18n.STRINGS[lang]).sort(), reference);
  }
});

test('placeholder counts match across languages', () => {
  for (const key of Object.keys(I18n.STRINGS.de)) {
    const expected = (I18n.STRINGS.de[key].match(/\{\}/g) || []).length;
    for (const lang of I18n.LANGS) {
      const actual = (I18n.STRINGS[lang][key].match(/\{\}/g) || []).length;
      assert.equal(actual, expected, `${lang}.${key}`);
    }
  }
});

test('detectLang prefers a saved valid language', () => {
  assert.equal(I18n.detectLang(['en-US'], 'de'), 'de');
  assert.equal(I18n.detectLang(['fr-FR'], 'not-a-language'), 'fr');
  assert.equal(I18n.detectLang(['pt-BR', 'en-US'], null), 'pt');
  assert.equal(I18n.detectLang(['ja-JP'], null), 'en');
});

test('t replaces placeholders in order and returns the key when missing', () => {
  assert.equal(I18n.t('de', 'bonus_progress', [26]), '26/63 Pkt. (ab 63: +35)');
  assert.equal(I18n.t('en', 'missing_key'), 'missing_key');
});

test('default player names follow kind, slot and language', () => {
  assert.equal(I18n.defaultPlayerName('de', 'human', 0), 'Spieler 1');
  assert.equal(I18n.defaultPlayerName('de', 'computer', 1), 'Computer 2');
  assert.equal(I18n.defaultPlayerName('fr', 'human', 2), 'Joueur 3');
});

test('suggestion labels take the category name', () => {
  assert.equal(
    I18n.t('de', 'enter_suggestion', ['Kleine Straße']),
    'Kleine Straße eintragen',
  );
  assert.equal(
    I18n.t('en', 'enter_suggestion', ['Small straight']),
    'Enter Small straight',
  );
});

test('unused suggestion fallback label is gone', () => {
  for (const lang of I18n.LANGS) {
    assert.equal(I18n.hasKey(lang, 'enter_suggestion_none'), false);
  }
});

test('compact and homescreen labels are localized', () => {
  assert.equal(I18n.t('de', 'compact_label'), 'Kompakt');
  assert.equal(I18n.t('en', 'compact_label'), 'Compact');
  assert.match(I18n.t('de', 'homescreen_tip'), /Home-Bildschirm/);
  assert.match(I18n.t('en', 'homescreen_tip'), /Home Screen/);
});

test('game screen labels are localized', () => {
  assert.equal(I18n.t('de', 'strike'), 'Streichen');
  assert.equal(I18n.t('en', 'strike'), 'Cross out');
  assert.equal(I18n.t('de', 'summary_upper'), 'Oben');
  assert.equal(I18n.t('de', 'summary_bonus'), 'Bonus');
  assert.equal(I18n.t('de', 'summary_total'), 'Gesamt');
});
