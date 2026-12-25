+++
title = "Omarchy touchpad: change scrolling or fix one that stopped"
slug = "omarchy-touchpad"
description = "Flip the scroll direction, slow it down or get corner right-click back in Omarchy. Plus what to do when the touchpad stops after sleep or closing the lid."
author = "Omarchy Dispatch"
date = "2026-12-25"
draft = false
+++

To change how your touchpad behaves in Omarchy, press `Super + Space`, choose **Setup > Input** and add this at the end of the file that opens:

```lua
hl.config({
  input = {
    touchpad = {
      natural_scroll = true,
      scroll_factor = 0.4,
      clickfinger_behavior = true,
    },
  },
})
```

Keep only the lines you want to change and save the file, `~/.config/hypr/input.lua`. The new settings apply right away:

| Setting | What it does | Omarchy's default |
| --- | --- | --- |
| `natural_scroll` | `true` moves the page with your fingers, like on a Mac or a phone | `false` |
| `scroll_factor` | A higher number scrolls faster | `0.4` |
| `clickfinger_behavior` | `true`: press with two fingers to right-click. `false`: press the lower-right corner | `true` |
| `tap_to_click` | `false` stops light taps from clicking | `true` |
| `disable_while_typing` | `false` keeps the touchpad on while you type | `true` |

If the touchpad doesn't respond at all, [start here instead](#the-touchpad-stopped-working).

This guide was checked against the source of Omarchy 4.6.3 and Hyprland 0.57.2, the program that draws the desktop and reads the touchpad.

## If a setting does nothing

First, ask Hyprland which value it is using. This checks natural scrolling:

```bash
hyprctl getoption input:touchpad:natural_scroll
```

If it says `bool: true`, the setting is on. If it doesn't, one of these is the likely reason:

- **The lines are still switched off.** The file comes with examples that start with `--`, which Hyprland skips. Changing a value isn't enough if the `--` is still there, as [someone found with their keyboard layout](https://github.com/omacom/omarchy/issues/14892). Removing it from one line isn't enough either, because the lines around it are switched off too. The block at the top of this page avoids the problem.
- **There is a mistake in the file.** Run `hyprctl configerrors` to see what Hyprland couldn't read.
- **You changed the old file.** Omarchy 4 doesn't read `input.conf`. If you upgraded from Omarchy 3, [your touchpad settings didn't move over](https://github.com/omacom/omarchy/issues/6935), so set them again in `input.lua`.

If the setting is on but your **mouse** still scrolls the old way, that's because a mouse has its own setting. Put `natural_scroll` directly under `input`, outside `touchpad`:

```lua
hl.config({
  input = {
    natural_scroll = true,
  },
})
```

## Fix an app that scrolls too fast or too slow

`scroll_factor` doesn't change your terminal. Omarchy gives terminals their own scroll speeds, and those replace the general one. You can do the same for any app.

Open the app, then find its name in this list:

```bash
hyprctl clients -j | jq -r '.[].class' | sort -u
```

Add a line for it to `input.lua`. Use the whole name, with the same capital letters:

```lua
o.window("foot", { scroll_touchpad = 1 })
o.window("antigravity", { scroll_touchpad = 0.1 })
```

Omarchy sets foot, Alacritty and kitty to `1.5`, and Ghostty to `0.2`. Apps react differently to the same number, so expect to try a few. nickob4by, who [compared several apps](https://github.com/omacom/omarchy/discussions/24400), ended up with 0.2 for Chrome and 0.02 for Antigravity.

## Change the pointer speed

`sensitivity` goes from `-1` (slowest) to `1` (fastest), and `0` is the default. If you set it under `input`, it changes your mouse as well. To change only the touchpad, find its name under `mice` in this list:

```bash
hyprctl devices
```

Then add this to `input.lua` with your own name:

```lua
hl.device({ name = "elan-touchpad", sensitivity = 0.3 })
```

## Right-click stopped working in the corner

Omarchy 4 [changed this on purpose](https://github.com/omacom/omarchy/issues/6935). You now press the touchpad with two fingers, anywhere on it. To use the lower-right corner again, set `clickfinger_behavior = false`.

A light tap with two fingers also right-clicks, whichever one you choose. If menus open by accident when you start to scroll, your touchpad may be taking the scroll for a tap. Set `tap_to_click = false`, and only a real press will click.

## The touchpad stopped working {#the-touchpad-stopped-working}

You can do almost all of this from the keyboard. Start by checking whether the touchpad is just turned off. Press `Super + Ctrl + H` and look for **Enable Touchpad**. If it's there, choose it with the arrow keys and `Enter`. You can also press `Super + Enter` for a terminal and run:

```bash
omarchy device touchpad on
```

Omarchy remembers that the touchpad is off, so restarting the computer doesn't bring it back.

If it was already on, find your case below.

### It turns off when you close the lid

Some HP Pavilion laptops send a fake "touchpad off" key press when the lid closes, and Omarchy obeys it. ReetamBG [tracked this down](https://github.com/omacom/omarchy/issues/7010) and found a way around it. Add this line to `~/.config/hypr/bindings.lua`:

```lua
hl.unbind("XF86TouchpadOff")
```

Then turn the touchpad on once more, as above. If your keyboard has a key that only turns the touchpad off, that key stops working too.

If you're at the lock screen, type your password and press `Enter`. You don't need the pointer for that. On some computers the lock screen [ignores the keyboard after sleep](https://github.com/omacom/omarchy/issues/14067) until you click, and then you need a USB mouse.

This is a separate problem from a laptop that [stays awake with the lid closed](/blog/omarchy-suspend-on-lid-close).

### The touchpad key turns it off but not on

On an Acer Aspire AL15-71P, the key [only ever sends "off"](https://github.com/omacom/omarchy/pull/23319). If yours does the same, make that signal switch between on and off. This also goes in `bindings.lua`:

```lua
o.rebind("XF86TouchpadOff", "Toggle touchpad", "omarchy-device-touchpad", { locked = true })
```

### It stops after sleep, or only scrolling stops

Restart the touchpad's driver. In the Omarchy menu, that's **Update > Hardware > Trackpad**. In a terminal, it's:

```bash
omarchy restart trackpad
```

This worked for Danilo-SF, whose touchpad [lost its gestures after every sleep](https://github.com/omacom/omarchy/issues/23775). You may need to do it again next time. It doesn't always help. On the Framework 13 Pro, [people had mixed results](https://github.com/omacom/omarchy/issues/18718), and the touchpad itself may be at fault.

Look for a line that starts with `Resetting` or `Reloading`. Without one, the command didn't restart your driver, even if it ends with "Done!". That happens with [some ELAN touchpads](https://github.com/omacom/omarchy/issues/13398), which use a different driver. See if yours is one of them:

```bash
ls /sys/bus/i2c/drivers/elan_i2c/
```

If you see a name such as `i2c-ELAN1000:00` or `7-0015`, restart it by hand. Put your own name in both places, and paste all three lines together:

```bash
echo "i2c-ELAN1000:00" | sudo tee /sys/bus/i2c/drivers/elan_i2c/unbind
sleep 1
echo "i2c-ELAN1000:00" | sudo tee /sys/bus/i2c/drivers/elan_i2c/bind
```

kianlabs posted these commands for an ASUS laptop. A [fix for the Omarchy command](https://github.com/omacom/omarchy/pull/13539) is in review.

If you get an error, or see only `bind`, `module`, `uevent` and `unbind`, your touchpad uses another driver. Restart the computer instead.

### It's missing after you start the computer

Run `hyprctl devices` and look under `mice`. Not every touchpad has "touchpad" in its name, but if nothing there looks like yours, Linux probably didn't find it. Many laptops use a driver called `i2c_hid_acpi`, and loading it again may be enough.

Save your work first. A touchscreen can use the same driver, and so can the built-in keyboard on some laptops, so they may stop for a moment too. If the keyboard doesn't come back, hold the power button to turn the laptop off.

```bash
sudo modprobe -r i2c_hid_acpi && sudo modprobe i2c_hid_acpi
```

This [worked right away on Jitheswar's Dell G15](https://github.com/omacom/omarchy/issues/17322), but the problem came back on a later start. They haven't seen it since reinstalling with Omarchy 4.6.1, so run `omarchy update` and restart too. If the touchpad worked before the last update, you can [go back to the version before it](/blog/omarchy-rollback-update).

## Turn the touchpad off while a mouse is connected

To turn it off yourself, press `Super + Ctrl + H` and choose **Disable Touchpad**, or run `omarchy device touchpad off`. It stays off until you turn it on again.

To have this happen by itself, alebak wrote [a plugin](https://github.com/alebak/omarchy-touchpad-auto) that turns the built-in touchpad off while a mouse or another trackpad is connected. We haven't tested it.

## How we checked this

We loaded every settings example on this page on top of Omarchy 4.6.3's own files in a small test script, and compared the names and limits with the source of Hyprland 0.57.2. We also ran Omarchy's tests for turning the touchpad on and off, using a simulated touchpad, and they passed.

We did not test this on a real laptop. The fixes for hardware problems come from the people we link to, and your laptop may behave differently.

The [keyboard, mouse and trackpad page of the manual](https://omarchy.org/manual/keyboard-mouse-trackpad/) lists the three- and four-finger gestures and shows how to change them. To change keys instead, see [how to change keybindings](/blog/omarchy-change-keybindings).

Is your touchpad still not working? [Tell us your laptop model](/contact) and what `hyprctl devices` prints.
