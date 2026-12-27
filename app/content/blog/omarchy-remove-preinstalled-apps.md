+++
title = "How to remove preinstalled apps from Omarchy"
slug = "omarchy-remove-preinstalled-apps"
description = "Remove Preinstalls clears 13 apps and 14 web apps from Omarchy, plus any web apps you added. See what goes, what stays and how to remove the rest."
author = "Omarchy Dispatch"
date = "2026-12-23"
updated = "2026-12-27"
draft = false
+++

To remove the preinstalled apps from Omarchy, press `Super + Space` and choose **Remove > Preinstalls**. It uninstalls 13 apps, deletes 14 web apps and turns off their shortcuts.

On a new computer, that's all you need. If you have used Omarchy for a while, [back up your own web apps](#back-up-your-own-web-apps-first) first, because the same command deletes those too.

It also leaves some large apps behind, including Chrome and an AI coding agent. The steps for those are [below](#remove-what-it-leaves-behind).

This guide was checked against the source of Omarchy 4.6.3, the standard edition for Intel and AMD computers.

## What Remove Preinstalls deletes

| Type | What goes |
| --- | --- |
| Large apps | LibreOffice, Obsidian, Aether, Pinta |
| Small apps | cliamp, Omacut, Monologue, Omacalc, Omawrite, Hype, Signed, Fantasi, Flowtunes |
| Web apps | Basecamp, ChatGPT, Discord, Google Contacts, Google Maps, Google Messages, Google Photos, HEY, Netflix, Spotify, WhatsApp, X, YouTube, Zoom |
| Also deleted | Every web app and terminal app launcher you added yourself |

Your documents and the apps' settings in your home folder stay.

We added up the package sizes. The apps and the packages only they use take about 1.2 GiB, out of about 8.3 GiB for a new install. LibreOffice and Obsidian make up three quarters of that.

If you have already updated Omarchy, you won't get the space back at once. It keeps up to five [snapshots of the system](/blog/omarchy-rollback-update), and the older ones still contain the apps. The space comes back as new updates push those snapshots out.

## Back up your own web apps first {#back-up-your-own-web-apps-first}

Omarchy can't tell a web app you added from one it came with, so it deletes both. The same goes for launchers made with **Install > TUI**. IvyWi [reported this in March](https://github.com/omacom/omarchy/issues/4830), and the message that asks you to confirm still doesn't mention it.

Copy your launchers and their icons somewhere safe:

```bash
mkdir -p ~/launcher-backup
cp -r ~/.local/share/applications \
  ~/.local/share/icons/hicolor/256x256/apps \
  ~/launcher-backup/
```

Then run **Remove > Preinstalls**, and copy back the ones you want. For a web app called "My Wiki":

```bash
cp ~/launcher-backup/applications/"My Wiki.desktop" \
  ~/.local/share/applications/
cp ~/launcher-backup/apps/my-wiki.png \
  ~/.local/share/icons/hicolor/256x256/apps/
```

Icon names are in lowercase, with hyphens for spaces. If you can't find the icon there, the web app may date from Omarchy 3, which kept icons in another folder. Restore it like this:

```bash
mkdir -p ~/.local/share/applications/icons
cp ~/launcher-backup/applications/icons/"My Wiki.png" \
  ~/.local/share/applications/icons/
```

## Remove what it leaves behind {#remove-what-it-leaves-behind}

On a new install, these stay after Remove Preinstalls. If yours is older, you may find Chromium or Voxtype in the same menus instead.

| App | Size | How to remove it |
| --- | --- | --- |
| Google Chrome | 459 MiB | **Remove > Browser > Chrome** |
| Superwhisper (dictation) | 214 MiB | **Remove > Dictation > Superwhisper** |
| Pi (AI coding agent) | 125 MiB | `omarchy pkg drop pi-coding-agent` |
| LocalSend (file sharing) | 69 MiB | `omarchy pkg drop localsend` |
| Herdr (terminal workspaces) | 24 MiB | `omarchy pkg drop herdr` |

`omarchy pkg drop` doesn't ask you to confirm, so check the name before you press Enter.

**Before you remove Chrome, choose another browser.** New installs have used Chrome since Omarchy 4.6.0, and older ones have Chromium. This installs Firefox and makes it the default:

```bash
omarchy default browser firefox
```

Web apps can't run in Firefox. With Firefox as your default, Omarchy opens them in Chrome or Chromium and ignores other browsers, even Brave or Edge. If you keep any web apps, install Chromium too (`omarchy install browser chromium`), or make Brave or Edge your default instead.

**Herdr's icon stays in the app list** after you uninstall it. Right-click the icon there and choose **Uninstall**.

## Remove the AI features

Omarchy has no single switch for this. These steps clear out the main ones on a new install:

1. Run **Remove > Preinstalls** to remove the ChatGPT web app, and the ChatGPT and Grok shortcuts.
2. Remove Pi and Superwhisper as shown above.
3. Hide the agents icon in the top bar with `omarchy plugin disable omarchy.agents`. To bring it back, use `enable` instead of `disable`.
4. Remove the **Agent** icon from the app list, the same way as Herdr's.
5. Turn off two shortcuts that open an agent. The second one is for the drop-down console, which starts an agent when it opens empty. Add these lines to `~/.config/hypr/bindings.lua`:

```lua
hl.unbind("SUPER + SHIFT + CTRL + A")
hl.unbind("SUPER + code:49")
```

**An update may have installed more agents.** iHat3Microsoft went from 4.0.5 to 4.6.1 and [got Claude Code, Codex and Muse Code](https://github.com/omacom/omarchy/issues/24048) without asking for them. The update had found old copies that earlier versions of Omarchy set up. The same step is still in 4.6.3. You can remove each one under **Remove > AI > CLI**, which keeps your sign-ins in case you want it back.

## Remove one app at a time

- **An app:** press `Super + Alt + Space` for the app list, right-click the app, choose **Uninstall** and confirm. For installed programs, a terminal then opens and asks again.
- **A web app:** choose **Remove > Web App** in the Omarchy menu.
- **Several packages:** choose **Remove > Package**. Mark each one with `Tab`, then press `Enter`.

Be careful with that last list. It shows parts of the system as well as apps, and `Enter` removes your choices without asking you to confirm. Some system packages are refused because others need them, but not all. Only remove names you recognize, and never pick `omarchy`, `networkmanager` (your Wi-Fi) or anything that starts with `linux`.

If you see a message that removing a package "breaks dependency", something else still needs it. Docker does this because of its firewall add-on, so remove both together:

```bash
omarchy pkg drop docker ufw-docker
```

## Fix the shortcuts afterwards

**You removed one app, and its shortcut is still there.** josiahkeller uninstalled Obsidian, and `Super + Shift + O` [kept showing an error](https://github.com/omacom/omarchy/discussions/7801#discussioncomment-20210750). For a web app, the shortcut still opens the site. Turn it off in `~/.config/hypr/bindings.lua`:

```lua
hl.unbind("SUPER + SHIFT + O")
```

To put another app on that key, use `o.rebind`, as shown in our [guide to changing keybindings](/blog/omarchy-change-keybindings).

**You ran Remove Preinstalls, and an app you kept lost its shortcut.** Tmux and Herdr [stay installed](https://github.com/omacom/omarchy/issues/12000), but their shortcuts go with the rest. So do the ones for 1Password, Signal, Spotify and Docker, even if you installed those apps yourself. Add back the ones you use, for example:

```lua
o.bind("SUPER + ALT + RETURN", "Tmux", { omarchy = "terminal-tmux" })
o.bind("SUPER + CTRL + RETURN", "Herdr", { omarchy = "terminal-herdr" })
o.bind("SUPER + SHIFT + G", "Signal", { omarchy = "signal" })
```

## If the apps come back

Most updates leave removed apps alone, but a big one can add some back. Updating to 4.6 installs Pi, for example. These bring apps back too:

| What you did | What comes back |
| --- | --- |
| Restored an older system snapshot | The apps that were installed when it was taken |
| Upgraded from Omarchy 3 | The default apps and web apps |
| Changed the region with `omarchy region set` | The web apps |
| Ran `omarchy reinstall` | The default apps and web apps, and your settings are reset |

**Remove > Preinstalls** may be missing from the menu, because Omarchy [still has the apps marked as removed](https://github.com/omacom/omarchy/issues/7107). Run it from a terminal instead:

```bash
omarchy remove preinstalls
```

It deletes your own web apps again, so make a new backup first.

Updates also bring new default apps from time to time. Fantasi and Flowtunes arrived that way. If you used Remove Preinstalls, updates skip those two, but they can still add others, such as Pi. If you removed apps one at a time, expect all the new ones.

## Get everything back

Choose **Install > Preinstalls**. It reinstalls the apps, the web apps and the shortcuts. It can't restore web apps you added yourself, so keep your backup.

## Can you install Omarchy without the extra apps?

No. People have asked for a minimal install, and in October 2025 Omarchy's creator, David Heinemeier Hansson, [answered](https://github.com/omacom/omarchy/discussions/1155#discussioncomment-14784131): "Bare mode is not coming back." His advice was to uninstall what you don't want. If you'd rather start with less and build up, see [how CachyOS compares](/blog/omarchy-vs-cachyos).

The best time to do that is right after you install, before you add web apps of your own.

## How we checked this

We ran Omarchy 4.6.3's own remove and restore scripts in a test folder, with two launchers of our own added. The step that uninstalls packages was replaced with a stand-in. We also ran the backup commands and loaded the shortcut examples with Omarchy's shortcut files.

The sizes come from the package lists in Omarchy's stable repository on December 23, 2026. They include supporting packages that nothing else in a new install needs, so yours may differ. We did not uninstall the apps on a real computer.

Did something else break, or come back? [Tell us](/contact).
