+++
title = "How to roll back an Omarchy update"
slug = "omarchy-rollback-update"
description = "Boot the snapshot from before a bad Omarchy update, restore it, and avoid two problems that follow: lost Docker data and skipped migrations."
author = "Omarchy Dispatch"
date = "2026-12-22"
updated = "2027-01-01"
draft = false
+++

Omarchy takes a snapshot of the system before each update. To go back, start the computer from that snapshot, check that the problem is gone, then restore it.

How you do that depends on which boot loader you have. Run this to find out:

```bash
omarchy-boot-backend
```

If the computer no longer starts, try both keys: hold `Space` for systemd-boot, or press any key as Limine appears. If you aren't sure the update is to blame, [find out where it gets stuck](/blog/omarchy-black-screen).

This guide was checked against the source of Omarchy 4.6.3.

## Before you restore

**If you use Docker, back up your containers' data first.** On a standard install, `/var/lib/docker` is part of the system snapshot. Restore a snapshot from Tuesday and a database in a Docker volume goes back to Tuesday too. [dimenus reported this](https://github.com/omacom/omarchy/issues/23754) for 4.6.1, and the project is [tracking it](https://github.com/omacom/omarchy/issues/8953).

Anything else that keeps its data under `/var/lib` has the same problem, such as a PostgreSQL server you installed yourself.

Already restored? With systemd-boot, your newer data is still in the system you replaced. The steps below show how to get back to it.

**Don't keep retrying the update.** Omarchy keeps five snapshots and deletes the oldest. Every run of `omarchy update` takes a new one, so five more tries can push out the snapshot you need. To keep one, find its number and take it off the cleanup list:

```bash
sudo snapper -c root list
sudo snapper -c root modify -c "" 12
```

Replace `12` with your number. When you no longer need it, run `sudo snapper -c root delete 12`, because it holds on to disk space.

## Roll back with systemd-boot

Most new installs use this.

1. Open the Omarchy menu with `Super + Space` and choose **System > Snapshots**. If the desktop doesn't load, hold `Space` while the computer starts.
2. Pick the snapshot from before the update. Each one shows its Omarchy version and date.
3. Use the computer for a few minutes. System changes you make here disappear when you restart, but changes to your own files are real.
4. If the problem is gone, choose **System > Snapshots > Restore This Snapshot** and restart.

You can do the same in a terminal:

```bash
omarchy snapshot list
omarchy snapshot boot 12
omarchy snapshot restore 12
```

The system you replaced stays in the boot menu as **Before restore**. If you regret the restore, this brings it back:

```bash
omarchy snapshot restore backup
```

Omarchy keeps only one of these. The next restore replaces it.

## Roll back with Limine

Older installs, BIOS computers and Intel Macs use Limine.

1. Restart, and press any key as soon as Limine starts. Its menu is hidden by default.
2. Pick a snapshot by its version and date.
3. When the desktop loads, click the notification that offers to restore. If you don't see one, run `omarchy snapshot restore`.

Setting up Secure Boot from the Omarchy menu moves you from Limine to systemd-boot. That deletes your older snapshots, so don't do it while you still need one.

## What a restore changes

| Goes back | Stays as it is now |
| --- | --- |
| Installed packages and the kernel | Your files in `/home` |
| System settings in `/etc` | App and desktop settings in `~/.config` |
| Docker data and most of `/var/lib` | System logs in `/var/log` |

So a restore won't undo a broken edit to `~/.config/hypr`. If that is the problem, [reset the file instead](/blog/omarchy-change-keybindings).

## Updating again after a restore

Do this before your next update, or parts of it will be skipped.

An Omarchy update also runs migrations, small scripts that change your system to match the new version. Omarchy records the finished ones in your home folder, which a restore doesn't touch.

After a restore, the changes are gone but the records say they were made. The next update skips them without a warning. One person [ended up with 131 skipped migrations](https://github.com/omacom/omarchy/issues/9828) and several new apps missing. A [fix is in review](https://github.com/omacom/omarchy/pull/21021), but it isn't in 4.6.3.

Until then, move the outdated records away before you update again. First list the ones made after your snapshot. Use the date and time of the snapshot you restored, which `omarchy snapshot list` shows:

```bash
find ~/.local/state/omarchy/migrations -name '*.sh' \
  -newermt '2026-12-20 14:05'
```

If the list looks right, move those files and update:

```bash
mkdir -p ~/undone-migrations
find ~/.local/state/omarchy/migrations -name '*.sh' \
  -newermt '2026-12-20 14:05' \
  -exec mv -t ~/undone-migrations {} +
omarchy update
```

Move only the records from after the snapshot, not the whole folder. Some migrations also change files in your home folder and may overwrite edits you made since, so back up `~/.config` first.

Wait until the bug that made you roll back is fixed. Search the [Omarchy issues](https://github.com/omacom/omarchy/issues) for it before you update.

## If the update stopped with an error

You may not need a rollback. Save the log before you restart, because `/tmp` is normally emptied:

```bash
cp /tmp/omarchy-update.log ~/
```

Then look for one of these messages:

| Message | What to do |
| --- | --- |
| You need at least 10 GiB free | Nothing was changed. Free some space and run the update again. |
| Do not reboot until omarchy update completes | The files needed to start the computer failed a check. Run `omarchy update` again before you restart. |
| Continuing the update without a snapshot | This update has no snapshot to go back to. An older one may still work. |

For any other error, fix what it names and run `omarchy update` again.

## Make sure the next update has a snapshot

An update carries on even when its snapshot fails. One [confirmed cause](https://github.com/omacom/omarchy/issues/24012) is a fingerprint prompt that times out. To be safe, take one yourself first:

```bash
omarchy snapshot create
```

Go ahead when it says "Snapshots can be selected during boot." On a laptop, leave the lid open until the update finishes, because [closing it can suspend the computer partway through](/blog/omarchy-suspend-on-lid-close#keep-the-lid-open-during-an-update).

If it says "No Snapper configs found" instead, run `sudo snapper list-configs` before you follow its advice. When `root` is in that list, your setup is fine and the password step failed. The suggested command would [overwrite your snapshot settings](https://github.com/omacom/omarchy/issues/10421).

## How we checked this

We read the 4.6.3 scripts that create, start and restore snapshots, and the project's own [snapshot manual](https://omarchy.org/manual/system-snapshots/). We ran the steps for moving migration records against Omarchy's real migration script, using test files. We did not restore a snapshot on a real computer.

Found a mistake, or a rollback that went differently? [Tell us](/contact).
