const test = require('node:test');
const assert = require('node:assert/strict');
const { check, line, matches } = require('../assets/shortcuts.js');
const data = require('../content/tools/omarchy-shortcuts.json');

const used = Object.fromEntries(data.rows.flatMap(row => row.binds.map(bind => [bind.chord, { bind: [bind.chord, bind.spelled, bind.does], app: row.app }])));
const ask = (held, key, label = key.toUpperCase(), spelled = label) => {
  const match = used[[...held, key].join('+')] || {};
  return check(held, key, label, spelled, match.bind, match.app);
};
const text = (result, ...rest) => line(result, ...rest).text;

test('a taken combination is replaced using the spelling Omarchy uses', () => {
  const maps = ask(['super', 'shift'], 's');
  assert.equal(maps.state, 'taken');
  assert.equal(maps.does, 'Google Maps');
  assert.equal(text(maps, 'command', 'Screenshot', 'omarchy-capture-screenshot'), 'o.rebind("SUPER + SHIFT + S", "Screenshot", "omarchy-capture-screenshot")');
  assert.equal(text(ask(['super'], '1', '1', 'code:10'), 'tui', 'Lazygit', 'lazygit'), 'o.rebind("SUPER + code:10", "Lazygit", { tui = "lazygit" })');
  assert.equal(text(ask(['super', 'shift', 'alt'], 'f'), 'off', '', ''), 'hl.unbind("SUPER + ALT + SHIFT + F")');
});

test('a free combination is added, and there is nothing to turn off', () => {
  const free = ask(['super', 'shift'], 'l');
  assert.equal(free.state, 'free');
  assert.equal(text(free, 'webapp', 'Linear', 'linear.app'), 'o.bind("SUPER + SHIFT + L", "Linear", { webapp = "https://linear.app" })');
  assert.ok(line(free, 'off', '', '').error);
});

test('combinations that would break typing or do nothing are refused', () => {
  for (const [held, key] of [[[], 'a'], [['shift'], 'a'], [['shift'], '1'], [['ctrl', 'alt'], 'f2'], [['super', 'ctrl', 'alt'], 'f3']]) {
    const result = ask(held, key);
    assert.equal(result.state, 'unusable');
    assert.ok(result.why && line(result, 'command', 'x', 'x').error);
  }
  assert.equal(ask([], 'f5').state, 'free');
  assert.equal(ask(['shift', 'ctrl', 'alt'], 'f3').state, 'free');
  assert.ok(ask(['ctrl'], 's').shared && ask(['ctrl'], 's').note.includes('to save'));
});

test('keys used outside the shortcut files come with a warning', () => {
  const dictation = ask(['alt'], 'space', 'Space', 'SPACE');
  assert.ok(dictation.note.includes('Dictation'));
  assert.equal(text(dictation, 'launch', 'Files', 'nautilus'), 'o.rebind("ALT + SPACE", "Files", { launch = "nautilus" })');
  assert.ok(ask(['ctrl'], 'space').note.includes('Tmux'));
  assert.ok(ask(['shift', 'alt'], 'l').note.includes('browser'));
  assert.ok(ask(['super'], 'slash').note.includes('US keyboard'));
});

test('search understands ranges and the names people use for keys', () => {
  const found = query => data.rows.flatMap(row => row.binds.filter(bind => matches([bind.chord, bind.spelled, bind.does], row.binds.length > 1 ? '' : row.label, query)).map(bind => bind.chord));
  assert.ok(found('Super + 3').includes('super+3'));
  assert.deepEqual(found('workspace 4').sort(), ['super+4', 'super+shift+4', 'super+shift+alt+4'].sort());
  assert.ok(found('super enter').includes('super+return'));
  assert.ok(found('control c').includes('super+ctrl+c'));
  assert.ok(found('super ,').includes('super+comma'));
  assert.ok(found('screenshot,').includes('print'));
  for (const query of ['backtick', 'comma', 'slash', 'wifi', 'spotify', '1password', 'fullscreen', 'emoji']) assert.ok(found(query).length, query);
  assert.deepEqual(found('zzz'), []);
  assert.ok(found('').length > 200);
});

test('awkward input stays inside its quotes or asks for a fix', () => {
  const free = ask(['super'], 'b');
  assert.equal(text(free, 'command', ' Say "hi" ', 'echo "a\\b"'), 'o.bind("SUPER + B", "Say \\"hi\\"", "echo \\"a\\\\b\\"")');
  assert.equal(text(free, 'launch', '', 'joplin-desktop'), 'o.bind("SUPER + B", "joplin-desktop", { launch = "joplin-desktop" })');
  assert.equal(text(free, 'tui', 'Top', 'htop -d 5'), 'o.bind("SUPER + B", "Top", "omarchy-launch-tui htop -d 5")');
  assert.equal(text(free, 'tui', 'Mine', '~/bin/foo'), 'o.bind("SUPER + B", "Mine", "omarchy-launch-tui ~/bin/foo")');
  assert.equal(text(free, 'webapp', 'Dev', 'localhost:3000'), 'o.bind("SUPER + B", "Dev", { webapp = "http://localhost:3000" })');
  for (const value of ['', '   ']) assert.ok(line(free, 'command', 'x', value).error);
  for (const value of ['', 'two words', 'javascript:alert(1)', 'mailto:a@b.c', 'https://']) assert.ok(line(free, 'webapp', 'x', value).error, value);
});
