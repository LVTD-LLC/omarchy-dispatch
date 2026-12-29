+++
title = "How to change keybindings in Omarchy"
slug = "omarchy-change-keybindings"
description = "Add, replace or remove Omarchy shortcuts in bindings.lua, see which keys are still free, and fix shortcuts that stopped working or do two things."
author = "Omarchy Dispatch"
date = "2026-12-22"
updated = "2026-12-29"
draft = false
+++

Your shortcuts go in `~/.config/hypr/bindings.lua`. To open it, press `Super + Space` and choose **Setup > Keyboard > Keybindings**. Use one of these three lines, depending on what you want:

```lua
-- Add a shortcut on a free key
o.bind("SUPER + SHIFT + R", "SSH", "xdg-terminal-exec -e ssh your-server")

-- Replace a default shortcut
o.rebind("SUPER + SHIFT + S", "Screenshot", "omarchy-capture-screenshot")

-- Remove a default shortcut
hl.unbind("SUPER + SHIFT + X")
```

Save the file and Hyprland, the window manager Omarchy uses, reloads it. Press `Super + K` to see the result in the list of shortcuts.

This guide was checked against the source of Omarchy 4.6.3 and Hyprland 0.57.2. If a tutorial tells you to edit `bindings.conf`, it was written for an older version.

## Use rebind when the key is already taken

Hyprland runs every action attached to a shortcut. If you use `o.bind` on a key that Omarchy already uses, you get both actions.

`Super + Shift + S` is an easy one to trip over, because Windows uses it for screenshots. In Omarchy it opens Google Maps. Add a screenshot there with `o.bind` and you get a screenshot and a map. `o.rebind` removes the old action first.

To skip the guesswork, use our [shortcut checker](/tools/omarchy-shortcuts). Pick a combination and it tells you whether Omarchy uses it, then writes the right line for you.

The checker only knows the defaults. To see your own shortcuts too, search the `Super + K` list, or print it in a terminal:

```bash
omarchy menu keybindings --print
```

## Which letters are free

We loaded Omarchy 4.6.3's own shortcut files and listed the letters that nothing uses. This is for the standard edition; the China edition has different app shortcuts. The [full list of shortcuts](/tools/omarchy-shortcuts#list) covers numbers, arrows and every other key.

| Hold | Free letters |
| --- | --- |
| `Super` | B D E H N P R U Y Z |
| `Super + Shift` | H J K L R U V Z |
| `Super + Ctrl` | G J M Q U Y |

Omarchy keeps `Super + Shift` for apps, so that row is the natural place for your own.

If you don't use the shortcuts for the apps Omarchy comes with, you can drop them all at once. In `~/.config/hypr/hyprland.lua`, uncomment this line and leave it above the one that loads Omarchy's defaults:

```lua
omarchy_preinstalled_bindings = false
```

The apps stay installed. On `Super + Shift`, only B, F, I, N and T are then taken. To uninstall them as well, see [how to remove preinstalled apps](/blog/omarchy-remove-preinstalled-apps).

## Open an app, a website or a terminal program

The third part of the line says what to run. It can be a plain command, or one of these:

| To open | Write |
| --- | --- |
| An app | `{ launch = "joplin-desktop" }` |
| A website in its own window | `{ webapp = "https://linear.app" }` |
| A terminal program | `{ tui = "lazygit" }` |

For example, this puts Linear on a free key:

```lua
o.bind("SUPER + SHIFT + L", "Linear", { webapp = "https://linear.app" })
```

Add `focus = true` to a website or terminal program to jump to its window when it is already open.

## Two cases where rebind misses the old shortcut

`o.rebind` and `hl.unbind` look for the shortcut as Omarchy wrote it. Capital letters and spaces don't matter in Hyprland 0.57.2, but these two things do.

**Number keys.** Omarchy writes them as key codes. `1` to `9` are `code:10` to `code:18`, and `0` is `code:19`. If you rebind `SUPER + 1`, the key still switches to workspace 1 as well. This replaces it properly:

```lua
o.rebind("SUPER + code:10", "Terminal", o.launch_terminal())
```

**The order of the modifiers.** `SUPER + SHIFT + ALT + F` and `SUPER + ALT + SHIFT + F` are the same keys to press, but not the same text. Omarchy uses the second one for its "File manager (cwd)" shortcut, so rebinding the first leaves the old action in place.

If a default won't go away, search for its name to see how it is written:

```bash
grep -rn "File manager (cwd)" /usr/share/omarchy/default/hypr/bindings/
```

Copy the text from there, but don't edit those files. The next update overwrites them.

## Turn Caps Lock into Ctrl or Escape

This is a keyboard setting, so it goes in `~/.config/hypr/input.lua`, the same file as [your touchpad settings](/blog/omarchy-touchpad):

```lua
hl.config({
  input = {
    kb_options = "ctrl:nocaps",
  },
})
```

Use `caps:escape` for Escape, or `altwin:swap_alt_win` to swap Alt and Super.

Your line replaces Omarchy's whole `kb_options` value, which has a side effect: `Shift + Caps Lock` no longer starts the emoji and accent shortcuts. To move them to Right Alt, write `"ctrl:nocaps,compose:ralt"`. Pick another key if you hold Right Alt to dictate.

Want Ctrl when you hold the key and Escape when you tap it? Omarchy user jondkinney wrote [a short guide using keyd](https://github.com/omacom/omarchy/discussions/1383). It dates from before the change to Lua, so read the later replies for the new syntax.

## If your shortcuts stopped working

**They disappeared after an upgrade from Omarchy 3.** Version 4 moved these settings to Lua files. The upgrade leaves your old `bindings.conf` in place, but nothing reads it any more. Users [reported this in August](https://github.com/omacom/omarchy/issues/6933), and the fix is to move each line over by hand:

```lua
-- Old: bindd = SUPER SHIFT, R, SSH, exec, xdg-terminal-exec -e ssh your-server
o.bind("SUPER + SHIFT + R", "SSH", "xdg-terminal-exec -e ssh your-server")
```

**They broke after an edit.** Ask Hyprland what it couldn't read. It usually names the file and line:

```bash
hyprctl reload
hyprctl configerrors
```

**Only the workspace shortcuts work.** Hyprland may have started in safe mode after a crash, which ignores your settings. The Omarchy project's bot [reproduced this](https://github.com/omacom/omarchy/issues/14061) on Hyprland 0.56.2. Restart the computer before you change any files.

**Nothing with Super works on an ASUS ROG or TUF laptop.** Press `Fn + Super` once. The [Omarchy manual](https://omarchy.org/manual/troubleshooting/) explains that this turns the laptop's Windows-key lock on and off.

To start again with a clean file, run:

```bash
omarchy refresh config hypr/bindings.lua
```

It saves your version next to the new one, with `.bak` and a number at the end of the name. **Update > Config > Hyprland** in the menu does the same for all your Hyprland Lua files, including monitors and input.

## How we checked this

We ran the examples through Omarchy 4.6.3's own shortcut files in a small test script that follows Hyprland 0.57.2's rules for adding and removing shortcuts. We did not press the keys on a running desktop. The Caps Lock options come from the [Hyprland wiki](https://wiki.hypr.land/configuring/core/binds/) and the standard Linux keyboard list, and the [Omarchy hotkeys page](https://omarchy.org/manual/hotkeys/) has every default.

Found a mistake, or a shortcut worth sharing? [Tell us](/contact).
