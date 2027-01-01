+++
title = "Omarchy stuck on a black screen or logo: how to fix it"
slug = "omarchy-black-screen"
description = "Omarchy black at startup, frozen on a logo, or back at the login screen? See which step it stops at, then use the fix for that step."
author = "Omarchy Dispatch"
date = "2027-01-01"
draft = false
+++

Wait two minutes first. A slow USB device can [hold up the start for more than a minute](https://github.com/omacom/omarchy/issues/23856). If nothing changes, find the last thing you saw:

| Where it stops | What to do |
| --- | --- |
| Black, or the computer maker's logo, and you never get to type the disk password | [Get past the disk password](#before-the-disk-password) |
| You typed the disk password, then it went black or the logo stayed | [Find out why the desktop didn't start](#after-the-disk-password) |
| Your login password is accepted, but the login screen comes back | [Fix a login loop](#the-login-screen-comes-back) |
| Black, and your computer doesn't ask for a disk password | [Start without a disk password](#no-disk-password) |
| It began right after an update | [Start an older snapshot](#it-began-after-an-update) |
| The USB installer is black | [Try a newer installer](#the-usb-installer-is-black) |
| It goes black after sleep or on the lock screen | [Wake the screen](#after-sleep-or-on-the-lock-screen) |

If you run Omarchy in VirtualBox or VMware, use [our virtual machine guide](/blog/omarchy-virtual-machine) instead. The cause is different.

This guide was checked against the source of Omarchy 4.6.3.

## It began after an update {#it-began-after-an-update}

Omarchy normally saves a snapshot of the system before each update, and you can start the computer from it. This is the quickest way back to a working desktop, and it also tells you whether the update is to blame.

**Did the screen go black while the update was still running?** Don't turn the computer off yet, because that can leave the system half updated. Press `Ctrl + Alt + F2` to see if you get a text login, and give the update at least 15 minutes to finish.

1. Turn the computer off. If it doesn't react, hold the power button.
2. Turn it on and hold `Space`. If no menu appears, try again and press any key as soon as the maker's logo goes away. Which one works depends on your boot menu.
3. Choose the snapshot from before the update.

System changes you make inside a snapshot are gone when you restart. To keep the working system, you have to restore it. Read [how to restore a snapshot](/blog/omarchy-rollback-update) first, because a restore can also turn back Docker data.

If the snapshot is black too, the update probably isn't the cause. Carry on with the section for your step.

## You never get to type the disk password {#before-the-disk-password}

Omarchy 4.6 has a new unlock screen, and on some computers it stays invisible. Most of the reports we found are from computers with an NVIDIA card. The computer may be waiting for your password even though you can't see it.

Try these in order. None of them works on every computer, so if nothing happens after a minute, go to the next one:

1. **Type your disk password anyway** and press `Enter`. This works on [a Razer Blade 15 with 4.6.3](https://github.com/omacom/omarchy/issues/22440#issuecomment-8284736823) and worked on [an ASUS Zephyrus G16](https://github.com/omacom/omarchy/issues/21731).
2. **Restart and press `Esc`** when the screen should be asking. That closes the new screen and asks for the password in plain text. It [works on a PC with an RTX 5070 Ti](https://github.com/omacom/omarchy/issues/22058).
3. **Restart with less plugged in.** Open the laptop's lid and unplug docks, extra monitors and USB devices you don't need. One ThinkPad [only starts without its dock](https://github.com/omacom/omarchy/issues/22246).
4. **[Start an older snapshot](#it-began-after-an-update).** One from Omarchy 4.5 or earlier still has the old unlock screen. You may not have one, because Omarchy keeps only five.

If your boot menu is Limine, which older installs, BIOS computers and Intel Macs use, you can also turn the new screen off for one start:

1. Press any key as soon as Limine appears. You have about a second.
2. Use the arrow keys to select the line under Omarchy, and press `E`.
3. At the end of the line that contains `cmdline`, add a space and `plymouth.enable=0`.
4. Press `F10`. If that does nothing, press `Ctrl + X`, which is what [worked on a ThinkPad T14](https://github.com/omacom/omarchy/issues/21858#issuecomment-7486963186).

Most new installs use a different menu, systemd-boot, and Omarchy locks it against edits.

If nothing here works, don't reinstall yet. Your files are still on the disk. Ask in the [Omarchy Discord](https://omarchy.org/discord) or [tell us](/contact) which computer you have.

### Turn the new unlock screen off for good

Do this only after starting Omarchy normally, not from a snapshot. If a snapshot is the only thing that starts, [restore it](/blog/omarchy-rollback-update) first. Then open a terminal and run:

```bash
sudo omarchy-boot-cmdline set no-splash plymouth.enable=0
sudo omarchy-boot-rebuild
```

If the second command ends with an error, don't restart until you've fixed it. Otherwise, your computer now asks for the disk password in plain text. The picture you see while shutting down goes away too.

This setting [brought back an RTX 3080 PC](https://github.com/omacom/omarchy/issues/22440#issuecomment-7578959829) that had gone black at least three times. It doesn't fix everything: an [RTX 5080 PC stayed black](https://github.com/omacom/omarchy/issues/22058#issuecomment-8117092360) with it. Two days later, that PC [showed the password screen again](https://github.com/omacom/omarchy/issues/22058#issuecomment-8201490619), and nobody knows why.

**Do you use a keyboard that isn't US?** Run `cat /etc/vconsole.conf`. If it has a `KEYMAP` line other than `us` but no `XKBLAYOUT` line, you have [a known cause of the black screen](https://github.com/omacom/omarchy/issues/21135). Turning the new unlock screen off avoids it.

Omarchy's developers have [rewritten the unlock screen](https://github.com/omacom/omarchy/pull/21888), but the new version isn't in 4.6.3. In its test version, the screen came back on both the [Razer](https://github.com/omacom/omarchy/issues/22440#issuecomment-8285099849) and the [ASUS](https://github.com/omacom/omarchy/issues/21731#issuecomment-7498660003). Each was a single computer, and [a PC with three monitors still got stuck](https://github.com/omacom/omarchy/issues/22058#issuecomment-7525159296). When the new version reaches you in an update, undo the setting:

```bash
sudo omarchy-boot-cmdline unset no-splash
sudo omarchy-boot-rebuild
```

## Your computer doesn't ask for a disk password {#no-disk-password}

Some computers were set up without disk encryption, so there is nothing to type.

1. Unplug docks and extra monitors, then restart. One Steam Deck [froze on most starts](https://github.com/omacom/omarchy/issues/21748) with its dock attached, and on none without it.
2. If it's still black, press `Ctrl + Alt + F2`. If you get a text login, [follow the next section](#after-the-disk-password).
3. If you don't, [start an older snapshot](#it-began-after-an-update).

## It goes black after the disk password {#after-the-disk-password}

Omarchy may be running without a picture. Press `Ctrl + Alt + F2`. On some laptops you also need to hold `Fn`. If that screen stays black, try `F3` instead of `F2`.

**If you get a text login**, type your username and password, then run:

```bash
Hyprland --version
```

Hyprland is the program that draws the desktop.

- **It prints an error about "shared libraries".** An update was probably cut off halfway. That happened on [a MacBook Air in December](https://github.com/omacom/omarchy/issues/24818), and [starting the snapshot from before the update](#it-began-after-an-update) fixed it.
- **It prints a version number.** The program itself can start, so check the graphics driver next if you have an NVIDIA card:

```bash
journalctl -k -b --no-pager | grep -i -A 2 "api mismatch"
```

If this prints anything, the two halves of the NVIDIA driver [don't match](https://github.com/omacom/omarchy/issues/15921). [Start the older snapshot](#it-began-after-an-update). That got n4zguu1 [back to the desktop](https://github.com/omacom/omarchy/issues/15921#issuecomment-6261505804) after an update failed to build the driver. If it prints nothing, this isn't the problem.

To see what the desktop said before it stopped, run:

```bash
journalctl -b -t uwsm_hyprland.desktop -t omarchy-session --no-pager | tail -n 30
```

**If you only see a mouse pointer or wallpaper**, the desktop is running but the bar and menu are not. Log in on the text screen and start them again:

```bash
omarchy restart shell
```

Then go back with `Ctrl + Alt + F1`.

**If you get no text screen either**, hold the power button to turn the computer off and [start an older snapshot](#it-began-after-an-update).

### Check your cables and graphics chips

On a desktop PC, the monitor cable should go into the graphics card, not the motherboard. If you have several monitors, start with just one.

On a 2015 13-inch MacBook Pro, the desktop started while the built-in screen stayed off. [Plugging in an HDMI screen woke it](https://github.com/omacom/omarchy/issues/13510). That report is from Omarchy 4.0.

If another screen works, follow [the external monitor guide](/blog/omarchy-external-monitor-not-working). If Omarchy has never shown a desktop on this computer, check [whether its graphics chip is supported](/blog/omarchy-system-requirements).

## The login screen comes back {#the-login-screen-comes-back}

**If the password box turns red**, Omarchy didn't accept the password. Ten wrong tries lock your account for two minutes, and the screen doesn't tell you. Holding `Enter` on an empty box [counts as wrong tries too](https://github.com/omacom/omarchy/issues/23115). Wait two minutes without typing anything, then try once.

**If the password works but you land on the login screen again**, a file that runs at login is often to blame. Press `Ctrl + Alt + F2`, log in, and run:

```bash
journalctl --user -b -t uwsm_env-preloader --no-pager
```

Look for an error that names a file:

- **A file in `~/.config/uwsm/env.d/`.** Move it out of that folder. Omarchy's manual has [the exact commands](https://omarchy.org/manual/troubleshooting/).
- **A line in `~/.profile`.** Tools such as Rust and uv add lines there that load another file, like `. "$HOME/.cargo/env"`. If that file is gone, [the login stops](https://github.com/omacom/omarchy/issues/8669). Open the file with `nvim ~/.profile`, put a `#` in front of the line and save.

Then restart. A snapshot won't help here, because it doesn't change the files in your home folder.

If there is no error, [check Hyprland and the graphics driver](#after-the-disk-password).

## The USB installer is black {#the-usb-installer-is-black}

Download the newest installer and write it to the USB stick again. Installers for Omarchy 4.0 went black on some NVIDIA RTX 50 cards, and [the one for 4.6.0 started on an RTX 5060](https://github.com/omacom/omarchy/issues/7045#issuecomment-7536487686).

If the computer doesn't start from the stick at all, [check that Secure Boot is off and that your computer is supported](/blog/omarchy-system-requirements).

## It goes black after sleep or on the lock screen {#after-sleep-or-on-the-lock-screen}

Press a key and wait a minute. In 4.6, a laptop that was already locked and dark when it went to sleep can [stay black for up to 50 seconds](https://github.com/omacom/omarchy/issues/22235) after it wakes. In that report, typing the password without seeing it worked.

If it stays black, press `Ctrl + Alt + F2`, wait three seconds and press `Ctrl + Alt + F1`.

With NVIDIA cards, the bar and menus can also [freeze after you unlock](https://github.com/omacom/omarchy/issues/19125) a computer that was asleep. That bug is still open. Before you restart and lose unsaved work, press `Ctrl + Alt + F2`, log in and run:

```bash
omarchy restart shell
```

Give it two minutes, then go back with `Ctrl + Alt + F1`. The command refuses to run while the lock screen is still working.

## How we checked this

We read the parts of Omarchy 4.6.3 that draw the unlock screen, choose the boot menu and start the desktop. We ran its setting command with test folders for both boot menus, and ran the startup check that decides whether to show the unlock screen. With `plymouth.enable=0`, it doesn't start.

We did not reproduce a black screen on a real computer. The fixes for particular computers come from their owners, and we link to each report. We checked those reports on January 1, 2027.

Still stuck? [Tell us](/contact) your computer's model, its graphics card and the last thing you saw on the screen.
