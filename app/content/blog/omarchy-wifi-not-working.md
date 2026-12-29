+++
title = "Omarchy Wi-Fi not working: how to fix it"
slug = "omarchy-wifi-not-working"
description = "No networks, a rejected password or no Wi-Fi after sleep in Omarchy? One command shows where it fails, so you can go straight to the fix for your case."
author = "Omarchy Dispatch"
date = "2026-12-28"
updated = "2026-12-29"
draft = false
+++

If Wi-Fi worked a few minutes ago, restart it first. Press `Super + Space` and choose **Update > Hardware > Wi-Fi**. This turns Wi-Fi back on and looks for networks again.

If that doesn't help, open a terminal with `Super + Return` and ask Omarchy what it can see:

```bash
omarchy rollcall wifi
```

Find the answer here:

| What it says | What to do |
| --- | --- |
| `turned off` or `turned off in NetworkManager` | Run `omarchy restart wifi` |
| `turned off by a hardware switch` | Look for a Wi-Fi or airplane key on your laptop |
| `on, not connected` | [Check the password](#the-password-is-rejected) or [find a missing network](#your-network-isnt-in-the-list) |
| `connected` | [Get the internet working](#connected-but-no-internet) |
| `not managed by NetworkManager` | [Wake it up again](#wi-fi-is-gone-after-sleep) |
| `NetworkManager reports the adapter unavailable` | Restart the computer. If you came from Omarchy 3, [check for an old setting](#the-adapter-is-unavailable) |
| `NetworkManager is not running` | Run `sudo systemctl enable --now NetworkManager` |
| `NetworkManager did not answer` or `does not see the Wi-Fi adapter` | Restart the computer |
| `has no wireless interface`, `reports no Wi-Fi adapter` or `no Wi-Fi hardware found` | [Bring the Wi-Fi card back](#omarchy-cant-use-the-wi-fi-card) |

If it fails only after sleep, [start here instead](#wi-fi-is-gone-after-sleep).

The command needs Omarchy 4.6 or newer. Run `omarchy version` to see which one you have. This guide was checked against the source of Omarchy 4.6.3.

**Need to get online now?** Plug in a network cable. You can also connect an Android phone by USB and turn on USB tethering in its settings. Either one usually works without any setup. An iPhone won't work over USB until you install the `usbmuxd` package, and that takes an internet connection.

## The password is rejected {#the-password-is-rejected}

Press `Super + Ctrl + N` to open the network panel and choose your network. If Omarchy asks for the password, type it again. The eye icon shows what you typed. If it doesn't ask, it is using the password it saved.

If you **changed the password on your router**, Omarchy may keep trying the old one. The panel then says **Network lost** and [never asks for the new password](https://github.com/omacom/omarchy/issues/8620). This happens on some networks that use WPA3, the newest kind of Wi-Fi security, and on some phone hotspots. A [fix](https://github.com/omacom/omarchy/pull/25365) is finished but isn't in 4.6.3. With it, the panel still says **Network lost** for a moment, then asks for the password.

To fix it, point at the lock next to the network's name and choose **Forget network**. Then select the network again and type the new password. You can also forget it from a terminal:

```bash
omarchy network wifi forget "Network name"
```

### Work and school networks

If your network asks for a username as well as a password, a correct password can still be refused. Omarchy [gives up after eight seconds](https://github.com/omacom/omarchy/issues/12270), and some large networks take longer to answer. When you type your login into the panel, it can also use only one sign-in method, called PEAP with MSCHAPv2.

For eduroam, use your school's own installer from [cat.eduroam.org](https://cat.eduroam.org). It saves your school's settings. After that, select eduroam in the panel. If the panel still asks for your password, press `Esc`. Typing it there [creates a second connection](https://github.com/omacom/omarchy/issues/11791) without your school's settings. Use a terminal instead:

```bash
nmcli --ask connection up eduroam
```

We haven't been able to try this on a real eduroam network.

For a company network, ask your IT team for the Linux settings.

## Your network isn't in the list {#your-network-isnt-in-the-list}

### It's a hidden network

The panel can't add a network that hides its name. Use a terminal:

```bash
omarchy network wifi connect "Network name" --hidden --password-stdin
```

Nothing seems to happen at first. Type the password and press `Enter`. Anyone looking at your screen can read it as you type.

Don't leave out `--password-stdin`. Without it, Omarchy can't see that the network needs a password, so it tries to join without one. If your network uses only WPA3, this command may fail too. In that case, let the router show the network's name, or turn on its mixed WPA2 and WPA3 setting.

### Only the 5 GHz or 6 GHz network is missing

Each country allows different Wi-Fi channels, so your computer needs to know where it is. Omarchy sets this from the time zone you chose during installation. Check it with:

```bash
grep ^WIRELESS /etc/conf.d/wireless-regdom
```

You should see your country's two-letter code, such as `WIRELESS_REGDOM="DE"`. If nothing is printed, add your own country and restart:

```bash
echo 'WIRELESS_REGDOM="DE"' | sudo tee -a /etc/conf.d/wireless-regdom
```

Use the country you are in. A missing country code can also let you see a 6 GHz network [but not join it](https://github.com/omacom/omarchy/pull/23521).

## You upgraded from Omarchy 3 {#you-upgraded-from-omarchy-3}

Omarchy 4 uses a different program for Wi-Fi. It replaced `iwd` with NetworkManager, so older advice that mentions `iwctl` or `impala` no longer applies.

### Your saved networks are gone

The upgrade [doesn't move your saved networks](https://github.com/omacom/omarchy/issues/8996), but the passwords are usually still on your disk. This shows them on your screen:

```bash
sudo grep -r Passphrase /var/lib/iwd
```

Each line starts with a file named after the network, and the password comes after `Passphrase=`. If the file name is `=` followed by letters and numbers, the network has special characters in its name. If a network is missing, you'll need to get its password again.

Join the networks in the panel with those passwords. A [fix that moves them for you](https://github.com/omacom/omarchy/pull/12078) is in review.

### The adapter is unavailable {#the-adapter-is-unavailable}

If NetworkManager was ever set to use `iwd` on your computer, that setting survives the upgrade, but `iwd` doesn't. Omarchy didn't add the setting itself, so most people don't have it. If you have a Mac with an Apple chip, skip this part, because those can use `iwd` on purpose. On any other computer, run:

```bash
grep -rs wifi.backend /etc/NetworkManager/conf.d
```

If it prints nothing, try [the steps for the Wi-Fi card](#omarchy-cant-use-the-wi-fi-card) instead. If it prints a line that ends in `iwd`, move that file out of the way and restart NetworkManager. This is the fix that [skoom21 used on a Dell Latitude](https://github.com/omacom/omarchy/issues/7323). Use the file name from your own result if it isn't `wifi_backend.conf`:

```bash
sudo mv /etc/NetworkManager/conf.d/wifi_backend.conf ~/
sudo systemctl restart NetworkManager
```

### The connection keeps dropping

If the upgrade was interrupted, both programs can end up running and fighting over the same card. That made Sodlex4's Wi-Fi [unreliable for about three months](https://github.com/omacom/omarchy/issues/22219). See if the old one is running:

```bash
systemctl is-active iwd
```

If it says `active` and you don't have a Mac with an Apple chip, turn it off with `sudo systemctl disable --now iwd`. Your connection may drop for a moment.

## Omarchy can't use the Wi-Fi card {#omarchy-cant-use-the-wi-fi-card}

When this happens, the network panel just says **NOT CONNECTED**, without a list of networks or an on/off switch.

Start with a full power-off, because a restart may not reset the card. Shut down and unplug the charger. Once the computer is off, hold the power button for 30 seconds. That [brought back romcabrera's Intel card](https://github.com/omacom/omarchy/issues/22322), though it won't fix a missing driver.

If Wi-Fi stopped right after an update, [start the snapshot from before it](/blog/omarchy-rollback-update). If Wi-Fi works there, the update is the likely cause.

If it has never worked, look at the code that `omarchy rollcall wifi` prints, such as `14e4:43b1`. These are known problems:

- **`14e4:43b1`**, a Broadcom BCM4352 card, found in the 2015 Dell XPS 13 9343. The installer [doesn't add its driver](https://github.com/omacom/omarchy/pull/11655). Get online another way, run `omarchy pkg add broadcom-wl-dkms` and restart.
- **`14e4:43a0`**, a Broadcom BCM4360 card, found in many MacBooks from 2013 to 2015. If you installed Omarchy 4.5 or 4.6.0, run `sudo limine-mkinitcpio` and restart. That [fixed crosswick's MacBook Pro](https://github.com/omacom/omarchy/issues/18721) without a reinstall or an internet connection. The 4.6.1 installer doesn't have this problem.
- **Macs with a T2 chip**, made from 2018 to 2020. Their Wi-Fi needs files from macOS, and installing Omarchy [erases them](https://github.com/omacom/omarchy/issues/16287). You can copy them from another Mac with the [t2linux guide](https://wiki.t2linux.org/guides/wifi-bluetooth/). If you haven't installed Omarchy yet, save them first.
- **`17cb:1103`**, a Qualcomm card. An update from December 24 [stopped it from starting](https://github.com/omacom/omarchy/issues/24845) for people on Omarchy's `edge` channel. A fix reached `edge` on December 29. If you're affected, get online another way and run `omarchy update`. Then run `omarchy pkg add ath12k-board-fallback`, because some computers don't get that part on their own. If you put your own `amss.bin` file in place, [remove it first](https://github.com/omacom/omarchy/issues/24845). Shut down fully and start again. People with a ThinkPad and an ASUS Zenbook 14 say this brought their Wi-Fi back.

If yours isn't here, search [Omarchy's issues](https://github.com/omacom/omarchy/issues) for the code.

## Wi-Fi is gone after sleep {#wi-fi-is-gone-after-sleep}

Run `omarchy restart wifi`. If that does nothing, put the laptop to sleep for a few seconds and wake it again. That worked twice for [marcinczenko on a Framework Laptop 13](https://github.com/omacom/omarchy/issues/23023), where the computer woke up but NetworkManager didn't. If Wi-Fi is still gone, restart the computer.

To stop it from happening again, run `omarchy update`. This is where the known problems stood on December 28:

- **AMD versions of the Framework Laptop 13, and the Dell Pro 14 Plus:** [no fix yet](https://github.com/omacom/omarchy/issues/23023). It happens only after some sleeps.
- **Snapdragon X2 laptops from ASUS:** Omarchy 4.6.2 [fixed this on a Vivobook S16](https://github.com/omacom/omarchy/issues/23089). On the Zenbook A14 the fix worked in a test version, but nobody has confirmed it after a long sleep on the regular one.
- **Lenovo Yoga Pro 7 14IAH10:** a [fix is finished](https://github.com/omacom/omarchy/pull/24484) but isn't in 4.6.3.
- **Laptops with a Realtek RTL8852BE card:** a [fix is in review](https://github.com/omacom/omarchy/pull/8090).

Until your laptop has a fix, you can [stop it from sleeping when you close the lid](/blog/omarchy-suspend-on-lid-close#never-suspend-when-the-lid-closes). It will use more battery.

## Connected, but no internet {#connected-but-no-internet}

**In a hotel, airport or café,** open the network panel and choose **Sign into network**. The page opens in its own window.

**If you chose your own DNS servers,** go back to the ones from your router. DNS is what turns a website's name into an address. If it fails, every site looks broken:

```bash
omarchy dns DHCP
```

This was the problem for miquel-b, who had entered [Mullvad's servers under Custom](https://github.com/omacom/omarchy/issues/8921). Those accept only encrypted requests, and Omarchy's **Custom** setting doesn't send them.

**If you use a VPN,** turn it off and try again. If websites work with the VPN on, you can ignore a **LIMITED INTERNET ACCESS** message. Some VPNs [block the test that Omarchy uses](https://github.com/omacom/omarchy/issues/17326).

If your phone has no internet on the same Wi-Fi either, the problem is your router or provider.

## Wi-Fi works but is slow

Your computer may be on the slower 2.4 GHz band. Run `omarchy network band` to see which one you're on, and which others your network offers. If 5 GHz is available, stay on it with:

```bash
omarchy network band 5
```

The 5 GHz band doesn't reach as far. If the connection gets worse, run `omarchy network band auto` before you lose it, because the command only works while you're connected. If you're already offline, move closer to the router first, or forget the network and join it again. The [networking page of the manual](https://omarchy.org/manual/networking/) also covers speed tests and sharing your Wi-Fi with a QR code.

## How we checked this

We read the parts of Omarchy 4.6.3 that run the network panel, the Wi-Fi commands and the hardware check. We ran the Wi-Fi command against a stand-in for NetworkManager, and ran the hardware check on a made-up computer with a missing driver. The messages in this guide come from those runs and from the source.

We did not test any of this on a real Wi-Fi card or network. The fixes for particular computers come from people who reported them, and we link to each report.

Still offline? [Send us what `omarchy rollcall wifi` prints](/contact), along with your computer's model.
