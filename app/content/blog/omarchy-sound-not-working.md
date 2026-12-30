+++
title = "Omarchy sound not working: fix speakers, headphones and mic"
slug = "omarchy-sound-not-working"
description = "No sound in Omarchy, or a microphone nobody can hear? Check for a hidden mute first. Then one command shows where it fails and which fix to try."
author = "Omarchy Dispatch"
date = "2026-12-30"
draft = false
+++

Press `Super + Ctrl + A` to open the audio panel. Under **OUTPUT**, click the speakers or headphones you want to hear, then press your volume-up key. That key also turns off mute. Dragging the slider in the panel doesn't. If your keyboard has no volume keys, right-click that slider to switch mute on or off.

If you still hear nothing, restart the sound system. Press `Super + Space` and choose **Update > Hardware > Audio**. Some apps, such as Spotify, may need to be closed and opened again afterwards.

If that doesn't help, open a terminal with `Super + Return` and ask Omarchy what it can see:

```bash
omarchy rollcall audio-output audio-input
```

`audio-output` is your speakers and headphones. `audio-input` is a laptop's built-in microphone. Find the answer here:

| What it says | What to do |
| --- | --- |
| `1 in PipeWire`, or a higher number | Omarchy can see at least one output or microphone. If yours is in the audio panel but silent, [try these fixes](#omarchy-can-see-your-speakers-but-theyre-silent), or [these for a microphone](#nobody-can-hear-you). If it's missing from the panel, [bring it back](#the-output-you-want-isnt-in-the-list) |
| `audio is going to HDMI or DisplayPort` | [Switch the sound card back](#the-output-you-want-isnt-in-the-list) |
| `PipeWire has not opened the built-in` … | Restart the computer. If it comes back, [switch the sound card](#the-output-you-want-isnt-in-the-list) |
| `nothing plugged in?` | Plug your speakers or headphones in firmly, then run it again |
| `PipeWire is not reachable` | Run `omarchy restart audio` |
| `has no driver`, `has no sound card`, `no built-in` … or `no speaker or headphone output found` | [Get the sound card working](#omarchy-cant-use-the-sound-card) |

PipeWire is the program that plays sound in Omarchy. The command checks that your speakers are connected to it. It can't tell whether they are muted, or whether you can hear them. On a desktop computer, `audio-input` always says `not a laptop`, which is normal.

The command doesn't check [HDMI](#no-sound-over-hdmi) or [Bluetooth](#bluetooth-headphones), so go straight to those sections if that's how you listen.

It needs Omarchy 4.6 or newer. Run `omarchy version` to see which one you have. This guide was checked against the source of Omarchy 4.6.3.

## Nobody can hear you {#nobody-can-hear-you}

Your microphone may be muted without any sign of it on the bar. Right-clicking the speaker icon mutes your speakers **and** your microphone. When you press volume up, the sound comes back, but the microphone stays muted.

First, press `Super + Ctrl + A` and look under **INPUT**. Click the microphone you want to use. Then press the microphone key on your keyboard. Omarchy shows **Microphone on** or **Microphone muted** each time. If you don't have that key, right-click the slider under **INPUT**, or use a terminal:

```bash
omarchy audio input mute
```

This switches between muted and unmuted, so run it again if you see **Microphone muted**.

Now make a test recording. Run this, speak for a few seconds and press `Ctrl + C`:

```bash
pw-record ~/test.wav
```

Then play it back with `pw-play ~/test.wav`. If you can hear yourself, the problem is in your app. Check which microphone it uses, and whether your browser has let the site use it.

To see this at a glance next time, [add the microphone widget to your bar](https://omarchy.org/manual/the-top-bar/). It is built in, but off by default.

### The microphone is on but records silence

These are open bugs on particular computers. We checked them on December 30:

- **Dell XPS 14 DA14260:** the built-in microphone [picks up nothing](https://github.com/omacom/omarchy/issues/17358), and there is no fix yet.
- **Framework Laptop 13 with a Ryzen AI 300 chip:** the microphone Omarchy picks [doesn't record speech](https://github.com/omacom/omarchy/issues/18362). Three owners fixed it with [a small settings file](https://github.com/omacom/omarchy/issues/18362#issuecomment-6842077074).
- **MacBook Air and 13-inch MacBook Pro with an M1 chip:** the built-in microphone [records silence](https://github.com/omacom/omarchy/issues/17602). Fixes are still drafts. Don't copy the commands from the early comments in that report, because they aren't safe on newer versions.
- **Logitech C922 webcam:** its microphone can [stay silent after you mute it](https://github.com/omacom/omarchy/issues/15675), even when you unmute it. Unplug the camera for 10 seconds.

A USB or Bluetooth headset is a way around the first three.

## Omarchy can see your speakers, but they're silent {#omarchy-can-see-your-speakers-but-theyre-silent}

**One app is silent.** Play something in it and open the audio panel. The app shows up under **SOURCES** with its own volume. Click its speaker icon if it is muted.

**You have an ASUS ROG laptop.** On these laptops, Omarchy adds a setting that controls the volume in software. It can [leave the speakers or headphones off](https://github.com/omacom/omarchy/pull/22213) after you plug headphones in or take them out, while the panel shows 100%. It can also make the speakers too quiet. A change that removes the setting is in review. Until then, you can move it out of the way yourself:

```bash
mv ~/.config/wireplumber/wireplumber.conf.d/alsa-soft-mixer.conf ~/
omarchy restart audio
```

Set the volume low before you play anything, because it may be much louder now. This brought back the headphones on [Sacramar's ROG laptop](https://github.com/omacom/omarchy/issues/4821) and normal volume on [RobbyBobby77's Flow Z13](https://github.com/omacom/omarchy/issues/11046). It didn't fix everything for fsdias, whose headphones were still silent after some restarts for a while. To undo it, move the file back and restart the sound again:

```bash
mv ~/alsa-soft-mixer.conf ~/.config/wireplumber/wireplumber.conf.d/
omarchy restart audio
```

**You have a Huawei MateBook D.** Run `cat /sys/class/dmi/id/product_name /sys/class/dmi/id/product_version`. If it prints `BOHB-WAX9` and then `M1280`, this command [fixed the speakers for bondank](https://github.com/omacom/omarchy/issues/15825). It also worked for someone with an `M1080` on Ubuntu. Don't use it on any other version. Nobody has reported testing the headphone jack with it.

```bash
echo 'options snd_soc_sof_es8336 quirk=0x1b0' | sudo tee /etc/modprobe.d/sof-es8336.conf
```

Restart afterwards. To undo it, run `sudo rm /etc/modprobe.d/sof-es8336.conf` and restart again.

**It stopped after sleep.** Run `omarchy restart audio`. If that isn't enough, restart the computer. On the ASUS Zenbook 14 UX3480QA, the speakers [sometimes stay silent after waking](https://github.com/omacom/omarchy/issues/24481) until you restart it. A newer kernel, the core of the system, looks promising in tests, but it isn't on Omarchy's regular channel yet.

**It's much quieter than it should be, even at 100%.** The login screen can [turn the sound card down](https://github.com/omacom/omarchy/issues/22477) each time you start the computer. This is a confirmed bug, and a [fix is in review](https://github.com/omacom/omarchy/pull/21838).

**It stopped after an update.** [Start the snapshot from before the update](/blog/omarchy-rollback-update). If the sound works there, the update is the likely cause.

## The output you want isn't in the list {#the-output-you-want-isnt-in-the-list}

The panel hides a headphone jack when it thinks nothing is plugged in. Take the plug out and push it in again.

On some laptops, the speakers and headphones can't be on at the same time, and Omarchy doesn't always switch between them. The list then shows your speakers but not your headphones, or only HDMI. This shows what your sound card is set to:

```bash
LC_ALL=C pactl list cards | grep -E "Name:|HiFi|analog|Active Profile"
```

`Active Profile` is the setting in use. The lines above it are the choices. Ignore any line that starts with `Part of profile(s)`. Find a choice that includes what you want, and copy everything before the colon and space (`: `). Then switch to it with the card name and choice from your own result.

This example turns on the headphones on some Intel laptops:

```bash
pactl set-card-profile alsa_card.pci-0000_00_1f.3-platform-skl_hda_dsp_generic 'HiFi (HDMI1, HDMI2, HDMI3, Headphones, Mic1, Mic2)'
```

It [made the headphones appear again](https://github.com/omacom/omarchy/issues/11005) on akashanil-dev's Yoga Slim 6. Omarchy may remember your choice, so you might have to switch back to the speakers the same way.

On many other computers, the choice for speakers and microphone together looks like this:

```bash
pactl set-card-profile alsa_card.pci-0000_00_1f.3 'output:analog-stereo+input:analog-stereo'
```

## No sound from a monitor or TV over HDMI {#no-sound-over-hdmi}

Turn the screen on, open the audio panel and choose it under **OUTPUT**. It may be listed under the name of the screen, not as HDMI. Check the volume on the screen itself too, because many monitors have no speakers at all.

If it worked until a recent update, you may have run into [a bug that isn't solved yet](https://github.com/omacom/omarchy/issues/24085). On a Dell XPS 15 9520, everything looked normal but the receiver was silent. Going back to an older kernel fixed it. A second person with a Samsung TV tried an older kernel and it didn't help. [Starting an older snapshot](/blog/omarchy-rollback-update) is a safe way to find out.

If the screen has no picture either, see [how to fix an external monitor](/blog/omarchy-external-monitor-not-working).

## Bluetooth headphones connect but stay silent {#bluetooth-headphones}

Open the audio panel and choose the headphones under **OUTPUT**. If they are already chosen, disconnect them and connect them again. That [brought one headset back](https://github.com/omacom/omarchy/issues/17151). If it doesn't help, run `omarchy restart audio` while they are connected. This worked for an [Anker SoundCore 2 speaker](https://github.com/omacom/omarchy/issues/18900) on three Macs, but the silence came back after a restart.

If your laptop has a MediaTek MT7925 card, an update may be the cause. On a ThinkPad P14s, music [went silent with a newer kernel](https://github.com/omacom/omarchy/issues/22684), while the lower-quality mode used for calls still worked. That owner and a second one both got music back with an older kernel, so try [starting an older snapshot](/blog/omarchy-rollback-update). We don't know whether the newest kernel fixes it.

## Omarchy can't use the sound card {#omarchy-cant-use-the-sound-card}

Omarchy may show **Dummy Output** as the only choice. That means it found nothing to play sound through.

If sound worked before an update, [start the snapshot from before it](/blog/omarchy-rollback-update). A new kernel can break sound too: an [HP laptop lost its sound card](https://github.com/omacom/omarchy/issues/20522) that way, and the older kernel brought it back.

If it has never worked, run `omarchy update` and restart, because many fixes arrive with a new kernel. If your computer has an Intel processor, also check that it has the sound files it needs. This does nothing if they are already there:

```bash
omarchy pkg add sof-firmware
```

Restart again if it installed something. If there is still no sound, look for your computer here. This is where things stood on December 30:

- **Lenovo Yoga Slim 7 14IPH11:** [fixed](https://github.com/omacom/omarchy/issues/22848). Run `omarchy update`.
- **MSI Raider 16 Max HX B2WJ:** the fix is [part of Linux 7.4](https://github.com/omacom/omarchy/issues/14731). Omarchy's regular channel is still on 7.3.11, so wait for a later update.
- **HP EliteBook X Flip G2i:** a [fix is in review](https://github.com/omacom/omarchy/pull/16393). A similar change brought back the headphones, but nobody has confirmed the speakers yet.

If yours isn't here, search [Omarchy's issues](https://github.com/omacom/omarchy/issues) for your computer's model.

## How we checked this

We read the parts of Omarchy 4.6.3 that run the audio panel, the volume keys and the hardware check. We ran the volume command against a stand-in for the sound system. It turned the speakers back on and left the microphone alone. The volume keys usually use separate code that does the same thing, which we read but didn't run. We also ran Omarchy's own tests for the hardware check, which cover most of the messages in the table.

We did not test any of this with real speakers, headphones or microphones. The fixes for particular computers come from people who reported them, and we link to each report.

Still no sound? [Send us what the `omarchy rollcall` command prints](/contact), along with your computer's model.
