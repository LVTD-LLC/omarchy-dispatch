+++
title = "Omarchy external monitor not working: how to fix it"
slug = "omarchy-external-monitor-not-working"
description = "External or second monitor black or not detected in Omarchy? Two commands show where it fails, so you can go straight to the fix for your case."
author = "Omarchy Dispatch"
date = "2026-12-24"
updated = "2027-01-01"
draft = false
+++

Omarchy should turn on an external monitor as soon as you plug it in. If yours stays black, check that the monitor is set to the right input. If your laptop's lid is closed, open it. Then turn the monitor off and on once with its own power button.

If that doesn't help, two commands show where the problem is. If the black monitor is your only screen, [start here instead](#if-its-your-only-screen). If you run Omarchy in VirtualBox or VMware, use [our virtual machine guide](/blog/omarchy-virtual-machine).

The first command asks the system which video ports have something connected:

```bash
grep . /sys/class/drm/card*-*/status
```

You get one line for each port, such as `/sys/class/drm/card1-DP-1/status:connected`. The second command asks the desktop which monitors it is using:

```bash
hyprctl monitors all
```

Your laptop's own screen is usually called `eDP-1`. External monitors have names like `HDMI-A-1` or `DP-1`. Find yours in both lists, then look it up here:

| First command | Second command | What to do |
| --- | --- | --- |
| `disconnected` on every external port | Not listed | [Help the computer see it](#the-computer-doesnt-see-the-monitor) |
| `connected` | `disabled: true` | [Look for the setting that turned it off](#a-setting-turned-it-off) |
| `connected` | `0x0` and `disabled: false` | [Wait a minute, then log out](#the-monitor-is-listed-at-0x0) |
| `connected` | A normal size and `disabled: false` | [Restart the picture](#the-monitor-is-listed-but-black) |
| `connected` | Not listed | Log out and back in, then try a restart |

This guide was checked against the source of Omarchy 4.6.3 and Hyprland 0.57.2, the program that draws the desktop.

## If it's your only screen {#if-its-your-only-screen}

On a desktop PC with a graphics card, check that the cable goes into the card and not the motherboard.

Then press `Ctrl + Alt + F2`, wait three seconds and press `Ctrl + Alt + F1`. This switches to a text screen and back, which makes the desktop set up the monitor again. It [brought the picture back for several people](https://github.com/omacom/omarchy/issues/11019) on older versions.

If the desktop is still black, press `Ctrl + Alt + F2` again and log in with your username and password. You can run both commands there, but write the second one as `hyprctl --instance 0 monitors all`. To close the desktop so you can log in again, run `uwsm stop`. You lose any unsaved work.

If you don't get a text screen either, restart the computer. If it stays black from the moment you turn it on, see [how to fix a black screen at startup](/blog/omarchy-black-screen).

## The computer doesn't see the monitor {#the-computer-doesnt-see-the-monitor}

Start with the hardware. Try another cable and another port, and connect the monitor straight to the computer instead of through a dock. Not every USB-C port can carry a picture, so check your laptop's specifications too.

If it works on another computer with the same cable, one of these may be the cause.

### An NVIDIA chip that is asleep

Many laptops have two graphics chips, and the HDMI port is often wired to the NVIDIA one. To save power, that chip sleeps when nothing uses it. On ivancorrea's Lenovo Legion 5, [plugging in a monitor didn't wake it properly](https://github.com/omacom/omarchy/issues/20473), so the port still said `disconnected`.

First, see which card uses the NVIDIA driver:

```bash
ls -l /sys/class/drm/card*/device/driver
```

If the line for `card0` ends in `nvidia`, and your port is on the same card, such as `card0-HDMI-A-1`, keep the chip awake:

```bash
echo on | sudo tee /sys/class/drm/card0/device/power/control
```

Then unplug the monitor and plug it in again. Use your own card number if it isn't `card0`.

The setting lasts until you restart. The chip uses battery while it's awake, so when you unplug the monitor, run the same command with `auto` instead of `on`. The report describes a way to do this automatically while the laptop is charging, but doesn't include the whole script. The problem has been [reported to NVIDIA](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1612).

### A DisplayLink dock

Some docks send the picture over ordinary USB, using a technology called DisplayLink. Omarchy doesn't include the driver. With the dock plugged in, run:

```bash
grep -l 17e9 /sys/bus/usb/devices/*/idVendor
```

If this prints a line, you have a DisplayLink device.

**Secure Boot blocks its driver.** Since the kernel that came with Omarchy 4.6, the driver refuses to load, and [arons2550's two monitors stopped working](https://github.com/omacom/omarchy/issues/22215) after the update. For now you have to choose between Secure Boot and the dock. A [driver that works with both](https://github.com/omacom/omarchy-pkgs/pull/5161) is in review.

If Secure Boot is off, install the driver from the AUR, the collection of packages that Arch users maintain:

```bash
omarchy update
sudo pacman -S --needed linux-omarchy-headers dkms
yay -S evdi-dkms displaylink
sudo systemctl enable --now displaylink.service
```

If the update asks you to restart, do that before you go on. The first package is for Omarchy's standard kernel. If you installed a different one, get the headers that match it.

These steps come from [lordyoyi, who used them for a small DisplayLink screen](https://github.com/omacom/omarchy/discussions/8105) on Omarchy 4.0.3. We changed the first package to match the kernel Omarchy uses now. That screen appeared as `DVI-I-1`. We haven't seen the same steps confirmed on a dock.

### A monitor that worked until you unplugged it {#a-monitor-that-worked-until-you-unplugged-it}

Omarchy 4.0.3 and 4.0.4 had a bug that could leave a monitor dead after you unplugged it, often with a dock. [Omarchy 4.0.5 fixed it](https://github.com/omacom/omarchy/issues/11019). Run `omarchy version`. If yours is older than that, update and restart.

If you're up to date and it still happens, restart with the monitor connected. Some laptops [lose the port after sleep](https://github.com/omacom/omarchy/issues/13330) in a way that only a restart clears.

## The monitor is listed at 0x0 {#the-monitor-is-listed-at-0x0}

This means the desktop knows about the monitor but couldn't agree on a picture size with it. It can happen when the monitor was off while the computer started.

Turn the monitor on and wait a minute. Omarchy looks for this problem and tries again by itself, after a few seconds at first and then once a minute.

If it stays at `0x0`, save your work, log out and log back in. That was the only thing that worked for travisdieckmann, whose two monitors [came back dead from a KVM switch](https://github.com/omacom/omarchy/issues/13073). If you can't see the desktop, [use a text screen](#if-its-your-only-screen).

On Omarchy 4.0.3 or 4.0.4, `0x0` can also come from [a bug that an update fixes](#a-monitor-that-worked-until-you-unplugged-it).

## The monitor is listed but black {#the-monitor-is-listed-but-black}

Here the desktop believes everything is fine, so it won't try again by itself. If the monitor's power button didn't help, turn its picture off and on from the computer. Replace `DP-1` with your monitor's name in both places, then paste all three lines together:

```bash
hyprctl dispatch 'hl.dsp.dpms({ action = "disable", monitor = "DP-1" })'
sleep 3
hyprctl dispatch 'hl.dsp.dpms({ action = "enable", monitor = "DP-1" })'
```

If the name is wrong, every screen goes dark for three seconds. If one stays dark, press a key.

This worked for [felixqdev on NVIDIA](https://github.com/omacom/omarchy/issues/12366), and for ZhangHang on AMD, whose screen was half black. It doesn't always work. For aaugmentum it worked once and then failed, but switching to a lower refresh rate and back worked four times out of four.

### Lower the refresh rate

If the screen is still black, or goes black again after each lock or sleep, try a lower refresh rate. A fast rate needs a better connection, and a cable, port or dock may not quite manage it.

Press `Super + Ctrl + D`, choose the monitor and pick a lower rate. You can also use a terminal. Copy a mode from the `availableModes` line that `hyprctl monitors all` prints, including the decimals but without `Hz`:

```bash
omarchy hyprland monitor resolution --monitor HDMI-A-1 2560x1440@59.95
```

If the monitor lists `59.95`, asking for `60` fails. If you leave the rate out, you get the fastest one.

kaiquen's Samsung monitor [stayed black after every lock at 360 Hz](https://github.com/omacom/omarchy/issues/11977). At 240 Hz it had worked for about three weeks when they reported back.

### Two monitors on one dock

A dock shares one connection between its monitors. If one of them goes black when both are on, lower the rate on **both**. One of sgruendel's two 4K monitors [went black at 100 Hz](https://github.com/omacom/omarchy/issues/22513) on Omarchy 4.6, and setting both to 60 Hz fixed it. They later got 100 Hz back with a custom timing, which is in the report.

You can also plug one monitor straight into the laptop, so that the dock carries only one picture.

### After you switch from Mirror to Extend

If the monitor was mirroring your laptop when it was connected, choosing **Extend** can [leave it blank](https://github.com/omacom/omarchy/issues/21919). Keep it on **Extend**, unplug the cable and plug it in again. The fix has to come from Hyprland.

## A setting turned it off {#a-setting-turned-it-off}

If the second command says `disabled: true`, look for a line with `disabled = true` in this file:

```bash
grep -n disabled ~/.config/hypr/monitors.lua
```

Lines that start with `--` are only examples. Remove the one that names your monitor, save the file and run `hyprctl reload`.

If you still have a `monitors.conf`, it does nothing. Omarchy 4 reads `monitors.lua` instead.

## The screen went black when you changed the resolution

Unplug the monitor. Omarchy saves a new resolution before it knows whether it works, so a bad one [comes back after a restart](https://github.com/omacom/omarchy/issues/22095). cateim ran into this on an older NVIDIA laptop, where the whole desktop froze.

With the monitor still unplugged, open the file where Omarchy keeps these choices:

```bash
nvim ~/.local/state/omarchy/monitors/settings
```

If it's your only monitor, plug it back in and use [a text screen](#if-its-your-only-screen) for this.

Each line is for one monitor. It ends with the make, model and serial number, such as `LG Electronics LG ULTRAWIDE`, not with the port. Delete the line for the one that fails and save the file. Restart, then plug the monitor in. You will need to set its scale and position again. A [fix is in review](https://github.com/omacom/omarchy/pull/24247).

## The monitor blinks on and off while locked

Some HDMI monitors disconnect when they go to sleep and reconnect a moment later. Omarchy takes that for a new monitor and lights it up again, [over and over](https://github.com/omacom/omarchy/issues/13812). This is a known bug, and Omarchy 4.6 still has it. A [fix for AMD graphics](https://github.com/omacom/omarchy/pull/13129) is in review.

If your monitor also has a DisplayPort socket, try that. BoldRobb has one monitor on each, and only the HDMI one blinks.

## Use only the external monitor

Wait until the external monitor shows a picture, because Omarchy can't tell when a connected monitor is black. Then press `Super + Ctrl + Delete` to turn the laptop's screen off. Press it again to turn it back on. You can also close the lid. On battery, a closed laptop may go to sleep if the monitor disconnects for a moment, so stay on the charger. Here is [how the lid works](/blog/omarchy-suspend-on-lid-close).

When you unplug the monitor, the laptop's screen should come back within a few seconds. If you closed the lid, open it **before** you unplug. On azzouzidk's Framework, unplugging first put the laptop to sleep [with no screen turned on](https://github.com/omacom/omarchy/issues/13300), and it woke up black.

If the laptop's screen stays black after you unplug every other monitor, press `Super + Ctrl + Delete` once. With nothing else connected, Omarchy won't turn off the last screen, so this is safe to try.

## If the monitor works but looks wrong

- **Everything is too big or too small:** [change the scale](/blog/omarchy-scaling).
- **The mouse leaves on the wrong side:** press `Super + Ctrl + D` and drag the screens into the order they have on your desk.
- **It shows a copy of the laptop:** choose **Extend** in the same panel, or press `Super + Ctrl + Alt + Delete`.
- **There is a picture but no sound:** choose the monitor in the audio panel, or see [how to get sound over HDMI](/blog/omarchy-sound-not-working#no-sound-over-hdmi).
- **Your windows are on the other screen:** each monitor has its own workspaces 1 to 10. `Super + Shift + Alt + Arrow` moves a workspace to the monitor on that side.

The [monitors page of the manual](https://omarchy.org/manual/monitors/) covers brightness, rotation and arranging more than two screens.

## How we checked this

We read the scripts in Omarchy 4.6.3 that find, set up and recover monitors, and the parts of Hyprland 0.57.2 they rely on. We ran the resolution command against a stand-in for Hyprland, and Omarchy's own tests for monitors at `0x0` and for unplugging. They passed.

We did not test any of this on a real monitor, dock or graphics card. The fixes for hardware problems come from people who reported that they worked, and we link to each report. Your hardware may behave differently.

Is your monitor still black? [Send us what the two commands print](/contact), along with your computer, dock and monitor models.
