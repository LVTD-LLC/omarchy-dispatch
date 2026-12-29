#!/usr/bin/env python3
"""Write the data behind /tools/omarchy-shortcuts from a checkout of Omarchy.

    git clone --depth 1 --branch v4.6.3 https://github.com/omacom/omarchy /tmp/omarchy
    uv run --with lupa scripts/omarchy_shortcuts.py /tmp/omarchy 4.6.3 > app/content/tools/omarchy-shortcuts.json

Loads Omarchy's own Lua files with a stand-in for Hyprland and records every default
shortcut on a US keyboard, in the exact spelling Omarchy uses: o.rebind and hl.unbind only
find a shortcut when the spelling matches.
"""
import json, os, re, sys, tempfile
import lupa.lua54 as lupa

NAMES = {"SUPER": "Super", "SHIFT": "Shift", "CTRL": "Ctrl", "ALT": "Alt"}
CODES = {**{str(9 + n): str(n % 10) for n in range(1, 11)}, "20": "minus", "21": "equal", "34": "bracketleft",
         "35": "bracketright", "49": "grave", "60": "period", "61": "slash", "201": "copilot"}
KEYS = {"return": "Return", "space": "Space", "tab": "Tab", "escape": "Escape", "backspace": "Backspace",
        "delete": "Delete", "home": "Home", "print": "Print Screen", "left": "Left", "right": "Right", "up": "Up",
        "down": "Down", "comma": ",", "period": ".", "slash": "/", "minus": "-", "equal": "=", "grave": "`",
        "bracketleft": "[", "bracketright": "]", "copilot": "Copilot", "mouse_down": "Scroll down",
        "mouse_up": "Scroll up", "mouse:272": "Left mouse button", "mouse:273": "Right mouse button",
        "xf86audioraisevolume": "Volume up", "xf86audiolowervolume": "Volume down", "xf86audiomute": "Mute",
        "xf86audiomicmute": "Microphone mute", "xf86monbrightnessup": "Brightness up",
        "xf86monbrightnessdown": "Brightness down", "xf86kbdbrightnessup": "Keyboard light up",
        "xf86kbdbrightnessdown": "Keyboard light down", "xf86kbdlightonoff": "Keyboard light",
        "xf86touchpadtoggle": "Touchpad toggle", "xf86touchpadon": "Touchpad on", "xf86touchpadoff": "Touchpad off",
        "xf86audionext": "Next track", "xf86audioplay": "Play", "xf86audiopause": "Pause",
        "xf86audioprev": "Previous track", "xf86eject": "Eject", "xf86calculator": "Calculator",
        "xf86display": "Display", "xf86poweroff": "Power"}
GROUPS = ["Menus and panels", "Windows", "Workspaces and monitors", "Apps", "Copy, paste and typing",
          "Screenshots and recording", "Notifications, reminders and notices", "Look and layout",
          "Volume, brightness and media"]


def load(root, before="", after=""):
    """Every shortcut Omarchy sets, as (spelling, description, source file)."""
    home = tempfile.mkdtemp()
    os.makedirs(home + "/bin")
    open(home + "/bin/lazydocker", "w").close()  # Omarchy installs it, and one shortcut checks for it.
    env = {"HOME": home, "OMARCHY_PATH": os.path.abspath(root), "XDG_CONFIG_HOME": home + "/.config",
           "XDG_STATE_HOME": home + "/.local/state", "PATH": home + "/bin", "OMARCHY_REGION_FILE": home + "/none"}
    lua = lupa.LuaRuntime(unpack_returned_tuples=True)
    lua.globals().py_getenv = env.get
    lua.execute("""
os.getenv = function(k) return py_getenv(k) end
io.popen = function() return {read=function() return '' end, close=function() end} end
package.path = os.getenv('OMARCHY_PATH')..'/?.lua;'..package.path
local function proxy() return setmetatable({}, {__index=function(s,k) local v=proxy(); rawset(s,k,v); return v end, __call=function() return {} end}) end
local function norm(s) return (s:gsub('%s+','')):lower() end
BINDS = {}
hl = setmetatable({ dsp=proxy(),
  bind=function(keys,_,opts)
    local from=''
    for level=2,6 do local i=debug.getinfo(level,'S'); if not i then break end
      local f=i.source:match('bindings/(.+)%.lua$'); if f then from=f; break end end
    table.insert(BINDS,{keys=keys,desc=(opts or {}).description or '',from=from})
  end,
  -- Hyprland compares the spelling, ignoring case and spaces but not the order.
  unbind=function(keys) for i=#BINDS,1,-1 do if norm(BINDS[i].keys)==norm(keys) then table.remove(BINDS,i) end end end,
}, {__index=function() return function() return {} end end})
""")
    lua.execute(before)
    lua.execute("require('default.hypr.omarchy')")
    lua.execute(after)
    return [(b["keys"], b["desc"], b["from"]) for b in lua.globals().BINDS.values()]


def chord(keys):
    """`SUPER + ALT + SHIFT + F` -> `super+shift+alt+f`: one name per combination, however it is spelled."""
    parts = [part.strip() for part in keys.split("+")]
    key = parts.pop()
    if key.lower().startswith("code:"):
        key = CODES[key[5:]]
    held = {part.upper() for part in parts}
    assert held <= set(NAMES), keys
    return "+".join([name.lower() for name in NAMES if name in held] + [key.lower()])


def label(name):
    *held, key = name.split("+")
    return " + ".join([NAMES[part.upper()] for part in held] + [KEYS.get(key, key.upper())])


def group(desc, source):
    if source.startswith(("applications", "regions")):
        return "Apps"
    if source in ("clipboard", "input-method") or desc in ("Clipboard manager", "Emojis"):
        return "Copy, paste and typing"
    if source == "media":
        return "Volume, brightness and media"
    if re.search(r"screenshot|screenrec|webcam|color picker|capture", desc, re.I):
        return "Screenshots and recording"
    if re.search(r"notification|reminder|show (time|battery)|weather", desc, re.I):
        return "Notifications, reminders and notices"
    if re.search(r"workspace|monitor|laptop display", desc, re.I):
        return "Workspaces and monitors"
    if re.search(r"transparency|gaps|aspect|background|theme|top bar|zoom", desc, re.I):
        return "Look and layout"
    if source == "tiling" or desc == "Toggle full screen desktop":
        return "Windows"
    return "Menus and panels"


def main(root, version):
    binds = [bind for bind in load(root) if bind[1]]  # Lid switches have no description and no key.
    core = {chord(keys) for keys, _, _ in load(root, before="omarchy_preinstalled_bindings = false")
            if not keys.startswith("switch:")}
    found = {}
    for keys, desc, source in binds:
        item = found.setdefault(chord(keys), {"spelled": keys, "does": [], "group": group(desc, source)})
        assert item["spelled"] == keys, f"{keys} is spelled two ways"
        if desc not in item["does"]:
            item["does"].append(desc)
    # One printed row per shortcut, except that numbered ones share a row: Super + 1 to 0.
    rows = {}
    for name, item in found.items():
        does = " and ".join(text if i == 0 else text[0].lower() + text[1:] for i, text in enumerate(item["does"]))
        held, _, key = name.rpartition("+")
        numbered = re.fullmatch(r"(.+) \d+", does) if key.isdigit() else None
        row = rows.setdefault((held, numbered[1]) if numbered else name, {
            "group": item["group"], "label": label(name), "does": does, "app": name not in core, "binds": []})
        row["binds"].append({"chord": name, "spelled": item["spelled"], "does": does})
    for row in rows.values():
        if len(row["binds"]) > 1:
            row["label"] += " to " + row["binds"][-1]["chord"][-1]
            row["does"] += " to " + row["binds"][-1]["does"].rsplit(" ", 1)[1]
    ordered = sorted(rows.values(), key=lambda row: GROUPS.index(row["group"]))
    lines = ",\n".join("    " + json.dumps(row, ensure_ascii=False) for row in ordered)
    print(f'{{\n  "version": {json.dumps(version)},\n  "rows": [\n{lines}\n  ]\n}}')


if __name__ == "__main__":
    main(*sys.argv[1:])
