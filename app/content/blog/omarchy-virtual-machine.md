+++
title = "Omarchy in VirtualBox or VMware: fix the black screen"
slug = "omarchy-virtual-machine"
description = "Omarchy shows a black screen after login in VirtualBox or VMware? Change one setting or add four lines. Plus screen size, guest tools and an easier way."
author = "Omarchy Dispatch"
date = "2026-12-26"
draft = false
+++

If Omarchy goes black after you type the disk password, and maybe leaves you a mouse pointer, the fix depends on the program running it:

- **VirtualBox:** shut the virtual machine down, change its graphics controller to **VBoxVGA** and turn 3D acceleration off. [Steps](#virtualbox)
- **VMware:** keep 3D acceleration on and [add four lines to a settings file](#add-the-four-lines).

If you only want to try Omarchy on Windows or an Apple Silicon Mac, [use Try Omarchy instead](#an-easier-way-to-try-omarchy). It needs none of this.

This guide was checked against the source of Omarchy 4.6.3 and Hyprland 0.57.2, the program that draws the desktop. We haven't run these steps in VirtualBox or VMware ourselves. They come from people who did, and we link to each one.

## Why the screen is black

VMware gives Omarchy a pretend graphics card, and VirtualBox copies the same card by default. Hyprland can't use the images that apps draw on it, so it disconnects those apps. One of them draws the top bar, the menu and the wallpaper. It crashes, restarts five times, and then Omarchy gives up. What's left is an empty desktop.

It's a [known problem](https://github.com/omacom/omarchy/issues/7835). A [fix for Omarchy](https://github.com/omacom/omarchy/pull/11911) has been open since September, but it isn't in 4.6.3. Many older guides tell you to edit `envs.conf`. Omarchy 4 doesn't read that file.

## VirtualBox {#virtualbox}

Shut the virtual machine down fully, open **Settings > Display** and set:

| Setting | Value |
| --- | --- |
| Graphics Controller | VBoxVGA |
| 3D Acceleration | Off |
| Video Memory | 128 MB |

Start it again. realvoidgojo [posted the first two settings](https://github.com/omacom/omarchy/discussions/176#discussioncomment-15935952) for Omarchy 3.3, and others used them with 4.0 and [4.5.0](https://github.com/omacom/omarchy/discussions/176#discussioncomment-19979142). We found no report for 4.6 yet. The memory size comes from [another VirtualBox guide](https://github.com/omacom/omarchy/discussions/7758). The processor draws everything this way, so expect a slower desktop.

If it's still black, use VirtualBox's usual Linux setup instead: **VMSVGA**, with 3D Acceleration **on**. Then [add the four lines](#add-the-four-lines). Don't use VMSVGA with 3D off, because Hyprland then [fails to start at all](https://github.com/omacom/omarchy/discussions/7758).

## VMware

Shut the virtual machine down, open **Settings > Display** and turn on **Accelerate 3D graphics**. With it off, [the desktop doesn't start](https://github.com/omacom/omarchy/issues/22138#issuecomment-7989065037) on a standard install, and the lines below won't fix that. With it on, you still get a black screen until you add them.

## Add the four lines {#add-the-four-lines}

First you need a terminal. The desktop is empty, but its shortcuts may still work, so press `Super + Enter`. `Super` is the Windows key. If no terminal opens, [switch to a text screen](#if-you-cant-open-a-terminal).

Make a copy of the settings file, then open it:

```bash
cp ~/.config/hypr/hyprland.lua ~/hyprland.lua.bak
nvim ~/.config/hypr/hyprland.lua
```

Use the arrow keys to move to the line that starts with `dofile`, then press `o`. That opens a new line below it. Type this:

```lua
hl.env("XWAYLAND_NO_GLAMOR", "1")
hl.on("hyprland.start", function()
  hl.env("LIBGL_ALWAYS_SOFTWARE", "1")
end)
```

Press `Esc`, type `:wq` and press `Enter` to save. Then restart:

```bash
sudo reboot
```

This makes apps draw with the processor, which avoids the broken part. Hyprland itself still uses the virtual graphics card.

- **The last three lines** bring the desktop back. butgreg [worked them out for VMware](https://github.com/omacom/omarchy/pull/11911), and songzhihui [tested them in VirtualBox](https://github.com/omacom/omarchy/pull/17967) with a full restart. Both used an older Hyprland, 0.56.2.
- **The first line** is for Spotify and other apps made for X11, the older Linux display system. Without it, Spotify [broke Kor123's desktop](https://github.com/omacom/omarchy/issues/8113#issuecomment-5524951081) on VMware.

Keep the lines above `require("default.hypr.omarchy")`. Lower down, they run after Omarchy has already started the bar.

We found no report of all four lines together on Omarchy 4.6. If they don't help, use the two lines BrathonBai [tested on 4.6.0 in VMware](https://github.com/omacom/omarchy/issues/22138). Take the four lines out again, open the system's settings file with `sudo nvim /etc/environment`, add these at the end and restart:

```
QT_QUICK_BACKEND=software
XWAYLAND_NO_GLAMOR=1
```

They bring back the bar and menu, but some other apps can still crash.

The four lines don't cover the login screen, which has its own settings. If you log out and the screen goes black, restart the virtual machine.

Once Omarchy includes a fix of its own, delete the lines you added.

## If you can't open a terminal {#if-you-cant-open-a-terminal}

Linux has text screens behind the desktop. The third one is a good choice, because the second [stayed black for some people](https://github.com/omacom/omarchy/discussions/572).

- **VirtualBox:** press the right `Ctrl` key and `F3`. On a Mac, it's the left `Command` key and `F3`. This [stands in for Ctrl + Alt + F3](https://docs.oracle.com/en/virtualization/virtualbox/7.2/user/working-with-vms.html).
- **VMware:** hold `Ctrl + Alt`, press and release `Space`, then press `F3` while still holding `Ctrl + Alt`. VMware keeps plain `Ctrl + Alt` for itself. Credit to [notthesame23](https://github.com/omacom/omarchy/discussions/572#discussioncomment-14950748).

Log in with your Omarchy username and password, then follow the steps above. Copy and paste won't work here, so you'll have to type them.

If `F3` is black too, try `F4`, `F5` and `F6`. If they're all black, check the 3D setting for your program again. After that, it depends on the firmware you chose for the virtual machine.

**With BIOS**, you can start once without the desktop:

1. Restart, and press a key as soon as the Limine menu appears. You have about a second.
2. Leave the selection where it is, on the line under Omarchy, and press `E`.
3. Add `systemd.unit=multi-user.target` to the end of the line with `cmdline` in it, then press `F10`.

BrathonBai [got back in this way](https://github.com/omacom/omarchy/issues/22138) on VMware.

**With UEFI**, Omarchy uses another boot menu and locks it against edits. If the virtual machine is new, the simplest way out is to make it again with BIOS. That's our suggestion, and we haven't tested it.

## Everything is huge, or windows don't fit

A virtual screen doesn't say how big it is, so Hyprland doubles the size of everything. A 1280×800 window then has room for only 640×400. Set the scale back to 1:

```bash
omarchy hyprland monitor scaling 1
```

To get a bigger desktop, see which sizes you can use, then pick one:

```bash
hyprctl monitors all
omarchy hyprland monitor resolution 1920x1080
```

Omarchy remembers both. If only some apps are too big, restart them, or see [how to fix scaling](/blog/omarchy-scaling).

## Guest tools, window size and clipboard

The Omarchy installer doesn't add the tools that connect a virtual machine to your computer. Update first, or the package may not be found:

```bash
omarchy update
```

For **VirtualBox**:

```bash
omarchy pkg add virtualbox-guest-utils
sudo systemctl enable --now vboxservice
```

For **VMware**:

```bash
omarchy pkg add open-vm-tools
sudo systemctl enable --now vmtoolsd vmware-vmblock-fuse
```

In VirtualBox, the desktop should then [follow the size of the window](https://github.com/omacom/omarchy/discussions/7758). In VMware, it [didn't for dsuarezv](https://github.com/omacom/omarchy/issues/8113#issuecomment-5553479418), so set the size with the command above.

Don't count on a shared clipboard. It [doesn't work with VMware](https://github.com/omacom/omarchy/issues/10620) out of the box, and [ddetton couldn't get it working](https://github.com/omacom/omarchy/discussions/7758#discussioncomment-18748893) in VirtualBox.

## Other problems

**The pointer is invisible.** This [happens on VMware](https://github.com/omacom/omarchy/issues/7918). Add these lines to the end of `~/.config/hypr/looknfeel.lua`:

```lua
hl.config({
  cursor = {
    no_hardware_cursors = true,
  },
})
```

**What you type only shows up when you move the mouse.** dsuarezv [saw this on VMware](https://github.com/omacom/omarchy/issues/8113#issuecomment-5553479418) and fixed it with the setting below, on a modified Hyprland. The desktop then redraws all the time, which uses more power. Add it to the same file:

```lua
hl.config({ debug = { vfr = false } })
```

**The install stops halfway.** Check the size of the virtual disk. Omarchy ran out of space on [an 8 GB disk](https://github.com/omacom/omarchy/issues/13171), and the installer didn't warn about it. Give it 40 GB. By default, the file on your computer only grows as Omarchy fills it.

**It keeps starting the installer.** Shut it down and remove the Omarchy ISO from the virtual CD drive.

## An easier way to try Omarchy {#an-easier-way-to-try-omarchy}

Try Omarchy is a free app that runs the full desktop in a window. It's published under the same GitHub account as Omarchy, and it handles graphics, screen size and the clipboard for you.

| Your computer | Get it | You need |
| --- | --- | --- |
| Windows 10 or 11 | [Try Omarchy for Windows](https://github.com/omacom/try-omarchy-windows) | An Intel or AMD PC with virtualization turned on, and about 2 GB to download |
| Apple Silicon Mac | [Try Omarchy](https://github.com/omacom/try-omarchy) | macOS 15 or newer, and 15 GB free |

On **Linux**, use QEMU, for example through virt-manager, and choose **Virtio** as the video type. The black screen on this page comes from the graphics card that VMware and VirtualBox imitate, and Virtio is a different one. Omarchy's own tests run on it, and the manual has [a Proxmox example](https://omarchy.org/manual/unattended-installs/) with 4 processor cores, 8 GB of memory and a 40 GB disk.

## How we checked this

We read the source of Omarchy 4.6.3 and Hyprland 0.57.2 to see why the bar crashes, when each setting takes effect and how the screen size is chosen. We also loaded the four lines with Omarchy's own startup files in a small test script. In the place we recommend, the settings are ready before the bar starts. At the end of the file, the main one comes too late.

We did not run Omarchy in VirtualBox or VMware.

If an update breaks your virtual machine later, here is [how to roll it back](/blog/omarchy-rollback-update). A black screen on a real computer has other causes. Start with [the external monitor guide](/blog/omarchy-external-monitor-not-working) if you use one.

Still black? [Tell us](/contact) which program and version you use, and whether you see a pointer.
