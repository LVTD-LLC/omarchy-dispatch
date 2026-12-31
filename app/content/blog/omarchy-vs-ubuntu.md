+++
title = "Omarchy vs Ubuntu: which one should you use?"
slug = "omarchy-vs-ubuntu"
description = "Omarchy is a keyboard-driven desktop with newer software. Ubuntu is steadier and works with more. How they compare, and how to run both safely."
author = "Omarchy Dispatch"
date = "2026-12-31"
draft = false
+++

**Pick Omarchy** if you want to run your computer from the keyboard, like newer software, and are happy to learn a different way of working.

**Pick Ubuntu** if you want a desktop that works the way you expect, five years of updates without big changes, or software that a company only supports on Ubuntu.

Speed shouldn't decide it. In a December test of both on one new laptop, Omarchy was only slightly faster than the latest Ubuntu.

If you plan to keep both on one drive, read [how to do it safely](#both) first. Omarchy's installer can make an existing Ubuntu unreadable if you resize it in the wrong place.

We compared Omarchy 4.6.3 with Ubuntu 26.04 LTS, the current long-term version, and Ubuntu 26.10, the newest one. We used each project's own documentation, code and package lists. We didn't run our own speed tests.

## The main differences

| | Omarchy | Ubuntu |
| --- | --- | --- |
| Desktop | Hyprland. Windows arrange themselves and you mostly use shortcuts | [GNOME](https://ubuntu.com/download/desktop). Windows overlap, and you can snap them into place with the mouse |
| Built on | Arch Linux | Its own packages, based on Debian |
| Updates | [Small and constant](https://omarchy.org/manual/updates/), about a month behind Arch | A new version every six months, or every two years for LTS |
| Support | No fixed end date. You keep updating | [Until April 2031](https://documentation.ubuntu.com/release-notes/26.04/) for 26.04 LTS, [July 2027](https://documentation.ubuntu.com/release-notes/26.10/) for 26.10 |
| Disk encryption | [Always on](https://omarchy.org/manual/getting-started/) | [Your choice](https://ubuntu.com/desktop/docs/en/latest/tutorial/install-ubuntu-desktop/) during install |
| Secure Boot | Off to install. You can [set it up after](https://omarchy.org/manual/security/#secure-boot) on most PCs | [Works from the start](https://documentation.ubuntu.com/security/security-features/platform-protections/secure-boot/) |
| Memory | [No minimum set](/blog/omarchy-system-requirements) | [6 GB](https://documentation.ubuntu.com/release-notes/26.04/) |
| Extra software | Arch's packages and the AUR, where anyone can upload | Ubuntu's packages, snaps, and `.deb` files from software makers |

## Speed: a small lead for Omarchy

On 1 December, Michael Larabel at Phoronix [tested Omarchy 4.5 against both Ubuntu versions](https://www.phoronix.com/review/dell-xps-14-omarchy) on a Dell XPS 14 with a new Intel processor. Across 145 tests:

- **Overall:** Omarchy was slightly faster than Ubuntu 26.10.
- **First place:** Omarchy won 64.8% of the tests and came last in 12%.
- **Building Rust software and PHP:** Omarchy won.
- **Python:** Ubuntu was usually faster.
- **Firefox:** about the same on Omarchy and Ubuntu 26.10.
- **Graphics:** Omarchy and Ubuntu 26.10 both beat Ubuntu 26.04.

The extra speed didn't use more processor power.

It was one new laptop, and new hardware often gains the most from newer software. Ubuntu 26.04 has also had [newer graphics drivers](https://launchpad.net/ubuntu/resolute/+source/mesa) since that test. On an older computer the gap may be different, and this test can't tell you how.

## How new the software is

This is what each one offered on 31 December:

| | Omarchy stable | Ubuntu 26.04 LTS | Ubuntu 26.10 |
| --- | --- | --- | --- |
| Linux kernel | 7.3.11 | 7.0 | 7.3 |
| Mesa (graphics drivers) | 26.3.1 | 26.2.4 | 26.2.4 |
| LibreOffice | 26.8.3 | 26.2.7 | 26.8.2 |
| Hyprland | 0.57.2 | 0.53.3 | 0.56.2 |

Old numbers aren't unsafe. Ubuntu adds security fixes to the versions it already has, so your apps change less.

On Omarchy, changes arrive all year. `omarchy update` tries to save a snapshot of the system first, so you can usually [go back](/blog/omarchy-rollback-update) if something breaks. It doesn't cover your personal files. Ubuntu's 26.04 desktop image doesn't include Timeshift or Snapper, the usual tools for that, but you can install Timeshift yourself.

## When Ubuntu is the better choice

- **Your work needs it.** Some companies only release or support their Linux software for Ubuntu. Check your VPN, security and hardware tools before you switch.
- **You want a computer tested for it.** Ubuntu has a long list of [certified laptops and desktops](https://ubuntu.com/certified). Dell sells the 2026 XPS 14 with Ubuntu. It also worked on Omarchy support for its 2026 XPS laptops, [Phoronix reports](https://www.phoronix.com/review/dell-xps-14-omarchy), but we know of no list like Ubuntu's for Omarchy.
- **Someone else will use the computer.** GNOME works much like the desktops people already know. Omarchy takes [about two weeks](https://omarchy.org/manual/coming-from-mac-or-windows/) to get used to, by its own guess.
- **It's a server.** Omarchy is a desktop. Ubuntu has a separate version for servers.

## What about Omakub? {#omakub}

Omakub was the first version of this idea: David Heinemeier Hansson's setup for Ubuntu. It's [now retired](https://omarchy.org/omakub/), and its code is archived. He says Ubuntu and GNOME kept getting in the way of what he wanted, so he moved to Arch and Hyprland and built Omarchy.

If you'd rather stay on Ubuntu, the Omakub page points to [Omabuntu](https://omabuntu.omakasui.org/), a community version by Luca Pattocchio. It works on Ubuntu 24.04 and 26.04, and its latest release came out on 30 December.

**Back up your browser first.** Omabuntu's installer [removes Snap, the apps installed with it and their data](https://github.com/omakasui/omabuntu#readme). On Ubuntu, that includes Firefox and Thunderbird. We haven't tried it.

## Moving from Ubuntu to Omarchy

You can't turn an Ubuntu install into Omarchy. You install Omarchy fresh, so copy your files to another drive first, along with your SSH keys and browser data. Copy over single settings files later, as you need them. Your Ubuntu desktop settings are for GNOME and won't do anything in Hyprland.

The commands you type most have a match:

| On Ubuntu | On Omarchy |
| --- | --- |
| `sudo apt update && sudo apt upgrade` | `omarchy update` |
| `sudo apt install gimp` | `omarchy pkg add gimp` |
| `sudo apt purge --autoremove gimp` | `omarchy pkg drop gimp` |
| `apt search gimp` | `pacman -Ss gimp` |
| `apt show gimp` | `pacman -Si gimp` |
| `apt list --installed` | `pacman -Q` |
| `dpkg -S /usr/bin/git` | `pacman -Qo /usr/bin/git` |
| `sudo do-release-upgrade` | Not needed. `omarchy update` covers it |

`omarchy pkg add` and `omarchy pkg drop` don't ask you to confirm, so check the name before you press `Return`.

PPAs and `.deb` files are made for Ubuntu and Debian. On Omarchy, press `Super + Space` and look in _Install > Package_ first. If it isn't there, try _Install > AUR_, but remember that the Arch team doesn't check what people upload there.

If you only need Ubuntu for a few commands, you can run it inside Omarchy with Docker, which is already installed:

```bash
sudo docker run --rm -it ubuntu:26.04
```

Anything you do in there is deleted when you type `exit`.

## Keeping both on one computer {#both}

Back up everything you care about to another drive before you start. Then sort out two things, because Secure Boot has to be off for the Omarchy stick:

- **Ubuntu with hardware-backed encryption:** turning Secure Boot off can make Ubuntu ask for your recovery key. If you can't find it, [make a new one](https://ubuntu.com/desktop/docs/en/latest/explanation/hardware-backed-disk-encryption/) in Ubuntu's Security Center while you can still log in.
- **Windows on the same computer:** save your BitLocker recovery key somewhere else. If Windows is on the drive you'll share, [turn BitLocker off](https://omarchy.org/manual/dual-boot-install/#bitlocker) and wait for it to finish. Suspending it isn't enough.

**The safest way is a second drive.** In Omarchy's installer, don't just press `Return`. The first drive on the list may be the one with Ubuntu on it, so check the name and size before you confirm. If the installer warns that the drive has boot files for another system, stop and choose a different one.

### Sharing one drive with Ubuntu {#one-drive}

**Don't resize Ubuntu in Omarchy's installer.** The installer can open a partition tool called `cfdisk`. Its _Resize_ option moves the end of the partition but doesn't move the files inside it, so part of Ubuntu ends up outside its own partition. In November, iandol [lost an Ubuntu install this way](https://github.com/omacom/omarchy/issues/18607). The report is still open, and so is [a proposed fix](https://github.com/omacom/omarchy-iso/pull/122). We checked the installer used for 4.6.3, and it doesn't warn you.

Make the space from an Ubuntu USB stick instead. These steps are only for an Ubuntu that **isn't encrypted**. If you type a password before Ubuntu starts, or chose encryption when you installed it, use a second drive.

1. Start your computer from the Ubuntu stick and choose **Try Ubuntu**.
2. Open **GParted**, which is on the stick. Choose the Ubuntu partition, usually the largest one marked `ext4`. If you see `crypto_LUKS` or `lvm2 pv` instead, stop and use a second drive.
3. Choose **Resize/Move** and make the partition smaller from its right-hand end. Free up at least 50 GB, the size in [Omarchy's own example](https://omarchy.org/manual/dual-boot-install/), and more if you'll keep files there. Unlike `cfdisk`, GParted [shrinks the file system inside](https://gparted.org/features.php) as well.
4. Click **Apply**. Nothing changes until you do. Keep a laptop plugged in and don't interrupt it. Leave the new space unallocated.
5. Restart into Ubuntu and check that it still works.
6. Turn off Secure Boot, start the Omarchy stick and pick your drive.
7. The next menu lists **Full disk install** first, and that erases everything. Move down to **Free space install**. Before you confirm, the screen should say "Install Omarchy in the … of free space".

**Stop if the installer only offers to overwrite the drive.** Saying yes erases Ubuntu. Either it found no free space, or the stick started in the older BIOS mode, which can't share a drive. In your computer's boot menu, pick the stick's entry marked UEFI.

If it says there isn't enough free space, go back and use GParted again. Don't choose **Open partition tool**, which is `cfdisk`.

### Choosing which one starts

Omarchy may start by default afterwards. That doesn't mean Ubuntu is gone, but don't expect one menu to list both. Omarchy's disk is encrypted, so Ubuntu's `update-grub` [can't see it](https://github.com/omacom/omarchy/issues/7846). Use your computer's own boot menu instead. It's often `F12`, `F11` or `Esc` right after you turn the computer on.

### If Ubuntu has already stopped starting

If you resized it in Omarchy's installer, turn the computer off now and don't start Omarchy again, not even once. Omarchy 4.6.3 cleans unused space on an SSD soon after its first start, and that can remove what's left of Ubuntu for good. If you've already started it, some files may still be there, but don't count on it.

In the same report, Edward-cmyk posted [recovery steps](https://github.com/omacom/omarchy/issues/18607) to run from a USB stick. The numbers in them are for one person's drive, so don't copy them as they are. We haven't tested them. If the files matter, ask a data recovery service first.

## Try both first

Both can run from a USB stick without changing your drive. On Omarchy's welcome screen, press `Space`. On Ubuntu's, choose **Try Ubuntu**. Check Wi-Fi, sound and sleep on your own computer. Here is [how to test a PC with Omarchy](/blog/omarchy-system-requirements#test-it-first).

Still choosing between Arch-based systems? We also compared [Omarchy and CachyOS](/blog/omarchy-vs-cachyos).

## How we checked this

We read the Omarchy 4.6.3 manual, source and installer, and Ubuntu's documentation and release notes. The version table comes from both projects' package lists on 31 December 2026. The speed results are from Phoronix, and the disk problems are from the people who reported them. We didn't install either system, resize a real drive or run Omabuntu.

Omarchy Dispatch covers Omarchy, but it isn't part of the Omarchy project or Ubuntu. If something here is wrong, [tell us](/contact).
