+++
title = "Omarchy vs CachyOS: which one should you install?"
slug = "omarchy-vs-cachyos"
description = "Omarchy is a finished desktop. CachyOS is a fast base you shape yourself. How they compare on speed, gaming and updates, and why not to stack them."
author = "Omarchy Dispatch"
date = "2026-12-27"
updated = "2026-12-31"
draft = false
+++

**Pick Omarchy** if you want a finished, keyboard-driven desktop and are happy to let someone else make the choices.

**Pick CachyOS** if you want to choose your own desktop, if gaming comes first, or if you want every last bit of speed.

Both are built on Arch Linux, so most of the same software runs on both. Speed is a weak reason to choose. In the one test we found of both on the same computer, CachyOS came out only slightly ahead overall. The bigger difference is who decides how your computer works.

We compared Omarchy 4.6.3 with the CachyOS November 2026 release, using each project's own documentation, code and package lists. We didn't run our own speed tests.

## The main differences

| | Omarchy | CachyOS |
| --- | --- | --- |
| Desktop | One: Hyprland with Omarchy's own bar, menu and apps | [17 or more](https://cachyos.org/download/), including KDE Plasma, GNOME and Hyprland |
| Disk encryption | [Always on](https://omarchy.org/manual/getting-started/) | Your choice during install |
| File system | Btrfs, which can save snapshots | [The same by default](https://wiki.cachyos.org/installation/filesystem/), or four others |
| Packages | Mostly Arch's own, about a month behind | [Rebuilt for newer processors](https://wiki.cachyos.org/features/optimized_repos/), close to current Arch |
| Undo a bad update | Snapshot before each Omarchy update | [Snapshots around every package change](https://wiki.cachyos.org/configuration/btrfs_snapshots/) by default |
| Handhelds | A community script for the Steam Deck | [Its own edition](https://wiki.cachyos.org/installation/installation_handheld/) for Steam Deck, ROG Ally and Legion Go |
| ARM computers | [M1 to M3 Macs](https://omarchy.org/manual/mac-support/), some Snapdragon laptops, NVIDIA Spark, Raspberry Pi 4 | No ARM download listed |

## Speed: closer than you might expect

CachyOS rebuilds Arch's packages to use features of newer processors, and tunes its kernel, the core of the system. Omarchy uses mostly standard Arch packages, but it has its own tuned kernel too.

In November, Michael Larabel at Phoronix [tested Arch, CachyOS and Omarchy 4.5](https://www.phoronix.com/review/cachyos-omarchy-benchmarks) on the same Framework Desktop with an AMD Ryzen AI Max+ 395. Across more than 120 tests:

- **Overall:** CachyOS was first, with a slight lead over the other two.
- **Building software, Python and PHP:** CachyOS won.
- **Most file compression tests with Zstandard:** Omarchy had a slight lead.
- **Firefox:** CachyOS and Omarchy competed for first place.
- **Graphics:** Omarchy was slowest.

Each system ran with its default settings, and three differences matter:

- **Power:** Omarchy used the performance setting, the others balanced. Larabel says that may explain Omarchy's lead in file compression.
- **Desktop:** Omarchy ran Hyprland, the others KDE Plasma. He suspects that is behind the slower graphics.
- **Kernel:** CachyOS was already on Linux 7.3, the others on 7.2.

It was also one computer, and Omarchy has changed since. Its kernel is now [7.3.11 with the BORE scheduler](https://github.com/omacom/omarchy-pkgs/blob/master/pkgbuilds/linux-omarchy/PKGBUILD), which favors apps you're actively using. We didn't find a newer test of both.

## Gaming

CachyOS is the safer pick if games come first. It has a [gaming guide](https://wiki.cachyos.org/configuration/gaming/), its own version of Proton (the tool that runs Windows games) and an edition for handhelds. You can also choose KDE Plasma, the desktop on the two systems that did better in those graphics tests. CachyOS's own guide warns that the gain in frame rate can be small, or nothing at all.

Omarchy is still fine for games. Its menu installs Steam, Epic Games, Battle.net, Heroic and Lutris for you. If Steam opens at twice the normal size, here is [how to fix it](/blog/omarchy-scaling).

**Fortnite** works on both, in Epic's [Linux beta](https://onlineservices.epicgames.com/news/eac-linux-v2-brings-fortnite-to-linux-in-beta). Both need Secure Boot, a startup check that you turn on in your computer's own settings:

- **Omarchy** can run it on its [normal kernel](https://omarchy.org/manual/security/) once Secure Boot is on. On older installs, setting that up deletes your earlier snapshots and can't be undone.
- **CachyOS** has [a separate kernel for it](https://wiki.cachyos.org/configuration/easy_anti_cheat/), so you restart into that one to play.

Read the whole guide before you change anything. If you also use Windows, save your BitLocker recovery key first, or you could lose access to your files. Don't try it on a Steam Deck. CachyOS warns that it can stop the device from starting.

## Updates

Omarchy's stable version [holds Arch packages back by about a month](https://omarchy.org/manual/updates/), to catch problems before they reach you. It ships its own newer copies of some things, including the kernel, web browsers and NVIDIA drivers. You update with `omarchy update`, which takes a snapshot first.

CachyOS stays close to current Arch. New versions arrive sooner, and so can new bugs.

On 27 December, you could see the gap in the package lists:

| | Omarchy stable | CachyOS |
| --- | --- | --- |
| Linux kernel | 7.3.11 | 7.4.0 |
| Firefox | 162.0.2 | 162.0.2 |
| Mesa (graphics drivers) | 26.3.1 | 26.3.3 |

The CachyOS column is for processors with x86-64-v3 support, which covers most PCs from the last several years, but not some budget models.

Both let you start an older snapshot if an update goes wrong. CachyOS sets this up by default, but you lose it if you pick a different file system, or a boot menu other than Limine or GRUB. On Omarchy, here is [how to roll back](/blog/omarchy-rollback-update). Snapshots undo system changes. They aren't a backup of your files.

## CachyOS with Hyprland, or Omarchy?

If you like how Omarchy tiles windows, CachyOS can install Hyprland too. It uses a ready-made shell called [Noctalia](https://wiki.cachyos.org/configuration/desktop_environments/hyprland/) for the bar and settings.

The window manager is the same, so what you're choosing is everything around it. Omarchy adds matching themes, a menu that installs apps and changes settings, and [a lot of preinstalled apps](/blog/omarchy-remove-preinstalled-apps). CachyOS gives you a lighter starting point that you finish yourself. The shortcuts differ as well, and you can [change them in Omarchy](/blog/omarchy-change-keybindings).

## Can you install Omarchy on CachyOS? {#omarchy-on-cachyos}

People do, but we wouldn't start there today. Most guides you'll find were written for Omarchy 3, and Omarchy 4 is put together differently.

- **The old command is gone.** Omarchy's online installer [was removed in June 2026](https://omarchy.org/install). Omarchy now installs from its own USB image, which sets up a whole system.
- **The best-known script is out of date.** [omarchy-on-cachyos](https://github.com/mroboff/omarchy-on-cachyos) was last changed in June, before Omarchy 4. It looks for an install file that Omarchy 4 [no longer has](https://github.com/mroboff/omarchy-on-cachyos/issues/80).
- **It can stop your computer from starting.** isaac30503 found that one Omarchy 4 package [replaces startup settings CachyOS needs](https://github.com/mroboff/omarchy-on-cachyos/issues/74) to unlock an encrypted disk. The computer can seem fine until a later update rebuilds its startup files.

**Already running Omarchy 3 on CachyOS?** Don't click _Update > Omarchy To Quattro_. The upgrade is one-way and doesn't check for CachyOS. It changes your startup files and your list of Arch download servers, and on an encrypted disk it could leave you unable to start the computer. [The same thread](https://github.com/mroboff/omarchy-on-cachyos/issues/74) shows how others upgraded by hand.

If you still want both, juliankgp wrote [an installer for Omarchy 4](https://github.com/juliankgp/omarchy-cachyos) with protection against these problems. Its author tested it on one laptop without disk encryption, on Omarchy 4.0.4, and says encrypted disks are less tested. We haven't tried it, so back up first.

### What about CachyOS packages on Omarchy?

Omarchy includes [a sample file](https://github.com/omacom/omarchy/blob/v4.6.3/config/omarchy/hooks/pre-refresh-pacman.d/add-custom-repo.sample) for adding other package sources, and it names CachyOS as an example. The catch is timing. CachyOS builds for current Arch, while stable Omarchy is about a month behind. In December, danielxxomg [ran into exactly that](https://github.com/omacom/omarchy/issues/22172#issuecomment-7562496176): CachyOS supplied newer versions of files that Omarchy's Hyprland wasn't built for.

## Try them before you decide

You can start both from a USB stick without changing your disk. On Omarchy's welcome screen, [press `Space`](https://omarchy.org/manual/getting-started/) to try the full desktop. The CachyOS stick [only includes KDE Plasma](https://wiki.cachyos.org/cachyos_basic/faq/), and you choose your desktop when you install.

Secure Boot has to be off for either stick. If your Windows drive uses BitLocker, save its recovery key before you change that. On an Apple Silicon Mac, use [Try Omarchy](https://github.com/omacom/try-omarchy) instead of a stick.

Check Wi-Fi, sound and graphics on your own computer. That will tell you more than any benchmark. For Omarchy, here is [what your computer needs and how to test it](/blog/omarchy-system-requirements).

Back up before you install either one, even next to Windows. If you keep another Linux on the same drive, [make room for Omarchy safely](/blog/omarchy-vs-ubuntu#one-drive). A full-disk install erases the drive, and CachyOS says its option to install alongside another system [isn't fully reliable](https://wiki.cachyos.org/installation/installation_on_root/).

## How we checked this

We read the Omarchy 4.6.3 manual and source, the CachyOS wiki and its November 2026 release notes. The versions in the update table come from both projects' package lists on 27 December 2026. The speed results are from Phoronix, and the problems with combining the two are from the people who reported them. We didn't install either system for this comparison.

Omarchy Dispatch covers Omarchy, but it isn't part of the Omarchy project or CachyOS. If you've used both and something here is wrong, [tell us](/contact).
