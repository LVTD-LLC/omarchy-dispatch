+++
title = "Omarchy system requirements: will it run on your PC?"
slug = "omarchy-system-requirements"
description = "Omarchy has no official minimum list. Here is what its installer checks, which graphics cards it supports, and how to test your PC without installing."
author = "Omarchy Dispatch"
date = "2026-12-31"
draft = false
+++

Omarchy should run on most 64-bit Intel and AMD computers, and people use it on some that are more than ten years old. An old graphics chip is the part most likely to stop you.

The Omarchy manual doesn't give one list of minimum requirements. We put this one together from the installer, the source code and reports from people using older computers. It covers Omarchy 4.6.3.

| Part | What you need | What we'd choose |
| --- | --- | --- |
| Processor | 64-bit Intel or AMD, or [a supported ARM computer](#arm) | Any Intel or AMD chip from the last ten years |
| Memory | No minimum set. It has been shown running on 2 GB | 16 GB, or 8 GB for lighter use |
| Disk | Just over 32 GB free, in one block, to install next to Windows. No size check for a whole disk | An SSD with 128 GB or more |
| Graphics | A chip that supports OpenGL ES 3.0 | Intel or AMD graphics, or NVIDIA GTX 16 series or newer |
| Keyboard | Wired, or wireless with a USB receiver, to type the disk password | The same |
| USB stick | 8 GB for Intel and AMD. The download is 6.5 GB | 16 GB |

The last column is our advice, not an Omarchy rule. The keyboard matters because Omarchy always encrypts the disk, and [you can't type that password on a Bluetooth keyboard](https://omarchy.org/manual/getting-started/) at startup. A laptop's own keyboard is fine.

## Test your computer first {#test-it-first}

You can answer most of this without installing anything. The Intel and AMD version of Omarchy can run from a USB stick without touching your disks:

1. [Download the x86 version](https://omarchy.org/) and write it to a USB stick. This erases the stick.
2. If you use Windows with BitLocker, save your recovery key somewhere else, then [suspend BitLocker](https://omarchy.org/manual/security/#windows-and-bitlocker). Changing the next setting can make Windows ask for that key.
3. Turn off **Secure Boot** in your computer's startup settings. The stick can't start with it on.
4. Start from the stick and [press `Space`](https://omarchy.org/manual/getting-started/) on the welcome screen. Don't press `Return`, which starts the installer.
5. When the desktop appears, press `Super + Return` to open a terminal. `Super` is the Windows key. Then run:

```bash
omarchy rollcall
```

It checks Wi-Fi, Bluetooth, sound and graphics. On a laptop it also checks the screen, the touchpad and the battery. Look closely at the `graphics` line. It tells you whether the graphics chip is drawing the desktop or the processor is doing that work, which is much slower.

Then play a video, join your Wi-Fi and use the desktop for a while. Apps may open slowly, because a USB stick is slower than a disk. Files you save there are gone when you restart.

## Memory

Omarchy doesn't set a minimum. These are the smallest amounts we found people using:

- **2 GB:** David Heinemeier Hansson, who created Omarchy, [shows it on a 2011 ThinkPad X220](https://omarchy.org/potato/).
- **4 GB:** mikeproctor did a new install on a 2011 MacBook Air and called it ["surprisingly usable"](https://github.com/omacom/omarchy/discussions/23165#discussioncomment-20487020).
- **8 GB:** a-polle uses [a 2012 MacBook Air](https://github.com/omacom/omarchy/discussions/23165) as an everyday travel laptop.

Both MacBook owners had to sort out Wi-Fi themselves.

Omarchy also adjusts itself to the memory it finds. We ran its setup script with different amounts to see where it changes:

| Memory | What Omarchy 4.6.3 changes |
| --- | --- |
| 8 GB or less | Compresses idle memory much more, and turns on Memory Saver in Chrome, Chromium and Brave |
| 12 or 16 GB | Compresses idle memory much more |
| 24 GB or more | Keeps the standard settings |

Get more memory if you plan to run Docker, virtual machines or AI models on the computer itself. For AI coding models, the smallest computers [the manual names](https://omarchy.org/manual/ai/) are laptops with 32 GB. Coding agents that use an online service don't need that.

## Disk space

**Next to Windows or another system,** the installer wants at least 32 GB of free space in one unbroken block, outside any partition. That includes 2 GB for starting the computer. When we ran its size check, exactly 32 GB came out just short, so shrink Windows by at least 35,000 MB. The [manual's example](https://omarchy.org/manual/dual-boot-install/) uses 50 GB.

Back up first. If the other system is Linux, [make room from its own USB stick](/blog/omarchy-vs-ubuntu#one-drive), not in Omarchy's installer. If the disk uses BitLocker, [turn it off](https://omarchy.org/manual/dual-boot-install/#bitlocker) in Windows and wait until decryption finishes before you shrink anything. The installer stops if BitLocker is still on, and suspending it isn't enough here.

**On a whole disk,** we found no size check in the installer. That doesn't mean any disk will do. A new install has about 9 GB of software before your own files, and the startup partition takes another 2 GB. One person [ran out of space on an 8 GB disk](https://github.com/omacom/omarchy/issues/13171), and the project's support bot told them to use at least 32 GB. Installing on a whole disk erases everything on it.

Want hibernation? It needs [extra space equal to your memory](https://omarchy.org/manual/system-sleep/), so 32 GB more on a computer with 32 GB.

## Graphics

Hyprland, the program that draws Omarchy's desktop, needs OpenGL ES 3.0. Without it, the desktop won't start. You can still install Omarchy on such a computer, and find out only after you log in. That happened to Ad3Digital with [an Intel Atom D425](https://github.com/omacom/omarchy/discussions/13592), a small processor with GMA 3150 graphics.

**Intel and AMD** graphics use drivers that are already part of Linux, so there's nothing to choose. The oldest Intel graphics we found working are in that 2011 ThinkPad. Very old AMD chips are a risk: on a 2007 iMac with a Radeon HD 2400, [the graphics chip locked up](https://github.com/omacom/omarchy/issues/19025). Its owner later got it working with a fix of their own.

**NVIDIA** depends on the card. We gave Omarchy's own detection code the ID numbers of 24 cards to see what it would install:

| NVIDIA card | What Omarchy installs |
| --- | --- |
| RTX cards, GTX 1650 and 1660 Ti | NVIDIA's current driver |
| GTX 750 Ti, 970, 1050 Ti, 1060 and 1080, GT 1030, 940M, MX150 | NVIDIA's older 580 driver |
| GTX 580, 650, 660, 680 and 780, GT 610 and 710, 920M | No NVIDIA driver |

NVIDIA has used some names twice, so a few GT 1030 and GTX 750 Ti cards with an older chip belong in the last row.

Cards in the last row use Nouveau, a driver that comes with Linux. It's the risky group. Two people with a [GT 610](https://github.com/omacom/omarchy/issues/23202) and a [GT 705](https://github.com/omacom/omarchy/issues/23094) report that the desktop freezes on 4.6.1, and both problems are still open.

If your desktop PC has one of these cards and the processor has its own graphics, try plugging the monitor into the motherboard.

## Processor

We found no processor check in the installer beyond needing a 64-bit chip. One person ran Omarchy 4.0 on [an iMac with a Core 2 Duo](https://github.com/omacom/omarchy/issues/7883). Some apps need something newer, though, and the project [hasn't set an official minimum](https://github.com/omacom/omarchy/issues/16798).

**Core 2 Duo and similar chips:** Omarchy won't start several AI coding agents, including Claude Code and OpenCode, on a processor without two features called SSE4.2 and POPCNT. To check yours, run this in the terminal on the USB stick:

```bash
grep -owE 'sse4_2|popcnt' /proc/cpuinfo | sort -u
```

You should see both names.

**Chips without AVX2:** this covers Intel processors from 2012 or earlier, older AMD ones, and some newer budget chips such as the Celeron N4120. A few apps expect AVX2. Aether, Omarchy's theme app, used to be one of them and wouldn't open on these computers. That's [fixed](https://github.com/omacom/omarchy/issues/16798#issuecomment-7866271588), so run `omarchy update` if yours won't start.

Offline dictation is less certain. [One owner of a 2012 processor](https://github.com/omacom/omarchy/issues/16798#issuecomment-7397958729) got it working, and [another saw part of it crash](https://github.com/omacom/omarchy/issues/16798#issuecomment-7224365057). Both used an earlier version of the app than the one Omarchy ships now.

## Computers without UEFI

UEFI is the startup system on most PCs made since about 2012. Many older ones use BIOS. Omarchy installs on those too, but only on a whole disk. That erases Windows and everything else on the disk. Some older computers [won't start from the stick in BIOS mode](https://github.com/omacom/omarchy-iso/blob/4c10588eddce7e448e05a25988c6182927294b12/docs/usb-boot.md). If yours has a UEFI mode, use that.

You don't need Secure Boot or a TPM chip to install Omarchy. Some games, such as Fortnite, do need Secure Boot. Turning it on afterwards takes TPM 2.0, a setting called IOMMU, and a computer that lets you clear its Secure Boot keys. [Check the manual](https://omarchy.org/manual/security/#secure-boot) before you count on it.

## ARM computers and Macs {#arm}

These need their own version of Omarchy, and only certain models work:

| Computer | Supported |
| --- | --- |
| Apple Silicon Mac | [Most M1, M2 and M3 models, and the MacBook Neo](https://omarchy.org/manual/mac-support/), with macOS 15 or newer. It installs next to macOS. M4 and newer aren't supported yet |
| Intel Mac | Yes, but it replaces macOS. [Some models](https://omarchy.org/manual/mac-support/) have no sound |
| Snapdragon computer | [Named models](https://omarchy.org/manual/omarchy-on/) from ASUS, Lenovo, Microsoft, HP, Acer and Samsung |
| NVIDIA | DGX Spark, ASUS ProArt P14 and Dell XPS 16 Creator Edition |
| Raspberry Pi | Raspberry Pi 4 Model B. The manual doesn't list the Pi 5 |

On a Mac that isn't supported yet, or a Windows PC you don't want to change, you can [run Omarchy in a window](/blog/omarchy-virtual-machine#an-easier-way-to-try-omarchy) instead.

## Which laptop should you buy for Omarchy?

We can't recommend a model, because we haven't tested any. These points lower the risk:

- **Choose Intel or AMD graphics** unless you need NVIDIA for games or AI.
- **Look up the exact model** in [Omarchy's issues](https://github.com/omacom/omarchy/issues). Two laptops with nearly the same name can have different Wi-Fi or sound chips.
- **Test it from a USB stick** while you can still return it.

Omarchy's source also has [fixes for particular models](https://github.com/omacom/omarchy/tree/v4.6.3/install/hardware) from ASUS, Dell, Framework, HP, Lenovo, Microsoft and others. Seeing your model there means someone has worked on it. It doesn't mean everything works.

If one part doesn't work, start with our guides to [Wi-Fi](/blog/omarchy-wifi-not-working), [sound](/blog/omarchy-sound-not-working) and [external monitors](/blog/omarchy-external-monitor-not-working). Still choosing a system? See [how Omarchy compares with CachyOS](/blog/omarchy-vs-cachyos).

## How we checked this

We read the source of Omarchy 4.6.3, the version of the installer used to build its download, and Hyprland 0.57.2. We ran the memory setup, the NVIDIA detection and the installer's free-space sum on made-up hardware details, not on real computers. The install size is the total of the package sizes in Omarchy's stable package lists on 31 December 2026.

We also scanned 61 of the packages that Omarchy supplies itself in a standard install. None of their 685 program files is marked as needing a processor with AVX2. An app can use a newer feature without being marked, so this doesn't rule out every problem.

We didn't install Omarchy on a real computer for this guide. The reports about older computers come from the people we link to, and some used earlier versions.

Running Omarchy on something older or stranger? [Tell us what works](/contact), with the model and the amount of memory.
