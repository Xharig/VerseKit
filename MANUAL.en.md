# VerseKit: Manual

[Deutsch](MANUAL.md) · **English** · [Back to the overview](README.en.md)

This is the technical part: how VerseKit spots blueprints, which files it creates and what you can set by hand. You need none of it to use the tool. The wizard and the settings inside the program are enough.

## How VerseKit works

1. **On start** VerseKit goes through the stored logs of earlier sessions (`logbackups/`) and quietly adds everything it finds to your collection. Nothing is lost if you played without VerseKit running. Those blueprints are **not** reported as new. If the stored logs don't reach far enough back, VerseKit says so as an <img src="assets/symbole/16/hinweiszeile-grau.png" width="16" alt=""> line instead of passing off an incomplete list as complete.
2. **In the background** the **`Game.log`** is read, every 3 seconds, adjustable. *(The wording of the blueprint message depends on your game language. VerseKit works it out by itself, see below.)* When the game writes `Added notification "Blueprint Received: <name>: "` on unlock, the blueprint is in the list **immediately** (<img src="assets/symbole/16/bestaetigt-gruen.png" width="16" alt="">) and in your collection. There is no intermediate stage: what the `Game.log` says is what the game did. There is nothing to confirm.
3. Every new line is inserted at the top (name · type · `M/1/A` · time) and a short sound plays.
   - **Once a minute** the craftable catalogue is checked. If it grew, CIG made something **newly craftable** with a patch, and a blue line appears. This has nothing to do with your own unlocks. The comparison state is kept as `catalog-seen.json` in its own folder and survives restarts. On the very first start only the baseline is set.
4. **Type, size, grade and class** are read from the game data of your own installation and cross-checked against scmdb.net. Where the game data cannot be read, scmdb.net steps in. Above all of it are your own corrections from `bp-overrides.json`.
5. **Your collection** grows along and stays in `bestand.json`, with a note where each blueprint came from (log, catch-up, import). That is the "which ones do I have" list.

> **Why read the log directly?** Reading it yourself gets you there in seconds, with nobody in between.

Files watched:

```text
…\StarCitizen\LIVE\Game.log                 (the game, the actual source)
…\StarCitizen\LIVE\logbackups\              (earlier sessions, read on start)
```

Its own files (collection, settings, cache) live in a folder of their own under *Documents*. Where exactly is shown under **Settings → Game & data → Installation & paths**, which can also move it. For a single run the `VERSEKIT_HOME` environment variable does the same.

### Game language

The blueprint message in the log is translated, and VerseKit **works out by itself** how it reads in your client. It knows over 700 blueprint names. If a log line contains one of them, the text in front of it is the phrase it was looking for. That works for languages nobody planned for: French and Spanish just as well as English.

German and English are additionally built in, and you can add your own in `phrasen.json` in its own folder:

```json
{ "phrasen": ["Blueprint Received"] }
```

### Setting your own paths

If Star Citizen isn't in one of the usual places, you enter the folder yourself, in `einstellungen.json` in its own folder:

```json
{
  "spiel_ordner": "D:\\Games\\StarCitizen\\LIVE"
}
```

`spiel_ordner` is the folder of the game (usually `LIVE`). The `Game.log` does not have to be in it yet: the game creates it at its first start. An empty field means "search automatically". Restart VerseKit after changing it.

> If VerseKit can't find the game, it creates this file **by itself** on start and tells you where it is. You don't have to create it by hand. The file lists the places that were searched next to each field, as does the window. So you can see what such a path looks like on your system instead of guessing.

### Windows and Linux side by side? One folder for both

If you boot the same machine into Windows sometimes and Linux other times, you otherwise keep **two separate blueprint collections** without noticing. Each system reads the game logs it can see and writes into its own folder under *Documents*. You only find out months later, when blueprints are missing on one side.

**The fix is a setting, not a sync:** put the folder for your data on a disk **both systems can see**, and point both systems at the same path, under *Settings → Game & data → Installation & paths → Folder for your data*. Linux reads NTFS, so a shared data drive is enough.

After that there is only **one** collection. Nothing is copied and nothing is synced, so nothing can drift apart or overwrite anything.

> When you switch, VerseKit asks whether your existing data should come along, and checks every copied file against the original. The old folder is left completely intact, nothing is deleted.

The same works across **two machines** if both use the same cloud or network folder. ⚠️ There, only one VerseKit should run at a time.

### On Linux

**Where the game is looked for.** In these Wine prefixes, each below `drive_c/Program Files`, `drive_c/Program Files (x86)` and `drive_c`:

| From | Folder |
|---|---|
| lug-helper | `~/Games/star-citizen`, `~/Games/star-citizen-live` |
| Wine | `~/.wine` |
| Lutris | `~/.local/share/lutris/prefixes/*`, as a Flatpak `~/.var/app/net.lutris.Lutris/data/lutris/prefixes/*` |
| Bottles | `~/.local/share/bottles/bottles/*`, as a Flatpak `~/.var/app/com.usebottles.bottles/data/bottles/bottles/*` |
| Own folders | `~/Games/*` |
| Heroic | `~/Games/Heroic/Prefixes/*`, with Proton `…/pfx` |
| Steam with Proton | `~/.local/share/Steam/steamapps/compatdata/*/pfx`, as a Flatpak `~/.var/app/com.valvesoftware.Steam/data/Steam/steamapps/compatdata/*/pfx` |

If your prefix lies elsewhere, enter the folder of the game in the assistant or in `spiel_ordner` (see above).

**Application menu.** *Settings → General → Entry in the application menu* writes `~/.local/share/applications/versekit.desktop` (or below `$XDG_DATA_HOME`) and the icon next to it in `icons/hicolor/256x256/apps/versekit.png`. It starts the AppImage file itself, not the unpacked temporary folder. An update brings name and icon of an existing entry along. A deleted one is not made again. The entry of the previous version (4.x) is taken over.

**Start at login** writes `~/.config/autostart/versekit.desktop` (or below `$XDG_CONFIG_HOME`). If you switch the entry off in the settings of your desktop, it counts as off.

**Sound and system message.** The signal sound plays through `canberra-gtk-play`, `paplay` or `pw-play` with the freedesktop sounds, whichever is there. Without any of them it stays silent. The system message needs `notify-send` (package `libnotify`). If it is missing, the setting says "not available here".

**Shortcut.** On X11 it works everywhere. On Wayland no program can claim a key for the whole desktop. VerseKit runs through XWayland there, and the key works while the game is in front. To have it work everywhere, *Settings → Overlay* shows a ready command below the shortcut that you put on a shortcut of your own in the system (KDE Plasma: *System Settings → Keyboard → Shortcuts → Add New → Command or Script*). If VerseKit is already running, the command opens the main window instead of starting VerseKit a second time.

**Game keys through `/dev/uinput`.** When VerseKit sends a game key into the game (for example from a Stream Deck key), it goes through `/dev/uinput` like from a real keyboard, under X11 and Wayland, also into Wine and Proton. Under X11 (XWayland too) VerseKit sees whether the game is in front. Your account needs write access to `/dev/uinput` for this. If it is missing, the inspector of the key says so. Set it up once, then log out, log in again and restart VerseKit:

```
echo 'KERNEL=="uinput", GROUP="input", MODE="0660", OPTIONS+="static_node=uinput"' | sudo tee /etc/udev/rules.d/60-versekit-uinput.rules
sudo usermod -aG input $USER
sudo udevadm control --reload-rules && sudo udevadm trigger
```

**Windows only:** the icon in the tray next to the clock, the blueprint, refinery and inventory scans, reading FPS and player count, Touch Portal and the Stream Deck plugin. The signature scanner also runs under X11. The settings say so where it matters.

### Waiting for specific items

Waiting for one particular blueprint? Click the **star** next to its name in the blueprint catalogue. The search box finds it in seconds, and the **watchlist** filter shows what you're waiting for.

When a watched blueprint appears, VerseKit announces it in gold with a star and its own sound and **ticks it off on the watchlist**. It stays there so the "Watchlist only" progress counts it. The star takes it off again.

<details>
<summary>For advanced users: patterns instead of names</summary>

Sometimes you wait for something whose exact name does not exist yet, such as "any helmet for the heavy armour". For that, `watchlist.json` in its own folder knows **patterns** as well as the names you clicked:

```json
{
  "namen": ["Attrition-5 Repeater"],
  "eintraege": [
    { "titel": "Helmet for the heavy armour", "muster": ["manticore helmet"] },
    { "titel": "Any cooler", "muster": ["cooler"] }
  ]
}
```

A pattern entry has a **title** of your choice (it shows up later in the message) and any number of **patterns**, which are checked in lower case as a part of every new catalogue entry. So `cooler` hits every cooler, `manticore helmet` only that one.

You don't need this by hand: for one particular blueprint the star in the list is enough.

</details>

## Translating the game

Under **Game settings → Translation** you choose which text file Star Citizen reads, set apart for every installed channel (LIVE, HOTFIX, PTU). HOTFIX and PTU can follow the main installation.

- **Luftwerft:** German, English, French, Italian, Spanish, Bavarian (for fun), Dutch and Portuguese (Portugal, Brazil), for LIVE and PTU. New languages on Luftwerft's list appear by themselves.
- **Dymerz:** German, French, Italian, Spanish, Portuguese (Brazil) and Turkish, for LIVE and HOTFIX.
- **StarStrings** (MrKraken): tidied English, for LIVE and PTU.
- **English from the game**, **No translation** or your **own address** (zip or `global.ini`, `https://` only, 80 MiB at most).

VerseKit fetches new versions by itself. Up to three earlier text files are kept, **Bring back the previous text file** restores them. Changes take effect at the next game start. With **No translation** there are no VerseKit details in the game either.

## Details in the game texts

Under **Game settings → Game → Game texts** VerseKit writes into the game's texts, each part can be switched off:

- **Contract texts:** `[BP]` in the title, if wanted with the needed reputation and, while “Reputation reward in contract title” is on (on by default, can be switched off), behind it the reputation the contract brings such as “+200/400/800 XP”, in the description the blueprints with a box for what you own, plus rank, chance, reputation, reward, cooldown and whether it can be shared or repeated.
- **Items:** class, size and grade next to the name, below the description blueprint, crafting and stock stats.
- **Ranks:** the reputation thresholds.

**Remove again** restores the original lines character for character.

## Trade data from UEX

Prices, terminals, trade routes, ships and shop lists come from [UEX Corp](https://uexcorp.space) (`api.uexcorp.uk`). No account is needed.

| Data | How often |
|---|---|
| Commodity prices, buying and selling, ships | once a day |
| Trade routes | every 6 hours |
| Shop catalogue, goods catalogue, places | per game build |

Without a network the old data stays. Under **Settings → Connections → Services** you can enter an optional **UEX token** of your own (**Get a token at UEX**, create an app there and copy the bearer token). It is kept in the system's secret store only, never in settings, backup or report, and is sent to `api.uexcorp.uk` only.

## Streamer mode

**Settings → General → Privacy → Streamer mode**, off by default. VerseKit then shows “[Redacted]” in its windows, the overlay and system messages instead of player name, account, unit and org members, folders and paths, e-mail addresses, codes and IDs, and also balance and finance figures. The head bar says “Streamer mode on”.

It only affects what VerseKit shows: copy buttons and files keep the plain text, the game itself and the keys of Stream Deck and Touch Portal stay as they are.

## Mining: signature table

*Mining → Signature table* lists the scanner value of every raw material for 1 to 4 chunks, by group: ores, asteroid types, vehicle mining (ROC), hand mining (FPS) and salvage. A click on a column head sorts. “–” means there are never that many chunks of it.

The search takes a name or the value seen in the game. A value shows the raw material and the number of chunks, also more than four. It allows a deviation of at most 0.05 % (±4 at 8,540). `~8540` searches with 10 %.

The values are those the signature search and the mining scanner use (game data and mining data). For salvage, and for ROC and FPS without game data read, a fixed value built into VerseKit applies.

## Protection of the game files

Before VerseKit changes a game file (bindings, `user.cfg`, `attributes.xml`, `global.ini`), three things are in place:

- the copy beside the file, the last ten are kept,
- once, the state before the very first write as `<file>.versekit-vorher`, which nothing overwrites,
- a complete backup in the data folder (`auto-…-schreiben-…zip`, at most one every ten minutes, the last five are kept).

If the copy cannot be made or is not as large as the file, VerseKit writes nothing and tells you to check the write permissions of the folder. When VerseKit sees in the process list that Star Citizen has ended, it writes to the game files again 30 seconds after the last write of the `Game.log`. If the process list cannot be read, it is 5 minutes.

## Game telemetry

VerseKit reads the official telemetry of Star Citizen 5.0. In the game you turn it on under Esc → Options → tab “Comms, FOIP, VR & Head Tracking” → at the very bottom. VerseKit takes the password (the passphrase) from your game profile first. You only have to paste it if the game runs on another computer. VerseKit takes the port from the `user.cfg` (`grpc.client.server.port`). Under *Settings → Game & data* the button “Turn on telemetry in the game” writes the needed line into the `user.cfg`, only on your click and with the game closed, after a copy of the file.

## Touch Portal

Game actions on buttons of [Touch Portal](https://www.touch-portal.com/) (tablet or phone as a button deck), Windows only for now. Plug-ins need **Touch Portal Pro**.

Set it up under *Settings › Keys & Stream Deck* on the tab **Touch Portal**. VerseKit and its overlay must be running.

1. Best quit Touch Portal, then press **Set up in Touch Portal**. VerseKit puts the plugin, the icon pack and the pages **VerseKit Ship**, **VerseKit Power**, **VerseKit Doors & lights** and **VerseKit** into Touch Portal and switches the **interface for the plugin** on (the same switch as on the tab *Stream Deck*). Without Touch Portal installed, a button leads to its website instead. If it was never started, start it once. After the setup and the restart of Touch Portal, your start page *(main)* shows the button **VerseKit**. It leads to the **VerseKit start page** (page *VerseKit*), from there you reach every VerseKit page and with **Main** return to *(main)*. Every other page has a button **VerseKit** back to the start page. All actions (game actions, VerseKit actions as on the Stream Deck, emotes) are listed under **VerseKit** when you edit a button, so you set things up as you like.
2. Start Touch Portal again and confirm that it may trust the plug-in. **Status** on the tab then says “Connected: the plugin is asking.”
3. Another click (after an update) replaces the VerseKit files and pages, also your changes to them. Other pages stay as they are. On your start page *(main)* the setup puts a button **VerseKit** into the first free place. Places in use stay as they are, and the page as it was lies beside it as `(main).tml.versekit-sicherung`. If no place is free, the tab says so and you add the button yourself. By hand it works too: wrench › *Import plug-in...* (`VerseKit.tpp`), *Import Icon Pack...* (`VerseKit-Icons.tpi`) and the pages from `VerseKit-Seiten-en.tpz2`. All files lie in the program folder (`%LOCALAPPDATA%\Programs\VerseKit`).
4. When editing a button, the actions are listed under **VerseKit**, sorted into groups. Under *On Hold* the game key stays pressed as long as you hold the button.
5. Dangerous actions (eject, all power off) exist under *On Hold* only. They reach the game after being held for 1 second.

You can put the state **VerseKit connected** (`yes` / `no`) on a button. Without VerseKit running the buttons do nothing. If the game has no key for an action, VerseKit opens its page “Keys & Stream Deck”.
### State on the buttons

The buttons of the ready made pages show what is going on in the game through the **On Event** tab of the button: doors, door locks, lights and the power of weapons, shields and engines change title and colour (open/closed, on/off). You build your own buttons the same way: tab *On Event*, block *When VerseKit state is/changes to …*, in it *Change title to* (with `${value:…}` for the value). Every switch has an event (*When VerseKit … is*). The states are in the group **Switches** (words like `open`/`closed`, `on`/`off`, independent of the language) and in the groups of the telemetry. Doors and locks are one value for all doors of the ship. The telemetry knows no single door. The telemetry is the official one of the game (from Star Citizen 5.0). When it is off, the buttons show “–”.

### Operating VerseKit itself

The group **VerseKit** holds the actions of the Stream Deck keys: overlay, main window, reading the refinery, scanning a blueprint, my stock and the unit stock, handle search, game picture, mining scanner, click-through, sounds, bindings folder, refinery jobs, executive hangar, balance, contract, ship and **Open page** (you pick the page from the list). The ready made page **VerseKit** has the most important ones. What the keys of the Stream Deck show is available as states (group *VerseKit*), such as overlay on/off, refinery jobs or readiness.

### Live values

The plugin provides states you can show in the text of a button: ship name, number and title of the contract with its objective and step, and all telemetry values (balance, shields, fuel, quantum, power, warnings and more). Values with a share also come as a percentage. What is not delivered at the moment shows “–”. Telemetry needs a game version that sends it, and telemetry switched on in VerseKit.

**Power:** The game delivers only *on* or *off* per system, no distribution of power between weapons, shields and engines. So you can show what is switched on. Switching is done with the game actions of the group **Power**.

**Symbols that change:** For doors, door lock and the power systems there are picture states (group *Pictures*). Add the action *Visuals › Change Visuals By Plug-in State* to the button and choose the picture state as its symbol.

### Searching your stock

Put the action **Stock: search item** (group *My stock*) on a button and enter the name or a part of it. After pressing, item, total amount and places are in the three states of the group *Stock* and are refreshed. The plugin only reads the stock, it changes nothing.

### Icon pack

The icon pack `VerseKit-Icons.tpi` (set up with the rest) holds one symbol in the VerseKit colour for every game action.


## Trade routes

The switch “Space stations only” at the top limits start, destination, single
trips, chains and “Search everywhere” to terminals that UEX places on a space
station, for example for a Hull C that cannot land when loaded. This includes the
Lagrange stations, the gateways, the orbital stations and GrimHEX. Cities (also
Levski), outposts and ground bases do not count. The switch does not check whether
a station has a cargo deck for the ship. The setting is remembered, also after
“Reset”.

It is the same switch on the page “Selling”: there it applies to the places to
sell and buy, the best prices and the selling route. A good that no station takes
is named by the route as unsold.

## KRT website

For members of Das Kartell: VerseKit syncs My hangar with the hangar on `das-kartell.org`, in both directions. Out of the box this is off.

1. Sign in on the website, make a token under *Mein Hangar* at *Verse-Kit-Datenabgleich* and copy it. It is shown only once.
2. In VerseKit under *Settings › Connections › Das Kartell › KRT website* paste the token and press **Connect to the website**. Give the token to nobody: whoever has it can change your hangar there.
3. The preview shows what is missing in VerseKit, what is missing on the website, what is the same and what VerseKit cannot match. Nothing has been changed so far.
4. Take ships that should not be synced out with **Leave out**. This matters most for ships rented in the game: the website does not tell VerseKit about those, so they look as if they were missing there.
5. **Start the sync**. From then on VerseKit syncs at the start, about a minute after a change, every 30 minutes and with **Sync now**. Before this changes your hangar for the first time, VerseKit puts a copy into the data folder as `hangar.vor-kartell-<time>.json`.

If a ship is missing on one side later on, it is listed under the questions: you decide whether it is removed on the other side too or kept. With **Remove all** VerseKit first names the number on each side and asks once more. The loadout and purchase data of a ship in VerseKit go with it. So before every such sync VerseKit puts a copy into the data folder as `hangar.vor-entfernen-<time>.json`, and the last five stay. If something changed since the preview, no sync starts and you see the new preview first. What is compared is the count per ship type. If one side does not know how you got a ship, it still counts as the same ship, and a known way is never replaced by "unknown". Insurance, loadout and your own names in My hangar stay as they are. Ships VerseKit knows only from the Basetool and vehicles that come with a ship do not go to the website.

The token does not expire. If you make a new one on the website, the old one stops working at once. VerseKit then tells you, and you paste the new one.

**Disconnect** makes the token invalid on the website and deletes it in VerseKit, the ships stay on both sides. If the website cannot be reached, VerseKit tells you. Then disconnect there too under *Mein Hangar*. If you connect again, it starts with the preview again. What exactly is sent is in the [privacy statement](PRIVACY.en.md#krt-website).

## Settings

In `einstellungen.json` in its own folder, a text file, not code. Restart VerseKit after changing it. The file is created on first start and explains every field itself.

| Field | Meaning | Default |
|---|---|---|
| `sprache` | Interface language: `auto`, `de` or `en` | `auto` |
| `spiel_ordner` | Where Star Citizen is (empty = search automatically) | empty |
| `pruefintervall_sekunden` | How often `Game.log` is checked, 1 to 60 allowed | `3` |
| `signalton` | Short sound on a find | `true` |

> VerseKit remembers the position and size of the overlay when you move it and when it closes (`watcher.json` in the same folder). Just drag it where you want it. The program deliberately sets **no** fixed starting position: where an overlay sits well depends on the monitor setup. Delete the file to reset it.

> **Your own corrections:** If the class, size or grade of a blueprint is wrong, you can override it in `bp-overrides.json` in its own folder. It takes precedence over every other source. If the file lives elsewhere, give its path in the `VERSEKIT_OVERRIDES` environment variable.

**Environment variables**, for a one-off case, without changing anything permanently:

| Variable | Effect |
|---|---|
| `VERSEKIT_HOME` | different folder for collection and settings |
| `SC_INSTALL_DIR` | different game folder |
| `VERSEKIT_NO_NET=1` | **no** network access, neither game data nor update check nor messages |
| `VERSEKIT_SPRACHE` | language for this run (`de` / `en`) |
