+++
title = "Omarchy scaling: fix apps that are too big, too small or blurry"
slug = "omarchy-scaling"
description = "Steam or Spotify too big in Omarchy? Choose your scale once in the display panel, even if it already looks right. Then fix the apps that still ignore it."
author = "Omarchy Dispatch"
date = "2026-12-24"
updated = "2026-12-30"
draft = false
+++

If some apps are twice the size of others in Omarchy, press `Super + Ctrl + D` and click your screen's scale, even if that scale is already selected. Then log out, log back in and open the app again.

This helps on 1x and 1.25x screens. Until you choose a scale yourself, Omarchy tells older apps such as Steam to draw at 2x, whatever screen you have. On a 1.5x or 1.6x screen, [give the app its own scale](#give-one-app-its-own-scale) instead.

If that isn't your problem, start here:

| What you see | What to do |
| --- | --- |
| Steam, Spotify or a Java app is huge, the rest is fine | [Choose the scale once](#choose-the-scale-once) |
| You chose a scale and the app is still huge | [Refresh what the Apps menu uses](#if-the-app-is-still-too-big) |
| One app is a bit too big or small on a 1.25x, 1.5x or 1.6x screen | [Give that app its own scale](#give-one-app-its-own-scale) |
| An app is right on one screen and wrong on the other | [Two screens with different scales](#two-screens-with-different-scales) |
| Everything suddenly got bigger | Press `Super + Alt + /` to step back down |
| Only the text is too big or too small | [Change the text size](#change-only-the-text-size) |
| Text looks blurry or thin | [Check these three things](#blurry-or-thin-text) |

This guide was checked against the source of Omarchy 4.6.3, released on December 24, 2026.

## Why only some apps are the wrong size

Omarchy runs two kinds of apps, and each gets its size from a different place.

- **Wayland apps** follow the scale of the screen they are on. Chrome, the terminal and the Omarchy desktop work this way.
- **X11 apps** are older, or haven't moved to Wayland yet. Omarchy doesn't resize their windows. It gives them a number called `GDK_SCALE` when they start, and each app decides what to do with it.

`GDK_SCALE` starts at 2, because Omarchy expects a high-resolution screen. On a 1x screen, an app that follows it comes out at double size.

To see which of your open apps use X11, run:

```bash
hyprctl clients -j | jq -r '.[] | select(.xwayland) | .class'
```

If the oversized app is in that list, `GDK_SCALE` is the likely cause. If it isn't, press `Ctrl + 0` in the app to reset its own zoom, then look at the [text size](#change-only-the-text-size).

## Choose the scale once {#choose-the-scale-once}

Open the display panel with `Super + Ctrl + D` and click a scale. If the right one is already highlighted, click it anyway. The highlight only shows what the screen is using now. The click saves your choice, and a saved choice is what makes Omarchy work out `GDK_SCALE` from your screens. If you use more than one screen, do this for each of them.

You can do the same from a terminal. The first command shows the current scale of the screen you're on, and the second sets it:

```bash
omarchy hyprland monitor scaling
omarchy hyprland monitor scaling 1
```

Use the terminal if your scale isn't in the panel, such as 1.5. Then log out and back in, and check the number:

```bash
systemctl --user show-environment | grep GDK_SCALE
```

On a 1x screen it should now say `GDK_SCALE=1`. This is the number saved when you logged in, so it doesn't change until the next login.

The shortcuts `Super + /` and `Super + Alt + /` step the scale up and down, and they save it too. On keyboards that type `/` with Shift, use the key to the left of the right Shift. It is [easy to press by accident](https://github.com/omacom/omarchy/discussions/23506), so if everything on the screen suddenly grows, step back down.

If you set up your screens in `~/.config/hypr/monitors.lua` and never use the panel, add this line there instead, then log out and back in:

```lua
hl.env("GDK_SCALE", "1")
```

If a tool such as nwg-displays writes that file for you, put the line in `~/.config/hypr/hyprland.lua` instead, or the tool will overwrite it.

The line works only while none of your connected screens has a scale saved by the panel. Moving or rotating a screen in the panel, or changing its resolution, saves a scale too. To keep the file in charge, add `omarchy_monitor_panel_settings = false`. That turns off everything you saved in the panel, including resolution and position, so set those in the file as well.

This catches people who upgrade, too. Bgilsing had four 1x screens set up without the panel, and reported that [the update to 4.6.0 doubled the size](https://github.com/omacom/omarchy/issues/22624) of X11 apps. A [fix that reads the scale from your screens](https://github.com/omacom/omarchy/pull/17214) was accepted on December 29, but it isn't in 4.6.3. Until the next release, use one of the settings above.

## If the app is still too big {#if-the-app-is-still-too-big}

First, quit the app completely. Steam can keep running after you close its window, and an app reads `GDK_SCALE` only when it starts.

Next, think about how you opened it. When you change the scale, Omarchy updates Hyprland, but the Apps menu keeps the number it had when you logged in. Logging out fixes that. If you don't want to log out, restart the Omarchy shell. Your windows stay open:

```bash
omarchy restart shell
```

Then quit the app and open it again. This is what [worked for snorrid](https://github.com/omacom/omarchy/issues/10555), who tracked the problem down on an earlier build. In 4.6.3, the Apps menu still starts apps the same way. A [fix is in progress](https://github.com/omacom/omarchy/pull/19297).

Logging out isn't enough if your external screens connect after the desktop starts. That happens on peracchi's laptop, where [the old number comes back at every login](https://github.com/omacom/omarchy/issues/10555). The fix there was to give the app its own scale.

## Give one app its own scale {#give-one-app-its-own-scale}

`GDK_SCALE` has to be a whole number, so Omarchy rounds. We ran its code with each scale to work out how far off an X11 app should be:

| Scale you choose | `GDK_SCALE` | X11 apps compared with the rest |
| --- | --- | --- |
| 1x | 1 | Same size |
| 1.25x | 1 | 20% smaller |
| 1.33x | 1 | 25% smaller |
| 1.5x | 2 | 33% bigger |
| 1.6x | 2 | 25% bigger |
| 2x | 2 | Same size |
| 3x or 4x | 3 or 4 | Same size |

This applies to apps that follow `GDK_SCALE`. Some don't. brightmeows [measured WeChat](https://github.com/omacom/omarchy/issues/7021) at the same size whatever the number was.

### Steam

This makes your own copy of Steam's launcher, with the scale set for Steam only. If you already have a `steam.desktop` in `~/.local/share/applications`, back it up first, because this replaces it. fsdias [posted the command](https://github.com/omacom/omarchy/issues/7021) after using it on a 1x screen:

```bash
mkdir -p ~/.local/share/applications
sed 's#^Exec=/usr/bin/steam#Exec=env GDK_SCALE=1 /usr/bin/steam#' \
  /usr/share/applications/steam.desktop \
  > ~/.local/share/applications/steam.desktop
```

On a 1.5x screen, neither 1 nor 2 is right. YoumingXK found that Steam also reads a second setting, `GDK_DPI_SCALE`, and measured the menu at exactly 1.5x with 2 × 0.75. For that, use this `sed` line instead:

```bash
sed 's#^Exec=/usr/bin/steam#Exec=env GDK_SCALE=2 GDK_DPI_SCALE=0.75 /usr/bin/steam#' \
  /usr/share/applications/steam.desktop \
  > ~/.local/share/applications/steam.desktop
```

At 1.6x, the same sum gives 0.8, but we found no one who has measured it.

Quit Steam from its own menu, then open it from the Apps menu. Starting `steam` in a terminal skips this file. To undo the change, delete `~/.local/share/applications/steam.desktop`.

### Spotify

If you use the Spotify web app that comes with Omarchy, it follows your browser and needs no fix. The installed Spotify app uses X11, but it can run on Wayland, where it follows each screen's scale:

```bash
echo '--ozone-platform=wayland' >> ~/.config/spotify-flags.conf
```

Quit Spotify and open it again. jamers99 [reports that](https://github.com/omacom/omarchy/issues/11175) Spotify then changed size correctly between a 1.6x laptop and 1x monitors, using this option and one more. Others in the same thread say it stopped Spotify 1.3.4 and 1.3.8 from crashing.

There are two downsides. The window's class changes from `Spotify` to `spotify`, so update any window rules you wrote for it. And Spotify's layout needs about 960 pixels of width, so on a scaled screen it can be [cut off when it fills half the screen](https://github.com/omacom/omarchy/pull/11758). To undo the change, remove the line from the file.

### Any other app

The same method works for any app that reads `GDK_SCALE`. Find its launcher, then put its name in place of `my-app`:

```bash
ls /usr/share/applications
mkdir -p ~/.local/share/applications
sed 's#^Exec=#Exec=env GDK_SCALE=1 #' \
  /usr/share/applications/my-app.desktop \
  > ~/.local/share/applications/my-app.desktop
```

Java apps can read a setting of their own as well. v-t-r-gg starts them [with all three set to 1](https://github.com/omacom/omarchy/issues/7021):

```bash
GDK_SCALE=1 GDK_DPI_SCALE=1 \
  JAVA_TOOL_OPTIONS=-Dsun.java2d.uiScale=1 my-java-app
```

## Two screens with different scales {#two-screens-with-different-scales}

Wayland apps change size as you move them between screens. X11 apps can't, because there is one `GDK_SCALE` for the whole desktop. Omarchy takes it from the screen with the lowest scale.

With a 2x laptop and a 1x monitor, that means X11 apps look right on the monitor and half size on the laptop. No single number fixes both. You can:

- keep X11 apps on the 1x monitor
- move an app to Wayland if it has that option, as Spotify does
- set the scale for one app, using the screen where you use it most

A change that would [make X11 apps follow each screen](https://github.com/omacom/omarchy/pull/16935) has been proposed, but it also needs a modified Hyprland.

## Change only the text size {#change-only-the-text-size}

The display panel has a text size slider. It covers the Omarchy desktop, the terminal and many apps, without changing the screen's scale. In a terminal, these commands show the current size, set it to 14 and go back to the default of 12:

```bash
omarchy display text size
omarchy display text size 14
omarchy display text size reset
```

A bigger text size has two side effects:

- **Chrome and apps built on it grow as a whole.** They multiply the text size by the screen scale. In windows that can't be resized, [the buttons can end up out of view](https://github.com/omacom/omarchy/issues/8574). SilentKernel found this in 1Password's approval window. Omarchy's shortcut for 1Password now avoids it, but a copy that starts by itself at login can still be affected.
- **Ghostty grows twice.** It gets a bigger font and then scales it again. At size 16, mtxmiller [measured its text](https://github.com/omacom/omarchy/issues/14221) at about 1.33 times the size of Foot's. To correct it, set `font-size = 9` in `~/.config/ghostty/config`, and do that again each time you change the text size.

If either one bothers you, reset the text size and use the zoom in each app.

## Blurry or thin text {#blurry-or-thin-text}

Check these in order:

1. **The resolution.** In the display panel, choose your screen's own resolution. A lower one makes everything soft. If things are then too small, raise the scale.
2. **One blurry app.** Turning on `force_zero_scaling` is common advice for Hyprland. Omarchy already does it, so adding it again changes nothing. See whether the app has a Wayland option.
3. **Thin or uneven text on a 1x screen.** rmbakker88 had this on two 32-inch 1440p monitors, and [this setting helped a lot](https://github.com/omacom/omarchy/discussions/15942) in Firefox. The top bar needed a second change, which is in the same post:

```bash
gsettings set org.gnome.desktop.interface font-antialiasing 'rgba'
```

Restart Firefox to see the difference. It doesn't suit every screen. To go back, run `gsettings reset org.gnome.desktop.interface font-antialiasing`.

If none of this helps, follow [this open report](https://github.com/omacom/omarchy/issues/23064) of blurry text on a ThinkPad and a 4K monitor. The cause isn't known. Its author had already tried different scales and the setting above, while stephenholli improved things a lot with "font and scale tweaks".

## Why some scales are missing from the panel

Hyprland accepts a scale only if it divides your resolution into whole pixels. When it doesn't, Omarchy moves up to the next one that does. The panel leaves out duplicates, so some screens have fewer choices:

| Screen | Scales in the panel |
| --- | --- |
| 1920 × 1080, 1920 × 1200, 2880 × 1800, 2880 × 1920, 3840 × 2160 | 1, 1.25, 1.6, 2, 3, 4 |
| 2560 × 1440, 2560 × 1600, 3440 × 1440, 5120 × 2880 | 1, 1.25, 1.6, 2, 3.2, 4 |
| 2256 × 1504 | 1, 1.33, 1.6, 2, 3.13, 4 |
| 3024 × 1964 | 1, 1.33, 2, 4 |
| 1366 × 768, 3456 × 2234 | 1, 2 |

You can ask for a scale between these in a terminal, such as `omarchy hyprland monitor scaling 1.5`. The same rule applies. On a 1080p or 4K screen you get 1.5x, but on a 2560 × 1440 screen you get 1.6x.

If 1x is too small and 2x is too big, stay on 1x and [raise the text size](#change-only-the-text-size).

## Older fixes that no longer work

Many guides tell you to change `env = GDK_SCALE,2` in `monitors.conf`. That was right for Omarchy 3. Version 4 reads `monitors.lua` and ignores the old file, as it does with [old keybinding files](/blog/omarchy-change-keybindings).

Guides for Omarchy 4.0 to 4.5 mention a line that starts with `local omarchy_gdk_scale`. New installs no longer have it. Use the display panel or the `hl.env` line above.

## How we checked this

We ran Omarchy 4.6.3's own scaling code with a stand-in for Hyprland, which gave us the `GDK_SCALE` and panel tables. We ran the text size command and the Steam and Spotify file changes in a test folder, using the launcher files from the packages. The percentages are the result of that rounding, not measurements of windows.

We did not run Omarchy on a real screen. Clicking the scale and logging in again comes from reading the code. Where someone reported that a fix worked on their computer, we link to the report. The [monitors page of the manual](https://omarchy.org/manual/monitors/) covers arranging screens, brightness and mirroring. If everything is huge in VirtualBox or VMware, see [our virtual machine guide](/blog/omarchy-virtual-machine). If a second screen shows nothing at all, start with [our guide to external monitors](/blog/omarchy-external-monitor-not-working). If your laptop shuts off or stays on when you close it at a desk, see [how the lid works](/blog/omarchy-suspend-on-lid-close).

Is an app still the wrong size? [Tell us which one, and your screen's resolution and scale](/contact).
