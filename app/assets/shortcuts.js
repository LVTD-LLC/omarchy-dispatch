// The shortcut checker on /tools/omarchy-shortcuts. Everything runs in the page; nothing is sent.
(function () {
    var MODS = [['super', 'Super'], ['shift', 'Shift'], ['ctrl', 'Ctrl'], ['alt', 'Alt']];
    // Keys that can work with nothing held. The rest type, edit or move around in every app.
    var ALONE_OK = /^(f\d+|print|insert|home|end|page_up|page_down)$/;
    var ACTIONS = {
        command: { label: 'Command', name: 'Screenshot', value: 'omarchy-capture-screenshot' },
        webapp: { label: 'Web address', name: 'Wikipedia', value: 'https://www.wikipedia.org' },
        launch: { label: 'Command that starts the app', name: 'Obsidian', value: 'obsidian' },
        tui: { label: 'Command that starts it', name: 'Lazygit', value: 'lazygit' },
        off: {}
    };

    // Things the shortcut files alone don't show.
    var SPECIAL = {
        'alt+space': { rebind: true, note: 'Dictation uses it once you set that up. This line takes it over either way.' },
        'ctrl+space': { note: 'Tmux and Herdr start their own shortcuts with this key. Replacing it would stop those.' },
        'shift+alt+l': { note: "In Omarchy's browser it copies the page address, and the browser would stop getting it." },
        'shift+alt+d': { note: "In Omarchy's browser it downloads a video, and the browser would stop getting it." }
    };
    var FAMILIAR = { a: 'select all', c: 'copy', f: 'search', n: 'open a new window', p: 'print', s: 'save', t: 'open a new tab', v: 'paste', w: 'close a tab', x: 'cut', z: 'undo' };
    // Keys that sit somewhere else, or need Shift, on many keyboards outside the US.
    var US_ONLY = /^(slash|period|semicolon|apostrophe|backslash)$/;

    function quote(text) {
        return '"' + text.replace(/[\u0000-\u001f\u007f]/g, ' ').replace(/\\/g, '\\\\').replace(/"/g, '\\"') + '"';
    }

    /** `held` is a list of modifier names. `used` is [chord, spelling, description] or undefined. */
    function check(held, key, keyLabel, spelled, used, isApp) {
        var chosen = MODS.filter(function (mod) { return held.indexOf(mod[0]) !== -1; });
        var result = {
            keys: used ? used[1] : chosen.map(function (mod) { return mod[0].toUpperCase(); }).concat(spelled).join(' + '),
            label: chosen.map(function (mod) { return mod[1]; }).concat(keyLabel).join(' + '),
            state: used ? 'taken' : 'free', note: ''
        };
        var holds = function (name) { return held.indexOf(name) !== -1; };
        var notes = [];
        var special = SPECIAL[held.concat(key).join('+')];
        if (used) {
            result.does = used[2];
            if (isApp) notes.push('If you used Remove > Preinstalls in the Omarchy menu, this one is already free. The line below works either way.');
        } else if (!holds('super') && !holds('ctrl') && !holds('alt') && !ALONE_OK.test(key)) {
            result.state = 'unusable';
            result.why = 'You would lose ' + result.label + ' in every app. Hold Super as well.';
        } else if (holds('ctrl') && holds('alt') && !holds('shift') && /^f\d+$/.test(key)) {
            result.state = 'unusable';
            result.why = 'Linux uses Ctrl + Alt with this key to switch to a text screen, so your shortcut would never run.';
        } else if (!holds('super')) {
            result.shared = true;
            if (!special) {
                notes.push((held.length === 1 && holds('ctrl') && FAMILIAR[key] ? 'Most apps use it to ' + FAMILIAR[key] + ', and they' : 'Any app that uses it') + ' would stop getting it. Adding Super is safer.');
            }
        }
        if (special) {
            notes.push(special.note);
            result.rebind = special.rebind;
        }
        if (US_ONLY.test(key) && result.state !== 'unusable') notes.push('This is for a US keyboard. On others, look the key up with Super + K first.');
        result.note = notes.join(' ');
        return result;
    }

    /** The line for bindings.lua, or a message saying what is missing. */
    function line(result, action, name, value) {
        if (result.state === 'unusable') return { error: 'Pick another combination to get the line.' };
        if (action === 'off') {
            return result.state === 'taken' ? { text: 'hl.unbind(' + quote(result.keys) + ')' } : { error: 'Nothing to turn off. Omarchy leaves this one alone.' };
        }
        name = name.trim();
        value = value.trim();
        if (!value) return { error: action === 'webapp' ? 'Type a web address first.' : 'Type a command first.' };
        var target;
        if (action === 'webapp') {
            // A server on your own computer or network rarely has https.
            if (!/^[a-z][a-z0-9+.-]*:\/\//i.test(value)) value = (/^(localhost|\d+(\.\d+){3})(:|\/|$)/i.test(value) ? 'http://' : 'https://') + value;
            var valid = !/\s/.test(value);
            try {
                var url = new URL(value);
                valid = valid && /^https?:$/.test(url.protocol) && !url.username;
            } catch (error) { valid = false; }
            if (!valid) return { error: 'That is not a web address. It should look like https://example.com.' };
            target = '{ webapp = ' + quote(value) + ' }';
        } else if (action === 'launch') {
            target = '{ launch = ' + quote(value) + ' }';
        } else if (action === 'tui') {
            // Omarchy quotes the short form as one program name, so options, ~ and $ need the longer one.
            target = /[^\w./+-]/.test(value) ? quote('omarchy-launch-tui ' + value) : '{ tui = ' + quote(value) + ' }';
        } else {
            target = quote(value);
        }
        return { text: (result.state === 'taken' || result.rebind ? 'o.rebind(' : 'o.bind(') + [quote(result.keys), quote(name || value), target].join(', ') + ')' };
    }

    var ALIASES = {
        control: 'ctrl', enter: 'return', esc: 'escape', del: 'delete', backtick: 'grave', equals: 'equal', printscreen: 'print',
        ',': 'comma', '.': 'period', '/': 'slash', '-': 'minus', '=': 'equal', '`': 'grave', '[': 'bracketleft', ']': 'bracketright',
        wifi: 'network', 'wi-fi': 'network', spotify: 'music', '1password': 'passwords', fullscreen: 'full screen', lockscreen: 'lock'
    };

    /** Whether one shortcut, as [chord, spelling, description], fits what was typed in the search box. */
    function matches(bind, label, query) {
        var parts = bind[0].split('+').concat(label.toLowerCase().split(/[\s+]+/), bind[2].toLowerCase().split(/[\s,()/]+/));
        var does = bind[2].toLowerCase();
        return query.toLowerCase().split(/[\s+]+/).map(function (word) {
            word = word.length > 1 ? word.replace(/,+$/, '') : word;
            return Object.prototype.hasOwnProperty.call(ALIASES, word) ? ALIASES[word] : word;
        }).filter(Boolean).every(function (word) {
            // One letter or digit means that key, not every word containing it.
            if (word.length === 1) return bind[0].split('+').indexOf(word) !== -1;
            return does.indexOf(word) !== -1 || parts.some(function (part) { return part.indexOf(word) === 0; });
        });
    }

    if (typeof module !== 'undefined') {
        module.exports = { check: check, line: line, matches: matches };
        return;
    }

    var form = document.querySelector('[data-shortcut-checker]');
    if (!form) return;
    var find = function (selector) { return form.querySelector(selector); };
    var rows = Array.prototype.slice.call(document.querySelectorAll('[data-binds]'));
    var binds = {};
    rows.forEach(function (row) {
        JSON.parse(row.dataset.binds).forEach(function (bind) { binds[bind[0]] = { used: bind, app: row.hasAttribute('data-app') }; });
    });
    var copy = find('[data-copy]'), output = find('[data-line]'), current = {}, action = 'command';

    function say(element, text) {
        if (element.textContent !== text) element.textContent = text;
    }

    function update() {
        var held = MODS.map(function (mod) { return mod[0]; }).filter(function (name) { return form.elements[name].checked; });
        var option = form.elements.key.selectedOptions[0];
        var match = binds[held.concat(option.value).join('+')] || {};
        var result = check(held, option.value, option.textContent, option.dataset.spelled, match.used, match.app);
        var verdict = find('[data-verdict]');
        var word = { taken: 'Taken.', free: result.shared ? 'Free in Omarchy, but maybe not in your apps.' : 'Free.', unusable: 'Not a good one.' }[result.state];
        var rest = result.state === 'taken' ? result.label + ' does this now: ' + result.does + '.'
            : result.state === 'free' ? 'Omarchy has nothing on ' + result.label + '.' : result.why;
        // Leave it alone while the reader types a name, so screen readers don't repeat it.
        if (verdict.textContent !== word + ' ' + rest) {
            var strong = document.createElement('strong');
            strong.textContent = word;
            verdict.replaceChildren(strong, ' ' + rest);
        }
        say(find('[data-note]'), result.note);
        current = line(result, action, form.elements.name.value, form.elements.value.value);
        current.taken = result.state === 'taken';
        output.textContent = current.text || current.error;
        output.parentNode.classList.toggle('is-message', !current.text);
        copy.disabled = !current.text;
        copy.textContent = 'Copy line';
        say(find('[data-said]'), current.error || '');
    }

    function changeAction() {
        var before = ACTIONS[action], next = ACTIONS[form.elements.action.value];
        action = form.elements.action.value;
        form.querySelectorAll('[data-field]').forEach(function (field) { field.hidden = action === 'off'; });
        if (next.label) {
            find('[data-value-label]').textContent = next.label;
            // Swap the example, but keep anything the reader typed.
            ['name', 'value'].forEach(function (field) {
                var input = form.elements[field], example = (before[field] || form.dataset[field] || '');
                if (!input.value.trim() || input.value === example) input.value = next[field];
                form.dataset[field] = next[field];
            });
        }
    }

    form.addEventListener('submit', function (event) { event.preventDefault(); });
    form.addEventListener('input', function (event) {
        if (event.target.name === 'action') changeAction();
        update();
    });
    copy.addEventListener('click', function () {
        if (!current.text) return;
        var done = function () {
            copy.textContent = 'Copied';
            say(find('[data-said]'), 'Copied');
            // No keys, names or commands: only that the tool was used.
            if (window.posthog && window.posthog.capture) window.posthog.capture('shortcut_line_copied', { action: action, was_taken: current.taken });
        };
        var select = function () {
            var range = document.createRange();
            range.selectNodeContents(output);
            getSelection().removeAllRanges();
            getSelection().addRange(range);
            copy.textContent = 'Press Ctrl + C';
            say(find('[data-said]'), 'The line is selected. Press Ctrl + C to copy it.');
        };
        if (navigator.clipboard) navigator.clipboard.writeText(current.text).then(done, select); else select();
    });

    var filter = document.querySelector('[data-filter]');
    filter.addEventListener('input', function () {
        var count = 0;
        document.querySelectorAll('[data-group]').forEach(function (group) {
            var shown = 0;
            group.querySelectorAll('[data-binds]').forEach(function (row) {
                var list = JSON.parse(row.dataset.binds);
                // A row for 1 to 0 has a label for the whole range, so only its own shortcuts count.
                row.hidden = !list.some(function (bind) { return matches(bind, list.length > 1 ? '' : row.cells[0].textContent, filter.value); });
                shown += row.hidden ? 0 : 1;
            });
            group.hidden = !shown;
            count += shown;
        });
        say(document.querySelector('[data-count]'), !filter.value.trim() ? '' : count === 0 ? 'Nothing in the list matches.' : count === 1 ? '1 match' : count + ' matches');
    });
    document.querySelector('[data-print]').addEventListener('click', function () { window.print(); });
    changeAction();
    update();
})();
