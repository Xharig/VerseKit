# Privacy

[Deutsch](PRIVACY.md) · **English**

VerseKit runs on your computer. There is no account, no advertising and no
tracking. Once a day VerseKit fetches a small file from GitHub, so that it can be counted how many installations
there are of each version (see *Counting active installations*). Only if you agreed, the program reports once a day that it is running and which pages
were used, without any ID. You are asked once. You can change the answer at any time under Settings › General › Privacy (see *Count usage*). This page states in full
what the program reads, what it writes, what it fetches from the internet and what it sends.
The same details, with links to the source code, are on
[versekit.xharig.com/en/deine-daten](https://versekit.xharig.com/en/deine-daten/).

## What is read and written on your computer

### Game folder

VerseKit reads Star Citizen's log files (`Game.log` and `logbackups/`), your
control files and the game's text file. From them come your blueprint catalogue,
your contract log and your statistics.

The logs also contain your RSI handle and your RSI account number. VerseKit
remembers both in your settings (`eigener_account`, `eigene_account_kennung`)
and per log file (`konten-je-log.json`). It uses them to count only the
blueprints of your own account and to assign the statistics to your account.
The handle also prefills the reporter field of the problem report, and with
the Basetool it serves the account check and your own entry in unit storage.

VerseKit also **writes** into the game folder, but only files you could also
edit by hand: the game's text file (`global.ini`, for translation and
blueprint details), the controls (`actionmaps.xml`), the settings
(`attributes.xml`), the graphics settings (`GraphicsSettings.json`) and
`user.cfg`. It puts a copy next to the file first
(`<file>.versekit-<time>`), and it writes nothing while the game runs. Once you
have set up the blueprint details, VerseKit puts them back by itself after a
patch. It clears the game's shader cache only on your click. VerseKit does not
access the memory of the running game.

### Your data folder

Out of the box the folder `VerseKit` in your documents. You change the place
under Settings › Game & data › Installation & paths. If your documents are in OneDrive,
iCloud or another cloud, the folder is there too. It holds everything VerseKit
knows about you: blueprint collection, watchlist, settings, contract log,
statistics, play time, inventory, hangar, relations, error log and the scanner
pictures. Data of a test channel (PTU and others) gets an area of its own, your
LIVE data stays untouched. The backup zip (*Settings › Game & data › Backup & reset*) takes all of that along.

Outside the data folder VerseKit only keeps: a small pointer to the data
folder's place and lock files in your user profile, the update files, the
credentials of the Basetool and the KRT website (see [Security](SECURITY.en.md)) and, only if you switch
it on, the autostart entry. On Linux, at the push of a button, a start menu
entry.

### Keyboard

On Windows, Windows reports every key press to VerseKit (Raw Input). Shortcuts
cannot work in the game any other way, because Star Citizen switches off the
ordinary shortcuts of other programs. This runs as long as the overlay runs.
VerseKit only compares each press with its own
shortcuts (Alt+F12, F9, Alt+F10, Alt+F8 and Alt+F11 out of the box) and keeps in memory
only which keys are held right now. What you type
is neither stored nor sent, and nothing is intercepted: the game gets the same
keys. On Linux VerseKit only reserves its own shortcuts and does
not see other keys.

### Screen

On Windows and on Linux with X11 (XWayland too), and only while Star Citizen is
the window in front. If something else is in front, VerseKit takes no picture.
If another window lies on top of the game, it is in the picture too. On Linux
only the signature scanner and the game picture for the signature window read
the screen, the frame rate and the refinery do not.

| What | When | What it reads | What stays |
|---|---|---|---|
| Signature scanner | only when switched on, off by default | twice a second the area in the middle of the game picture, after a find only around the number | only the crop around the number: taught ones up to 200 (`signatur-bilder`), uncertain ones up to 12 (`signatur-gemerkt`) |
| Frame rate from the game | only when switched on, off by default | the top right corner every three seconds | nothing |
| Refinery (F9) | on your key press | the whole game window once | only after an uncertain reading the table, otherwise the game picture made smaller (at most 2560 pixels wide), the last three (`raffinerie-bilder`), plus the number cells until My Inventory takes them over (`raffinerie-lesung.json`) |
| Game picture for the signature window (Alt+F10) | on your key press | the whole game window once | one file, at most 1280 pixels, the next picture replaces it (`Intern/signatur-spielbild.bin`) |

Whole game pictures can show your handle and your aUEC balance. All pictures
lie in the data folder and go into the backup zip. They are only sent in a
problem report, only privately and only while the switch for private sending is
on (see *Problem report*).

### Game telemetry

The game offers local telemetry on your PC (for example balance, health,
speed). VerseKit reads it over 127.0.0.1 (or from the PC of your
home network whose address you enter yourself) while "Read game telemetry"
is on (Settings › Game & data, on by default). Nothing of
it is uploaded or sent to us or to third parties. The telemetry stays on your
own devices and is not passed on. VerseKit triggers lights, doors, the landing
request and the landing gear in the game only when you press a key on the
Stream Deck or in Touch Portal yourself, never by itself. What VerseKit keeps from it
(account history, flight log, sessions) is stored on your PC in the file
`telemetriebuch.json`. From Star Citizen 5.0 you turn the telemetry on in the
game itself, or you click “Turn game telemetry on in the game” in VerseKit: it then
writes one line into the `user.cfg`, only while the game is closed and only after
a copy of the file. Only for Star Citizen up to 4.x,
VerseKit sets the user environment variable `GRPC_CLIENT_SERVER_ENABLED` on
Windows and removes it again when you turn the telemetry off. If you delete `telemetriebuch.json`,
the book is empty. If the game asks for a passphrase, VerseKit sends it to
127.0.0.1 only. A passphrase you paste is kept in your system's store of secrets.
Backups and error reports do not contain it. If you enter another game PC,
the passphrase travels unencrypted through your own network to that PC. VerseKit does not
take addresses of the internet.

## What is fetched from the internet

Only reads of public data. All that goes along from you is what a search
needs: for the handle search the handle or org name you look for, for prices
the number of the commodity or terminal. As with any request, the other side
sees your IP address. All requests use https.

| For | From | When |
|---|---|---|
| New versions and test versions | GitHub (api.github.com, github.com) | at start and every ten minutes |
| `aktiv.json` of your own version, to count the installations (see *Counting active installations*) | GitHub (github.com) | once a day |
| Build provenance of a downloaded version (see [Security](SECURITY.en.md)) | api.github.com, the provenance bundle from GitHub's storage at Microsoft Azure (blob.core.windows.net) | after every update download |
| Crafting, catalogue, contract and mining data | first the public mirror of the scmdb data on GitHub (raw.githubusercontent.com/KrovaxCode/SCMDB_DATA), otherwise scmdb.net | by itself |
| Prices, shops, places, list of items and goods | UEX (api.uexcorp.uk) | by itself and on the pages |
| Server status | status.robertsspaceindustries.com | on its page and for the start page tile |
| Ship values | cdn.erkul.games | when you open the hangar or a blueprint without data |
| Data of the fleet analysis (Fleetmanifest by Maluh: gameplay loops, ships, vehicles that come along) | GitHub (raw.githubusercontent.com/MaluhTV/SC_Fleetmanifest) | by itself, at most once a day. Without a net the built-in data apply |
| Handle search: profile, organizations and pictures of the handle or org you search for | robertsspaceindustries.com | only when you search |
| Cycle of the Executive Hangar (Contested Zones) | contestedzonetimers.com | on its page, at most every six hours |
| Translations you choose | the respective source (such as StarStrings, Luftwerft, Dymerz) or the address you enter yourself | when you choose it, then refreshed by itself |
| Shared relations list ("Load list" in the handle search) | the address you enter yourself | only on your click |

Every request carries the identifier `VerseKit/<version> (+https://versekit.xharig.com)`.
The usage count and the fetch of `aktiv.json` send `VerseKit/<version>`, the problem report `VerseKit`.

VerseKit loads a shared relations list only when you click "Load list", and
only over https. All that goes there is the usual identifier. The list joins
your relations in your data folder (`beziehungen.json`), and your own marks
stay as they are. VerseKit keeps the address in your settings
(`beziehungen_liste_adresse`).

VerseKit fetches and installs new versions by itself, at the earliest two
minutes after they appear and never while Star Citizen runs. There is no switch
for it.

With the environment variable `VERSEKIT_NO_NET=1` (any value except empty and
`0`) VerseKit fetches and sends nothing at all.

## Counting active installations

So that it can be seen how many installations there are of each version, VerseKit fetches the small file
`aktiv.json` from the release of its own version on GitHub once a day (by universal time, UTC). GitHub counts
these fetches.

- This applies to every installation of a published version, **also if you answered "No" to "Count usage"** or
  have not answered yet.
- Only the usual identifier `VerseKit/<version>` goes along. There is no sign-in and nothing else.
- As with any request, GitHub sees your IP address.
- Xharig only sees a total per version and day. Nothing goes to an own receiver.
- You can switch it off with `VERSEKIT_NO_NET=1`. Then VerseKit fetches and sends nothing at all.
- Programs you built yourself, development builds (`-dev`) and test copies of the data do not fetch the file.
- If the fetch does not work, VerseKit tries again after an hour at the earliest. For this your settings hold the
  day of the last fetch (`aktiv_gezaehlt`) and the time of an open try (`aktiv_versucht`).

## Count usage

Only if you agreed, VerseKit sends exactly these details once a day to `nutzung-versekit.xharig.com`:

| Detail | Example |
|---|---|
| Program version | `5.2.10` |
| System | Windows or Linux |
| Language of the interface and of the game | `de`, `en` |
| which translation you chose for LIVE, only its source, never an own address | `dymerz_de`, `luftwerft_nl`, `eigene`, `ungewaehlt`, `nicht_anfassen` |
| whether you are offered test versions | yes / no |
| which areas are switched on | Ships, Workshop, Trade, Basetool … |
| how the overlay runs | always visible / only on new blueprints |
| whether VerseKit starts with your computer | yes / no |
| the update switch from settings of older versions (no effect in VerseKit 5) | yes / no |
| which tiles of the start page you have hidden | Play time, Computer … |
| whether a Stream Deck or Touch Portal plugin was connected to VerseKit (yes / no) and which version the Stream Deck plugin has, without any device, keys or ID | yes, `5.12.0.1234` |
| which pages of the main window you opened, how often | Blueprint catalogue 12×, Shops 3× |
| how a page was opened | sidebar, jump, overlay, program start, menu filter |
| how many clicks it took to reach a page | Shops: 5× after 2 clicks |
| which page you left again after a few seconds, and where you stayed next | Selling → Shops: 7× |
| how often you added to My Inventory by hand, from a refinery yield or with the refinery scanner | added by hand: 2× |
| how often you opened the "What's new" gallery and opened a page from it | gallery opened: 1× |
| how often you used the menu filter and how often it found nothing, never the word searched for | used: 4×, no match: 1× |
| the age of the installation in whole days, without an ID (from 60 days always 60) | 3 days |
| how many whole days have passed since your last report, never the date (92 or more is sent as 92, missing on the very first report) | 3 days |
| how often something happened outside the pages: overlay shown, Stream Deck key pressed, blueprint or contract recognised in the game, signature or refinery screen read, translation installed, only the count | blueprint recognised: 4× |
| which first steps are done: game folder found, game read along once, first event recognised | game folder, game read |
| how long the main window stayed open each time, only in ranges | 5 to 15 minutes: 2× |

The age is not counted together with version, system or country. This shows
how many people are new and how many are still there after a week, but not
who. Only in three rough groups (new up to 6 days, 7 to 29 days, older) does
the receiver count which parts of VerseKit were used. This shows what people
who stay use. The overview does not show groups with fewer than 5 reports.

The gap in days makes it possible to count how many different people use
VerseKit in a week or a month, without any identifier. The first steps show
where new users get stuck. Here too, no name, no content and no time of day is
sent, only numbers and fixed labels. VerseKit keeps the first steps that are
done in your settings (`nutzung_einrichtung`). Only the number of days is sent, never the date. VerseKit keeps
the date of the installation once, as a day without a time, in your settings
(`installiert_am`). For an installation that already existed it is the oldest
day your data folder proves, otherwise the day of the first start.

The page and action details are only counters since the last report, using
fixed IDs: no content, no amounts, no resources, no search terms, no names, no
times of day. They stay
in your data folder (`seitennutzung.json`) until the next report and are
cleared afterwards. Where the report is not sent (see below), nothing is counted either.

It is sent at start. After that VerseKit looks every hour whether the day's
report has arrived. It only remembers the day once the receiver has accepted
it (`nutzung_zuletzt`). Because the report already goes out at the start,
VerseKit keeps in your settings whether a Stream Deck or Touch Portal plugin was
connected and which version the Stream Deck plugin had (`nutzung_plugins`), and
reports what the earlier run saw.

Plus the **country** that Cloudflare detects on every request by itself, only
the country code, no city, no region. No ID, no name, no RSI handle, no paths.
All that is stored there are counters per day: version, system and country
together, every other detail on its own, the age apart from everything else
except the parts used, in three rough groups (see above).
Details that are not on the list are refused by the receiver. Your IP address
only serves the rate limit for a moment and is not stored.
This counts how many people use VerseKit on a given day and which
parts, but not who, and no single installation can be followed across days.
Only the developer sees the numbers.

The report is off by default. At the first start, and once after the update to
VerseKit 5.11 for an installation that had it on before, VerseKit asks in a
window with the equally sized buttons "Yes, count" and "No". Whoever had it
switched off before is not asked and stays off. Until you answer, nothing is
sent and nothing is counted. VerseKit keeps the answer (`nutzung_melden` and
`nutzung_gefragt` in your settings) and never asks again. Under Settings ›
General › Privacy you change it at any time with the switch "Count usage". When
you switch it off, nothing is sent and nothing more is counted, and VerseKit
deletes the counters so far at the next counting attempt.
`VERSEKIT_NO_NET=1` stops it as well.

The same section of the settings holds the switch "Note about a star on
GitHub". The note shows one single time and sends nothing.

## Downloads from the website

The download buttons on versekit.xharig.com lead through `xharig.com/windows`
and `xharig.com/linux` to the file on GitHub. On that path we count: the day,
the system and the **country** that Cloudflare detects by itself. If the link
carries a channel tag (such as `xharig.com/windows?ref=discord`, to show which
post brought downloads), that is counted per day as well, on its own and not
together with system or country. No IP address, no city, no ID, no cookie.
Downloading directly from GitHub is not counted here.

The same tag applies to the website itself: if you open it with a tag (such as
`versekit.xharig.com/?ref=discord`), the page reports that once to
`nutzung-versekit.xharig.com`, and only the tag is counted per day. Again no IP
address (it only serves the rate limit for a moment and is not stored), no
country, no ID, no cookie. Without a tag on the link the page sends nothing.

## Problem report

A report **only goes out when you click *Report publicly* or *Send privately
only***. The click is your consent. Before it the page shows what becomes public
and what stays private. No report goes out by itself.
After a crash VerseKit says so once at the next start and opens *Report a
problem* if you want. If the window freezes for 10 seconds, VerseKit writes a
report only into the error log on your PC.

**Public** on [GitHub](https://github.com/Xharig/VerseKit/issues) is only what
the page shows under *What becomes public*, and only if you agree: title, area,
kind, your description, version and system, for an error how often it happens,
for a crash the error message with its place, and the number of the report.
Your name appears there only if you switch on *Show my name in public too*.
VerseKit remembers this switch: it stays on until you switch it off. Anyone can
read this text, search engines too.

**Private** with the developer stay your name and, while the switch *Send the
technical report, images and scan images along privately* is on (it is by
default), the technical report, the images and the scan images. With it off, only
your text, what you chose in the fields, the version and the system go out.
Everything private lies in a private repository on GitHub. You can also send privately
only, then nothing public is created. Older versions of VerseKit (5.14.0 and
older) send their report as before only to the project's private report channel
on Discord, never to GitHub.

Everything goes through `bericht.xharig.com`, a receiver at Cloudflare. It
checks the input, replaces credentials a second time and passes it on to
GitHub. For every report number it remembers which steps are done, and a
checksum of the key of the report, and the names of the files, which it gives
them itself and without your name. It stores no report text, no name and no IP
address. The IP address only serves to turn away too many requests, in a short
time, per hour and per day (at most 10 new reports and 20 replies per sender).
For these limits it makes a checksum from the address (for IPv6 from its network
part) and a random value that is new every day. Looking for replies is counted
under the same checksum too. For IPv6 it makes a second one from the larger
network of your connection, which has a higher limit (30 new reports and 40
replies per day). It stores the random value, the checksums and their counts
until the end of the day (UTC) at most and then deletes them. The address itself is never stored or logged. State and answers it fetches from GitHub for you stay in working memory for
at most one minute.

Before sending, VerseKit replaces in everything you write or send along (title,
description, system, error message and place, replies and technical report):
your user name, your home and documents folder in every path, the computer name,
IP and network card addresses, mail addresses, handles and player numbers from the logs, the name
from the name field, and anything that looks like a credential. Only the name
field itself stays as you write it. A key, a mail address or an IP address in
it is replaced all the same. If you make the name public, it is shown as given
by you. A name that looks like “Xharig” is never shown in public. Paths outside your home folder (such as a
game folder on `D:\`) stay as they are. The preview shows the text as it goes
out. The place of a crash names file and line in the program.

While your name is empty, the field is pre-filled with your game account, if
one is chosen on the *Detection* page. You can change or clear it. Cleared, no
name goes out. The zip with the scan images is always called
`scan-bilder.zip`. The folder inside carries the name from the field.

**My reports:** For every report VerseKit puts a random key into its data folder
(`meldungen.json`). Only with it can the state and the answers be fetched and
replies be written. The key is in no backup. Whoever deletes the file no longer
sees the conversations in VerseKit. If reports exist, VerseKit asks for new
answers to the open reports, and in turns to the finished ones, at most every
six hours. Your own text stands in the file as it went out. If you answer with
a picture only, the sentence “Picture sent privately.” stands in the conversation on GitHub. Shown are the answers of the developer and your
own. For a private-only report these are only the answers he explicitly addresses
to you. His internal notes do not reach you. Replies to a public report are public, images with them stay private.

**For how long:** Public entries and private reports stay at GitHub until they
are deleted. A deleted file also stays in the history of the private repository.
If you want something removed, write to the developer and give the number of
your report.

If sending does not work, you can save the report as a ZIP. Nothing is sent
then. The ZIP holds private details. With the switch for sending privately off,
the technical report and the images are not in it.

Images you attach yourself (up to four) and the scan images only go along
privately and only with the switch on. Images you attach yourself to a reply
under *My reports* go along privately even with the switch off. The metadata of
your images is removed
first. Of the scan images the newest go first, as many as fit. Scan images are,
for signatures, the taught crops around
the number (up to 200) and your own digit files, for the refinery scanner the
terminal's table from a reading that was not reliable (the last three). Only if
the table was not found at all is it the game picture, scaled down. It can show
your handle and your aUEC balance. The game picture for the signature window
and the uncertain signature crops (`signatur-gemerkt`) never go along.

## Connect org

Only when you enter the address of an org under Settings › Connect org and
confirm the code on the org's panel does VerseKit talk to its server (the open
org standard, over https only). The access data stay only in your user folder,
never in the data folder, the backup or the problem report. You choose which
rights VerseKit gets on the panel. Whether an org page shows is decided by one
more switch per org and area (off from the start).

- **What comes back:** the org's stock, blueprints and orders, with the names
  of the members who shared them. VerseKit fetches them when you open the page
  and the data are older than ten minutes, and on the "Update" button, never on
  a clock. They stay in memory only: never in a file, never in the backup,
  never in the problem report. They never change your own stock or your own
  blueprint catalogue. In streamer mode the names of the members and the address of
  the org do not show.
- **What goes out:** only when you click. "Share stock" sends the list the
  confirmation card shows first: name, quantity, unit, quality and place of each
  row, never purchase prices, never stolen goods, never rows whose English name
  VerseKit does not know for sure. "Share my blueprints" sends the names of
  your blueprints without the starting blueprints. "Book a delivery" sends the
  quantities you enter. The org replaces with a sharing what it had of you.
  "Stop sharing" deletes it there. VerseKit only keeps the time and the number
  of the last sharing (`teilen.json` in the folder of the org connections), no
  names and no quantities.
- **`VERSEKIT_NO_NET=1`** also blocks every request to an org. Only addresses on
  your own computer (`localhost`, `127.0.0.1`), such as a test server, stay
  reachable.

## KRT Profit Basetool

Only if you explicitly connect VerseKit **and** turn syncing on. Both are off
by default.

**What goes there**, depending on the areas you turn on: your blueprints
(name, the Basetool's key, time, and how VerseKit knows them), your stock lots
from My Inventory (materials, goods for sale and items, each with material, place, quality, amount,
"stolen". When you put a lot into unit storage or take it back, also the
chosen unit and the amount) and your ships (type, insurance, own name, "ready" and the unit a
ship belongs to). Plus the name you give this
installation, never your computer's name, and, for the account check only,
your RSI handle. Never purchase data (price, purchase date, package). Other
members' data only when you book in the **unit storage** as a logistician:
then the booking itself, that is which entry, amount, location, note, reservation,
sale proceeds and the owner as a pseudonym the Basetool issues for VerseKit
alone. Before booking in, VerseKit looks the goods up at the Basetool: for
that the name or the UEX number of the goods goes there, even if nothing is
booked afterwards.
With the **Sync refinery orders** area, the refinery jobs you recorded in VerseKit
go there: the refinery, the end time, per good the raw material, the yield in
cSCU and the quality, plus the chosen unit and a random key VerseKit gives the
order. The game does not show the input amount, so it goes as "unknown". When
the end time changes, the new one goes there. When you book the yield into My
Inventory, only the note "picked up", without amounts (the stock itself goes
through the stock sync). To match them, VerseKit looks the names of the raw
materials up at the Basetool.

**What comes back:** your own blueprints, stock lots and ships from the
Basetool, per stock lot how much of it is personal and how much sits in which
unit's storage, and for hangar and storage the list of units you are a member
of (kept in memory only, for the choice on the ship card and when sharing). With the *unit storage* area
the shared storage of your units (as a logistician including owners and
notes), and with the demand, as a logistician, your unit's orders with
requester and comment. Both in memory only, for at most 7 days, never in a
file or backup. With the refinery orders, your open refinery orders, including
the ones you created in the Basetool, with everything the Basetool sends for
them (place, method, times, status, goods and, if entered there, costs and
proceeds). VerseKit takes over orders created in the Basetool so the overlay
reports them. With the loadouts, all your loadouts from the Basetool, including
the ones you created there: name, ship, per slot part, acquisition, blueprint
and quality, the paint, identifiers and version numbers. The list is kept in
memory only. What you take over from it then stands in your hangar.

**Loaners and job orders:** With the switch *Read job orders* (on by default,
needs an extra permission in the Basetool) VerseKit reads your job orders from
the Basetool on the page *Job orders (Basetool)*. They stay in memory only,
never in a file, a backup, a log or the diagnosis. The loaners the Basetool
gives you come with the hangar sync and are kept in the state file. The switch
*Show loaners* (on by default) shows them in My hangar. Both are only read,
nothing is written.

**Loadouts:** Only with the separate switch *Sync loadouts* (off by default)
and the additional permissions in the Basetool. Once both are there, VerseKit
reads all your loadouts from the Basetool with every sync, already for the
preview. Nothing is sent and nothing is written into your hangar before your
yes. The loadouts of the ships linked with the Basetool are synced both ways.

What goes there: their name, per slot the part, whether it was bought or
crafted, for crafted parts the blueprint and the quality per recipe slot, the
paint, and a key VerseKit gives the loadout. Also the identifiers the Basetool
itself gave the loadout and the ship, and its version numbers of the loadout,
also with a removal, which only happens after your yes. A send that overwrites
something removed in the Basetool says so. Every send also carries a random
number by which the Basetool recognizes a repeat. Which loadout is
installed in the game is never sent and never taken over. Batteries, avionics,
gravity generators and containers stay on your computer.

The list from the Basetool is not stored. The state file holds: your yes or the
open preview, open questions and your answers, the names of the loadouts and
their ships, the slots that stay on your computer only, notes on why a loadout
is not sent, per loadout the identifiers and checksums of its slots from the
last sync and of what is on its way right now, which ones you keep on one side
only, and the identifiers of removed loadouts. For each slot that has a quality in
the Basetool VerseKit keeps a checksum, the number of the game build and the names
of the ingredients there, the values only while the preview or a question about
them is open. For a refused change it holds its
checksum, the random number of the send, the result, the reason and the time,
for a held one only checksums and an expiry time, for a send without an answer
its number.
`basetool_katalog.json` holds the Basetool's lists of the parts and slots it
knows, and the number of their game build (nothing about you).

In your hangar (`hangar.json`), and with it in the backup ZIP, each synced loadout has
VerseKit's own key (`abgleichId`, called `externalId` in the Basetool). For a
loadout you created in the Basetool it is made as a checksum of its identifier
there. The identifier of the Basetool itself stands in the state file only.
Before writing into the hangar VerseKit keeps a copy of it (`hangar.bak.json`),
which the next one replaces.

When you **disconnect**, VerseKit deletes the state file and its previous version.
If VerseKit has not reached the Basetool since the program started and does not
reach it then either, both stay. What stays on your computer: all loadouts in the
hangar, also those taken over from the Basetool, with their key, the last copy of
the hangar, your own backups and the catalog list `basetool_katalog.json`. How
long the loadouts stay in the Basetool is up to its privacy statement.

**Trade routes:** Only with a connected Basetool and the switch *Trade routes*
(on by default). Signing in never asks for the permissions. You grant them with
the button *Grant permission* only, once the Basetool offers them. Then the tab *Trade runs* under *Trade* also shows the trade routes of the Basetool.
When you open it, VerseKit reads the lists to choose from (systems, terminals, goods,
ship types, drives) and the times per stop you set there. Only what you start
yourself goes there: a search with what you entered (ship types, drive, start,
destination, start money, free space and filters), the code of a shared route,
name and note of a route you save or rename, replacing and deleting one,
during a flight every step, every tick with amount and price and every mark
"sold out", and a stop report (terminal, good, value) you send. VerseKit never
calculates or reports by itself. What comes back are the routes with their
prices and times, your saved routes, your current flight with cargo and money,
your ended flights, your own reports and the averages of all members, without
names. **All of it stays in memory only**, never in a file, a backup or a
problem report. The error log holds at most the error code, never a route name
or a share code. Your settings hold only the switch, which of these permissions
the Basetool refused for VerseKit, and ids: those of a saving that got no
answer yet and of a start that led to no flight yet, so that nothing happens
twice after a restart. In place of the route name there is only a checksum. The
ids go when you disconnect.

**Cartel Bank:** Only with its own switch *Show the Cartel Bank*. VerseKit reads the
accounts you may view in the Basetool (name, number, kind, unit, balance,
target balance, change and curve of the last 30 days, whether and up to which
limit you may raise requests there) and your own requests with status,
reviewer and reason for a rejection. When you open an account, its last 100
bookings (with the counter account and, if recorded and not hidden, the name
of the other party) and its balance of the last 90 days come with it. Only
with the second switch *Queue as bank staff*, and only if you are bank staff in the
Basetool, the queue comes too: open requests and requests to approve from
other members with amount, accounts, justification, note and the requester's
name, unless they hide it. Only what you send yourself on the Cartel Bank page
goes there: a new request (kind, account, target account, amount, note,
justification), a correction of your pending request (amount, note,
justification, target account) or withdrawing it. Confirming, rejecting and
approving never go through VerseKit, only in the Basetool. **Everything from
the Cartel Bank stays in memory only**, for at most 7 days, never in a file, a
backup or a problem report. The error log holds at most the error code,
without account or request. The overlay gets the balances and the number of
pending requests straight from the main window, without a file. Only the two
switches are stored, in your settings.

**What is stored:** the synced state in your data folder
(`basetool-<id>.json`, next to it the previous version
`basetool-<id>.bak.json`), the credentials only in your system's key store
(see [Security](SECURITY.en.md)). Data from the Basetool stays on your
computer and is not passed on to anyone.

This state file holds **your RSI handle** (from the account check) and the
**list of your synced blueprints**, stock lots and ships, and with the
refinery orders your open refinery orders as the Basetool sends them. In your
refinery jobs (`raffinerie-auftraege.json`) VerseKit keeps per job the key or
the id of the Basetool order. Jobs taken over sit there with material, yield,
place and end time like your own. The state file sits in the data
folder and therefore goes into the **backup zip** (*Settings → Backup &
reset*). If your data folder is in a cloud (OneDrive, iCloud …) or on a shared
drive, the file is there too. The credentials themselves are never in the data
folder and never in the backup.

**Disconnect** revokes the connection at the Basetool and deletes the
credentials (refresh token and this installation's key) and the synced state:
`basetool-<id>.json` **and** `basetool-<id>.bak.json`, and empties the Cartel
Bank in memory. Your refinery jobs keep their keys until they drop off the list
like any job. Whatever is already in a backup zip stays there until you delete
it.

**Problem report:** It can contain the names of blueprints VerseKit cannot
match, including ones that came from the Basetool. The credentials are never
in it, your RSI handle only at the top as the reporter unless you change or
clear that field (see [Problem report](#problem-report)), and it only goes out when you send it yourself. What the Basetool itself does with your data
is governed by its own privacy policy at
[profit-base.online](https://profit-base.online).

## KRT website

Only if you explicitly connect VerseKit to your account on `das-kartell.org`
under *Settings → Connections → Das Kartell → KRT website*.
Out of the box it is off.
Pre-releases (with `-rc` in the version number) speak to the test system
`das-kartell.support` instead.

**What is sent:** with every request the token you made on the website and pasted
into VerseKit, and the version of VerseKit. With it VerseKit at first only reads
your hangar there. Changes are sent only once you start the
sync: for each ship type the id of the type on the website, how you got it
(pledge, bought in the game or unknown), the count and the version number of
the entry there, plus a random key per transmission. If an entry on the website
has ship names of its own and the number of ships goes down, the remaining ones
of these names are sent back with it.

**What is never sent:** price, purchase date, package, pledge number,
insurance, loadout, your own ship names from VerseKit, telemetry, your RSI
handle and the name of your computer. Ships VerseKit knows only from the
Basetool, vehicles that come with a ship and ships you leave out are not sent
either.

**What comes back:** your name on the website, the list of ship types and your
hangar there. Once the sync is started, VerseKit adds missing ships with name,
maker and how you got them to your hangar (`hangar.json`). If you have also
switched on the hangar sync of the Basetool, these ships can go on to the
Basetool from there.

**Nothing is removed by itself.** If a ship is missing on one side, VerseKit
asks before it is removed on the other.

**When:** at the start, about a minute after a change to your hangar, every 30
minutes and at the push of a button.

**What is kept:** in `kartell-abgleich.json` in the data folder your name on
the website, since when you are connected, the last sync, the synced count per
ship type, the types left out, a transmission whose answer is still
missing and the list of ship types. For the test system the file is called
`kartell-abgleich-test.json`. Before the first
change to your hangar a copy of it is put beside it as
`hangar.vor-kartell-<time>.json`, and before every sync that
removes ships there one as `hangar.vor-entfernen-<time>.json` (the last five
stay). The file with the state goes into the backup
ZIP. The token is kept only in your system's key
store (see [Security](SECURITY.en.md)), never in the data folder, a backup, the
error log or a problem report.

**Disconnecting** makes the token invalid on the website and deletes it and the
synced state on your computer. If the website does not confirm this, VerseKit
tells you. Then disconnect there under *Mein Hangar*.
Only the list of ship types stays. Your ships stay as they
are on both sides. What the website itself does with your data is governed by
its own privacy policy.

## Hangar-Exporter

So that the **Hangar-Exporter** (a browser add-on by Drachennarr) can send your
hangar straight to VerseKit, VerseKit accepts deliveries on a small port **on
your own computer only** (`127.0.0.1`, and the hangar page shows the port next to
the pairing code). This exists only with your own data, not in the preview. It
is on by default. You switch it off under *My hangar → Manage pairing*. The
port then stays open but refuses every delivery. VerseKit itself sends nothing
over the internet for it.

**Who may deliver:** only whoever knows the **pairing code**. You paste it into
the add-on once. It stays the same until you renew it. After that the old one
no longer works. The code is kept in your settings file in the data folder and
never appears in a message, a log or an answer from VerseKit, in the problem
report only as dots. With the settings file it goes into the backup zip. When
a backup is restored, VerseKit does not take it over, the code this
installation already has stays in force.

**What arrives:** the ship list of your hangar, as the add-on reads it on the
RSI site. VerseKit takes it into your hangar (`hangar.json`) in the data folder
like an imported file, and it stays on your computer. If a delivery removes a
ship, VerseKit first writes `hangar.bak.json`. What the add-on itself does is
governed by its own privacy policy in the
[Hangar-Exporter repository](https://github.com/Drachennarr/Hangar-Exporter-Releases).

## Touch Portal

The plugin for Touch Portal (Windows only) talks on your own computer only
(`127.0.0.1`), to Touch Portal and to VerseKit, and sends nothing outside. How
Touch Portal itself is connected to your tablet or phone is up to Touch Portal.

## scmdb.net

Only if you turn on *Connect to scmdb.net*, off by default. VerseKit then
opens a small port **on your own computer only** (`127.0.0.1:23456`).
VerseKit itself sends nothing over the internet: the scmdb page in **your**
browser picks the data up there and enters it into the scmdb account you are
signed in with.

**What the page gets:** the names of newly received blueprints (in English, as
in the catalogue) and, for running missions, the IDs from the game log, the
internal contract name, start, end and how it ended, only from the current
game session and with the game channel (LIVE, PTU …). No handle, no paths, no
storage data.

**Who else can get at it:** the port cannot be reached from other computers. It
only answers requests to `127.0.0.1` or `localhost`, so no website can get at
it through a name redirected to your computer, and browsers only let scmdb.net
read the answer. Other programs on your own computer can fetch the same
details. What scmdb does with it is governed by its own privacy policy at
[scmdb.net](https://scmdb.net).

## Contact

Help and privacy questions via the [Discord server](https://xharig.com/discord)
or the [issues](https://github.com/Xharig/VerseKit/issues),
security problems privately via the
[security advisory form](https://github.com/Xharig/VerseKit/security/advisories/new).
