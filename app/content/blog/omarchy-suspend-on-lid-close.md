+++
title = "Omarchy laptop lid: when it suspends and how to change it"
slug = "omarchy-suspend-on-lid-close"
description = "On a charger, Omarchy 4.6 locks but stays awake when you close the lid. Make it sleep, or keep a job running with the lid shut."
author = "Omarchy Dispatch"
date = "2026-12-22"
updated = "2026-12-30"
draft = false
+++

Omarchy suspends on lid close only when the laptop runs on battery with no external display. On a charger it locks the screen and keeps running. That changed in Omarchy 4.6.0, so a laptop that used to sleep on your desk overnight may now stay on.

Here is how to get the behavior you want:

| What you want | What to do |
| --- | --- |
| Sleep whenever the lid closes | [Add the charger setting](#make-it-suspend-on-the-charger-too) |
| Finish one job with the lid closed | [Use `systemd-inhibit`](#keep-a-job-running-with-the-lid-closed) |
| Never sleep when the lid closes | [Turn off lid suspend](#never-suspend-when-the-lid-closes) |
| Work on an external display with the lid closed | Nothing, but stay on the charger |

This guide was checked against the source of Omarchy 4.6.3 and systemd 262.2, the part of the system that handles the lid.

## What closing the lid does

| When you close the lid | What Omarchy 4.6.3 does |
| --- | --- |
| On battery, no external display | Locks and suspends |
| On a charger, no external display | Locks and stays awake |
| External display connected | Stays awake and unlocked, and turns off the laptop's own screen |
| On a charger, then unplugged while closed | Suspends. In 4.6.0 and 4.6.1 it may stay awake |

That last case was a bug, and Omarchy 4.6.2 fixes it. svr-pro's laptop stayed on, and [the battery drained to 1% in about two hours](https://github.com/omacom/omarchy/issues/22098). On a development build with the fix, raffsmagic's Dell XPS suspended about a second after the charger came out. Run `omarchy version` to see which version you have. On an older one, update, or unplug first and then close the lid.

A closed laptop that stays awake also gets warm. One Framework 13 owner [found theirs hot in the morning, with the fan running](https://github.com/omacom/omarchy/issues/22461). Don't put the laptop in a bag until you know it's asleep.

If you turned on Passwordless Login, closing the lid doesn't lock the screen in any of these cases.

## Make it suspend on the charger too {#make-it-suspend-on-the-charger-too}

Omarchy made this change for docked laptops. Some displays disconnect for a moment, and each gap used to put the laptop to sleep while someone was using it. The protection works only on a charger. On battery, a short gap can still suspend a closed laptop.

If you don't work with the lid closed, you can go back to the old behavior. mrocha-montes posted this fix in [the issue about the change](https://github.com/omacom/omarchy/issues/22461):

```bash
sudo tee /etc/systemd/logind.conf.d/40-lid-suspend-on-ac.conf <<'EOF'
[Login]
HandleLidSwitchExternalPower=suspend
EOF
sudo systemctl reload systemd-logind
```

The number in the file name matters. Omarchy's own rule is in `30-lid-external-power.conf`, and the file that sorts last wins. Don't edit Omarchy's file, because an update can replace it.

Check that the setting is active:

```bash
busctl get-property org.freedesktop.login1 \
  /org/freedesktop/login1 \
  org.freedesktop.login1.Manager HandleLidSwitchExternalPower
```

It should print `s "suspend"`. If it still says `ignore`, restart the computer and check again.

With an external display connected, the laptop still stays awake when you close it. But if that display drops out for a moment, the laptop can now suspend. If you use a dock with the lid closed, keep Omarchy's default. If apps look too big or too small on that display, here is [how to fix their scale](/blog/omarchy-scaling). If it stays black, here is [how to find out why](/blog/omarchy-external-monitor-not-working).

To undo the change, delete your file and reload:

```bash
sudo rm /etc/systemd/logind.conf.d/40-lid-suspend-on-ac.conf
sudo systemctl reload systemd-logind
```

An [on/off command for this](https://github.com/omacom/omarchy/pull/22986) has been proposed. If it arrives, remove your file before you use it.

## Keep a job running with the lid closed {#keep-a-job-running-with-the-lid-closed}

On a charger, the default already does this. On battery, you need to ask for it.

**Stay Awake won't help here.** The toggle on `Super + Ctrl + I` only stops the screensaver and the automatic lock. Close the lid on battery and the laptop still suspends, which [surprised JLCareglio](https://github.com/omacom/omarchy/discussions/20285) in the middle of some downloads.

Put `systemd-inhibit` in front of the command instead:

```bash
systemd-inhibit --what=handle-lid-switch ./long-job.sh
```

The laptop ignores the lid until the job ends. If the lid is still closed and you're on battery, it then suspends. With the charger setting above, it does the same on a charger. The screen locks as usual.

If the job is already running, find its process number, then wait for that process in a second terminal:

```bash
pgrep -af long-job
systemd-inhibit --what=handle-lid-switch \
  tail --pid=1234 -f /dev/null
```

Replace `long-job` with part of your command's name and `1234` with the number you find. This ends when the job does. Press `Ctrl + C` to stop it sooner.

Three things to know:

- Keep `--what=handle-lid-switch`. Without it, the command blocks other kinds of sleep but not the lid.
- Run it in a terminal on the laptop itself. Over SSH, the system refuses it for a normal user.
- The laptop stays on while the battery drains. Check the charge first, and don't put it in a bag.

## Never suspend when the lid closes {#never-suspend-when-the-lid-closes}

This suits a laptop that works as a small server. It's a poor choice for one you carry around, because it will run in your bag until the battery is empty.

```bash
sudo tee /etc/systemd/logind.conf.d/40-lid-never-suspend.conf <<'EOF'
[Login]
HandleLidSwitch=ignore
EOF
sudo systemctl reload systemd-logind
```

This covers battery power, and Omarchy's default already covers the charger. If you added the charger setting earlier, delete that file first. The screen locks as usual, and **Suspend** in the menu still works.

## Keep the lid open during an update {#keep-the-lid-open-during-an-update}

`omarchy update` asks the system not to sleep, but that request doesn't cover the lid. If you close it on battery, the laptop can suspend in the middle of the update. Roriz [tested the same request on a laptop](https://github.com/omacom/omarchy/issues/10203) with Omarchy 4.0.2, and it slept anyway. Version 4.6.3 still makes the same request. A [fix is in review](https://github.com/omacom/omarchy/pull/14971).

If you made the charger change above, this applies on a charger too. Leave the lid open until the update finishes. If one was cut off and something broke, here is [how to roll it back](/blog/omarchy-rollback-update).

## If Suspend or Hibernate is missing from the menu

Both are in the System menu, which opens with `Super + Esc`.

**Suspend** can be hidden. This command shows it again, and running it a second time hides it:

```bash
omarchy toggle suspend
```

It changes only the menu. Hiding Suspend doesn't stop the lid from suspending the laptop. On NVIDIA GB10 machines such as the DGX Spark, Omarchy turns sleep off completely.

**Hibernate** appears only after you set it up. Suspend keeps your work in memory and uses a little battery. Hibernate saves it to disk and turns the computer off, so it needs free space at least equal to your memory:

```bash
omarchy hibernation setup
```

It doesn't work with Secure Boot on, or on Apple Silicon Macs. The [sleep page of the manual](https://omarchy.org/manual/system-sleep/) has the details.

## Omarchy doesn't suspend when idle

Leave the laptop open and Omarchy starts the screensaver after two and a half minutes and locks after five. It doesn't suspend, on battery or on a charger. You can change both times in [`~/.config/omarchy/shell.json`](https://omarchy.org/manual/toggles-idle-screensaver/), but 4.6.3 has no setting for idle suspend. If you want it to sleep when you walk away, choose **Suspend** from the System menu.

## Check whether it really slept

After you open the lid, run:

```bash
journalctl -b | grep -E 'Lid (closed|opened)|PM: suspend' | tail
```

If `PM: suspend entry` comes after `Lid closed`, the laptop slept. If the next line is `Lid opened`, it stayed awake the whole time. If the battery died, use `journalctl -b -1` instead, which reads the session before the last start.

After at least five minutes asleep on battery, the power panel (`Super + Ctrl + P`) also shows how fast the battery drained.

If the laptop wakes up but the touchpad doesn't, see [how to get the touchpad back](/blog/omarchy-touchpad#the-touchpad-stopped-working). If it wakes up without Wi-Fi, see [how to get Wi-Fi back after sleep](/blog/omarchy-wifi-not-working#wi-fi-is-gone-after-sleep). If there is no sound, see [what to do when the speakers go silent](/blog/omarchy-sound-not-working#omarchy-can-see-your-speakers-but-theyre-silent).

## How we checked this

We read the lid, idle and update scripts in Omarchy 4.6.3, and the lid code and [documentation](https://www.freedesktop.org/software/systemd/man/latest/logind.conf.html) of systemd 262.2. We also ran Omarchy's own lid-close test, which uses simulated hardware, and it passed. We ran the commands that add and remove the settings files in a test folder.

We did not test this on a real laptop. The charger fix has been: bitshaker [closed the lid of a MacBook Pro](https://github.com/omacom/omarchy/issues/22461) with the setting in place and confirmed that it slept and woke up.

Does your laptop behave differently? [Tell us the model and what happened](/contact).
