# Changelog

[Deutsch](CHANGELOG.md) · **English**

All notable changes to this project are documented here.

The project follows SemVer: `MAJOR.MINOR.PATCH`.

## v5.15.0-rc1 - 2027-01-01

> Test version 5.15.0-rc1: You report problems right in VerseKit, see beforehand what
> goes public, and read the answer under “My reports”. There is also a landing aid,
> the color scheme “Blue”, Stream Deck profiles for more sizes and pictures of three
> more devices in the joystick map.

### Added

- **Problem reports through GitHub, with answers in VerseKit:** You choose kind and area, and before sending you see what is public on GitHub and what stays private with the developer. You do not need a GitHub account. Under “My reports” you read answers and write back. Older versions can still send, their reports stay private.
- **Answers in the overlay:** When there is a new answer to one of your reports, the open overlay shows a line above the tabs, plus a note with the title and a number on the “Notes” tab. A click opens “My reports”. The text of the answer is not shown in the overlay. The same happens when one of your reports is resolved. You can switch this off in the overlay settings.
- **Overlay, new notes:** What arrives while the overlay is collapsed or hidden still counts as new when you open it again, even without a tab.
- **Landing aid:** A new tile works out from radar altitude and sink speed how long it takes to the ground. Below 10 seconds it turns yellow, below 5 seconds red. Wide tiles show height and sink speed beside it. Over uneven ground the time is an estimate. Suggestion: HoboKit (Hobo Security).
- **Tiles only when needed:** On the “Customize” tab you choose for each tile of the dashboard when it appears: always, only on a warning or only while sinking. “Only on a warning” is offered only for tiles that know a warning. This applies on the overview and in the overlay. Out of the box everything is set to “Always”. Suggestion: HoboKit (Hobo Security).
- **Hand presets on:** Save a preset to a file and open the file of another player. You see what it holds before adding it. It is always added as a new preset, and nothing about you is in the file. Suggestion: HoboKit (Hobo Security).
- **Behind a contract stands what you need right now:** In the overlay, switch the running contracts between "Blueprints" and "Current objective". With the objective, the words of the game stand right behind the title, further objectives are counted. The overlay settings have the same choice. Out of the box it stays with the blueprints.
- **Sync loadouts with the KRT Profit Basetool:** A separate switch in the hangar area syncs the loadouts of the linked ships both ways. Before the first time you see a preview. VerseKit asks about conflicts and removals and copies the hangar first. Which loadout is installed in the game stays with you. The Basetool needs three additional permissions for this, otherwise everything stays as before.
- **“Blue” color scheme:** “Appearance” offers a seventh color scheme in a strong blue. Like the others it applies to the overlay and every window. Requested by MDCommander.
- **Stream Deck, virtual decks and Stream Deck Mobile in every size:** The virtual Stream Deck now gets a profile of its own, and Stream Deck Mobile gets one for smaller sizes too. They come in 8 × 4, 5 × 3, 3 × 4 and 3 × 2, and the plugin takes the largest that fits. When you change the size, the deck goes to the same page of the profile that fits. For each size the Stream Deck software asks once whether to install the profile. It notices a change of size from version 7.0 on. Your current profile stays as it is.
- **Joystick map, teach in your stick:** The throttle Virpil MongoosT-50CM3, the Logitech X52 and the Logitech X56 now have a picture. Their button numbers are not reliably known, so you teach them in once: a place blinks in the picture, you press it on the device, and VerseKit remembers the number for that device. You can skip places, go one step back, teach in a single place again or discard everything. If a button already belongs to another place, VerseKit asks. Your bindings stay as they are. What no picture shows stands under “Further inputs”. So far this has only been tested with simulated input. If you own one of these devices, tell us whether everything fits.
- **Stream Deck, emotes switched off:** Emotes that Star Citizen has switched off carry the note “switched off in the game” in the selection. At the moment these are for example bow, dance, sleep and taunt. Once the game switches them on again, the note goes away by itself. Your keys stay as they are.
- **Licence texts:** VerseKit now ships the licence texts of all open-source libraries it uses. You find them under “Thanks & Licenses” and as the file “LIZENZEN-Bibliotheken.txt” next to the program, on Linux inside the AppImage under `usr/share/doc/versekit`.
- **Notes, Markdown:** When you type `**bold**`, `*italic*`, `~~strikethrough~~`, `- ` or `1. `, VerseKit formats the text at once, in the notes over the game too. Markdown text you paste, with lists and tables, also appears formatted right away. Ctrl+Z brings the signs back, and “Copy as Markdown” gives you the note as Markdown text. Idea by Horthy [KRT].
- **Counting active installations:** Once a day VerseKit fetches the small file `aktiv.json` from the release of its own version on GitHub, so that it can be counted how many installations there are of each version. This applies to everyone, also if you answered "No" to "Count usage". Only the identifier with the version number goes along, as with any request GitHub sees the IP address, and Xharig only sees a total. With `VERSEKIT_NO_NET=1` it does not happen. Details are in the privacy statement.

### Changed

- **Report a problem:** "GitHub form …" and "Copy details" are gone. "Save as ZIP" appears when sending did not work or cannot work right now, and it leaves your text in place.
- **Stream Deck with 32 keys, choose instead of paging:** On the XL, on Stream Deck Mobile and on the virtual deck in 8 × 4, a press on Flight, Work, On foot or VerseKit now opens a selection with one large key for each page. Every page opens with its key, and there are no follow-up pages any more. Another press on the same area opens its first page and then turns on, and holding the key takes you back to the selection. Dots and a small name on the key show which page is open. No writing and no dot touches the corners of a key any more, and long names stand in two lines. On the English profiles the plus and minus keys read English now too. The Stream Deck software asks once whether to install the new profile.
- **Stream Deck MK.2, Mini and small sizes, choose instead of paging:** The MK.2, the Mini and the sizes 5 × 3, 3 × 4 and 3 × 2 of Stream Deck Mobile and the virtual decks now open a selection with one large key for each page too. A page that does not fit the keys is split, and the key of the area turns through it. At 5 × 3 and 3 × 4 “Accept” and “Decline” are on every page, at 3 × 2 on a start page, which you reach by holding the area on the selection. No action of the previous profile is missing. The Stream Deck software asks once whether to install the new profile. Neo, + and + XL stay as before.
- **Ships without cargo data:** Where the game data names no cargo, it now says “unknown” instead of “0 SCU”.
- **Hangar, name in the RSI store:** VerseKit now knows the RSI store name of more ships, for example “Carrack w/C8X”, “Dragonfly Black” or “600i Explorer”, and matches purchases under that name to the ship.

### Fixed

- **Overlay tooltips:** A tooltip no longer sticks out of a narrow overlay at the right.
- **Back to top:** The “Back to top” button also works when the list moves at that very moment, for example because the catalog strip appears, and the list no longer jumps on its own afterwards.
- **Blueprints of contracts:** Contracts without a blueprint reward, many “Verified Bounty” for example, showed the blueprint count of another contract with the same title. Now there is no count for them, in the overlay and on the overview. Sub contracts count their own blueprints. For this VerseKit reads the catalog from the game data once again.
- **Cooling warning lamp:** The COOL lamp always showed “off”, even with the coolers running. With the coolers switched on it now shows “normal”, and warnings stay as before. Reported by Lord Cyberus [KRT].
- **First start:** On a fresh computer “Report a problem (1)” appeared because the folder for the Stream Deck game keys did not exist yet. VerseKit now creates it.
- **Older version:** After going back to an older version, contract titles keep their XP, provided that older version is 5.15.0-rc1 or newer. VerseKit reads the data for this from the game data again, also the levels of the refining methods.
- **Quality per recipe slot:** The quality of a part you built is now stored at its slot in the recipe. Should a blueprint have two slots of one name, each would get its own slider. There is no such blueprint in the game at the moment.
- **Battery slot of a ship:** The equipment now shows it as “built in” instead of “size unknown” with a list of all batteries (on the Gladius, for example). Batteries in radars can still be chosen.
- **Makers of blueprints:** The Novikov and Pembroke helmets now name their maker, Caldera. The blueprint catalogue, “Crafting”, the table of values and the shops name the same maker for every item: the one from the description in the game. The Glacis shield, for example, is now by Basilisk everywhere.
- **Crafting, mining gadgets:** The craftable mining gadgets such as OptiMax or BoreMax are listed under “Utility · Gadgets” instead of “Miscellaneous”.
- **Basetool sync:** An answer to a question now counts only for what the card showed: if the storage amounts have changed in the meantime, or the ship or blueprint is here again, VerseKit asks anew.
- **Stream Deck, pager key:** The arrow on the key that turns pages is now as large as the other symbols.
- **Stream Deck, dots of the page keys:** With many sub pages the row of dots stays fully on the key.
- **Biometrics:** In the color schemes with an orange, red or yellow accent the skeleton looked brownish or dull. It is light grey there now. Reported by Lord Cyberus [KRT].
- **Dismantling time:** Dismantling shows the correct duration again instead of 0 seconds.

## v5.14.0 - 2026-12-29

> Update 5.14.0 shows the same thing the same way everywhere: blueprints, rewards,
> finances, stock and statistics match on the page, the overlay and the Stream Deck.
> It also brings a new contract finder, coloured warning tiles with their own symbols,
> a skeleton in the biometrics card and the way back to your own Stream Deck profile.

### Added

- **Long pages:** Search, filters and column heads stay at the top while only the list scrolls below them. After about one window height a button "Back to top" appears at the bottom right.
- **Stream Deck, automatic switch and “Back” key:** When Star Citizen starts, your Stream Deck switches to the VerseKit profile by itself. The new “Back” key takes you back to your own profile. It replaces the long press on “VerseKit”, so install the new profile for it. You can switch the change off on the “Stream Deck” page.
- **Stream Deck, “Open VerseKit profile” key:** Put the new key on your own profile, also as a step of a multi action. It opens the VerseKit profile, and “Back” takes you to your own again. It works without VerseKit running too.
- **Stream Deck, more keys on small devices:** Mini, Neo, MK.2 and XL now also have the keys they were missing, for example scan angle, salvage modifiers, stance and role. They come with the new profile too.
- **Joystick map, VKB Gladiator left:** The VKB Gladiator NXT EVO for the left hand now has a picture of its own too. VerseKit knows it by its name.
- **Mining:** The QV Breaker Stations in Nyx are listed as a place of their own with Savrilium and Torite.
- **Fleet analysis:** A new “Crafting / Fabrication” area and new ships such as the M60, Marauder and Hyūn. The data comes from Maluh.
- **Trade routes from the Basetool, for members with a Basetool connection:** On the “Trade runs” tab of “Trade” you can search, save and fly the trade routes of the KRT Profit Basetool step by step, beside the calculation of VerseKit. This works once the Basetool releases them and you grant the permission for it under Basetool in the settings. Without a connection the page stays as it is.
- **Setup asks for the data folder first:** On a new computer, VerseKit asks where your data should be kept and saves nothing before that. If the folder cannot be written to, it tells you why. Thanks to tpihl.
- **Contract finder, new contracts:** Contracts of the newest patch carry the mark “New”, and a drop-down shows only the new ones of a game version.
- **Menu:** Under General you can switch off that jumping to a page folds its menu group.
- **Second required reputation:** If a contract also asks for a rank with a guild, or for a second rank, it is shown now: in the contract finder, under “Where from?” and in the in-game texts.
- **Starter contracts:** The contract finder marks contracts that unlock further ones with “Start”, says how many, and can show them alone.
- **Reputation thresholds on every rank:** In the reputation menu, the ranks that had no number so far now also show how much reputation they start at. Where a contractor and its guild share a rank name, both values are shown, for example “[1,650+, guild 2,600+]”.
- **Stream Deck, pulse curve:** The curve now shows your real pulse. The faster your heart beats, the closer and higher the spikes.

### Changed

- **Warning tiles:** The warning tiles for your ship now show green, yellow or red, with their own symbols and shorter, larger titles, on the Stream Deck too. Instead of “Minor on” and “Major on” they say “Warning” or “Critical”. No title disappears any more, the quantum drive included. The “Warning lamps” tile shows the symbol in every field. (Thanks to Lord Cyberus)
- **Biometrics, new figure:** Instead of flat areas the card shows a skeleton in your colour. Hurt body parts light up in the colour of the medical bed; at low health the outline warns.
- **Old Stream Deck profiles:** Instead of two notes, one now says for each device which VerseKit profile to keep and which can go.
- **New “Changed game values” page:** one page without tabs and without a “Compare” button. At the top you choose “What is new in … compared with …”, below it are the search, the sections and cards with “old → new”; blue means better, yellow worse. A change many parts share stands in one box, and what existed before is no longer called “new” but “Now with” those values.
- **Contract finder:** It is now one list with rank, reputation, payout, cooldown and your blueprints. Open a contract and you see first where to accept it and which rank and reputation you need, then what to do. Empty [CONTRACTOR] entries are gone. “Missions & log” is now called “Contract log” and sits right below. When a giver has several rank ladders, such as Covalex, the rank filter shows them apart.
- **Less memory:** VerseKit needs noticeably less memory. Switching between LIVE and PTU needs far less too and no longer reads the game data anew every time.
- **Stream Deck, more at a glance:** The CrimeStat key and the pilot dial show the level (“CS 1” to “CS 5”) instead of only “WANTED”. The ship field shows the maker and the weapons, the contract field shows the reward. The ring of the quantum key runs empty with the time left on the way.
- **Basetool:** VerseKit is ready for the Basetool's new catalogue permissions. Please connect once again when VerseKit asks you to.
- **Error report:** It says why no telemetry passphrase was found, without showing it.
- **Stream Deck:** The switch “Compact dials” is gone because the new dials no longer use it. Simple dials always show name and value.

### Fixed

- **Hangar and Basetool:** The sync no longer adds ships twice, and existing doubles are merged unless their outfit differs. VerseKit makes a copy of the hangar first. Linking also keeps the ship's name in the Basetool.
- **Stream Deck:** The page now lists every device with a ready-made profile, even when it is not connected.
- **Crafting:** For coolers, power plants and quantum drives the table of values now also shows cooling, power, speed and fuel use by quality.
- **Trade, goods in pieces:** Goods you carry one by one in your hand in the game, such as the cryptokeys, are now counted in pieces instead of SCU. When only a city takes a good, the route says so.
- **Selling goods carried by hand:** When you sell goods you carry in your hand, the statement shows the amount of money without the wrong “1 SCU”, and VerseKit no longer offers to take 1 SCU out of your stock.
- **Crash on wake-up:** VerseKit no longer crashes when the display wakes up from power saving.
- **Blueprints, sights are not magazines:** Sights, barrel and underbarrel attachments are no longer called “Magazine”. The overlay, the blueprint search, the filters, the progress and the crafting search now tell them apart.
- **Shops:** The Axiom L-22 Repeater is no longer listed where only the ATVS Repeater is sold.
- **Ship values, cargo:** The Anvil Auxilia shows its cargo of 2 SCU.
- **Data folder:** An existing data folder is backed up before VerseKit takes it into use.
- **Telemetry:** After the telemetry address changes, the old connection ends.
- **Stream Deck, turning on game actions:** A line in your `user.cfg` that the game does not read no longer stops it. Thanks to Autobrake.
- **Stream Deck, setup questions:** They no longer come twice, and you see beforehand which device they are for. The profiles carry the name of the device.
- **Stream Deck, German dial names:** Four dials still had English names in the German Stream Deck app.
- **Linux:** While the launcher patches, VerseKit no longer reads the game archive, also when the game lies outside `drive_c`. If the drive with your data is missing, VerseKit no longer writes to the system disk. The menu filter finds “Start on login”, and removing your data also clears the entries in the keyring. A security hole in a third-party component (zbus) is closed.
- **Blueprints, one number everywhere:** The overlay, the blueprint catalogue, crafting and the Stream Deck now show the same number of blueprints. Blueprints you own are no longer hidden, even when there is no known way to get them. Ambiguous names and entries without a recipe or catalogue entry follow as “… of them”. The old name “Parallax” becomes “Parallax Energy Assault Rifle”. In the catalogue, blueprints without a catalogue entry have rows of their own, so “all”, “mine” and “missing” add up; while a second account plays, its name stands at its number. Reported by Morkhan.
- **Finances, “today” is the same everywhere:** Home page, finances, overlay and Stream Deck name the same result. On the Stream Deck it is now called “Result” instead of “Revenue”.
- **Reward and reputation:** Contract finder, blueprints, finances and Stream Deck name the same reward, with “approx.” on approximate values everywhere. The reputation is the giver's share everywhere.
- **Stock and quantities:** Full terminals no longer count anywhere towards the value of your stock. Amounts in SCU and pieces, “Still to get” and the unit's demand read the same everywhere, and so does the number at a ship in the hangar.
- **Statistics:** Tiles and pages show the same figures. “Last 7 days” means the same seven days everywhere, completed contracts and quantum jumps count your own only, and the contract log shows your local time.
- **Stream Deck and Touch Portal:** The refinery key and the running contracts count like the page and the overlay. The start page and the contract log show as open exactly the contracts the overlay shows.
- **Mining:** The page, the overlay and the stock say the same about a scanner number and an ore everywhere. The best refinery and the prices of parts match in every view.
- **Refining methods, speed:** VerseKit now shows all nine speed levels of the game. Gaskin and XCR are no longer called “never worth it”, and XCR is recommended as the fastest method.
- **Executive hangar and refinery:** The page, the overlay, the Stream Deck and Touch Portal show the same phase and the same time left, also during the reset.
- **Overlay, running contracts:** Several running contracts of the same title are all counted at once.
- **Update check:** If GitHub does not answer in time once, VerseKit no longer reports that as an error. Thanks to Rhinopias.
- **Main window:** On a busy computer it no longer freezes while it checks whether the game is running.
- **Contract objectives:** Placeholders of the game such as “%ls” no longer show in the text.
- **Stream Deck:** “Show keys” also works on the new keys, and warnings such as “not bound” now show there too.

## v5.13.2 - 2026-12-23

> 5.13.2 fixes an error at the first start when Windows locks the folder
> "Documents".

### Fixed

- **First start with "Documents" locked:** If Windows folder protection locks the folder "Documents", new users now reach the setup and can pick another data folder. VerseKit also explains how to allow it in Windows. Reported by tpihl.

## v5.13.1 - 2026-12-22

> 5.13.1 brings the contract finder back into the menu and says correctly who made the
> Hangar Exporter.

### Fixed

- **Contract finder back in the menu:** The page "Contract finder" stands in the group "Contracts & NPCs" again (as its first page) and can be pinned. The expected enemies under a contract, announced with 5.13.0, could not be reached before.
- **Hangar Exporter, wrong author in the text:** The page "Hangar" said the Hangar Exporter is from VerseKit. It is the browser add-on by Drachennarr; the texts now say so.
- **Stream Deck, numbers on English decks:** English Stream Decks now write numbers the English way (21.5°, 1,013 hPa, 1.2 M) instead of with German separators.
- **Stream Deck + XL, dials "Contract" and "All":** Goal marks, time and values no longer overlap.

## v5.13.0 - 2026-12-22

> 5.13.0 brings the new Stream Deck: newly arranged pages and dials, keys that go
> straight through the game and also work without VerseKit, and seven colours. It also
> brings the joystick map, a readable list of the changed game values, a backup before a
> game file is written, and fixes for the factory bindings, the blueprints and the
> telemetry tile "Location".

### New

- **Stream Deck, rethought:** The Stream Deck + XL is laid out anew: four areas on the left (Flight, Work, On Foot, VerseKit), six dials below, values and warning lamps at a glance and seven colours. On the website you can click through it in your browser first. Thanks to Parsul [KRT], ByOdinsBart, LeerosTavanic [KRT] and moRytox [KRT] for reports and ideas.
- **Stream Deck, set up the new profile:** While a deck still has an older VerseKit profile, VerseKit says so on every page, and “Set up now” opens the matching profile file. “Install profile” opens the profile file itself too. Delete the old profile in the Stream Deck app.
- **Stream Deck, new layout for all devices (profile edition 8):** pages by task (Flight, Combat, Mining, Salvage, Scanning, Ship, Turret, Vehicle, Body), value keys with a number, bar, ring or scale, warning lamps, switches that follow the state in the game, and dials for Pilot, Place, Contract, Instruments, Ship, Performance, VerseKit and vitals. A missing value shows a dash, never a zero. The profile is offered to you once more and your old one is kept; everything it could do is in the new one (on smaller devices on the pages "More actions"). On request the deck also switches page with the working mode (setting under Keys & Stream Deck). The Performance dial pages through its tabs on a short press and runs the action of the tab on a long one. Amber is a new main colour.
- **Stream Deck, switches show the state correctly:** G-Safe switched off, a speed limiter that is not set and decoupled flight read “off” or “on” and no longer “not fitted” (dashboard and overlay too). On the pages Flight and Ship, weapons stand before shields, as in the game.
- **Stream Deck, keys go straight through the game:** whatever Star Citizen 5.0 takes as an action, VerseKit triggers without pressing a key, even when the game window is not in front. This makes “Staggered fire” work too. Only the push-to-talk keys stay key presses, so the microphone opens when you press and not when you let go. The helmet key uses the action the game takes from outside, and the dials for the speed limit change it through the game. What the game answered to a press is written by name into `tasten.log`.
- **Stream Deck, decoupled and speed limiter:** the pages Ship, Turret and Vehicle now have the switch “Decoupled”, the page Ship also “Speed limiter” (in place of the power plant and cooler values, which you can still assign yourself). A Cruise key that an earlier build turned into a limiter key is Cruise again. “All systems” shows the state of all systems, not just the power plants.
- **Stream Deck, version in the profile name:** Every shipped profile carries the version in its name.
- **Contract finder, expected enemies:** Under a contract there is a line such as "Enemies: Criminals, 3 waves: 4 very easy, 3 easy, 1 medium". It comes from the game data: the ship by name where the data name one, else its strength, else the kind of ship (for example "heavy fighters" or the series), else "enemies (type unknown)". Ships you escort, defend or salvage never count as enemies; where a place offers several ships it reads "or". The numbers are those of the game data and may differ in the game (note on hover, with each wave on its own). Only in VerseKit, nothing of it in the contract text in the game. Idea from ByOdinsBart.
- **Stream Deck, note about the new profile “… copy”:** After “Set up” the page says that Elgato puts a new profile beside the old one and keeps the old one active, and how to switch in the Stream Deck program. The note stays until you press “Understood”; VerseKit switches and deletes nothing itself.
- **Stream Deck, new key and dial “Figures” (idea by LeerosTavanic [KRT]):** Shows a figure from VerseKit: the revenue (income less spending, or the income alone) of this session, of today or of the last 7 days, plus the blueprints (“held/total”) and those that are new in this session. Amounts that are only estimates carry a “~” in front; large amounts are shortened (`1.2M`), a loss keeps its minus, and in streamer mode dots stand in place of the amounts. A press opens the finances or the blueprint catalog. On a dial (Stream Deck +, + XL) turning or tapping goes through your own list; in the properties you choose the figures and their order, and the place you stopped at is kept after a restart. VerseKit works the figures out in the background about once a minute and sends them only when they change. The ready-made profiles stay as they are; the action stands in the list of the Stream Deck program.
- **Controls › Bindings, tap or press per binding:** Since game version 5.0 some actions (for example doors and the modes) only react to a short tap; the page shows per binding how the game takes it and sets it to “press” on a click (only this setting, with a copy first and while the game is closed). Own settings on a binding, such as “press”, are kept by every way VerseKit writes.
- **Controls, new tab “Joystick map”:** Your stick as a picture, to begin with the grip Virpil Constellation Alpha / Alpha Prime (left and right). Each button, hat, trigger and axis has a box with a line to its place on the grip; it shows what lies on it, in the colour of its part of the game. “Both” shows two sticks side by side (one below the other where the window is narrow), a single stick stands alone and large; the choice is kept. When you press a button, push the hat or move an axis clearly, it lights up for a moment (VerseKit only listens along while the map is open, and does not reach into the stick for it; two identical sticks both light up). The search field finds an action or a button, “Only doubly bound” shows buttons that hold more than one action. If bindings are missing after a patch, they stand orange in the box, with a button to the card “Take over missing bindings”; lines of your file that the game does not know stand orange too. Inputs without a place on the grip stand in the box “Further inputs”. “Save as picture” makes one large picture without names and paths. A stick without a picture (another maker, “Another grip”) gets a list of everything that lies on it; pedals and throttles are devices of their own. The Virpil ACE Flight Pedals (they report as “VPC Rudder Pedals”) have a picture of their own with three boxes: left pedal, right pedal and rudder (both pedals against each other); other pedals stay a list, and “Pedals without picture” sets that for the Virpil pedals too. With pedals you get the choice “All” at the top (the two grips side by side, the pedals below them in the middle, everything one below the other in a narrow window), next to it “Both sticks” and each device alone; the choice is kept. Search, filters and “Save as picture” cover everything that is on view. The map stands at once while the game runs, never with a guess of “free”. Like every page, it can be pinned.

- **Joystick map, Thrustmaster SOL-R 2:** The map now also knows the two grips of the SOL-R 2 (left and right). Each stick shows the grip above and its base below, with boxes for all buttons 1 to 44 and the axes X, Y, RZ and the slider. VerseKit tells the sticks by their name (“Sol-R [L] Flightstick”, “Sol-R [R] Flightstick”) and does not ask. The hat of each stick, which the game sends as a point of view (`hat1_*`) from the factory on, stands in the same box as the buttons it gives otherwise (right stick 41 to 44, left stick 31 to 34); both ways of writing point to the same place. Buttons above 32 light up when pressed as well. The pictures are illustrations made for the project. The buttons 24 to 29 (trigger, short lever, thumb stick) carry only their number, without an interpretation, until their meaning is certain. Thanks to LeerosTavanic [KRT] and Explosivo-GT for the button layout and the pictures of the stick.
- **Joystick map, further devices:** The map now also shows the Thrustmaster T.16000M (for the left and the right hand, which you choose with the switch under the base), the TWCS, the stick and the throttles of the Warthog and the VKB Gladiator NXT EVO for the right hand. VerseKit tells the TWCS, the Warthog and the Gladiator by their names and does not ask; the T.16000M does not report its hand, so you choose it yourself. On the Warthog throttle the point of view (buttons 2 to 6) stands in one box; the mouse nub, button 15 and the detents 29 and 30 stand under “More inputs”. The numbers come from the manuals and no owner has confirmed them yet; on the Gladiator they are the factory setting. Where keys sit close together (the blocks of the T.16000M, the keys on the base of the SOL-R 2, F1 to F3 on the Gladiator), the number of each key stands on the key itself and lights up there when you press it. The pictures are illustrations made for the project. Thanks to SirFrog [KRT] for the layout of the Gladiator.
- **Stream Deck also without VerseKit:** game actions, the values from the telemetry and push to talk work straight from the plugin while VerseKit is closed. Only the keys of VerseKit itself need VerseKit.
- **Game telemetry from another PC:** if Star Citizen runs on another computer of your network, enter its name or address (next to the passphrase, or in the properties of a Stream Deck key). In the game there, “Local Services Access” has to be “External”. For your own network only, the connection is not encrypted.
- **All 193 game actions to choose from:** the key “Game action” offers every action of the game, also those without a key of their own, such as “Lights off” or “VTOL on”.

### Improved

- **Hangar, loadout: values by quality:** Below a part you built yourself, the loadout now shows the values at the qualities set against the bought part, in the same table as the Crafting page. A slider takes effect at once. Where the item the blueprint makes is not known, it says “Unknown”. When the quality falls between two ranges or below the first, the next range now counts; a factor of 0 is a value; if the kinds of change are mixed for one property, there are no values for it. If a blueprint has two slots of the same name, it says “Not unique”.
- **Game texts, new default “English · from the game”:** Whoever never chose a translation gets the original texts with VerseKit's notes (blueprint list, reputation reward in the title, details at the name, blueprint block, stock values); the reputation threshold in the title and the reputation tiers at ranks stay off. The setup assistant has it preselected. Nothing changes for whoever chose something, also “Leave it alone”, or whose game is set to another language by hand.
- **Update & About, the help text of the stable version is right again:** It said “Saturdays, at most weekly”, a rule that does not exist. It now reads: “Tells you about tested versions only. The right choice for most.”
- **Signature scanner: nothing rather than a wrong number:** With digits that are hard to read, the scanner no longer shows a number that is not in the list of possible values and fits only barely. Before, a value in the pixel font could be misread.
- **Wikelo: “My needs” is now called “Wishlist”:** The tab and the buttons (“Add to wishlist”, “Remove from wishlist”) carry the new name, and so do the help texts and the overview card. Reported by Blackd0g84.
- **Info › Changed game values readable:** The list names items by their name from the game texts (for example "Morozov-SH First Legion" instead of `item_Name_rrs_specialist_heavy_core_01_05_01`); the text key only shows under the pointer. Entries without a name in the game are not in the list but in one line with their number; where the game texts are missing the page says so. The areas are called "Items", "Blueprints", "Contracts", "Wikelo", "Crafting" and so on instead of the internal tables, alike ones are joined, purely internal tables are left out, unknown ones stand under "Other". Values without a plain name are counted instead of shown with their path. The same entry from several tables stands once, and the search finds the plain names.
- **The backup before a game file is written no longer freezes the window:** It used to pack the whole data folder before the file was written, holding the lock of the game files meanwhile (several seconds with a lot of data). Now VerseKit only holds the state of the small files, which takes milliseconds, writes at once and packs the backup in the background, without the lock. The backup still holds the state before the writing; the copy beside the file is still made first, and nothing is written without a copy. A backup that broke off (`.teil`) never counts as a backup and is cleared away by the next one.
- **Stream Deck, door lock, boost and switch states:** The door lock key now shows “on” while the doors are locked. The boost key follows the output of the boost. On Stream Deck XL and Mobile the keys for thrusters, weapons, shields and speed limiter show their state too. Pressing “G-force” resets the G meter, pressing “Task” cycles the operator mode.

### Fixed

- **Contracts with two variants:** Where two variants of a contract have the same title but different descriptions (for example "All Things Come To An End" by Vaughn), both descriptions now list the blueprints. The overlay also counts the accepted contract with its own blueprint list instead of the sum of all contracts of that title. Write the game texts again once afterwards. Reported by IndelibleSix.
- **The "Backup" tile shows the backup that is really the last one:** Automatic backups did not count before, the tile named only the last one by hand. It now shows the newest, and says whether it was made by hand or automatically.
- **Switching quickly between LIVE and PTU no longer holds as much memory:** After a channel switch the rebuild of the blueprint catalog and the new reading of the game values went on even when the channel had been switched again; with quick switches several readings of the game archive piled up. Now an overtaken reading stops, and the catalog build waits a second. Measured on a copy of real data with eight quick switches: peak 2.0 to 2.8 GB instead of 4.9 GB, and the memory no longer grows from switch to switch. A single switch still needs up to about 2.4 GB for a short time and gives everything back afterwards.
- **Server status, latest incidents:** The page now shows the last five incidents with their update lines, even when they are older than two months (before there was often only one). Text CIG struck out is left away. “Opened in the browser” now stands by the link you clicked, no longer under “Refresh now”.
- **VerseKit really ends when you close the main window and then quit:** Before, an invisible remainder sometimes stayed in the background, held memory and got in the way of the next start. It now closes by itself as soon as no overlay runs any more.
- **Rebind on Windows now sees every button, also above button 32, hats and axes such as pedals:** The action decides: a button action takes only buttons and hats, an axis action only the axis with the most travel; where the kind is unknown, the button wins.
- **Stream Deck, the balance no longer vanishes when the game does not send it for a moment:** In a loading screen, for example, the key keeps showing the last balance, muted as an older value. While the game does not run it shows nothing old.
- **Copy channel, the sharpening no longer stays in the graphics file of a channel from 5.0:** The line does not exist there any more, so VerseKit leaves it out when copying. For older channels the file stays byte for byte the same.
- **Basetool, an item that changes its place over there keeps its purchase price:** This holds only where exactly one row went away and exactly one is new, with the same goods, amount and stolen mark. Otherwise the price stays empty, VerseKit does not guess one.
- **Stream Deck: VerseKit no longer takes a key away from you:** A key you set yourself stays, also with Shift, Ctrl or left Alt. Only Alt Gr, Ctrl+Alt and Alt+F4 cannot be pressed by the deck; your key then stays and the page only says so. A suggestion you confirm per action is offered for factory keys and for keys VerseKit put in itself, nothing else. The bar in the overview now counts only keys that are really missing and that VerseKit may put in. When the radar has no power, the ping and scan keys say "Radar off". The contract dial shows who gave the contract below a short title. Guide and FAQ show the hint about the consent as a picture. While you hold the VerseKit key a bar fills up to "Let go"; if there is no previous profile because you switched by hand, the key says "No profile". The profile opens on "On foot" (in the running game on the page of your seat), and the profile is named after the VerseKit version. If you switched to the VerseKit profile by hand, your own key takes you back.
- **Controls › Bindings, put back once all keys an older version changed for the Stream Deck:** The page shows a calm card once, with “Put all back” and “Leave as it is”. After that it does not ask again.
- **Controls › Bindings, the card “Carry over missing bindings” is no dead end any more:** If the button of a lost key now lies on another action, each row has “Add as well”, “Replace” or “Leave as it is”. A swap of “set” and “toggle” of the same function does not count as missing.
- **Controls › Bindings, “Leave as it is”:** The card has a calm second button that remembers your current bindings; VerseKit then offers only newer ones. The number, the orange and the list come from the same source.
- **Setup, "Confirm" stayed grey at "Find Star Citizen" (reported by Jhavvy, as in 5.12.1):** If you had confirmed a folder and then typed another one, the button stayed grey for good. Now it is free as soon as the folder is valid. The logs of earlier sessions are read in the background; no step waits for it, and confirming another folder reads the new one. A folder pasted with "Copy as path" and a drive letter alone (such as `E:\`) are understood, and a folder already set is checked when the assistant opens like a freshly typed one.
- **VerseKit closes at once, also during an update:** Before, the window could hang for 10 to 20 seconds when closing, because the table of contract titles was freed piece by piece. That now happens in the background or not at all. The contract list also loads faster.
- **The window no longer waits for other VerseKit programs at the start:** The notes about the first backup and about a star on GitHub, and the moment an update was first on offer, are saved in the background. They are finished when the program ends, so nothing is lost.
- **Game restarted right away:** When you restart Star Citizen through the RSI Launcher, VerseKit sees the game from the first moment and writes no game files in that time. The open RSI Launcher alone does not block writing.
- **Controls, the factory binding was missing when the same action was rebound in another area:** If you had rebound the yaw axis only for the gamepad in the ship and on a stick in the vehicle, VerseKit dropped the factory binding of the axis for all areas. Now your line counts only for its own area, the others keep their factory binding (tab "Bindings", joystick map and the card "Carry over missing bindings").
- **Blueprints with an addition in the name stood in the collection as "unknown" (reported by Serima-Elplaga):** A foreign text file writes additions like `<EM4>[BP]</EM4>` into the item names, and the log carries them on. VerseKit now removes them when reading and cleans the existing collection once. Where the blueprint is there without the addition already, the two are joined with the earlier date, nothing is lost, and the collection as it was stays beside it. Names with brackets of their own stay as they are.
- **Self-test, the notice "Ship parts: only 2594 instead of 3951" stayed after the update (reported by Serima-Elplaga):** A stored finding only counts for the program that made it; after an update VerseKit no longer shows it, and the next stand is tested again.
- **Report, section "Input devices" on Linux (reported by Serima-Elplaga):** The section only read sticks that have the joystick driver of the kernel. Now it also reads the device list of the system and names sticks and game pads that only have an event file. It only reads.
- **Stream Deck bar and the card “Carry over missing bindings” pushed each other back and forth:** A key you put back through the card is no longer touched by the bar. A calm key stays calm.
- **Stream Deck bar, held back before the card:** While the card would put back a key of yours, the bar sets no other key on that action. The page says why.
- **Controls, card "Carry over missing bindings":** The button is locked while nothing is ticked that can be carried over, and the message after carrying over no longer ends on "Copy of the old file:" when there was no copy.
- **Stream Deck, “Keep my own picture” was missing on most keys (reported by SirHinkebein):** The switch only stood in the settings of a game action and an emote. Now it stands on every VerseKit key, not on the dials.
- **Overlay, the cogwheel lay on the title "VerseKit" in a narrow window:** Where the room does not fit the title and the buttons, the title gives way (cut first, then gone) and every button stays reachable.
- **Telemetry tile "Location" and other long text values were cut off:** The tile now shows only the place itself (such as the station), the whole path stands on hover. If the name does not fit one line in the overview, it takes two, otherwise it ends in "…". In the overlay dashboard nothing runs out of the tile any more: if the name is too long, VerseKit first takes a short form ("People's Station Alpha", for Lagrange stations the code such as "HUR-L3") and then shortens in the middle ("People's … Alpha"). Text values (location, jurisdiction, player name) take two places in width on small tiles, number tiles stay small. In the row view "Location" and "Jurisdiction" give up their label in favour of the value. The short form holds on the Stream Deck keys and dials and in the Touch Portal state too.
- **Uninstalling, the backup before the deletion did not cover every data folder:** If an older data folder under an earlier name stayed beside the current one, it was deleted too but never went into the backup. Now every data folder that is deleted gets a backup of its own beside it, and the window names all the files. If one fails, nothing is deleted. The question now also names the automatic backups and those before a change of version.
- **Remembered times read “2026-12-20 15:57” on the German pages:** On the pages “Joystick order”, “Carry bindings over”, “Device sets” and “Graphics” the date now reads “20.12.2026 15:57” in German (English stays “2026-12-20 15:57”). What is stored is unchanged and older values are still read.
- **Controls › Bindings, “Tap or press” is easier to read:** One line per binding with the columns Action, Key or button and Reaction; the button stands at the right in the same line and all buttons are the same width. Sticks come first, then the keyboard. The reaction is in everyday words (“short tap only”, “straight away on press”) instead of milliseconds.
- **Flight log, several “Unknown place” in a row are one line:** Instead of eight equal lines there is one, for example “Unknown place · 03:16 to 03:24 · 8 points”. Every event below it stays complete and in the same order; a known place or a travel in between still keeps them apart. A place visited before now reads “visited at …” instead of “visited before at …”.

## v5.12.1 - 2026-12-21

> 5.12.1 fixes a fault in the setup: it accepts the game folder again.
> Thanks to Jhavvy for the report.

### Fixed

- **Setup, "Confirm" stayed grey at "Find Star Citizen" (reported by Jhavvy):** If you had confirmed a folder and then typed another one, the button stayed grey for good. Now it is free as soon as the folder is valid. The logs of earlier sessions are read in the background; no step waits for it, and confirming another folder reads the new one.
- **Setup, folder in quotes:** A folder pasted with "Copy as path" is recognised. A drive alone (such as `E:\`) is searched from its root.
- **Setup, a folder entered before** is checked on opening like a newly typed one, also when it has to be looked for below.

## v5.12.0 - 2026-12-19

> 5.12.0 fully supports the official telemetry of Star Citizen 5.0 and brings four dials with
> tabs to the Stream Deck + and + XL. Your controls and the game files are better protected on
> every write, the sidebar and the flight log are easier to read, and the problems of the
> patch day of 5.0 are fixed.

### New

- **Overlay, dot with a count at the tab "Notes":** When a new note comes while another tab is open, the tab "Notes" shows a small dot in the accent colour with the number of unseen notes (from ten "9+"). Opening the tab marks everything as seen and the dot goes. The same text counts once, a note that goes by itself no longer counts, and finds do not count. No tab switch, no unfolding, no sound; in a very narrow overlay only the dot without the number stays, and no tab name is cut for it.
- **Basetool job orders show more:** The page “Job orders (Basetool)” now names the priority, the contact, who works on the order (you are marked “you”) and when it was last changed. aUEC orders also say what is still open, whether too much was paid and whether the settlement in the Basetool is still pending. Reading stays as before: read only, none of it is saved, and the switch stays off by default.
- **Stream Deck, game actions through the official telemetry:** VerseKit can trigger lights, doors (open, close, toggle, lock, unlock), the landing request and the landing gear through the telemetry of the game when you press the key. The key needs no key binding and no administrator rights for it, and it says “Via game”. Requirement: “Game Telemetry Actions” is set to Yes in the game. When the game answers “too fast”, “blocked” or “not now”, the key says so for a moment; with the option off, the page “Game” names the way through the menu, and the key presses the key of the game as before. Actions go out only when you press yourself, never from the telemetry, a timer or anti-AFK.
- **Stream Deck + and + XL, the four dials in the shipped profile:** The + XL gets the page "Dials" (Pilot, Contract, Navigation, Instruments; key on Info), the Stream Deck + its own profile with the pages of the Neo and the four dials on every page. In the settings of each of these dials you choose the tab at start. Both profiles are offered to you once more (edition 5)
- **Usage count, Stream Deck and Touch Portal plugin:** The daily report says whether a plugin was connected (yes or no) and which version the Stream Deck plugin has, without any device, keys or ID. On the statistics page, "At a glance" gets a tile for it and the area "Stream Deck and Touch Portal" shows the split by version. Older reports count as "unknown"
- **Basetool, change loaners (promise to greluc):** In “My hangar” every loaner the Basetool gives you has the buttons “Hide” / “Show again” and “Change place”. Every change goes out only on your click, never by itself, and when the Basetool refuses a change its reason is shown (such as `REMOVED_ELSEWHERE` or `VERSION_CONFLICT`). For this the contract with the Basetool now stands at v1.30.0; its new field `rsiName` (ship by its RSI store name) is not read by VerseKit yet.
- **Stream Deck + and + XL, four dials with tabs on the touch strip:** "Pilot" (name with the CrimeStat shield and "WANTED", law with jurisdiction and armistice zone, seat with role and work mode), "Contract card" (title and client of the tracked contract, objective, time left), "Navigation" (LOC: place and star system; QT: quantum destination, arrival, distance and progress, with a switch between ETA, DST and SPD) and "Instruments" (ALL, HDG, SPD, ALT, ATM, G with altitude, climb rate, heading, speed, atmosphere and g-force). Turning changes the tab, tapping the strip picks it, pressing changes the view. Operating them never triggers a game action. What the game does not send shows as an empty value. Comes from the game telemetry
- **Symbols of the game in the game telemetry:** CrimeStat, jurisdiction, armistice zone, health, oxygen, hunger, thirst, body temperature, radiation, breathable air, quantum, decoys and noise, and location now show the symbols of the game instead of general ones, tinted in the colours of VerseKit. The CrimeStat shows the shield of the game with as many stars as the level, at 0 with a tick. The jurisdiction shows the emblem of the UEE or the Advocacy where its name says so. The symbols come from Cloud Imperium Games and are in VerseKit with their permission, only for software for Star Citizen. Their licence notice lies with the files and stands under "Thanks & Licenses".
- **Stream Deck, key "CrimeStat":** Shows the shield of the game with the stars of your level, from level 1 "WANTED" below it, quiet at 0. Comes from the game telemetry (from Star Citizen 5.0). A press does nothing. The telemetry value key shows the shield with the stars for CrimeStat too.
- **Stream Deck, keep your own key picture (reported by SirHinkebein):** The settings of every key have a switch “Keep my own picture”. On, VerseKit no longer paints that key but once gives it back your picture from the Stream Deck program and then leaves it alone. Off (default), VerseKit paints the key as before.
- **Stream Deck dials and "In view" secured:** A check makes sure every dial of the shipped profiles has its own game action on left, right and push, and that the "In view" key (target under the crosshair) sits in every profile except the Mini. Checked against a real binding file: "Put in" finds a key for all 169 actions of the profiles; none is left that one click cannot put in.
- **Fleet analysis keeps itself up to date:** VerseKit fetches the data of Maluh's Fleetmanifest (gameplay loops, ships, vehicles that come along) from GitHub once a day and keeps it in your data folder (`flottenmanifest.json`). The layout of the page stays the same. Without a net, on an error or on an unusable answer the built-in data or the last good fetch apply, with no message; older data never replace newer ones. With `VERSEKIT_NO_NET=1` nothing is fetched. The privacy notice names the request.
- **Fleet analysis, ships the Fleetmanifest does not have yet:** A ship in your hangar that Maluh has not listed yet (such as the Origin M60) is placed provisionally by career and role from the game data (Combat / Interceptor goes to the fighters) and shown as "provisional", with a note below the cards. What Maluh assesses always wins over the placement from the game data. The ship values from the game data are read once anew for this.
- **Telemetry, tile “Universe time”:** The date and time in the game, as the server keeps them (such as “2991-10-15 23:55”). The tile is in no preset; you add it in the overview or the overlay from the list.
- **Turn on game telemetry in the game with a button:** Under the switch "Read game telemetry" there is, from Star Citizen 5.0, the button "Turn game telemetry on in the game". A click writes `server.game.telemetry.enabled = 1` into the `user.cfg` of the chosen channel (Windows and Linux). Two switches beside it, both off, add on request the game actions for the Stream Deck and FPS and ping. It happens only on your click, only while the game is closed and only after a copy of the file; a line that stands there already is replaced, not written twice. "Turn off again" removes exactly these lines. Afterwards a note says the game has to restart.

### Improved

- **Controls, "Carry over missing bindings" short and readable:** The card says in one sentence how many keys can be put back ("3 keys can be put back") and has a single choice "Source" on the right instead of several lists one under the other. Preselected is your remembered state from before the patch, else the copy of the same channel; other channels (PTU, TECH-PREVIEW) are only to choose and never count as "missing". If the preselection has nothing to give, it says "All there" quietly. The rows are a table with Action, Now and Then, with the name of the action and the keys as the list "Bindings per action" writes them ("Right Ctrl + 8"); the technical names stand in the hover text only. Only what can be carried over stands open. What cannot go in because the key is already used, actions the game dropped and renumbered sticks sit in folded lines, opened with plain words about who holds the key. One button ("Carry over 3 keys") and one hint when the game is running, instead of one per source. After carrying over it says "1 binding carried over". The rows are not cut off in a narrow window or with large text.
- **Game files, protection against loss on every write (after a report by Explosivo):** Before VerseKit changes a game file (bindings, `user.cfg`, `attributes.xml`, `global.ini`) three things now lie ready: the copy beside the file (as before, the last ten), once the state before the very first write as `<file>.versekit-vorher`, which nothing ever overwrites, and a full backup in the data folder (`auto-…-schreiben-…zip`, at most one per ten minutes, the last five stay, kept apart from the daily backups). If the copy cannot be made or is not as large as the file, VerseKit writes nothing and tells you to check the write permissions of the folder. The memory list of your stick keys (`steuerung_sicherung.json`) is not replaced by a state that has less than half of the stick lines.
- **Telemetry presets:** "General" now also shows CrimeStat, jurisdiction and armistice zone. "Flight" gets the warning lamps, decoys and noise as well as the quantum travel with arrival time and destination. "On foot" gets the radiation. A preset you never changed gets the new tiles by itself. A preset you adjusted stays exactly as you set it. Add the new values there from the list below, or reset the preset.
- **Side bar, settings combined (reported by J00ker):** The six settings pages (General, Sounds & warnings, Overlay, Keys & Stream Deck, Game & data, Connections) now stand in the side bar as one entry “Settings”. At the top of the page you switch between them with tabs. The search, jumps from other pages and pinned pages lead there unchanged, and the groups with the pages for the running game stay open as before.
- **Side bar sorted by activity (wish by J00ker):** The groups are now Industry, Trade & money, Fleet & storage, Contracts & NPCs and FPS, followed by Statistics, Settings, Game settings and Info. Every page stands exactly once. The search in the bar still finds everything, and folded or opened groups remembered from older versions do no harm.
- **Error report, also for wishes (reported by J00ker):** Above the field for your sentence you now choose between “Report an error” and “Wish or improvement”. The report carries the kind in its header and asks “What do you wish for?” for a wish. Sending stays the same.
- **Flight log, clearer (report by J00ker):** The view "Travel" now shows only the places per session, without travel lines "A → B" and without lines below them; the head of the session with places, jumps and ship stays. Whoever had kept the earlier view "Places only" lands on "Travel". In every view the newest now stands on top, inside a session and for the lines under a place; the sessions themselves already stood newest first. You no longer have to scroll down to see the latest places. The view is remembered. The export (text and JSON) stays in time order.
- **Error report, section "Input devices" (reported by Pinhead92):** The report now lists every input device Windows reports or your game files name, one line each: name, vendor and product number (VID/PID), the kind of device it reports (joystick, game pad, multi-axis device, simulation …), whether VerseKit detects it as a stick, and the number the game gives it (`js1`, log). This shows why a throttle or pedals are missing on the Controls page. Paths and serial numbers do not go into the report.
- **Licence of Cloud Imperium Games, notices:** VerseKit now says everywhere that it is unofficial and independent (program, website, README), and next to every donate button it says that donations go to Xharig, RSI and CIG neither collect nor endorse them, and donors get no benefits. The installer explains before installation what VerseKit does, what it does not do, which data it uses and where to get help. The privacy notice states plainly that the telemetry stays on your PC.
- **Game telemetry, closer to the official description:** VerseKit now takes a passphrase as the game allows it (up to 128 printable ASCII characters, no blank at either end); a “-” at an edge is no longer a reason to refuse it. When the game locks calls out for a moment after too many wrong passphrases, or has none yet, that now shows as a hint of its own instead of “passphrase wrong”. VerseKit does not send a passphrase the game refused again until it changes, and after a lockout it waits 1 second first, then twice as long each time up to 30 seconds.
- **Info bar and overlay, less screen scanning, values straight from the game:** With the game telemetry on, FPS, server FPS, ping and shard now come straight from the game; the ping stands with the server FPS, the server frame time on hover. VerseKit reads the screen only for what the telemetry does not send, and otherwise does not start reading it at all. The game does not send the player count: the switch is now called “Player count by scan”. Where each value comes from (telemetry, screen or Game.log) shows on hover and in the error report.
- **Shorter shard:** The tile “Shard” in the overview, the overlay, the Stream Deck and Touch Portal now shows “PTU use1b · 010” instead of “ptu_use1b_13459838_010”, like the line of the overlay. The full name shows on hover.
- **Finances, purchases of goods as “approx.”:** A purchase of goods at a terminal stands in the log only as a buy request; whether it went through, the log does not show. Such purchases now stand as “approx.” in the spending, the result, the row “Trade” of the sources and the statement; a line below the tiles names the amount.
- **The backup before an update or a test start now holds the controls (after a report by Explosivo):** The backups VerseKit makes by itself before an update, before a change of version and at the start of the test build now take your bindings along too (active binding, game settings and saved profiles of every channel), like the scheduled backups and the ones on the button. Until now they were missing exactly there.
- **After Star Citizen ends, writing works after 30 seconds instead of 5 minutes:** When VerseKit sees in the process list that the game is gone, it may change bindings, `user.cfg`, `attributes.xml` and the other game files 30 seconds after the Game.log was last written, the same time as the foot bar. Before, the pages Controls, Axes, Graphics, Game texts and Shader said "Star Citizen is running" for 5 minutes while the foot bar said it was not. While the 30 seconds run, they now say "Star Citizen has just ended. It works again in a moment.". While the process is still there, or when the process list cannot be read, nothing changes (5 minutes for an unreadable list). The Stream Deck line counts the seconds down instead of showing "1 min".
- **A new translation fetched while the game runs says that it applies only after a restart:** When VerseKit fetches a translation (in the background, with the button on the page Translation, or when it fills missing texts) while Star Citizen runs, the message now adds "Applies only after you restart Star Citizen." The game reads its texts only at start. With the game closed the text stays as before.
- **Uninstalling offers a backup first:** Whoever deletes the data when uninstalling is asked first whether to make a backup ("Yes" is preselected). It is a file next to the data folder, is read back afterwards and stays even when the data are deleted. If it fails, the data are not deleted.
- **Changing the data folder takes the backup of the first start along:** The "Sicherungen" folder with the backup of the first start now goes into the new data folder instead of staying in the old one. Only the folder for the installer of updates stays, and the page says so.
- **Game telemetry for Star Citizen 5.0:** Checked on PTU build 13461600: VerseKit reads the telemetry of 5.0 in full, also place, jurisdiction, armistice zone, quantum travel, the tracked contract and the performance values. VerseKit now always takes the passphrase from your game profile first, also after “Regenerate”; a passphrase pasted earlier no longer stands in its way. You only paste it when the game runs on another computer. The hints name the way in the game: Esc → Options → tab “Comms, FOIP, VR & Head Tracking” → at the bottom. The tracked contract now stays on screen (the game sends it only once, VerseKit remembers it), the shard is shown, and VerseKit follows the port from the `user.cfg` (`grpc.client.server.port`). When the performance and network values are missing because “Game Telemetry Debug Info” is off in the game, the Overview says so.

### Fixed

- **Controls, "Carry over missing bindings" never ended:** When an action had two keys in two groups before the patch (the port locks in ship and vehicle, say) and both belong to one group now, VerseKit offered the other one after every carry-over, without end. Now the action counts as restored as soon as the file holds one of the two keys; if it holds none, the key of the ship group is offered. VerseKit also checks the keys against what the file holds after your click: when two actions swap their keys in the same click, one click is enough instead of three. A key is never given twice, and a binding you did not tick is never overwritten.
- **Basetool, "try again later" after the patch:** When the Basetool first asks for your new home location after a patch (error `RELOCATION_PENDING`), VerseKit said "try again later" although waiting never helps. Now it says to choose your new home location in the Basetool, with the button "Choose home location" that leads straight to the page of the Basetool where it is chosen, also in the header of "My hangar" and "My stock". Stock and ships then pause, local changes are kept, the other areas go on syncing, and after your choice everything goes out by itself with the next sync.
- **Overlay, hint "the Basetool waits for you":** When the Basetool waits for you to do something over there (choose the new home location or accept new terms), the tab "Notes" shows a short line with a dot at the tab, counted as new once per cause, also without the game running. It goes by itself as soon as the sync goes through again or the main window is closed (then no sync runs). A click on the line (never by itself) opens the matching page in the browser: for the home location the page where it is chosen.
- **Overlay, telemetry hint in the tab "Notes":** The hint that the game telemetry is off in the game (or that its service is not running) is now a line in the tab "Notes" instead of above the tiles of the dashboard, only while Star Citizen runs, and goes by itself as soon as values come. While waiting, the dashboard shows only empty tiles. The hints about the telemetry passphrase (missing, refused by the game, the game locks for a moment, the game has none yet) now stand short in the tab "Notes" too, instead of as a long line in the dashboard. Only "Game telemetry is off in VerseKit" stays as a line in the dashboard, because you set that yourself. The telemetry also counts as on when the `user.cfg` turns it on and the profile of the game has no line for it yet (for example before the first start of a new version). If the profile says off explicitly, it stays off.
- **Controls, moving the doors lost stick keys (reported by Explosivo):** "Move" (doors and ports to the new group) kept only one line per kind and dropped further stick, pad and mouse keys of the same action without a word. Now every line stays: what the new place does not hold already is added as an extra binding. A cross-check then compares all stick, pad and mouse lines before and after the change and writes nothing if one is missing. This also holds when copying the bindings to another channel.
- **Goods with a quality, self-test "only 37 instead of 62":** When VerseKit reads the goods anew and finds far fewer than the list already holds (for example because the game texts name the goods differently), the list kept so far now stays and the error log says so. Before, the small list replaced the good one, and the stock and selling pages no longer knew many goods (reported by Pinhead92).
- **Axes & curves did not show all joysticks (reported by Pinhead92):** The page only had a tab for devices the game had already saved axis settings of their own for. A throttle or pedals with factory settings were missing because of that. Now every device of your binding has a tab, with the axes you have bound. When you set a dead zone or saturation there, VerseKit adds the entry for the device to the binding file, under exactly the name the game gives the device. Copying the axes of another device to it ("Copy to …") now works for such a device too.
- **Blueprints that would only come from locked contracts:** A blueprint whose only sources are contracts the game has locked (`notForRelease`, `workInProgress`) showed "Special source … CIG decides when" in the blueprint list although there is no source for it. It now says "No source known". A pool without any contract (events) stays a special source. On PTU build 13459838 this affects 38 blueprints (special source 93 → 55, no source 858 → 896). On the "Crafting" page a blueprint without a source now shows the note "No source is known for this blueprint." where nothing stood before.
- **Website, home page:** The leftover "New in 5.8.0" section is gone from the home page.
- **Self-test after SC 5.0, false alarm "Ship parts: only 2594 instead of 3951":** The game removed the changeable slots from clothing, so about 1500 pieces are no longer in the parts list. That is not a reading error, and the message was wrong. The self-test now leaves clothing out of the count of the parts list, before and after; if real ship parts are missing it still says so.
- **Window hung for up to 15 seconds at the first start after the update (reported by Horthy):** The counting of pages (only with your agreement to the usage report) waited in the first frame for the write lock the window shares with the overlay, and held the window that long. Now a thread of its own in the background counts one step after the other and the window never waits for it; at the end of the program pending steps are still done for a moment, without the end hanging. Without your agreement nothing is counted and nothing is sent, as before. When the start of the overlay under the write lock takes longer than a second, it writes the time into the start trail, so a bug report names the holder.

### Removed

- **Anti-AFK:** The feature that pressed the key "wipe visor" in the game by itself after a while without input is removed, with its switch, wait, shortcut, overlay button, Stream Deck and Touch Portal key, joystick watch and line in the error report. Reason: CIG's new rules for developers do not allow a program that operates the game by itself. VerseKit now never presses a key in the game by itself, only when you press a key on the Stream Deck or in Touch Portal yourself. If you used Anti-AFK, you get a short note once at the first start; VerseKit clears its old settings quietly, all others stay as they are. An Anti-AFK key on your Stream Deck shows nothing afterwards; you can delete it.
- **Referral code:** The link with the Star Citizen referral code is removed from the program, the website and the READMEs. The "Made by the Community" mark stays, as a picture without a link.

## v5.11.0 - 2026-12-17

> 5.11.0 prepares VerseKit for Star Citizen 5.0: new telemetry fields, ranks that no longer
> exist, and a controls page that shows changed default keys. Notes can lie over the game,
> you switch between LIVE and PTU in the title bar, and the usage count runs only with
> your consent.

### New

- **Notes over the game:** Drag a note on the page “Notes” out of the window and it stands in a small window over the game at that spot, not inside the overlay. The button “Show over the game” does the same. What you write there is on the page as well, and the other way round. In the small window you pick the colour of the paper and make the note see-through in steps; each note keeps both. “Show as checklist” turns a note into a list with ticks, on the page and over the game; Enter adds the next item, the text stays kept beside it. The X takes the note off the game again; it is not deleted. The lock of the overlay holds here too: locked, every click goes into the game. Showing and hiding work with a freely chosen shortcut (page “Shortcuts”), the new Stream Deck key “Notes over the game on/off” and the note button of the overlay (behind “⋯” where the overlay is narrow). While they are hidden, the page “Notes” says so and brings them back with a button.
- **Overview, tile “Visited this session”:** Shows the places you were at in the running game session, the latest first. Like the other tiles it can be moved and hidden.
- **Statistics, jurisdictions:** The overview counts which jurisdictions you entered and how often, from the notice in the Game.log and the same in every game language. The switch “Show jurisdictions” hides the figure. Every log is read once more.
- **My hangar, claim times and fee:** Hover a ship name in the hangar list and the hint now shows the claim wait time, the shortest claim time and the fee to expedite, taken from the game data. If a ship is listed in your pledge under its RSI store name, VerseKit finds it by that name too, as long as the name fits only one ship.
- **Title bar, channel switch LIVE and PTU:** The title bar lists the channels you have installed and already started. A click switches VerseKit over, and all pages, the overlay and the controls read the data of that channel. If the game runs in another channel, VerseKit asks in the window and in the overlay whether to switch, and offers “To LIVE” afterwards; nothing switches without a click. The chosen channel is highlighted. While a test channel is read, nothing goes to the Basetool or to org servers, and your LIVE data stay untouched. The question can be switched off under Settings › Overlay. Once LIVE has reached the build of the test channel, VerseKit offers to move its data to the recycle bin.
- **Overlay, kill counter:** While a standing bounty contract such as “A Call to Arms” runs, the overlay shows below it the kills of this game session and what they brought. A switch hides the line. Finances book every kill as side income “Bounty per kill”; the reward right after the end of a contract is not booked twice. Every log is read once more.
- **Controls, remember your bindings and changed default keys:** “Remember this state” keeps your bindings in VerseKit's data folder; the game's file stays unchanged. After a patch the page shows what is missing, different or newly bound, and brings it back. If the game changed default keys, it lists the actions you did not bind yourself, and “Keep old key” writes the old key as your own binding, with a backup first. “Undo last change” puts the file back as it was before. “Swap js1 and js2” moves all bindings of two stick numbers over; curves and dead zones stay with the stick. At the start VerseKit reminds you once if bindings are missing or default keys have changed (can be switched off, “Remind after a patch”). The keyboard map marks lost and moved keys.
- **Stream Deck, game keys on Linux:** On Linux the game keys go into the game through `/dev/uinput`, like from a real keyboard, under X11 and Wayland, also into Wine and Proton. Under X11 (XWayland too) VerseKit sees whether the game is in front. If your account may not write `/dev/uinput`, the inspector of the key says so, with the commands for the rule and the group `input`.
- **Names lead to their page:** Names of raw materials, blueprints, items with a recipe, shops, trading posts, ships in the hangar, played contracts and goods of the price list are links (accent colour, hand cursor, a hint where it leads). A click opens the entry through the jump of the main window, and the way back stands above the page. Route headings, loaner ships, shopping stops, Wikelo offers and the names in the stock suggestions lead there too. A jump to a ship opens its box with the cart in it, a jump to a mining place opens its row.
- **Telemetry, fields of Star Citizen 5.0:** VerseKit reads what Star Citizen 5.0 adds to the telemetry: operating mode, place, jurisdiction, armistice zone, crime status, player name, quantum travel, the tracked contract as well as performance and network values. They are values to choose; no preset holds them. They have not been seen from a running game yet; on LIVE 4.10 everything stays as before.
- **Game rules, rank cannot be reached:** If a contract asks for a rank that no reputation scale knows any more, “Rank cannot be reached” stands in the game-text notes, in the contract search and in the blueprint detail. A blueprint that only such contracts give is marked so in the catalog. In the patch comparison, differences that come from the writing alone (“_” for a space, upper and lower case) do not count as a change.
- **Questions, selling goods:** The page “Questions” explains with a picture how to find the best places for a good with its amount and how to get the order of stations on the trade page.

### Improved

- **Usage count only with your consent:** VerseKit counts nothing and sends nothing until you have allowed it. At the first start a small window asks once, with two buttons of the same size, "Yes, count" and "No". If you had the count on until now, you are asked once after this update; if you had already switched it off, you are not asked and it stays off. The answer is kept, and you can change it at any time under Settings › General › Privacy.
- **Notes, dragging a note out of the window:** When you drag a note past the edge of the window, the preview no longer sticks to the edge; it follows the mouse in a small window of its own, saying that letting go lays the note over the game. The window takes neither clicks nor focus.
- **Finance, bounties in the statement:** The payments of a standing contract such as “A Call to Arms” show as one line a day (with the sum and the number of kills) instead of one line per payment. The line is dated at the last payment of the day. Totals and balance do not change.
- **Switching between LIVE and PTU without a hang:** A click on the channel in the title bar switches at once, and the pages are read anew in the background. The window stays usable, the foot bar says “Switching to PTU …”, and the channel buttons wait until then. Before, the window stood still for several seconds, with the game running for up to half a minute.
- **Not-responding question:** When VerseKit does not answer, a window of VerseKit asks, with the buttons “Wait” and “End and restart”. Before, a Windows box with “Yes/No” stood under German text.
- **Routes, “Money” field:** The field starts with your current balance from the finances page (from the telemetry or the balance you entered last) instead of a fixed 500,000. If none is known, it stays at 500,000. What you type yourself is not overwritten.
- **Game texts, reputation reward in the contract title:** The switch is now on by default. If you do not want it, switch it off under “Game texts”; if you had already switched it off, it stays off.
- **Backup, pairing code of the hangar inbox:** It no longer goes into the backup ZIP, like the beta code. Restoring did not take it over before either. A settings file that begins with a byte order mark (BOM) loses beta code and pairing code in the backup too.
- **Update, build provenance:** If GitHub's provenance of the file does not hold up, or is missing for a version from 5.3.0 on, VerseKit does not install the update, deletes the file and tells you. Before, this only went into the log. If GitHub cannot be reached at the moment, VerseKit tries again later instead of installing unchecked.
- **What's new, one card per change:** Every point of a version is a card with a stripe in the colour of its kind: name and first sentence are visible, the rest opens with a click (or Enter). Only the newest version is open; a closed one shows its date and the first sentence of its lead. The changelog page of the website has the same cards, filter buttons and the full width on a phone. The section of 5.10.0 is shortened to one sentence per point.
- **Ship slots from the game data:** “Fits into your ship” on the crafting page reads the slots from the game data first. Erkul counts only for ships the game data lack, and such a ship is marked “from erkul.games” in the sentence, under the ship filter and at the slot count in the hangar.
- **Blueprints, mining gadgets:** Mining gadgets have a kind of their own, “Mining gadget”, and stand with the ship tools in the list.
- **Update, backup before it with a bar:** After the download the foot bar shows “Backup before the update: x of y files” with a bar, then the installing. Saving and restoring by hand had the bar already.
- **Stream Deck, own choice for “Show keys”:** If you chose for a key in the Stream Deck program whether the game key stands under the name, that stays. Only keys without an own choice follow the switch in VerseKit. “Like all keys” takes the own choice back.
- **Questions as windows in the middle:** Questions before deleting or overwriting no longer stand at the bottom of the page where they could be missed, but as a window in the middle; Esc or a click beside it cancels. This holds for axes, sticks, foreign blueprints, emptying and moving the stock, discarding graphics changes, forgetting wrecks, copying settings between channels and stopping a share.
- **Anti-AFK, note:** The note now says that CIG does not approve third-party programs and warns against automated play (risk to your account). Before, it said CIG had made no statement.

### Fixed

- **Backup, data folder is a drive:** With the data folder directly on a drive (for example `D:\`), every backup stopped with “Access is denied”. The backup now takes only VerseKit's own folders and files, nothing else beside them, and a folder that cannot be read is left out instead of stopping it. Reported by TheRealDante.
- **Stock scan, names with quotes:** When the text recognition reads the closing quote of a name as an “n” (for example `Pyro RYT "Black Cherryn`), VerseKit puts it back, but only where the catalog then matches the name exactly. Both cards then count as sure, and the shorter name without the addition (“Mirage”) is dropped. Open questions in `lagerscans.json` also keep the lines and certainty of every reading; older files still read.
- **Flight log, rest stops in the Keeger belt:** Places like `rs_asmbl_keeger_01` no longer show the raw key but “Rest stop in the belt Keeger 1”. This holds for arrivals, chosen targets and the quantum jumps of the statistics. A place whose key no pattern knows is now shown in words (no underscores), never as the key.
- **Item descriptions without markup:** In the game's “Vehicle Equipment Manager” window the blocks “VERSEKIT: BLUEPRINT & CRAFTING” and “STOCK STATS” showed the `<EM4>` markup raw in the text, as did the “[x]” tick of a blueprint you own. The headings are plain text now; blocks already written with the markup are replaced the next time you write the texts. Contract titles stay as they were.
- **Blueprint list after a channel switch:** The list builds its catalog from the game data of the channel you switched to. Before, it stayed with the game data of the channel before until VerseKit was restarted.
- **Flight log, crash after a channel switch:** The flight log crashed when the visible part of the list was empty after a switch between LIVE and PTU. Now it simply shows no row then.
- **Update, pause after failed downloads:** The pause doubles up to one hour and stays there until a download works or a new version comes. Before, it jumped back to ten minutes after an hour.
- **Ship market, Argo MPUV Tractor:** The cargo space comes from the game data even where the game only calls the ship “Argo MPUV”, and the MPUV variants are not mixed up.
- **Blueprint catalog, second account with the same handle:** Your test-channel account (own number) also carried “LIVE”, because older LIVE logs tell only the handle, so it showed as a second “Xharig” instead of “Xharig (PTU)”. The channel is only kept now when the log tells the number. Channels kept wrongly are determined once more at the first start.
- **Finances, note:** It still listed goods bought at a terminal as not counted, although they are booked.
- **Privacy notes, screen on Linux:** They said VerseKit does not read the screen on Linux. Under X11 (XWayland too) the signature scanner and the game picture for the signature window read it once you use them. The text and the website say so now.
- **Shader cache, question and progress:** After “Only delete old shaders” the two ways were grey and the card showed nothing, because the question stood below the buttons of the last card, out of sight. The question is now a window in the middle, long lists scroll, the buttons stay on screen. While looking and emptying, the card says so at the top and shows “x of y files” with a bar; afterwards it keeps what was freed.
- **Flight log and statistics, generated places:** Quantum targets such as `hurdyn_cluster_001_sand_red_{GUID}.socpak` from the log of 4.10.3 stood there raw. A company cluster now reads “Cluster Hurston Dynamics 1 (Sand)”, any other such key stands in words, without id and file ending.
- **Changed game values, reputation tiers in the self-test:** A stand read from the archive left out the reputation tiers, so the self-test on the PTU wrongly reported them gone. Around a channel switch a stand from the LIVE caches could also count as a PTU stand.

## v5.10.0 - 2026-12-10

> 5.10.0 brings the new page “Wikelo” with every offer of the Banu trader and a
> keyboard map that shows which keys do something. Whoever plays with several
> accounts has the blueprints per account, bindings lost to a patch can be
> carried over, and with Touch Portal a tablet or phone becomes a button pad.

### New

- **Usage report, age up to 60 days:** The daily report without an ID now names the age of the installation up to 60 instead of 31 days (never the date), so one can count who is still around in the second month.
- **Keyboard map:** A new tab under “Controls” shows on a keyboard and mouse which keys do something and explains each action with a click.
- **Blueprints per account:** Whoever plays with several accounts has a blueprint list for each, also from the kept logs of before.
- **New page “Wikelo” (Procurement):** Every offer of the Banu trader with reward, demand and reputation, and whether your stock is enough. The idea comes from Morkhan, thank you for it.
- **Star note:** After two weeks or 10 hours of play VerseKit asks one single time for a star on GitHub; it can be switched off under “Privacy”, nothing is sent.
- **Trading, space stations only:** A switch on “Routes” and “Selling” limits buying and selling to terminals on space stations, for example for a loaded Hull C. Requested by the community.
- **Crafting, search by size:** The search understands “S3”, “Size 3” and “Größe 3”, also with further text. Thanks to Pinhead92 for the idea.
- **Mining, jump between ore and place:** Places and ores are clickable and lead to each other. Thanks to Zwearsch for the suggestion.
- **Touch Portal (Windows only):** A new plugin turns a tablet or phone into a button pad with game actions and live values; needs Touch Portal Pro. Thanks to Pinhead92 [KRT] for the suggestion.
- **Mining, signature table:** A new tab shows the signature value of every raw material for 1 to 4 chunks and finds the material for a value you see. Requested by the community.
- **Telemetry, body figure:** Redrawn as in the game, with hurt parts coloured by severity.
- **Crafting, history:** Every “Deduct from stock” is listed on the new tab “History” and can be taken back. Thanks to Pinhead92 for the idea.
- **Mining, several search words:** Separated by commas, the places that hold all of the ores come first. Thanks to Pinhead92 [KRT] for the suggestion.
- **Game texts, reputation reward in the contract title:** A new switch writes into the title how much reputation the contract brings (off until you switch it on).
- **Game texts, back to the original:** A button puts the game's own English texts back, and the details from VerseKit stay in. Thanks to Katschaeng for the question.
- **Statistics, period:** The six statistics pages show 7 days, 30 days, year, all or a period of your own, compared with the period before.
- **Statistics, air and impact:** Three new tiles count suffocations, pressure losses and fatal collisions at the controls.
- **My hangar, ships and fleet analysis:** The hangar has the tabs “Ships” and “Fleet analysis”, three ways to add ships and per ship the switches “Melting”, “CCU” and “Keep”.
- **Basetool, loaners and job orders:** Loaners stand in “My hangar”, and the new page “Job orders (Basetool)” shows your orders; both are only read.
- **Diagnosis, Save as ZIP:** The report can be saved blacked out as a ZIP in your Downloads folder; nothing is sent.
- **Appearance, contrast and motion:** Two new switches strengthen the contrast and calm motion, and a right click on texts opens “Copy”.
- **Overlay, dashboard as rows:** A switch shows a row with name and value for each value instead of the ring tiles.
- **Self-test after the patch:** After every new game build VerseKit checks whether the game data are read right and only speaks up if something stands out.
- **Keys & Stream Deck, keys in an old group:** If the game moved an action, a button brings your binding into the new group, with a copy of the file beside it.

### Improved

- **Finances, real amounts:** While the game telemetry runs, the bookings of the statement get the real amount.
- **Finances, shared contracts:** If someone else was on a contract, the full reward is no longer booked; it reads “share unknown”.
- **Finances, balance:** With game telemetry VerseKit takes the real balance and shows differences as a check; can be switched off.
- **Telemetry:** VerseKit sends the passphrase SC 5.0 asks apps for; it stays on this computer.
- **Mining, place names:** Alike points are listed only once, same names can be told apart, and the kind of a place is a word.
- **Unit stock, booking in:** If you are missing among the owners yourself, VerseKit says why and how to change that.
- **Connections, Basetool or Org:** Both tabs say at the top who they are for. Thanks to Pinhead92 [KRT] for the hint.
- **Feedback in 21 more places:** Long runs block their buttons and say why, and failures name where it went wrong.
- **Moving the data folder:** The display names the progress with a bar.
- **Trade and salvage, data from the game:** Cargo space and wreck parts come from the game data; test and tutorial copies of ships are gone.
- **My hangar, ship search:** The search ignores accents, and ships UEX does not know come from the game data.
- **Game data, lists:** Shop items, the mining list and scan signatures come from the game data, which fixes missing signatures in the PTU.
- **Blueprint catalogue, contracts:** Tiers, places and rewards of the contracts come from the game data first.
- **Changed game values:** The page reads flight, fuel, combat and mining values from the game data itself, so the first comparison lists many as new.
- **Stock, goods and storage places:** Goods UEX does not know and the storage places come from the game data.
- **Basetool sync:** Concept and pledge ships go out correctly, and a refused sync names the reason.
- **Stock scan, amount:** If the scan read no amount, VerseKit asks for it and books only with a number.
- **Overlay:** With telemetry it draws only when something changes, and balance and “Earned today” stand without it too.
- **Overview:** The update line stands only while an update is waiting.
- **Crafting, “planned”:** The button is now “Plan for farming”, and the card, the filter and the marks all say “Planned”, as the German texts say “vorgemerkt”.
- **Stream Deck, rights:** If the game or VerseKit runs with administrator rights, the inspector explains why the game keys do nothing.
- **Second start:** A second start brings the running VerseKit to the front.

### Fixed

- **Handle search, marks:** Marks of players and organizations stand in the same order right at the name.
- **Overlay, helmet reminder:** The reminder also comes if VerseKit was started after you had put on the helmet.
- **Overlay, info bar:** The name of the ship stands there right away, also after a start in the middle of a session.
- **Finances, purchase of goods at a terminal:** A purchase of goods is a booking of its own and counts as spending of the trade. Thanks to rabbiteatter for the report.
- **Game texts without a translation:** Where the game lacks a German translation, the English name now stands there instead of a placeholder.
- **Overview, freeze with the Finances card pinned:** The card works alongside, and the overview no longer stutters or stands still.
- **Controls, bindings after a patch:** The own bindings Star Citizen 5.0 dropped can be carried over again on the “Controls” page.
- **Finances, start and play time of a session:** All views give the same start and play time for the same session.
- **Finances and statistics, contracts of the same name:** Several hand-ins of the same contract now count one by one.
- **Finances, income by the telemetry:** Amounts without a reason in the log now count in the tiles and totals too.
- **Basetool sync after a short outage:** After a short fault of the login service the sync tries again by itself.
- **Basetool sync, “Removed in the Basetool”:** Moved blueprints are linked anew and leave the list. Thanks to greluc for the precise report.
- **Blueprints listed twice:** Blueprints with a class code stand there only once, and the collection as it was lies beside it as a backup.
- **Mission log, cooldown after abandoning:** Cooldowns after abandoning are shown too, and then it says “available again”.
- **Overlay, earned today:** While the switch is on, the line is always there; it is switched under Settings › Overlay only.
- **Mining, searching for a system:** Glaciem Ring, Keeger Belt and Aaron Halo can be found under their names. Thanks to Pinhead92 [KRT] for the report.
- **Refinery methods:** Methods with the speed “Very Low”, “Low” or “High Speed” are read again.
- **Saving in a synchronised folder:** If another program holds a file for a moment, VerseKit tries saving again instead of giving up.

## v5.9.0 - 2026-12-02

> The first update on Patch Day Wednesday: from now on updates come once a
> week, with only urgent hotfixes in between. 5.9.0 brings the overview
> without the game, “Earned today” in the overlay, the fill level in the
> inventory and data of their own for test channels. VerseKit is also ready
> for Star Citizen 5.0; on LIVE 4.10 everything stays as you know it.

### New

- **Overlay, earned today:** Below the balance you see what you earned today.
  Hovering shows the single entries. The line can be hidden.
- **My inventory, fill level:** Every place shows how full it is, read from
  the Game.log, with “as of hh:mm”. The value only comes when you drag
  something. A move warns when the target would be too full.
- **Test channels with their own data:** What sessions on the PTU write
  (blueprints, stock, finances, statistics, flight log, contracts) is kept
  apart from your LIVE data. The top then says “PTU data”. Under
  Installation & paths the test data can be moved to the recycle bin.
- **Warning lamp board:** All ten warning lamps in one field, on the overview
  and in the overlay.
- **Hang guard:** If the window does not answer for ten seconds, VerseKit
  writes a report into the error log. A second start while the window hangs
  asks: wait, or end and start again.

### Improved

- **Overview without the game:** The telemetry tiles stand there dimmed and
  can be removed with X, even while the game is not running.
- **Customize:** Hidden values show as small tiles with icon and sample value
  instead of a bare name. Values that only come with Star Citizen 5.0 are
  marked.
- **Finances, account history:** A charge shortly before a ship is brought
  out reads “Probably: ship delivered”.
- **Flight log and statistics:** Quantum targets carry the place name instead
  of a number.
- **Overlay:** The tabs are now on by default, also for everyone who never
  touched the switch. If you turned them off, your choice stays.
- **Memory:** Readings of the game data at the same time share the Data.p4k,
  the peak drops from about 630 to 316 MB. The ship slots need about 330 MB
  less.
- **Very wide windows:** Single cards no longer grow endlessly wide.
- **Ready for Star Citizen 5.0:** graphics page (sharpening goes, planet
  scatter is new), Stream Deck keys for mode and doors tap instead of hold,
  new items, place names and crafting kinds, signature scanner with the small
  rocks, a hint on the game's telemetry switch. This takes effect with 5.0
  only; on LIVE 4.10 everything stays as before.

### Fixed

- **Golem:** The mining slot took no laser.
- **Contracts:** A cooldown the game states as a list is read and shown as a
  span.
- **Telemetry:** If the game starts no service, the page and the overlay say
  so instead of only waiting.
- **Test build on a copy of the data:** It reads the real version list and
  never installs anything.

## v5.8.2 - 2026-12-01

> The flight log is rebuilt, buying, selling and routes share one page
> “Trade”, and the settings are sorted into six pages. Plus several fixes,
> including play time per account and the desktop shortcut after an update.

### New

- **Flight log:** It shows sessions with a header and trip legs, in four
  views. The many “Underway” lines without context are gone. Deaths no longer
  say “presumed”.
- **Trade:** Buy & Sell and Routes are one page with the tabs “Goods” and
  “Trade runs”.
- **Statistics, play time:** Play time shows in total (“across N accounts”) and
  per account. The header still counts all accounts.
- **Usage counter:** The anonymous count now covers more: which features are
  used, roughly how long the window stays open, and how far setup got. Still
  no personal data. The privacy page explains it in detail.

### Improved

- **Settings:** Six pages with cards, all stacked cards the same width.
  Needless items are gone. Overlay has three tabs, the helmet its own card.
- **Tabs:** Several pages now have folder tabs: Game, Changed game values,
  Thanks & licences, Contested Zones, Keys & Stream Deck.
- **Statistics:** One page instead of several. aUEC shows only once: goods and
  location moved to Finances.
- **Overlay tabs:** Small and in one line, also at 115 % scaling. The tabs are
  called “Blueprints” and “Hints”. The stick tabs are adjusted.
- **Wording:** “Blueprint catalogue” and “shop catalogue” everywhere. Amounts
  read “according to game data”.
- **Catalogue hints:** One sentence each instead of two.
- **Helmet reminder:** Now 10 seconds by default instead of 60.

### Fixed

- **Desktop shortcut:** An update re-created a shortcut you had deleted. It no
  longer does. Reported by Aeternitas26.
- **Play time:** A renamed handle counted as a foreign account in the
  statistics. VerseKit now tells the account by its ID. Reported by Morkhan.
- **“New in game”:** It always showed 0 after a hotfix. Now it counts the
  latest patch with blueprints.
- **Ship name:** Your own name for variants (Gladius Valiant, ATLS GEO) now
  lands on the right ship.
- **scmdb:** Blueprints could be reported to scmdb.net twice when several
  connections ran at once.
- **Squadron stock scan:** The “no write permission” message came wrongly. The
  permission is now checked before the fetch, and the reason goes to the error
  log.
- **Shrinkage warning:** The message “shrinkage 483 instead of 485” came
  wrongly when stocks were merged.
- **Log:** A quiet session before acceptance ended a contract too early.
  “Running” and “no longer open” are now correct.
- **Second start:** If a test version with a different data folder is already
  running, the start menu does not open it. VerseKit now says so in a message.
- **Stream Deck:** The “entry locked” error wrote to the error log every 2
  seconds. If the game is missing for a stock shortcut, you get a hint instead
  of an error.
- **Game page:** The button “Game values & warnings” jumped to the wrong card.
  It now opens the Warnings card.
- **Help texts:** For the game screenshot they said “main window under
  overlay”. The right place is “Mining › Signature”.
- **Test versions:** On a copy of your data they no longer ask GitHub for
  updates. Before, the log showed the error “the file is not there”.

## v5.8.1 - 2026-11-30

> The dashboard in the overlay is small again: ring and value, the name on
> hover, and the overlay can be drawn smaller again.

### Fixed

- **Overlay dashboard:** The tiles were huge, only two in a row, and the
  overlay could no longer be drawn smaller. Now small tiles with ring and
  value stand side by side, the name shows on hover. The size you draw stays;
  where not everything fits, the dashboard scrolls. Names on the tiles remain
  a switch, off by default. Following the design of Lord Cyberus [KRT].
  Without the game running, the tiles stand dimmed with a placeholder instead
  of only a line of text.
- **Overlay tabs:** The tabs now hang right at the bar, under it or over it,
  wherever it stands. The status line stands with the content. The symbol to
  pull a tab out is gone: you drag a tab out of the overlay by its name. The
  dashboard in the overlay shows no preset tabs any more; the preset follows
  the seat or the choice on the overview. The pulled-out compass has no head
  any more: you drag it by the band, the way back shows on hover. The hint on
  hover no longer slips behind the overlay after a second. Following the
  design of Lord Cyberus [KRT].
- **Keys & Stream Deck:** The page stood in two parts with an empty column.
  Now the shortcuts stand on the left, the Stream Deck plugin and the missing
  keys on the right.
- **Stream Deck:** While VerseKit was not running or restarting, a page switch
  waited up to a few seconds for its pictures. The plugin now checks on the
  side whether VerseKit is there, and the keys never wait for it.
- **Intoxication level:** The tile always showed 0, also with drugs in the
  blood. The game does not send the level, and the drug level in percent not
  at all. Now the tile stays empty and hides with the empty tiles until the
  game sends a level.
- **Biometrics:** A minor injury (tier 3) stayed after death. Death and
  respawn in the game now clear every injury.

## v5.8.0 - 2026-11-29

> VerseKit now reads the game's local telemetry, on your PC only. It powers
> a dashboard with over 120 values, a biometrics card, an overlay with tabs,
> warnings and an account history. The Stream Deck gets free colours and
> larger text. Plus several fixes, including a health value that wiped
> injuries.

### New

- **Game telemetry:** VerseKit reads the telemetry the game writes on your
  PC. Nothing is uploaded. Turn it on under Game › Game “Spieltelemetrie
  lesen” (read game telemetry, on by default); this sets a user variable,
  then restart the RSI Launcher once. Works on LIVE 4.10.3.
- **Telemetry dashboard:** On the overview, VerseKit shows over 120 values as
  tiles. Presets are tabs, tiles are compact and change colour with the
  level. The preset follows your seat: “Flight” in a ship, “FPS” on foot.
  VerseKit hides tiles without a value, such as shields and quantum on LIVE
  4.10.3, because the game does not send them there.
- **“Customize” tab:** On the overview you switch tiles on and off and bring
  back hidden ones.
- **Biometrics card:** A figure based on the game's template shows injured
  body parts by treatment tier: T1 red, T2 orange, T3 yellow. A bar shows
  health, temperature, pulse, oxygen and intoxication level. You can drag
  the card to a new size. Wish of Lord Cyberus [KRT].
- **Overlay with tabs:** Blueprints, Contracts, Dashboard, Logs and Other.
  Each tab can be pulled out and snaps in like the overlay. In a vehicle a
  compass shows the heading, off by default. Wish of Lord Cyberus [KRT] and
  J00ker.
- **Contract countdown:** After a contract, VerseKit shows when you can
  accept it again. Wish of Lord Cyberus [KRT].
- **Overlay warnings:** The overlay speaks up at hunger, thirst and health.
- **Helmet reminder:** If the helmet stays off for more than 60 seconds, the
  overlay shows a line. Time and sound are adjustable. Wish of Explosivo-GT
  [KRT].
- **Flight log:** “Visited places only” shows one line per station.
  “Destroyed by” names the culprit; a click opens the handle search. Wish of
  J00ker.
- **Finances:** The account history gives the reason for every entry, plus
  profit per session.
- **Hangar:** “Last flown” as well as flight time, take-offs, landings and
  top speed per ship.

### Improved

- **Stream Deck, colours:** Colours are free to choose: colourful, one colour
  for all, or per key. For this the plugin brings profile edition 4; the
  Stream Deck software asks “Install profile?” once per device, one after
  the other with several devices. Your own changes to the old profile do not
  move along; it stays until you delete it. Wish of LeerosTavanic [KRT].
- **Stream Deck, text:** Larger on keys and dials. Reported by SirHinkebein
  [KRT].
- **Stream Deck, pages and dials:** The page follows your seat, the dials
  show values, keys change colour with the level. New is the page
  “Telemetry” from Info.
- **Colour schemes:** Every scheme has a green of its own for “good”.
- **Overlay dashboard:** It grows with its content, scrolls when needed and
  shows names in full.

### Fixed

- **Health:** With an injury it showed 100 % and wiped the injury.
- **aUEC on the Stream Deck:** The dial and the key never showed the balance.
- **Signature model:** It showed the old location instead of the drawn
  frame. Reported by Shanus86.
- **Fresh install:** With the game running, the statistics waited until the
  game ended and could freeze. A second start now reports a hanging window.
  Reported by Chapnagarach [KRT].
- **Stream Deck:** With VerseKit closed, the keys arrived one by one over
  minutes. A slow page switch locked all page keys until a restart. With two
  devices only one got the new profile.

## v5.7.0 - 2026-11-28

> VerseKit now drives the Stream Deck: a plugin of its own with ready-made
> profiles for every device size, a new page “Keys & Stream Deck” and one
> click that adds missing keys in the game. Plus many fixes, from My Inventory
> to the blueprint scan and the setup, and a data folder on a second drive
> stays where it is.

### New

- **Stream Deck plugin:** VerseKit ships its own plugin for the Elgato
  software, with profiles for every device size from Mini to Stream Deck +
  XL. The keys carry short names and icons in the house style, page keys are
  magenta, and weapons, shields and other areas have colours of their own.
  Under Keys & Stream Deck, “Set up Stream Deck” sets everything up with one
  click; after a VerseKit update the plugin follows by itself. Colours per
  area as an idea of oGundalf.
- **Page “Keys & Stream Deck”:** All shortcuts of VerseKit and everything about
  the Stream Deck stand on one page, with switches for “Show keys” (the game
  key small under each icon), “Compact dials” and “Switch page
  automatically”.
- **Add missing keys:** When a key of the deck has no binding in the game,
  VerseKit shows it on the key, in a bar and in a counter. “Add missing Stream
  Deck keys” binds them to safe, free keys, deleted ones too if you like; the
  file from before can be brought back. Joystick, gamepad and mouse stay as
  they are.
- **Dials (Stream Deck +):** The dials show names or, compact, a large icon,
  plus an info dial with the Contested time, ship and status. The texts of
  the dials are in German in the Elgato software too.
- **Page switch:** When you leave the pilot seat, the deck jumps to the page
  “On Foot”. After an emote it jumps back (tap) or stays (hold). Wish of
  Autobrake, tap and hold as an idea of vonCurryWurst.
- **Pressing safely:** Dangerous keys such as ejecting want to be held; keys the
  game only fires when held are held by the deck as long as in the game. The
  deck also works while VerseKit is not running.
- **Profiles to download:** Every release carries the Stream Deck profiles as
  a ZIP with instructions, and the website has a page “Stream Deck” of its own
  with setup and frequent questions.
- **scmdb.net:** When connecting, VerseKit reports every blueprint scmdb.net
  does not know yet, the first time your whole stock. Wish of MindBurnt.

### Improved

- **Dogfight on MK.2, Neo and Mini:** “Lock Target” now comes first,
  “Missiles +” behind it. Also the helmet and the mining and salvage keys in
  the right places and clearer texts. Reported by vonCurryWurst.
- **My hangar › Hangar Extension:** Under “Or import a file”, one button each
  opens the Hangar Extension for Firefox, Chrome and Edge.
- **My Inventory › Stock scans:** When a scan reads nothing, VerseKit now says
  why (game not in front, pointer outside, no text recognition, no card at
  the pointer). With Windows scaling such as 150 % on a 4K screen the scan
  hits the right spot. Reported by SirHinkebein.
- **Beta update:** When a new beta is still uploading, a click on the update
  asks again instead of sending you to download it by hand.
- **Website:** All pictures show the state of 5.7.0, plus a picture of the
  Stream Deck.
- **Blueprint scan:** Asks less, for example for crossbows such as the
  Nighthunter.
- **Loading shown:** Writing and putting back a backup shows a bar “n of m
  files”; the assistant, the start of the RSI Launcher, overview tiles and
  profile pictures show that they are loading. Every bar tells screen readers
  what it counts.

### Fixed

- **Blueprints twice in translation:** The same blueprint under two translated
  names, for example mining lasers, stands there once again.
- **Data folder on a second drive:** When the drive was not ready at start,
  VerseKit switched to another folder and looked empty. Now it waits a moment
  and says which drive is missing. Moving the data folder takes the channel
  folders along, and “Restart now” restarts the whole program including the
  overlay.
- **My Inventory:** Ship components stood there twice, such as “MegaFlux” and
  “Mil/3/B MegaFlux”; existing doubles are put together. Scanned places such
  as “QV Logistics Station” are accepted when typed by hand too. Reported by
  Lord Cyberus [KRT].
- **Error sound while typing:** When the overlay shortcut brought the main
  window back, Windows beeped at every letter. Reported by Horthy [KRT].
- **Setup:** When Windows denied it the shortcuts or the entry under “Apps &
  Features”, it stopped. Now it goes on and says what is missing. Reported by
  Keendary [KRT].
- **Cargo:** MOLE with 32 SCU cargo and 96 SCU ore apart, 890 Jump with 388
  SCU, Retaliator and Aurora Mk II with cargo modules.
- **After the game and a patch:** The blueprint list waited five minutes after
  the game, “Insert again” up to two beside the overlay, and after a patch
  reading waited while the shader run of the game went on.
- **French:** The Veil had size 2.

## v5.6.4 - 2026-11-26

> A fix for everyone who sends their hangar to VerseKit from Opera GX or a
> similar browser.

### Fixed

- **Hangar link in Opera GX (error 405):** “Send to VerseKit” ended with
  error 405 in some browsers, and no ships arrived. The browser first asks
  whether it may send; VerseKit now answers that question and takes the
  ships. Under My hangar, a refused request now also names how the browser
  sent it. Reported by pr3d4t0r16.

## v5.6.3 - 2026-11-26

> A sell route for many goods, three new overlay shortcuts and an overlay that
> grows with your contracts. Plus a hang in My Inventory fixed and a faster start
> of the finances.

### New

- **Sell route for many goods:** Under Trade › Buy & Sell, the new view “Route”
  shows how to sell all chosen goods over a few stations for the most money:
  which station first, what where, with distance and revenue. If a station is
  full or you have sold already, one click works out the rest anew. Requested
  by ottpossum.
- **Three new shortcuts:** “Mining scanner on/off”, “Clear overlay” and
  “Teach a signature” stand under Settings › Overlay with the other shortcuts.
  They do the same as the eye, the eraser and the teach button in the overlay
  bar; the status line says what happened. Without your key they stay off.

### Improved

- **Contracts in the overlay without scrolling:** Running contracts read
  shorter. Contracts whose blueprints you already have all sit in one line; a
  click shows their objectives. The overlay grows with them, up to the edge of
  the screen, instead of you dragging it taller.
- **Finances start faster:** VerseKit keeps the rewards of contracts in a file
  in the data folder. From the second opening on, the page is there at once
  instead of after a few seconds.

### Fixed

- **My Inventory hung when confirming a scan:** Answering a question in the tab
  “Stock scans” froze the window. Now the booking comes first and the question
  goes afterwards; if the booking fails, the question stays. Long place names
  wrap only between words.
- **Empty overlay after a driver update:** When Windows loses the graphics,
  the overlay starts anew, up to three times, instead of staying empty.
- **No more title bar on the overlay:** The overlay no longer carries the
  Windows frame at all, not even for a moment.

## v5.6.2 - 2026-11-25

> A fix for everyone who drives VerseKit with the Stream Deck or another key
> program.

### Fixed

- **Title bar on the overlay:** Triggering anti-AFK or another shortcut from
  the Stream Deck briefly showed a Windows title bar over the overlay. The
  overlay now keeps its frame hidden when the active window changes too.

## v5.6.1 - 2026-11-25

> "Does the rock pay?" now shows in the game as well, and you choose which
> lasers fire. Also a better refinery scan, keys by your keyboard layout and a
> running indicator wherever VerseKit is at work.

### New

- **Keyboard shortcut for Anti-AFK:** Anti-AFK can now be switched on and off
  with a key, in the running game too, like a click on the button in the bar of
  the overlay. You set the key under Settings › Overlay beside the other
  shortcuts; without your key the shortcut stays off. The status line says
  "Anti-AFK: on" or "off". Requested by daheque16.
- **Update stage "Beta tester":** Under Info › Update & About, a personal beta
  code gets you unfinished features before everyone else. The beta files lie
  encrypted on GitHub; without a fitting code nothing is offered.

### Improved

- **Does the rock pay?: which lasers fire:** In the card under Mining ›
  Equipment every laser of the ship has a tick. Flying alone or as two, leave
  only the manned ones on; VerseKit keeps that per ship. The line names the
  lasers and the power instead of "throttle": "all 3 lasers, each at 65 %",
  "Helix II at 90 %" or "more lasers needed (with Helix II alone)".
- **Indicator while VerseKit works:** Where you started something, it now says
  that it runs. For the translation "from the game" the card shows that it waits
  for the game to close, what it loads and how far the catalog is. The same when
  importing an inventory, in the unit stock, when sending an error report and
  when searching for the game folder.
- **Bank:** The button "In the Basetool" in the requests opens only addresses
  of the Basetool.

### Fixed

- **Mouse pointer at the info bar:** Looking far up in the game showed the
  mouse pointer at the info bar, and the bar caught view and clicks. Like the
  overlay, it now passes everything through while the game hides the pointer,
  with the lock open too (Settings › Overlay).
- **Does the rock pay? in the game:** The line below the signature did not come,
  because the signature leaves once the rock is scanned. VerseKit now searches
  for the scan panel up to three minutes after the last signature and shows the
  line while the panel is in sight.
- **Try it with a thousands separator:** "150.000" was read as 150 kg.
- **Refinery scan:** On some screens VerseKit cut the material names on the
  left. Rows like Tungsten were then missing, and a yield of 98 could show as
  90. Where the readings see a 0 and an 8 in the same place, VerseKit now asks
  instead of guessing.
- **Controls by keyboard layout:** The Controls page showed keys as on a US
  keyboard (Y instead of Z on a German one), and binding took the sign instead
  of the key. Reported by SirHinkebein [KRT].

## v5.6.0 - 2026-11-23

> A new "Finances" page with an aUEC account and statement, a stock scan
> for My Inventory and a "Signature" tab in Mining. Plus "Does the rock pay?",
> a rearranged loadout, deposits at the Cartel Bank and a pin on every page.

### New

- **Finances as an aUEC account:** Under Trade › Finances VerseKit keeps your
  aUEC account with a balance and a statement with times. You can correct
  every entry; ship sales appear with the full amount. Contracts count with
  their total: fixed amounts plain, amounts estimated from scmdb with "ca.",
  quests without a blueprint likewise. Contracts where you pay in first (such
  as "Goods for the Getting") show as an expense marked "Stake (buy-in)".
  Right now 83 of 102 contracts have an amount.
- **Stock scan:** Under My Inventory › Stock scan VerseKit reads the
  cards at the storage terminal: ore line, digits and names of blueprints,
  components, armor and FPS weapons. What is read with certainty you book into
  My Inventory; what is unsure asks you.
- **Mining › Signature:** Your own digits have a tab of their own,
  "Signature". Digits unfold, the pictures show as cards, and "Remove
  duplicates" clears identical pictures. Suspicious digits show in yellow at
  the front. VerseKit rejects unusable patterns when you teach it. You delete
  your own digits one by one, and "Discard picture" always works.
- **Mining › Does the rock pay?:** After the scan VerseKit shows whether the
  rock can be broken open, which gas fits and what it is worth, using the
  equipment from your My hangar. The lines also appear in the overlay. Wish
  of Shockwaffel.
- **Missing game names:** On the "Game" page a list shows the names that are
  missing in the game: 105 gaps, 7 of them built by VerseKit itself, the rest
  deliberately left empty.
- **Cartel Bank: request a deposit:** Under Cartel Bank you request a deposit.
  If a request is rejected, "My requests" shows "rejected" and "Reason: ...".
- **Get a token at UEX:** Under Settings › UEX the button "Get a token at UEX"
  opens "My Apps" directly.
- **New answers in the FAQ:** The FAQ on the website has a key table, three
  new questions, the UEX token with a picture and the signature digits with a
  picture.

### Improved

- **My hangar › Loadout rearranged:** The loadout has areas and blocks per
  part, the origin shows as a badge beside it, and the grid fits all sizes.
  If a slot mixes origins it says "mixed". Fixed ore containers need only one
  line, mining is always green.
- **Mining › Refineries:** The refinery tiers now come from the game data of
  4.10.3, for example Ferron high and Kazen low.
- **Signature: "Next picture" with the game in front:** The key only records
  when Star Citizen is in front, and never a picture twice. If you open the
  overlay without values, it jumps to the "Signature" tab.
- **Settings › Overlay:** All key bindings are in one card, F8 and Shift+F8
  for the stock scan included.
- **A pin on every page:** Finances, Cartel Bank, Update & About, the
  organization pages and Signature can be pinned to the start page. The
  organization cards no longer show raw keys.
- **Blueprint list › Scans:** The picture of the question is larger and grows
  when you move the mouse over it. "SO Helix" no longer asks when three
  readings are equal.
- **Refinery scan:** The hint sits at the top centre and no longer in the
  photo. VerseKit compares instead of appending, and a finished order no
  longer appears twice in overlay and page.
- **Thanks page:** Bushwick4711 is spelled correctly.

### Fixed

- **Signature read speed and distance:** The signature mixed numbers up with
  speed, distance or ring counts. Now every number needs a location mark.
  Remembered pictures count correctly ("Remembered picture 1 of 3"), and
  discarding always works. Reported by Horthy.
- **Click on "Signature" in Mining:** The tab only said "Comes with the build
  of this page". Now it opens the page.
- **Overview froze:** The Finances card re-read everything on each visit and
  stopped the window for up to nine seconds. Now VerseKit remembers what it
  read, the overview opens in about a quarter of a second and the main window
  stays usable.
- **Language pack prefix "[CIV.S2.C]":** Names with this prefix were not
  recognised, 103 blueprints stayed unmatched. Now they are matched. Reported
  by ottpossum.
- **Refinery: order twice:** The same finished order was in the list twice
  (122 and 230 cSCU), and its state stayed "collect". Now it is there once
  with the right state.
- **Update check: a brief server hiccup:** When the update server did not
  answer in time once (e.g. HTTP 504), it stood as an error to report. Now it
  is only a note, and the next check catches up.

## v5.5.0 - 2026-11-21

> You now capture blueprints right at the crafting terminal: mouse on it, F10.
> Plus a sound of its own for each scan result, default keys on the F keys,
> backups per channel and by themselves, and "Changed game values" compares
> two saved states by itself.

### New

- **A sound of its own for each scan result:** The blueprint scan, the
  refinery scan and the game picture key now sound different for each result:
  a quiet click on the press, then "Captured", "Already there", "Question" or
  "Nothing recognised / error". Under Settings › Overlay › Sounds you can play
  each sound with its name. The line "Star Citizen is not in front" goes away
  by itself as soon as the game is in front again.
- **Flight log: finishing touches:** Long lines in the timeline now wrap
  instead of being cut off, at every text size and in both languages; the
  timeline stays smooth. The flight log can be pinned to the start page like
  the other pages. The words are sharper: "Blueprints received" and "Deaths
  (presumed)" read the same on the figure and on the switch. "Own jumps" counts
  only the jumps of your own ships.
- **Backups with user.cfg and character templates, per channel:** A backup now
  takes the controls, the game settings, the user.cfg and the character
  templates of every installed channel (LIVE, PTU) along. When you restore,
  profiles and templates come back on the first yes, the active bindings, the
  game settings and the user.cfg only on a second one. What is replaced gets a
  copy first, and your language lines in the user.cfg stay. Older backups are
  restored as before.
- **Preview before a restore:** Before the question you see how many files
  would be replaced, be new or stay the same, for the data folder and for each
  channel. On request the list shows every changed file.
- **Automatic backups:** VerseKit makes a backup by itself at the first start
  of the day and after every end of the game. On the page "Backup & reset" you
  switch each of them off and set how many backups stay (1 to 50, 10 by
  default). The newest always stays. A button opens the folder of the
  automatic backups to restore one.
- **Graphics and field of view per installation:** With LIVE and PTU
  installed, you choose at the top of the "Graphics" and "Field of view"
  pages which installation you see and change. Files are only written while
  the game is closed, with a copy of the file beside it. The renderer still
  applies to the version started last.
- **Write resolution and field of view into the game:** On the "Field of
  view" page you enter width, height and the field of view as the game menu
  shows it. VerseKit converts it to the vertical value that is stored, makes
  a copy of the settings file first and never writes while the game runs.
  "Use the neutral value" fills in the angle that suits your screen.
- **Window per start program:** Each start program can open minimized,
  maximized or without a window. On Windows this applies to programs that
  follow the window request of their start, most do.
- **Rename languages:** In the translation list you give each language an
  own name, for example "Deutsch (Crew)". Leaving it empty brings back the
  usual name. Nothing is written into the game by this.
- **Statistics as a report:** Besides saving a file, the statistics can be
  saved as one HTML page to read, print or pass on, with figures, heat map
  and sessions. It holds no player name and loads nothing from the network.
- **Capture blueprints at the crafting terminal:** When a blueprint is missing
  from your list, rest the mouse on it at the crafting terminal until its name
  shows beside it and press F10. VerseKit reads the name, compares it
  with the blueprint list and marks it as owned. For a moment the middle of
  the screen says "Blueprint captured", "Already captured" or "No blueprint
  recognised", with a sound. Anything not read with certainty is not marked:
  the "Scans" tab of the blueprint list then shows a question as a table row,
  with the time, the text read and a picture of the name, and you choose which
  one it was; "Discard all" clears them. The tab shows how many questions are
  open. Below stand the last scans with what came of them and their time; a
  click looks for the blueprint in the list. The key is under Settings ›
  Overlay. Windows only. Thanks to Luftwerft and Choopa for the tips.
- **Usage counts the chosen translation:** The daily report now also names
  which translation is chosen for LIVE, only as its source (such as "Dymerz
  German"), never an own address. That way I can see which translations are
  used. Switch it off in the settings as before.
- **New default keys on the F keys:** On foot the F keys are free in the
  game, so for new users the shortcuts now lie there: overlay Alt+F12,
  refinery scan F9, blueprint scan F10, handle search Alt+F8, game picture
  Alt+F10, main window Alt+F11. If you already use VerseKit, you keep your
  current keys; change them under Settings › Overlay.
- **In-game notice after the refinery scan:** After reading the refinery
  terminal by shortcut, the middle of the screen briefly says what came of it:
  "Refinery captured" with the number of materials, "Already captured" when
  the job was in the list already, "Unsure" with the number of values you
  should check, or "No refinery job recognised", with a short sound. While it
  reads, the screen says "Reading the refinery …". My Inventory then opens with
  what was read, only when something was read.
- **In-game notice after the game picture:** The key for the game picture says
  in the middle of the screen "Game picture taken" or why it did not work.
- **Copy settings to other channels:** On the "Game" page you take graphics,
  controls and your user.cfg from one channel to another, for example from
  LIVE to the PTU. You choose source and target, tick what goes along and
  confirm a question. What is replaced in the target gets a copy beside it
  first, and the language lines of the target stay. This only works while the
  game is closed, and afterwards you see what was copied.
- **Routes: choose a destination:** Once you have a start there is a field
  "Where to?". With a destination VerseKit shows the trips straight from A to
  B, plus ways with a stop on the way as soon as there are any (from two
  trips). A button swaps start and destination. Without a destination
  everything stays as before. Requested by oGundalf.
- **Own patch comparison:** On the "Changed game values" page, VerseKit
  compares two game states itself. After every patch it saves the state in
  the background, the last four per channel, 64 MB at most in total. You pick
  two states and see what changed. Each line says in how many entries the
  change appears, with up to three examples. A filter shows only one kind of
  change: Value, Text, Shape, New or Gone.
- **Figures and reputation scales:** For each area it shows how many entries
  were there before and after, and how many are new, gone or changed.
  Rebuilt reputation scales stand next to them.
- **"Gaps" card:** It shows where VerseKit no longer finds or can no longer
  read something after the patch. The gaps come in three classes: breaks,
  looks different, new or changed.
- **Texts are only counted:** The comparison counts changed texts in English
  and German, but does not show them.
- **Test channels:** Their comparisons stay local, are not exported and are
  hidden in streamer mode.
- **Your own UEX token (optional):** Under Settings → General → Requests to UEX you
  can enter your own token from uexcorp.space (My Apps → create an application →
  copy the bearer token). VerseKit then asks for prices, shops and ships in
  your name. The token stays in your computer's secret store and is never shown. If
  UEX refuses it, the setting tells you and everything keeps running without
  it. Without a token nothing changes.
- **All Luftwerft languages, new ones by themselves:** VerseKit reads the
  language list of the SC Launch Configurator (Ammax, Choopa) and shows every
  language named there under "Translation", for LIVE and PTU. New:
  Português (Brasil). When Luftwerft adds a language, it appears without a new
  VerseKit version. If a chosen language leaves the list, it stays chosen and
  the page says so. Without a network the known languages stand. The two
  Portuguese sources of Luftwerft are now named PT and BR, the one of Dymerz BR.

### Improved

- **Routes read top to bottom:** Every route is a card. A line on top shows
  profit, start money, distance and number of runs, below it a small table with
  one row per station (place, buy, amount, sell, profit of that leg). "Direct"
  now shows the profit too. The button groups have headings, and the buttons
  read "2 runs" instead of "2 stops". Units such as SCU and Gm and the stock
  are explained on hover, and old prices warn with "Outdated".
- **Reputation without a known amount is now shown:** When a contract gives
  reputation but the game data do not state the amount, the reputation still
  appears in the contract list and in the contract text, marked "amount
  unknown". It no longer silently drops out. Where the data keep the amount
  elsewhere, VerseKit reads it there.
- **Thanks page:** The SC Launch Configurator entry now also thanks for the
  tips for building the blueprint scan and improving the refinery scan.
- **Merged materials and ship types in the Basetool:** When the Basetool merges
  two entries, VerseKit follows. Your stock row takes the new name and joins an
  existing row of the same lot; linked ships stay linked. No second row and no
  second ship appear.
- **Materials the Basetool no longer lists:** When a material can no longer be
  booked in there, VerseKit stops sending the addition again and again and says
  so at the row. Booking out and moving still work.
- **Progress while the catalogue is built:** After a patch VerseKit rebuilds
  the blueprint catalogue from the game data, and that takes a few minutes.
  Now you see that it is working: a bar, the percent, "step 4 of 9" with the
  name of the step, and the time. It shows in the foot bar of the main
  window, in the blueprint list and in the overlay at its start. When
  VerseKit only waits for the game to close, it says so and shows no bar.
  When the catalogue is ready, a line tells how many blueprints it holds;
  when the build fails, that is told too. Reported by moRy [KRT]
- **Refineries as a tab of mining:** The table of the refineries is now a tab
  of the "Mining" page, like "What to farm" in crafting. Switch between
  "Mining" and "Refineries" at the top; the page remembers the tab. "Compare
  all refineries" below an ore opens the tab, and pinned tiles and a chosen
  start page lead there as before.
- **Refinery scan recognises misread material names:** When the text
  recognition reads a digit for a letter in a name, or "rn" for "m"
  ("C0RUNDURN", "lR0N"), VerseKit compares a second time with those mix-ups
  evened out. It takes a material only when it is then at most 15 % off and
  clearly ahead of the next one; otherwise VerseKit leaves the row out instead
  of guessing.

### Fixed

- **Item tags in every translation:** When VerseKit did not know a word of the
  description (such as Dutch "Grootte"), part of the tag was missing,
  "(Ind/1/B)" became "(Ind/-/B)". Items whose name the translation lacks (with
  Dymerz, for example radars) got none at all. Now the English original fills
  every gap. Checked with German, English, Dutch, French, Italian, Portuguese,
  Spanish, Turkish and Bavarian.
- **Translation, test channels:** When PTU follows the translation of LIVE, it
  now says why language and source are grey there. When the translation of
  LIVE does not exist for the test channel, the card says so instead of
  silently staying with the old language.
- **Notice boxes cut their text:** Long notices, such as "Good to know" on the
  Translation page, now wrap.
- **Refinery scan read only the place:** When the column heads were small or
  misread, VerseKit did not find the table and read only "Levski". Now it
  finds the table by garbled heads too. Thanks to J00ker for the report with a
  picture.
- **My Hangar: messages disappeared:** After the first import the "Add" part
  folded, and the messages went with it, failures like "not saved" too. Now
  they stand above the list, the part stays as you leave it, and "Remove" says
  what was removed.
- **The farm tile of the overview counted too little:** It only counted the
  items noted in "Crafting", while the "What to farm" page also counts the
  parts on "build" of the ships in the hangar and on the wish list. Now both
  show the same.
- **Flight log: the last session played was missing:** After the game was
  closed, the flight log showed the last session only once the "Contracts"
  page had been open. It now reads the logs itself when opened and on every
  refresh, the current `Game.log` included.
- **Anti-AFK wrongly said "administrator":** When a key press did not come
  back at once, anti-AFK switched off and advised starting VerseKit as
  administrator, even when the game did not run that way. Now the key press
  gets a second chance, and anti-AFK keeps running when Windows saw the input.
  The administrator hint only shows when the game really runs as
  administrator; otherwise a message of its own says that the key press did
  not arrive. The reason is in the error report.
- **Stock stuck on an old material id:** When the Basetool no longer knew a
  material under its old id after a merge, it refused the booking at every
  sync. Now VerseKit asks again and books to the new material as soon as the
  Basetool maps it.
- **"Writing …" got stuck:** While the game still ran or had only just been
  closed, VerseKit kept the game's language file locked while it waited for
  the game data in the background. "Write names to the game" and "Insert
  again" then waited for minutes or until a restart. Now the language file
  stays free while VerseKit waits. Should something still hold it too long,
  the error report names which part of VerseKit it is and since when.
- **A string of beeps:** When a game update made many items craftable at
  once, the overlay beeped for each of them. Now there is one sound for all of
  them, and a loud one only when an item from the watchlist is among them
  (Reported by Horthy).
- **"Newly craftable" without a game update:** When VerseKit rebuilt the
  catalog for the same game version, it reported some items as newly
  craftable although nothing had changed in the game. Now it reports only
  after a real game update.
- **Refinery values in the error report:** When VerseKit could not read all
  nine processing methods from the game data, the error report said so
  several times in a row. Now it says so once, together with the line that
  could not be read. The mining page keeps using its own table in that case,
  as before (Reported by Horthy).
- **PTU did not follow with "Same as LIVE":** If you had never flipped the
  "Same as LIVE" switch yourself, it showed on, but only while PTU and LIVE
  had the same translation. When you changed LIVE, to English for example, the
  PTU stayed on the old language. Now VerseKit notes which channels follow
  before the change, and the PTU follows.
- **Basetool: "access denied" on the sign-in key:** When the overlay and the
  main window read or wrote the stored key at the same moment, Windows could
  deny one of them access, and the connection reported an error. Now each
  window writes through a temporary file of its own and tries again briefly
  while the other one holds the file.
- **Tags like "(Mil/3/B)" in every game language:** VerseKit read size, grade
  and class only from German and English descriptions. In French and other
  languages the tags behind the names were missing. Now it also understands
  the French details, and where a language is unknown, it takes the tag from
  the game's English original. In English many weapons got the size of their
  magazine or battery, like "(Bal/45/-)"; now they show only "(Bal)", as in
  German.

## v5.4.2 - 2026-11-18

> A follow-up to 5.4.1: own ship names get their name field back in the
> hangar, ships no longer land twice in the Basetool, and "Report error"
> counts only real errors.

### Fixed

- **Own ship names, field missing in the hangar:** For ships with an own
  name, "My hangar" showed "Not found in the language file" instead of the
  name field. VerseKit no longer remembered the factory name after the
  translation was loaded again, and took the own name for it. Now it takes
  the factory name from the game data in that case and remembers it again.
  Your names stay, in the game and in VerseKit.
- **Ships twice in the Basetool:** When the maker of a ship came in later,
  for example through an import, the sync made the ship a second time in the
  Basetool. Now every ship keeps its identifier and stays one entry.
- **"Report error" counted errors that were none:** While the update check
  waited for the hourly limit of GitHub, each wait counted as an error and
  the button showed for example "(10)". Waiting is now a note, not an error.
  Reported by Morkhan

## v5.4.1 - 2026-11-16

> A follow-up to 5.4.0: the overlay starts at once, also when you start the
> game right after the update. And contracts of the same name now count one
> by one.

### Fixed

- **Overlay stayed at “Starting …”:** 5.4 builds the blueprint catalog once
  more after the update and reads the game data for it, but never while the
  game runs. When the game ran already, the overlay waited for that build and
  stayed empty until the game was closed again. Now it takes the last catalog
  at once, and the build follows when the game is closed. The same goes for
  the pages that fetch the catalog when they open.
- **Two contracts of the same name:** The game lets the same contract run
  twice, for example once accepted and once shared. The bar in the overlay
  counted both as one, and when one failed, the other went too. Now such a
  contract stands once in the bar with “2×” in front, the header counts both,
  and an end only hits its own contract. The contract log and the statistics
  keep both.

## v5.4.0 - 2026-11-16

> VerseKit connects to your org's panel and shows its stock, blueprints and
> orders next to your own. The flight log comes with
> it, and it is called VerseKit everywhere now, program file and data folder
> included. Coming from 4.12, start VerseKit once after the update from the
> shortcut in the Start menu or on the desktop.

### New

- **Flight log:** A new page under "Statistics". For every session the
  flight log writes down what happened and in which order: game start and
  end, changes of place, targets chosen, own quantum jumps, changes of
  server, lost connections, injuries and deaths, plus your contracts and the
  blueprints they brought. You choose a session, switch kinds of events on
  and off and search the timeline. Deaths are presumed: the game writes no
  line of its own for them, VerseKit recognises them by the body that stays
  behind. A jump counts only if it was made in your own ship; as a passenger
  it is missing. The flight log stays on your computer and sends nothing.
  If you want to hand a flight on, you export it yourself as text or JSON
  (clipboard or file, with a preview). The export holds only the time (UTC),
  kind, place names, ship class, contract title, result and blueprint names,
  never shard, handle or numbers.
- **Planned parts in Crafting:** Below the fabricator jobs stands a folded
  card "Planned" with everything you plan: the farm notes and the parts of
  the ships in the hangar and on the wish list, grouped by where they come
  from. You change the notes right there (less, more, strike, with undo); the
  parts of the ships belong to the hangar and are only read, a link leads
  there. Below it stands what material is still missing, and a button to
  "What to farm". In the list every part shows how often you planned
  it already ("◆ 3×", with the share of the ships on hover), the switch
  "Planned" shows only those parts, and the part itself has a row "Planned"
  to change the count. VerseKit remembers whether the card is open or folded.
  (Wish of Aeternitas26)
- **Connect org:** Under Settings › Connect org, VerseKit connects to your
  org's panel through the open org standard (versekit-org v1). Enter the
  address, confirm the code in the org's browser page and choose yourself
  which rights VerseKit gets; check and end the connection. Without a
  connection nothing of it shows.
- **Your org's data in VerseKit:** Under Settings › Connect org you switch on,
  per org and area (off from the start), what VerseKit shows: the org's
  stock, blueprints and orders, as far as you gave the right on the panel.
  The stock stands on the new page "Org stock" (search, filters, total per
  good) and next to your materials in Crafting and "What I need to farm"; it
  never changes your numbers. In the blueprint list a badge shows how many
  members have a blueprint (with a filter and the names in the open row),
  and Crafting says it where a blueprint is missing. The new page "Org
  orders" shows the orders with their progress and books a delivery on
  request, at most once, even if you click again after a network error.
  Sharing never happens by itself: "Share stock" and "Share my blueprints"
  first show on a card what goes out and what does not (prices, stolen goods,
  names VerseKit does not know for sure, starting blueprints), and the org
  replaces with it what it has of you. "Stop sharing" deletes it there. The
  org's data stay in memory only; with `VERSEKIT_NO_NET` VerseKit asks no org
  (except a test server on your own computer).
- **For orgs:** a description of the standard to build into your own panel,
  a ready org server to host yourself (own version line from 1.0.0, with an
  administration for the org's leadership) and the checking tool
  versekit-orgcheck.
- **Own patch comparison (groundwork):** After every rebuild of the game data
  VerseKit keeps the state of its lists (blueprints, contracts, recipes, items,
  ships, parts, reputation), up to four per game channel and 64 MB together,
  on your computer only. After the next patch it compares the new state with
  the one before and files the changes under "Changed game values", in the form
  the page already knows: old and new for each value. A change that hits many
  entries alike is shown as one row with a count. The first state only lays the
  groundwork; the comparison shows with the next patch. The states do not go
  into the backup, the error reports or the exports. A view of its own with
  figures and warnings follows.

### Improved

- **My Stock, keyboard:** After a booking the cursor goes back to the first
  field ("Goods", "Material" or "Item"). Tab goes from the amount straight to
  the quality; the SCU/cSCU switch comes after it and stays reachable with the
  mouse. The X in the fields is no longer a stop of the Tab key; a field is
  emptied from the keyboard with Ctrl+A and Delete.
- **Buy & Sell, the amount calculates:** The amount field when selling
  calculates like My Stock: "4.5" is the amount, "30+2" is worked out, "+8" and
  "-2" book onto the amount that lies in My Stock. Enter replaces the sum with
  its result. This holds for SCU, cSCU and pieces; for pieces the result stays
  whole and the page says so.
- **Refinery scan reads more surely:** VerseKit now brings the digits of the
  terminal font along. New players do not have to teach them first for the
  slashed zero 0 to be told from the 8; what you teach yourself comes first.
  Cells in which the recognition found no number at all (often the yield) are
  now read again at their place with these digits instead of staying empty. On
  a test set of 35 jobs, with the digits learned each time from the other
  jobs, 207 instead of 190 of 268 lines are fully right, and 126 instead of
  110 of the 147 bookable ones; fields read wrong go from 13 to 10. The numbers
  hold for this set and the font of the game, not for every screen.
- **Places of the raw materials from the game data:** Where a raw material
  lies, VerseKit now reads from the game data of your installation (moons,
  planets and the points of the asteroid fields), no longer only from
  scmdb.net. The Farm and Mining pages show the same places. The Farm page
  says in small print where they come from and names raw materials with no
  known place instead of showing nothing. At the Lagrange points the game
  knows more points than scmdb.net. It is read once after each patch in the
  background, while the game is closed; without game data scmdb.net stays the
  source.
- **"What to farm" slimmer:** The card "Planned" now stands in
  Crafting; the farm page shows in its head how many parts are planned (the
  same number as the card) and has a button "To Crafting". The parts of your
  ships were in the sum already but not in the list; now both are the same
  calculation.
- **Quicker between related pages:** On the blueprint list a button leads to
  the progress, and one leads back to the list from there. In Crafting the
  card "Planned" has a button to the farm page.
- **Blueprint detection without a page of its own:** The page "Blueprint
  detection" is gone, and nothing of it is lost. The card "Detected message"
  now stands in Settings › General below the cards for the account and foreign
  blueprints. "Refresh catalogue" stays on the blueprint list, and the button
  "Detection in settings" leads from there to the settings. A pinned card or
  start page that pointed to the old page opens Settings › General.
- **"Build now":** The field next to "Build" in Crafting is now called
  "Build now". The number in it counts for building and for planning alike.
- **Type the quality as a number:** In My Hangar › Equipment & cart, every
  quality slider of a built part now has an input field to its right. Type a
  number from 0 to 1000 (for example a round 750) and confirm with Enter or
  leave the field; the slider and the number always show the same value.
  Anything but a number from 0 to 1000 is not taken and the field goes back to
  the old value; Escape throws the input away. (Suggested by Aeternitas26)
- **Contract region without scmdb too:** The "# Region" line in the contract
  notes now also comes from the game data for contracts that no offering place
  fixes (for example the Wikelo contracts). For this VerseKit reads the
  location queries of the contracts and names the systems and planets they
  lead to; the destinations therefore show in the region as well. The region
  is there without internet too, scmdb.net only adds what the game data do
  not give. The catalog rebuilds once after the update.
- **VerseKit everywhere:** The program file is now called `VerseKit.exe`
  (before `SC-BP-Watcher.exe`). The installer closes both, replaces the old
  file and points the start with Windows to the new one. The data folder under
  "Documents" is now called `VerseKit`; VerseKit renames it only when that is
  safe (same drive, not in OneDrive, the new name is free, the settings can be
  read), otherwise it keeps its old name and VerseKit says so. No data is ever
  lost. After the move, version 5.2 or earlier no longer finds the folder. The
  name is now also written as one word, without a hyphen, everywhere in texts,
  guides and on the website; the line "formerly SC BP Watcher" is gone. New
  backups are called `VerseKit-Sicherung-…`; older ones named
  `Verse-Kit-Sicherung-…` are still recognised and restored, and keep their
  names.
- **Set up once more:** Windows remembers the path of the program file. If you
  pinned it to the taskbar or set up a firewall rule, an antivirus exclusion
  or controlled folder access for it, set that up once more for
  `VerseKit.exe`. SmartScreen does not know the new file name yet and may ask
  once.
- **Environment variables with `VERSEKIT_`:** Variables for your own tests now
  begin with `VERSEKIT_`, for example `VERSEKIT_NO_NET`. The old names still
  work as long as the new one is not set.
- **Uninstall:** It removes your data under every name VerseKit has ever had.

### Fixed

- **My Stock, entering goods:** The entry by hand now knows every good of the
  catalog, also those without a buy price such as "Recycled Material
  Composite" or "Scrap" (Reported by Horthy, Freilanze). The abbreviation
  "RMC" finds the good by the first letters of its words; this holds for every
  suggestion field, from three letters on.
- **Blueprint list stayed empty when one channel folder points to another:**
  If a channel folder (for example HOTFIX) is a link to the folder of another
  (LIVE), both now count as one channel, LIVE first. VerseKit also recognises
  the same game file when its path is written differently (case, slashes); so
  the catalog built last stands in while the game runs or the launcher
  patches, and the list is not left empty. While the build waits, the page now
  says what for (the end of the game, or the launcher), and your collected
  blueprints show by name as "not in the catalog". The contract monitor looks
  once more for the folder with the Game.log when there is none at the start.
  (Reported by Kuehlwagen [KRT] and Katscheng)
- **Stock sync with the Basetool, moving a lot:** The Basetool holds back
  changes in which a lot goes to 0 unless the same material is added in the
  same set. When a stock moved to another place, the reduction and the
  addition could land in different sets, and the reduction stayed held back.
  All lots of one material now go out in the same set, and a set is only cut
  between two materials.
- **Refinery scan, quantity instead of yield:** When one reading missed the
  head of the column "quantity", the yield got the numbers of the quantity.
  The column is now completed from the heads of the other readings.
- **Buy & Sell:** The amount field when selling no longer cuts the amount to
  whole SCU. "0.1" counts as a tenth of an SCU, and with cSCU set in Mein Lager
  as a hundredth per cSCU. Piece goods (Saldynium, for example) are typed in
  pieces, the field says "pcs", and the sum works out price per SCU times the
  size of a piece times pieces. When the size of a piece is not known, the
  amount stands in pieces, proceeds and sum are missing, and the page says so.
- **Update check:** Releases of the org server never count as an update of
  VerseKit.
- **Contract log and Statistics › Contracts:** Long contract titles wrap into
  several lines instead of being cut off with "…".
- **My stock:** The "Sale" badge no longer reaches over the edge, and long names
  such as "Construction Materials" are shown whole; where there is not enough
  room for that, the list shows the compact view.
- **Test channels under a non-disclosure agreement are no longer touched:**
  VerseKit no longer recognises, reads or writes the test channels whose
  content is under a non-disclosure agreement; they are missing from the
  lists and choices as well. What earlier versions wrote there is taken back
  once at the first start: the contract notes, the replaced text file (from
  the copy VerseKit made before it first replaced it), the language line in
  the user.cfg and the own data of those channels. PTU stays as it was.
- **Data folder: the pointer is the same everywhere:** When you choose
  another data folder, move it, or VerseKit renames it to "VerseKit", it
  writes the pointer to it at every place a version looks for it, older
  versions included. If you start an older version afterwards, it finds your
  data instead of making an empty folder.
- **Data folder not found:** When the pointer names a folder that is not there
  (a disconnected drive, for example), VerseKit no longer makes an empty
  folder in its place. It looks for folders with your data at the known
  places: if it finds exactly one, it takes it; otherwise it says "Data
  folder not found" and names what it found.
- **The warning "Fewer blueprints than usual" holds after the update:** The
  mark of the highest count moves along when the pointer moves to its new
  place.
- **A backup at every change of version:** When a different version runs than
  at the last start (an older one too), VerseKit makes a backup before it
  renames or moves anything. If the backup before an update fails, VerseKit
  says so and asks whether to update anyway; without an answer there is no
  update.

## v5.3.7 - 2026-11-16

> A follow-up to 5.3.5: the overlay itself now stays in its place on Linux
> with KDE as well.

### Fixed

- **Overlay place (Linux, KDE):** After the start the overlay did not stand
  in the chosen corner under KDE but where KDE had put it, and VerseKit even
  remembered that place. VerseKit now puts the overlay straight back in its
  place, as it does for the info bar since 5.3.5 (Reported by Rhino).

## v5.3.6 - 2026-11-16

> A follow-up to 5.3.5: you can now type into the search field of the info
> bar on Linux with KDE as well.

### Fixed

- **Info bar search field (Linux, KDE):** The search field took no input
  under KDE because KDE gave the keyboard straight back to the game.
  VerseKit now asks KDE to activate the bar for typing and hands the
  activation back to the game afterwards (Reported by rurudotorg).

## v5.3.5 - 2026-11-16

> A small follow-up to 5.3.4: the info bar over the game stays where you drag
> it, also on Linux with KDE.

### Fixed

- **Info bar jumps back (Linux, KDE):** KDE put the bar back in the middle,
  at two thirds of the screen height and right in your view, every time its
  width changed. VerseKit now puts it straight back where you dragged it
  (Reported by rurudotorg).
- **Info bar on screens with different scaling (Windows):** The bar only got
  part of the way while dragged. VerseKit now works out its position with the
  scaling of the screen it stands on.

## v5.3.4 - 2026-11-14

> A small follow-up to 5.3.3: several ships of the same type in the hangar
> are counted one by one, and VerseKit copes better with briefly locked files
> and a Game.log that cannot be read at first.

### Fixed

- **Several ships of one type in the hangar:** Two Skylarks (one on its own,
  one in the Centaurus pack) showed as one card. The card now says "2×" and
  lists each ship with where it came from and its insurance; every import
  counts the ships anew, also switching between JSON and CSV. Loadout and
  Basetool stay per type. The hangar file has a new format for this; the old
  file is kept beside it as `hangar.bak.json` first (Reported by Aeternitas26).
- **A missing scmdb file is no longer an error:** When scmdb has no file for a
  new build yet, it is only a note in the log while the own catalog from the
  Data.p4k stands.
- **The overlay reads the running Game.log again later:** If the first read at
  the start fails, the watcher tries again every 10 seconds instead of going on
  without a shard and contracts.
- **Sync with a briefly locked file:** When another program holds the target
  file open for a moment, VerseKit waits up to 4 seconds with growing pauses
  before reporting an error; the file is never lost.

## v5.3.3 - 2026-11-14

> Collects your reports of the last days and gets VerseKit ready for the next
> big patch: contract details come entirely from your own game data, the
> overlay no longer loses the shard, and the joystick order can be fixed with
> one click.

### New

- **Correct the joystick order:** VerseKit remembers which stick has which
  number and tells you at start when the game has swapped them. Under
  Controls a preview shows which bindings move; one click puts them back on
  the right stick. VerseKit makes a backup first, and undo works within the
  same session. While the game runs VerseKit changes nothing, and identical
  sticks are never guessed.
- **Mining scanner on Linux:** On Linux with X11 (XWayland too) the mining
  scanner now reads the signature; the reading shows in the overlay. The
  refinery does not read along on Linux yet.

### Improved

- **No Basetool leftovers without a connection:** Without a connection
  VerseKit no longer shows Basetool switches and hints: the "Cartel Bank"
  switch in the overlay, "Sync now" in the menu filter, the place
  requirement in My Inventory and the Basetool line in the "Services" tile.
  Saved switches stay as they are.
- **Cartel Bank balances in the overlay can be switched off:** The overlay
  always showed the accounts of the Cartel Bank. Now there is a switch of its
  own under Overlay › Shown in the overlay › “Cartel Bank”, off by default.
  The line with the open requests, the line of the queue and the notice of
  new entries in it are not affected. If you want the balances in the
  overlay, switch them on there.
- **Importing the collection from Lexicore:** The backup ("Backup
  exportieren") and the file `owned\LIVE.json` of Lexicore can now be
  imported. Blueprints VerseKit does not know are added and marked; where the
  backup records a date, VerseKit takes it over.
- **Contract details without internet too:** After a patch, the contract
  details in the game text stay complete, even without internet: reputation,
  cooldowns and terms follow the game version from the game data instead of
  UEX.
- **Game folder from the RSI Launcher:** VerseKit recognises the
  installation the launcher really starts, even after a fresh install without
  a Game.log. If the game folder set differs, VerseKit offers it with one
  click; it only switches by itself when none is set yet.
- **Contract details from the own game data:** contract titles of the
  contractors, regions, ranks and the blueprint and crafting notes now come
  from the Data.p4k instead of scmdb. Where the game data give a blueprint only
  during the contract instead of at its completion, the title shows “[BP]?”.

### Fixed

- **The overlay no longer loses the shard:** When the overlay showed "No
  shard" although the game was on a shard, it only came back with the next
  join. VerseKit now picks it up again from the running Game.log: on "Read
  everything again", after the game detection dropped out briefly, and when
  a new Game.log begins that is longer than the old one.
- **Hangar import, Shiv:** The CSV of the Hangar Extension now knows Grey's
  Market: the ship is called "Shiv" there as in the JSON instead of "Grey's
  Shiv", and importing one file after the other no longer removes it and
  adds it again (Reported by Aeternitas26).
- **Contractor:** A contractor with a placeholder is filled like the title;
  where a placeholder is left or there is no text, no contractor is shown
  instead of the raw text.
- **Ship cargo with a device grid:** A small cargo grid on a device port made
  the cargo of a ship disappear. Now only the cargo of the holds counts, and
  the value stays.
- **Test channels such as PTU:** The contract notes in the text file of a test
  channel now come from the game data of that channel instead of those of the
  main channel. If a channel has no data of its own, VerseKit writes no notes
  there and says so in the log.
- **Tray menu:** The menu of the notification-area icon takes its choice only
  from the open menu, no longer from messages of other programs.
- **Languages for own text sources:** The list of game languages now comes
  from the game data instead of a fixed list: with Traditional Chinese and
  Latin American Spanish, without Polish and Turkish, which the game no
  longer has since 4.10.3.
- **Fuel nozzles in the collection:** Blueprints stored as "@Nozzle_…_Name"
  get their name (e.g. "Marlin") when the collection is loaded; newly found
  ones are entered under their name right away.
- **Ship slots (erkul):** A ship variant (e.g. Zeus Mk II MR) no longer gets
  the slots of another variant of the same family (Zeus ES); where there is
  no data for the variant, it stays without.

- **Updates without error entries:** The backup before an update stopped
  when the catalog was being rebuilt at that moment ("another process has
  locked a portion of the file"). It now skips lock files and writes the
  rest. The first start after an update no longer reports "access denied"
  while the setup file is still running for a moment; it is removed at a
  later start. (Reported by Karasimsek)
- **Crash note even without the version file:** When VerseKit could not
  write its version file during a crash, the next start showed no note. Now
  it does.
- **"Newly craftable" kept coming back:** The overlay announced the same
  blueprint again after every restart. What was announced now stays known.
- **Signature scan paused with the game in front:** Briefly shown windows
  such as the overlay, the tray or a Windows notification no longer stop
  the scan. (Reported by MindBurnt)
- **Backup without game data caches:** The two caches of the game data no
  longer go into the backup; VerseKit rebuilds them itself.
- **Data folder that cannot be written:** When VerseKit cannot store the
  game data it read, it no longer reads the Data.p4k again on every page
  and reports the error once.
- **Switching on a shortcut:** When the default key is already taken by
  another shortcut, the switch no longer jumps back; VerseKit takes a free
  spare key.
- **Ship cargo with pods:** Prospector, Golem and MOLE count their pods.
  Ships without a cargo figure in the game data (135c, Nomad) no longer
  show a cargo line instead of "0 SCU".
- **Broken setup file:** A damaged installer no longer opens a Windows
  error window during the update.
- **Crafting "Name A to Z":** The list sorted by size first and only then by
  name. Now "Name A to Z" goes by the name alone; the old order is called
  "Size, then name" and stays the default. Reported by Aeternitas26
- **Fabricator line in Crafting:** "2 in progress, 4 waiting, 10 in the
  history" read like your own jobs. The line now says what the fabricator
  holds at most. Reported by Aeternitas26
- **What to farm:** When a material stands more than once, each row now
  names its minimum quality ("Q 500+"). Suggested by Aeternitas26

## v5.3.2 - 2026-11-13

> 5.3.1 only brought the contract notes back once VerseKit built its
> blueprint list again. With 5.3.2 that happens by itself after the update.

### Fixed

- **Contract notes after the update to 5.3.1:** Whoever had built the
  blueprint list after patch 4.10.3 kept it, and the contract texts stayed
  without notes, also with "Insert again". Now VerseKit builds the list
  once more after the update, and the notes are back on the contracts from
  the next game start. Reported by Karasimsek

## v5.3.1 - 2026-11-13

> Since patch 4.10.3 the VerseKit notes were missing from the contract texts
> in the game. With 5.3.1 they are back, and the blueprint list follows a
> patch without a restart.

### Fixed

- **Blueprint list after a patch:** If VerseKit was running during a patch,
  the blueprint list in the main window stayed on the old state until
  VerseKit was restarted, and "new in game" showed nothing. VerseKit also
  read the game data while the launcher was still writing them, and named
  the new state after an older branch of the game data ("4.10.0" instead of
  "4.10.3"), so scmdb.net found nothing for it. Now VerseKit waits with the
  reading until the launcher is done, the open list takes the new catalog
  over by itself, and the state is named as in the launcher. What VerseKit
  had already found new under the old name now counts for the right patch.
- **Places of contracts without data from scmdb.net:** If scmdb.net did not
  know a contract, "Available in" showed for example "Nyx,
  ＠generic_locations_blank, Nyx I, Nyx II": the system stood in the list as
  a place, and a place the game leaves without a name on purpose appeared
  as a raw text key. Now VerseKit reads the system from the game data and
  puts it in front ("Nyx: Nyx I, Nyx II, Nyx III"), and places without a
  name are left out.
- **No notes on contracts after the patch:** When the data of scmdb.net
  for the catalog were missing, as after the patch to 4.10.3, VerseKit
  wrote blueprints, reputation or cooldown on not a single contract, also
  not with "Insert again". The items got their notes. Which lines of the
  game texts belong to a contract came from scmdb.net alone. Now VerseKit
  reads that from the game data, and the contract notes are in the game
  also without scmdb.net. Reported by Karasimsek
- **scmdb.net: "expected value at line 1 column 1":** When VerseKit asked
  scmdb.net for a file it does not have, scmdb.net answered with its start
  page instead of "not found", and the error report showed this puzzling
  message. Now such an answer counts as "file not there", as with the
  mirror of scmdb.net.
- **Ship values on hover and slots in the hangar are right again:** The
  Constellation Mk IV Andromeda, the Constellation Mk IV Aquila and the
  Aurora Mk I showed the values and slots of another ship, the Andromeda
  those of the Aegis Idris-M (1,326 SCU cargo, 243 × 127 × 57.5 m, 110 m/s
  SCM). The search by the word parts of the name took the Idris for the
  Andromeda, since `m` starts `Mk` and `idris` is an abbreviation of
  `industries`. Now a match needs at least one word the name really has; the
  game's `_GS` ending no longer gets in the way, and of two equally good
  matches the ship without `_GS` wins.
- **Cargo and price in the hover window:** Ships with cargo space outside
  their cargo grids (the mining pods of the Mole, Prospector and Golem, the
  cargo area of the 135c) showed too little cargo, the Prospector, Golem and
  135c "0 SCU"; now the line is left out. Cargo that does not fit the ship's
  box is left out as well. The C8R Pisces now shows its price, although the
  price list calls it "C8R Pisces Rescue".
- **The shader run after a patch no longer holds VerseKit up:** After a
  patch the RSI Launcher starts a shader run of the game. VerseKit took it
  for a running game, and updates, reading the new game data and writing
  into the game stayed on hold until the run was over. Now only the game
  itself counts; neither the shader run nor the launcher holds anything up.

## v5.3.0 - 2026-11-13

> The Cartel Bank comes into the program, refinery orders sync with the
> Basetool, and weapons and components show their stats right in the game.
> Updates now also arrive when VerseKit only runs with the game, and after a
> patch VerseKit picks up the new game data by itself.

### New

- **Stats right in the game:** When you look at a weapon or component at a
  terminal, in the freight elevator or in your inventory, its stock stats
  now stand below the description, so you can compare before you buy. Ship
  weapons show DPS, alpha, fire rate, range, projectile speed, penetration,
  spread, power, EM, ammo and durability; personal weapons damage, range and
  magazine; shields shield HP, regeneration, the delay after a hit and after
  going down, resistance and absorption; coolers their cooling and power
  plants their output in pips, both with power, EM, IR, durability,
  distortion and resistances;
  quantum drives speed, fuel, spool and cooldown; missiles damage, radius,
  lock and speed; armour resistances, temperature range and radiation. The
  stats come from the game data of your installation. On craftable items
  they stand above the blueprint details. Turn them on or off under
  Game settings › Game › “Stats in item descriptions”.
- **Ship stats on hover:** In “My hangar”, hovering a ship's name shows a
  small window with the ship's base stats: SCM speed, size (length × width ×
  height), cargo in SCU and the cheapest in-game price. Compare two ships
  without clicking back and forth. The stats come from the game data of
  your installation, the price from the shop prices; whatever is missing is
  left out. Suggested by MindBurnt [R/SC]
- **Cartel Bank:** The new page “Cartel Bank” under Trade shows your Cartel
  Bank accounts from the Basetool with balance and the curve of the last
  30 days, and on a click the latest bookings and daily balances
  of an account. You raise deposits, withdrawals and transfers right here,
  and correct or withdraw pending requests. Bank staff see their queue with a
  switch of its own; it is still worked on in the Basetool, and every entry
  takes you there in one click. The overlay shows the balances, pending
  requests and the queue and reports new entries in it; a click opens the
  page. Bank data stays in memory only and is never written to disk. Turn it
  on under Settings › “Connection & sync” › “Show the Cartel Bank”.
- **Sync refinery orders with the Basetool:** Refinery jobs VerseKit reads
  at the terminal are created in the Basetool, and their end time is kept up
  to date there. Orders you create in the Basetool come to VerseKit as
  timers, and the overlay reports them when they are done. When you book the
  yield into My Inventory, the order counts as picked up in the Basetool; the
  goods themselves still go through the stock sync, so nothing is booked
  twice. Turn it on under Settings › “Connection & sync” › “Sync refinery
  orders”.
- **Armistice zone left, weapons free:** When you leave an armistice zone, the
  overlay shows “Armistice zone left, weapons free” in a yellow box and opens
  for a moment, even when it is folded or waiting as a strip. When you enter
  one, it says “Armistice zone entered, combat prohibited” without opening the
  overlay. VerseKit reads the message the game itself shows, in every game
  language. Turn it on or off under Overlay › Shown in the overlay ›
  “Armistice zone notice”, on by default.
- **Main window on start:** When you start VerseKit yourself, the main window
  now opens. Before, nothing but the icon next to the clock showed while the
  game was not running. When VerseKit starts with the system, the window
  stays closed. Turn it on or off under Settings › General › “Open main
  window on start”, on by default, also in the setup. Reported by oGundalf
- **Info bar visible without the game too:** The narrow bar with the server
  shard and frame rates now stays on screen without Star Citizen running, so
  nobody overlooks it. If you switched it off without the game, your choice
  stays. Turn it on or off under Settings › Overlay › Info bar › “Show without
  the game running too”.

### Improved

- **Hangar-Exporter straight from the Chrome Web Store:** The buttons for
  Chrome and Edge now open the entry in the Chrome Web Store, and Edge
  installs from there. The detour through the developer package is gone.
- **Updates with a build provenance:** Every new version gets a signed proof
  when it is built on GitHub that it comes from exactly this project and this
  release. GitHub keeps it apart from the download files, so a swapped
  download stands out. VerseKit checks the proof itself after every update
  download and writes the result into the error report under “Last update
  attempt”. For now this does not stop an update, since older versions have
  no proof. If you want to check a file by hand, the security page
  (`SECURITY.en.md`) shows how.
- **Updates arrive even if VerseKit only runs with the game:** VerseKit
  never installs an update while Star Citizen runs. Whoever starts and quits
  VerseKit only together with the game therefore stayed on an old version.
  On Windows a waiting update is now installed when you quit VerseKit and the
  game is closed, without a window and without VerseKit coming back up
  afterwards. If Windows is signing out or shutting down at that moment,
  VerseKit leaves the update for the next time. If an update has waited a
  day or longer, the overlay and the main window say so clearly, with the
  button “Update now”. While the game runs the button is greyed out and says
  why.

### Fixed

- **Crash when dragging to another screen:** Dragging the window from one
  screen to another could freeze and crash VerseKit, main window and
  overlay at once. It happened when Windows briefly reset the graphics card.
  Now VerseKit starts itself anew after a short moment in that case instead
  of crashing. Reported by Autobrake
- **Blueprint notes on new contracts after a patch:** After a patch, new
  contracts in the game had no blueprint notes. VerseKit did not always
  read the new game data by itself, and a new catalogue did not get the
  notes in the game written anew. Now VerseKit reads the new game data by
  itself as soon as the game is closed after the patch, even when only the
  overlay runs and no page is open, and then writes the notes anew. As
  before, VerseKit reads the game data only while the game is closed, so
  the new notes show from the next game start. Reported by Bushwick4712
- **Mining data after a patch:** After a patch the mining data stayed at the
  old build if VerseKit was not running during the patch. Now VerseKit
  fetches the data for the new build by itself, right at the start and
  every six hours after that, even when no page is open. Reported by
  Bushwick4712
- **scmdb.net: “port in use” while nothing else ran:** On Windows the port
  of the connection could stay taken after VerseKit was closed, and the
  next start could not reach scmdb.net. Now VerseKit really frees the port
  when it closes. Reported by oGundalf
- **C-788 Cannon: fire rate and DPS under the description:** They said 40
  shots a minute and 650 DPS. The game data give the weapon 50 shots a
  minute plus a pause of 40 a minute, which does not slow a weapon that
  loops over a single shot. Now it says 50 shots a minute and 813 DPS, as
  erkul.games does. Every other size 4 ship weapon stays as it was.
- **Scatterguns in the crafting table:** The table of a craftable part
  counted only one pellet per shot for a scattergun (60 DPS for the
  Salvation). Now it counts all pellets, like the stats under the
  description and like erkul.games (480 DPS).
- **Keyboard shortcuts: messages with the short name:** If you picked a
  shortcut another one already holds, or one was set twice, the message
  named the whole settings row, for example “Keyboard shortcut: handle
  search”. Now it names just the shortcut: “Handle search”, “Game picture”,
  “Main window”, “Read refinery” or “Overlay”.

## v5.2.10 - 2026-11-11

> The signature scanner now reads even when a bright planet stands right
> behind the signature, and every icon in the overlay explains itself when
> you point at it.

### Fixed

- **Signature scanner in front of a bright planet:** In the Drake Golem the
  signature sits below the middle cockpit screen. When a bright planet in haze
  lies behind it, the planet is as bright as the digits and reaches up to
  their lower edge. The search took digits and planet for one single, far too
  large area and never read a digit. When the scanner finds nothing, it now
  searches a second time and leaves bright ground out. What it read before, it
  reads exactly as before. Reported by oGundalf

### Improved

- **Hints on every overlay icon:** Point at an icon and a short hint now
  stands next to it everywhere, including the icons in front of the
  messages (green tick, blue circle, gold star), the lamps of the Executive
  Hangar, the open objectives of a contract and the grip for resizing. The
  hints of the bar were there already; new is that the hints at the grip and
  at the server name are no longer cut off at the edge of the window. The
  hint also picks its place above, below or beside the symbol, stays wholly
  on the screen of the overlay (at an edge, in a corner and with several
  monitors) and never covers the symbol. A new
  FAQ entry, “What do the overlay icons mean?”, explains all icons with a
  picture. Suggested by [KRT]Parsul

## v5.2.9 - 2026-11-10

> The setup now gets past a game that has never been started and therefore
> has no Game.log yet.

### Fixed

- **Setup without a Game.log:** Anyone who had just installed Star Citizen
  and never started it got stuck at the step "Find Star Citizen", because a
  Game.log was demanded there. Now the folder counts as found as soon as the
  game is installed in it (recognised by the Data.p4k or by
  Bin64/StarCitizen.exe). The folder above it and the folder of the RSI
  Launcher still work. If the Game.log is still missing, the setup says so
  and VerseKit waits quietly until the game creates it at its first start.
  Reported by Blackd0g84

### Improved

- **Game search on all fixed drives:** The automatic search now looks in the
  usual places on every fixed drive (for example `G:\StarCitizen`), not only
  in the program folders of C: to H:. Network drives and removable media are
  left out.

## v5.2.8 - 2026-11-10

> The contract details now reach the game by themselves after the update,
> Shops lists every shop good down to the water, and "Report error" only
> lights up for real errors.

### Improved

- **Shops lists every shop good:** drinks, food, medicine, clothing,
  liveries and decorations too, with shop and price (for example Vestal
  Water at Ellroy's in New Babbage). The larger catalog arrives on its own
  after the update, without opening the page.

### Fixed

- **Contract details after the update:** VerseKit now rebuilds the outdated
  catalog by itself shortly after the start (after the game ends if it is
  running) and then adds the contract details to the game texts by itself.
  The Blueprints page no longer has to be opened for it.
- **"Insert again"** no longer reports "contract details added" while the
  game data are still being read anew; the message says the details will
  follow.
- **"Report error" lit up without an error:** differences between your game
  data and scmdb.net now appear as a note in the error report.
- **Commodity terminal sales without a matching box list** no longer flood
  the error log. They now show up as "requested" instead of going missing,
  and older logs are read once more for them. Reported by LOGGAN89
- **Error report:** now also redacts shop and kiosk IDs in log lines and
  takes log lines VerseKit cannot read along as redacted examples.

## v5.2.7 - 2026-11-09

> Terminal sales and income in the statistics, cooldown, buy-in and
> reputation for every contract, a shortcut for the main window, an
> uninstaller that cleans up properly, and the refinery reads much more.

### New

- **Shortcut for the main window:** Alt+Shift+F brings the main window to
  the front, also from the running game, and opens it again when it is
  closed. Change or turn it off under Overlay › Shortcuts.
- **Sales at the commodity terminal:** VerseKit reads terminal sales from
  the log and offers them for the stock. “Confirmed” means exactly the sold
  boxes are gone afterwards. Otherwise the sale shows as “requested” and is
  only booked by a single click, not by “Book all”.
- **Income in the statistics:** The statistics now also show what you earn,
  by commodity and place, set against the spending. Estimated sums are
  marked “approx.”. Contracts count with an amount only when the game sets
  a fixed payout (rare), otherwise only as a number.
- **Contract terms for every contract:** Every contract now shows cooldown,
  buy-in, reputation and rank in the game, read from your own game data,
  no longer only contracts with blueprints. Rank thresholds come from the
  Data.p4k too.

### Improved

- **Refinery reading: shortened names.** When the terminal cuts a name short
  (“HEPH (RAW)”), it counts if exactly one material begins that way
  (Hephaestanite).

### Fixed

- **Refinery reading: English terminal.** When the text recognition misread
  the column heading “YIELD” slightly (“YIELO”, “YtELD”), VerseKit did not
  find the table or put the quantity (QTY) into the yield. The heading is now
  recognised that way too. A heading only one of the four readings sees now
  holds for all of them. QTY and ANZ. never end up in the yield; without a
  heading the yield rather stays empty (“?”).
- **Refinery reading: slashed zero.** The terminal writes the zero with a
  slash. When the text recognition read it as “Ø” or “e”, the number stayed
  empty or lost a digit (330 became 33); when it read an 8 in front as 0, the
  digit fell away (874 became 74). Such characters now count as 0, or as 8 in
  front, and go through the check of 0 and 8.
- **Refinery reading: station without a table.** The place above the station
  profile is taken over even when the table itself could not be read.
- **Self-update: a pause after a failed download.** After a failed download
  VerseKit waits at least 10 minutes before trying again, then longer each
  time up to an hour, also across restarts. A click waits 30 seconds and
  says why. Reported by Morkhan [KRT]
- **"Get latest version"** is greyed out while the newest version runs and
  no longer downloads it again.
- **GitHub trouble instead of "offline":** when GitHub answers with a fault
  (e.g. HTTP 504), it now says GitHub is having trouble instead of
  "probably offline".
- **Error report:** shows failed downloads under "Last update attempt", with
  the reason and whether it was started by hand or automatically. Reported
  by Aeternitas26 [KRT]
- **Uninstalling: VerseKit is closed first, and on request its data go
  too.** If VerseKit was still running, uninstalling left its program file
  behind ("access denied"). The uninstaller now closes VerseKit itself. If
  it runs as administrator and cannot be closed, the uninstaller and the
  setup say so instead of stopping halfway. Uninstalling by hand also asks
  whether your VerseKit data should be deleted too (default "No"); only
  what VerseKit created itself is removed. Reported and suggested by
  Keendary [KRT]
- **Handle search: number of organizations.** Changing “Show organizations”
  in the main window left the info bar at the old number until VerseKit was
  restarted. The new number now holds at once.

## v5.2.6 - 2026-11-08

> The Linux AppImage now also starts on lean systems without the keyboard
> libraries.

### Fixed

- **Linux: the AppImage did not start without libxkbcommon.** When the
  keyboard libraries were missing on the system, VerseKit stopped right at
  the start. The AppImage now brings them itself, and every release is
  started without them before it is published.

## v5.2.5 - 2026-11-08

> The hangar loadout shows gimbals with their guns, swapped turrets with
> their gun slots, and readable names everywhere.

### Fixed

- **Loadout: gimbals and their guns.** A gimbal mount is now a slot with its
  gun as a slot below it. The Shiv's remote turret shows “4 × Ship weapon S3”
  with the gimbals and below each its gun instead of “8 × weapon, mixed”. A
  gimbal slot offers the gimbals of its size and guns, as in the game; a gun
  put in directly takes the slot below away. A swapped turret brings its
  gimbals with their gun slots, such as the TMSB-5 in the F7C-M Super Hornet
  Mk II. An older loadout with the same gun on the gimbal and on its gun slot
  keeps the gimbal, with the gun in it. Reported by Aeternitas26 [KRT]
- **Loadout: one rule for every line.** Alike slots in the same mount share a
  line, the arrow opens each one. A slot that holds further slots (turret,
  gimbal, rack, mining head, radar with battery) never shares a line with a
  slot that holds none; its slots follow right below it. With something
  already chosen below it, it stands alone, so that swapping the others
  deletes nothing. Reported by Aeternitas26 [KRT]
- **Loadout: readable names.** The kind is written in words instead of
  “WeaponGun”, “MiningModifier” or “Turret”, and a part shows its name
  (SNS-R7X) instead of “id:5566”. The battery below the MOLE's radar stands
  with its radar. Reported by Aeternitas26 [KRT]
- **Hangar: nothing orphaned counts.** A loadout entry for a slot the ship
  does not have (any more) stays saved but no longer counts as open and is not
  ticked off with the rest. The ship goes ready by itself again. Reported by
  Aeternitas26 [KRT]

## v5.2.4 - 2026-11-08

> Changed game values now show whether a value got better or worse, with
> a search and a jump to the blueprint. Also a larger smallest text, a
> slimmer hangar head and an overlay that can open for the fabricator.

### New

- **Changed game values: better or worse.** Each change shows in blue
  when the value got better and in yellow when it got worse, for example
  more damage, range or shield points as better, more heat, mass or
  signature as worse. What cannot be judged stays muted. A line above the
  list explains the colours.
- **Changed game values: search.** A search line above the list finds a
  part by its name or area and a changed field by its name.
- **Changed game values: jump to the blueprint.** A new or changed part
  that is a blueprint carries a chip "Blueprint". A click opens the
  blueprint list right on that blueprint.
- **Overlay opens for the fabricator.** Under "The overlay opens at" there
  is now "Fabricator done", like for the refinery. Off at first.

### Improved

- **Larger smallest text.** Hints and explanations under the settings grew
  from 11.5 to 12.0 pt. Reported by fok
- **Hangar: slim head.** The note about the hangar stands left in a slim
  card, to its right two buttons open "Fetch or enter ships" and "Fleet
  analysis".
- **Mining reads the refining methods itself.** Whoever opened Mining
  before Crafting saw the table written by hand. Now the page reads the
  values from the game data when they are missing and the game is closed.
- **HOTFIX without a test note.** HOTFIX is a build of LIVE, the pages no
  longer warn there about confidential test data.

### Fixed

- On the shopping list a long line in the basket grew wider than the card,
  now it wraps.

## v5.2.3 - 2026-11-08

> The Windows update no longer sets off virus alarms: VerseKit starts the
> checked setup directly, without a copy of itself in the temp folder.

### Fixed

- **Virus scanner takes the update for malware.** Bitdefender and other
  guards stopped the Windows update and then flagged VerseKit itself as
  malware, because the program put a copy of itself in the temp folder
  and started it. Now VerseKit starts the checked setup directly from its
  folder under `%LOCALAPPDATA%\VerseKit\Update`. VerseKit closes only once
  the setup really runs. The setup waits until VerseKit has closed,
  installs the update and starts VerseKit again, also when the update is
  cancelled. If a scanner stops the setup, VerseKit stays open, reports
  the error and tries the automatic update again only after a day. While
  a backup is running, the update waits until it is done. Reported by
  KillingJoke271 [KRT]

## v5.2.2 - 2026-11-08

> Two quick fixes for 5.2.1: no false crash note after the update, and no
> key for two shortcuts any more.

### Fixed

- **Crash note after the update.** If the old version 4.x had once
  recorded a crash, 5.2.1 told it as new after the update. The note now
  comes only for a crash of 5.0 or newer that is from the last start or
  at most seven days old. The error report still shows an old crash,
  with a note that it is from an old version.
- **Game picture and overlay on the same key.** With your overlay
  shortcut on Alt+Shift+B, the new game picture shortcut took the same
  key, and one press did both. Now no key gets two shortcuts. A shortcut
  left as it came moves to a free key (Alt+Shift+N first). One you chose
  that is already taken is not registered, and its line in the overlay
  settings says which shortcut holds the key. The picker no longer takes
  a key that is in use.

## v5.2.1 - 2026-11-08

> Shops by place, fabricator jobs and marks like IRIS are new. The
> refinery scan puts the station in as the storage location, and the
> methods come from the game data. The Basetool sync sends only what
> changed, and in the hangar only parts of that ship fit.

### New

- **Note after a crash.** If VerseKit crashed last time, the next start
  says so once. “View report” opens “Report a problem”. There you read the
  report and send it only if you want to. “Don't send” discards the crash.
  Suggested by Blackd0g84
- **Ready and the shopping list go together.** When you set a ship to
  Ready, VerseKit asks whether the open items of its shopping list should
  be ticked off as fitted. When you tick off the last item of a ship, it is
  set to Ready by itself. If you switch it off, it stays off until a new
  item comes in and is ticked off. Suggested by Aeternitas26 [KRT]
- **Marks like IRIS.** Besides friendly, neutral and hostile there is
  “watched”. VerseKit also takes relations from TOML lists in the
  sc-social-overlay form, their colours become stances. An org can share
  its list at an https address. “Load list” fetches it on a click and only
  adds new names, your own marks stay. Suggested by Kuehlwagen [KRT]
- **Fabricator jobs.** On the Crafting page you enter what runs at the
  fabricator, with the time from the game. Two run at once, the others
  move up. VerseKit shows the time left, tells you when one is done and
  shows the jobs in the overlay if you like.
- **Shops by place and shop.** Under Shops you pick a place and see its
  shops. A click shows a shop's whole offer with prices, and from there
  parts go into the shopping list as usual. You can also find a shop like
  CenterMass directly by its name in the field “Location or shop”.
  Suggested by Blackd0g84
- **Refining methods from the game data.** VerseKit now reads the yield,
  speed and cost of the nine methods from your Data.p4k, as the terminal
  shows them. Five methods had swapped values in the old table, so the
  advice now matches the game. Without data read, the table still applies.
- **Changed game values: biggest changes and unread patches.** For the
  chosen patch a card shows which values rose and fell the most. The
  counter now also shows what stayed the same. New patches since your last
  visit are marked unread, and one button marks them all as read.
- **Injuries in the statistics.** When the game reports an injury in its
  log, the statistics count it as minor, moderate or severe, in German and
  English.

### Improved

- **Basetool: send only what changed.** Without a change VerseKit sends
  no request any more. An entry the Basetool refused goes out again only
  when it changes, when you press the sync button or after a day. When the
  Basetool reports a full budget, VerseKit waits the time it names, also
  across a restart, and sends afterwards. Hint by greluc
- **Basetool: pause shown.** When the Basetool asks VerseKit for a pause,
  the connection page shows until when and why. After that VerseKit
  carries on syncing by itself.
- **Refinery place from the terminal.** “Read screen” also reads the
  station at the top of the refinery terminal and puts it in as the
  storage location when it is surely in the list of places. Otherwise the
  last place used stays. You can always change it.
- **Refinery yield: storage location.** The field starts on the location
  used last. When it is empty it is marked, and the add button takes you
  there before saving without one.
- **The translation spares GitHub's request limit.** The check for a new
  version remembers the last answer and only asks whether anything
  changed. When the limit is reached, it pauses for the time GitHub names.
- **Four settings now work.** On the General page all four do what they
  say: “Use the graphics card” (after a restart), the 24-hour clock for
  every time of day, the “Refinery done” sound and the volume of all
  sounds. On Windows the sound for a new blueprint is now the built-in
  VerseKit tone.
- **Game picture with a wait and a shortcut.** “Get game picture” waits 5,
  10, 20 or 30 seconds (10 by default) and counts down. So you can turn
  the scanner on and scan in the game first. “Stop waiting” cancels it. In
  the game, Alt+Shift+B takes the picture at once, set under Overlay with
  the shortcuts.
- **Start menu on Windows.** The row “Entry in the application menu” now
  shows on Windows too. There the installer makes the entry.
- **Test build at a glance.** When VerseKit runs as a test build or on a
  test copy of the data, the head bar says so next to the version. So you
  do not mix it up with your real VerseKit.
- **Clearer test channel note.** Pages with game data from PTU, EPTU or
  TECH-PREVIEW name the channel and say that the data can still change
  before LIVE. My Hangar shows the note now too.
- **A stronger red in all colour schemes.** Errors, refusals and danger
  buttons are now drawn in a clearly visible red that stands well apart
  from gold, yellow and orange. Reported by Parsul [KRT]
- **Menu at the icon next to the clock in VerseKit colours.** A right
  click opens the menu dark in VerseKit's colours, with the entry under the
  pointer in green. It opens and closes as before and leaves the game
  alone.
- **Notes: note list with corner brackets.** The list of notes carries the
  corner brackets like the other big lists.
- **Handle search: the hotkey selects the last handle.** Just type over
  it. Wish of Kuehlwagen [KRT]

### Fixed

- **Basetool: items by class name.** Ship parts and gadgets such as
  CoverAll, MegaFlux, Mirage, Okunis, AD6B Ballistic Gatling or M5A Cannon
  go to the Basetool by their class name without the display name and are
  no longer refused as ambiguous. Raw materials stay as they are. Hint by
  greluc
- **Sharing into unit storage.** When sharing does not get through right
  now (network, full budget at the Basetool), the entry stays with you and
  VerseKit catches up on the sharing by itself, also after a restart. You
  need not enter it again, the message says so. It is
  shared only once, even if the first answer got lost on the way.
- **“What's new” merged versions.** The page showed 5.1.0 to 5.1.4 as one
  entry “v5.1”. Now every version stands on its own. The head shows only
  the version number, without a date. The texts are set in shorter
  sentences.
- **“What's new” mixed the languages.** Versions 4.12.1 to 4.12.5 showed in
  English on the German page and in German on the English page. Both
  versions are now built into the program, and the page picks the language
  of the GitHub release texts correctly.
- **Old name in the identification.** The translation, the update check
  and the rank list identify themselves to servers as VerseKit with the
  version number, no longer with the old name.
- **Complete privacy page.** It now also names “Load list”, the handle
  search and the Contested Zones cycle, and UEX under the address that is
  actually asked.
- **My Inventory: badges over the place.** With long names and a tag, the
  badges in the items list reached into the place column. What does not
  fit now goes into the “+n” badge.
- **Hangar: flight blades only for their own ship.** The flight blade slot
  now offers only the blades of that ship, no longer those of every ship.
- **Hangar: paints only for their own ship.** The paint slot now offers
  only the paints of that ship. Where the game data do not say, there is
  no choice rather than a wrong one.
- **Test copy title translated.** The window of a test copy is now called
  “test copy” in English.
- **scmdb over https only.** A redirect to an unencrypted address is no
  longer followed.
- **My Inventory says why an entry cannot be shared.** Where the button
  “Into unit storage” was missing, a greyed button now gives the reason.
  For example the Basetool does not know the entry yet, sends no split, or
  you are in no unit.
- **Memory at the overlay start and in the statistics.** At the start of
  the overlay and when counting play time, VerseKit still read a very
  large game log whole, up to 1 GB for a 500 MB log. It now reads it in
  pieces and stays at a few MB. This also holds for the contract history
  and for following the log after a long pause.

## v5.2.0 - 2026-11-07

> The loadout in the hangar now comes from the game data. Every slot stands
> on its own, and the loadout can be shared. The refinery scan also reads
> the German terminal and long lists.

### New

- **Slots from the game data.** Every ship shows its slots all the way down.
  These are turret and guns, rack and missiles, mining head and modules.
  They are read only while Star Citizen is closed.
- **Every slot on its own.** Alike slots stand in one line. The arrow at its
  end opens each slot by itself. Every list ends with “Leave empty”.
- **Share a loadout.** You share it as a code for Discord or as a file. When
  pasting, you see first what arrives. The loadout of another ship of the
  same type can be taken over.
- **Move ships.** You move ships between Planned and My hangar, with
  loadout, name and note.
- **Built-in parts.** Slots that cannot be refitted in the game show their
  part with “built in”. There is no choice and no cart.
- **Long lists in the refinery.** You scan, scroll in the terminal and scan
  again. Both scans become one job. Lines read twice count once.

### Improved

- **Loadout split by turret.** The guns of the nose and the ball turret of
  the F7C-M stand in lines of their own.
- **Mining.** The opened places are striped. The shares at the right stay
  with their place.

### Fixed

- **Meteor without its wing racks.** Missile racks that Erkul does not list
  as swappable were missing from the loadout. Reported by Aeternitas26 [KRT]
- **Raven EX twice.** A ship UEX lists twice stands in the list once.
  Reported by Aeternitas26 [KRT]
- **Refinery scan read nothing in the German game.** VerseKit now finds the
  shortened head “AUSBEU” and the closely set column heads. The “ANZ.”
  column while setting up no longer slips into the yield.
- **Crafting.** Clicking a material did not lead to mining in a wide
  window.

## v5.1.4 - 2026-11-06

> One consistent look on every page. VerseKit has its own title bar.
> Translation and axes are new pages. There is also a fix for the mining
> HUD.

### New

- **Own title bar.** VerseKit draws the bar at the top itself, with a
  larger name and buttons of its own. On Windows 11 the snap layouts appear
  at the maximize button.
- **Translation reworked.** There is one card per channel with a language
  list and sources. Test channels and HOTFIX can follow “Same as LIVE”. The
  own address is a button.
- **Axes & curves reworked.** Devices are tabs. The axis list is on the
  left, the chosen axis with a large curve on the right. “Write to the
  bindings file” stays at the bottom.
- **Shader cache on the Graphics page.** The card shows the size, when it
  was last cleared and whether it was cleared since the last patch.
- **“Count usage” can be switched off again.** The switch is under
  Settings › General › Privacy. Off means nothing is sent.

### Improved

- **Every page of one piece.** Cards in a grid, shorter texts, consistent
  text sizes, nothing cut off. Overlay, handle search and the signature
  window are laid out anew.
- **My inventory.** The sync needs a place. The last place stays. New items
  go out at once. Skipped ones are named.
- **“Report a problem”** counts only new errors of this version.
- **Star Citizen 5.0.** Places and the game log are prepared. A contract
  after a disconnect no longer counts as open.
- **Game data** is not read while the game is running.

### Fixed

- **Mining HUD unreadable.** For three mining modules the blueprint notes
  went into the name line the game shows in the cockpit. They now go into
  the description. Reported by greluc
- **Main window off the top of the screen.** With screens of different
  scaling the window could lie partly outside. It now stays visible.
  Reported by greluc
- **“No translation”** now takes VerseKit's notes out of the channel first.
- **HOTFIX and EPTU** were missing from some channel lists.

## v5.1.3 - 2026-11-06

> Hotkeys now work on a single key like F13. There are also small fixes
> around the overlay and the hotkeys.

### New

- **Hotkeys without a modifier.** A shortcut now also works without Ctrl,
  Alt or Shift when the key is never typed. These are F1 to F24, Pause,
  Scroll Lock, Insert and Num / * - +. An example is F13 on its own for the
  handle search. Letters and digits still need a modifier, so typing in the
  game is not caught. Suggested by Kuehlwagen
- **Handle search hotkey on out of the box.** Alt+Shift+H jumps straight
  into the handle search of the info bar, also during the game. You change
  it or switch it off under Overlay › “Keyboard shortcut: handle search”.

### Fixed

- **Memory with a flooded game log.** When the game flooded its log with
  messages, for example millions of “monitored space down” lines, VerseKit
  grew to many gigabytes. It now reads only what is new and stays small.
- **“Move to the middle” without the game.** With “Show without the game
  running too” switched off, the button brought the overlay back, but
  nothing could be seen. Now it says why and how to show it anyway.
  Reported by Morkhan
- **Handle search hotkey after a click into the game.** If you clicked
  back into the game with the mouse instead of pressing Esc, the hotkey
  stopped working. Now it works again. Reported by Kuehlwagen
- **Main window larger than the screen.** The window was last remembered
  larger than the screen has room for now. That came from another scaling or
  interface size. Then its title bar lay out of reach. Now it opens at most
  as large as the screen and fully on it. Reported by greluc

## v5.1.2 - 2026-11-05

> The overlay shows again without the game running, by default.

### Fixed

- **Overlay visible without the game again.** Since 5.1.1 the overlay
  waited hidden while Star Citizen was not running, and many took it for
  gone. Now “Show without the game running too” is on by default. If you
  switched it off, your choice stays. Reported by Morkhan and Rhino
- **No dead window in the task bar on Linux.** While the overlay waited
  hidden, it stood in the task bar as an empty window that could not be
  clicked. Now it leaves the task bar entirely. Reported by Rhino

## v5.1.1 - 2026-11-05

> Handle search and Relations share one page. The notepad formats with a
> button bar. Under Modules you switch crafting, mining and procurement on
> their own. The overlay waits hidden while the game is not running.

### New

- **Handle search with two tabs.** Handle search and Relations are now
  one page with the tabs “Search” and “Relations”. The old Relations menu
  entry leads straight to its tab.
- **Notepad button bar.** The button bar has bold, italic, underline,
  strikethrough, bullets, numbering and small tables. Ctrl+B, Ctrl+I and
  Ctrl+U work too. You see the formatting directly. No Markdown characters
  show up in the text.
- **Refinery per ore collapsible.** Under Mining, every ore of a refinery
  can be folded away. Long jobs stay easy to read.
- **Overlay waits hidden without the game.** While Star Citizen is not
  running, the overlay is invisible and catches no clicks. To see it
  anyway, switch on “Show without the game running too” under
  Settings › Overlay. Reported by fok

### Improved

- **Overlay without lines that only tell its state.** The waiting strip
  is just the eye. “Star Citizen is not running”, the countdown, “stays
  while …” and “waiting for new blueprints” are gone. Reported by fok
- **Shopping route stays in the system.** If a part is available in a system
  you fly to anyway, the route takes that shop. It does not jump to another
  system for a slightly lower price.
- **Game channels next to “Game start”.** Under Installation & paths, the
  Game channels card now sits in the same row as the others.
- **Pin for the handle search and Relations.** Both pages now have the
  pin next to the title, like the other pages. One click pins them as a
  card to the overview, a second one takes it off again.
- **Crafting and mining apart.** Under Settings › Modules there are now two
  modules instead of “Crafting, mining & refineries”. One is “Crafting”
  (with “What to farm”), the other “Mining & refineries”. If you only mine,
  you hide crafting, and the other way round. If you had the old module off,
  both stay off.
- **The info bar snaps to the screen edge.** Like the overlay, the info
  bar jumps onto the screen edge when you let go of it close to it, and
  stays wholly on the screen. Suggested by Kuehlwagen
- **Procurement module.** The shopping list and Contested Zones can now be
  hidden together. The shopping list used to belong to the ships module. If
  you had that off, procurement stays off too.
- **Cards on more pages.** “Backup & reset”, “Game”, “Axes & curves” and
  “Update & about” show each block in a card of its own, like “Installation
  & paths”. Large in-between headings became card titles. Nothing stands
  loose between the cards any more.
- **Uniform card titles.** Every card carries its title the same way. It is
  bold and green, one step larger than the text below it and written as is,
  instead of small green capitals.
- **The refinery table grows with the window.** The columns share the whole
  width. With room, the rows get taller down to the bottom edge. The ore
  names are as large as the values beside them.
- **Bavarian in the row of German.** Under Translation, Luftwerft's Bavarian
  version now stands in the same row as the German ones. It is called
  “Bayrisch (Luftwerft) [FUN]” and carries the note “work in progress” right
  beside it.

### Fixed

- **The graphics page twitched.** After a short pause between two
  frames, the page read the computer again and folded the box “Your PC
  according to the game” for a moment. Everything below it
  jumped. Now the box stays as it is until the new values are there.
- **The rating of the game was missing.** VerseKit looked for the rating
  (“Final rating”) only in the 40 newest game logs. Whoever played more
  often since the last rating saw “Not rated yet”. Now every old log is
  searched once, after that only the new ones.
- **The preview “Place of the window” was tiny.** Without a game picture,
  the preview showed the remembered place of the signature true to scale. It
  was hard to see on wide screens. Now it shows a well readable signature
  like the search frame does. With a game picture it stays the real place.
- **The handle search forgot nothing.** “Keep found handles, days” only
  counted for asking the RSI site again. “Searched lately” still showed
  older handles. Now handles leave the list and the store after the days
  set. The list shows at most 5 handles instead of 8.
- **Game channels in tiny print.** Under Installation & paths the block
  “Game channels” is now a card like the others, in normal print.
- **Long menus in Crafting ran out of the window.** The “For ship”
  choice and the categories are now at most as tall as the window and
  scroll.
- **Ore pods supposedly fitted every mining ship.** “Fits” compared only
  kind and size. Now a pod fits only ships of its maker. Argo fits into the
  MOLE, MISC into the Prospector, Drake and GOLEM into the Golem. The “MISC
  Enhanced Ore Pod” is made by Argo and fits the MOLE and the Prospector.
  The line is now called “Fits your ships”.
- **“For ship” found no components on some ships.** On ships such as the
  F7C-M Super Hornet Mk II, F8C, Arrow, Eclipse or Polaris, Crafting with
  “For ship” showed only weapons. Coolers, power plants, shields and quantum
  drives were missing. Their slots are now counted in full, in “Fits your
  ship” too.

## v5.1.0 - 2026-11-05

> The overlay shows more and is easier to tune. My Inventory knows sales and
> the move after a patch. The translation now works in every game channel.

### New

- **Craftable modules per ship.** In Crafting you pick one of your ships
  from My Hangar under “For ship”. The list then shows only parts that fit
  a mount of that ship, with and without a blueprint. On the ship card in
  the hangar, “Craftable parts” jumps straight there.
  Suggested by LunaticSmile [KRT]
- **Shop sales as suggestions in My Inventory.** What you sell in a shop in
  the game, My Inventory offers under “New according to the log” to take
  out. You book or dismiss each sale one by one. With “Book all” it works
  all at once too. You can undo it. VerseKit does not detect commodity sales
  at the trading terminal. The statistics do not count sales.
- **Moving home after a patch.** My Inventory › “Move home” brings every
  entry to your new home location. It removes what the patch does not keep,
  namely food, drinks, pens and injectors, and magazines. You choose
  beforehand which kinds go. Ores and minerals stay by default. Both stocks
  are backed up first. Afterwards VerseKit lists the removed entries to
  compare in the game. The move can be undone.
- **Search orgs.** The search field in the info bar and on the handle
  search page now also takes the SID or the full name of an org.
- **Relations page.** In the Info group you manage your marked handles
  and orgs, with export and import. The handle search shows “Recently
  searched” and has the button “Manage relations”. A marked handle can be
  deleted on its own, with undo.
- **Hotkey for the handle search.** One press puts the cursor into the
  search field of the info bar. Enter searches. Esc gives the keyboard back
  to the game. It is off by default, the keys are Alt+Shift+H. You switch it
  on under Settings › Overlay. Suggested by Kuehlwagen
- **“Shown in the overlay” block.** Under Settings › Overlay you switch
  server, location, running contracts, refinery jobs and the update notice
  on or off one by one. Everything is on by default. The “Contract
  notice” switch now only opens the overlay.
- **Refinery jobs in the overlay.** Your refinery jobs stand below the
  contracts with the time left. Finished ones are highlighted.
- **Translation in every game channel.** PTU, Tech Preview and EPTU get
  the text file, the language and the blueprint details in descriptions,
  just like LIVE.

### Improved

- **“Your unit wants: …” while scanning.** Below the signature line in
  the overlay it says again what your unit needs of the ores behind the
  signature, as in 4.12.
- **“Move to the middle” with the size.** The button now also resets
  the overlay to its starting size, not only to the middle.
- **Teaching signatures.** A taught picture now also helps when the
  number looks a little different (brighter, shifted, blurred).
- **Contract counter “3/10”.** The contracts header in the overlay counts
  running contracts against the maximum. You set the maximum in the
  “Shown in the overlay” block, 10 by default.
- **Overlay from 2 rows.** The number of rows can go down to 2, before it
  stopped at 5.
- **Info bar on by default in the game.** It stands over the running
  game. Without the game it stays off. If you already switched it on or
  off, your choice stays.
- **Signature window while mining.** You choose whether it sits “Above the
  signature” or “In the info bar”. The info bar stays on. Before, the window
  stayed closed. You set the size with a slider. It is much smaller than
  before. By default it is about half as big as the old “Medium”. A size you
  chose stays. The display stays 5 to 15 seconds after the number disappears
  in the game. Before, it was 1.5. Suggested by P6
- **Overlay snaps to the screen edge.** You can no longer drag it off
  the screen. Let go close to an edge and it jumps onto that edge.
  Suggested by Kuehlwagen
- **Keys F13 to F24 for the hotkeys.** The choice of keys now goes up to
  F24. Suggested by Kuehlwagen
- **Notes with a heading.** The first line stands in the field as a
  heading, because it is the name of the note.
- **Bug report asks for a sentence.** Without a sentence, the first click
  on “Send” asks for one. The second click sends the report anyway.
- **Translation shows the state of the file first.** The status line names
  the state of the file first, for example “State 04.11.2026 13:09 for
  4.10.2-live…”. Then comes the download time. The menu line in the game is
  called “VerseKit” without a hyphen.
- **Translation stays as you chose it.** If another program such as SCDL
  overwrites the text file or the language, VerseKit puts it back. This
  happens at start, every 5 minutes, after the game and before you start the
  game from VerseKit. The main window also checks every 5 minutes without
  the overlay.
- **Spanish by Luftwerft instead of Thord82.** The Spanish translation by
  Thord82 is no longer offered. If you had picked it, VerseKit switches to
  the Spanish translation by Luftwerft. Thord82 stays on the thanks page.
  Luftwerft stands first among the translations there.
- **Section titles in the accent colour.** The small titles above the
  cards now use the accent colour of the colour scheme.
- **Application menu and tray icon on Linux.** The application menu entry
  appears only under “Games”. The help text of the tray icon says that
  closing there ends the main window.

### Fixed

- **A foreign text file is replaced.** If a foreign global.ini lay in the
  game folder, for example StarStrings you loaded yourself, VerseKit left
  it alone. Now it replaces it with the file you chose and keeps the
  foreign one beside it as a backup. Reported by SirFrog [KRT]
- **English from the game.** The choice always fetches the original
  English file, even when another English file already lay in the game
  folder. The old file stays beside it as a backup.
- **Mouse wheel over the Contested map.** The wheel scrolls the page again.
  Ctrl + wheel zooms the map. After a click in the map the wheel alone zooms
  until the pointer leaves it. Reported by |TSA* Shockwave

## v5.0.2 - 2026-11-04

> The blueprint section below a description stays short, even when many
> variants of an item share that description.

### Improved

- **Shorter blueprint section for many variants** — Many weapons and
  armours show the same description in the game for all their paints.
  Until now there was one line per variant, and with seven variants the
  quality slid out of view. From four variants on, VerseKit now counts
  them (“Blueprint: [  ] 6 variants missing — from …”); a single owned or
  missing variant still stands there by name. You can still hide the
  section completely under Game settings › Game › “Blueprint details in
  item descriptions”. Suggested by TomLov

## v5.0.1 - 2026-11-03

> Blueprints with a code in front of the name land in the catalogue again,
> and an older German translation is no longer offered.

### Improved

- **One German translation fewer** — An older German translation is no
  longer offered. If you had picked it, VerseKit switches by itself to the
  German translation by Luftwerft at the next refresh.

### Fixed

- **Blueprints with a code in front of the name** — A blueprint found
  while a translation with codes like `[CIV-S2-A]` or `[E-S1]` in front of
  the names was installed stood as “not in the catalogue”. VerseKit now
  recognises these names. Reported by George_Rotfuchs

## v5.0.0 - 2026-11-02

> VerseKit 5.0 is built anew, in Rust. It is faster and runs as one program
> on Windows and Linux. Everything 4.12 could do is in, plus what is new in
> this list.

> [!important]
> **What 5.0 cannot do yet**
> - While scanning, the overlay line “The unit is looking for: …” is still
>   missing.
> - A new blueprint reaches the Basetool with the 5-minute cycle, not at
>   once.
> - “Bring to the centre” only resets the position, not the size.
> - Linux is less tried than Windows: tray icon, autostart and the
>   application menu entry have limits.
>
> The move from 4.12 goes through the normal update, and your data are
> backed up first. 4.12 stays available under the tag v4.12.0.

### New

- **Shopping basket from the shops** — In Shops you put any part into the
  shopping list with a quantity, a whole FPS loadout for example. The
  shopping list adds up the cost, shows every place to buy each part and
  plans the route with the fewest stops. On the way you tick off each
  stop. A set of parts is saved as a template under a name (say “FPS set
  heavy”) and loaded again later. Suggested by Katschaeng (KRT)
- **The Hangar-Exporter for Firefox comes with VerseKit** — The installer
  puts Drachennarr's extension, signed by Mozilla, next to the program.
  The hangar page and the setup assistant have one button each for
  Firefox, Chrome and Edge.
- **Shop purchases show up as suggestions in My Inventory** — What you buy
  in a shop in the game, My Inventory offers you under “New according to
  the log”, with the price per piece. You take or dismiss each purchase
  one by one or all at once and can undo it; nothing is ever booked by
  itself. Stations the game writes shorter than your location list (such
  as “Checkmate” for “Checkmate Station”, or “Pyro Gateway”) are found in
  the list by VerseKit itself. A place the list does not know yet is added
  to your location list when you take the purchase over, and a purchase
  without a place is booked without one; the button says both beforehand.
  Undo takes the new place out again. The block folds shut, and kind,
  place and search stand right above the list and filter the suggestions
  too. The statistics show what you spent in shops. You can switch it off
  under Settings › Detection.
- **The backup takes your controls along** — A backup now also contains
  your active key bindings and the saved control profiles from the game
  folder. When you restore, VerseKit asks separately whether to put the
  profiles back and whether to replace the active bindings as well. While
  the game runs nothing happens, and a copy is always made first.
- **Back up with one click** — On the Backup & reset page, “Create backup”
  and “Restore backup” lead straight to the dialog. The Backup tile in the
  overview has the link “Back up now”.
- **Scanner recognises ROC, hand mining and asteroids with several chunks**
  — The scan signature shows ROC/ground and hand mining again, and for
  asteroids the scanner counts the chunks, for example “2× Asteroid
  (C-Type)” at 9400.
- **Workbench info line on the Crafting page** — Below the page header a
  line shows the limits of the workbench, for example “Fabricator: 2 in
  progress, 4 waiting, 10 in history · Dismantle 4/4”.
- **Streamer mode** — You switch it on under Settings › General › Privacy.
  Player name, paths, org and unit, Basetool name and device codes then
  show as “[Redacted]”, on every page and in the overlay. While it is on,
  the header shows a “Streamer mode on” button. It is off by default. The
  copy buttons still copy the plain text.
- **The overlay opens on the events you choose** — Under Settings ›
  Overlay you decide per event whether it opens the overlay: blueprint,
  scanner hit, contract, finished refinery job and catalogue entry. By
  default only the blueprint opens it, as in 4.12. Suggested by MindBurnt
  [R/SC]
- **Blueprints by period** — The blueprint list has the filter “Received”
  with today, 7 days, 14 days and this month. The list is then flat,
  newest first, every row with date and source. A click on “+N this week”
  in the Blueprints tile opens the list of that week; the tile also shows
  today and this month.
- **Shader cache: delete only old ones** — Under Game settings › Shader
  cache, “Delete only old shaders” clears the folders of older Star
  Citizen versions; installed and unclear folders stay. “Delete all” stays
  the second choice. Every place found has a switch with its size, and a
  window then shows what was freed. While the game runs, nothing is
  deleted.
- **Your data are backed up first.** At the first start of VerseKit 5 the
  program backs up your 4.12 data, controls included, in the folder
  “Sicherungen” of your data folder before it changes anything. If that
  does not work, for lack of space for example, VerseKit does not go on
  and offers “Try again”, “Choose folder” and “Quit”. Afterwards the
  overview tells you once where the backup is.
- **Linux: application menu, sound and system message** — Under Settings
  › General you add VerseKit to the application menu or take it out again;
  an update brings name and icon of the entry along, and the entry of SC
  BP Watcher is taken over. The signal sound comes through the sounds of
  your desktop, the system message through `notify-send`; if it is
  missing, the setting says so. VerseKit now also finds the game folder
  with Heroic, Bottles as a Flatpak and Steam with Proton. On Wayland the
  shortcut setting shows a ready command to copy for a shortcut of your
  desktop. The tray icon and the scanners are Windows only, and the
  settings say so.
- **Info bar above the game:** A small bar of its own shows the shard,
  your FPS, the server FPS and the players, while mining the scanner
  result on the right, and in the middle the search field of the handle
  search. Switch it on under “Settings › Overlay”. With the lock open you
  drag it to its place, and VerseKit keeps it. Suggested by Shockwaffel
  (KRT)
- **Handle search:** A handle in the search field of the info bar opens a
  card above the game, as in the Handle Query by Kuehlwagen (KRT), the
  model of this search. In the main window the search has a page of its
  own with name, orgs, rank, SID and profile; Enter searches, Ctrl+Enter
  fetches anew. You rate every handle as friendly, neutral or hostile, the
  list exports and imports, and a log monitor shows who meets you in the
  game. Suggested by Shockwaffel (KRT)
- **Players on shard and server:** Under Settings › Overlay › Info bar you
  switch on your FPS, the server FPS and the players on shard and server
  one by one. VerseKit reads the values from the game picture, and they
  stay on your computer. Suggested by Shockwaffel (KRT)
- **Org members and history:** A click on an organization in the handle
  search lists its members, a click on a member searches it. The handles
  searched lately stand in the empty search field. Suggested by
  Shockwaffel (KRT)
- **Size of overlay and bar:** Overlay and info bar can be set larger than
  the main window, from 100 to 200 %. Suggested by Shockwaffel (KRT)
- **Stand-in names for items without a game text:** When the game has no
  name for an item (three radars), VerseKit writes a stand-in name so the
  blueprint note stands there too.
- **Linux with KDE: overlay without a start option:** In full screen the
  overlay stays above the game by itself, no start option is needed any
  more.

### Improved

- **Back to the results in Shops** — When you open a part in Shops,
  “Back to the results” or the back arrow at the top takes you to the
  list again, with the search text and the filters as they were.
  Suggested by Katschaeng (KRT)
- **Search lines stand out** — Every search now has a green border, a
  magnifier and a lighter ground, and the border turns fully green when you
  click into it. You find it on every page at once. Suggested by P6 (KRT)
- **Notes: the list uses the whole window** — The list of notes reaches
  down to the bottom of the window and grows with it; with many notes it
  scrolls.
- **Translations checked every 5 minutes** — VerseKit looks for a new
  translation every 5 minutes, also after a patch. The status line now also
  shows when it was last fetched, for example “Version 16.09.2026 · fetched
  today 14:30 · up to date, checked today 14:35”.
- **Closing hides the main window** — The X now only closes the main
  window and VerseKit keeps running. You bring it back with the icon next
  to the clock, the gear in the overlay or a second start. Without a
  running overlay, while a backup is being written and on update or
  restart, VerseKit quits as before.
- **Sort the shopping route with the mouse** — You drag the stops of the
  shopping route into the order you want by the handle on the left; a line
  shows the target. The arrows stay for the keyboard.
- **KRT colour scheme** — An orange line runs under the header bar, and
  the colours follow greluc's (KRT) template.
- **Overlay and main window no longer write over each other** — When both
  run at the same time, the programs wait for each other while saving, so
  no entry gets lost.
- **Maps in Contested Zones stay in the frame** — Mouse wheel and
  dragging no longer let the map leave the frame, and the smallest zoom
  shows the whole map. A double click brings back the whole map.
- **Basetool on a test copy: your key stays** — When VerseKit runs on a
  copy of your data (`--daten`) with the key of your real installation,
  "Disconnect" only signs the copy out and never deletes the key. For test
  runs against the Basetool, `VERSEKIT_BASETOOL_WRITE_MAX` limits the
  changes of the whole run (`0` only fetches), and
  `VERSEKIT_BASETOOL_JOURNAL=1` writes every request without content, with
  time, status and size, to `Diagnose\basetool-anfragen.log`.
- **Updates come by themselves** — VerseKit looks for a new version every
  ten minutes, fetches it with its checksum and installs it once Star
  Citizen is closed. The switches “Look for new versions” and “Install
  updates automatically” of 4.12 are gone; whoever switched them off
  there now gets the updates anyway.
- **“VerseKit” everywhere** — The start menu, “Apps & features” and the
  start with Windows are called VerseKit now. An existing autostart entry
  is taken over; if it was switched off, it stays off.
- **Your account under “General”** — The setting now comes first on the
  page “General”, the blueprints of other accounts below it. The setup
  assistant has a step of its own, “Your account”: an account found is
  confirmed, with several you pick yours.
- **Version number in the main window only:** The bar of the overlay
  shows just the name. Suggested by Shockwaffel (KRT)
- **Blueprint notes on nearly every item:** The note on the item in the
  game now stands on arms, helmets and lasers like the Helix II too.
  Reported by Shockwaffel (KRT)
- **Signature window with game picture and search frame:** The game
  picture for the search frame is much larger, and both game pictures grow
  with the window. The larger picture: Suggested by Shockwaffel (KRT)
- **Hint window:** The hints of the overlay buttons show in a small window
  of their own and are no longer cut off.
- **Graphics rating kept:** The Graphics page keeps the rating of your
  computer, even when the game stops writing it to the log, and says when
  it was rated last.
- **Scanner checks the last digit:** The last digit of a signature is
  checked against 0 or 5, and unknown values need more equal readings
  before they count.
- **Old explanatory lines leave:** Explanatory lines from 4.x leave the
  settings file on the first start.

### Fixed

- **Scanner reads faint digits** — If no threshold yields a number, the
  scanner reads the digits again at higher thresholds, for example a faint
  6 that looks like an 8. Reported by Bushwick4711 (KRT)
- **Anti-AFK presses your key for “Wipe visor”.** With a HOTAS or
  joysticks anti-AFK fires reliably, a stick at rest does not count as
  input. If you rebound the action in the game, say to Alt + K, anti-AFK
  presses exactly that key, otherwise Alt + X. The Game page shows which
  key is sent. A key held down counts as input only once, and whether keys
  from macro software count is up to you on the same page. Reported by
  Bushwick4711 (KRT)
- **Overlay after the first setup** — At the end of the setup assistant
  the overlay starts again. Before, it quit at once because it took the
  main window that was still open for a second start. The restart after
  restoring a backup could run into the same.
- **First start with `--daten` on an empty folder.** VerseKit makes a new
  test copy there and sets it up with the assistant. Before, the window
  ran on sample values: a made-up data folder, an update to 5.1, a play
  time and no search for Star Citizen. The data folder step now shows the
  folder of the copy, and "Browse …" says it is set at start with
  `--daten`.
- **Blueprints after a change of handle** — Whoever had changed their RSI
  handle had their new sessions taken for another account, and the
  blueprints from them were missing without a word. VerseKit now tells
  your own account by its fixed account number from the game log. An
  account taken over from 4.12 learns the number from a session with the
  old handle, and sessions skipped before are read once more. Reported by
  bushwick
- **Blueprints that did not count are shown** — Blueprints from sessions
  of another account still do not count, but VerseKit says how many there
  are: under “General” at your account, on the overview at the blueprint
  tile and in the error report. “Count all accounts” takes them in.
  Reported by bushwick
- **No guessed account on a tie** — When two accounts have as many logs,
  VerseKit fixes neither and counts all until you pick yours.
- **The menu search finds your account** — “Account”, “handle” or
  “player name” lead to “General › Your account”. Long hits in the side
  bar wrap instead of being cut off.
- **A second start never ends silently** — If you start VerseKit again
  while the setup assistant or the backup window of the first start is
  open, the second start brings that window to the front. Before, it could
  lie hidden, and every further double-click seemed to do nothing. If the
  running VerseKit hangs, a message tells you what to do. Reported by
  Shockwaffel (KRT)
- **Quit through the X of the overlay quits everything:** Before, an open
  main window stayed as a process.
- **The button “What is new” opens the gallery:** Under Update & About
  the button did not lead there before.
- **Search field after showing the bar:** After hiding and showing the
  info bar the search field could no longer be clicked.

## v4.12.5 - 2026-10-30

> The Translation page has two new languages from Luftwerft: Dutch and
> Portuguese, for the main installation and the PTU. Attaching an image to
> the error report now also turns on the consent to send it. And the
> blueprint list no longer stays empty after a jump from the progress.

### New

- **Two new translations from Luftwerft** — Dutch (Nederlands) and
  Portuguese (Português), each for the main installation and the PTU,
  selectable under “Translation”. As the game only loads its own languages,
  Dutch takes the place of English and Portuguese that of Português
  (Brasil).

### Fixed

- **Images in the error report** — attaching an image now also turns on the
  switch “I want to send the report to the developer”. Without consent, the
  hint now names the switch instead of a tick box. Reported by John-Red
- **Drop-down lists stay open** — an opened list (such as kind or size in
  the blueprint list) no longer closes by itself when something in the
  window refreshes, only on a choice, a click elsewhere or when the window
  is moved.
- **Booking into the unit's stock** — after picking an item, the quantity
  typed in reliably reaches the booking, and every button of the form
  responds.
- **Empty blueprint list after the progress** — jumping from the blueprint
  progress into the list and then picking a kind (say “Gear”) shows its
  blueprints again instead of an empty list.

## v4.12.4 - 2026-10-29

> If you changed your player name, your blueprints are counted again,
> including the ones missed since. Blueprints from sessions of another
> account are now shown as a number on the Detection page. The signature
> scanner also reads faint values it used to miss.

### Fixed

- **Blueprints after a new player name** — after a change of the player
  name (handle), VerseKit counts the blueprints again, including the ones
  already missed. The account is recognised by its fixed ID, a second
  account stays separate. If blueprints from sessions of another account
  were not counted, a note on the Detection page says so, along with the
  way via “All accounts”. Reported by Bushwick4711 (KRT)
- **Signature scanner reads faint values** — if it finds no certain number
  next to a faint location symbol (say a 6 that looks like an 8), it tries
  again with stricter settings instead of showing nothing. Reported by
  Bushwick4711 (KRT)

## v4.12.3 - 2026-10-28

> The signature scanner reads the number as since 4.12.1. If that finds
> nothing certain, it also reads it the way it did up to 4.12.0. Where it
> has read worse since 4.12.1, it recognises the number again this way.
> Nothing else changes.

### Fixed

- **The signature scanner reads reliably again** — if the scanner finds no
  certain number, it also reads it the 4.12.0 way. What it already reads
  with certainty stays as before, small digits on very wide screens
  included. Newly learned digits are stored separately for each way of
  reading. Digits learned before 4.12.1 now only count for the 4.12.0 way
  of reading they came from and no longer get in the way of the new one.
  Reported by Bushwick4712 (KRT), suggested by ProCodeX

## v4.12.2 - 2026-10-25

> The Profit Basetool changed its sign-in address. With this version
> VerseKit connects again. You need to sign in once more, the Basetool no
> longer accepts old sign-ins. Nothing else changes.

### Fixed

- **The Basetool connects again** — VerseKit uses the new sign-in address
  of the Profit Basetool. After the update, sign in once more on the
  Basetool page.

## v4.12.1 - 2026-10-25

> The signature scanner now reads small digits correctly on very wide
> screens too: a "56,000" is no longer read as "16,000". Nothing else
> changes in this version.

### Fixed

- **The signature scanner reads small digits correctly** — on very wide
  screens (such as 3840 × 1080) small digits were mixed up, for example
  56,000 read as 16,000. The values now match. Reported by ProCodeX

## v4.12.0 - 2026-10-19

> Verse-Kit feels noticeably snappier: My Inventory and Unit storage no
> longer rebuild completely on every click, and the overlay no longer
> stutters while you drag it, even with work running in the background.
> The edit panel in My Inventory can now also put a lot into unit
> storage, and gems no longer show up as "Plant".

### Improved

- **Smoother overlay and page switches** — the overlay and the main window
  no longer stutter while you drag or resize them, even with work running in
  the background, and page switches are faster. While you click, drag or
  move the mouse in the main window, nothing cuts in anymore. Reported by
  greluc (KRT)
- **My Inventory no longer rebuilds on every click** — opening and closing
  groups, clicking a lot to edit it, cancelling and opening or closing the
  share field now only change the row concerned; the list stays put. The
  edit field also gets a "Put into unit storage" or "Take back" button where
  the lot allows it. Below the list it now says "Sale value up to" in aUEC.
- **Unit storage no longer rebuilds on every click** — opening and closing
  lots, opening booking fields and the book-in field, cancelling and hints
  while filling in now only change the spot concerned; the list and what you have
  typed stay put.

### Fixed

- **My Inventory: gems no longer show up as "Plant"** — with Basetool sync,
  Aphorite, Beradom, Dolivine, Feynmaline, Glacosite, Janalite and Ouratite
  were listed as plants. They are back to mineral or ore. Reported by P6
  (KRT)

## v4.11.2 - 2026-10-19

> The hangar no longer creates duplicates when ships from the Basetool
> meet the same ships from a JSON or CSV file, and insurance now reaches
> the Basetool. The signature scanner also reads much more out of the box,
> thanks to submitted scan images.

### Improved

- **The signature scanner reads much more out of the box** — the bundled
  digit patterns now include submitted scan images. On those images the hit
  count without any training of your own went from 10 to 22 of 32, and
  "6,340" is no longer read as 6,740. With scan images from Aeternitas26
  (KRT) and P6 (KRT)
- **Hangar import with the Basetool sync: a note at the import** — it now
  says that the Basetool comes first: for ships from there, the import only
  fills in what is missing. Reported by P6 (KRT)

### Fixed

- **Hangar: no more doubles after an import and the Basetool sync** — ships
  that came from the Basetool and the same ships from the JSON or CSV file
  stood twice in the hangar and then went to the Basetool twice as well. Now
  they become one ship, existing doubles included, and only one ship per
  ship type goes to the Basetool. A leftover second ship in the Basetool is
  offered for removal, never deleted silently. Reported by P6 (KRT)
- **Basetool: the insurance arrives and stays** — after the hangar was
  deleted in the Basetool, the next sync created ships without their
  insurance. That no longer happens. Without a state from the last sync
  (when first linking or after connecting again), an insurance entered in
  the Basetool applies instead of being overwritten one sync later; if it
  has none there, the one from Verse-Kit goes out. Reported by P6 (KRT)
- **Error report: a moved Documents folder is redacted** — if the Documents
  folder is not inside your user folder, for example on another drive, its
  path, name included, used to appear in the report. It now reads
  `<dokumente>`.

## v4.11.1 - 2026-10-18

> One fix: the "lost when ranking up" filter in the blueprint list no
> longer freezes Verse-Kit.

### Fixed

- **Blueprint list: "lost when ranking up" no longer freezes** — the filter
  went through every contract once for each missing blueprint, and the list
  stood still for many seconds. Every further click on the filter in the
  meantime added the same wait again, until Verse-Kit stopped responding.
  Now the list appears right away with this filter. Reported by Drachennarr

## v4.11.0 - 2026-10-18

> Pages open much faster when you come back to them, and Back and Forward
> take you to the page you visited last, just like in a browser.
> Vehicles that come with a ship, like the Centaurus's Skylark, now show up in
> your hangar. And syncing with the Basetool is calmer: a mass change waiting
> for your confirmation is no longer sent again every few minutes.

### New

- **Included vehicles in the hangar** — after an import, vehicles that come
  with a ship, such as the Skylark of the Constellation Mk V Centaurus or the
  P-52 Merlin of the Mk IV Andromeda, appear in the hangar, marked "per
  catalogue". Every entry rests on a statement by RSI; anything the pledge
  itself lists is not added twice.
- **Back and forward like in a browser** — two arrows at the top left, next
  to the version number, step through the pages you visited last, as do
  Alt + Left/Right arrow and the side buttons of your mouse. An arrow is
  grey when there is nothing in its direction. Suggested by Morkhan (KRT)

### Improved

- **Error report with Anti-AFK** — the report now says whether Anti-AFK is
  on, how often it pressed and why it was last switched off.
- **Fetching translations no longer freezes the window** — choosing a text
  source, applying your own address, checking for updates and fetching a
  side channel now run in the background. "Send" also packs the scan images
  in the background.
- **Pages open faster** — My Inventory, What to farm, Shopping list,
  Graphics and Changed game values now only rebuild when you come back if
  their data has changed; the Overview only rebuilds its tiles. Changed game
  values asks erkul in the background instead of making the page switch
  wait. The catalog, recipes and machine details are no longer
  re-read on every page switch, which also speeds up opening many pages for
  the first time.
- **Unit storage: member list only where you are a logistician** — the
  Basetool now says for every unit whether you are a logistician there.
  Verse-Kit only asks for the member list of those units instead of trying
  every unit every few minutes; the Basetool log no longer shows a refusal
  for it. The role is now also recognised while booking is off. With an
  older Basetool, Verse-Kit asks as before. Suggested by greluc (KRT)

### Fixed

- **Only one Verse-Kit at a time** — two quick starts in a row no longer
  open a second copy; the second one brings the running one to the front.
  On Windows two copies could run side by side until now.
- **Error report: My Inventory complete** — the line now counts materials,
  goods and items and no longer runs into its label.
- **Settings after the update restart** — if the settings file is briefly
  locked at startup, Verse-Kit waits a moment and reads it again instead of
  starting with default values.
- **Basetool: a held mass change is no longer resent every few minutes** —
  when the Basetool holds back a large change to stock, blueprints or hangar
  until you confirm it in the browser, Verse-Kit now waits with that area
  instead of sending it again on every sync, and shows the confirm button at
  that area. Your confirmation link stays valid; sharing in My Inventory waits
  as well. If the confirmation expires, "Sync now" sends it once more.
  Reported by greluc (KRT)
- **Basetool stock: a place outside the location catalog no longer empties
  lots** — if a place is no longer in the Basetool's location catalog, the
  lots there stay as they are in the Basetool instead of being set to 0.
  Reported by greluc (KRT)
- **My Inventory: a missing split is fetched again** — if Verse-Kit does
  not yet know how much of a lot sits in the unit, the sync fetches the
  Basetool's full stock once a day instead of showing the lot as entirely
  personal.
- **Controls, "Your devices"** — if you plug in your sticks and then start
  the game, they now show their number as "ready" as soon as the game has
  registered them. Until now they stayed on "no number" until you reopened
  the page. "Plugged in" also lists every device you plugged in instead of
  only the last one, and unplugged devices get their own line.

## v4.10.0 - 2026-10-18

> Material storage and cargo hold are now one inventory: **My Inventory**
> under Fleet & Logistics, with the tabs Material and Items. You can also
> add armor, weapons or artifacts there and, with the Basetool, put them
> into your unit's storage. The sidebar is laid out like the Basetool's and
> can be filtered, and a new overlay button keeps you in the game while you
> step away.

### New

- **Anti-AFK (Windows only)** — a new button in the overlay bar presses
  Left Alt + X (wipe visor) once every five minutes so Star Citizen does not
  kick you for being idle. Keys are only sent while the game is in the
  foreground and you have not used keyboard, mouse, joystick, HOTAS or
  gamepad for that long. Off by default and off again after every start;
  green means on. Suggested by Blackd0g84 (KRT)
- **Sidebar like the Basetool's** — the groups are named and ordered like
  the KRT Profit Basetool's sidebar: Blueprints, Fleet & Logistics (hangar,
  wishlist, My Inventory, unit storage), Crafting, Mining & Salvage, Trade,
  Procurement (unit demand, shopping list), Statistics and Settings with
  "Connection & sync". Modules switched off hide their tabs, empty groups
  disappear.
- **Filter menu** — a field below the overview: typing leaves only matching
  entries, their groups open; Enter opens the first hit, Escape clears the
  field.
- **Add items by hand** — next to materials and goods, "My Inventory" now
  takes items from the goods list too: artifacts, armor, clothing, weapons,
  components, medals … with count and location. The sync with the Basetool
  finds them by their ID, not by their name.
- **My Inventory** brings material storage and cargo hold together. Tabs
  Material and Items at the top, below them filters by type (ore, refined,
  mineral, commodity, vehicle component, armor …), location and purpose (for
  crafting or for selling) plus a search. Adding entries, refinery yields
  and screen reading, backing up and clearing are there as fold-out
  sections; every entry stays where it was.
- **Put into unit storage and take back** — connected to the Basetool, your own
  lots in "My Inventory" have a button that puts goods or items into
  the storage of one of your units; you stay the owner. Taking back works the
  same way. A switch All / Personal / Shared shows what lies where; a shared
  item never counts twice.
- **Class, size and grade on items** — both inventories show a tag such as
  `(Mil/3/A)` on the item, no internet and no Basetool needed.

### Improved

- **Refinery yields understand "pcs"** — `Stk`, `Stk.`, `Stück`, `pcs` or
  `pc` at the end of a line (also right after the number, `5pcs`) means the
  amount is a piece count. Piece goods followed by cSCU or SCU still count
  in pieces, now with a hint; an SCU material with a piece word is not
  taken, the reason is shown, and the line stays in the field after
  taking the rest. The preview writes piece goods in pieces.
- **Items such as the TS-2 or FR-66** now sit under Items with their type
  instead of as "1 piece" among the trade goods.
- **Unit storage is more compact** — like My Inventory with the tabs
  Material and Items, filters by type and location and one line per lot
  with type, tag, location, quality and amount; expanded, one line per owner
  with the six bookings as icons that explain themselves on hover. Amounts
  use the same format in both inventories.
- **The goods list no longer makes you wait** — it ships with the program
  and is refreshed in the background instead of being fetched when you
  first open the form.
- **Clearing the stock after a patch** clears goods and items separately,
  each with its own confirmation.
- If you used the material storage or cargo hold before, My Inventory shows
  a one-time note where both are now. Pinned cards and every jump to the
  old pages lead to My Inventory.

### Fixed

- **Controls: changes made while the game was running were lost** — Star
  Citizen overwrote them on exit. Binding, resetting, importing, swapping
  identifiers, axes & curves, device sets and restoring the controls from a
  backup now write nothing while the game is running, and say that it has
  to be closed first.
- **Backups piled up in the game's profile folder** — Verse-Kit now keeps
  only its ten newest backups per file there and clears older ones the next
  time it saves.

## v4.9.1 - 2026-10-17

> The goods picker when booking in now finds what you look for: typing
> "TS-" puts the TS-2 at the top instead of somewhere among a thousand hits.
> The list loads faster the first time, and components such as the MegaFlux
> can be booked again.

### Fixed

- **Goods picker did not show what you searched for** — "TS-" gave over a
  thousand hits because it is part of many names. Names that start with
  what you typed now come first, then those with a matching word start.
- **"No goods with that name" while the list was still loading** — until
  it is there, the loading note shows instead. The first load is about
  four times faster.
- **MegaFlux and similar components were refused** ("matches several
  goods") although they were picked from the list. Booking now uses the
  Basetool's unique key.
- **Booking form closed or rebuilt itself several times** — the sync with
  the Basetool redrew the whole page on every status message. The open
  form now stays, with what you typed; only the list below is renewed when
  something really changed.

## v4.9.0 - 2026-10-17

> Booking into the unit storage now works from a pick list: tap armor,
> weapons, components or goods, and Verse-Kit checks the name with the
> Basetool first. The overlay can stay on top of the game, because in first
> person and in flight it simply passes mouse and clicks through. And gems
> from the refinery arrive in storage at their full count again.

### Improved

- **Picking the goods when booking into the unit storage** — the "Goods"
  field is now a pick list with the items and goods from UEX: armor,
  weapons, components, clothing, consumables, raw materials and commodities.
  Typing filters the list, the kind stands on the right. Picked goods set
  pieces or SCU to match. Before booking, the goods are looked up at the
  Basetool: if they are not unique, the matching hits are there to click,
  with their kind; if the Basetool does not know them or pieces/SCU do not
  fit, no booking goes out.
- **Owner when booking in** — your own in-game name is now preselected
  instead of the first member of the list.

### Fixed

- **Overlay swallowed looking and shooting in game** — in first person and
  in flight Star Citizen hides the mouse pointer, but it keeps moving. When
  it drifted over the overlay, mouse movement and clicks landed there
  instead of in the game. The overlay now passes everything through while
  the pointer is hidden, and works as usual as soon as it is visible
  (mobiGlas, menus, desktop). No lock needed; can be switched off under
  Settings → Overlay.
- **Gems from the refinery yield 100 times too small** — piece goods such as
  Glacosite, Dolivine or Feynmaline went from the "Enter refinery yield"
  field into storage as hundredths (5 pieces became 0.05). The count now
  arrives as typed, even with cSCU or SCU appended.
- **Grade missing from the name of about a hundred components** — when the
  German description said "Grad: A", the name still read "Spicule
  (Sth/2/–)". It now reads "(Sth/2/A)", matching the description.

## v4.8.2 - 2026-10-17

> The unit storage now explains itself: its card on the overview says what
> is in it, and anyone who is not a logistician reads on the page how their
> items still get into the unit storage.

### Improved

- **Note on storing items in the unit storage** — anyone who is not a
  logistician sees on the page who books there, how their own items get into
  the unit storage through the Basetool, and that the material storage in the
  workshop stays their personal storage. If "Book as a logistician" is on but
  the Basetool does not list you as a logistician of the unit, the page says
  so instead of just showing no button.

### Fixed

- **"Unit storage" card without description** — pinned on the overview it
  showed only an internal name instead of the description.

## v4.8.1 - 2026-10-17

> A quick fix for the Basetool page: "Grant permission" no longer fails on
> permissions the Basetool is still enabling, the notes say which area needs
> something, and the page no longer jumps when it updates.

### Fixed

- **"Grant permission" failed with "invalid_scope"** — Verse-Kit now only
  asks for permissions the Basetool actually offers. Anything it does not
  offer yet shows as a note at the area; the button appears as soon as the
  Basetool enables that permission. Reported by Drachennarr
- **Notes always named the blueprints** — "Permission for blueprints is
  missing" showed even when a different area needed something. It now reads
  generally, at the area concerned.
- **The Basetool page visibly rebuilt itself** — when granting a permission
  and on every sync it jumped to the top and back. The new state is now
  swapped in one go, and the scroll position stays.

## v4.8.0 - 2026-10-17

> Your unit's storage is here: under *Basetool* you see what is in the shared
> storage — by items, materials, trade goods and components. Logisticians
> also see who owns what, and book right from Verse-Kit.

> [!important]
> For the unit storage, the orders in the demand and the unit on a ship,
> Verse-Kit asks for new permissions. If you are already connected, confirm
> them once under *Basetool → Connection* with "Grant permission".

### New

- **Unit storage** — new tab under *Basetool*: what is in the shared storage
  of your units, with location, quality, amount and reservations. As a
  logistician you expand a lot and see the owners.
- **Booking as a logistician** — book in, book out, sell, move (location,
  member, unit), note, stolen marker and reservations, right at the entry.
  Off by default, switch it on under *Basetool → Connection*.
- **Orders one by one in the demand** — logisticians see their unit's open
  orders with number, requester and comment.
- **Unit on a ship** — in the hangar you can now choose which unit a ship
  belongs to in the Basetool.

### Improved

- **Problem report pre-filled with your name** — the *Your name* field now
  carries your game account, so follow-up questions reach you. You see it
  before sending and can change or clear it.

### Fixed

- **"Check now" no longer rebuilds the whole window** — only the update page.
  The update button at the top shows a version it found right away.
  Reported by Haldjas
- **Hidden files in the data folder no longer block anything** — VerseKit
  makes them writable again at startup. Before, settings such as the "New"
  marks and the saved state of the game texts got lost. Reported by Haldjas
- **The SC Extractor's blueprint file can be imported again** — under
  *Import inventory* VerseKit now also recognises the Basetool's new file
  format that the Extractor writes since 2.10. Until now it said "I do not
  recognise this file". Reported by Drachennarr
- **Hangar import from the Hangar Extension** — with newer versions of the
  extension, ships arrive with clean names again (`Reliant Kore`,
  `Prowler Utility`), and special editions stay separate from the base
  ship. Vehicles that come with a ship in its pledge (such as the G12 of
  the 600i Explorer) now land in the hangar too, as part of that ship's
  package. Reported by AlyxOne

## v4.7.0 - 2026-10-16

> Your hangar now tells you what your fleet can do: which gameplay loops it
> covers, where there is a gap and which snub is missing its mothership. And
> every pledged ship shows whether it can be melted or upgraded via CCU —
> handy when the next sale event comes around.

### New

- **Fleet analysis in the hangar** — folds open above your ship list: which
  gameplay loops your ships cover (cargo, mining, salvage, fighters …), in a
  primary or secondary role, where there is a gap and which snubs have no
  mothership. Plus an overview of what can be melted or upgraded via CCU.
  Idea and ship data from the Fleetmanifest by Maluh (KRT).
- **Melt status on pledged ships** — importing the Hangar Extension CSV
  brings along whether a pledge is meltable. If that is missing, set it on
  the ship card; whether CCU works comes from the ship data. Suggested by
  Maluh (KRT)

## v4.6.0 - 2026-10-15

> What Verse-Kit knows about an item now shows in the game right below it:
> whether you own the blueprint, which contract it comes from, what crafting
> takes and where the item is cheapest to buy. Mission titles add how much
> reputation a mission needs. And on Linux a switch turns on MangoHud.

### New

- **Linux: Launch with MangoHud** — under *Installation & paths* there is a
  switch that turns on MangoHud when you start through "Launch RSI
  Launcher": frames per second, CPU and GPU load right in the game. MangoHud
  itself comes from your package manager; if it is missing, the page says
  where to get it. Suggested by Rhino.
- **Reputation threshold in mission titles** — the blueprint mark in the
  mission list shows how much reputation a mission needs:
  "[BP 10,000 Rep]". Only where every tier has the same threshold; can be
  switched off on the *Game* page.
- **Blueprint details in item descriptions** — below the description of
  every craftable item the game now shows whether you own the blueprint,
  which contract it comes from (easiest first), how many ingredients and how
  much time crafting takes, and where the item is cheapest to buy. Can be
  switched off on the *Game* page.

### Improved

- **Damaged settings file** — if the file can no longer be read, Verse-Kit
  restores the state before your last change and tells you. Before, the
  defaults applied
  silently, and the next change overwrote all your other settings.

## v4.5.0 - 2026-10-15

> Your hangar now shares more than ship and insurance with the Basetool: your
> own ship names and "Ready" go both ways. "Still missing" is now the shopping
> list, groups identical parts, and you can drag the route's stops into the
> order you fly them. And the hangar responds much faster.

### New

- **Ship names and "Ready" in the Basetool** — your own name from the hangar
  goes to the Basetool, a name changed there comes back and shows in the game
  too. Each ship card also has a "Ready" tick, synced with "Fitted" in the
  Basetool.
- **Reorder the shopping route** — drag stops by the handle on the left into
  the order you fly them. The order is kept.

### Improved

- **"Still missing" is now the shopping list** — the name says what the page
  is for.
- **Hangar and shopping list respond much faster** — choosing, changing and
  ticking off parts no longer comes with a noticeable wait.
- **Identical parts in one line** — in the cart, the shopping list and the
  route: "8 × M5A Cannon" instead of eight lines, with total and unit price.
  One tick covers all of them.
- **Hangar cart collapsed** — the number of open items shows in its header;
  once opened, it stays open while you change things.
- **Hangar: ships with a star or your own name come first** — like the
  in-game ship terminal.
- **Parts without a shop are listed by name** — with a note that they often
  come from events or packages.
- **Hangar: event and package components selectable** — coolers, power
  plants, shields, quantum drives, radars and weapons no shop sells (such as
  Helios IP-20) can be entered as fitted. Flight blades too, only the ones
  that fit each ship.

### Fixed

- **Ticked-off items came back** — changing something in the hangar after
  ticking items off in the shopping list overwrote the ticks. Both changes
  now stay.
- **Hangar kept showing ticked-off items in the cart** — what you tick off
  in the shopping list now disappears from the hangar too.
- **No tag on 30 components** — power plants such as Ginzel, Fortitude,
  Trommel and StarHeart showed no class, size or grade in the game. After the
  update and a restart of Star Citizen it is there.
- **Farming list pointed to the wrong page** — you choose to build a part
  yourself in the hangar's cart.
- **Shopping route: same slot on two ships** — one of the two items was
  missing from the route.
- **Shopping route without shops** — when no shop sells the parts, it said
  "Nothing to buy — you craft everything yourself".

## v4.4.2 - 2026-10-15

> Coolers, power plants and many other components now show their grade in the
> tag behind their name in the game too — such as `(Mil/2/B)` instead of
> `(Mil/2/–)`.

### Fixed

- **Grade missing from the item tag** — about 200 components showed a dash
  instead of the grade, because the German translation calls it "Güteklasse"
  or "Güte" there. After the update and a restart of Star Citizen it shows.

## v4.4.1 - 2026-10-15

> The buttons on the Basetool page do what they say again — and the "Unit
> demand" tab only shows up when it is switched on.

### Fixed

- **Basetool: buttons without effect** — "Remove them in the Basetool too"
  for blueprints removed here picked up the ship list, and a release that
  came in while a sync was running got lost. Now every choice arrives, the
  footer confirms it, and the sync runs right after.
- **"Unit demand" despite the switch being off** — the tab sat in the bar
  although the area was off, and a click only led back to the connection.

## v4.4.0 - 2026-10-15

> A tidier tab bar: everything about the KRT Profit Basetool now sits in its
> own group right below Blueprints — and if you don't need it, hide it as a
> module. Jumping in from the overview leaves only the matching group open.

### Improved

- **Basetool in one place** — in the tab view the KRT Profit Basetool now has
  its own group right below Blueprints, with "Connection & sync" and "Unit
  demand". In the card view the Basetool area also sits right after
  Blueprints.
- **Basetool as a module** — under *Settings → Modules* it can be hidden like
  Trade or Salvage; the same switch applies to both views.
- **From the overview into the tab bar** — opening a page from the overview
  leaves only its group expanded in the bar. A click right in the bar works as
  before.
- **Report a problem: buttons always in view** — "Send error report", "GitHub
- **Answers in the overlay:** When one of your reports gets a new answer, the open overlay shows a line above the tabs, a note with the title and a number at the tab of the notes. A click opens "My reports". The text of the answer never stands in the overlay. You can switch it off in the settings of the overlay.
- **Overlay, new notes:** What arrives while the overlay is folded or hidden still counts as new when you open it, also without tabs.
  issue" and "Copy details" sit fixed at the top below the heading and no
  longer scroll away.

## v4.3.0 - 2026-10-14

> A picture often says more than a sentence: you can now add screenshots to
> the bug report, and "Send" delivers them straight to the developer. The
> report also shows where in the program an error happened — so most of them
> can be found on the first try.

### New

- **Images in the bug report** — on the *Report a problem* page you can
  attach up to four images (PNG or JPG) and remove each one again. They only
  go out with "Send", exactly as they are; hidden extra data such as the
  location a photo was taken and the file name do not go along. Nothing is
  ever attached on its own. Suggested by Parsul (KRT)

### Improved

- **Bug report shows where an error happened** — errors from the
  running version now list the last places in the program where it occurred,
  with paths that leave out your name. Errors from older versions get just
  one line. Reported by Parsul (KRT)

## v4.2.3 - 2026-10-14

> One more small fix: closing the main window no longer leaves needless
> entries in the bug report.

### Fixed

- **Error entries when closing the main window** — right after closing,
  background work (preparing pages, the footer text) still reached into the
  window and left `TclError` entries in the bug report. Reported by Parsul
  (KRT)

## v4.2.2 - 2026-10-14

> A fix for everyone whose "Documents" folder lives in OneDrive and is guarded
> by Windows' controlled folder access: Verse-Kit no longer knocks there on
> every start once your data folder lives somewhere else.

### Fixed

- **Blocked access to the old folder** — if you moved your data folder out of
  "Documents" and have controlled folder access switched on, Windows reported
  a blocked access on every start: Verse-Kit kept trying to leave a pointer to
  the new folder there. A locked folder is now left alone, and the bug report
  names the lock. Reported by Parsul (KRT)

## v4.2.1 - 2026-10-12

> A small fix for the Basetool sync: after closing the main window, no
> needless entry ends up in the bug report anymore.

### Fixed

- **Basetool sync with the main window closed** — the sync tried to rebuild
  the "Demand" page of a window that was already closed and logged an error
  doing so.

## v4.2.0 - 2026-10-12

> Trading with the full picture: enter in the cargo hold what you paid per
> SCU, and Verse-Kit shows your profit — per item and at every selling
> location. And when a refinery job is done, Windows or Linux now tells you
> too, not just the overlay.

### New

- **Profit in the cargo hold** — a new, optional "Paid per SCU" field. The
  table shows the profit per item at the best known buying location, with
  "Profit up to" underneath. Add to the same stack at a different price and
  Verse-Kit works out the average.
- **Profit per selling location** — under "Buy & Sell", every location shows
  below its revenue what selling there earns you.
- **System notification when refining is done** — besides the line in the
  overlay, a notification from Windows (at the icon next to the clock) or
  Linux (`notify-send`). Can be switched off under Settings → General.

## v4.1.7 - 2026-10-12

> This version makes Verse-Kit safer. A backup from someone else can no longer
> bring programs that run by themselves when the game starts, updates only
> come from the project itself, and Verse-Kit only opens real web addresses
> in the browser.

### Fixed

- **Restoring a backup no longer starts foreign programs** — startup programs
  from a backup arrive switched off, and a custom launch command for Star
  Citizen is not taken over. Anything already switched on here in exactly the
  same way stays on. After restoring, Verse-Kit shows what was switched off;
  check and switch it on under "For advanced users" → "Startup programs".
  A custom translation address is not taken over from a backup either.
  Program files from a backup are not restored, and a game folder that does
  not point to a local drive is cleared.
- **Updates only from the project itself** — Verse-Kit only downloads updates
  from Verse-Kit's own releases on GitHub, even if a cache claims otherwise.
- **Only web addresses in the browser** — Verse-Kit only opens addresses
  starting with `http://` or `https://`. Addresses sent by the Basetool
  (sign-in, confirmation) must belong to the Basetool.
- **Game texts stay clean** — a line break in data from scmdb can no longer
  write extra lines into the game's language file.

## v4.1.6 - 2026-10-12

> The blueprint list has a tidier header: the small "Save file …" button is
> gone. Verse-Kit still keeps your files for the Profit Basetool and scmdb.net
> up to date on its own.

### Improved

- **Tidier header in the blueprint list** — the "Save file …" button is gone.
  The files for the Profit Basetool and scmdb.net are still under *Settings →
  Backup & reset → Export inventory*; they update on their own with every new
  blueprint anyway.

## v4.1.5 - 2026-10-11

> After a game patch, Verse-Kit fetches the newest version of your
> translation right away instead of waiting up to an hour — and then checks
> every ten minutes until it arrives. Switching between card view and tab view
> now works without reloading.

### Improved

- **Translation right after the game patch** — Verse-Kit notices a patch
  immediately, even one that ran while Verse-Kit was closed, and fetches the
  newest version of the chosen translation. If it has not caught up yet, it
  checks again every ten minutes.
- **Switching views without reloading** — when switching between card view and
  tab view all pages stay as they are; only the sidebar, the band and the
  start page change. Before, everything was rebuilt afterwards and the window
  stuttered for a few seconds. Reported by Drachennarr

### Fixed

- **`@…` placeholders in the game after a patch** — while the chosen
  translation does not know the new game version yet, the new texts show in
  English for now instead of, say, `@IASI_JOURNAL_TITLE`. Once its new version
  arrives, it takes over again. Reported by Bushwick4712 (KRT)

## v4.1.4 - 2026-10-11

> Switching between the card view and the tab view is noticeably faster: the
> new view appears right away, and the old one is cleared away in the
> background afterwards.

### Improved

- **Switching views without a freeze** — when switching between card view and
  tab view (and after changing the language or font size) the window stood
  still for several seconds until the old view was taken down. Now the new
  one appears right away. Reported by Drachennarr

## v4.1.3 - 2026-10-11

> A small fix: toggle switches that rebuild their page when flipped no longer
> leave an entry in the error log.

### Fixed

- A toggle switch that rebuilds its own page when flipped wrote an error to the
  log afterwards — which then showed up in every problem report.

## v4.1.2 - 2026-10-11

> The anonymous usage count now also covers what came with 4.0: whether the
> card view or the tab view is used, which start-page tiles are hidden, and
> how often the new buttons are used. As always without any ID and can be
> switched off.

### Improved

- **Count usage** now also reports whether you use the card view or the tab
  view, which start-page tiles you have hidden and whether the Basetool area
  is on. It also counts how often the buttons on the cards (Sync now, refinery
  scanner, mining scanner, translation) and the "What's new" gallery are
  used — only the number, nothing about you. Listed in full in the privacy
  policy; can be switched off under *Settings → General → Count usage*.

## v4.1.1 - 2026-10-11

> Better protection for your data: Verse-Kit saves your collection, storage
> and logs so that nothing is lost in a crash, and restores a damaged file
> from the previous version. Plus less freezing and fewer silent errors.

### Improved

- **Your data is better protected** — collection, both storages, contract
  log, watchlist, hangar, play time and statistics: if a file is damaged,
  Verse-Kit moves it aside, restores the previous version and writes it to
  the error log, instead of silently carrying on with an empty state. Saving
  never leaves a moment without the main file. Found by Drachennarr (KRT)
- **The game's controls and graphics** are written so that the file is never
  left half-written or empty, even if writing fails. Found by Drachennarr
  (KRT)
- **Windows no longer freeze** while fetching the catalogue, sending an error
  report or checking the translation. Found by Drachennarr (KRT)
- **The error log** counts a repeated error instead of filling every slot
  with it — other errors stay visible. Found by Drachennarr (KRT)

### Fixed

- **Feedback from the background got lost** — such as update progress, the
  stick button while binding, or fresh statistics while another window was
  open. Found by Drachennarr (KRT)
- **Two settings saved at the same time** could overwrite each other. Found
  by Drachennarr (KRT)
- **Linux: autostart** did not start when the AppImage was in a folder with
  spaces. Found by Drachennarr (KRT)
- **Linux: an update** only swaps the AppImage with a verified checksum.
  Found by Drachennarr (KRT)
- **scmdb connection:** a foreign website can no longer read the events
  through a name redirected to your computer. Found by Drachennarr (KRT)
- **Error report:** if redacting a value fails, a placeholder goes out
  instead of the plain text. Found by Drachennarr (KRT)

## v4.1.0 - 2026-10-11

> Verse-Kit now knows where you are and how often you got caught: the
> overview and the overlay show your location, and the statistics count your
> deaths and lost ships — all from your own game logs.

### New

- **Deaths in the statistics** — the overview now counts your deaths and lost
  ships, with your last death and the ship you lose most often. A death counts
  when the game creates your own body; a destroyed ship you get out of alive
  is not one. Works in every game language, and existing logs are read once
  more. Suggested by Drachennarr (KRT)
- **Location on the overview and in the overlay** — a new tile shows which
  station, city or outpost you are at, since when, and where you last left
  from; the overlay shows the place in one line while the game is running. The game
  names a place in its log only as a number; Verse-Kit learns the name from
  your logs once you have opened your inventory there. Suggested by
  Drachennarr (KRT)

## v4.0.3 - 2026-10-11

> Graphics settings now arrive even while Star Citizen is running: Verse-Kit
> queues them and writes them once the game is closed.

### Fixed

- **Graphics settings did not reach the game** — while Star Citizen was
  running, Verse-Kit was not allowed to write (the game overwrites the file
  itself), and that was hard to see. "Write to the game" now sits fixed at the
  top of the graphics page, next to what has not been written yet. If the game
  is running, Verse-Kit queues the changes and writes them by itself as soon as
  it is closed; they apply on the next start. Queued changes are no longer lost
  when you switch pages

## v4.0.2 - 2026-10-11

> The thanks page describes one of the translations correctly again.

### Fixed

- **Thanks page: text on a translation** — it dated from when it was the
  only translation. It now says it is one of the translations Verse-Kit
  offers to choose from

## v4.0.1 - 2026-10-11

> Cards now grow with their text.

### Fixed

- **Squashed Open button** — after returning to the start page from another
  page, cards with longer text showed "Open" as a thin line. The card now
  grows with its text, and the buttons of a row still line up

## v4.0.0 - 2026-10-11

> Verse-Kit 4.0 brings a second way to find your way around: the card view.
> Every area as a card with a short explanation, your most-used pages pinned
> to the start page, and everything in one place for units in the KRT Profit
> Basetool. Like the tabs on the left? Keep them — switch at the top right.

> [!important]
> Existing installations stay in tab view; card view is one click away at
> the top right. What's new, Backup and Report a problem now sit at the
> bottom right, Update & About is reached via "Update" at the top right.

### New

- **Card view** — every area as a card with a short explanation. One click
  opens the area with its pages, another opens the page; a path line at the
  top shows where you are, and the house takes you back to the start page.
  Switch between card view and tab view at the top right. New installations
  start with cards, existing ones keep their tabs
- **Your cards** — with the pin on every sub-card and next to every page
  heading you pin pages to the start page and drag them into the order that
  suits you
- **Basetool as its own card** — connection, demand, storage, cargo hold,
  hangar and blueprints for units in the KRT Profit Basetool bundled in one
  place; can be hidden via "Customise start page"

### Improved

- **Buttons right on the cards** — Scan on the refinery tile and the
  refinery scanner on the material storage cards (reads the refinery
  terminal as soon as you switch to the game), the mining scanner on/off on
  the mining card (green while it is on), Check and Reload on the
  translation card
- **Sync now as its own card** in the Basetool area — with an explanation
  of what is synced and when it happens by itself
- **Sync now at the top of every Basetool page** — material storage, cargo
  hold, hangar, blueprint list and demand have the button next to the
  heading as soon as syncing is switched on
- **Three tiles side by side** — "At a glance" makes better use of the width
- **Customise start page** — at the top right next to the heading: show or
  hide main areas, choose tiles and decide whether "At a glance" or "Your
  cards" comes first. The selection opens right above the tiles
- **Tidier footer** — Backup and What's new now sit at the bottom next to
  "Report a problem"; the "Close" button is gone, the window closes via the X. In
  card view, logo, RSI Launcher, coffee and Discord sit in a band above the
  status bar
- **Info** — now holds only game values, server status and thanks; What's
  new, About and Diagnostics are reachable from the header and footer
- **Signatures the other way round** — type a resource on the mining page,
  e.g. Quantanium, and the signatures for 1, 2, 3 … rocks appear below

### Fixed

- **Signature without a match** — the hint showed "10 %%" instead of "10 %"

## v3.98.2 - 2026-10-10

> Contracts in the overlay are now right with a group and after a server
> change too, and Verse-Kit opens on the overview.

### Improved

- **Start on the overview** — when the main window opens at start-up, after
  an update or via "Open Verse-Kit" in the tray, it now lands on the overview instead
  of the blueprint list. The setup wizard ends with "Open overview" too
- **Contracts after a server change** — if a contract stays silent after the
  change, it shows greyed out as "probably gone" and disappears when the game
  closes. If it shows up again, it is back to normal

### Fixed

- **Shared contracts** — a contract shared by your group showed as running in
  the overlay even if you never accepted it. It now appears once you accept it
- **Hide a contract** — a hidden contract came back every time Verse-Kit
  restarted. It now stays hidden
- **Overview: moving tiles** — afterwards the view sat on an empty spot and
  you had to scroll first

## v3.98.1 - 2026-10-10

> The translation tile now fits with large fonts too.

### Fixed

- **Overview: translation tile** — the translation picker was cut off on the
  right with large fonts

## v3.98.0 - 2026-10-10

> Verse-Kit now has a start page: blueprints, storage, refinery, translation
> and your PC at a glance, in tiles you arrange yourself. The refinery counts
> down your jobs and pings you in the overlay when they're done. And graphics
> can now be set area by area.

### New

- **Overview** — a start page with the essentials at a glance: game,
  blueprints with progress, translation per channel (switch it right there),
  playtime, your PC according to the game, the state of servers, Basetool
  and updates, your storage, open contracts with blueprints, new this patch,
  the watchlist, unit demand, your latest finds and the last backup. Tiles
  can be shown, hidden and rearranged by dragging. The gear
  in the overlay now opens this page, and from there one click checks for a
  new translation
- **Refinery timer** — Ctrl+Alt+R at the terminal now also reads the time
  left on every running job. The overview counts it down, and the overlay
  tells you as soon as a job is done (Windows only)
- **Report a problem on every page** — a red button in the footer leads
  straight to the error report

### Improved

- **Graphics: quality per area** — set object detail, shadows, textures,
  clouds and the other areas one by one, with exactly the levels the game
  knows for each area. Overall quality sets every area the way the game does
  at that level
- **Graphics: commands from user.cfg** — limit the frame rate, the frame rate
  in background and the in-game performance display can now be set on the
  graphics page
- **Translations up to date sooner** — Verse-Kit checks for a new translation
  after every game session and hourly in between, instead of every six hours

## v3.97.1 - 2026-10-10

> Two clarifications on the new graphics page.

### Fixed

- **Graphics: rating heading** — it now says what the bar shows: how the
  game rates your PC
- **Graphics: footer** — this page now says that changes only apply with
  "Write to the game", not right away

## v3.97.0 - 2026-10-10

> Set your graphics without starting the game — with the rating the game
> itself gives your PC, and a hint on what to turn down first. Plus your
> unit's demand from the KRT Profit Basetool, the refinery terminal on a
> shortcut, and all game settings in one group.

### New

- **Unit demand** — under Workshop you see what your unit's open orders in
  the KRT Profit Basetool still need: materials with a quality floor and
  items, next to what you have in stock and whether you own the blueprint.
  The tab only appears with a Basetool connection (Settings → Basetool →
  “Unit demand”). Read only and anonymous; none of it is saved. While
  mining, the overlay tells you under the scan signature whether your unit is
  looking for that ore
- **Read the refinery with a shortcut** — Ctrl+Alt+R reads the refinery
  terminal in game, then the storage opens with the lines it read. Can be
  changed under Settings → Overlay (Windows only)
- **Animal parts and more plants in storage** — Kopion Horn, Marok Gem,
  Valakkar Fang, Ranta Dung, Quasi Grazer egg and tongue and more plants can
  now be added with quality. Verse-Kit reads the list from your game after
  every patch
- **Graphics** — set the renderer (Vulkan/DirectX 11), window mode, VSync,
  upscaling with its technique and model, motion blur, film grain, sharpening
  and chromatic aberration without starting the game. Verse-Kit only writes
  while the game is closed and backs up the file first. Above it you see what
  the game measures about your PC: performance index and its rating from Low
  to Ultra, plus which of your settings sit above or below what the game
  suggests for your PC. Suggested by Blackd0g84 (KRT)
- **What's new as a gallery** — after an update Verse-Kit shows the main new
  features once, with a picture, a short text and the way there; "Take a
  look" jumps straight to the page. Once closed, it only comes back with the
  next update
- **FAQ on the website** — connecting scmdb.net, the Windows warning,
  shortcuts, backing up your data, connecting the Basetool

### Improved

- **Game settings in their own group** — Game, Translation, Field of view,
  Controls, Axes & curves and clearing the shader cache now sit together in
  the sidebar. The shader cache has its own tab instead of a button at the
  bottom of *Backup & reset*. Suggested by Blackd0g84 (KRT)
- **Plants, animal parts, Saldynium and Jaclium count in pieces**, no longer
  in SCU — as in game
- **Buy & sell: priced per piece** — gems, Saldynium, Jaclium, animal parts
  and plants get their own block with the price per piece (Saldynium: about
  34,000 aUEC instead of 34 million “per SCU”). Verse-Kit reads the piece
  size from your game
- **What to farm counts per box** — at the fabricator an ingredient comes
  from one box; two boxes of 2 SCU no longer make a portion of 3 SCU
- **Sharp rendering on by default** — with Windows scaling above 100 %,
  Verse-Kit is crisp. Reported by greluc

### Fixed

- **Wrong manufacturer on some parts** — Elsen, Fresnel LMG, Glacis,
  Holdstrong, Lawson, Stellate and Thlilye now show the manufacturer the game
  names
- **Usage report after a connection error** — the next attempt comes after
  ten minutes instead of an hour

## v3.96.1 - 2026-10-07

> A changed check interval now applies at once and sits visibly on the
> “General” page. If the window freezes, the error report shows for how long
> and what was running in the background at that moment.

### Improved

- **Game.log check interval under “General”** — how often Verse-Kit looks at
  Game.log (1 to 60 seconds, default 3) is now on the “General” page instead
  of tucked away under “Detection”. Suggested by sotth

### Fixed

- **A changed check interval only applied after a restart** — the window
  confirmed the new value at once, but Verse-Kit kept looking at the old pace
  until the next start. It applies at once now
- **The error report shows when the window hangs** — if the interface stands
  still for more than two seconds, the report says for how long and what was
  running in the background at that moment. Reported by sotth

## v3.96.0 - 2026-10-06

> Updates no longer fail silently because of an old log file, and Verse-Kit
> no longer seems to close for no reason: if an update arrives right after
> starting or does not succeed, the main window opens and says what
> happened. The error report now also shows what went on during the last
> update attempt.

### Fixed

- **Update aborted at once, Verse-Kit closed** — if an old file in its own
  folder could not be overwritten (for example because it was hidden), every
  update failed without installing anything. Such files are overwritten
  again now, which also covers the start trace, error log and version
  check. Reported by Haldjas
- **No restart loop** — after a failed automatic update, the same version is
  not retried by itself for a day; by hand it works any time. Reported by
  Haldjas

### Improved

- **Automatic update right after starting** — the new version then opens the
  main window and says which version it updated to, instead of carrying on
  invisibly. The same after an update that did not succeed. Reported by
  Haldjas
- **Error report shows the last update attempt** — the update helper's log,
  the setup outcome, a leftover run marker, when new versions were last
  checked, and whether own files cannot be overwritten (read-only, hidden).
  Reported by Haldjas

## v3.95.1 - 2026-10-05

> Components show their size in the name again with the Luftwerft
> translation too, so "Glacier (Mil/1/A)" instead of "Glacier (Mil/–/A)".

### Fixed

- **Size in the tag after the name** — now also read when the translation
  writes it without the "S" ("Size: 1")

## v3.95.0 - 2026-10-05

> The material storage now counts in crates, just like the game. Every
> portion you craft comes from a single crate that holds enough, and leftovers
> too small to use are marked "sell only".

### New

- **Crates in the material storage** — every entry stays its own crate, even
  with the same material, quality and location; such crates sit under one
  summary line you can unfold
- **"Leftover — sell only"** — a crate too small for any recipe is marked in
  yellow

### Improved

- **Crafting like at the terminal** — each portion comes from one crate that
  holds all of it; at equal quality the smallest one that fits. "Best" and
  "Worst material" pick per crate as well instead of mixing qualities
- **Available and missing amounts** only count crates that hold a portion

## v3.94.3 - 2026-10-05

> The Verse-Kit note in the game's main menu now takes a single line — the
> menu no longer shifts.

### Fixed

- **Main menu pushed down** — name and address share one line with no blank
  line before it; the version box no longer covers "Join the universe"

## v3.94.2 - 2026-10-05

> The quality sliders now sit right below "Crafted" — set and deduct
> without scrolling.

### Fixed

- **Sliders too far down** — fill buttons and quality sliders sit right
  below "Crafted — deduct from stock", before the ingredient list; the item's
  values follow at the end

## v3.94.1 - 2026-10-05

> In crafting, everything you operate now sits together: set the quality,
> best or worst material, crafted — without scrolling. The values follow
> below.

### Improved

- **More compact crafting** — fill buttons, quality sliders and "Crafted —
  deduct from stock" sit right below each other, the item's values below
- **Shorter texts** in the expanded recipe

## v3.94.0 - 2026-10-05

> The refinery scanner now learns every digit from your corrections: with
> each line you type in, it reads the terminal font more reliably — and what
> it cannot recognise for sure, it does not guess.

### Improved

- **Learning for all digits** — values you type in teach the scanner every
  digit; it reads unsure cells on its own with them, including a mixed-up 3
  and 5 or a number the text recognition could not read at all
- **No wrong value marked as sure** — 0 and 8 only count as recognised when
  they clearly differ, otherwise the line stays marked for checking

## v3.93.2 - 2026-10-05

> The refinery scanner no longer leaves out lines: even what it could only
> partly read lands in the field — an unreadable number as "?" to fill in.

### Fixed

- **Lines missing from the field** — lines whose numbers the readings got
  differently or only as letters now appear as a suggestion; a number that
  could not be read shows as "?"
- **Number in the wrong column** — when the quality was only read as
  letters, the yield slipped into the quality
- **Verse-Kit missing from the game's main menu** — with the Luftwerft
  translation, the name and web address show in the version box again

## v3.93.1 - 2026-10-05

> The refinery scanner reads as well as before and better: lines it could
> not read reliably now land in the field as a suggestion instead of going
> missing.

### Improved

- **Sharper reading** — the terminal image is enlarged in high quality
  again, so the scanner reads more numbers reliably
- **Unsure lines as suggestions** — they appear in the field with the best
  reading and are listed for checking; what you correct, the scanner learns

### Fixed

- **"No refinery list could be found" although a work order was found** —
  the message only appears when there really was no list on the screen

## v3.93.0 - 2026-10-05

> "Read screen" is back: the refinery scanner reads the terminal again, now
> without going through PowerShell, and tells you which work order is done.
> Plus a filter for everything you added to farming.

### New

- **"Read screen" is on again** — text recognition now runs inside
  Verse-Kit, without starting a helper program that antivirus tools mistook
  for an attack
- **Finished work orders recognised** — the selection shows "Completed" or
  "Still processing" in front of every work order read
- **The scanner learns from your corrections** — when you type in a line it
  could not read reliably, it remembers the digits; over time it reads the
  terminal font's 0 and 8 reliably on its own

- **"farming" filter in the blueprint list** — shows only the blueprints you
  added to farming; one click on the diamond removes one again

### Improved

- **"watching" is now called "watchlist"** — the same name as everywhere else
  in the tool

### Fixed

- **Material storage in a narrow window** — amount and quality for a single
  entry ran past the edge

## v3.92.1 - 2026-10-05

> Searching feels smooth again: what you type shows up in the field right
> away, and the blueprint list switches to the results without a blank
> screen in between.

### Fixed

- Typing in search fields responds instantly, and the blueprint list builds
  much faster — the old list stays visible until the new one is ready
- The first letter is no longer lost or left grey when you type over
  selected text in a field
- The blueprint list's match counter is no longer cut off or shown with
  leftovers of the old number while typing
- "My hangar" and "Controls" also filter much faster while typing and no
  longer freeze the window

## v3.92.0 - 2026-10-05

> Where is gold cheapest? The "Selling" tab is now called "Buy & Sell" and
> answers that too — no detour to a website. Switch at the top, search a
> commodity, and the terminals are listed, cheapest place first.

### New

- **Buy & Sell** — the "Selling" tab is now called that and has a **Sell |
  Buy** switch at the top; your choice is remembered
- **Buy:** search a commodity and see which terminals sell it — cheapest
  place first, with price per SCU, location and system, stock level (empty
  and nearly empty in red), box sizes and the age of the report
- **Buy without a search:** the cheapest buy price per commodity, on top
  what leaves the biggest margin when resold — with **All goods | From
  mining** just like selling

### Improved

- The signature scanner uses far less CPU: once it has found the signature
  it only searches around it, and it checks less often while none is
  visible. The game runs smoother, and detection is unchanged.

### Fixed

- Blueprints are ticked off again when the translation also translates the
  item name (for example "Helix II Bergbaulaser" instead of "Helix II
  Mining Laser"). Blueprints already saved that way are matched on the next
  start.

## v3.91.2 - 2026-10-05

> Typing in the search fields no longer stutters: the list is rebuilt once
> you pause briefly, no longer between two letters.

### Fixed

- **Search fields stuttered while typing** — blueprint list, crafting,
  shops, selling, storage, hangar and mining rebuilt their results after a
  200 ms pause, i.e. in the middle of a word; each rebuild held up input
  for up to two seconds. The search now waits 400 ms, and the blueprint
  list rebuilds its rows hidden

## v3.91.1 - 2026-10-05

> Windows Defender wrongly reported Verse-Kit as a trojan and removed it.
> The trigger was the refinery scanner's text recognition — it is switched
> off until there is a way no antivirus misreads.

> [!important]
> If Windows removed Verse-Kit: install this version again. The refinery
> button "Read screen" only says it is switched off for now — typing the
> lines works as before.

### Fixed

- **Windows Defender reported Verse-Kit as a trojan** — the refinery
  scanner no longer starts text recognition in the background. Reported by
  Parsul (KRT)

## v3.91.0 - 2026-10-05

> The refinery scanner now prefers reading too little over reading wrong:
> numbers where the terminal font allows mix-ups are left for you to type in.
> And when several jobs are on screen, you choose which one goes into
> storage.

### New

- **Refinery scanner: several jobs** — if two job cards sit side by side,
  the scanner reads both and shows one button per job with its first
  resources and the total; the chosen one goes into the field

### Fixed

- **Refinery scanner filled in wrong numbers** — the terminal font's zero
  was read as 8. Numbers with 0 or 8 are now listed as "not read reliably"
  and are no longer filled in

## v3.90.0 - 2026-10-04

> Whatever belongs to the KRT Profit Basetool is now recognisable at a
> glance: its buttons wear the Basetool's orange.

### Improved

- **Basetool buttons in KRT orange** — "Sync now" in the storage, the
  buttons on the Basetool page and the Basetool-format export, in every
  colour scheme

## v3.89.0 - 2026-10-04

> In the material storage you now open what you actually use: the single
> entry, the refinery yield with the scanner, or both. And no button at the
> bottom is cut off any more.

### Improved

- **Material storage: single entry can be folded** — like the refinery
  yield; each block remembers whether it is open. Correcting an item opens
  the entry on its own
- **Refinery scanner: picture for the bug report** — if a reading was empty
  or unsure, Verse-Kit keeps the picture (the last three) and sends it along
  when you send a bug report with images. Found: only the terminal's table;
  nothing found: the game picture, scaled down
- **Refinery scanner reads more carefully** — a number only counts if all
  readings see it the same; otherwise the resource is listed as "not read
  reliably"

### Fixed

- **"Clear stock" was cut off** — "Sync now" and "Clear stock" now sit
  in a row of their own
- **Refinery scanner on wide screens** — it now finds the terminal on the
  whole picture by itself, also on 32:9, and leaves out the station profile
  to its left

## v3.88.0 - 2026-10-04

> No more typing at the refinery terminal: Verse-Kit reads the screen and
> puts the yield into the field for you to check — nothing is added until
> you click. The material storage is more compact, shows amounts like the
> game and syncs with the Basetool at the press of a button.

### New

- **Refinery: "Read screen"** — reads the refinery terminal with Windows'
  text recognition and puts material, quality and amount into the "Enter
  refinery yield" field. Nothing goes into storage before you press "Add
  entries"; lines that could not be read reliably are named instead of
  guessed. Windows only for now
- **Material storage: "Sync now"** — syncs the storage with the KRT Profit
  Basetool right away; the button only appears while the storage sync is
  connected
- **Count usage** — the daily report now also counts how often you added to
  the storage by hand, added a yield, read the screen or synced. Only the
  count, no amounts or names
- **Verse-Kit in the main menu** — the game's version box now shows the
  Verse-Kit version and address, below the lines of other tools, which stay
  untouched

### Improved

- **In-game notes come back right away** — if another tool rewrites the
  game's text file, Verse-Kit adds its notes again within seconds instead of
  hours

- **Material storage: amounts like in the game** — SCU show three decimals
  (0.020 · 3.960), whole amounts without
- **Material storage: gems first** — piece goods stand as their own block at
  the top, SCU goods below; the column sort applies within each block
- **Material storage: more compact** — amount and quality sit side by side,
  the doubled explanation at the top is gone

### Fixed

- **Known errors in CIG's game data corrected** — where the game data is
  demonstrably off, Verse-Kit uses the intended value and says so: Aztalan
  legs (damage mitigation at quality 0 ×0.9 instead of ×9), the DayBreak
  blueprint (listed as FullForce), reputation for the Red Wind contract
  "Straightforward Cargo Recovery" (Red Wind Linehaul instead of Citizens
  For Prosperity) and the LH86 magazine from the NorthRock boss pool
- **Reputation data reloaded on every update of the notes** — it now only
  loads again when the game version changes

## v3.87.1 - 2026-10-04

> On very wide screens the neutral field of view cannot be set in the game
> at all. The FOV page now says so instead of naming a value to enter and an
> impossible seating distance.

### Fixed

- **FOV page on 32:9** — if the neutral value is below the lowest the game
  allows, it reads "not reachable" with the advice to use the lowest value;
  at the lowest value it says "Good"

## v3.87.0 - 2026-10-04

> Selling now shows everything you can mine at the push of a button, sorted
> by value — no more Riccite left behind. New ships keep their proper names
> after a patch, the update check works again on machines missing a
> certificate, and the FOV page now reads the game's value correctly.

> [!important]
> If you haven't seen an update notice in weeks: download and install this
> version once by hand — after that, updates arrive on their own again.

### New

- **Selling: "All goods" and "From mining"** — the second button lists every
  ore you can mine, complete and sorted by price

### Fixed

- **FOV page compared two different angles** — the game's value now reads
  the same as "Field of View" in the menu, and the rating is right. If the
  neutral value is below what the game allows, it says so

- **New ships shown as `@vehicle_Name…` in the fleet manager** — if you set
  up the original texts, they are refreshed from the game after every patch.
  Reported by Bushwick4712 (KRT)
- **Update check silently failed over a missing certificate** — it now
  falls back to the Windows connection and finds new versions again.
  Reported by Bushwick4712 (KRT)
- **Cut-off values in crafting** — with large fonts, factor and range sit
  below the slider instead of being cut off on the right
- **"Impact Force" is the damage** — crafting now calls the property
  "Damage (Impact Force)", and "Laser Power" on mining lasers, as the game
  does. Reported by Bushwick4712 (KRT)
- **MaxOx weapons were listed under Aegis Dynamics** — NDB and NN weapons
  now show their real manufacturer

## v3.86.1 - 2026-10-04

> "Still missing" shows only what your ships need again.

### Fixed

- **Blueprints added for crafting under "Still missing"** — what you add
  for crafting now only shows under "What to farm", no longer as a ship part

## v3.86.0 - 2026-10-04

> The blueprint list now explains its marks itself: a legend at the top
> stays put while you scroll, and the star and the farming mark are the
> same size and sit in the same spot on every row. In the hangar a search
> field finds your ships, no more scrolling.

### New

- **Legend in the blueprint list** — star, farming mark and starter
  blueprint are explained at the top and stay visible while scrolling
- **Search field in the hangar** — fixed at the top above the list, finds
  ships by name and by your own in-game name

### Improved

- **Star and farming mark the same size** — both sit in the same spot on
  every row, even when one of them is missing
- **Only what you can craft can be added to farming** — the mark appears
  only on blueprints you own; listed ones can still be removed
- **Starter blueprints get their own mark** — a gift instead of the diamond,
  which now stands for farming
- **Shorter hangar intro** — the texts at the top are cut down to what you
  need

### Fixed

- **Farming mark there one moment, gone the next** — the mark jumped to a
  different spot depending on the row
- **Match count cut off** — the number next to the filter fields is shown in
  full again
- **Named ship without a name field** — a ship you already gave an in-game
  name can be renamed again (e.g. the F7C-M Super Hornet Mk II)

## v3.85.0 - 2026-10-04

> Add to the farming list straight from the blueprint list — and see on
> every row what is already on it. Plus one name, spelled the same
> everywhere.

### New

- **Add to farming list in the blueprint list** — every blueprint you own
  has a mark: one click adds it with its materials to "What to farm", a
  second click removes it. Listed ones show in the brand colour

### Improved

- **Typing in the blueprint list** — the watchlist is no longer read again
  for every row while filtering

### Fixed

- **"On the list" cut off** — in crafting the note now sits on its own line
  below the buttons

- **Consistent name** — every text now says Verse-Kit, not one way here
  and another there
- **Sharp rendering without the test label** — the option is finished and
  now says so

## v3.84.0 - 2026-10-04

> Less waiting when switching: the hangar builds its ships piece by piece,
> large game files are only read again when they changed, and every page
> switch is a little lighter.

### Improved

- **Faster hangar** — ship cards appear step by step, the first ones right
  away, the rest as you scroll. Ship names from the game's language file are
  only read again when the file changed — also after closing and reopening
  the window
- **Faster controls page** — the game's language file is no longer read on
  every build
- **Every page switch lighter** — the logging for the error report no
  longer slows down switching

## v3.83.0 - 2026-10-04

> Faster switching: Verse-Kit now builds pages ahead while you are idle —
> click one and it is already there. While Star Citizen runs, it waits.

### Improved

- **Pages are there right away** — while the window is open and you are
  not clicking, Verse-Kit builds the remaining pages one by one, most used
  first. Any input comes first, and nothing is built while Star Citizen is
  running

## v3.82.0 - 2026-10-04

> One look across the whole program: every list now has stripes, so rows
> are easier to tell apart. Filters also reset with one click, and the
> program calls itself Verse-Kit everywhere.

### Improved

- **Stripes in every list** — from the second row on, every other row is
  lighter: Mining, Refineries, Crafting including ingredients, Shops, What
  to farm, Still missing, Loadout, Dismantling, Missions & log, Blueprint
  list, Blueprint progress, Statistics, Controls, Axes, Patch changes and
  Server status
- **Mining tidied up** — the signature tools at the top, search, filters and
  the list below. The search fields in Mining and Crafting span the full
  width and say inside the field what goes there
- **Every input field says what goes in** — storage, cargo hold, selling,
  hangar, wishlist, salvage, shops, dismantling, loadout, settings, setup
  and digit teaching show a hint with an example in the empty field; search
  fields have no caption beside them

### Fixed

- **Reset was missing in the filters** — in Crafting, Mining and the other
  pages with drop-downs, "Reset" appears on the right as soon as something
  is selected
- **"Fits none of your ships" on armour** — the note now only shows for
  ship components; armour, clothing and FPS weapons no longer get it
- **Old name in the texts** — where it said "the watcher", it now says
  Verse-Kit

## v3.81.0 - 2026-10-04

> SCU or cSCU? VerseKit now makes sure refinery numbers do not land in
> storage a hundred times too large. Shops show from the start that ships
> are there too, and the sidebar is sorted anew.

### New

- **Unit right in the line** — when adding a refinery yield, a line may
  name its own unit (`Stileron 330 43 cSCU`). It then applies whatever is
  set above
- **Warning on a mixed-up unit** — an amount of 100 SCU or more, or a
  decimal in cSCU, gets a hint before it is added. While typing, the form
  also shows what lands in storage (`= 0,43 SCU in stock`)

### Improved

- **Shops show the ships** — with nothing typed, every section is listed to
  click, ships first. The search field says "item, ship or manufacturer",
  and the count line names parts and ships
- **Sidebar sorted anew** — the workshop follows the flow: Crafting, What to
  farm, Material storage, Mining, Refineries. Shops now sit under
  "Trading & buying"
- **Stripes in storage** — in material storage and the cargo hold, every
  second row from the second one on is lighter, folded or unfolded. The
  entry you are editing stands out once more

## v3.80.0 - 2026-10-04

> Best and worst material now work exactly like the fabricator terminal:
> if one quality is not enough, the next one fills up. Material storage
> shows the unit at every amount, and unfolding keeps the list where you
> were.

### Improved

- **Best / Worst material like in the game** — if the best (or worst)
  quality does not cover the amount, the next one fills up. The slider shows
  the average quality, "you have" counts your whole stock, and deduction
  follows exactly that order. Changing the count recalculates
- **Unit at every amount in material storage** — SCU or pieces right next
  to the number
- **Ingredient lines in crafting** — the quality note and buy price sit on
  their own line and no longer slide over the material name

### Fixed

- **Page jumped to the top when unfolding** — in Mining, in material
  storage and wherever something unfolds or gets deleted, the clicked line
  now stays in place
- **Cut-off button row in crafting** — the message after "Crafted" now sits
  on its own line below and wraps; "Add to farming list" is no longer pushed
  out of the window

## v3.79.0 - 2026-10-04

> Crafting like at the in-game terminal: best or worst material in one
> click, type the exact quality too — and exactly the material you set is
> deducted. Plus a tidier material storage.

### New

- **Best / Worst material** — in crafting, one click fills every ingredient
  with the best or the worst quality from your stock, just like the
  fabricator terminal. Your choice is remembered
- **Type the quality** — every quality slider has a field next to it. Type a
  quality and the slider follows; drag the slider and the value shows in the
  field
- **From "What to farm" straight to crafting** — click a noted item
  to open its recipe. Build it there and the noted count drops by exactly the
  amount built, and only the material for that amount is deducted: ten
  noted, one built, nine left

### Improved

- **The material you set is what gets deducted** — "Crafted" first takes
  entries of exactly the set quality, then the next better one. Good material
  stays put when you build with worse

- **Same materials grouped** — when a material is stored in several
  qualities or at several locations, storage shows one line with the total
  amount, the quality range (e.g. 500–900) and the location or number of
  locations. A click unfolds the individual entries and folds them again.
  Search for a location and the matching material unfolds by itself

## v3.78.0 - 2026-10-04

> One tab fewer: you now give your ships their retrieval-terminal names
> right in the hangar, at each ship. And the picture when teaching digits is
> much larger.

### Improved

- **Names in the game right in the hangar** — every ship in the hangar has a
  "Name in the game" field with its star; what you enter reaches the game on
  its own as before. The hangar search finds a ship by your own name too. The
  separate "Rename ships" tab is gone
- **Teaching digits with a larger picture** — the scanned snippet is
  enlarged several times in the teaching window, so the digits are easy to
  read

## v3.77.1 - 2026-10-04

> A safeguard under the hood: input fields, switches and sliders are now
> firmly bound to their window.

### Fixed

- **Fields that did not react to typing** — search and input fields,
  switches and sliders are now bound to their own window. With a second
  window of the program open, a search could otherwise silently go nowhere

## v3.77.0 - 2026-10-04

> The main window now closes without freezing the overlay: it disappears at
> once, and the cleanup happens afterwards in small steps.

### Improved

- **Closing the main window without a hitch** — the overlay used to stand
  still for up to a second on closing, longer the more pages were open. Now
  the window disappears at once, and the cleanup runs in small portions with
  the overlay staying responsive in between

## v3.76.0 - 2026-10-04

> VerseKit got snappier: long lists like Controls only build what you see
> when they open, and "What's new" only builds older versions once you click
> them.

### Improved

- **Controls and other long lists open faster** — on first opening only the
  visible rows are set up, the rest comes as you scroll. Controls opens about
  a second faster
- **"What's new" opens faster** — older versions are only built when you
  expand them

## v3.75.0 - 2026-10-04

> The farming list now takes you to where you can farm in one click: click a
> material, and Mining shows it expanded with every place to find it. And
> VerseKit starts noticeably faster.

### Improved

- **From the farming list straight to the locations** — clicking a material
  under "What to farm" opens Mining with exactly that material, expanded with
  every place where it can be found
- **Faster start** — the game's text file is now read from `Data.p4k` once
  per run instead of three times, and finding it takes hundredths of a second
  instead of seconds. Especially on the first start after installing or after
  a game patch, VerseKit responds noticeably sooner

### Fixed

- **The jump to Mining only worked the first time** — from the second visit
  on, the Mining page showed up empty instead of at the chosen material

## v3.74.0 - 2026-10-03

> The farming list now counts quantities: if you want to build two suits of
> armour — one for you, one for a friend — set the part on your list to 2,
> and the total at the top shows right away how much there is to farm. Mining
> now lists the Lagrange points under their in-game names, and the Issue
> Council search finds old, translated mission titles too.

### New

- **Quantity on parts in your list** — minus and plus next to "Remove" set
  how many of a part you want to build. The total of missing materials
  updates right away

### Improved

- **"What to farm" shows the total first** — what you are missing in raw
  materials overall, with the places to find it, is now at the top. The
  parts on your list follow below, with their ingredients

- **The bug icon in the mission log responds right away** — the English
  titles are loaded in the background when the page opens, not on the first
  click

### Fixed

- **Mining locations now have their in-game names** — instead of "Lagrange
  B" it now says "ARC L5 · CRU L4 · MIC L3", instead of "Pyro Belt (Cool 2)"
  "PYR6 L1–L5". The old names were templates from the data that nobody finds
  in the game. The search finds a point with a dash too ("CRU-L4"). Two
  templates with no place in the game now say so
- **Issue Council search for old translated titles** — a mission still
  listed under an earlier translation ("Notfall: Blinding Hope in
  Schwierigkeiten") is now searched with its English title ("Emergency:
  Blinding Hope in Trouble") instead of the translated one. And English place
  names like "Fuel Tanks" now stay in the search instead of being dropped.
  Reported by Zwaersch

## v3.73.0 - 2026-10-03

> Mission bugged? Every row in the mission log now has a bug icon that
> searches the Issue Council for that mission — with the English title, even
> if you play the game in another language. You see right away whether the
> bug is already reported, and can confirm it.

### New

- **Search missions on the Issue Council** — the bug icon on every row of the
  mission log opens the Issue Council search. It always searches with the
  original English title; markers like `[BP]` and filled-in names or places
  are left out, so the search finds every mission of that kind. Suggested by
  Zwaersch
- **Link to the Spectrum forum** — at the top of the mission log, for anything
  that has no report on the Issue Council yet

## v3.72.0 - 2026-10-03

> Two small improvements: when renaming ships, the page now says the name also
> applies to other players' ships. And the main window is called
> "Verse-Kit — Settings" — streamers can now show the overlay in OBS on its
> own.

### Improved

- **Rename ships now says clearly where the name shows up** — your own name
  applies to every ship of that model in the game, including other players'
  ships when scanning. The note on the page now says so, so nobody is
  surprised in game
- **The main window is now called "Verse-Kit — Settings"** — so it can be told
  apart from the overlay. Streamers can show the overlay in OBS as its own
  window capture without the main window ending up on screen by accident

## v3.71.0 - 2026-10-03

> VerseKit should get easier to use. To help with that, the anonymous usage
> report now also counts which pages are opened and how many clicks it takes
> to get there — that shows what is hard to find, so it can move to the
> front. If you'd rather not, switch it off under *Settings → General*;
> then nothing is counted at all.

### New

- **Count usage now includes pages** — the daily, anonymous report also
  says which pages of the main window are opened how often and how many
  clicks it takes to get there. That shows what is hard to find. Only page
  IDs, no content, no search terms. If you switch *Count usage* off, nothing
  is counted at all

## v3.70.4 - 2026-10-03

> A maintenance release: the source code is tidied up, nothing changes in
> how VerseKit works.

### Improved

- **Tidier source code** — the explanations in the code only describe what
  it does

## v3.70.3 - 2026-10-02

> The stock sync with the Basetool now sorts correctly: materials go to the
> material storage with their quality, items to the cargo hold in whole
> pieces. Anything already in the wrong store is tidied up by the next sync.

### Fixed

- **Basetool stock: materials and items land in the right store** —
  materials go to the material storage and keep their quality, items go to
  the cargo hold and count in whole pieces. Until now some materials ended up
  in the cargo hold without their quality, and items in the material storage;
  the next sync could have booked the material out in the Basetool. Anything
  sorted into the wrong store moves over by itself on the next sync, without
  booking anything out or in at the Basetool. Old lots the Basetool holds at
  quality 0 get their real quality from the material storage on the way. In
  the cargo hold, items show their piece count and can be edited there too.
  Reported by greluc (KRT)

## v3.70.2 - 2026-10-02

> The Luftwerft translations install again, and the translation page sticks
> to LIVE and PTU.

### Improved

- **Translation: LIVE and PTU only** — Tech-Preview is no longer offered

### Fixed

- **Translation: Luftwerft loads again** — every Luftwerft language stopped
  with "Did not work: 'repo'", in every channel

## v3.70.1 - 2026-10-02

> A quick follow-up for the shops: pick a location, click a part, and you
> see its shops right away again.

### Fixed

- **Shops: clicking a part shows its shops again** — with a location picked,
  the page jumped back to the full list after the click and the shops sat
  out of sight below it. The line above the list also counts the parts at
  the chosen location instead of all of them

## v3.70.0 - 2026-10-02

> Where can I get this, right where I am? In the shops you can now pick a
> location and only see what is on the shelves there. And typing in every
> search field is smooth again.

### New

- **Shops: filter by location** — a separate "Location" field: type, pick a
  location from the list, and search and menus only show what is sold there.
  The selected item then only lists the shops at that location. The first
  time after the update the page reloads its data once (just under a minute)

### Improved

- **Faster Basetool sync for storage and hangar** — when you change something
  in the raw-material storage, trade storage or hangar, Verse-Kit syncs after
  about 20 seconds, just like blueprints. Before, it only reached the Basetool
  with the next five-minute cycle
- **Clearer tick boxes** — when off they now show an empty circle like the
  blueprint list, when on a green tick. Before, a grey tick showed even when
  off, for example at "marked as stolen" in the trade storage

### Fixed

- **No more stutter while typing in search fields** — the blueprint list,
  shops, crafting, mining, storage and every pick list rebuilt their list on
  each letter. Now only once you pause; the field itself reacts at once
- **Shops: the search field promised "commodity, shop or location"** — it only
  searched item and manufacturer. The new location field covers the rest
- **Blueprint list: every route reachable** — when a blueprint has many
  routes (twelve for the Comer Scraper Module, for example), the expanded
  "more routes" ran off the bottom of the window and could not be scrolled.
  They now scroll in their own area

## v3.69.0 - 2026-10-02

> The mission text shows again which blueprints you are still missing, split
> by Stanton, Pyro and Nyx. On top of that, scmdb.net now gets a mission end
> only once.

### Improved

- **Usage count** now also reports whether new versions are installed
  automatically for you (yes/no). That shows how many use automatic updates.
  Listed in the privacy statement, can be turned off as before

### Fixed

- **Blueprints in the mission text split by system again** — when a mission
  hands out different blueprints in Stanton, Pyro and Nyx, the game shows one
  list per system again. Since the data source changed it was a single list,
  and you could no longer tell where you were still missing something.
  Reported by Zwaersch (KRT)
- **scmdb.net: mission end sent only once** — logging out with a running
  mission used to report its end twice, the second time without the mission
  name. Now exactly one end arrives

## v3.68.0 - 2026-10-01

> Running Windows at 150 % scaling, say on a 4K screen, and Verse-Kit looks
> washed out? Then try the new sharp rendering: same size, but crisp.

### New

- **Sharp rendering (test)** — with Windows scaling above 100 %, Verse-Kit
  renders at full resolution itself instead of being upscaled by Windows.
  Windows, pages and the overlay keep their size and place but are sharp.
  Turn it on under *Settings → Appearance*; it takes effect after a restart.
  Off by default while it is being tested. Reported by greluc (KRT)

## v3.67.0 - 2026-10-01

> Tracking your blueprints on scmdb.net? From now on there's nothing to export
> or upload: Verse-Kit reports new blueprints and running missions straight
> there — no separate watcher needed, just turn it on.

### New

- **Connect to scmdb.net** — Verse-Kit reports new blueprints and running
  missions straight to scmdb.net, no export or upload needed. Turn it on under
  *Settings → General*, then enable "Watcher" at the top right on scmdb.net —
  the page has to be open for that. Only LIVE and HOTFIX are taken over, and
  blueprints always go by their English name so scmdb matches them reliably.
  Off by default. Thanks to Krovax (scmdb) for the interface

### Improved

- **Basetool sync more careful** — after an error Verse-Kit waits longer
  before it tries again. If the Basetool blocks the connection or a permission
  is missing, it no longer retries on its own — only at the next start or on
  "Sync now". Syncing only happens once it is clear which account is yours,
  and blueprints that appear only in another account's logs are not sent.
  Reported by greluc (KRT)
- **Credentials on Linux** — if your keyring refuses to store them, Verse-Kit
  now tells you instead of silently falling back to a file. If the credentials
  file is readable by others, it is locked down or not used. The "kept in a
  file" hint only appears when that is actually the case. Reported by greluc
  (KRT)
- **Disconnect** now also deletes the previous version of the synced state.
  The privacy statement says more precisely what the Basetool sync keeps on
  your computer and where it travels with it. Reported by greluc (KRT)

## v3.66.0 - 2026-10-01

> Flicker, broken textures or stutter after a patch? Throwing away the old
> shaders often helps. That now takes one button — Verse-Kit finds the
> folders by itself and leaves your graphics settings alone.

### New

- **Clear shader cache** — a button under *Settings → Backup & reset* empties
  the shader caches of Star Citizen and the graphics drivers plus old crash
  reports. Helps with graphics glitches or stutter after a patch. Finds the
  folders by itself, on Linux inside the Wine prefix too; your graphics
  settings are kept, and nothing happens while the game is running. Suggested
  by Blackd0g84 (KRT)

## v3.65.0 - 2026-10-01

> How many people actually use Verse-Kit? The downloads don't tell — so the
> tool now checks in once a day, without any ID at all. That shows me what is
> needed and where the work should go next.

> [!important]
> **Verse-Kit now counts how many people use it.** Once a day it reports its
> version, your system, language and which areas are switched on — no ID, name
> or handle. Switch it off: *Settings → General → Count usage*. The privacy
> statement lists exactly what is sent.

### New

- **Count usage** — once a day a report without any ID, so it can be seen how
  many people really use Verse-Kit and which areas. On by default, can be
  switched off under *Settings → General*. Suggested by Choopa (Luftwerft)

## v3.64.2 - 2026-10-01

> Importing into scmdb.net now needs hardly any manual matching — magazines
> end up as magazines, not as the weapon.

### Fixed

- **scmdb.net matches magazines and shields correctly** — magazines with
  "(… Schuss)", names with quotation marks and the Oracle helmet used to show
  up as questions, and the suggestion for a magazine was the weapon. scmdb
  only asks when a name really fits several items.
  Reported by Zwaersch (KRT)

## v3.64.1 - 2026-10-01

> You can import your blueprint collection into scmdb.net again. And clicking
> "Save file …" in the blueprint list now takes you straight to all formats at
> a glance.

### Improved

- **"Save file …" in the blueprint list now leads to *Backup & reset →
  Export inventory*** — Basetool, scmdb.net and the full backup sit side by
  side there. The "To the export folder" button in the list is gone; the
  export folder is on the same page. Reported by Zwaersch (KRT)

### Fixed

- **scmdb.net accepts the exported file again** — importing it under
  "Import Watcher History" used to fail with "Unrecognized format". Reported
  by Zwaersch (KRT)

## v3.64.0 - 2026-09-30

> In your hangar you can now swap racks and paints — only the ones that
> actually fit your ship, and after a rack swap with the right slots below it.
> On top of that, every contract text with blueprint details now shows who it
> gives reputation to and which region it takes place in.

### New

- **Swap racks and paints** — under *My hangar → Loadout* you can now pick
  missile, torpedo and bomb racks as well as paints, and only the ones that
  actually fit your ship. After a rack swap its own slots show up below it —
  on the Eclipse, for example, 20 bombs instead of 3 torpedoes.

### Improved

- **Who a contract gives reputation to, and where it takes place** — faction
  and type ("Headhunters +150 Standing") and the region ("Pyro (Bloom)") now
  appear in every contract text with blueprint details, with the reputation
  lines highlighted in blue.

### Fixed

- **Empty choice for torpedoes and missiles in built-in racks** — the matching
  torpedoes and missiles are now listed there.

## v3.63.1 - 2026-09-30

> If you play at a high resolution, you may have noticed: the signature
> scanner struggled with the large HUD text, and teaching it didn't help.
> Now teaching works for large text too: teach it a few scans, and it reads
> them.

### Fixed

- **The signature scanner could barely read large HUD text** — at high
  resolutions it took the map pin in front of the number for a digit, and
  merged digits such as "400" were never split. Teaching didn't help because
  of that; now it does. Reported by F_i_r_e (KRT)

## v3.63.0 - 2026-09-29

> The green update button in the title bar now does the whole job: one click,
> a short question, and the new version is installed. If you are in the middle
> of a game, pick "After the game" — VerseKit then updates itself as soon as
> you quit.

### Improved

- **The update button at the top now installs directly** — when it is green,
  a click asks briefly and installs the new version right away. If Star
  Citizen is running, you can pick "After the game" instead. Without a new
  version it still leads to "Update & About". Suggested by Blackd0g84 (KRT)

## v3.62.4 - 2026-09-29

> There is now an update button up in the title bar. When a new version is
> out, it turns green and tells you which one — one click, and you are at
> “Update & About”.

### New

- **Update button in the title bar** — next to "What's new". When a new
  version is out, it turns green and names it; a click takes you to
  "Update & About". Suggested by Blackd0g84 (KRT)

## v3.62.3 - 2026-09-29

> A small fix: Bendix, Torrez, RN-7s and the other refuelling nozzles are
> now listed as “Fuel nozzle”, as in the game — no longer as “Docking
> collar”.

### Fixed

- **Fuel nozzles were called "docking collars"** — Bendix, Torrez, RN-7s and
  the others are now listed as "Fuel nozzle", as in the game. Reported by
  Parsul (KRT)

## v3.62.2 - 2026-09-29

> Verse-Kit now asks during setup where your data should live — and checks
> that it is actually allowed to save there. If your “Documents” folder is in
> OneDrive and Windows locks it, the setup comes up by itself and helps you
> move. New folders are now called “Verse-Kit”.

### Improved

- **The setup asks where your data should live** — with a suggestion,
  "Browse …" and a check that Verse-Kit is allowed to save there. Newly
  created, the folder is now called "Verse-Kit"; an existing "SC BP Watcher"
  folder stays as it is. Reported by Parsul (KRT)
- **Mining: "Fetch now" button** when the mining data is still missing

### Fixed

- **Nothing was saved, and nobody was told** — if the data folder sat where
  Windows blocks writing (such as "Documents" in OneDrive), settings,
  collection, statistics and mining data were silently lost. Now the setup
  comes up in that case and asks for another folder; the error report says so
  too. Reported by Parsul (KRT)
- **Switching the data folder failed when the old one was locked** — reported
  by Parsul (KRT)
- **The mining page stayed on "not loaded yet"** even after the data had
  arrived — it now rebuilds the next time you open it. The switch for the
  signature scanner was missing there entirely; it is always shown now.
  Reported by Parsul (KRT)

## v3.62.1 - 2026-09-29

> Two fixes: if your overlay bar sits at the bottom, the button tooltips now
> appear above the mouse pointer instead of half on the taskbar. And pages
> that load in the background no longer get stuck.

### Fixed

- **Pages loading in the background sometimes got stuck** — such as routes,
  shops, server status, prices or the check for a new version. The result now
  arrives reliably, even while a dialog is open or the window is closing, and
  the error log stays free of "main thread is not in main loop"
- **Tooltips cut off at the screen edge** — with the overlay bar at the
  bottom, the button tooltips now always appear above the mouse pointer
  instead of on the taskbar. At the right edge they move left, long texts
  wrap. Reported by Aeternitas26 (KRT)

## v3.62.0 - 2026-09-29

> Your hangar can now come from other fleet tools too: Verse-Kit reads ship
> lists from Fleetview, Fleetyards and StarJump directly — the same files the
> KRT Profit Basetool takes. What is already there stays, and nothing ends up
> twice.

### New

- **Hangar from Fleetview, Fleetyards and StarJump** — under *My ships*,
  “Choose export file …” now also reads ship lists from Fleetview (CCU Game),
  Fleetyards and StarJump FleetViewer (JSON). They only add: nothing gets
  removed, ships you already have are recognised. Wanted ships from
  Fleetyards go to the wishlist. Every ship shows which list it came from

## v3.61.1 - 2026-09-28

> Two fixes for the Basetool sync: your material storage now arrives in the
> Basetool in full, even with the same material in several qualities. And the
> Basetool page stays visible when you click.

### Fixed

- **Basetool: storage only partly arrived** — materials the Basetool treats as
  trade goods (e.g. Titanium, Agricium, Aslarite, Pressurized Ice) are kept
  there without quality. Several qualities of the same material at one place
  now go out as one lot instead of being refused with "VERSION_CONFLICT"
- **Basetool page went black** after scrolling down and clicking a switch or
  button — the page now stays visible, at the same spot

## v3.61.0 - 2026-09-28

> **Verse-Kit now talks to the KRT Profit Basetool.** What you unlock in the
> game, put into storage and keep in your hangar lands straight in your
> Basetool if you want — and what is added there, lands here. Connect once,
> turn on the areas, done.

### New

- **"Basetool" tab** under *Settings*: connect Verse-Kit to the KRT Profit
  Basetool — with a code you type in your browser. No password in Verse-Kit,
  everything is off by default
- **Sync blueprints** — both ways. What you deleted in the Basetool never comes
  back silently; whatever you remove here asks you before it disappears there
- **Sync storage** — raw-material and trade storage with your personal stock in
  the Basetool. Where both sides hold different amounts, you decide
- **Sync hangar** — your ships with your Basetool hangar. Existing ones are
  linked instead of created twice; purchase data never leaves
- **Privacy statement** (`PRIVACY.md`) listing everything that is transferred

### Improved

- In the hangar, ships that came from the Basetool say "from the Basetool"

## v3.60.1 - 2026-09-28

> A small clean-up release: the problem report no longer lists a wording that
> Verse-Kit does not even use.

### Fixed

- The problem report listed the Swiss German wording "Bauplan überchoo" under
  *Game language*, although Verse-Kit does not offer that translation

## v3.60.0 - 2026-09-28

> **You decide what counts as "all blueprints".** Star Citizen can craft around
> 1,600 things — 738 of those are handed out by contracts. The rest comes from
> kiosks, from events, or is tied to no mission at all. Verse-Kit did not even
> list that rest until now; you can switch it on.

### New

- **"Include blueprints with no known source"** under *Detection* — switched on,
  all **1,591** appear in the list and in your progress instead of 738. **Off by
  default**, so your progress stays the number you know. Suggested by Choopa
- **Eight more translations from the SC Launch Configurator** (Luftwerft) —
  German, English, French, Italian, Spanish, Bavarian, Dutch and Portuguese,
  for LIVE and PTU, released for use here by its developer. They come with his own note: still being polished

### Improved

- **The translation sources are grouped by language** — all German in the first
  row, all English in the second, every other language in a row of its own
- **"Leave alone" is now available for the main install too** — previously only
  for PTU and friends. It says up front what that costs: with no text file,
  Verse-Kit writes **no blueprint details** into the game, because that is
  exactly where they go. Blueprints are still detected and counted
- **The setup assistant offers every translation** — three out of fourteen
  before. Plus your **own URL**, the **colour scheme with a preview** and the
  question of **which blueprints count**: all things you would otherwise only
  find by digging through the settings
- **Setup sizes itself to its content** and highlights the chosen text source
- The catalogue now also carries the blueprints with no known source — with
  type, size, grade and manufacturer. It is fetched once on first start

### Fixed

- **The update notice and the automatic update sometimes never arrived** — when
  Verse-Kit found a new version in the background, the check stopped before it
  could report it
- **The size choice during setup** still said "Small / Normal / Large / Very
  large", while the settings had long offered "Auto / Full HD / WQHD / UHD" —
  two names for the same thing
- The step was called **"Display"**, the settings page behind it
  **"Appearance"** — both the same now
- **A promise withdrawn:** the final step said "no need to dig through menus".
  That was not true — it now says where the button for running setup again is,
  and that setup only covers the essentials

## v3.59.1 - 2026-09-28

> **Two things a fresh pair of eyes found.** The setup assistant offered three
> language sources — anyone who wanted none of them had to guess that simply
> clicking on does exactly that. And the community mark in the footer went
> mushy at higher Windows scaling.

### Improved

- **"Leave alone" in the setup assistant** — a fourth button below the language
  sources says outright that nothing is downloaded and nothing about your game
  install is changed. Same wording as on the "Translation" tab, and you can do
  it there later at any time. Suggested by Choopa

### Fixed

- **"Made by the Community" was blurry at higher scaling** — the mark was
  scaled down from one large image, and that only worked in whole steps. The
  sizes now ship ready-made and are no longer touched. Reported by Choopa

## v3.59.0 - 2026-09-28

> **Your language, your channel.** A new “Translation” tab sets the game's
> text file per channel — LIVE with blueprint details, PTU & co. with their
> own version. French, Italian, Spanish, Portuguese, Turkish and a second
> German translation join in, and if you want another one, just enter its
> address.

### New

- **“Translation” tab** under Settings — one card per installed channel
  (LIVE, PTU, EPTU …). The main installation gets the text file and the
  blueprint details, every other channel only the text file, or nothing at
  all if you like. VerseKit fetches new versions for every channel itself
- **StarStrings for PTU** — MrKraken's test version for PTU & co.
- **More languages:** Français, Italiano, Español, Português and Türkçe by
  Dymerz, Español by Thord82 (PTU too) and Deutsch by Dymerz as a second
  German source
- **Own address** — enter a link to a zip file or `global.ini`, VerseKit
  fetches it and keeps it up to date. A GitHub file view is turned into the
  download by itself; `https://` only, and anything that is not a game text
  file is refused

### Improved

- **“Game”** shows the chosen text source and takes you to Translation with
  one click
- **“Thanks & Licenses”** names Dymerz and Thord82

### Fixed

- **"New" badges could not be dismissed** — on some tabs the badge stayed put
  no matter how often you opened the tab. It now disappears reliably once
  you have been there, including after changing the data folder
- **Start menu on Linux shows the current app icon** — anyone who already had
  the entry kept the old image, because it was only written when the entry was
  first created. A custom icon you set yourself is left alone
- **Line wrapping on Linux** — building some pages logged an error every time,
  and the text stayed wider than the window
- **Restart after changing the colour scheme** — the old instance now really
  quits; before, its overlay (and window) stayed next to the new one
- After switching sources, the background could refresh the first
  translation ever set up instead of the chosen one

## v3.58.0 - 2026-09-27

> **Your statistics, six colour schemes and re-sorted settings.** A section
> of its own shows how you play — ships, contracts, quantum travel,
> stability. Under "Appearance" you now pick your colour scheme with a small
> preview, "KRT (orange)" among them, and set the size steplessly. On top,
> VerseKit is noticeably faster, and the overlay no longer steals focus from
> the game.

### New

- **Statistics** — a group of its own with Evaluation, Overview, Ships &
  equipment, Contracts, Quantum travel and Stability. Play time, sessions, a
  heat map of when you play, most used and lost ships, weapons, how your
  contracts end, most frequent destinations and starting points, crashes and
  disconnects. All from your own game logs, your account only, and the
  numbers stay even when the logs are deleted. Save as a file without
  player names
- **Six colour schemes** under "Appearance", with preview: Verse-Kit
  (original), KRT (orange), Ice (cyan), Nebula (violet), Ember (red) and High
  contrast — each with its own symbols. "KRT (orange)" follows the design
  system of the Profit Basetool by **greluc**: square boxes with orange corner marks,
  headings in capitals
- **Interface size** — a slider, plus presets Auto, Full HD, WQHD,
  UHD (125 %) and UHD (150 %)
- **Modules** — Ships, Workshop, Salvage, Trading and Statistics can be
  hidden from the sidebar. Nothing is deleted
- **Start programs** — launch further programs with the RSI Launcher, once
  Star Citizen runs, or instead of the launcher; optionally close them when
  the game ends
- **user.cfg** — on the "Game" page: edit your own lines, look at the whole
  file, per game channel. The old file is backed up before the first change.
  "Installation & paths" shows every installation and whether its user.cfg
  is complete
- **Flags** at the language choice and at the text source (German,
  StarStrings, English from the game)
- **Rounded corners on the overlay** (Windows 11)
- **"Made by the Community"** at the bottom of the sidebar

### Improved

- **Settings re-sorted** — General, Overlay, Appearance, Installation &
  paths, Game, FOV, Controls, Axes & curves, Modules, Start programs, Back up
  & reset. Everything about the overlay is together, language and size under
  "Appearance"
- **Much faster** — the main window opens with about three quarters less
  work, every page switch costs only a fraction, and closing is instant.
  Game logs and language files are no longer re-read on every visit
- **Moving the data folder** — now takes everything along (scan images too),
  keeps the folder structure, checks every file and then clears the old
  folder. Files dragged over by hand are sorted in at start
- **Switches** — "Check for new versions" and "Install updates
  automatically" are toggle switches like everywhere else
- **"Info" can be collapsed again** — "What's new", "Update & about" and
  "Report a problem" stay visible
- **Large font** — nothing sticks out of the window on any page any more;
  long texts wrap

### Fixed

- **Focus in the game** — if the invisible mouse pointer was over the overlay
  while shooting or clicking, the keyboard jumped out of Star Citizen. Clicks
  on the overlay still work but no longer bring it to the front
- **Setup assistant** — wrote no blueprint details on a fresh install ("the
  catalogue knows no missions"). Found by **Parsul**
- **Restart after changing the colour scheme** left the old overlay running
- **FOV** — calibration and seating distance were not saved
- **Storage** — piece goods say "pcs" instead of "SCU" in the messages

## v3.57.4 - 2026-09-26

> **Times are right now when exchanging with the Basetool.** The time you got
> a blueprint arrives there correctly — and comes back correctly when you
> import — no longer shifted by two hours.

### Improved

- **Discord button** — goes through xharig.com/discord, so it keeps working
  even if the invite ever changes

### Fixed

- **Blueprint times in the Basetool export** — they were off by your time
  zone (two hours in summer)
- **Times when importing a Basetool file** — shifted the same way, now
  converted correctly

## v3.57.3 - 2026-09-26

> **Verse-Kit now has its own address: versekit.xharig.com.** That is where
> the website lives, and error reports go through bericht.xharig.com. Old
> links redirect on their own.

### Improved

- **Own address for the website** — "Thanks & Licenses" now links to
  versekit.xharig.com. The previous address redirects there
- **Error reports via the own address** — "Send" posts to bericht.xharig.com;
  older versions keep sending as before

## v3.57.2 - 2026-09-26

> **The "Send" button works again.** Error reports now go through a
> dedicated, protected relay instead of straight to Discord. If you are on an
> older version, you get the update automatically as usual.

### Fixed

- **Error reports go through a dedicated relay** — "Send" no longer posts the
  report straight to Discord. The previous target address was inside the
  program file and could be read out; it has been switched off. If you send
  twice in quick succession, you now read "please try again in a minute"
  instead of "no connection"

## v3.57.1 - 2026-09-26

> **Verse-Kit and the Profit Basetool move closer together.** The blueprint
> export now carries each blueprint's unique key, so the Basetool matches it
> reliably — even when names differ. And the Basetool gets its place on the
> thanks page.

### Improved

- **More accurate blueprint export for the Profit Basetool** — every blueprint
  now carries its game-data key where it is unique. The Basetool matches it
  reliably even when the name differs. Suggested by greluc (KRT)
- **The Profit Basetool is on the thanks page** — among the tools Verse-Kit
  took something from

## v3.57.0 - 2026-09-26

> **Second account? No problem anymore.** If you play several accounts on
> one computer, their blueprints all used to end up in one collection. Now
> Verse-Kit only counts your own account's logs — and anything that already
> slipped in can be cleaned up with one click under *Detection*.

### New

- **Several accounts on one computer** — blueprints now only count from your
  own account's logs. If you also play a second account, its blueprints no
  longer end up in your collection. The account with the most logs is chosen;
  you can change it under *Detection*. Idea from the SC Extractor by
  greluc (KRT)
- **Clean up other accounts' blueprints** — also under *Detection*: anything
  that already slipped in and only appears in another account's logs can be
  removed from your collection after a confirmation. Blueprints you ticked by
  hand stay

## v3.56.1 - 2026-09-26

> **The device list on the Controls page fits its row again.** On Windows
> the long device ID pushed the "ready" status out of view and ran over the
> device name. It now shows the short vendor and product number, and the
> status always stays visible.

### Fixed

- **Controls: a long device ID cut off "ready"** and ran over the device
  name (Windows)

## v3.56.0 - 2026-09-26

> **Verse-Kit is now where you'd look for it.** On Windows, Alt+Tab brings
> the overlay to the front from inside the game instead of hunting for it
> with the mouse, and it has a taskbar icon. Task Manager lists it at the
> top under Apps, and calls it Verse-Kit there too.

### Improved

- **Task Manager now shows the program as "Verse-Kit"** instead of
  "SC-BP-Watcher" (Windows)
- **The overlay can now be reached with Alt+Tab** and has a taskbar icon;
  Task Manager lists it under Apps. It still doesn't take focus away from
  the game when it pops up (Windows)

## v3.55.2 - 2026-09-26

> **Three ship components now show the right grade.** The Draug and Elsen
> coolers and the Pelerous radar were listed as grade A — in the game they are
> C, B and C. Verse-Kit now reads the grade straight from the game's own data;
> the online database only fills in where the game says nothing.

### Fixed

- **Wrong grade for Draug, Elsen and Pelerous** — in the blueprint list, the
  overlay and the ship loadout. The catalog is rebuilt once on the next start

## v3.55.1 - 2026-09-22

> **Two small improvements.** The website with its tour of every area can now
> be reached straight from the program, and after a crash the error report says
> which version it came from.

### Improved

- **The website is linked on "Thanks & Licenses"** — as the first link under
  the name, with GitHub and the source code below it. The website is easier to
  find your way around
- **A hard crash in the error report names its version** — like the error
  list below it. If it comes from an older version, the report says so

## v3.55.0 - 2026-09-21

> **The signature scanner can now read out of the box.** Verse-Kit used to ship
> digit templates that barely matched the game's HUD font — if you did not teach
> it by hand, you almost never saw a number. The templates have been replaced:
> real captures from the game instead of an old draft. And if you do need to
> teach it, the button for that now sits right in the overlay bar.

### New

- **Teaching straight from the overlay bar** — a graduation cap next to the eye.
  If you notice while mining that a number is not recognised, you no longer have
  to go to the main window. The scanner switches itself on if it was off

### Improved

- **The bundled digit templates now come from the game.** They used to come from
  an early draft and barely matched the in-game font: out of 58 real captures,
  **9** were read when nothing had been taught. It is now **45** — at the same
  file size and the same speed

## v3.54.1 - 2026-09-21

> **The eye on the overlay now tells the truth.** It lit up green as soon as the
> signature scanner was switched on — even when nothing was actually reading any
> more. If you wondered why no number showed up, there was no way to tell the
> two apart. Green now means: really reading.

### Fixed

- **The eye in the overlay bar showed the switch, not the operation.** It stayed
  green even when the scanner had stopped reading. It now says what is really
  going on: green = reading · yellow = switched on but not reading (restart
  once) · grey = off
- **The error report could not answer that question either** — it only said
  "on", which is the setting. It now states whether anything is actually being
  read

## v3.54.0 - 2026-09-21

> **On some machines the signature scanner never showed a number** — and a
> single pixel was to blame. It split the opening of a zero in two, so a
> perfectly recognised digit suddenly counted as uncertain, and all that was
> left was an empty line in the overlay. If you gave up on the scanner because
> of this, give it a second chance.

### Improved

- **Scan images sent along with a report carry the reporter's name** — in the
  archive's file name and in the folder inside it. They all used to be called
  the same, and in a downloads folder there was no telling whose images these
  were

### Fixed

- **On some machines the signature scanner never showed a number.** A single
  bright pixel could pinch off the opening of a digit — it then counted two
  holes instead of one and dropped out as uncertain. Nothing readable was left,
  and teaching it did not help either, because the same check rejected the
  digit there as well. Reported by F_i_r_e (KRT)

## v3.53.5 - 2026-09-20

> **Ships are called what they are called again.** If you own a ship your own
> language file does not know yet, the ASOP terminal showed `@vehicle_Name…`
> instead of “Aegis Sabre Raven EX”. Verse-Kit only filled such names in when
> an English language file happened to sit next to it — and almost nobody has
> one. It now takes them from the game itself.

### Fixed

- **The ASOP terminal listed ships as `@vehicle_Name…`** instead of their
  name. Filling in missing ship names required an English language file in the
  game folder; without it, nothing happened at all. It now uses the original
  texts that ship with every installation.
  Reported by Bushwick4712 (KRT)

## v3.53.4 - 2026-09-20

> **Blueprints are called what they are called again.** If you play a language
> for which Star Citizen has not translated a name yet, you got the bare text
> key instead of “Marlin” — and because the name *is* the key in your
> inventory, it stayed there for good. That is over, and readable names now
> work without an installed translation too: the original texts ship with the
> game itself.

### Fixed

- **Blueprints sat in the inventory with a raw text key** — as
  `@Nozzle_FuelGiver_GRIN_NozzleSecure_Name` instead of “Marlin”. When Star
  Citizen cannot translate a name, it writes the key into the notification, and
  there it stayed. It is now resolved before the blueprint reaches your
  inventory
- **Readable names even without a translation.** The original texts ship with
  every installation inside the game itself — Verse-Kit takes the names from
  there once, if it finds them nowhere else. Nothing in the game is changed by
  this

## v3.53.3 - 2026-09-20

> **Rebinding a joystick button on Windows no longer puts anything at risk.**
> While waiting for the button press, Verse-Kit asked the joystick driver which
> device was attached — and that single call could end the program without
> warning. Setups with several sticks were hit most often, which is exactly the
> group with the most buttons to bind. Windows itself now provides the answer.

### Fixed

- **Key binding on Windows:** While waiting for a button press, the tool asked
  the joystick driver for the device identifier. That call could terminate the
  program outright — most likely on machines with several joysticks. The
  identifier now comes from Windows itself; the driver is no longer involved

## v3.53.2 - 2026-09-19

> **AlyxOne is credited correctly on the thanks page again.** The correction in
> v3.53.1 was itself wrong: the concept and the original design of the new app
> icon are by AlyxOne, the current graphic implementation was made here. The
> update also removes a duplicate Start menu entry.

### Fixed

- **Thanks page:** since v3.53.1 AlyxOne was only named as the one with the
  idea for the new app icon. The concept and the original design are his
- **Windows Start menu:** After the update to Verse-Kit, a second, old
  "SC BP Watcher" entry could remain in the "VerseKit" folder. The update now
  removes it.

## v3.53.1 - 2026-09-18

> **A correction on the thanks page.** It said AlyxOne had designed the new app
> icon — what is true: the idea came from him, the drawing and the building
> happened here. Nothing else changes.

### Fixed

- **Thanks page:** AlyxOne was credited as the designer of the new app icon.
  What came from him is the nudge and the idea of giving the tool a face

## v3.53.0 - 2026-09-18

> **Verse-Kit has a new face.** Instead of the scope ring, a little character
> now looks out of the ring — in the taskbar, in the start menu and everywhere
> else. On Linux the window also finally finds its way back to its menu entry:
> until now it sat next to it as a nameless second icon, and pinning it did not
> help.

### Improved

- **New app icon.** It shows up everywhere: program window, taskbar, start
  menu, installer, project page and READMEs. At small sizes a simplified
  version is used so the character stays recognisable

### Fixed

- **Linux:** the running window is now matched to its menu entry. Before this,
  Verse-Kit appeared in the taskbar as a second icon — without a name and
  without its program icon — and pinning it did not help
- **Linux (AppImage):** the application menu still showed the old name “VerseKit”

### Thanks

- **AlyxOne** — for the nudge towards the new app icon. The idea of giving the
  tool a face came from him

## v3.52.1 - 2026-09-17

> **The overlay stays where it is when you collapse it.** With the bar at the
> bottom, it used to reappear a whole window height further up after
> collapsing. Now it collapses and expands downwards.

### Fixed

- **Bar at the bottom: collapsing jumped the overlay upwards.** With the bar at
  the bottom edge and the window placed freely (no fixed corner), the **bottom**
  edge now stays put — the overlay collapses and expands downwards instead of
  dropping its bar a whole window height higher up

## v3.52.0 - 2026-09-17

> **The tool is now called Verse-Kit.** Nothing else changes — the hyphen is
> there because the address without it already belongs to someone else. Your
> blueprints, settings and backups stay where they are, and the update runs
> like any other.

> [!important]
> **From this version the tool is called “Verse-Kit”** — with a hyphen. On
> Windows the Start menu and desktop entries are renamed during the update, and
> the old shortcut is removed, so you will not end up with two. Your data,
> settings and backups are untouched, and the download files are still called
> `VerseKit-Setup.exe` and `VerseKit-x86_64.AppImage`.

### Improved

- **New name: “VerseKit” becomes “Verse-Kit”** — in the tool, on the project
  page and throughout the documentation

## v3.51.0 - 2026-09-17

> **Crafting now shows every ingredient.** What the game hands out as single
> pieces — Hadanite, Dolivine, Sadaryx and eight more — was missing from the
> ingredient lists of 255 blueprints, quality slider included. And the Hangar
> Extension's JSON export now carries the insurance: one file covers both
> bundle and insurance.

### Improved

- **The Hangar Extension's JSON export now carries the insurance as well** —
  LTI or the duration in months, exactly as the web hangar shows it. One file
  now covers both bundle relations and insurance. Older export files are still
  read

### Fixed

- **Missing ingredients in crafting** — anything the game hands out as single
  pieces (Hadanite, Dolivine, Sadaryx, Aphorite, Beradom, Glacosite, Janalite,
  Feynmaline, Carinite, Saldynium, Yormandi Eye) appeared in no ingredient list.
  255 blueprints were affected. Reported by Bushwick4712 (KRT)
- **The quality slider was missing for those materials too** — and with it
  their share of the “base value → built” table
- **“What can I craft from Sadaryx?”** was answered with “nothing” — it is 37
  blueprints
- **Stock:** for piece goods the amount field now reads “Amount (qty)” and the
  cSCU box disappears. Ticked, 75 Hadanite used to end up as 0.75

## v3.50.4 - 2026-09-17

> **v3.50.3 did not start.** If you got it, you saw an error message on
> start. This version fixes that.

> [!important]
> Stuck on v3.50.3 (error window on start)? The automatic update cannot run
> there any more — download v3.50.4 once by hand and install it over the
> old one.

### Fixed

- **Crash on start** in v3.50.3 ("name 'scmdb_of' is not defined")

## v3.50.3 - 2026-09-17

> **The helper program is gone from the display and the catalogue.** The overlay
> no longer mentions it, and which blueprints exist comes from the
> current crafting data instead of the old file of the helper program.

### Fixed

- **Overlay:** the mention of the helper program in the header is gone — it had not been true
  for a long time
- **Catalogue:** new blueprints from a patch come from the current crafting
  data, no longer from the frozen file of the helper program

## v3.50.2 - 2026-09-17

> **Input fields now work the same everywhere:** an X to clear every field,
> the drop-down arrow inside the field, and clicking the grey hint puts the
> cursor at the start instead of into the text.

### Improved

- **Search fields:** clicking the grey hint text puts the cursor at the start
  instead of into the middle of the hint
- **Selection lists** (e.g. adding a ship in "My hangar"): the arrow to open
  the list now sits inside the field and looks like the other selection
  fields
- **Every input field has an X to clear it** — inside the field as soon as
  something is in it, also in "Name ships", routes and shops

### Fixed

- **Name ships:** the search field could only be clicked to the right of the
  hint text

## v3.50.1 - 2026-09-17

> **Overlay behaviour and text size can be chosen in the setup assistant
> again.**

### Fixed

- **Setup assistant, "Display" card:** the buttons to choose "When the
  overlay is visible" and "Text size" were missing

## v3.50.0 - 2026-09-17

> **The setup assistant now asks for the most important settings** — when the
> overlay is visible, text size, opacity, autostart and what gets written into
> the game. Neatly on three cards, and every choice takes effect right away.

### New

- **The setup assistant asks for the most important settings** — on three
  cards: *Display* (when the overlay is visible, text size, opacity, play
  time), *Startup* (start with Windows, icon next to the clock) and *Details
  in the game* (mission texts, keep up to date, details on the item,
  reputation thresholds). Your choice takes effect right away

### Fixed

- **Pressurized Ice** shows in the storage again that it is mined by ship,
  and the refineries list their bonus for it
- The opacity chosen in the first setup assistant applies right away, not
  only from the second start
- On Windows a setting could get lost if the file was briefly locked at that
  moment (for example by the virus scanner)

## v3.49.1 - 2026-09-17

> **The hover effect works again with the "very large" text size.**

### Fixed

- **With "very large", icons did not react to the mouse** — in the overlay
  and the whole settings window they neither grew nor turned green on hover

## v3.49.0 - 2026-09-17

> **VerseKit reads the scan signature by itself while you mine.** The overlay
> shows right away which ore it is and how many rocks the deposit has — no
> more typing. An eye in the overlay bar switches it on and off. Windows for
> now; Linux follows.

### New

- **Recognise signatures automatically** (eye in the overlay bar or the
  mining page, off by default): while Star Citizen is in front, VerseKit
  finds the scan number in the image and shows signature, ore and rock count
  in the overlay. Thanks to ryze
- **Teach digits:** if a number is not recognised, the window keeps the last
  image found — type the number, done. The feedback says whether VerseKit
  already knew the digits and whether it now reads the image
- **Open folder** to the taught images
- **Scan images in the bug report:** with one tick box below "Send", report
  and taught images go out together and help improve recognition for
  everyone. The tick box is remembered

### Improved

- **Bug report** shows the state of the signature scanner
- **Mining page:** "Look up a signature" with a shorter explanation

### Fixed

- **After closing the main window** "bad window path name" errors could occur

## v3.49.0-rc9 - 2026-09-17

> **No more made-up signatures, and the taught images are one click
> away.**

### New

- **"Open folder"** in the "Teach digits" window and on the mining page —
  that is where the taught scan images are

### Fixed

- **A number that matches no known deposit was shown as a similar known
  one** (1,700 as 7,200). The number read is now shown, without an ore
- **A typo while teaching could save a wrong digit** (a 6 as 0) — such
  digits are now rejected as unclear

## v3.49.0-rc8 - 2026-09-17

> **Eye and switch show the same state.**

### Fixed

- **The eye in the overlay bar and "Recognise signatures automatically"
  drifted apart** — when the eye turned grey, the switch on the mining
  page stayed on (and vice versa). Both now follow each other

## v3.49.0-rc7 - 2026-09-17

> **The signature scanner finds the number by itself — wherever it is.**
> No scan area any more, an eye in the overlay bar to switch it on and off,
> and teaching without rushing.

### New

- **Eye in the overlay bar:** signature scanner on (green) or off (grey)
  with one click

### Improved

- **The scan number is searched in the image** — it moves with the scanned
  rock, a fixed area only hit it by chance. Setting a scan area is gone
- **Teaching without guessing:** the "Teach digits" window keeps the last
  image found until "Next image" fetches a new one
- **Sending a bug report:** one tick box instead of two confirmations —
  with it ticked, report and taught scan images go out together
- **Merged digits** are split at the darkest column instead of blindly in
  the middle

### Fixed

- **A 6 could be read as 0** (16,960 as 10,800)
- **An open 4 could not be taught** ("position unclear")

## v3.49.0-rc6 - 2026-09-17

> **More honest feedback when teaching, and the bug report knows the
> signature scanner.**

### Improved

- **Bug report:** a line about the signature scanner — on or off, area,
  what was taught, last number read

### Fixed

- **Teaching reported "newly saved" every time**, even the tenth time for
  the same number. Known now means VerseKit already read it correctly —
  when all digits are known, the message says so
- **Errors after closing the main window** — the mining page kept
  receiving signatures and reported "bad window path name"

## v3.49.0-rc5 - 2026-09-17

> **You can aim through the scan window again, and your scan images can
> go along with a bug report.**

### Improved

- **Scan window semi-transparent** — the cockpit stays visible and the
  scanner can still be aimed
- **Scan images in the bug report:** when sending, VerseKit asks whether
  the taught scan images should go along — they help improve recognition
  for everyone. Only on an explicit yes

## v3.49.0-rc4 - 2026-09-17

> **When teaching, you see what arrived.**

### Improved

- **Teaching in the scan window:** the feedback names the taught number,
  how many digits were in the image, newly saved or already known — and
  checks right away whether VerseKit now reads the image correctly
- **Taught images are kept:** the small crop around the number is saved
  with the correct number (at most 200), so recognition can be improved
  from them later

## v3.49.0-rc3 - 2026-09-17

> **The signature scanner copes with small HUD text**, and its texts are
> clearer.

### Improved

- **Recognition with small text:** narrow digits and a faint comma are now
  found. If VerseKit is still unsure at your resolution, teach the shown
  number once — it works from then on
- **Mining page:** "Recognise signatures automatically" instead of "read",
  with shorter explanations of what the switch does and how to set it up

### Fixed

- **Teaching failed with "digits do not match"** — it now works with small
  text, and if it fails the message says what to do
- **Messages in the scan window were cut off**
- **A white square in the preview** — the resize grip now sits below the
  scan area instead of inside it
- **A signature could be misread** (16,000 as 10,000) — a single uncertain
  digit now prevents the display

## v3.49.0-rc2 - 2026-09-17

> **The signature scanner now actually reads.** The first test version
> recognised hardly any number, and the scan window jumped. Both are fixed.

### Fixed

- **Signatures were hardly recognised** — recognition is now much more
  reliable and would rather report nothing than a wrong number
- **The scan window jumped while dragging** and reopened somewhere else
  after saving
- **The scan window kept growing and shrinking**
- **The preview stayed empty**
- **Clicking the scan window made the number disappear** — the last image
  with a number now stays, for teaching and saving

## v3.49.0-rc1 - 2026-09-17

> **VerseKit reads the scan signature by itself.** Show once where the
> mining number sits — from then on the overlay shows which ore is behind it
> and how many chunks the deposit has. Test version, Windows only for now.

### New

- **Read the signature automatically** (mining page, off by default): While
  Star Citizen is in front, VerseKit reads the mining scanner number and shows
  signature, ore and chunk count in the overlay. Thanks to ryze
- **Scan window:** drag it over the number and resize it, with a preview and
  the value it reads. The position is remembered
- **Teaching:** If VerseKit cannot read a number reliably, type the correct
  one and teach it — it then recognises your display better

## v3.48.5 - 2026-09-17

> **Updates arrive faster, and you can see how current your translation is.**
> VerseKit now checks for a new version every 10 minutes. Instead of an ID,
> "Texts in game" shows the date of your translation and whether it was up to
> date at the last check.

### Improved

- **Updates arrive faster:** VerseKit checks every 10 minutes instead of 30,
  and a fresh version is fetched after 2 minutes instead of 10
- **"Texts in game" shows whether the translation is current** — with the
  date of the version and when it was last checked, for the German
  translation as well as StarStrings

### Fixed

- **A rejected request could downgrade the German translation** — the older
  file from the last release would have replaced the current one. The
  existing file now stays in place

## v3.48.4 - 2026-09-17

> **The German translation is current again.** VerseKit fetched it from a
> source that has not been updated since early September — new ships showed
> up as `@vehicle_Name…` in the fleet manager. It now comes from the current
> state, and anything it still lacks is filled in in English.

### Fixed

- **The German translation got stuck on an old state.** VerseKit only looked
  for finished releases, but the translation is maintained continuously in
  the project itself. Every new version now arrives on the next start
- **New ships showed up as `@vehicle_Name…`** while the translation did not
  know them yet. Their English name is now filled in — and removed again on
  reset
- **"Rename ships" hit a similar but different ship for those** — a star for
  the Sabre Raven EX landed on the Sabre Raven. Every ship now finds its own
  entry

## v3.48.3 - 2026-09-17

> **Carrack, Paladin and Starlancer get their own names.** Five ships could
> not be renamed under "Rename ships" — now they can.

### Fixed

- **Carrack, Carrack Expedition, Paladin, Starlancer MAX and TAC could not
  be renamed** ("Not found in the language file"). The game writes their
  names there slightly differently from every other ship

## v3.48.2 - 2026-09-17

> **The overlay stays on screen.** It never grows larger than your
> screen, the corners take the bar with them, and "Reset window position"
> really resets everything. Updates after quitting the game arrive right
> away again instead of waiting ten minutes.

### Improved

- **The corner takes the bar with it:** bottom left and bottom right put
  the bar at the bottom, top left and top right at the top. If you want it
  otherwise, switch the bar afterwards
- **"Reset window position" resets everything** — free to move, bar at
  the top, default size centred

### Fixed

- **The overlay could slide off the screen** — especially a large one in a
  bottom corner. The bar then sat below the edge and it could no longer be
  grabbed. It is now never larger than the screen: at start, when dragging,
  in every corner and when resetting
- **The default size did not fit any laptop** — on small screens it now
  shrinks to fit
- **An update after quitting the game waited up to ten minutes** if the
  build had come out shortly before. Now it only waits the remaining time

## v3.48.1 - 2026-09-17

> **New details now reach the game without a new blueprint.** After an update
> VerseKit did not rewrite the in-game texts — so the reputation thresholds from
> v3.48.0 stayed invisible. Now that happens on its own the first time it starts
> after the update.

### Fixed

- **The reputation thresholds from v3.48.0 did not show up in the game.** New
  details only arrived once a blueprint was added or a patch replaced the text
  file. The in-game texts are now rewritten once after every update — restart the
  game once afterwards

## v3.48.0 - 2026-09-17

> **How far to the next rank?** The reputation menu now shows after every rank
> how much reputation it starts at. Only the game server fills the bar — but you
> see what comes next.

### New

- **Reputation thresholds on ranks:** "Guild Member [10,000+]", "Sr. Contractor
  [5,800+]" — for bounty hunters, contractors, hauling, security, technicians,
  Battaglia and Wikelo. The numbers come from the game files and are fetched
  again for every patch. Can be switched off under "In-game text". Suggested by
  KynoTnis (ADI)

### Improved

- **The clipboard is gone from the overlay.** It did almost the same as the gear
  next to it. You reach the blueprint list through the gear, it sits on the left
  of the main window

## v3.47.0 - 2026-09-17

> **Your hangar stays current when you import.** If you upgraded a ship, the
> next export shows only the new one. Plus an X in every search field, and the
> warning when resetting your inventory shows the right numbers again.

### New

- **An X in the search field** clears what you typed — in "My Hangar" and in
  every other picker. It appears as soon as there is text

### Fixed

- **After an upgrade the old ship stayed in the hangar.** A new export now
  removes ships that are no longer in it and names them. Ships bought in game
  stay
- **The warning when resetting your inventory named too few blueprints that
  come back.** Anything another tool also knew counted as lost,
  even though it is in your logs. Starter blueprints now count as well

## v3.46.1 - 2026-09-17

> **Automatic updates no longer miss a new version.** If you had checked by
> hand shortly before a release, the new version arrived up to half an hour
> later than necessary. VerseKit now really asks on every round.

### Fixed

- **A look at "Update & About" delayed the automatic update by up to 30
  minutes.** VerseKit remembered the answer and did not ask again on the
  next round. Every round now really checks

## v3.46.0 - 2026-09-17

> **What you need to farm — and where.** The farm list now shows the best
> locations for each missing material and the places where you get several at
> once. And updates arrive about a minute after you quit the game instead of
> five.

### New

- **"What to farm" shows where to find it.** Each missing material
  lists its richest locations, followed by the places where you get several
  of them at once — for planning a route. A click opens Mining.
  Suggested by Aeternitas26 (KRT)

### Improved

- **Updates arrive about a minute after you quit the game** instead of
  five. VerseKit checks the process list to see whether Star Citizen is
  still running. Suggested by Bushwick4712 (KRT)

## v3.45.0 - 2026-09-16

> **How far along are you with the blueprints you actually want?** Blueprint
> progress now shows that for your watchlist alone. For that, unlocked
> blueprints stay ticked off on the watchlist instead of disappearing.

### New

- **Blueprint progress for your watchlist only.** At the top of the page pick
  "All blueprints" or "Watchlist only" to see how far along you are with the
  blueprints you have starred. Your choice is remembered.
  Suggested by Aeternitas26 (KRT)

### Improved

- **Unlocked blueprints stay on your watchlist** and are ticked off there
  instead of disappearing. You can still remove them with the star.

## v3.44.3 - 2026-09-16

> **Contracts and blueprints show up in the overlay again.** Since v3.39.0 the
> first accepted contract could silently stop VerseKit from reading the
> Game.log — after that nothing reached the overlay until VerseKit was
> restarted. This is fixed.

### Fixed

- **The overlay no longer stops reading after a contract.** An internal error
  while showing contracts ended the part of VerseKit that reads the Game.log.
  New contracts and unlocked blueprints no longer arrived afterwards.

## v3.44.2 - 2026-09-16

> **The search on "My hangar" now looks through your own ships, too.** Type
> something at the top and only what matches stays in the list below — with
> forty ships, the quickest way to the one you are after.

### Improved

- **The search on "My hangar" now filters your ships as well.** Type or pick a
  ship at the top and the list below only shows the matching ones — "Ikti"
  shows just the ATLS IKTI instead of every ship.

## v3.44.1 - 2026-09-16

> **The German translation now stays switched on.** When the language setting
> dropped out of `user.cfg`, Star Citizen stayed in English although the
> German file was in place — and VerseKit never noticed. It now checks on
> every start and puts the language back. Ships with a paint name in their
> package name can be renamed again, too, and an update now arrives right
> after you quit the game instead of at the next scheduled check.

### Improved

- **Updates arrive right after you quit the game.** As soon as you close Star
  Citizen, VerseKit checks for a new version immediately instead of waiting up
  to half an hour for the next check.

### Fixed

- **The chosen translation is checked on every start.** If `user.cfg` lacks
  the language setting, VerseKit adds it back and says so in the status line
  — effective from the next game start. Until now this only happened when a
  new translation version was downloaded.
- **Ships with a paint name attached can be renamed.** When a ship came in
  from the pledge import with its package name appended — say "ATLS IKTI
  Akuma" —, "Rename ships" only showed "Not found in the language file". It
  is now matched to its vehicle, as long as that is unambiguous.

## v3.44.0 - 2026-09-16

> **VerseKit now keeps itself up to date.** Every 30 minutes it checks for a
> new version and installs it on its own — just never while you are playing
> Star Citizen. It then waits until the game is closed. If you would rather
> decide yourself, switch it off under "Update & About".

### New

- **Updates now arrive on their own.** VerseKit checks for a new version every
  30 minutes, downloads and installs it — but never while Star Citizen is
  running: it waits until the game is closed. Can be switched off under
  "Update & About". Test versions only arrive automatically for those who
  picked "Test version" there.

## v3.43.1 - 2026-09-16

> **VerseKit now runs stable on Windows with joysticks connected.** The device
> list queried the driver so often that the program could crash hard — it now
> uses a route that does not touch the driver. As a bonus, the real names of
> your sticks and pedals finally show up there.

### Improved

- **The devices page shows the real joystick names** — such as "L-VPC Stick
  WarBRD-D" instead of "Microsoft PC joystick driver". Also when binding by
  pressing a button.
- **The error report states when a hard crash was recorded**, instead of always
  calling it "during the previous run".

### Fixed

- **VerseKit could crash hard on Windows with joysticks connected.** The device
  list queried the joystick driver every three seconds and could corrupt the
  program's memory doing so. It now comes through a route that does not touch
  the driver.

## v3.43.0 - 2026-09-16

> **Crafting now shows what you actually end up with.** At the top there is a
> table with base value, crafted value and change — damage, DPS, shield
> strength, cooling, armour values — calculated exactly like scmdb.net. What
> each material contributes sits right next to its slider.
> And after an update VerseKit shows up again where it was before.

### New

- **Product stats in crafting: base, crafted, change.** Fire rate, damage per
  shot and DPS for weapons; integrity, shield, cooling, power output, quantum
  drive, radar and tractor beam for ship components; damage resistance,
  temperature and radiation for armour. The values follow the quality sliders.
  Suggested by Bushwick4712 (KRT)

### Improved

- **A material's effect is shown next to its slider.** While dragging you see
  straight away which property changes and by how much, instead of looking it
  up in a list above.

### Fixed

- **Two materials improving the same property were not added up.** The effect
  showed as two separate rows and the result was missing. They now add up the
  way they do in game and on scmdb.net. Reported by Bushwick4712 (KRT)
- **"You have" in a recipe ignored the selected quality.** Moving a slider above
  the quality of your stock still showed the full amount. Now only stock that
  reaches the selected quality counts — the rest is listed as "below Q …", and
  "Crafted — deduct from stock" only takes those entries too.
- **After an update VerseKit could not be seen.** It was running again, but the
  overlay sat at an old position — with several monitors sometimes outside all
  screens. The position is now remembered while moving, a position outside the
  monitors is discarded, and the main window opens again after the update.

## v3.42.4 - 2026-09-16

> **Reporting a bug needs no GitHub account — and now the page says so.** On the
> "Report a problem" page the GitHub route was the most visible one, even though
> the red button works without any account at all. One more sentence spells that
> out, and points to Discord for anyone who would rather write than click.

### Improved

- **The "Report a problem" page now states that both routes work without a
  GitHub account.** Click "GitHub issue" while signed out and the button appears
  greyed out — from the outside that looks like a restriction. Spotted thanks to
  KynoTnis (ADI)

### Fixed

- **After moving the overlay, the settings still showed the old corner.** Drag
  the overlay somewhere else and it switches to "free" — the selector above it
  never noticed. This also affected resetting the filters in the blueprint
  inventory and in the menu next to the clock

## v3.42.3 - 2026-09-16

> **The English installer speaks English now.** Two lines in it were hard-coded
> in German — install VerseKit in English and you got a German sentence in the
> middle of an English screen. If you install in German, this build changes
> nothing for you.

### Fixed

- **The English installer showed two German lines.** "Start with Windows" and
  the heading above it were hard-coded instead of following the chosen
  language. Reported by KynoTnis (ADI)

## v3.42.2 - 2026-09-16

> **A fresh install gets you in again.** The setup wizard broke off right at
> the very first start — which made the tool unusable for anyone installing it
> new. If you were already set up, you never saw any of this.

### Fixed

- **The tool did not start after a fresh install.** The setup wizard broke off
  with an error before the window even appeared. Only the very first start was
  affected — nobody who is already set up ever passes that point.
  Reported by KynoTnis (ADI)

## v3.42.1 - 2026-09-16

> **Razor, Fury, Guardian and Pulse now appear only once in your hangar.** CIG
> moved the four from MISC to Mirai — reading both exports showed them twice.
> This cleans itself up on the next start.

### Fixed

- **Razor, Fury, Guardian and Pulse appeared twice in the hangar** when one
  export still listed them under MISC and the other under Mirai. Same name
  now counts as one ship; existing duplicates disappear on the next start

## v3.42.0 - 2026-09-15

> **Now you can see how long each ship is insured.** The CSV export of the
> Hangar Extension brings LTI or the duration — “10 years”, “6 months” — and
> VerseKit writes it next to every ship in your hangar.

### New

- **The hangar import also reads the CSV export of the Hangar Extension — and
  with it the insurance.** Every ship now shows LTI or the duration (“10 years
  insurance”, “6 months insurance”). Best import JSON and CSV one after the
  other: one brings the bundle relations, the other the insurance, nothing
  gets duplicated

## v3.41.0 - 2026-09-15

> **The hangar now knows what belongs together.** If a ship came bundled
> with another, it says so — the URSA bundled with the Carrack, for example.
> And the tray icon menu finally wears the tool's own colours.

### New

- **The hangar shows which ship came bundled with another** — e.g. “bundled
  with the Carrack” on the URSA. The information comes from the Hangar
  Extension export. Suggested by AlyxOne

### Improved

- **The tray icon menu now appears in the tool's own colours** instead of the
  white Windows default

## v3.40.1 - 2026-09-15

> **No more doubled hangar.** Importing the Hangar Extension after the Hangar
> XPLORer showed some ships twice. That is fixed, and existing duplicates are
> cleaned up automatically on the next start.

### Fixed

- **A second hangar import from a different source no longer duplicates
  ships.** Importing the Hangar Extension after the Hangar XPLORer showed
  Endeavor, Merchantman, Prospector and Idris-P twice — the two sources spell
  the manufacturer differently. Existing duplicates are cleaned up
  automatically on the next start; LTI and loadout of the first entry are kept

## v3.40.0 - 2026-09-15

> **Your hangar now comes into the tool through the Star Citizen: Hangar
> Extension.** AlyxOne's maintained add-on replaces the old Hangar XPLORer as
> the recommended way — one click on the pledge page, and your fleet is in
> here. Old XPLORer files are still read.

### New

- **The hangar import now also reads the JSON export of the “Star Citizen:
  Hangar Extension”** by AlyxOne — the maintained add-on that replaces the
  old Hangar XPLORer (Chrome, Firefox, Edge). It is the recommended way from
  now on; XPLORer files are still read. The thanks page names both

## v3.39.0 - 2026-09-15

> **The tray icon does more now.** A right-click opens VerseKit or the
> settings, launches the RSI Launcher, re-inserts the translation and takes
> you to Discord. The launch button now says what it does: it starts the
> launcher, not the game. And switching from StarStrings back to "Original"
> really gives you the original.

### New

- **The tray icon menu does more** (Windows): open VerseKit, open settings,
  launch the RSI Launcher, check and re-insert the translation, help on
  Discord, buy me a coffee, the running version with a way to the update
  check — and quit. Before, it only offered "Show window" and "Quit"

### Improved

- **The project now lives at `Xharig/VerseKit` on GitHub.** The old address
  `Xharig/SC-BP-Watcher` redirects permanently — bookmarks, clones and
  existing installations keep finding their updates
- **The launch button is now called "Launch RSI Launcher"** instead of
  "Launch Star Citizen" — in the overlay, the main window and the help. It
  opens the launcher, not the game; several users had rightly pointed that out

### Fixed

- **"Original" now replaces StarStrings when the tool had installed it
  itself.** Before, the StarStrings file stayed in place, MrKraken's marks
  included, because "Original" never touched an existing file — so the
  original was not the original at all. Files the tool never wrote remain
  untouched. Reported by zwaersch

## v3.38.0 - 2026-09-14

> **"Very large" is back** — for everyone who otherwise struggles to read the
> text. So that nothing is lost at that size, long names now wrap instead of
> being cut off. And two old annoyances are gone: deleting in raw storage or
> expanding an ore no longer throws you back to the top of the page.

### New

- **The "Very large" font size can be chosen again.** It had been removed
  because the window grew larger than some screens — that is no longer the
  case. Requested by Bomb20 and Haldjas

### Improved

- **Long names wrap instead of being cut off** — in the binding list, on the
  axes page and in the shops status line. Before, up to a third of a name was
  missing at large font sizes
- **Rows without an icon now highlight too** — the ores in mining, "Delete" in
  raw storage, the collapsible headers. These lists used to feel dead.
  Reported by Blackd0g84 (KRT)
- **The list icon in the overlay no longer stays green** while the main window
  is open. Green now means "you can click this" — two meanings on one colour
  would be one too many

### Fixed

- **Pages jumped to the top when redrawn.** Deleting something in raw storage
  or expanding an ore in mining sent you back to the top, and you had to
  scroll down again. Trade storage, FOV and the axes page were affected too

## v3.37.0 - 2026-09-14

> **You can now see what is clickable.** Move the mouse over an icon and it
> lights up in the brand colour and grows a touch — in the overlay, in the
> sidebar, everywhere. Anything that is not clickable stays quiet. Also fixed:
> the highlight broke off the moment you actually reached the icon.

### Improved

- **Anything clickable lights up in the brand colour and grows a little as
  the mouse passes over it.** A change of colour catches the eye, a change of
  brightness does not — before it was only a lighter grey. Nothing jumps:
  the room for the larger version is reserved from the start. Suggested by
  Blackd0g84 (KRT)

### Fixed

- **The highlight broke off the moment you reached the target.** In the tab
  bar an entry lit up briefly and went out again as soon as the mouse moved
  from the edge onto the icon or the label. Reported by Blackd0g84 (KRT)

## v3.36.0 - 2026-09-14

> **Four buttons did nothing at all.** "Measure again", showing the curve full
> size, changing a binding, the version window — you clicked, and nothing
> happened. All four work again. Plus something you notice right away: icons
> light up as the mouse passes over them, so you can tell what is clickable at
> all. And two words are now named the way you know them from the game.

### Improved

- **Icons light up as the mouse passes over them** — so you can tell what can
  be clicked and what is just there. Everywhere: overlay, settings, tab bar,
  blueprint list. An icon **without** a function deliberately stays unchanged.
  Suggested by Blackd0g84 (KRT)
- **"Läden" is now "Shops" in German as well** — the term is common in games
  and has long been in everyday German use
- **"Blickwinkel" is now "FOV"** — the name everyone knows from the game

### Fixed

- **Four buttons did nothing at all.** "Measure again" on the FOV page,
  showing the curve full size on the axes page, changing a binding and the
  version window — all four still called the old internal names and failed
  silently. Reported by Blackd0g84 (KRT), who noticed it while measuring;
  the other three turned up while looking for the cause
- **After a hard crash the error report showed the wrong threads.** It took
  the first lines of the crash log — usually parts of the program that were
  merely waiting, while the one that actually crashed stood further down and
  was cut off. It now comes first

## v3.35.0 - 2026-09-14

> **The refineries page now tells you where to fly.** Until now a column was
> headed by a station name with "Nyx, Pyro, Stanton" next to it — nobody
> understood that. Every column now belongs to exactly one system, with a band
> above it. That brings out something which used to be hidden: in Pyro all
> five stations give the same result, so it makes no difference where you go.
> The table was also simply too wide at larger font sizes — three columns were
> missing, without a word. It scrolls sideways now.

### Improved

- **Refineries sorted by system.** Each column belongs to **one** place, with
  the system named above it. The legend below is grouped by system as well and
  names every station in a column that gives the same result
- **Column headings wrap instead of being cut off** — "Checkm" is "Check/mate"
  again

### Fixed

- **At "large" and "very large", three columns of the refineries table were
  missing.** It was wider than the page, and that was cut off silently. The
  table now scrolls sideways when space runs short — at normal font size it is
  not needed at all
- **On the credits page the last line of every source description was cut
  off**, in both languages
- **Button rows asked for more room than they needed** when the window had
  been wider before. Nothing was visibly wrong, but it made pages needlessly
  wide

## v3.34.1 - 2026-09-14

> **Pyro had vanished from the new refineries page.** Five stations are listed
> there, and not one of them was visible — they all ran under Stanton, and the
> legend cheerfully claimed "Checkmate — Stanton" even though Checkmate is in
> Pyro. Both came from the same bug. Every column now names all of its systems,
> and you can see how many stations it bundles.

### Fixed

- **Pyro was missing entirely from the refinery overview.** Stations with the
  same result share a column — but the column only carried the system of the
  first station. One column covers eight refineries across Stanton, Pyro and
  Nyx, of which only Stanton was shown, and the five Pyro refineries appeared
  nowhere. Every column now names all of its systems
- **The legend said "Checkmate — Stanton".** Checkmate is in Pyro: the heading
  came from one station, the system from another. The number of stations a
  column bundles is now shown as well — "Checkmate +7 others" instead of a name
  that looks like a single station

## v3.34.0 - 2026-09-13

> **Every refinery at a glance.** For some ores there are 18 percentage points
> between the best and the worst choice — and a few stations even take
> something off for certain materials. Until now you could only see this ore by
> ore. Now it is all side by side, bonus as well as penalty, and you pick the
> station that suits your cargo.

### New

- **"Refineries" page:** every refinery side by side, with bonus **and
  penalty** per material. One row is a material, one column a refinery; green
  is the best value in the row, red costs you yield. A button in the refinery
  box on an ore leads straight there

## v3.33.3 - 2026-09-13

> **Many contracts could not be clicked in the contract log**, even though they
> do hand out blueprints — "no blueprint listed for this contract", on one with
> 55 of them. Every contract whose in-game name fills in a location or target
> was affected. It is now **all 260 instead of 199**.

### Fixed

- **Contracts with a filled-in location or target can be clicked now.** In the
  source data the name reads `Stop Rival Attack at [LOCATION]`, in the game
  `Stop Rival Attack at Asteroid Mining Base` — the match compared both
  literally and never found anything. **61 contracts** are added by this

### Improved

- **The text source is named the same everywhere: "English (from the game)".**
  The setup wizard had been saying that all along while the settings page said
  "Original" — and not everyone knows the original language is English

## v3.33.2 - 2026-09-13

> **"I can't see your entries in the game."** That case has two causes which
> could not be told apart so far: either nothing is written — or it is written
> to the language file the game does not load. The error report now names both
> side by side.

### Improved

- **The error report names the maintained language file AND the language the
  game actually loads.** If the two differ, you see it in one line instead of
  after half an hour of searching. Reported by zwaersch

## v3.33.1 - 2026-09-13

> **The per-region blueprints never reached anyone.** The feature from v3.33.0
> was built and verified — and stayed inert in practice, because the watcher
> kept working from the old data after the catalogue was rebuilt. This update
> fixes that; the number in the overlay now matches the contract window.

### Fixed

- **A rebuilt catalogue takes effect immediately** instead of only after the
  next program start. This affected everything the catalogue knows about
  contracts — most visibly the per-region blueprints from v3.33.0, which never
  became visible at all

## v3.33.0 - 2026-09-13

> **The contract line now counts the blueprints of your region.** The same
> contract type hands out different blueprints in Nyx, Pyro and Stanton — until
> now they were added up, and the number did not match what the contract window
> showed. The watcher now reads from the game log which contract you accepted
> and shows exactly its list.

### Improved

- **Blueprints per region instead of added up.** `Blueprints 27/54` becomes
  `Blueprints 12/23` — the number the contract window shows too. Measured
  across the existing logs: the figure changes for 53 contracts, in one case
  from 25 to 5
- **Ten contract types are recognised at all now**, because they are
  unambiguous by contract even though their title is not
- ⚠ Where the log does not name the contract, everything stays as before — the
  figure never gets worse, only more precise

## v3.32.4 - 2026-09-13

> **The duplicate contract, for real this time.** In v3.32.3 the fix was only
> wired into one of two places — it worked at startup, but not for a contract
> you accept while playing. Which is exactly where you notice it.

### Fixed

- **A shared contract still appeared twice in the list.** The unfinished name
  (`… at ~mission(Location)`) is now filtered at the source, and therefore on
  every path — at startup as well as during play

## v3.32.3 - 2026-09-13

> **Two follow-ups to v3.32.2.** A shared contract still appeared twice in the
> list — and the second entry did not go away on its own either. And if you
> wanted the bar at the bottom, every restart put it back on top, with the
> resize grip sitting on the very same icons.

### Fixed

- **A shared contract appeared twice in the list.** The game reports it twice:
  once on sharing with an unfinished name (`Protect ~mission(Objects) …`), once
  on accepting with the readable one. The unfinished name no longer shows at
  all — so completing the contract now clears it entirely instead of leaving an
  entry behind to dismiss
- **The chosen bar side now survives a restart.** If you had picked "bottom"
  and left the overlay floating, every start put the bar back on top. The
  resize grip followed the setting instead and ended up on those same icons

## v3.32.2 - 2026-09-13

> **The contract line showed the wrong blueprints.** For some contracts it said
> "you have them all" while half of them were missing — the watcher had confused
> the contract with a similarly named one. That is fixed, and the line now tells
> you the count at a glance: `Blueprints 23/54`.

### Fixed

- **Another contract's blueprints were shown.** This affected every contract
  whose in-game name ends in a placeholder — among them the Foxwell protection
  contracts, bounties and the Headhunters contracts. If only the vague beginning
  of a name matches, the watcher now says **nothing** instead of guessing
- **16 contract types were invisible** because their entry in the game files
  carries a variant marker. The largest ones were among them
- **The same contract appeared twice in the list** — once with the raw name from
  the game files, once with the readable one. And it did not go away on its own:
  the second entry had to be dismissed by hand

### Improved

- **The contract line now shows a fraction:** `Blueprints 23/54` instead of
  "54 blueprints". That answers the question you actually have when accepting a
  contract — is there anything left here for me? — without any counting

## v3.32.1 - 2026-09-13

> **A follow-up to the bar at the bottom.** Since v3.32.0 you can choose whether
> the bar sits at the top or the bottom of the overlay — only the resize grip
> did not move along. It stayed at the bottom right, right on the icons, where
> it covered the ✕. It now always sits on the side the bar is not on.

### Fixed

- **The resize grip now always sits on the side without the bar.** Choosing
  "bar at the bottom" still put the drag triangle at the bottom right — right
  on the bar's icons, where it covered the ✕. Dragging now grows the window
  upwards, because the bottom edge counts as the fixed one

## v3.32.0 - 2026-09-13

> **A click takes you somewhere else — now you can get back, too.** Clicking an
> entry in the blueprint list takes you to crafting, and the only way back was
> the sidebar: search term gone, filter gone, start over. The target page now
> carries a button back — for every one of those jumps, not just that one. On
> top of that the overlay has dropped two old quirks: the bar no longer jumps in
> width when you collapse it, and the green padlock stays where it belongs.

### New

- **You can choose whether the bar sits at the top or the bottom of the
  overlay.** Until now the chosen corner decided that along the way; it is its
  own entry on the "Display" page now. Change nothing and you keep exactly the
  behaviour you had
- **A button back when a click takes you to another page.** Clicking an entry in
  the blueprint list takes you to crafting — and the only way back was the
  sidebar, which lost the search term and the filter you had set. The target page
  now shows "← Back to …" at the top. This covers all six such jumps, not just
  this one. Reported by Bushwick

### Fixed

- **A moved overlay stays where you dragged it.** If you had picked a corner,
  the window snapped back to it at every opportunity — on collapse, on startup
  and when the main window was closed. Dragging it with the mouse now switches
  the setting to "free to move" by itself, and the choice on the "Display" page
  shows that right away. This is what lets you drag the overlay onto a second
  screen
- **The bar no longer jumps in width when you collapse it.** If you had ever
  raised the font size, switching from expanded to collapsed made the overlay a
  little wider — a measured 61 pixels at "large". The reason: the minimum width
  of the open window did not grow along with the larger icons, while the one for
  the collapsed strip did
- **The green padlock follows the overlay.** When clicks are passed through to
  the game, a small separate window carries the padlock above the bar. Moving or
  collapsing the overlay left it where it was until something else caught it up.
  It now moves along immediately
- **The overlay no longer fades out while the main window is in front of it.**
  The check for an open window had been looking in the wrong place for a while
  and therefore never found one

### Thanks

- **Bushwick** — for the button back. He noticed that clicking a blueprint takes
  you onwards but offers no way back

## v3.31.2 - 2026-09-13

> **Axes & Curves works again.** The page still showed the buttons for your
> devices, but nothing below them — no curve, no deadzone, no saturation.
> Anyone wanting to fine-tune their sticks could not get at it. That is
> fixed; your saved values were never at risk.

### Fixed

- **"Axes & Curves" no longer built itself.** The page stayed empty below the
  device buttons, so deadzone, saturation and the curve could not be adjusted
  any more. Only the display was affected — every value you had already saved
  is unchanged and still active in the game

## v3.31.1 - 2026-09-13

> **Two more pages are quick now.** After salvage value and joysticks, the
> mission log and the diagnostics page were next — both rebuilt themselves
> from scratch on every visit, even when nothing had changed. Plus a name that
> was wrong yesterday: the page where you keep your blueprints in the browser
> is called **Baupläne DB · Star Citizen Deutsch** — and that is what it says
> on the export now.

### Improved

- **The mission log opens instantly.** It used to be reassembled on every
  visit, even though it usually holds the same missions. New entries still
  appear on their own — they are read in the background while the list is
  already there
- **The diagnostics page comes up faster.** The error report is still built
  fresh every time — it is meant to show the state right now — but it no
  longer reads the game's language file more than once

### Fixed

- **The right name for the Baupläne DB.** The export row still carried a wrong
  name — it meant the blueprint overview in the browser,
  **Baupläne DB · Star Citizen Deutsch**. The file in the export folder is now
  called `bauplaene-db-import-*.json`; you can delete the old one

## v3.31.0 - 2026-09-13

> **SC BP Watcher is now called VerseKit — and it got a lot faster.** It
> started out as a watcher for unlocked blueprints; by now the hangar, trade
> storage, reputation, salvaging and part lookup have joined in, and the old
> name no longer did it justice. While renaming it, it became obvious how
> sluggish some pages felt: “Salvage value” took over two seconds per click,
> now it takes two tenths. The name is new, the pace is too — everything else
> stays exactly where you have it.

> [!important]
> **You don't have to set anything up again.** Blueprints, trade storage,
> settings, watchlist and autostart are left untouched — the update only
> replaces the program. In the Start menu and on the desktop the shortcut is
> called VerseKit afterwards, and the old one is removed so you don't end up
> with two.
>
> The update itself works as always: from your current version via “Get the
> latest version now”.

### New

- **The tool is called VerseKit.** Window title, guide, installer and
  shortcuts carry the new name. You still download it from the same place, and
  your data still lives in the same folder

- **Baupläne DB · Star Citizen Deutsch joins the list of destinations.** Your
  blueprints can be read in from there and written back out the same way — you
  decide where your inventory goes. The export now sits in the folder
  alongside the other formats

### Improved

- **A file that only holds wishlist blueprints now says so.** Both the
  Baupläne DB and scmdb can export the *marked* blueprints instead of the
  unlocked ones. Nothing is taken from those — before, it just said “0 will be
  added”, which looked like a failure
- **“Salvage value” now opens in an instant** — it used to take over two
  seconds every time, and typing in the part field was sluggish. The same
  picker sits in the **hangar**, in **selling** and in **part lookup**; all of
  them feel fluid now
- **The joystick page arrives twice as fast** — even with many bindings. The
  rest appears as you scroll down, as usual
- **Pages feel snappy again.** Switching back and forth used to rebuild the
  page every single time, even when nothing had changed. Most noticeable on
  **Joysticks** and **Axes**. Only what actually changed is redrawn now; an
  unplugged device still shows up at once
- **Every search field now tells you what you can type there** — and you hit
  the field anywhere, including right on the grey hint text. Before you had to
  click *next to* it. Three fields had no hint at all until now: “Where are you
  right now?” and the ship on the routes page, plus the shop search. Reported
  by Zwaersch
- **Only one shortcut is left after the update.** The Start menu and desktop
  entries are carried over to the new name instead of being created a second
  time. Shortcuts and files of your own in the Start menu folder are left
  untouched
- **Backups from older versions can still be imported.** A file you exported
  under the old name is recognised just like a new one
- **An existing installation is updated, not duplicated.** The installer stays
  in the folder where the program already lives on your machine

## v3.30.1 - 2026-09-11

> **Long selection lists stay open when you grab the scrollbar.** Until now
> only the mouse wheel worked — dragging the scrollbar on the right made the
> selection vanish.

### Fixed

- **The ship selection in “What's inside?” collapsed as soon as you grabbed
  the scrollbar.** The mouse wheel scrolled the list, the scrollbar on the
  right did not — the selection vanished. This affected every long selection
  list with a scrollbar, the hangar included. Reported by rurudotorg (SC4M)

### Thanks

- **rurudotorg** (SC4M) — the collapsing ship selection

## v3.30.0 - 2026-09-11

> **One click and the update runs through — restart included.** On Windows
> the watcher now comes back by itself after installing, on Linux the second
> click is gone. And on the next start it tells you how the update went:
> installed, cancelled or failed.

> [!important]
> **The switch to this version is still installed the old way** — on Windows
> you start the watcher yourself once afterwards. From the next version on it
> happens by itself.

### New

- **One click is enough to update.** On Windows the watcher now starts again
  by itself after installing — until now you had to open it by hand. On Linux
  the second click on “Restart now” is gone
- **After an update the watcher tells you how it went:** installed, cancelled
  (then the previous version keeps running) or failed

### Improved

- **No more notice window before installing** — the message is shown in the
  footer
- **On Linux the current version is backed up before the swap.** If the new
  one does not come up, it is restored automatically
- **Two update clicks in quick succession start only one update**

### Fixed

- **The “Check for new versions” switch had no effect** — even when switched
  off, the watcher checked every hour

## v3.29.0 - 2026-09-11

> **An update only installs itself if it is provably the right one.** Until
> now it was certain that the file came from GitHub — from now on also that it
> is *this* file: every release ships its checksum, and anything that does not
> match is never installed in the first place.
>
> On top of that, three bugs that quietly produced wrong numbers and wrong
> names. One is worth a look in particular: quantities with a thousands
> separator *and* three decimal places ended up in your storage off by a
> factor of a thousand.

### New

- **An update is checked against its published checksum.** Every release now
  ships a `SHA256SUMS.txt`; the tool fetches it, recomputes the downloaded
  file and installs **only** on a match. If something does not add up, or the
  file is missing, nothing is installed — you get a message and the manual
  download link instead

### Improved

- **The file name from GitHub's response is sanitised** before it becomes a
  path on your disk
- **If an update breaks off mid-download**, no half a file is left lying next
  to the program

### Fixed

- **Quantities with a thousands separator and three decimal places were off by
  a factor of a thousand.** `1,234.567` became `1234567`. When both separators
  appear in one number, the trailing one now counts as the decimal separator —
  as it does everywhere else
- **Your own ship name could end up on the wrong vehicle.** If two ships share
  the same factory name — not uncommon in the game — the first one silently
  won. Now the same rule applies at every stage: if more than one matches,
  **none** is renamed and the row says that it is ambiguous
- **A ship name was lost if you closed the window right afterwards.** The page
  collects entries briefly before writing; anyone quicker than that had the
  name in their own file but not in the game. A pending write is now carried
  out when the window closes
- **Switching the text source left the old language file behind.** The sources
  write into different folders: "German translation" into `german_(germany)`,
  "StarStrings" and "Original" into `english`. Switching left the blueprint
  notes sitting in the old file — and nothing maintained it any more. If the
  game happened to load that one, you kept seeing an outdated state with no
  hint as to why. Switching now resets the old file first, and says so

## v3.28.2 - 2026-09-10

> **Now the name really does reach the game.** Yesterday the page wrote
> reliably — just into the wrong half of the program. There are two ways to get
> text into the game, and the ship names were wired to the one that hardly
> anyone actually uses.

### Fixed

- **Your own ship name was never written, even though the file was.** The tool
  has two ways to inject text; almost everyone gets the one, and only the other
  one knew about the names. Both know now

## v3.28.1 - 2026-09-10

> **"Rename ships" did nothing yesterday.** You could enter a name, it was
> saved — and the fleet manager still showed the factory name. The button that
> would have written it to the game sat below a list of forty ships and was
> never in sight. The page now writes by itself, and both the search box and
> the button stay put no matter how far you scroll.

### Fixed

- **The name you entered never reached the game.** The page now writes it
  itself as soon as you leave the field — and says above the list whether it
  arrived
- **The "Write names to the game" button scrolled out of view.** It now sits
  fixed at the bottom, together with the new search box at the top. Only the
  list scrolls
- **The star toggle was tiny and looked foreign.** It was a system-style
  checkbox; now it is a button in the program's own style that turns green when
  it is on

### New

- **Search box on "Rename ships"** — fixed at the top, searching the factory
  name, the name from your hangar and the one you gave yourself

## v3.28.0 - 2026-09-10

> **From now on your ships are called what you call them.** The retrieval
> terminal no longer says "Anvil F7C-M Super Hornet Mk II" but whatever you
> entered — and a star in front marks one without renaming it. The list comes
> from your hangar, so there is nothing to search for and nothing to set up.
> The factory name comes back character for character at any time.

### New

- **Rename ships** — in the *Ships* group. Give your ships your own names and
  that is how they appear at the retrieval terminal (ASOP) instead of the
  factory name. A star in front marks one without renaming it. The list comes
  from your hangar; writing goes through the same path as the blueprint
  details, and "Remove again" restores the factory names character for
  character.
  ⚠ A name belongs to the model, not to the individual ship: two identical
  Hornets get the same name. Variants can be told apart.
  Suggested by Zwaersch (KRT)

### Fixed

- **The "Thanks & licences" page showed asterisks in the middle of the text.**
  Next to the scmdb.net source it read `**Krovax**` instead of Krovax. The
  markup is now stripped where every paragraph and every credit block is
  built — no longer text by text.

## v3.27.2 - 2026-09-09

> **The blueprint list could always do more than it let on.** Its search finds
> contracts as well as blueprints, and filters the list down to a single one.
> That was written nowhere, so hardly anyone ever found it. Now the empty search
> box says so itself, and the tab beside it is named for what it does.

### Improved

- **The blueprint list's search box now says what it finds.** The empty field
  reads "Search blueprints or contracts". That the list also finds contracts —
  and can filter down to one of them — was visible nowhere. Reported by
  Zwaersch (KRT)
- **The tab is now called "Missions & log".** Under "Mission log" nobody
  suspected that you can also look up which blueprints a mission gives you.
  Reported by Zwaersch (KRT)

## v3.27.1 - 2026-09-08

> **The mining page gets tidied up.** The method comparison collapses, one click
> less gets you where you are going — and until now the salvage page's intro sat
> above the ore search.

### Improved

- **The method comparison on the mining page collapses** and starts collapsed.
  The recommendation still sits at the top; the nine methods in detail are
  there for whoever wants them.
- **Picking a resource or location in mining opens it right away** — the second
  click on the header is gone.

### Fixed

- **The mining page carried the salvage page's intro** — "A wreck is drifting
  in front of you…" above the ore search.
- **The pointer to scmdb.net promised probabilities and a refinery comparison**
  that the page now shows itself.

## v3.27.0 - 2026-09-08

> **Mining now tells you how much of an ore sits at a location.** Until now it
> only said that the ore occurs there — whether every tenth rock is titanium or
> every hundredth was something you had to look up elsewhere. The figures come
> from the same mining data as before; nothing extra is downloaded.

### Added

- **Concentration and grade at every location.** Next to each ore you now see
  what share of the rocks there is that ore — as a percentage and in plain
  words, from "barely any" to "almost all of it". The lists are ordered by
  richness instead of alphabetically: looking for titanium shows the best spot
  first.
- **A "With what?" selector** — ship, vehicle or hand mining. It filters the
  whole page down to what you can actually mine with that gear.

### Improved

- **A location lists its ores separately per gear**, each mining type worked
  out to 100 % on its own. A Prospector never sees what lies in the caves — so
  those numbers no longer stand side by side.
- **Where a gear finds only a single ore at a location**, it now says "the only
  one here" instead of "100 %".

## v3.26.2 - 2026-09-08

> **The top list shows tradeable goods again.** Two event gifts sat at the very
> top, crowding out everything that actually earns money.

### Fixed

- **Event gifts no longer appear in “What pays best right now”.** They carry a
  price but are not cargo you sell by the SCU. Searching for them still shows
  their locations.
- **A single absurd buy offer is discarded.** If one terminal sits more than
  three times above all others, that is a data error, not an offer — measured
  across 114 goods, exactly two qualified.

## v3.26.1 - 2026-09-08

> **Shorter paths, and they actually lead somewhere now.** Clicking a contract
> in the log shows its blueprints, and the jump to materials works from the
> very first look.

### New

- **Clicking a contract in the log shows its blueprints.** The blueprint list
  filters down to that contract.

### Improved

- **The recipe opens expanded when you jump to it** — it used to take one extra
  click.

### Fixed

- **Blueprint names were not clickable right after startup.** It only worked
  once the list had been drawn a second time.
- **A second jump landed on an empty search.** The crafting page tidied up on
  display and threw away the name that had just been set.
- **Contracts without blueprints no longer jump into nothing.** The view used
  to switch anyway and only report there that nothing was found.


## v3.26.0 - 2026-09-07

> **Shorter paths, shorter lists.** One click on a blueprint name shows what it
> takes to build it. And where hundreds of rows used to sit waiting, you now
> get what you actually asked for.

### New

- **Clicking a blueprint name shows its materials.** It takes you to crafting
  with the name already filled in. Suggested by Zwaersch.

### Improved

- **The mission log shows 40 entries and loads more on click.** It builds three
  times as fast. Suggested by Zwaersch.
- **Mining: the location list only appears once you search or pick one.**
  Materials are still there right away.
- **Crafting: no more 1597 rows sitting idle.** Type or pick above, and what
  you meant appears.
- **“What pays off most?” and the categories sit more calmly** — the dot in
  front of test and stable version is gone; the green frame already says it.

### Fixed

- **The mission log silently withheld entries.** It showed at most 200 without
  saying more existed.

## v3.25.0 - 2026-09-07

> **Blueprint progress now answers the follow-up question too.** Clicking a
> category takes you to the blueprint list, filtered to exactly that category.
> “What pays off most?” can be collapsed, and categories are back where they
> belong.

### New

- **Clicking a category shows its blueprints.** “Helmet 47 / 84” turns into the
  list of all 84 — ticked for the ones you already own. Suggested by Zwaersch.
- **“What pays off most?” can be expanded and collapsed**, and starts collapsed.

### Improved

- **Pages whose content fits the window can no longer be shifted.** Neither by
  the mouse wheel nor via the scrollbar, which now disappears entirely.

### Fixed

- **Expanded categories appeared at the end of the page** instead of under their
  own bar — behind the contract list, several screen heights further down.

## v3.24.3 - 2026-09-07

> **Only the patches that actually show something.** Eight out of ten patches
> change no value at all — those are hotfixes. They no longer sit in the list,
> just as a line underneath it.

### Improved

- **Patches without value changes are no longer listed.** A line underneath
  says how many there were — left out is not the same as hidden.

## v3.24.2 - 2026-09-07

> **The patch list stays manageable.** It shows five patches and scrolls within
> itself — otherwise it would have filled half the tab over the years.

### Improved

- **The patch list is capped at five rows and scrolls within itself.** Your own
  collection deliberately grows beyond the ten patches the source keeps; at 30
  patches only 41 px would have been left for the values themselves.

## v3.24.1 - 2026-09-07

> **A follow-up to "Changed game values".** The area selection now stays put
> while you scroll through the values, and every change tells you by what
> percentage it moved.

### Improved

- **The area selection stays put.** The patch list and area buttons no longer
  scroll away — you no longer have to scroll back up to switch.
- **Opening a patch preselects the largest area** instead of "All". Across all
  areas the alphabetically first ones came first, so the interesting part was
  never visible.
- **Values now carry the percentage change** — `110 → 120 (+9 %)`. For very
  small numbers that is the only figure you can actually grasp.
- **No more scientific notation:** `0.00000125` instead of `1.25e-06`.

### Fixed

- **Area buttons were cut off on the right** — from the eighth button on they
  silently ran out of the window. This affected every button row in the
  program, not just this one.

## v3.24.0 - 2026-09-07

> **You can now see what a game patch changed about your ships.** The new
> "Changed game values" tab fetches the value diffs and shows, field by field,
> what it was and what it is now — increased in green, decreased in red. And
> since the source only keeps the last ten patches, everything stays with you:
> after a year you have a collection that exists nowhere else.

### New

- **"Changed game values"** in the *Update & About* group: which patch changed
  which values — ships, weapons, quantum drives, components. Press "Look for new
  patches" to fetch them; after that they stay with you, even once the source
  has dropped them.
- Increased values are shown in **green**, decreased ones in **red**, unchanged
  ones in grey. The colour shows the direction, not whether it got better —
  lower fuel usage is red and still good for you.
- Values are named properly: **Hydrogen tank** instead of
  `precomputed.fuel.hydrogenCapacity`. Unknown fields are left as they are.

### Fixed

- Very small values were shown as unchanged although they had changed — for
  fuel usage this affected **557 rows**, some by a factor of five.
- Clicking a fetched patch showed nothing.
- A patch that simply had not been fetched yet was reported as "no changes" —
  even with 352 of them inside.
- In a separate window, clicking empty space did not reliably move the cursor
  out of the input field.

## v3.23.0 - 2026-09-06

> **Pages are there instantly again.** Hardpoints and prices are now fetched in
> the background at startup, while you are still looking at the overlay —
> instead of when you open a page.

### Improved

- **Preloading happens at startup, not on the first click.** Measured on a
  set-up watcher: "Still missing" **2053 → 12 ms**, "My hangar"
  **1053 → 13 ms**, wishlist **9 ms**. Reported by Haldjas.
- "What to farm" calculated the material list **twice** — once for the display,
  once for the colours. Now once.

### Fixed

- A marked blueprint without a shop price triggered a lookup on every page
  build that could not succeed.

## v3.22.2 - 2026-09-06

> **Pages load instantly again.** A marked blueprint triggered a price lookup
> on every page build that could never succeed — and because nothing came back,
> it was tried again and again.

### Fixed

- **"Still missing" stayed empty and loaded forever** as soon as anything was
  marked. The farming list stored the blueprint name as an identifier, which
  produced an invalid request. Measured: the wishlist took **7.5 seconds**, now
  it takes **11 milliseconds**. Reported by Haldjas.
- Existing farming lists repair themselves on opening — nothing has to be
  entered again.
- An identifier containing spaces is no longer requested at all, it is logged
  instead. Anything like this now shows up immediately instead of quietly
  slowing things down.

## v3.22.1 - 2026-09-06

> **A fix for the material display from v3.22.0.** It showed two different
> stock figures for the same raw material on one page — and used a dot above
> where the total below used a comma.

### Fixed

- **"you have 0.00" next to the part, "you have 3.44" in the total below** —
  for the same ore. A marked blueprint now only states **what it needs**;
  whether that is covered is shown by the colour and the total. One page, one
  number. Reported by Haldjas.
- Quantities are written with a comma everywhere, not one way here and another
  way there.

## v3.22.0 - 2026-09-06

> **What you marked now shows what you have to farm for it.** Until now the
> material total sat at the bottom of the page only — which weapon needed which
> ore was impossible to tell.

### New

- **Every marked blueprint now lists its raw materials** — multiplied by the
  quantity and weighed against your stock. Gold means "short", green means
  "enough". Reported by Haldjas.

### Fixed

- **Marked items were not counted as "build yourself".** The page said "no
  blueprint available" and "Everything in stock — you can start right away" at
  the same time, with an empty warehouse. The reason: a marked entry only knows
  the blueprint name, but an identifier was being looked up.
- **A marked item stayed on the list although the blueprint had long arrived.**
  It used to be removed only on a fresh find; now the watcher tidies up on
  every start.

## v3.21.0 - 2026-09-06

> **Farm blueprints without the detour through a ship.** Until now every
> material list went through the wishlist: add a ship first, then fill its
> slots. For a helmet, a piece of armour or an FPS weapon that route did not
> exist at all — even though those are blueprints needing raw materials too.

### New

- **"Add to farming list"** now sits right next to the recipe in Crafting. One
  click and the blueprint lands under "What to farm" with its material — using
  the quantity shown beside it. Armour and FPS weapons included. Suggested by
  Haldjas.
- What you marked appears at the top of "What to farm", with quantity and a
  button to remove it. With nothing marked, the page says where the button is.

### Fixed

- **Yellow warning triangles appeared on every axis** ever since the watcher
  started telling the same stick apart under its old and new name: the valid
  entry was compared against the ineffective leftover, which produced a
  contradiction that was none. Only what actually applies is compared now.

## v3.20.0 - 2026-09-06

> **Your data folder can no longer go missing silently.** Until now it hung on
> a single inconspicuous file under Documents. Anyone who threw that away while
> tidying up got an empty inventory on the next start — with no hint that the
> data was still there.

### New

- **The folder is remembered in two places.** The second one sits where nobody
  tidies up with a file manager. If one goes missing, it is restored from the
  other — they heal each other.
- **Fewer blueprints than ever before? That is now stated**, right at the top
  of "Blueprint progress", together with the folder they were last stored in
  and the one being read right now. Blueprints do not disappear on their own —
  if the number drops, something is wrong with the location, and you should see
  it immediately. A deliberate reset does not trigger the message.

### Fixed

- **One stick with two names produced two tabs.** After moving from Windows to
  Linux the game names the same devices differently (`L-VPC Stick` instead of
  `LEFT VPC Stick`) — both sat side by side under the same identifier, holding
  different values. Anyone changing a setting might have hit the dead entry.
  Now the name the game currently uses counts; the other one moves to the
  ineffective leftovers.

## v3.19.3 - 2026-09-06

> **On Linux the watcher read the wrong mapping file.** It showed sensitivity
> and dead zone values that were never set in the game — and because the sticks
> are numbered differently in the old file, those values belonged to the wrong
> device on top of that.

### Fixed

- **There can be several `actionmaps.xml` files, and the watcher picked the
  wrong one.** On Windows the folders `USER` and `user` are the same; on Linux
  they are two separate ones. Anyone moving over from a Windows install ends up
  with both — holding different content. The watcher always tried `USER` first,
  regardless of age. Now the **most recently changed** one wins: the one the
  game actually works with.
- This affected everything coming from that file: sensitivity, dead zone,
  saturation, the device numbers and which function sits on which axis.

### New

- **If several mapping files sit side by side, "Axes & curves" now says so** —
  with the full path, the change date, and which one is being read. Until now
  this happened silently.

## v3.19.2 - 2026-09-06

> **The curve showed a sensitivity that did not exist on that axis.** An axis
> with no flight function still drew a clearly bent curve — with the sentence
> right below it saying no function is mapped there. Both on one page, about
> the same axis.

### Fixed

- **The curve used the sensitivity of the whole device.** If the other axes of
  your stick were set to 2, that 2 was drawn even where nothing is mapped at
  all. Only what actually sits on **this** axis counts now: a straight line
  without a function, the real value with one.
- If several functions share an axis and their values disagree, the line stays
  straight instead of guessing one of them.

## v3.19.1 - 2026-09-06

> **Ships bought with real money can now be added by hand too.** Anyone not
> using the browser extension got "bought in game" for every ship — with no
> choice and no LTI, although that is exactly what counts when claiming.

### New

- **Adding by hand now asks for the origin**: bought in game or with real
  money. For real money the **LTI** question follows — it decides whether your
  ship comes back with its loadout after a claim.

### Fixed

- **"changed" was cut off in the controls list** — the long action name beside
  it pushed it out of the window.
- The check counting the manual screenshots demanded a fixed number and turned
  red as soon as a page was added. It now verifies that every page has an image.

## v3.19.0 - 2026-09-06

> **Your hangar comes to the tool.** Add your ships and the watcher answers the
> question that follows every new blueprint: does this part even fit one of my
> ships? Plan what goes in each slot, see what it costs — bought or built —,
> what you still need to farm, and whether dismantling a wreck is worth it at
> all.

### New

- **My hangar** — its own "Ships" group. Import from the pledge store via the
  *Hangar XPLORer* extension or by hand; every ship carries its origin.
- **Fits your ship** — every blueprint shows which of your ships it fits and
  into how many slots.
- **Plan the loadout** — set what belongs in each slot, with grade and class on
  every part ("A · Military · blueprint only"). Military parts are included:
  not purchasable, but craftable.
- **Wishlist** — ships you are aiming for, with price and location. The loadout
  can be planned before you own the ship.
- **Still missing** — the bill across all ships: every item with ship and slot,
  buy or build per item, total and shopping route. Tick off what you fitted.
- **What to farm** — your stock weighed against everything you want to build.
- **What is inside?** — what a wreck carries from the factory and what it is
  worth in a shop.
- **Worth dismantling?** — what the fabricator returns. Six materials never
  come back; most parts contain at least one.
- **Fully fitted ships are marked** — with the reminder that a newly claimed
  ship returns in its factory loadout.
- **Device hub** on the controls page, with live monitoring.
- **Field of view** — measure your screen and rate your seating distance.
- Clicking empty space releases the cursor from a text field.

### Improved

- **Moving the storage folder now takes the data along** — verified copy, the
  old folder stays.
- The axis table shows which flight function sits on which axis.
- Sensitivity is adjustable without the sliders being squeezed to two bars.
- Identical slots share one row: 46 rows on a Cutlass Black become 18.

### Fixed

- **Windows opened anywhere** — with several screens even outside the visible
  area, which made the program unusable. All windows now centre themselves.
- **The mission log blocked for nine seconds** on first open — it now reads the
  logs in the background.
- The wishlist was deleted whenever anything on a ship was changed.
- Messages appear in the program's style instead of as system windows in the
  operating system's language.
- Amounts below ten are shown to two decimals.
- Two simultaneous writes to the same cache no longer collide.

### Thanks

For suggestions and reports: **Zwaersch (KRT)** for the salvage idea, the
wishlist and the wording fix, **Bushwick4712** for pointing out the mission log
not refreshing.

## v3.19.0-rc24 - 2026-09-06

> **Small amounts were shown wrong.** 0.64 became "0.6", 0.32 became "0.3" —
> with material amounts that almost all sit below one, that is not rounding
> any more, it is a different number.

### Fixed

- **Amounts below ten are shown to two decimals.** Affects the dismantling
  calculator and the farming list.
- "1 materials are not returned" now reads "Riccite is not returned."

## v3.19.0-rc23 - 2026-09-06

> **Is it worth dismantling?** A new tab under Salvage tells you before you cut
> what the fabricator gives back — and what vanishes for good. That is the
> difference between a worthwhile wreck and a part hauled for nothing.

### New

- **"Worth dismantling?"** under Salvage: pick a part and see what is inside
  and what you get back.
- **⚠ Six materials never come back** — Quantainium and Stileron among them.
  Most parts contain at least one; anyone dismantling just for the Quantainium
  hauled it for nothing. The page says so per material.
- Yield and duration come from the game data, not from the program — if CIG
  changes them in a patch, the answer changes with them.

## v3.19.0-rc22 - 2026-09-06

> **A bug deleted the wishlist.** As soon as you added a component to any ship,
> it was gone — the file was only half written. Fixed, and a check now guards
> it.

### Fixed

- **⚠ The wishlist disappeared** whenever anything on a ship was changed. The
  file holds two lists and only one was written — the other was erased.
  Changes to a wishlist ship were lost for the same reason.
- **The "Still missing" page failed with an error** as soon as a wishlist ship
  was involved: the shopping route expected a slot, which a whole ship does
  not have.
- **Three confirmation prompts raised an error** instead of asking.
- **Fitted parts no longer clutter the lists.** Neither in the cart under the
  ship nor under "Still missing" — both show what is left to do. The number of
  finished items is noted below; in the cart a click brings them back.
- "1 items from 1 ships" now reads "One item on 1 ship".

## v3.19.0-rc21 - 2026-09-06

> **Windows now open where you are looking.** Every window centres itself over
> the main window — previously the window manager decided, and with several
> screens that went wrong. Plus the cart hides what is already fitted.

### New

- **Clicking empty space releases the cursor from a text field** — as it works
  everywhere else.

### Improved

- **Fitted parts disappear from the cart.** One line gives the count, a click
  brings them back. A cart shows what still belongs in it.

### Fixed

- **Six windows had no position**, only a size: bindings, wizard, inventory,
  settings, field of view and versions. They now open centred over the main
  window.

## v3.19.0-rc20 - 2026-09-06

> **A dialog could render the program unusable.** It appeared off-screen, held
> everything as a modal window — and since you could not see it, it looked as
> if the controls were broken. All 46 such windows have been replaced.

### Fixed

- **A window off-screen.** Saving the joystick bindings opened a system window
  somewhere at the edge that could not be reached. The program could not even
  be closed afterwards.
- **The sidebar groups could not be expanded or collapsed** — it was the same
  invisible dialog holding the interface.
- **Messages now appear in the program's own style**, centred over the window
  and in the chosen language rather than the system's.
- **Ticked-off items drop out everywhere**: from the "still to get" count, the
  cart heading, the total and the farming list. What is built and fitted needs
  no more material.

## v3.19.0-rc19 - 2026-09-06

> **A crystal for the farming list.** The new workshop tab had no icon of its
> own yet and showed a placeholder character instead.

### Improved

- **"What to farm" now has an icon** — a crystal, fitting the ore it is about.

## v3.19.0-rc18 - 2026-09-06

> **Tick off what is done — and see what is still in the ground.** The tool
> cannot know whether a part you bought is already fitted; now you tick it off
> and the total shrinks with it. Plus a new workshop page weighing your stock
> against everything you want to build yourself.

### New

- **Tick off items.** Whatever you bought or built and fitted, you tick off —
  it stays in the list but no longer counts towards the total. One tick for
  both routes.
- **"What to farm"** in the workshop: every raw material missing for your
  planned parts, added up across all items. Ore below the required quality is
  named rather than passed over.
- **Fully fitted ships are marked** — with the reminder that a newly
  claimed ship comes back in its factory loadout, and without the right
  insurance everything you fitted is gone.
- **The ship row shows how much is still open** — no need to expand the
  loadout.
- **Military parts now appear in the picker.** They cannot be bought, only
  built — which is why they were missing entirely. A size 2 quantum drive
  gains two of them.
- **Grade and class on every part**, in the picker and on the slot:
  "A · Military · blueprint only". Where the class is unknown it is left out,
  not guessed.

### Improved

- **The tab is called "Still missing"** instead of "Shopping list" — it covers
  both routes, buying and building.
- The part picker can be searched by grade and class too: "stealth" finds the
  stealth components.

### Fixed

- **The "Buy" button was unreachable** whenever the shop name was long — the
  price text pushed it out of the window. Anyone who had switched to "build it
  yourself" could not switch back.
- The location appeared twice in the price line.
- **Grade showed as a number instead of a letter** on two parts out of three.
- A wishlist ship only got its slots after a restart.

## v3.19.0-rc17 - 2026-09-06

> **The hub now says what to do.** A stick with a new identifier looks like
> two problems and is one — the tool recognises that and offers the single
> action that fixes it. And when it is not unambiguous, it does not guess: it
> states what each device is missing, one by one.

### New

- **Shopping list as a tab of its own.** What to buy for the whole hangar, in
  one place.
- **Assignment assistant.** The device hub no longer just says what is going
  on, it says what to do. The most common case looks like two problems and is
  one: a stick with a new identifier appears twice — once as missing, once as
  unknown. One button re-links the bindings without touching a single binding
  line.
- **No guessing involved.** The re-link suggestion only appears when exactly
  one device is missing and exactly one new one is present. With several, the
  match would be guesswork — and a wrongly guessed replacement swaps two
  sticks, which you only notice in a fight. Each device then states its own
  problem instead.

### Fixed

- **A missing icon took the whole window down.** If an image file is missing,
  the affected button now falls back to text instead of aborting the build.
- **Wishlist ships get their slots right after being added** — they used to
  stay empty until the window was reopened.

## v3.19.0-rc16 - 2026-09-06

> **Which stick is js1, actually?** A computer holds three statements about a
> joystick — what the system sees, what the game last saw, and what the
> bindings say. Their numbers do not match: the same stick can be `js0` on the
> system and `js2` in the game. That is where most guides fall apart. Both now
> stand side by side at the top of the controls page, and when you unplug a
> stick the tool notices by itself.

### New

- **Device hub.** Every input device in one place: the number Star Citizen
  uses, the name the system knows it by, and the state. Four cases, each with
  a sentence saying what is going on — ready, no number in the bindings, not
  connected, or never seen by the game.
- **Live monitoring.** Plug a device in or pull it out and it shows within
  seconds. No system service and no extra package: the device list is read and
  compared with the previous one, the same way on Windows and Linux.
- **The wishlist is a tab of its own** under “Ships”. It used to sit at the
  bottom of the hangar page, unfindable behind forty ships.
- **Grade and class on the part picker.** You build a ship for a purpose —
  stealth, combat, mining. A plain list of names says nothing about that, and
  hardly anyone knows the names by heart. Every part and every slot now says
  what it is.
- **Shopping list across all ships.** What to buy for the whole hangar at
  once, instead of ship by ship.

### Improved

- **Sensitivity can actually be set now.** The sliders were squeezed between
  the label, their own save button and the value until two short bars were
  left that nobody recognises as a slider. They now use the same width and the
  same save button as dead zone and saturation.

### Fixed

- **The shop price in the shopping list was never looked up** — “looking it
  up …” stayed there forever and the total stayed at 0 aUEC.
- **Switching back to “Buy” did not work.** The button only appeared when the
  price was known; anyone who had switched to “Craft it yourself” was stuck.
- **“New” markers added** for hangar, wishlist and salvage — all three were
  missing them.

## v3.19.0-rc15 - 2026-09-06

> **Two sticks, one setup.** “Axes & curves” now does everything fine-tuning
> needs: dead zone, saturation and sensitivity on sliders, with the curve next
> to them showing what happens as you drag. One button copies it all to the
> second stick, another swaps the bindings across when they end up on the
> wrong hand after a restart. And whole setups can be saved under a name —
> “with pedals” and “without pedals” are two clicks apart.

### New

- **Swap the bindings of two sticks.** If the whole set of bindings ends up on
  the wrong hand after a restart, one button swaps which stick has which
  number. Not a single binding line is touched, and dead zone and saturation
  stay with their device.
- **Device sets.** A whole setup under one name — say “with pedals” and
  “without pedals”. Dead zone, saturation and sensitivity are stored; if a
  device is missing when applying, it is skipped and named.

- **Remove old device entries.** Star Citizen adds another entry for every new
  device identifier and never cleans up — a single stick had three of them in
  the file. Because they contradict each other, the notice “old settings that
  no longer do anything” never went away: carry one over and the next one
  differs. One button now removes everything that no longer belongs to a
  connected device.

- **Set the sensitivity.** The middle of the curve — above 1 aiming gets
  finer, below 1 more direct. One stick axis often carries several functions
  (the Y axis typically pitch **and** vertical strafe), each with its own
  value; each therefore gets its own slider.

### Improved

- **“Axes & curves” now sits under “Advanced”.** The page writes to the file
  the whole control setup depends on — anyone who does not know what
  saturation is can make their stick unusable with it. “Field of view” stays
  in plain sight: it writes nothing, it only calculates.
- **The notice about leftovers sits at the bottom and is collapsed.** It used
  to be gold and right at the top, reading like an error you have to click
  away — with the result that people work through the buttons and overwrite
  working values with old, contradictory ones. Now the first thing it says is
  that there is nothing to do.
- **The backup includes the game settings too.** `attributes.xml` holds the
  field of view and the graphics options; until now a restore would have
  brought back the controls but lost the field of view.
- **The manual shows what the three values do** — four curves side by side, in
  both languages.
- **The notice about old settings explains itself.** It used to say only that
  the setting was attached to “the device’s old identifier” — correct, but
  meaningless. It now says what that means for the player and what the button
  next to it does.

### Fixed

- **Values arrived differently in the file than they were set.** The slider
  snapped every value to its own step size the moment the page opened — so it
  read “unsaved change” straight away, and saving wrote values into the
  bindings file that nobody had set.
- **The dialogs on “Axes & curves” and “Field of view” looked like the
  operating system’s** — a white box with grey buttons in the middle of a dark
  window, and they opened near the bottom instead of centred.
- **Buttons with long device names were cut off.** They now wrap instead of
  running out of the window.
- **The page jumped to the top when an axis was clicked.** The scroll position
  now stays put.
- **“Dead zone: was 0.1 → now 0.1”** appeared in the findings where there was
  no difference at all: two values less than a thousandth apart look identical
  on screen and now count as identical.
- **The transfer and swap buttons now say what they do.**

## v3.19.0-rc15 - 2026-09-06

> **Picking a part now actually puts it in the slot** — and a ship on your
> wishlist can be kitted out before you own it. That is where planning is worth
> the most: before the purchase, while the total is still a decision.

### New

- **Wishlist ships can be kitted out.** The "Loadout & shopping cart" block now
  sits under every ship on the wishlist too — plan what goes in while you are
  still saving up, and see the ship price and the parts together. It stays
  planning: a wishlist ship never shows up under "fits your ship".

### Fixed

- **Clicking a part did not insert it.** The picker opened, the click did
  nothing — no message, no error.

## v3.19.0-rc14 - 2026-09-06

> **You can now see that slots are clickable.** They were before — nobody said
> so.

### Improved

- **An expand arrow on every slot.** Clicking the row opens the part picker;
  until now the only hint was the mouse cursor, if you happened to pass over
  it. Every other expandable row in the program has that arrow.

## v3.19.0-rc13 - 2026-09-06

> **The loadout list fits on a screen again.** Sixteen identical missile slots
> in a row were not a list but a wall.

### Improved

- **Identical slots share one row**, with the count in front: 46 rows on a
  Cutlass Black become 18. What you pick there applies to every slot in the
  row — with "16 x Missile S2" you mean all sixteen.
- ⚠ If you fit a single slot differently, it leaves the group and stands on its
  own. Otherwise your change would disappear behind a "16 x".

## v3.19.0-rc12 - 2026-09-06

> **A wishlist for ships you still have your eye on.** Note down what you want
> to earn or buy — next to it you see what it costs and where to get it.

### New

- **Wishlist** under "My hangar". Ships and vehicles you want, with purchase
  price and location, plus the rental price where there is one. Anything not
  purchasable in-game says so. Suggested by Zwaersch (KRT).
- ⚠ Anything already in your hangar cannot go on the wishlist — and the
  wishlist never shows up under "fits your ship". A wish is not a possession.

### Improved

- **German wording:** "Ausstattung" instead of "Auslegung" for a ship's
  loadout — the latter was a literal translation that sounded like engineering.

## v3.19.0-rc11 - 2026-09-06

> **The Windows build stopped completing.** A single special character in a
> test message was enough — on Linux this never shows, because every character
> can be printed there.

### Fixed

- **The self-test no longer counts tabs by hand.** A written-down number had
  to be updated for every new section and failed even though nothing was
  broken. It now compares what the language switch is meant to check: that
  no tab is missing afterwards.
- **The build did not complete on Windows.** An arrow character in a test
  message made the self-test abort there with an exception — the Windows
  console cannot print it, and on Linux it never shows. A new check catches
  this from now on.

## v3.19.0-rc10 - 2026-09-06

> **Tell the tool how your ship should look — it tells you what you still
> need.** Under „My hangar" you can now set what belongs in each slot. Anything
> that is not stock ends up in a shopping list — and every item shows **both**
> numbers: what it costs in a shop, and what it costs you in materials if you
> craft it yourself. Which way you go is your call.

### Improved

- **The confirmation dialog now looks like the program.** "Discard remembered
  wrecks" opened the operating system's dialog — a white box with English
  buttons in the middle of a dark German window.
- **"Clear input" in salvage.** A search field you can only empty with the
  backspace key is a nuisance with "Anvil F7C-M Super Hornet Mk II".
- **Wording fixed** in the German text: the English "brick" had been
  translated too literally. Reported by Zwaersch (KRT).

### New

- **Axes & curves.** A new section shows how sharply each stick axis responds:
  dead zone and saturation as a curve, switchable between quadrant and full
  view, plus a large view in its own window.
- **Settings that no longer do anything are found.** Star Citizen ties dead
  zone and saturation to the device identifier. When a stick gets a new one —
  a different USB port, new firmware — the game treats it as a new device, and
  the old values stay in the file without any effect. Nothing in the game
  shows this. The section lists them and restores them at the press of a
  button.
- **Set up two sticks alike.** One button copies dead zone and saturation for
  every shared axis to the other device — flying HOSAS otherwise means typing
  the same number a dozen times.
- **Field of view.** There is exactly one field of view at which the image
  appears as large as the real thing would — sizes and distances then match.
  The new section works it out and tells you where you would have to sit for it.
- **Measure the screen with a bank card.** A full-screen window shows a
  rectangle you drag to the size of your card — every bank card measures
  85.60 × 53.98 mm. More accurate than any device query, and with several
  screens the only figure that is correct at all.
- **Sweet spot and traffic light.** Next to the value set in the game it shows
  how far away you would have to sit for it — and whether your own viewing
  distance matches.
- **Save a loadout.** For every ship in your hangar you can set, slot by slot,
  which part belongs there. What the ship carries from the factory is always
  shown next to it.
- **Shopping list.** Everything that differs from the stock loadout is listed
  below, with a total.
- **Buy or craft, per item.** Both costs sit side by side: shop price with
  location, next to material cost and crafting time. Items without a blueprint
  say „buy only". If a recipe needs a resource no shop sells, it says so — the
  material cost is then a lower bound, not a final figure.
- **Shopping route.** For everything you buy, a route with as few stops as
  possible, grouped by location. Two shops at the same station are one stop.

## v3.19.0-rc9 - 2026-09-06

> **All 265 ships checked one by one.** 225 find their loadout data, 35 are
> concepts — leaving five that simply do not exist in the source.

### Improved

- **Hammerhead, Idris-P and San tok.Yāi are found now.** Their names differ so
  much in the source that no rule catches them — they are listed in a short,
  visible mapping instead. Same approach as the blueprint corrections.
- **Names with accents are read correctly.** "San tok.Yāi" became `santokyi`
  when compared — the `ā` fell out and the name matched nothing.
- **"RSI Ursa" now maps to the Rover.** Without a suffix the base version is
  meant; before, three equal candidates stood there and none was picked.

## v3.19.0-rc8 - 2026-09-06

> **Ship matching has been counted through.** Out of 265 ships, **220** now
> find their loadout data; 35 of the rest are concepts that do not exist in the
> game. And salvage got a button to discard what it remembered.

### New

- **"Discard remembered wrecks"** in salvage. Ships you looked up are kept so
  they appear instantly next time — now you can also get rid of them without
  deleting a file by hand.

### Improved

- **Contracted manufacturer names are recognised.** "Aegis Gladius Valiant" did
  not find its data because the source lists the manufacturer as `aegs` — not a
  prefix of "Aegis" but a contraction. Same for `anvl` (Anvil) and `drak`
  (Drake).
- **Completely different manufacturer names no longer get in the way.** "C.O.
  Mustang Alpha" is `cnou_mustang_alpha` in the source, "Greycat PTV" is
  `gama_ptv` — the manufacturer may now be missing when matching, as long as
  the rest fits.
- **Add-on parts are no longer in the ship list.** "Retaliator Cargo Module"
  and the Endeavor pods are not ships; in salvage they wrongly showed the
  loadout of the whole parent ship.

### Fixed

- **"Not flying in the game yet" also appeared for ships that do fly** — the
  Hammerhead and the Idris-P among them. That statement now only appears when
  UEX really lists the ship as a concept; otherwise it says that no data is
  available.

## v3.19.0-rc7 - 2026-09-06

> **A wreck is drifting in front of you — is getting out worth it?** The new
> *Salvage* section shows what a ship carries from the factory and what those
> parts are worth in a shop. And it says when the number does **not** apply.

### New

- **Salvage: "What's inside?"** Pick a ship and you see its factory loadout —
  coolers, shields, drives, weapons, each with size, grade and shop value, plus
  the total. Ships you looked up once are there instantly next time.
- ⚠ **The warning is at the top, not in the small print:** the numbers apply to
  **NPC wrecks**. A player ship turns into a brick as soon as its owner claims
  the insurance — parts taken out of it are worthless then, and only scraping
  the hull pays off. Suggested by Zwaersch (KRT).

### Improved

- **Fixed parts are left out of the total.** Armour and structural parts cannot
  be removed; counting them would show a value nobody can get out of the wreck.
  Turret weapons stay in — the turret is fixed, the guns inside it are not.

## v3.19.0-rc6 - 2026-09-06

> **The advice that was waiting for the move.** If you boot the same machine
> into Windows sometimes and Linux other times, you otherwise keep two separate
> inventories — without noticing.

### New

- **Guidance for dual-boot players**, in the in-app help and in both READMEs:
  put the folder for your data on a disk both systems can see, and set it the
  same way in both. Then there is only one inventory — nothing is synced, so
  nothing can drift apart.

## v3.19.0-rc5 - 2026-09-06

> **The storage folder now takes your data with it.** Until now switching only
> set the path — the blueprints stayed behind, and after a restart the tool
> looked empty. Crafting also finally shows the size, grade and class of a
> blueprint.

### New

- **Size, grade and class in crafting.** An expanded blueprint now shows
  "Military · Size 4 · Grade A" next to the manufacturer. For armour and
  handheld weapons nothing is shown — those values mean nothing there.

### Improved

- **The storage folder moves.** When switching, the tool asks whether the
  existing data should come along, checks beforehand whether the new location
  can be written to at all, and compares every copied file with the original.
  **The old folder is left completely intact** — nothing is deleted. If there
  is already a storage folder at the target, it is not touched; you are asked
  whether you want to use it.
- **"Fits your ship" can no longer be missed** — the line is bold and coloured
  instead of grey.

### Fixed

- **"Fits none of your ships" also appeared when the data was simply
  missing.** Both looked the same in the program and mean the opposite. It now
  says the data is still being fetched — and fetches it.
- Armour pieces and handheld weapons were given a size and grade they do not
  have.

## v3.19.0-rc4 - 2026-09-06

> **Ships added by hand now find their slots.** And one button is gone that
> nobody needed.

### Improved

- **The "Fetch slots" button is gone.** It fetched what is already fetched
  after an import or a manual entry — and so only raised the question what it
  was for. Missing data is now pulled in when the page opens, in the
  background and without being asked.
- The manual has a picture of **My hangar**.

### Fixed

- **"Anvil Arrow" did not find its data.** Adding a ship by hand brings no
  manufacturer code — and `anvl` is not the start of "Anvil" but a
  contraction. Matching now knows all 152 manufacturer names and their codes.
- **Slot data from an earlier test build is fetched again.** It lacked a field
  the matching relies on; without it a hangar looked as if it had no data.

## v3.19.0-rc3 - 2026-09-06

> **Two touch-ups to ship matching.** Names written as one word were not
> found — and where a concept note appears, it now says where it comes from.

### Fixed

- **Names written as one word now find their ship.** "L-22 Alpha Wolf" was not
  recognised because the slot data spells `alphawolf` as a single word.
- **"Concept" now names its source.** That information comes from UEX and is
  not always current — the A.T.L.S. IKTI is listed there as a concept although
  it is flown in the game. Instead of a claim about the game, it is now a
  third-party note with an attribution.

## v3.19.0-rc2 - 2026-09-06

> **The hangar now finds its ships.** Fighters, racers and exosuits could not
> be added at all, and ships that have been flying for ages were listed as "not
> in the game yet". Both are fixed; the hangar also moved out of the workshop
> into its own *Ships* section.

### New

- **Its own *Ships* section** in the sidebar, between blueprints and workshop.
  A hangar is not an ingredient for crafting, and the section will grow.

### Improved

- **Every ship is offered, not just the ones with cargo space.** The list had
  134 out of 280 — Arrow, Gladius and A.T.L.S. IKTI were missing entirely.
- **The picker scrolls.** Instead of ten names and "124 more" you see every
  ship and can browse; a line above explains how the field works.
- **Dots and hyphens no longer matter when searching.** "ATLS" finds
  "A.T.L.S." and the other way round.

### Fixed

- **"Not in the game yet" showed for ships that have long been flying** — the
  Ironclad Assault and the F7C-M Super Hornet Mk II simply were not recognised.
  Matching now understands spelled-out manufacturers ("Drake" ↔ `drak`) and
  roman numerals ("Mk II" ↔ `mk2`). Where nothing is really known it says "no
  slot data"; "Concept — not in the game yet" only when that is actually
  backed up.
- **"In-game" now reads "bought in-game"** — it describes where a ship came
  from, not where it is.
- The no-results message talked about commodities instead of ships.

## v3.19.0-rc1 - 2026-09-06

> **Your hangar joins in — and with it the question that follows every new
> blueprint: does this part even fit any of my ships?** Add your ships, and
> crafting will tell you where the blueprint belongs. You can pull the hangar
> out of the pledge store in one go; ships bought in-game go in by hand right
> next to it.

### New

- **My hangar.** A new section under *Workshop*: which ships you own, where
  they came from, and how many slots they have.
- **Import from the pledge store.** The browser add-on *Star Citizen Hangar
  XPLORer* puts your hangar into a file — the watcher reads it and takes over
  ships along with LTI and pledge names. Use the JSON file; CSV is read as
  well, but came out incomplete in a real export.
- **Add by hand.** Ships bought in-game are in no export. Every ship records
  where it came from.
- **"Fits your ship".** Crafting now shows, right below the shop price, which
  of your ships the part fits — and how many slots it has there. With no ships
  added it points you to where you add them, rather than saying "fits nowhere".
- Slot data comes from **erkul.games** and is stored on your own machine. Only
  what you actually have in your hangar is fetched, and only once per game
  patch. Suggested by Zwaersch (KRT).

## v3.18.2 - 2026-09-06

> **A button that says what it does.** It read "Refresh now" — but it fetches
> the data and writes the whole block back into the game. It now reads "Insert
> again".

### Improved

- **"Insert again" instead of "Refresh now".** The button under *In-game texts
  → By hand* fetches the contract data **and** writes the entire block back in.
  "Refresh" described only half the work and sounded like a look-up. The
  mention in the note below it follows suit.

## v3.18.1 - 2026-09-06

> **Reputation now catches your eye.** It had been in the contract texts for a
> while — just in the same colour as everything else, which is why people kept
> missing it. Now it is blue like the other details. And where the game has no
> reputation values, it says so instead of leaving the line out.

### Improved

- **Reputation inside the blueprint block is highlighted too.** Cooldown and
  shareability already were, the two reputation lines above them were not — in
  a real installation that came to roughly a thousand lines lost among the
  highlighted ones. Reported by Bushwick4712 (KRT).
- **"No data" instead of a missing line.** For 109 contracts the data source
  has no reputation values. Until now the line was simply absent, which looked
  like the tool skipping them. Now it says there is nothing to find — it did
  look.

## v3.18.0 - 2026-09-06

> **Your contract log finally tells the truth.** Until now every contract you
> did not explicitly abandon counted as completed — failed ones included. Now
> you see at a glance how it ended: green for completed, red for abandoned and
> failed. Six filter buttons show you each kind on its own. And an abandoned
> contract disappears from the overlay right away instead of lingering there.

> [!important]
> **One click worth making:** Under *Advanced → Blueprint collection* there is
> "Read logs again". That run now re-evaluates your contract log as well — the
> only way the improvements reach what is already in there. On a grown log it
> corrected **102 contracts**.

### Fixed

- **An abandoned contract now disappears from the overlay.** When you abandon a
  contract, the game reports it without the name — only with an identifier.
  That was exactly the message the watcher ignored, so the contract stayed
  listed as running even though the contract log already had it as abandoned.
- **Failed contracts counted as completed.** Star Citizen tells apart
  abandoned, failed and completed — the watcher only knew "abandoned" and
  counted everything else as a success. In a grown log that was **52**
  contracts shown in green although they had failed.
- **The scmdb.net export works again.** scmdb changed its file format — the
  watcher was still writing the old one, so uploads no longer reached your
  collection there. Every entry now carries the identifier scmdb uses for its
  blueprints. Spotted in an export file from Zwaersch (KRT).

- **"Read logs again" only did half the job.** The run added missing
  blueprints but left the contract log untouched. Any improvement to the
  evaluation therefore only reached future contracts — whatever was already
  stored stayed wrong. Both are covered now, and the message tells you how
  many contracts were added and how many were corrected.

### Added

- **Six filter buttons in the contract log.** All · in progress · completed ·
  abandoned · failed · no longer open. Each button carries the colour of its
  contracts, the same one they have in the list.

### Improved

- **How a contract ended is now visible at a glance.** Green for completed,
  pale red for abandoned and failed, grey for "no longer open". Before,
  abandoned and no longer open were both grey and impossible to tell apart.

## v3.17.3 - 2026-09-05

> **Switching channels no longer costs you your history.** The watcher now also
> reads the logs of neighbouring channels — move from HOTFIX to LIVE and you
> keep everything. And reset tells you what it costs beforehand.

### Fixed

- **Logs from neighbouring channels are now read too.** Moving from HOTFIX to
  LIVE (or back from PTU) left your entire history in the other folder: one
  reporter got just **three** blueprints out of 221 logs because the rest sat in
  the HOTFIX folder.

  It is the same person with the same save — only the channel differs. **Only
  LIVE and HOTFIX**: PTU, EPTU and Technical Preview run on their own saves, so
  blueprints unlocked there are not yours on LIVE. The search also only looks
  beside a real `StarCitizen` folder; if your game lives elsewhere, you still
  get exactly your folder.
  Reported by **Zwaersch**.

### Improved

- **The reset warning now states numbers.** One reporter took his inventory
  from **232 down to 3** this way — the warning was correct but had no figures:
  his 221 logs held just three blueprints. It now reads "You have 232
  blueprints. 3 come back from your logs — 229 will be lost."
  Reported by **Zwaersch**.

## v3.17.2 - 2026-09-05

> **Stale entries in the mission log now really do clear themselves.** The rule
> for it has been there since v3.15.8 — its result just never reached the file.
> And the blueprint list now says what it cannot know.

### Fixed

- **A contract that was long gone still sat there as "in progress".** The
  clean-up rule worked correctly, but was only applied to freshly read logs —
  and anyone who has read them all already (that is everyone, day to day) never
  got there. Measured: 3 open in the saved state, only 2 when read fresh.

  The saved state is now checked against the most recent logs on every start.

- **The inventory import did not know the newer scmdb.net export** and rejected
  it with "I do not know this file". The site changed its format; both are read
  now. Only what is marked as completed there is taken over.
  Reported by **Zwaersch**.

### New

- **A note about the limits of the recording.** The watcher only knows what
  appeared in the logs since it was set up; Star Citizen deletes older ones
  itself. Anyone who played before that has blueprints the tool knows nothing
  about.

  This is not a bug and cannot be fixed — checked against 194 logs: **every**
  blueprint message they contained did end up in the inventory. The gap comes
  from before. So the line says what actually helps: compare once with the
  fabricator in game and tick them off by hand.

## v3.17.1 - 2026-09-05

> **The data now comes by the route meant for it** — and the person behind it
> finally gets named.

### Improved

- **Fetched from the GitHub mirror** that **Krovax** set up specifically for
  programs, instead of straight from the website. If something is not there,
  the website is still asked — both are expressly permitted.
- **Krovax is now on the thanks page.** He gave permission and provided the
  data for it; until now only the bare licence was listed, as if we had helped
  ourselves.

## v3.17.0 - 2026-09-05

> **The contract text now says WHO the reputation goes to — and of what kind.**
> Not just "150 XP" any more, but `Headhunters +150 Standing`. Contracts that
> pay two parties list both.

### New

- **Reputation by party and kind.** Star Citizen has six kinds — **Standing**,
  Affinity, Bounty Hunting, Hauling, Security and Barter & Trade — and one
  contract can credit several organisations at once. That is what you now see:

  ```
  # Reputation: Citizens For Prosperity +100 Standing, Citizens For Prosperity +50 Affinity
  ```

  Measured on a real install: **661 contracts** get the line, 102 of them with
  more than one party.
  Suggested by **Bushwick4712**.

- **The figures come from a second source**, because the existing one does not
  have them: it knows the reputation only as a number, without party or kind.
  It is fetched once per game version and leaves 71 KB behind instead of
  12.5 MB. With no network it simply keeps the last state.

## v3.16.0 - 2026-09-05

> **Reputation and cooldown now appear in almost every contract — and in
> blue.** Until now only contracts with blueprints got them; everything else
> came up empty, even though the figures were there all along.

### New

- **Contract details in almost every contract.** Reputation, cooldown and
  shareability only appeared where the contract also offered blueprints. The
  data covers **816 of 818** contracts, though — now it is written where there
  is no blueprint either. Measured on a real install: **from 339 to 659**
  contracts.
  Reported by **Bushwick4712**.

- **The figures are highlighted**, in the same blue as the `[BP!]` tag — they
  used to sit unremarkably in the middle of the text and got overlooked.

### Improved

- **Other tools' figures are left alone.** If you also run MrKraken
  StarStrings, you will not get its reputation line twice: where one is already
  there, we add none — the same rule that has always applied to the `[BP]` tag.

## v3.15.10 - 2026-09-05

> **Clicking next to a text field ends the entry** — everywhere in the program,
> not just where it happened to come up. And play time now really shows your
> old logs instead of "0 min".

### Fixed

- **Play time showed "0 min" even though logs were there.** It only got to see
  the files the mission log did not already know — and on a grown install that
  is none of them. It now looks for itself and remembers what it had.
- **A click into empty space ends the entry.** The cursor used to keep blinking
  in the field and what you typed never reached the error report — both the
  name and the description were affected. This is now a rule of the whole
  window: click next to a text field and you are done typing, whichever field
  it was.

### New

- **A switch for play time** under *Settings → General*, **off** by default.
  Counting happens from the start either way — Star Citizen clears out its old
  logs, and what is gone cannot be recovered. Turn the display on later and the
  time is still there.

## v3.15.9 - 2026-09-05

> **Your play time now sits in the top bar** — the total, and while you play
> the current session next to it. Counted from the game's own logs and kept for
> good: Star Citizen clears out its old logs, the count stays.

### New

- **Play time in the title bar.** Next to "Backup" you now see how long you
  have played, with the running session in brackets while you play. Refreshes
  once a minute.

  Every session where you actually made it into the game counts — a start that
  never got that far is not play time. Short sessions count too; drawing a line
  there would be a claim about what "real" playing is.

  The count starts with the oldest log the tool can find, which on a grown
  install is several weeks back. Hover the entry and it tells you since when.

- **Its own database, and it is in the backup.** Star Citizen only keeps a
  limited number of logs; what disappears from those stays here. Moving to
  another machine, the backup button takes it along with no extra step.

### Improved

- **README tidied up:** the note under the screenshots still claimed v3.0.0,
  play time and "report a problem" were missing from the feature list, and two
  entries carried a text character instead of an icon.

## v3.15.8 - 2026-09-05

> **Stale entries now clear themselves even without a new contract.** Log out
> without handing in, then fly a session with no contracts at all, and the old
> entry used to sit in your log forever. Not any more.

### Fixed

- **A contract that was long gone stayed marked as open.** Until now such an
  entry was only cleared once a later session mentioned *other* contracts. Play
  a long session and take on none at all, and that moment never came.

  Now the silence counts too: if you are **in game for an hour and a half** and
  have no contract in your journal that whole time, you have none.

  A short failed start deliberately does **not** count — those often mention no
  contract even though one is still running. The threshold is measured against
  every log on file: from one hour onward no contract is ever closed wrongly;
  an hour and a half is what we use, for margin.

## v3.15.7 - 2026-09-05

> **No more "in progress" while the game is closed.** Log out without handing
> in or abandoning, and your last contract stayed marked as running forever.
> Now it reads "still open" — which is still true the next morning.

### Fixed

- **The last contract before logging out stayed on "in progress" for good.**
  The game writes no ending to the log when you log out, and such a case is
  only cleared up once a later session no longer mentions the contract — which
  never happens for the last one. While the game is not running it now reads
  **"still open"**.

  The contract is deliberately **not** closed: it is still accepted in game,
  and Star Citizen reports it again next time you log in. Only the wording was
  wrong — "in progress" claims "right now".

## v3.15.6 - 2026-09-05

> **The report page is made for writing now.** The field for your description
> is four lines tall and spans the full width, so you can read back what you
> are reporting before you send it. Paragraphs are kept.

### Improved

- **A proper text box for "What happened?"** — four lines, full width, below
  the description instead of squeezed in beside it. Before, you only saw a
  snippet while typing.
- **Lists stay lists.** Write three steps on separate lines and they appear on
  separate lines in the report — previously they were run together into one
  paragraph, and the sequence is exactly what makes them useful.
- **The note "You see exactly what you send" now sits above the buttons**
  instead of below them. It answers the question you ask yourself before
  clicking — and it can no longer drop off the bottom edge.
- **The "Info" group can no longer be collapsed.** That is where "Report a
  problem" lives — collapse it and you hide the way to get a problem off your
  hands, then go looking for it exactly when something is already wrong. Every
  other group stays collapsible. If you had it collapsed, it is back.

## v3.15.5 - 2026-09-05

> **The error report gives away nothing it shouldn't.** And the "What
> happened?" field is now empty again whichever way you send it, not just after
> pressing Send.

### Fixed

- **"Copy details" and "Report" clear the message field too.** Previously only
  Send did — anyone reporting another way would have had today's sentence
  quietly attached to their next report. If sending fails, it stays put.
- **Credentials no longer reach the error report.** If sending failed, the
  reporting address could end up in the report via the error log — and reports
  get shared publicly. The same now goes for access keys and tokens in
  addresses. The data lookup addresses stay readable: they tell you which
  request went wrong, which is exactly what you need.

## v3.15.4 - 2026-09-05

> **Blueprint found, count right.** The tool announced the new blueprint, but
> the list kept showing the old number without a green tick. Fixed — and the
> checkboxes in game now keep up while you play instead of hours later.

### Fixed

- **A new blueprint appears in the list straight away** — with the right count
  and the green tick. Until now the list showed the state from the moment you
  first opened it, and switching to another page and back did not help either.
  Reported by **Bushwick4712**.
- **Four more pages were just as stale**: "How far am I", "Crafting", "Backup &
  transfer" and "About" showed blueprint counts from startup. So did the error
  report — it carried the inventory from back then.
- **The checkboxes in game no longer lag behind.** They were only refreshed
  every six hours, together with the network lookups. Play a session and stop,
  and a blueprint you had just received still showed as missing in the mission
  text. Now it is checked every 30 seconds.

### Improved

- **The "What happened?" field is empty again after sending.** Otherwise your
  sentence from today would hang on next week's report. If sending fails, it
  stays put.

## v3.15.3 - 2026-09-05

> **Say what happened in the error report.** Next to your name there is now a
> field for one sentence — it appears at the top of the report, where it
> belongs.

### New

- **"What happened?" field** on the *Report a problem* page. One sentence is
  enough; it lands at the very top of the report, ahead of all the technical
  details. Not stored — it belongs to this one report.
  Idea by **Bushwick4712**.

### Improved

- **Two buttons removed** from the report page: "Save as a file" and "Open own
  folder". Nobody has used them in over a year, and both created work instead
  of saving it. "Copy details" does the same in one step less.

### Fixed

- **The mission log did not refresh when opened for the first time.** Start the
  watcher in the morning, hand in contracts at noon, then switch here for the
  first time — you saw the state from startup.
  Reported by **Bushwick4712**.

## v3.15.2 - 2026-09-05

> **Routes: the inputs stay put when you scroll down to the runs.** Starting
> point, cargo space and ship used to scroll out of view — on smaller windows
> immediately.

### Fixed

- **Routes: starting point, cargo space and ship scrolled away.** They now stay
  fixed; only the runs below them scroll. Reported by **Morkhan**.
- **Routes: both ends of a run are now named in the row** — "Aluminum · buy at
  Nyx Gateway → sell at Terra Gateway". It used to show only the destination
  behind an arrow; where to buy followed from the heading above it alone.
- **Nothing was shown next to "Find best routes anywhere"** while no trade posts
  had been collected. It now reads "0 of 184 trade posts" — so it is at least
  visible that the button collects something.
- **The error report shows more pages** (24 lines instead of 12): fetching the
  report means clicking through the info pages first, which pushed out exactly
  the page in question.

## v3.15.1 - 2026-09-05

> A small follow-up to v3.15.0.

### Fixed

- **Selling: the text cursor stayed in the amount field** even after clicking
  elsewhere — as if you were still typing.

## v3.15.0 - 2026-09-05

> **Shops now lists everything somebody sells — not just what you can craft.**
> 1,528 parts instead of 893: missiles, bombs, ammunition, weapon attachments,
> plus 174 ships to buy or rent. Every row shows class, size, grade and
> manufacturer, and you can filter by them — so you find the quantum drive that
> fits your ship without knowing all 44 names.
>
> Round trips finally work in Routes, and the best chains can be searched across
> every trade post. Plus a dozen small things that matter more day to day than
> they sound: lists that close again, dropdowns that wrap instead of being cut
> off, and data that only reloads after a patch instead of every week.

### New

- **Shops lists everything you can buy, not just what you can craft.** 1,528
  parts across 38 item groups — missiles, torpedo tubes, bombs, attachments,
  ammunition. The Boomtube Rocket shows up with its 19 shops in Pyro.
- **Ships to buy and rent.** 174 ships with purchase price, daily rental and
  cargo capacity, grouped by manufacturer, cheapest first.
- **Class, size and grade per item.** Military, civilian, industrial, stealth,
  competition, medical, mining, salvage — and grades A to D. As dropdowns and
  on every row, alongside the manufacturer.
- **The search finds item groups too.** "Radar", "missiles", "coolers" — no need
  to know whether something sits under Systems or Ship weapons.
- **Best chains anywhere in the verse.** Stop count, round trip and "short
  distance" apply after the full sweep across every trade post.
- **Manufacturer picker for ships (Routes).** 134 ships with cargo space; if you
  do not know the name, click your way there and the capacity fills itself in.
- **Enter the amount right in Selling.** Every picked commodity has its own SCU
  field — no detour through the cargo hold.
- **"Reset" in Shops and Routes.** One click and every dropdown, search field
  and input is back to its starting state.

### Improved

- **The list is grouped by item group** — coolers, quantum drives, power plants
  and shield generators with a heading and a count, instead of 176 names in a
  row. A chosen group is shown in full.
- **"My stock" is now "Material storage"** — matching the cargo hold.
- **Shops and ships only reload after a patch**, not every week. The catalogue
  is fetched in the background at startup so nobody waits on an empty list.
- **Picker fields open when you click into them** and close again when you click
  elsewhere or press Escape.
- **Search field and dropdowns stay put while you scroll.**
- **Chains show profit and outlay** — and what you need up front.
- **Clearer section names** throughout.
- **The change history groups patch versions** — v3.13.0 to .3 appear as one
  entry "v3.13".

### Fixed

- **Round trips never found a route.** Whether 2, 3 or 4 stops, it always said
  "no route". Now it tells you what to buy for the way back.
- **Dropdowns are no longer cut off** — they wrap instead.
- **HTML entities in names** — "Grey&apos;s Market" is back to "Grey's Market".
- **Controls: "Reset to default" was cut off** and sat next to four harmless
  buttons. It now has its own line.
- **Controls: mouse, keyboard and gamepad disappeared** when the window was made
  smaller.
- **Routes: large empty area above the inputs**, and the location list appeared
  at the bottom instead of under the search field.
- **Shops: clicking a part left the screen blank.**

## v3.15.0-rc13 - 2026-09-05

> **The amount now sits on the commodity itself.** Every picked commodity has
> its own SCU field — nothing left to mix up.

### Fixed

- **Amounts jumped between commodities.** A single amount field had to guess
  which one you meant, and guessed wrong as soon as you typed the number
  before picking. Every chip now has its own field.
- **Clicking empty space closes the picker list.** It used to close only when
  you clicked into another input field.
- **A test build appeared in the change history** (v3.11.1-rc2) even though
  that version never existed. Its content is in v3.12.0.

## v3.15.0-rc12 - 2026-09-05

> **The amount in Selling now takes effect immediately** — even when you type
> it after picking the commodity. And the dropdowns wrap instead of being cut
> off on the right.

### Fixed

- **The SCU amount was ignored** when the commodity had already been picked —
  the normal case. It now counts right away: the chip reads "Gold · 100 SCU"
  and the table calculates with 100 instead of 1.
- **Typing a commodity in full and pressing Enter picks it** — no need to click
  it in the list.
- **Dropdowns are no longer cut off.** With five of them the last one read
  "All gra…"; now it moves to a second row. Applies everywhere there are
  filter dropdowns.

### Improved

- The label on the amount field names the commodity: "How many SCU of Gold do
  you have?"

## v3.15.0-rc11 - 2026-09-05

> **"My stock" is now "Material storage"** — that is what is in it, and it
> matches the cargo hold next to it. Plus: in Selling you can enter the amount
> directly, without storing anything first.

### New

- **Enter the amount right in Selling.** An SCU field next to the search box:
  whatever is in it applies to the commodity you pick next. If you have 120 SCU
  of gold in your hold, you no longer have to record it first. Leaving it empty
  still works — then the cargo hold counts as before.

### Improved

- **"My stock" is now called "Material storage".**
- **Open picker lists close again** when you click elsewhere or press Escape.

## v3.15.0-rc10 - 2026-09-05

> **Reset buttons for Shops and Routes — and the shop catalogue loads at
> startup, not when you look.** Open the tab and the data is already there.

### New

- **"Reset" in Shops and Routes.** One click and every dropdown, search field
  and input is back to its starting state. What has already been fetched (the
  catalogue, collected trade posts) stays — throwing that away would mean
  waiting for nothing.

### Improved

- **The shop catalogue is fetched in the background at startup.** It used to
  run only when you opened the tab, leaving you a minute in front of an empty
  list. Thanks to the patch binding this happens at most once per game version.

## v3.15.0-rc9 - 2026-09-05

> **Chains now say what the number means.** Profit, what you have to put up
> front, and the outlay for each step.

### Improved

- **Chains show profit and outlay.** A tour used to be headed by a bare number.
  Now: "Profit 544,620 aUEC" and below it "You need 495,900 aUEC up front" —
  only the first run comes out of your own pocket, after that you buy from the
  previous run's proceeds.
- **Every step states its own outlay** — so you can see which leg ties up the
  money.

## v3.15.0-rc8 - 2026-09-05

> **Names with apostrophes read properly again.** "Grey&apos;s Market" is back
> to "Grey's Market" — everywhere names come from the price source.

### Fixed

- **HTML entities in names.** Apostrophes, quotation marks and ampersands
  arrived as `&apos;`, `&quot;` and `&amp;`. This affected manufacturers,
  items, terminals and locations.

## v3.15.0-rc7 - 2026-09-05

> **The switches now apply to "find best routes anywhere" too.** Round trip
> across three stops, short hops — it works that out across every trade post
> instead of still showing the single runs from before.

### New

- **Best chains anywhere in the verse.** Stop count, round trip and "short
  distance" apply after the full sweep as well. Calculated from what has
  already been collected — in under a second.

### Fixed

- **The location list appeared at the bottom instead of under the search
  field.** Typing "sera" put the suggestion far away from the input.
- **The location field opens the trade post list when you click into it** — no
  need to pick a system on the right first.

## v3.15.0-rc6 - 2026-09-05

> **Click the field and the list opens.** Until now you had to find the small
> arrow on the right — nobody looks there.

### Improved

- **Picker fields open when you click into them.** Cargo hold (commodity,
  location) and Selling: the full list first, narrowed down as you type, and
  back in full when you clear the field.

## v3.15.0-rc5 - 2026-09-05

> **Round trips work.** Every stop count used to return "no route" — now you
> get the run back to your start, with the cargo for it. And the lists only
> reload when a patch has actually landed, instead of every week.

### Fixed

- **Round trips never found a route.** Whether 2, 3 or 4 stops, it always said
  "no route found for that". Now it tells you what to buy for the way back.
- **Routes: the search text stayed put when switching manufacturer** and
  blocked the new selection.
- **Shops showed the wrong list during the first fetch** — the old blueprint
  types instead of item groups, with no ships. Now only the notice is shown
  until the data has arrived.

### Improved

- **Shops and ships only reload after a patch.** Shop prices, ship prices and
  the item-group catalogue change with a new game version, not with the
  calendar — a still-valid copy used to be thrown away every week, costing that
  minute of waiting for nothing.
- The ship dropdown is now called "manufacturer", as everywhere else.

## v3.15.0-rc4 - 2026-09-05

> **Class and grade have arrived — now you can find the part that fits.** Every
> row shows class, size, grade and manufacturer, and the first three have their
> own dropdowns. Plus a manufacturer picker for ships under Routes.

### New

- **Class and grade per item.** Military, civilian, industrial, stealth,
  competition, medical, mining, salvage — and grades A to D. Both as dropdowns
  and on every row, alongside size and manufacturer.
- **Manufacturer picker for ships (Routes).** 134 ships with cargo space across
  15 manufacturers. If you do not know the name, click your way there; the cargo
  capacity is on every row and fills itself in when you pick one.

### Fixed

- **Routes: large empty area above the inputs.** The suggestion lists did not
  release their space when empty.
- **Routes: the hint now names both ways** — type a starting point *or* press
  "Find best routes anywhere".

## v3.15.0-rc3 - 2026-09-05

> **Now you can find things you do not know by name.** Every row shows size and
> manufacturer, there is a size filter, and a chosen item group is listed in
> full instead of stopping at 40 rows. Plus two spots in the Controls tab where
> buttons were being cut off.

### New

- **Size and manufacturer on every row.** A list of 44 invented names tells
  nobody anything — "Size 1 · Wen-Cassel" does. That is how you find the quantum
  drive that fits your ship.
- **Filter by size.** Size 3 guns, size 1 coolers — what does not fit is not
  listed in the first place.

### Improved

- **A chosen item group is shown in full.** All 87 guns, all 201 helmets — no
  more cut-off at 40 rows.
- **"… 38 more in this group" is clickable** and opens the group.
- **Twelve rows per group** in the overview instead of six.
- No manufacturer dropdown any more — it sits on the row, and the search finds
  it.

### Fixed

- **Controls: "Reset to default" was cut off.** The button now sits alone on its
  own line — visible, and no longer right next to four harmless ones.
- **Controls: mouse, keyboard and gamepad disappeared when the window was made
  smaller.** The button rows now wrap instead of being cut off on the right.

## v3.15.0-rc2 - 2026-09-05

> **Shops is actually usable now.** The list is grouped by item group, and the
> search finds group names too — type "radar" and you get the radars, without
> knowing where they are filed. Search field and dropdowns stay put while you
> scroll. And **ships** have arrived: purchase price, daily rental and cargo
> capacity, sorted by manufacturer.

### New

- **Ships to buy and rent.** 174 ships with purchase price, daily rental rate
  and cargo capacity — grouped by manufacturer, cheapest seller first.
- **The search finds item groups too.** "Radar", "missiles", "coolers" — you no
  longer need to know whether something sits under Systems or Ship weapons.
  German and English names both work.

### Improved

- **The list is grouped by item group.** Instead of 176 names in a row, coolers,
  quantum drives, power plants and shield generators each get a heading with a
  count — a few rows from each, and how many more follow.
- **Search field and dropdowns stay put while you scroll.**
- **The selection stays coherent.** Item groups that do not exist in the chosen
  section are no longer offered.
- **Clearer section names** throughout.

### Fixed

- **Typing clears the previous answer.** It used to stay on screen, making the
  search field look unresponsive.
- **A truncated list says so.** It used to stop silently at 40 rows, looking
  like there was nothing more.

## v3.15.0-rc1 - 2026-09-04

> The **Shops** tab used to list only parts that have a blueprint. Anyone
> looking for missiles, bombs or railgun ammo faced an empty list — even though
> the shops were known all along. Now it lists what is actually sold: **1,528
> parts instead of 893**, sorted by section and item group.

### New

- **Shops lists everything you can buy, not just what you can craft.** Missiles,
  torpedo tubes, bombs, weapon attachments, ammunition — 1,528 parts across 38
  item groups. The Boomtube Rocket now shows up with its 19 shops in Pyro, right
  where you look for it.
- **Two dropdowns instead of one**: first the section (Armor, Ship weapons,
  Systems …), then the item group within it. Largest group first.
- Below the filter it now says **how many parts are available** — instead of an
  empty area that looks like something went wrong.

### Fixed

- **Shops: clicking a part left the screen blank.** The suggestion list did not
  release its space, so the shops were drawn below it — outside the window. The
  view now jumps back to the top after you pick a part.
- **Parts without an entity ID are reachable.** About a third of the catalogue
  has none; for those there were never any shop prices at all.

## v3.14.0 - 2026-09-04

> The biggest release so far. Your **controls** now belong in the tool: view
> your bindings, change them, save them as a profile — and the backup finally
> takes them along. Plus four new answers about money: what a part costs in a
> shop, whether building it yourself pays off, which trade route earns most,
> and where your next ship is parked.
>
> And above all a rule that was missing before: the tool now says so when it is
> not sure — after a patch, with ageing prices, where the data has gaps.

### Added

- **Controls in the tool.** Which stick has which number, what is bound to it,
  what is still free — with readable names instead of `v_eject`. Bind by
  pressing the button, conflict warnings, reset to defaults.
- **Save bindings as a profile.** Under a name you choose, right where Star
  Citizen looks for it — loadable in game with `pp_rebindkeys load <name>`.
  Importing works from the same list, no file hunting.
- **The backup takes your controls along.** Active bindings and every profile.
  They are only restored when you ask for it.
- **"Shops" tab.** Where a finished part sits on the shelf and what it costs,
  listing only what is sold somewhere. In crafting the shop price stands next
  to the ingredient costs — so "is building it worth it?" answers itself.
- **"Routes" tab.** Enter your location, cargo hold and money and get the runs
  that pay off — single, chained across up to four stations, or as a round
  trip. Sorted by profit or by short distance. Suggested by **YoshimitsuDE**.
- **A ship instead of a number.** Pick your ship and the cargo hold fills
  itself in; you also see where to buy and rent one.
- **Reputation points, cooldown, shareability and blueprint chance in the
  mission text.** The figures were in the data but appeared nowhere in game.
  Suggested by **Bushwick4712**.
- **Warning after a patch.** If the prices still come from the version before,
  it says so — with both version numbers.
- **Full stock is shown.** A terminal with no demand will not take your cargo,
  even though the price is still listed.

### Improved

- **Every figure says what it is.** Profit, outlay, available amount — and what
  caps the amount: more money, a bigger ship, or simply the stock on site.
- **The pickers work the same everywhere.** Search field with suggestions from
  two letters, dropdowns sorted by size.

### Fixed

- **Text next to an icon was black on a dark background.**
- **Exported bindings could not be loaded in game** — they did not have the
  format Star Citizen expects for profiles.
- **Shop prices were missing for many parts** although the game sells them.
- **The error log reported two problems that did not exist.**

## v3.14.0-rc20 - 2026-09-04

> "Only lists what is for sale" — and then every item was there anyway. The
> filter worked correctly but needed a minute, and meanwhile nothing said it
> was still running.

### Fixed

- **"Shops" still listed items that are sold nowhere.** The watcher checks
  this once on first opening and that takes about a minute — until then the
  full list stayed, with no visible sign why. The notice now sits above the
  list instead of below it, and the counts in the dropdowns are corrected
  afterwards.

## v3.14.0-rc19 - 2026-09-04

> Two errors that were not errors: the error log reported two made-up problems
> on every price fetch. A log full of false alarms soon goes unread — and the
> real error disappears in it.

### Fixed

- **The error log reported two problems that did not exist.** Every fetch of
  the sell data added two entries about supposedly truncated responses — they
  were complete all along.

## v3.14.0-rc18 - 2026-09-04

> The mission text in game now tells you what a mission pays and when it is
> available again. And the "Shops" tab only lists what is genuinely for sale —
> with ship weapons and FPS weapons as separate groups.

### Added

- **Reputation points, cooldown, shareability and blueprint chance now appear
  in the mission text.** The figures were in the data all along but showed up
  nowhere in game — before accepting you now see what the mission pays, when it
  is available again, whether it can be shared and how likely a blueprint
  drops. Suggested by **Bushwick4712**.
- **Ship weapons and FPS weapons are separate groups.** Before, 270 items sat
  in one bucket called "Weapons" — someone looking for a ship gun is not
  browsing the same list as someone after a rifle.

### Improved

- **"Shops" only lists what is sold somewhere.** Of 1,597 items, 893 remain —
  the rest is not traded anywhere and would only have sent you clicking into
  nothing. On first opening, the watcher checks once; that takes about a minute
  and shows its progress.
- **The dropdowns are sorted by size.** The largest groups were last
  alphabetically and only reachable by scrolling — so they looked missing.

## v3.14.0-rc17 - 2026-09-04

> A route now tells you not only what you earn but what you have to put down —
> and what caps the amount. At 69 of 120 SCU that is the difference between
> "buy a bigger ship" and "bring more money".

### Added

- **The outlay is shown for every run.** What you have to pay up front, and how
  much is actually available at that place.
- **What caps the amount.** Instead of just "69 SCU" it now says whether more
  money, a bigger ship or simply the stock on site is the limit.

### Improved

- **The columns are labelled.** The big number is the profit — that was written
  nowhere and was easy to mistake for the purchase price.
- **"Buy at …" instead of just "from …"**, so it is clear which of the two
  places is where you buy.

### Fixed

- **It said "187 of 184 trade posts"** — more than there are. Places left in
  the cache from an earlier version, which are not trade posts at all, were
  counted too.

## v3.14.0-rc16 - 2026-09-04

> The search for the best route now actually shows its result — until now it
> ran through and left the page unchanged. Plus a system picker for routes, the
> ship as a search field instead of a separate window, and a top list under
> Sell that no longer stays empty.

### Added

- **System picker for "Where are you right now?".** Open Stanton, Pyro or Nyx
  and you see the trade posts inside, without typing anything.

### Improved

- **You now pick your ship in a search field**, no longer in a separate window
  — with suggestions from two letters, like everywhere else in the tool. The
  cargo hold is shown on every suggestion.
- **The switches for profit, stops and round trip are visible from the
  start.** They used to appear only once a location was picked, so anyone
  opening the page for the first time never saw they existed.

### Fixed

- **The search for the best route showed nothing.** It collected every trade
  post and afterwards still said "Type where you are above".
- **Under Sell, the "what pays best" list stayed empty.** The heading was
  there, the rows were not.
- **The ship window only showed seven of 134 ships** and silently hid the rest.

## v3.14.0-rc15 - 2026-09-04

> A route now tells you where to buy what — before it only named the
> destination and you had to work out the rest. Plus a search for the best
> route anywhere, and two pages that no longer start out empty.

### Added

- **The best route anywhere, no matter where from or to.** One button collects
  the runs from every trade post and shows the most rewarding ones. It takes
  about a minute and a half and only runs when you start it — with progress.
- **The "Shops" tab now has dropdowns** for type and manufacturer, the same
  ones you know from the blueprint list. Without a search term they fill the
  list.
- **"Sell" now shows what pays best when nothing is picked** — the twelve
  best-paying goods, click to select.

### Improved

- **Every step of a route names both places.** "At Seraphim: buy 120 SCU
  Copper → sell at Rat's Nest" instead of just "Copper → Rat's Nest". The whole
  path is shown above the route as well.

### Fixed

- **A gap appeared at the top after picking a location.** The suggestion list
  vanished but the view stayed where it was.

## v3.14.0-rc14 - 2026-09-04

> The location picker for routes now only lists places that actually trade in
> goods. Seraphim Station used to fill sixteen rows — fifteen of them were
> clothing shops, food stands and fuel points.

### Fixed

- **The location picker listed shops, food stands and fuel points.** Picking
  one gave you no route — there is nothing to trade there. Only places that
  really buy and sell goods are offered now: 184 instead of 826.

## v3.14.0-rc13 - 2026-09-04

> Just pick your ship — the cargo hold fills itself in. And if you do not own
> it yet, you see right away where to buy or rent one.

### Added

- **Pick a ship instead of typing the cargo hold.** 134 ships with a hold, the
  SCU figure right there in the list. Once chosen, you also see where that ship
  is cheapest to buy and to rent.

## v3.14.0-rc12 - 2026-09-04

> Routes can now run across three or four stations — and, if you like, lead
> back to where you started. Plus four fixes to places that gave away too
> little on the first attempt.

### Added

- **Routes across several stations, round trips included.** Pick two, three or
  four stations — and whether the route should end where it began. A round
  trip can be repeated instead of leaving you somewhere with an empty hold.

### Improved

- **Amounts now come with their unit.** Before it was a bare number between
  SCU amounts and distances — you could only guess what was meant.
- **Buyers can be told apart.** A station has many terminals, and they trade in
  different things. Before, the same station name appeared eight times in a
  row; now the terminal comes first. Both are searched.
- **The chosen location stays put.** It used to vanish from the field the
  moment you clicked it.

### Fixed

- **Shop prices were missing for many parts although the game sells them.** Our
  price source lists some items under a different identifier than the game —
  for those we now also search by the full name. For the CF repeaters, six of
  nine now have a price instead of two.

## v3.14.0-rc11 - 2026-09-04

> Tell the watcher where you are and what fits in your hold — and it tells you
> what the next run is worth. Over two stations if you like, sorted either by
> best profit or by short distance.

### Added

- **New "Routes" tab.** Enter your location, your cargo hold and your money,
  and you get the runs that pay off — single, or chained across two stations.
  Switch between best profit and short distance. Suggested by **YoshimitsuDE**.
- **The maths uses what is actually possible.** Not only your hold limits the
  amount, but also the stock at the buying end and your money — otherwise you
  would see a profit for a load that cannot be bought at all.

## v3.14.0-rc10 - 2026-09-04

> Build it or buy it? The watcher now answers that itself. Open a blueprint and
> you see what the same part costs finished in a shop — and the new **Shops**
> tab tells you where it sits on the shelf.

### Added

- **"Buy it finished" in crafting.** Above the ingredients you now see what the
  part costs in a shop and where it is cheapest. Together with the ingredient
  costs below, that answers by itself whether the effort is worth it.
- **New "Shops" tab.** Type a name, click the part — and you see every outlet
  with price, location and the condition of the goods. The cheapest is on top.

### Improved

- **Matching goes by the item's identifier, not by its name.** No similarly
  named part can slip in that way.

## v3.14.0-rc9 - 2026-09-04

> The sell tab now tells you what it does not know. After a patch you can see
> at a glance that the prices still come from the version before — and a
> terminal whose stock is filling up says so before you fly there.

### Added

- **Warning after a game patch.** Star Citizen shuffles prices with every
  patch. If the numbers still come from the version before, it now says so —
  with both version numbers, instead of just "outdated".
- **Full stock is shown.** A terminal whose stock is filling up, or already
  full, takes your cargo badly or not at all — even though the price is still
  listed. That now appears next to the affected commodity.

### Improved

- **The display stays quiet when there is nothing to say.** More than nine out
  of ten buyers have room — no marker appears there on purpose. A hint that is
  always present does not get read.

## v3.14.0-rc8 - 2026-09-04

> Getting to your profiles is short now: when saving you see what is already
> there, and one click reuses the name. When importing you pick your profile
> from a list instead of hunting for it in the file system.

### Added

- **Import a profile without hunting for it.** When importing you can pick from
  your saved profiles — one click is enough. For bindings someone sent you, the
  file picker is still right there.

### Improved

- **The name prompt now matches the program.** It used to appear as a grey
  system dialog with English labels. Now it has the same colours as everything
  else — and existing profiles are listed one per line instead of a single row
  that ran off the edge of the window. Clicking a name reuses it.

## v3.14.0-rc7 - 2026-09-04

> Your bindings stay yours now. Save them as a profile under a name you pick —
> right where Star Citizen looks for it, and loadable in game with a single
> line. And the big backup finally takes them along: the active bindings and
> every saved profile.

### Added

- **Save your bindings as a named profile.** The profile lands where Star
  Citizen looks for it — load it in game with `pp_rebindkeys load <name>`.
  Previously you only got a copy you had to move back by hand.

### Improved

- **The backup now includes your controls** — the active bindings and every
  saved profile. They are only restored when you ask for it, and the active
  bindings only on a separate confirmation, with the previous state set aside
  first.

### Fixed

- **An exported binding could not be loaded in game.** The file did not have
  the format Star Citizen expects for profiles. Importing a binding is
  converted correctly now as well.
- **Binding profiles were missed when the folder existed in two spellings.**
  Some installations have both `controls` and `Controls`; profiles from both
  are now merged.

- **Text next to an icon was black on a dark background and barely readable.**
  Visible in a blueprint's source block on the line "n more ways to this
  blueprint". Every row showing an icon with a word beside it was affected.

## v3.14.0-rc6 - 2026-09-04

> A bug that swallowed half the defaults: binding an action to your stick made
> its key disappear from the list. Headlights, respawn, crouch and left mouse
> button ended up under "not bound yet" although they have been bound all
> along.

### Fixed

- **Your own binding pushed the default off every device instead of just its
  own.** The game does it differently: put "respawn" on a stick button and the
  `F` key still works. Now it does here too. The combined view therefore shows
  **572 instead of 326** bindings, and the "not bound yet" list shrank from 444
  to 310 — the rest was never free.

## v3.14.0-rc5 - 2026-09-04

> Export, import, reset: your bindings can now be written to a file and read
> back — no detour through the game console needed.

### New

- **Export and import bindings.** As `actionmaps.xml` to keep or pass on, or
  as a **CSV list** to look up and print. Until now that only worked via
  `pp_rebindkeys export` in the game console.
- **Reset to defaults.** One button, red and with an explicit confirmation
  that also says how many of your own bindings are affected. Deadzones, curves
  and sensitivity stay untouched — those are device settings, not bindings. A
  backup is written first.

### Improved

- Axis wording now follows each language's own habit.

## v3.14.0-rc4 - 2026-09-04

> The list now reads like a sentence instead of a data dump: instead of
> `js2 · x · v_boost` you get your stick's name, "Axis X" and "Boost". And the
> 444 actions that have no key at all are finally reachable.

### New

- **Actions with no binding at all** got their own view — *Not bound yet*.
  Without it you could not get at them: what is bound nowhere appears in no
  list, and what appears in no list cannot be clicked to bind it. That covers
  **444 actions** — emotes, mining details, emergency commands.

### Improved

- **The device name is in the list, not `js1`.** The number only means
  something to the game; whoever sits in front of the list wants to know
  whether that is the left or the right stick.
- **Inputs in plain language.** `x` becomes "Axis X", `button23` "Button 23",
  `hat1_up` "Hat 1 ↑", `lshift` "Left Shift". This matters most for axes: `x`
  on its own read like the X key.
- **More actions with names.** Where the German wording is missing, the
  English one is used instead of none. For the 382 actions the game itself
  gives no name to, a tidied-up name is shown (`v_boost` → "Boost") — in grey,
  so the difference from a real name stays visible.
- The same binding no longer appears twice when the action sits in several of
  the game's groups.

## v3.14.0-rc3 - 2026-09-04

> Now you can rebind as well: click a row, press the button or key, apply.
> Stick, keyboard and mouse alike — and if the input is already taken, you see
> that beforehand instead of mid-fight.

### New

- **Rebinding by pressing.** Click a row in the list, then press the key or
  button you want — no need to know its number. Joystick buttons and axes,
  keyboard, mouse and mouse wheel are all recognised.
- **Warning on double bindings.** If something else already sits on that
  input, the window says so **before** you apply. You may still double-bind —
  sometimes that is what you want.
- **Remove a binding.** The game treats this as its own state: a removed
  binding stays removed and is not replaced by the default.

### Improved

- A backup is written next to the binding file before every change. The way
  back is a rename, not rebuilding your whole control setup.

## v3.14.0-rc2 - 2026-09-04

> The joystick page now speaks plain language: instead of `v_eject` it says
> "Eject", in whichever language you run the tool in. Keyboard, mouse and
> gamepad are included, and you can switch between your own changes, the
> defaults, and both together.

### New

- **Actions in plain language, German and English.** The binding list no
  longer shows `v_eject` but "Eject" or "Schleudersitz" — depending on the
  language set in the tool (not in the game). The wording comes from the game
  itself; nothing is translated and nothing is guessed: where the game gives
  no name, the technical one stays. Search covers both.
- **Keyboard, mouse and gamepad in the same list.** Look up what a key does
  without switching to the game. *Requested by Morkhan.*
- **Three views to switch between** — *Changed by me* · *Everything* ·
  *Default*. That answers two different questions: "what did I change" and
  "what does this key actually do". Your own bindings are marked as such in
  the combined view.

### Fixed

- **The search field lost the cursor after every character** — you had to
  click back in for each further letter. The page rebuilt itself completely on
  every keystroke, including the field being typed into.

## v3.14.0-rc1 - 2026-09-04

> New in this one: a page for your joysticks. It shows which stick has which
> number, whether your bindings still point at a device that is actually
> there — and what is bound to which button. All straight from the game's own
> files, for any stick, with no device profile to install first.

### New

- **Joysticks** — a new tab under "Settings". Three things on one page:
  - **Which stick is which number.** Star Citizen ties bindings to a number
    (`js1`, `js2`), not to a device. The page puts both side by side: what the
    game last connected, and what your `actionmaps.xml` says.
  - **Is everything still there?** A bound device that is missing shows up in
    red. If one reports under a new identifier — different port, new firmware,
    replacement unit — its old bindings can be carried over with one click. A
    backup is always written next to the original file first.
  - **What is bound to which button.** Your complete binding list, searchable
    and filterable by device. This works for **any** stick, pedal or gamepad —
    no device needs to be known in advance.

### Improved

- The device list comes from the game's own startup log instead of a system
  device query. That makes it identical on Windows and Linux, and it needs no
  extra packages at all.

## v3.13.3 - 2026-09-04

> Two things that get in the way day to day: missions that stayed listed as
> running long after they were gone, and an overlay that got smaller with every
> start.

### Fixed

- **Missions stayed listed as running when they were already gone.** If another
  player takes a mission you just accepted, the game reports no completion — it
  only writes the ending into a technical line. The watcher did not count that
  as an ending, so the mission stayed in the overlay for the rest of the
  session. Such silent endings are now recognised, via the mission's id.
- **The mission log now tells completed and abandoned apart.** Because the
  silent endings carry the reason as well, an abandoned mission no longer shows
  as "in progress" or "no longer open" but as **abandoned**. In a real log with
  400 runs this corrected 60 entries.
- **The overlay got smaller with every start.** With a fixed screen corner set,
  it was squeezed to the minimum size on startup — 620×316 became 564×150. Your
  remembered size applies again.

## v3.13.2 - 2026-09-04

> Two places where the tool quietly stopped being up to date: the check marks
> in the mission texts now follow your inventory, and the mission log grows
> along instead of only growing at startup.

### Fixed

- **The check marks in mission texts stayed put when your inventory grew.**
  They were only rewritten for a new translation, new contract data, or when a
  game patch replaced the file — your own inventory was not on that list. From
  the first blueprint you unlocked afterwards, the game showed too few check
  marks with nothing pointing at it. The tool now remembers the state of your
  inventory and rewrites as soon as it changes.
  ⚠ For the new check marks to show up in game you have to log in again — Star
  Citizen only reads the texts when you sign in.
- **The mission log only grew at startup.** Anyone starting the watcher in the
  morning and finishing a mission at noon did not find it there. The page now
  re-reads every time you open it.

## v3.13.1 - 2026-09-04

> The tool starts noticeably faster — the more blueprints you have, the more
> so. It also finds blueprints again whose names were rewritten by MrKraken's
> StarStrings.

### Improved

- **Startup no longer takes seconds.** On start, your inventory is checked
  against the catalogue once — and the catalogue file was re-read from disk for
  **every single blueprint**. With 406 blueprints that meant 3.6 seconds on
  every start, without anything changing. It is 11 milliseconds now. With few
  blueprints you hardly notice; with many, clearly.

### Fixed

- **Blueprints counted as "not in the catalogue" when StarStrings is in use.**
  MrKraken's translation puts class, size and grade in front of the name
  (`Ind/2/B Citadel`), while the catalogue knows `Citadel` — so the blueprint
  was not found. Affects 465 items: coolers, shields and power plants.
  Reported by Haldjas

### Thanks

- **Haldjas** — for the report both points came out of. Without his note that
  he uses StarStrings, the second one would have been given the wrong cause.

## v3.13.0 - 2026-09-04

> The most requested button is here: **Backup**. Everything only you have, in a
> single file — and back again with the same button. Meant for moving to
> another PC: file onto a stick, read it in on the new machine, keep playing.

### New

- **Backup** (new button at the top, next to "Run setup"). Everything only you
  have, in **one file**: blueprint inventory, workshop stock, trade hold,
  mission log, watchlist and settings. The same button restores such a file —
  meant for moving to another PC: file onto a stick, read it in on the new
  machine, keep playing.
  The downloaded reference data stays out, the program fetches that on its own;
  this keeps the backup small.
  When restoring, your current data is put aside first, and paths from the old
  machine are cleared so the program searches on the new one instead of
  pointing nowhere.

## v3.12.0 - 2026-09-04

> New is the **mission log**: it shows which missions you played when, how often
> — and which blueprint came out of it. That answers the question everyone ends
> up asking: which mission was it again that dropped the helmet? It is already
> filled on first start, because the game's kept logs reach back weeks.
>
> On top of that, the blueprint list opens noticeably faster now.

### New

- **Mission log** (new tab under "Blueprints"). The most recent mission sits on
  top, a search field finds them by name. If a blueprint came out of a mission,
  it is listed underneath. At the end you see how often you ran the same
  mission.
- **Already filled on first start.** The game's kept logs are read once, so you
  see the past weeks right away. From then on the log grows with you and stays,
  long after the game has dropped its own.
- **The log goes into the export folder** — next to your inventory and the other
  lists. Whoever backs up their data has it along.

### Improved

- **The blueprint list opens faster** — noticeable with large inventories.
  Reported by Haldjas

### Fixed

- **Missions stayed on "in progress" forever.** They are now marked **no longer
  open** as soon as a later play session no longer knows them.
- **Blueprints hung on the wrong mission.** A mission yields at most one
  blueprint; seemingly running old ones pulled in every new find anyway. A
  blueprint now only goes to a mission that actually ran in the same session —
  and rather to none at all than to the wrong one.
- **Foreign markers appeared inside mission names.** They come from other
  translation tools and are now stripped.
- **Long mission names were cut off on the right** — they now wrap, as does the
  blueprint line below them.
- **A self-chosen data folder was lost on restart.** The change was saved, but
  to a place that is not read at startup.

### Thanks

- **Haldjas** — for pointing out the stuttering blueprint list, which is where
  this whole section ended up coming from.

## v3.12.0-rc4 - 2026-09-04

> **Test build.** The mission log listed missions as in progress that were long
> over — and because they looked active, they collected every blueprint found
> later. Both are fixed, and the log is rebuilt once on first start.

### Fixed

- **Missions stayed on "in progress" forever.** A mission with no recorded
  ending stayed listed as running, in some cases for months. It is now marked
  **no longer open** as soon as a later play session no longer knows it — the
  game re-reports every running mission when you log in.
- **Blueprints hung on the wrong mission.** A mission yields at most one
  blueprint; the seemingly running old ones pulled in every new find anyway. A
  blueprint now only goes to a mission that actually ran in the same session
  and has none yet — and rather to none at all than to the wrong one.
- **The log is rebuilt once** so the old mis-assignments disappear. This makes
  the first start take a few seconds longer.

## v3.12.0-rc3 - 2026-09-04

> **Test build.** The mission log reads cleanly now: foreign markers are gone
> from the names, and long mission names are no longer cut off at the right
> edge.

### Fixed

- **The mission log showed markers inside mission names** — such as
  `Blackbox Retrieval <EM4>[BP]?</EM4>`. They come from other translation tools
  that flag the same missions. They are now stripped, including retroactively in
  a log that already exists.
- **Long mission names were cut off on the right.** Names like "Verified Bounty:
  … | HRT (Large multi-crew ship, medium support)" now wrap, as does the
  blueprint line below when a mission dropped several. Both follow the window
  width.

## v3.12.0-rc2 - 2026-09-04

> **Test build.** A fix for rc1: the mission log stayed empty when you opened
> it right after startup.

### Fixed

- **The mission log stayed empty.** On startup the game's kept logs are read
  first — anyone opening the page during that moment saw "no missions recorded"
  and never anything else, because the page stayed as it was built. It now
  refreshes every time you open it.
  Affects everyone who tried rc1.

## v3.12.0-rc1 - 2026-09-04

> **Test build.** New is the mission log: it shows which missions you played
> when, how often — and which blueprint came out of it. Feedback is welcome
> through the error report inside the program.

### New

- **Mission log** (new tab under "Blueprints"). The most recent mission sits on
  top, a search field finds them by name. Missions in progress show how far they
  are ("3 of 5 objectives"), finished ones take a single line. If a blueprint
  came out of a mission, it is listed underneath — the answer to "which mission
  was it again that dropped the helmet?".
- **It is already filled on first start.** The game's kept logs are read once,
  so you see the past weeks right away. From then on the log grows with you and
  stays, long after the game has dropped its own.
- **The log goes into the export folder** — next to your inventory and the other
  lists. Whoever backs up their data has it along.

### Fixed

- **The blueprint list opens faster.** Affects everyone for whom opening it felt
  sluggish.
  Reported by Haldjas

## v3.11.0 - 2026-09-03

> **Renaming your LIVE folder to HOTFIX no longer leaves you stranded.** When a
> patched build appears alongside LIVE, hardly anyone downloads the game again —
> you rename the folder you already have so the RSI Launcher only fetches the
> differences. That made the game folder you had set disappear, and the watcher
> reported "Star Citizen not found" even though a path was sitting right there
> in the settings. Now it notices and asks you briefly.

### New

- **The watcher notices when your game folder has moved.** If the folder you set
  is gone and another game channel sits next to it, a short question appears
  soon after startup: switch over, or leave things as they are. With several
  channels you see them all, each with the time it was last played — the most
  recent one on top. You are asked **once per program start**; choosing "Not
  now" keeps it quiet.
  Reported by Haldjas

### Fixed

- **A HOTFIX game folder was not found.** If you had renamed your folder to
  download only the differences, the watcher no longer found the game on its own
  — no blueprints, no logs. Picking the folder by hand always worked.
  Affects everyone playing a patched build.
  Reported by Haldjas
- **A game folder sitting right next to the one you set was overlooked.**
  Affects everyone who did not install Star Citizen at the default location.
- **The setup wizard showed unreadable button labels.** In step 4 of 5, and in
  the settings under "Notes in game", the three text-source buttons were not
  labelled but showed internal names instead.
  Affects everyone since 26 August.
  Reported by Haldjas

### Thanks

- **Haldjas** — for spotting the wrong button labels in the setup wizard, and
  for describing the renamed game folder precisely enough that two bugs and one
  new feature came out of it.

## v3.10.0 - 2026-09-03

> **The refinery now tells you up front which method pays off.** Nine refining
> methods sit in the terminal, and the game shows a single thin line for each —
> the only way to compare them is to click through all nine. The mining section
> asks what matters to you instead, and names the method. Two of the nine are
> never worth taking.

### New

- **Which refining method?** In the mining section: pick what matters most —
  yield, cost or speed — and what comes second. You get one of the nine
  methods, plus all nine side by side.
- **Two methods now come with a warning.** `Dinyx Solventation` and
  `XCR Reaction` are beaten by another method on every count. The tool works
  that out on its own.
- The recommendation needs **no network** and no downloaded mining data.

### Improved

- The per-ore refinery comparison is described correctly now: it compares
  **stations**, not methods.

## v3.9.8 - 2026-09-03

> **My Stock shows everything again.** If you had expanded the „Enter refinery
> yield" section, the page only came up half-built the next time you opened it —
> the list of entered items was missing. The data was never affected, only the
> display.

> [!important]
> Affects every release since v3.4.1. If your stock list looked empty although
> you had items entered: they were always there. After updating they are
> visible again, with nothing for you to do.

### Fixed

- **The stock page broke off while building when the refinery section was
  expanded.** A yes/no setting was read as a file path; that threw an error and
  took the rest of the page with it. Collapsing the section did not help,
  because a page is only built once — only a restart brought it back.

## v3.9.7 - 2026-09-03

> **Contracts give up their blueprints more reliably.** Multi-step contract
> chains only showed the blueprint note on the first step — open a later one in
> game and you found nothing, even though there was something to be had. Every
> step now carries its list. The green strip also stays where the overlay
> actually sits after a restart, and crafting finally explains why its headline
> number is sometimes smaller than your own collection.

### Fixed

- **The green strip stayed behind in the old corner after a restart.** The
  overlay moved to its place, the strip did not — it sat where nothing was any
  more and opened the window somewhere else. Only happened on the first start
  after changing corners. Reported by Haldjas (pr0)
- **In multi-step contract chains, the blueprint note only appeared on the
  first step.** Opening a later step in game showed nothing about it, even
  though the overlay reported the blueprint. Affects the Battaglia chains; the
  note now appears on every step.

### Improved

- **Crafting now says when blueprints are unclear.** A blueprint whose name is
  shared by several items deliberately does not count as craftable — which made
  the headline number smaller than your own collection, with nothing to explain
  the gap. It now names the unclear ones alongside.

## v3.9.6 - 2026-09-03

> **The window listens again.** Once you had pulled it wider, you could not
> make it shorter afterwards — whatever height it happened to have became its
> floor. Width and height can now be adjusted independently again.

### Fixed

- **The window could no longer be made shorter once it had grown wider.**
  Opening a page whose button row needed more room turned the window's current
  height into its minimum height from then on.

## v3.9.5 - 2026-09-02

> **Less waiting, and the dropdowns are back where they belong.** The window
> opens noticeably faster — it only builds the page you asked for, and shows
> itself once that page is ready. Plus three fewer bugs: white title bars,
> dropdowns at the screen edge, and a blueprint list that took its time on
> first open.

### Improved

- **Settings open noticeably faster.** The window always built the blueprint
  list first and hid it again right away — even when a different page was
  wanted. Now only the requested page is built. Reported by Haldjas (pr0)
- **The window appears finished** instead of assembling itself in front of you.
  Reported by Haldjas (pr0)

### Fixed

- **Windows: the watcher wrote the game's text file back with different line endings.** Every line of the file changed even though nothing differed in content — other tools' markers were affected too. The content itself was never altered.
- **Dropdowns opened at the left screen edge** instead of below their field.
- **The blueprint list was slow to open the first time.** It asked the file
  system about every single blueprint instead of looking once.
  Reported by Haldjas (pr0)
- **The main window kept a white title bar** while other windows got a dark
  one. Which window it hit depended on timing, and once light it stayed light
  until the program restarted.

## v3.9.4 - 2026-09-02

> **Two follow-ups on the corners.** The chosen corner now takes effect at
> startup too, and the overlay no longer hides behind the taskbar.

### Fixed

- **The chosen corner was ignored at startup.** The overlay came back where it
  last was after every start; the setting only applied once you collapsed and
  expanded it. Reported by Haldjas (pr0)
- **In a bottom corner the overlay slipped behind the taskbar.** The narrow
  green strip was then hard to hit and hovering did nothing. The usable screen
  area is now used instead of the full one. Reported by Haldjas (pr0)

### Improved

- **The error report shows how long each page takes to build** — and names the
  exact Tk release instead of just the major version. Anyone reporting a sluggish
  window now supplies the numbers the cause can be pinned down with.

## v3.9.2 - 2026-09-02

> **The overlay stays where you put it.** Put it in a corner and collapse it and
> depending on the corner you got nothing out of it — it sat off-screen and
> reported nothing. On top of that, the blueprint block now survives runs of
> Smart Citizen.

> [!important]
> **Can't reach your overlay in an older release?** With "pass mouse clicks
> through" and one of the top right, bottom left or bottom right corners active
> together, the collapsed overlay slid off the screen — taking the lock with it,
> the only way back. Installing this release and restarting is enough.

### New

- **A collapsed overlay reports new blueprints.** It expands on a find and
  collapses again after the configured time. Before there was only the tone.

### Improved

- **The title bar attaches to the side matching the corner.** With the overlay
  at the bottom it sits at the bottom. Reported by Haldjas (pr0)
- **The resize handle points with an arrow to where you can drag** — and no
  longer covers the status line.
- **Switching corners takes effect at once**, in fade mode too.

### Fixed

- **The collapsed overlay sat off-screen in three corners out of four.**
  Reported by Haldjas (pr0)
- **The blueprint block survives Smart Citizen.** Anyone using both tools lost
  every marked blueprint on each of its runs.
- **The window could no longer be resized in a bottom or right-hand corner** —
  dragging worked against the screen edge.
- **Resetting without the marker file works again.** Losing it meant the
  blueprint block could never be removed from the translation file.
- **The "pass mouse clicks through" switch showed the old state** when the lock
  on the overlay was used.
- **The chosen corner only took effect when collapsing**, not at startup.
- **The blueprint list's search field would not accept typing.**
- **Two patches both showed as "4.10.0" in the filter.**
- **The test release notice linked to the wrong file.**

## v3.9.2-rc12 - 2026-09-02

The resize handle now points where there is room, no longer covers any text, and
is a proper icon instead of a typed character. And switching corners in fade mode
moves the green strip right away.

### Fixed

- ⭐ **Switching corners takes effect immediately, in fade mode too.** There the
  overlay is hidden and only the green strip is visible — but it stayed at the
  old spot until you moved the mouse over it once. It now moves along at the
  same moment, in all four corners.
- **The resize handle points the way you drag.** It was fixed on a triangle
  pointing down-right and therefore aimed at the screen edge in three corners
  out of four — where there is nothing to drag towards.
- **The resize handle no longer covers text.** In a bottom corner it sits at the
  top and lay on the status line: "405 blueprints" became "5 blueprints". That
  line now indents on the side where the handle sits.

### Changed

- **The resize handle is an icon from the icon set**, no longer a typed
  character. Typed characters look different on every system and sometimes
  ignore the configured colour; the same rule has long applied to every other
  icon in the program. There are four arrows, one per drag direction.

## v3.9.2-rc11 - 2026-09-02

The overlay can be resized again in every corner, and the green handle in fade
mode finally sits where the overlay is — vertically too. Both were consequences
of a corner having two directions while only one of them was taken into account.

### Fixed

- ⭐ **Window resizing works again in every corner.** With the overlay stuck to
  the bottom or right edge of the screen, dragging worked against that very
  edge — it could only be pulled in a direction with no room left. The edges
  that sit on the screen border now stay put and the window grows where there is
  space: upwards in a bottom corner, leftwards in a right-hand one. The resize
  handle moves to the free corner of the window accordingly, where it also stops
  covering the title bar icons.
- ⭐ **The green handle in fade mode is now correct vertically as well.** It was
  placed at the top edge of the last remembered window. Because an overlay in a
  bottom corner grows upwards, that top edge sat near the top of the screen — so
  the handle ended up halfway up instead of at the bottom. The lock beside it
  followed the same wrong path and is now aligned to the handle.

## v3.9.2-rc10 - 2026-09-02

With the overlay at the bottom of the screen, the title bar now sits at its
bottom edge too — where you expect it, instead of a whole window height above.
That settles the last point from Haldjas' feedback.

> [!important]
> **If an older release left you unable to reach your overlay, you are not
> locked out.** With "pass mouse clicks through" enabled together with the top
> right, bottom left or bottom right corner, the collapsed overlay slid off the
> screen — **taking the lock with it, which is the only way back.** Clicks went
> to the game and there was nothing left to click.
>
> From this release on that can no longer happen. If you are still stuck: quit
> the tool (tray icon), install this release and start it again — the corner is
> then calculated correctly and the lock is back.

### Changed

- ⭐ **The title bar attaches to the side that matches the chosen corner.** With
  a bottom corner it sits at the bottom edge of the window, with a top corner it
  stays on top as before. Previously it always clung to the top: place the
  overlay at the bottom and bar and lock ended up a window height above the
  screen edge — visible, but in the wrong place. The resize handle moves to the
  opposite side so it does not cover the close button. Reported by Haldjas (pr0)

### Fixed

- **The "pass mouse clicks to the game" switch now keeps up.** Click-through can
  be toggled in two places: with the lock on the overlay and with the switch on
  the "Display" page. Anyone who had that page open and used the lock kept
  seeing the old state — it only corrected itself after closing and reopening
  the page. Two displays of the same state that contradict each other are worse
  than one.
- **For four attempts the title bar rebuild was considered impossible** — it
  never was. While repacking, a collapsed window grew "from 22 to 120 pixels"
  and hung "86 pixels below the screen edge"; both numbers came from the
  window's minimum size, which stayed put when collapsing. With that fixed in
  the previous release, the rebuild worked on the first try. Six new checks
  guard the places where it could tip over.

## v3.9.2-rc9 - 2026-09-02

Put the overlay in a corner and you will find it there again — collapsed just as
much as expanded. Until now the narrow strip slid off the screen edge in three
corners out of four, leaving a green sliver that was of no use to anyone. The
handle and the lock now move to the side the chosen corner belongs to as well.

### Fixed

- ⭐ **A collapsed overlay reports new blueprints again.** With "always visible"
  selected and the bar collapsed, a find produced nothing but the signal tone —
  the window stayed put and the blueprint sat unseen in the list. With
  click-through enabled this was doubly annoying: first hit the lock, then
  expand, and all that mid-fight. The overlay now expands on its own when a find
  comes in and collapses again after the configured time. Anyone who prefers to
  work collapsed stays that way — the state is not overwritten, and it stays
  open as long as the mouse pointer rests on it.
- ⭐ **The collapsed overlay stays on screen in all four corners.** In the top
  right, bottom left and bottom right corners it sat partly or entirely outside
  the screen — 252 pixels off to the side or 86 off the bottom, depending on the
  corner. The cause was not the corner calculation but the window's minimum
  size: it held the window at full width and height while the position had
  already been worked out for the narrow strip. The two now move together.
  Reported by Haldjas (pr0)
- **The fade-mode handle sits on the chosen side.** The green strip that brings
  a hidden overlay back was always stuck in the middle regardless of the
  setting — with a bottom left corner it therefore sat in the middle of the
  screen. It now follows the corner, and the lock goes the same way: with a
  right-hand corner it sits to the left of the strip so it does not slide off
  the edge itself. Reported by Haldjas (pr0)
- **Missing spaces on the thanks page** — it read "setup andupdating" instead of
  "setup and updating".

### Changed

- **A check for the corners** is included: it builds the overlay invisibly,
  collapses and expands it in every corner and compares the actual position with
  the screen edge. This very bug would have surfaced on the first attempt
  instead of surviving several releases.

## v3.9.2-rc8 - 2026-09-02

### Fixed

- ⭐ **The blueprint block now survives other tools.** If you also run
  **Smart Citizen** alongside the watcher, every run of it wiped the blueprint
  entries — measured against the real translation file: **398 out of 398**
  affected contract texts. The cause is not that tool: before each run it
  clears its own text block by locating where it starts and discarding
  everything from there on — and our block sat behind it. It is now inserted
  **in front** and therefore stays. What gets recognised is the **shape** of
  such blocks, not their name, so a rename on the other side breaks nothing.
- **Restoring without the memo file works again.** Anyone who applied the
  injection on one machine and lost the memo file (fresh install, tidied
  folder) could never get the blueprint block back out of the translation file
  — the fallback detection did not match it at all. This bug had been in from
  the very first release and only surfaced through the new check.
- **The link for a test build pointed at the wrong file.** The version
  announcement always linked to the newest *stable* release — with a
  pre-release you ended up at the stable one before it and never saw the test
  build at all.

## v3.9.2-rc7 - 2026-09-02

### Fixed

- **The chosen corner is now applied at startup.** Until now it only took
  effect when collapsing or expanding — set a corner, restart the tool, and the
  overlay reappeared wherever it last *stood*.

### Reverted

- **The attempt to move the title bar to the bottom edge for the bottom
  corners (rc3–rc6) has been rolled back.** It failed against Tk: the required
  repacking makes the window size recalculate, so a **collapsed** window grew
  from 22 to 120 pixels and hung below the screen edge — taking the bar with
  it. And while collapsed, the bar is the only way to operate the tool: once
  it's gone, nothing is reachable, not even the setting you would need to undo
  it. Four attempts, all measured, all failed. The request stays valid and will
  be done on a machine where the overlay can be watched in real use. A
  self-test check pins the rollback down so the next attempt measures the
  collapsed state too.

## v3.9.2-rc6 - 2026-09-02

### Fixed

- **The blueprint list's search box no longer accepted any typing.** Clicking
  looked like it worked, but no text arrived and the caret was missing. The
  cause was the change from rc4: while pre-building pages in the background,
  the search box calls `focus_set()` — just as it does when opened normally —
  and pulled the input focus onto an **invisible** page. Pre-building now
  hands it back.
  ⚠️ A self-inflicted bug born from an improvement: what is right when showing
  a page is wrong when building it in the background.

## v3.9.2-rc5 - 2026-09-02

### Fixed

- **Two patches were both labelled "4.10.0" in the filter.**
  `4.10.0-live.12519617` and `4.10.0-live.12545750` shorten to the same
  number — the dropdown then showed two identically labelled entries with
  different counts, "4.10.0 (34)" and "4.10.0 (24)", with no way to tell
  them apart. The full version is now shown whenever the short form appears
  twice. The same fix had already landed **in the report** in v3.9.1 but not
  in the menu — the self-test now covers both places.
  ⚠️ Why there are two 4.10.0: a hotfix went into the live channel. Values on
  existing blueprints change, the data source picks them up again — so they
  carry the new patch's stamp although the game has had them for a while.

### Changed

- **The filter "can close" is now called "lost when ranking up"** — and
  explains itself. Nobody understood the old name, and a three-word button
  cannot explain a game mechanic that few players know about. A warning line
  now sits **above the list** whenever the filter is on: "These blueprints
  only come from contracts that disappear once your reputation is too high."
  That answers the "why?" where it comes up, instead of in a tooltip nobody
  finds.

## v3.9.2-rc4 - 2026-09-02

### Changed

- **The window accepts clicks right away, even the first time a page opens.**
  Each page used to be built only when clicked — which takes up to a second
  with nothing responding. The program's own startup trace says it plainly:
  `Seite wasistneu: bauen beginnt` at 00:51:48, `steht` at 00:51:49. The
  remaining pages are now built during idle time once the first one is up, one
  after another so the interface stays responsive in between.
  ⚠️ This is **not a speed-up**: the same work still happens, just before
  anyone is waiting for it.

## v3.9.2-rc3 - 2026-09-02

### Fixed

- **The title bar now really moves into the chosen corner.** Until now the
  window went there but the bar stayed at its top edge — with a bottom corner
  it therefore sat a full window height above the screen edge. It now attaches
  to the bottom edge for the bottom corners, together with the title, the lock
  and the close button.
  Reported by **Haldjas (pr0)** — twice, because the first attempt missed the
  actual point and only moved the lock along.

## v3.9.2-rc2 - 2026-09-02

A test build: the selectable corner now takes the lock with it, plus two
small wording fixes.

### Fixed

- **The lock stayed in the old corner.** When a corner is chosen for the
  overlay, the window moves there — but the lock stayed where it was. It showed
  most clearly while collapsed: the narrow strip sat in the corner, the lock
  somewhere in the middle of the screen.
  The reason: the lock is a **separate window** placed exactly on top of the
  lock in the title bar (necessary because a click-through overlay no longer
  accepts its own buttons either). Until now it was only repositioned on moves
  and resizes — not when collapsing, and not when switching corners. Both now
  do it.
  Reported by **Haldjas (pr0)**, with a screenshot showing where it belongs.
- **Singular in the report.** It said "1 blueprints from them" and "1 logs".
  The report is what users send in — a wrong plural in it looks careless.

### Changed

- **The box on the update page is now called "Test version · for testing".**
  Previously "Test versions too" — as the only box without a suffix it read
  like an afterthought rather than a choice. Now it matches "Stable version ·
  recommended" next to it.

## v3.9.1 - 2026-09-01

Three things the diagnostic report itself brought to light. Two of them were in
the report: it showed figures that could not be matched up, or claimed a wrong
origin — sending the very troubleshooting it exists for down the wrong path. The
third sat deeper and could do real damage.

### Fixed

- **The patch history in the report could not be matched up.** Two game
  versions sharing a number — `4.10.0-live.12519617` and
  `4.10.0-live.12545750` — both showed up as "4.10.0". The report then read
  `4.10.0 (24), 4.10.0 (34)`, with no way to tell which count belonged to which
  patch. Of all lines, this was the one added for exactly that purpose, after a
  bug had hidden there for three weeks. The short form is now used only while
  it is unambiguous — otherwise the full version is shown.

- **The report claimed a wrong origin for the search phrases.** A single source
  was printed behind the whole list — "from the game's global.ini" — even
  though the list is mixed: phrases confirmed from the language files, plus the
  built-in fallback table. Looking for one of the others in `global.ini` is a
  dead end; "Bauplan überchoo", for instance, is Swiss German from the table
  and cannot appear there at all. Each group is now labelled separately.

- ⭐ **A single unreadable log threw away the entire catch-up run.** If reading
  stumbled on one file — or the running `Game.log` dropped out at the last
  step, say because a drive went away — the read state was **never saved**.
  Every log read during that run counted as unread again, and the next start
  began all over: silently, with no error, every single time. Measured against
  the old build: **0 of 23** logs recorded. Now that one file is skipped and
  counted, the rest is recorded as usual, and the skipped one stays pending for
  the next run instead of counting as done.

## v3.9.0 - 2026-08-31

The contract bar now shows only what is actually running — logging out drops
your contracts, and the tool knows that now. And "What pays off most?" no
longer stops at a number: one click on a contract shows which blueprints are
behind it, and where to pick it up.

### Fixed

- ⭐⭐ **Contracts from two days ago showed up as "active".** Reported on
  2026-08-31: Star Citizen had not even been launched, and the bar read
  "Welcome to the system". The cause is a gap in the log — **on leaving the
  game world, the game reports no contract ending at all.** Log out and your
  contracts are gone silently; the tool only listened for endings and so kept
  books on a state the game had long since dropped. Dismissing the line did not
  help: on the next start it was back, recomputed from the same log.

  The tool now also reads the marker the game writes on leaving — language
  neutral, and it covers both cases: back to the main menu and quitting the
  game.

  ⚠ This is **not** the blanket clearing from v3.4.4. Back then, an ending that
  could not be matched to a contract wiped the list — a guess, in other words.
  Here the game itself says the player is out. Measured across 23 logs: 39
  markers, 19 acceptances, 3 real endings, 87 objectives — **not a single
  contract survived a logout.** Contracts accepted after the last logout stay
  put.

- **"Nonsense" was reported as a system error on Wayland.** When registering a
  shortcut, the tool checked the system before the input. On Wayland the input
  check was therefore never reached: a typo got you "not available on Wayland",
  even though what you had typed was not a valid combination in the first
  place. The input is checked first now.

### Changed

- ⭐⭐ **"What pays off most?" now answers both follow-up questions.** The page
  named a contract and a number — and left you there. Where do you pick it up?
  And **which** blueprints are those, anyway?

  Both had been there all along, just never connected: the pickup location came
  with the data from the start and was thrown away, and the blueprint list has
  always been able to filter on a single contract — you just had to type the
  name into the search box by hand and then hit the contract row.

  The location now sits under every row ("Pick up in Stanton: Hurston, Arial,
  Aberdeen, Magda and 12 more"), and **clicking the row opens the blueprint
  list filtered to that exact contract** — every single blueprint in it, ticked
  off for the ones you already own.

- ⭐ **The number is labelled reward pool now, not payout.** It used to read
  "44" next to a claim that the contract pays "the most in one go". That
  promised more than the data holds: the 44 are the pool of a **mission type**
  — that many different blueprints can drop from it, not that many land in your
  hands per run. The blueprint window had this same claim toned down after a
  report from Morkhan; this page still carried it. The number stays, it is
  correct — it is just labelled as what it is now.

## v3.8.1 - 2026-08-31

Ctrl+Alt+B really does bring the blueprint list to the front now. The shortcut
has been there since v3.7.0 — on Windows it never once worked, on any machine.
If you want to know mid-game whether you already have a blueprint, that is two
keys now, instead of tabbing out and hunting for the window blind.

### Fixed

- ⭐⭐ **Ctrl+Alt+B did not bring the blueprint list to the front.** The shortcut
  was registered with the system correctly — the key press simply never reached
  the program, on every Windows machine, right from the start.

  Windows delivers a shortcut registered this way as a **thread message** to
  exactly the part of the program that registered it. Until now that was the
  same part that draws the window — and it clears its own messages before the
  300-millisecond poll takes a look. By then the press was long gone. Measured:
  without a window 3 out of 3 arrived, with a window 0 out of 3.

  A dedicated part of the program now waits for the press, and nothing clears
  its messages behind its back. Nothing changes about the essentials: exactly
  **one** combination is registered, and nothing is listened in on.

## v3.8.0 - 2026-08-31

The overlay can finally be put where you want it — and collapsed it is actually
small. Reported by **Haldjas (pr0)**.

### New

- ⭐⭐ **A screen corner can be chosen** (Display → "Where the overlay sits"):
  top left, top right, bottom left, bottom right — or free to move as before.

  ⚠ **In pop-up mode this is the only way.** There the overlay passes mouse
  clicks through so it does not get in the way during a fight — and what passes
  clicks through cannot be dragged either. Those users could not position the
  overlay **at all** until now.

  ⚠ It is calculated on the screen the window is **currently on** — with three
  monitors side by side, "top right" would otherwise always be the left one.

### Fixed

- ⭐ **Collapsed, the overlay stayed as wide as when open.** Only the height
  shrank; at 1160 pixels a bar remained stretched across half the screen, which
  fits into no corner. Reported: "the bar sits centred on the watcher window."

  Now the width shrinks too — to what the title bar actually needs. ⚠ Measured,
  not guessed: a fixed value would be wrong at a different font size and in the
  other language. Expanding restores the old width.

## v3.7.0 - 2026-08-31

A keyboard shortcut that works inside the game. Plus the white title bar — it
was not really gone in v3.6.0.

### New

- ⭐⭐ **Ctrl+Alt+B brings the blueprint list to the front — from inside the
  game.**

  Star Citizen runs full screen and hides the mouse pointer: to check whether
  you already have a blueprint you had to alt-tab and then hunt for the window
  **blind**. User request, 2026-08-31.

  Configurable under **Display**. Ctrl, Alt and Shift combine with a letter, a
  digit or F1 to F12.

  ⚠ **Nothing is being listened to.** Exactly **one** combination is
  registered, and the system only wakes the tool for that one. It never sees
  anything else — no logging, no access to what you type in the game. That is
  the difference from a keyboard hook, and the reason only this route was
  considered.

  ⚠ **A modifier is required.** Claiming a bare key system-wide would make it
  useless in the game.

  ⚠ **On Wayland no program can do this** — the system does not allow it, for
  good reason. Instead of a dead input field you get the explanation and the
  route via your desktop's own shortcut settings.

- ⭐ **Recipe properties now read in German** when German is selected — all 24
  of them. Reported: "some people do not speak English and do not understand
  this, and report that it does not help them."

  ⚠ Translated via the **language-neutral key**, not the English text —
  otherwise half of it would quietly fall back to English on the next patch.
  Anything not yet covered stays as the game names it.

### Fixed

- ⭐ **The title bar was still white.** In v3.6.0 Windows reported "setting
  applied" — and did not redraw the frame anyway. On top of that, the attempt
  **before** the first display went nowhere, because the window handle does not
  exist yet at that point. Both measured and fixed.

- ⭐ **You can now see which blueprint is open in Crafting.** Reported: "not
  clear enough which blueprint is selected, it is not stated anywhere." The row
  stands out **and** the name is repeated above the recipe — the box is long,
  and by the time you have scrolled to the ingredients the row is gone.

### Changed

- **The folder under "Paths" is now called "Folder for your data"** and says
  what lives in it: blueprint inventory, watchlist, **workshop stock, trade
  stock**, settings and exported files. Plus the sentence that was missing:
  point both machines at the same folder and both work from the same state.
  ⚠ Switching only changes the folder, it does not copy.

## v3.6.0 - 2026-08-31

From crafting straight to the blueprint — and the way there can finally be
found. Both requested by **Bushwick4712 (KRT)**. Plus the dark title bar.

### New

- ⭐⭐ **"Where do I get the blueprint?" — a button in Crafting.**

  You open a recipe, you are missing the blueprint for it, and the next
  question is always the same: *which mission do I have to run?* The answer was
  already in the tool — but on another page. You had to know it existed and
  retype the name by hand.

  Now it is one click: the blueprint list jumps to exactly that blueprint with
  its origin opened — faction, mission, required reputation, reward.

  ⚠ **Only where it leads somewhere.** The button appears only when you are
  missing the blueprint **and** the catalogue knows where to get it. The
  catalogue holds 738 blueprints, the recipes number 1,607 — a button onto an
  empty list would be worse than none. If the blueprint is unexpectedly not
  found, the list stays as it was instead of jumping to nothing.

### Changed

- ⭐ **The origin button in the blueprint list now reads "Where from?".**
  It used to be a symbol at the right edge of the row, without a word —
  Bushwick simply did not find it. A symbol explains itself only to whoever
  built it.

- ⭐ **The title bar is dark** (Windows). The window was fully dark inside and
  carried a **white** bar with the title and the three buttons on top. That bar
  belongs to Windows, not to the program — anyone running the light system
  theme got it light, however dark the content.

  ⚠ On Linux the window manager handles this; nothing changes there. And if
  Windows will not do it, the bar stays light — ugly, but no reason to crash
  while building a window.

## v3.5.3 - 2026-08-31

The result of "Read the logs again" was lost in the status line.

### Changed

- ⭐ **The result now arrives as a window, not as a line.**

  ```
  Read the logs again
  152 logs read again, 2 blueprints added.
                                              [ Got it ]
  ```

  ⚠ **The status line was the wrong place.** It shows a line for four seconds
  and is then empty again — and during those four seconds nobody is looking
  there who has just started a run across hundreds of logs. You pressed the
  button and you are waiting. Reported on 2026-08-31: "in the bar it is there
  too briefly or not at all".

  ⚠ **The bar still gets it.** The button also exists on the overlay; with the
  main window closed there is no window for a dialog to sit above. Then the
  line remains the way. The result is never swallowed.

  ⚠ **A window for a result only**, not for every message. A tool that keeps
  throwing up windows gets clicked away unread. Blueprint finds stay where they
  are.

## v3.5.2 - 2026-08-31

Two buttons for the same job — one of them could do less and was red on top of
that, although it cannot break anything. Reported by **Haldjas**.

### Changed

- ⭐ **"Read the logs again" is no longer red.** The button cannot break
  anything: it **adds**, nothing else. Nothing is removed, nothing overwritten,
  and duplicates cannot happen. The worst case is "takes a moment".

  ⚠ **And that was the point.** Right below it sits "Reset inventory" — which
  really does delete. With both red, red only said "something important"
  instead of "this will be gone". Exactly what happened on 2026-08-31: Haldjas
  pressed the harmless one and needed a shout afterwards. **Red is now reserved
  for what actually takes something away.**

- ⭐ **The second "read the logs again" button under "Detection" is gone.**
  There were two, and they were not equals:

  | Where | What it did |
  |---|---|
  | Detection → "Read from the start" | took effect **on the next start** |
  | Inventory → "Read the logs again" | takes effect **now** and reports what came of it |

  The second does everything the first did: it ignores the read position just
  the same and goes through every kept session **and** the running `Game.log` —
  only without a restart and with feedback. Haldjas: "the former is probably
  not that useful any more then?" He was right.

  ⚠ Two buttons for one job are worse than one: whoever hits the weaker one
  concludes the tool cannot do it.

## v3.5.1 - 2026-08-31

"Reset inventory" did nothing at all for some people — and did not say why.
And the bug report now answers for itself the question you would otherwise have
to ask back: does log detection work at all?

### New

- ⭐ **The report now says for itself whether log detection works.** The "Kept
  logs" line carries three numbers instead of one:

  ```
  Kept logs   462 logs · 462 read · 0 blueprints from them
  ```

  ⚠ **Because asking back is often impossible.** The report behind this release
  arrived with no sender and no message — just "462 logs" and "0 blueprints".
  Whether detection fails for that person or they are simply new to the game
  was **not** visible. Yet that is the difference between "all fine" and "the
  tool is worthless to them".

  | What it says | What it means |
  |---|---|
  | 462 · 462 read · **0** from them | detection finds nothing |
  | 462 · **0** read · 0 from them | the catch-up never ran |
  | 462 · 462 read · 380 from them | all fine |

  Only finds **from logs** are counted. What came from the helper program, by hand or
  from the starter blueprints says nothing about log detection.


### Fixed

- ⭐ **The "Reset inventory" button stayed silent.** Red button, warning
  confirmed — and then nothing happened. No tick, no message, no error.
  Indistinguishable from a broken button.

  Cause: the tool deleted the inventory file without allowing for the case that
  **there is none**. The error went quietly into the diagnostics.

  ⚠ That does not hit the edge case, it hits the beginning: **anyone without a
  single blueprint has no inventory file either.** Exactly as in the report —
  "Inventory 0 blueprints". And anyone who presses twice.

  "Already gone" now counts as what it is: the desired result. The button
  reports the same thing either way.

- ⚠ **And when it really does fail, it says so on screen.** No permission, file
  locked — that used to live in the diagnostics only, where it is found by
  those who know it exists. The status line says it now.

## v3.5.0 - 2026-08-31

Every running contract now shows **what to do next**. And the contract itself no
longer vanishes while it is still running in the game — that was a side effect
of v3.4.4 and is fixed, along with the wrong assumption behind it.

### New

- ⭐⭐ **Open objectives are listed under their contract.**

  ```
  Active contracts (per log)
  Contract accepted: Retake Platforms From Nine Tails  →  3 blueprints
     ◆ Disable the Hartmoore inverter
     ◆ Locate and reset the node
  ```

  The contract tells you whether blueprints are in it. The objective tells you
  what you are flying for right now. Both are in the log — only one half was
  being used. Finish an objective and it drops off, the next one moves up.

  Where the data comes from, deliberately kept apart:

  | | Source | language-neutral? |
  |---|---|---|
  | State (running / done / gone) | `<ObjectiveUpserted> … state …` | yes |
  | Wording | the in-game notification, matched by `ObjectiveId` | no |

  ⚠ **State never comes from the wording.** In German the objective
  notification reads "Neuer Auftrag" — word for word the same as a contract
  notification. Go by that and you count objectives as contracts.

  ⚠ **Only what the game itself writes into the contract log.** A contract also
  runs a pile of internal objectives: counters, triggers, zone watchers.
  Measured across all 153 logs: of 2832 objectives, 456 carry the `ShowInLog`
  flag but no wording — **not one** has wording without that flag. No wording
  means no line, rather than a guess.

  ⚠ **Six lines at most**, the rest is counted. Measured, a contract almost
  always has exactly **one** open objective (182 of 226); the outlier had six.
  The cap only catches the unknown case — the overlay must not push the
  blueprint list off screen. A truncated list that passes itself off as
  complete would be worse than none.

### Fixed

- ⭐⭐ **The running contract was gone.** Since v3.4.4 every ending that could
  not be matched to a contract wiped the whole list. Reported on 2026-08-31 with
  a screenshot: "Retake Platforms From Nine Tails" was plainly visible in the
  game, the contract bar was empty.

  The assumption behind v3.4.4 was wrong. It claimed Star Citizen reports the
  active objective instead of the contract when you withdraw. In fact **the game
  reports both — on two separate levels.** Every notification carries a
  `MissionId` and an `ObjectiveId` at the end of the line:

  ```
  "Contract Accepted: Retake Platforms From Nine Tails: "
      MissionId: [916223dd…]  ObjectiveId: []
  "Contract Withdrawn: Reach the upper platform: "
      MissionId: [916223dd…]  ObjectiveId: [40418b42…]
  ```

  The second line drops **an objective**, not the contract — the log shows the
  next objective right after it. v3.4.4 read such lines as contract endings and
  cleared the list.

  An ending now only counts as a contract ending when no `ObjectiveId` is
  present. Measured across all 153 logs: of 473 endings, **111** are mere
  objectives, and in all 111 cases the mission demonstrably continued.

- ⚠ **A genuinely aborted contract still disappears** — the case v3.4.4 was
  written for (reported by Morkhan, KRT). When the ending title does not match
  the accepted title, the `MissionId` decides. It is present on **all** 1102
  measured acceptances and on **all** 362 real contract endings.

  ⚠ The v3.4.4 measurement ("no mission id on acceptance in 26 of 28 cases") was
  a measurement error — it only searched the notification text, not the end of
  the line, where the id actually sits.

  Result: **not one** of the 362 contract endings stays unmatched. So there is
  no need to guess and none to wipe — both are gone.

## v3.4.5 - 2026-08-31

An accepted contract appeared twice in the overlay — once in the contract bar
and word for word again below it. It now appears once.

### Fixed

- ⚠ **The same contract was shown twice.** The contract bar ("Running
  contracts") and the note line below it carried the same sentence. Both
  messages were correct on their own — only together did they duplicate, and in
  the source that was invisible.

  If a contract is already in the bar, the note line is dropped. Without the bar
  — or after the contract has been dismissed there — it still appears.

## v3.4.4 - 2026-08-31

A withdrawn contract finally goes away — until now it came back as running
after every start. And switching to the blueprint list is instant again instead
of taking half a second.

### Fixed

- ⭐⭐ **A withdrawn contract came back after every start.** Withdraw a contract,
  and the tool showed it as running again on the next start — and the one after
  that.

  The reason is in the game: **when you withdraw, Star Citizen reports the
  active objective, not the contract.** You accept "Secure Our Airspace", you
  withdraw "reach the outer area of an asteroid base and find target". Measured
  across 152 logs: of 112 withdrawals, exactly **two** carry a title that also
  appears as an acceptance. So the watcher found nothing to strike out.

  An ending that cannot be matched to an open contract now clears the list. The
  next accepted contract shows up again immediately.

  ⚠ **Deliberately not guessed.** The obvious move would be to strike the most
  recently accepted contract — but the numbers do not support it: with an
  unmatched ending, only 36 of 172 cases had exactly one contract open, mostly
  it was three to eight. That would drop a contract you still have and keep the
  withdrawn one. The mission id does not help either: it is in the log at the
  end, but not at acceptance in 26 of 28 cases. Better one line short than one
  line wrong.

  Reported by **Morkhan (KRT)**.

- **Two missing spaces on the credits page.** It read "launching Star Citizen
  from thetool" and "797 blueprints nobodyever got to see".

### Changed

- ⭐ **Switching to the blueprint list is instant again.** It measured **642 ms**
  even though the page had long been built — it is **0.4 ms** now.

  The culprit was the routine that resets the filters when the page is shown
  again: it redrew all 738 rows every time, even with no filter set. Same on the
  crafting page with its 1597 rows. It now only resets when something actually
  was set — with a filter, everything happens exactly as before.

  ⚠ What remains: opening a large page for the first time still takes its time,
  and the window system re-renders the many rows when the page is shown. That is
  sheer volume, not a bug.

### Thanks

- **Morkhan (KRT)** — for the withdrawn contract that would not go away.

## v3.4.3 - 2026-08-31

The cargo hold shows its table again. In v3.4.2 the page only built the form —
the list of your goods, the total and the per-entry delete were missing. If you
are on v3.4.2, grab this build.

### Fixed

- ⚠ **The cargo hold lost its table.** Since v3.4.2 the page only built the
  form; the list of entered goods, the total and the per-entry delete were
  missing. The cause was a name clash Python resolves silently: two functions
  were called `_leeren` — one clears a frame, the other (newly added) empties
  the whole storage. The later one wins, and building the list died with a type
  error.

## v3.4.2 - 2026-08-31

Drag the window to the size you need once — it will be there again next time.
And the guide finally shows what the tool does today: all screenshots are new,
with the workshop and the trading section instead of last week's interface.

### Changed

- ⭐ **The window keeps the size you set.** Anyone who dragged it larger —
  because long lists do not fit otherwise — found it back at the minimum size
  on the next start and resized it every single time. The size is now
  remembered.

  The **minimum size is unchanged**, and only the *size* is remembered, not the
  position: a stored position points into nowhere on a different machine, so
  the window still opens centred. A size from the big screen is capped to the
  smaller one.

## v3.4.1 - 2026-08-31

Your cargo hold can now be backed up — and after a patch that wipes all goods,
cleared with one click instead of entry by entry. On top of that, the project
now speaks German first: the guide, the changelog and this announcement lead in
German, with English one click below.

> [!important]
> **The documentation files were renamed.** `README.md`, `CHANGELOG.md` and
> `ROADMAP.md` are now the **German** versions; the English ones sit beside them
> as `README.en.md`, `CHANGELOG.en.md` and `ROADMAP.en.md`. Bookmarks pointing
> at `README.de.md` no longer resolve — go via the project page once.

### Added

- ⭐ **The trade storage can now be backed up, restored and cleared in one go** —
  the same four controls the workshop storage already had, in the same place
  and with the same words: *As backup (.json)*, *As spreadsheet (.csv)*, *Load
  backup* and *Clear stock* in red.

  The reason is the same as over there: the trade storage is hand-typed work
  that exists nowhere else. And after a patch that wipes all cargo, the hold is
  empty in the game but still full in the tool. Nobody deletes entries one by
  one, so a wrong storage stayed put and the selling maths lied. One click now
  clears it, after a confirmation that names the number of entries.

  The spreadsheet lists commodity, amount, the *stolen* mark and the storage
  location — semicolon and comma, the way a German spreadsheet program expects
  them.

  ⚠ **A backup from the other storage is rejected.** Both files look the same
  from the outside; without this check the trade storage would have accepted a
  workshop backup happily, discarded everything in it and saved an **empty**
  storage — reporting “0 entries loaded”. It now says which backup belongs
  where instead.

### Changed

- **The refinery yield is collapsed until you need it.** It was the longest
  block on the storage page — unit, location, a seven-line typing field,
  preview and button. Anyone just adding a single entry by hand scrolled past
  all of it, with their own storage list out of sight below. One click on the
  heading opens it; the state is remembered, so whoever types up every refinery
  run finds it open.

- ⭐ **German is the project's primary language.** This covers everything you
  see on GitHub: the guide, the changelog, the outlook, the release notes
  (German on top, English one click below) and the project page's info box.
  **English stays fully maintained** — it simply no longer comes first.

- **The security policy and the code of conduct are finally available in
  German.** Both existed in English **only**. In a project whose primary
  language is German, the security page is the wrong place to economise.

- **The footer of the guide now matches the other projects.** The author block
  used to sit in the middle of the text; it now stands at the bottom, centred,
  with a picture — and the Ko-fi link is where someone arrives who has read to
  the end.

- Safe writing now lives in **one** place, `pfade.json_sichern()`, instead of
  being rebuilt in every module. Two copies of the same rule drift apart
  eventually — which is exactly what had happened here.

### Fixed

- **Both storages now keep a previous version.** The workshop storage and the
  trade storage already wrote atomically — to a side file first, then rename —
  but **without a fallback**: a storage accidentally emptied or corrupted was
  gone for good. The blueprint inventory had this safeguard from the start, the
  two storages never did. They now produce `rohstoffe.bak.json` and
  `handelslager.bak.json`, just like `bestand.bak.json`.

  It matters more here than for the inventory: unlocked blueprints can be
  rebuilt from `Game.log`, stored cargo cannot — those are hand-typed entries
  that exist nowhere else.

- **The interface check never built half the application.** Six pages were
  missing from its page list — the entire workshop (crafting, mining, my stock)
  and the entire trade section (selling, trade storage). It still reported
  “no German text in the English interface” every time. It now visits all
  eighteen and flags a new page that gets added without being listed.

## v3.4.0 - 2026-08-30

Cargo hold full — now what? The new **Trading** section tells you where to
offload your goods and what they pay per SCU. Several commodities at once,
sorted by how many of them a place actually takes: one stop usually beats three.

Also in: a separate hold for trade goods, the **"Can close"** filter for
blueprints you might lock yourself out of, and refinery yields typed in one go
instead of across 24 fields.

### Added
- ⭐⭐ **"Can close" — the filter for what you quietly lock yourself out of.**
  280 of the 353 contracts have a **reputation cap**: rank up past it with that
  faction and they are no longer offered — and their blueprints are gone for
  that save. The game says nothing about it.

  The new filter in the blueprint list shows exactly the blueprints you are
  missing that are **only** available from such contracts. In a real inventory
  that was **199 of 738**.

  For every affected blueprint the limit now also appears under its origin:
  *"⚠ Closes at Elite Contractor (95,250 reputation)"*.

  ⚠ **One open route is enough.** If five contracts lead to a blueprint and one
  of them has no cap, there is no warning — otherwise it would appear everywhere
  and nobody would take it seriously.

  ⚠ **What the tool does NOT say: how far away you are.** Your own standing is
  not in the `Game.log` — measured across 22 logs, reputation appears there only
  as a connection line to CIG's service. So it says "closes at", not "you have
  4,200 left".

- ⭐ **Enter a whole refinery yield at once.** Under "My stock" there is now a
  field where you type the rows exactly as they appear in game:

  ```
  Titanium 295 188
  Aslarite 287 8
  Heart of the Woods 500 12
  ```

  As you type, the tool works out what would go in; broken lines are listed
  individually with the reason. One button, all entries added — the storage
  location applies to all. Six entries used to be **24 inputs** through the form
  above; now they are six lines.

  **Unit switchable: cSCU or SCU.** The refinery terminal counts in cSCU
  ("GEWONNENE MATERIALIEN (cSCU)"), the inventory tooltip in SCU (`0.889 SCU`).
  Both screens can be typed off this way. Cross-checked: 272 cSCU from the
  terminal are the same 2.728 SCU as the seven stacks in the inventory.

  **And the amount field itself now speaks cSCU.** A checkbox sits right of it:
  tick it and the row reads "Amount (cSCU)" — then you type the number straight
  off the refinery screen without dividing by 100. Unticked it stays SCU, the
  way the inventory tooltip shows it.

  That is the more convenient route: at the refinery terminal all rows are
  listed below each other, in the inventory you have to hover every stack with
  the mouse. The setting is remembered, and the label always states which unit
  applies — otherwise every entry would silently be off by a factor of 100.

  **The storage location stays** — after adding entries and across restarts.
  Whoever enters a yield enters six items at the same place; picking it again
  every time was pure typing.

  **A mistyped name shows the most likely match next to it** — "Aslerite" is
  not a resource. Did you mean: Aslarite? Nothing is matched automatically
  though; the decision stays with the human.

  ⚠ **Automatic is not possible, and that is measured, not assumed.** The
  refinery job is **not** in the `Game.log` — checked across 22 logs:
  `Refinery` appears 58 times, only as a load line for the deck's 3D models;
  `Aslarite`, `Agricium` and `cSCU` **not once**. Image recognition would need
  extra packages and is therefore out.

- ⭐ **"What pays off most?" — the next sensible step, below your progress.**
  The percentage tells you where you stand, not what moves you forward. Below it
  are now the ten contracts you are still missing the most blueprints from —
  with faction, payout and required rank.

  The top one gives **44 missing blueprints in one go** in a real inventory.
  Calculated on data that is loaded anyway.

- **Two details on every blueprint that exist nowhere else:**

  | | |
  |---|---|
  | 👥 **Shareable in a group** | "you can run this as five, everyone gets the blueprints". ⚠ Only shown when **all** routes are shareable — otherwise the group would line up at the wrong contract |
  | ⏱ **Repeat lockout** | "Available again after 2 h 30 min". Values from one minute to a week; the shortest is shown |

  Both come from CIG's own contract data (`canBeShared`,
  `personalCooldownTime`) and were only visible in the raw files until now.


- ⭐⭐ **Trading — two new tabs: "Cargo hold" and "Selling".**
  The question that was missing: *where do I offload my cargo, and what does it
  pay per SCU?*

  **The selling tab** answers it for **several commodities at once**. It sorts
  not by the highest price, but by **how many of your goods a place actually
  takes** — because that is the difference that matters. Measured on 30 Aug
  2026 for 100 SCU gold, 40 copper and 25 iron:

  | Route | Revenue |
  |---|---|
  | everything at **one** place | 3,533,000 aUEC |
  | each commodity at its own best place | 3,566,000 aUEC |

  **One percent more for two extra approaches.** The known trading sites do not
  give that answer, because they only ever look at one commodity.

  **The cargo hold** is deliberately kept apart from the workshop stock: one is
  building material you keep, the other is cargo you want gone. A button in the
  selling tab pulls the whole hold into the selection.

  Both lists are proper tables — commodity · location · SCU · price per SCU ·
  total, figures right-aligned below each other.

- **Stolen cargo.** Instead of a quality (which changes nothing when selling,
  and looted cargo is always Q 0 anyway) the cargo hold has a *"marked as
  stolen"* tick. The selling tab then narrows down to the **15 terminals** that
  ask no questions (`is_nqa` at UEX) — seven of them with buy offers.

- **Refresh prices yourself.** A button fetches prices right away instead of
  waiting for the daily update — **once per hour**. While the lock is running
  the button counts down itself and changes colour as it goes (grey → gold →
  green). No red: the button is locked *because* the fetch succeeded.

- **The amount field does maths** — `100+5` makes 105. Click a row and its
  amount appears in the field, ready to be adjusted with `+5` or `−12`. Same
  behaviour as in the workshop stock.

### Changed
- **Commodity and storage location come from closed lists** — as in the
  workshop stock. Only what UEX knows can be entered; near misses get
  suggestions.

- `preise.py` used to rule out "prices per terminal" explicitly ("another 2.1 MB
  of data and a different tool"). That was no longer true: the full pull is
  1.04 MB, and 293 KB once tidied up. The file header now says where the line
  actually runs.

- ⭐ **Sidebar groups can be collapsed** — Blueprints, Workshop, Trading,
  Settings, Info. One click on the heading; the state is remembered until the
  next start.

  This is the third lever against window height: collapsing Workshop, Trading
  and Settings cuts the sidebar's space requirement from **1020 to 696
  pixels**, and the window's minimum height follows. Suggested by
  **Morkhan (KRT)**.

  ⚠ Opening a tab from a collapsed group expands it automatically — otherwise
  you would stand on a page whose entry is nowhere to be seen.

- **The sidebar now looks the same throughout.** "Advanced" carries the same
  collapse arrow as the groups and sits inside the "Settings" group instead of
  clinging to the bottom on its own — behind it are paths, detection and the
  blueprint stock, things you set. All collapse arrows use the same icon as
  the rest of the program — previously they were text characters that looked
  different depending on the system font.

- **"Launch Star Citizen", Coffee and Discord are pinned to the foot of the
  sidebar** and no longer scroll away. The sidebar also has a visible scrollbar:
  without it an expanded group looked empty whenever its entries sat below the
  window edge.

- ⭐ **"Blueprint stock" now sits behind "Advanced".** The page writes to your
  own stock — reading in, overwriting, resetting — yet stood among harmless
  settings and got clicked in passing. It stays reachable, just not by accident.

- **The "Read the logs again" button is red.** It starts a run across hundreds
  of logs and writes to the blueprint stock while doing so. Red **permanently**,
  not only on hover — a button that warns once the mouse is already on it warns
  nobody. Both found by **Morkhan (KRT)** after pressing it by accident.

- **"My stock" now works like the cargo hold.** Resource and storage location
  are dropdown fields: type **or** click the arrow and pick. Labels sit above
  the fields rather than beside them, so an expanded list shifts nothing. Same
  handling in both places — learn one, know the other.

- ⭐⭐ **The refinery yield lost its storage location.** Anyone who had picked
  "Levski" got the whole yield booked in **without a location**, and therefore as
  separate stacks next to the existing stock. Cause: the location name was run
  through a function that maps input onto a known **resource**; a location name
  is never in that list, so nothing came back.

  The block now also has its own **"Storage location for this yield"** field.
  Previously the location from the form further up applied silently — neither
  visible nor changeable without scrolling back.

- **"Please download the new version yourself" appeared at the wrong moment.**
  Clicking "get" while GitHub is still building the files sent you to the
  releases page — where they are not yet either. It now says what is actually
  going on: *"This version is still being built."*

- ⭐ **The window could no longer be made smaller.** Minimum height was derived
  from the sidebar's space requirement — it grew with every new tab and ended up
  at **1028 pixels**. It is now **380**: since the sidebar scrolls and its groups
  collapse, a shorter window loses nothing.

- **Deleting an entry jumped the list back to the top.** Removing an item far
  down meant finding your place again — the list is redrawn on delete, and the
  scroll position reset. It is now kept, in both the workshop and cargo stock.

### Fixed
- ⚠⚠ **With the "Original" text source, the wrong file was written.** If your
  game is set to German, the details went into the **English** `global.ini` —
  which the game never reads. Writing succeeded, nothing ever arrived, and the
  status line reported success anyway.

  The reason: the tool walked a fixed order — `english` first, then
  `german_(germany)` — and took the first file that existed. Both almost always
  exist, so **English always won**. Which language the game actually reads is in
  `user.cfg` (`g_language`) — a line the tool has always **written** itself, but
  never read.

  Now `g_language` decides. If it is not set, English stays the default — that
  is how Star Citizen starts without it anyway.

  This probably explains why changes to the contract texts did not arrive for
  months. Only "Original" was affected; the **German** and **StarStrings**
  sources carry their own language.


- A button relabelled at runtime went back to its old colour once the mouse had
  passed over it.


- ⭐ **The window no longer fit on a 1920×1080 screen.** With the "Trading"
  group the sidebar needed 1020 pixels, which produced a **minimum height
  larger than the monitor** — Tk then holds that against any attempt to shrink
  the window, it extended past the taskbar and everything below became
  unreachable. Found by **Morkhan (KRT)** on the first day of testing.

  Two changes: the minimum height is now capped to the screen, and the
  **sidebar scrolls** when it does not fit — otherwise the lower tabs would
  simply have been cut off.

- The **diagnostic report** now states window size and minimum size. When the
  above was found the report contained not a single figure about it, although
  those were exactly what mattered.

### Thanks
- **Morkhan (KRT)** for the idea behind this tab, for spotting that the
  window no longer fit the screen, and for the thought that one
  place taking the whole cargo beats the best single price.

## v3.3.5 - 2026-08-30

### Fixed

- ⚠ **Three blueprints could never find each other.** Quotation marks are
  levelled when names are compared — straight, typographic, French. The table
  was missing the **opening** typographic one: `SW16BR1 “Buzzsaw” Repeater`
  became `sw16br1 “buzzsaw' repeater`, closing levelled, opening not.

  Affected are the three `SW16BR…` repeaters. Anyone who had them from another
  source — log, helper program, import — saw them as permanently **missing**, even
  though they were in the inventory.

  Found by comparing a hand-kept list against the catalogue, not through a
  report: nobody suspects a quotation mark. The self-test now runs every common
  quotation mark through the comparison form and requires the same result.

## v3.3.4 - 2026-08-30

### Fixed

- **Blueprints that were once named differently in game are recognised again.**
  The translation occasionally renames items. Anyone who got the blueprint before
  carried the old name in their inventory forever — and the catalogue did not
  know it.

  | In the inventory | In the catalogue today |
  |---|---|
  | `BlackFire Racing Flight Suit` | `Neutrino Racing Flight Suit BlackFire` |
  | `BlueFlame Racing Helmet` | `Neutrino Racing Helmet BlueFlame` |

  Same words, different order, one series name more — a string comparison never
  catches that.

  ⚠ **A match is only made when it is unambiguous:** when **exactly one**
  catalogue entry contains all the words of the old name, and the name has at
  least two words. `Parallax` alone sits inside five entries and therefore stays
  as it is. A wrongly matched blueprint would be worse than one openly listed as
  unknown.

  The existing inventory is corrected on the next start.

  Found in the data of **Morkhan (KRT)** 🙏

## v3.3.3 - 2026-08-30

### Fixed

- ⚠⚠ **The tool was spoiling its own detection.** Anyone with the in-game item
  details switched on — class, size and grade in the item name — had every
  newly unlocked blueprint **stored wrongly** from then on.

  The reason: the game reports a blueprint under the name that currently sits in
  its text file. And since the insertion that is no longer "Balandin" but
  **"Balandin (S3 B Military)"**. That is exactly what got stored. The catalogue
  does not know that name — the blueprint counted as **not owned**, the tick was
  missing from the list, progress stayed too low, and every further find made it
  worse.

  For one reporter it was **twelve** blueprints. It only came to light because
  since v3.3.2 the report says which names the catalogue does not know — the
  list read like an excerpt from the game, only with a suffix.

  **Fixed both ways:** new finds are stored under their catalogue name, and the
  existing inventory is corrected once on the next start. Nothing is lost and
  nobody has to do anything.

  ⚠ The bracket is only removed **when it is the cause**: 39 blueprints are
  named that way themselves ("A03 Sniper Rifle Magazine (15 cap)", "Artimex
  Arms (Modified)"). The rule applies only when the full name is unknown and the
  shortened one is known — so it also covers a suffix that does not exist yet.

  Reported by **Morkhan (KRT)** 🙏

### Thanks

**Morkhan (KRT)** found three things that day, and the last was the heaviest: a
bug that affects every user with the item details switched on, and that drifts
further apart over time. Thank you 🙏

## v3.3.2 - 2026-08-30

### Added

- **The report now also says *which* blueprints the catalogue does not know** —
  not just how many. Up to twelve names, then "… and N more".

  The number alone only says that something does not line up. The names usually
  say why as well: a whole armour set the catalogue does not carry yet, or a
  different spelling. Without them somebody would have to compare the file with
  the catalogue by hand — which makes the line in the report worthless.

## v3.3.1 - 2026-08-30

### Fixed

- ⚠⚠ **The name you typed did not come along.** Enter your name in the problem
  report and you see it in the box right away — but what was sent, copied and
  saved was still the earlier version, so "From: not given".

  The reason: the four buttons worked with the report built when the **page was
  opened**; redrawing only changed the display. Above the box it says "You see
  exactly what you are sending" — then exactly that has to go out. The text now
  comes from the box.

  Reported by **Morkhan (KRT)** 🙏 — *"it's there for me, but apparently not
  when I send it."*

- ⚠ **Two numbers for the same inventory.** The problem report said 315
  blueprints, the blueprint list showed 292 — and both were right: the report
  counts the stored entries, the list walks the catalogue and ticks off what you
  have. A blueprint the catalogue does not know is missing from the second
  number.

  The report now states the difference itself: "315 blueprints · 292 of them in
  the catalogue, 23 unknown". That turns a contradiction into information — and
  the more useful kind.

  Reported by **Morkhan (KRT)** 🙏

### Thanks

**Morkhan (KRT)** found both bugs on release day, with screenshots and a
description that explained the fault straight away. Thank you 🙏

## v3.3.0 - 2026-08-30


### Added

- ⭐⭐ **The workshop — three new pages.** The blueprint used to be where the
  answers stopped: "you have it" or "you are missing it". Now the tool answers
  what comes after that.

  | Page | The question it answers |
  |---|---|
  | **Crafting** | What does this blueprint need — and what comes out? Ingredients, craft time and the stats of the finished item, for **1,597** craftable things |
  | **My stock** | What do I have? Material, amount, quality and location, kept by hand. The recipe then shows what is missing |
  | **Mining** | Where do I get it? Type a resource → where it is found. Type a location → what is found there. **48 locations, 38 ores** |

  **And quality counts.** One slider per ingredient shows what *your* material
  makes of the values — the data carries it for **1,524 of the 1,597**
  blueprints. If you hold quality 900 iron and quality 500 riccite, you see
  exactly what that yields.

- ⭐⭐ **Only things that actually exist in the game can be stored** — resource
  **and** location. The "Add anyway" button is gone.

  The reason is not tidiness: a free text field means somebody can enter slurs,
  religious or political text, take a screenshot and spread it. In the end nobody
  asks who typed it — it stands in this tool.

  | Field | Choice | Source |
  |---|---|---|
  | Resource | **52 names** — 39 minerals, 13 plants | game data |
  | Location | **158 stations, cities and outposts** | UEX Corp |
  | Quality | 0–1000, anything else is rejected | |

  The location stays **optional** — empty is still fine. And if no location list
  has arrived yet (first start without a connection), the field does not block.

- ⭐ **The 13 plants are new** — Flareweed, Heart of the Woods, Sunset Berry,
  Golden Medmon and the rest. The watcher did not know them: they are not listed
  with the minerals but as deposits at the locations. They are hand-harvested and
  can now be stored with a quality.

- ⭐ **Crafting search now finds the ingredient too.** "ric" returned "Lo**ric**a"
  and "Fab**ric**ation" — accidents — and never the 83 blueprints using Riccite.
  And where nothing comes of it, it now says so: **26 of the 52** resources appear
  in no recipe, all plants among them. The search box is therefore labelled
  "Blueprint or resource …" instead of "Search …".

- ⭐ **"Buy or mine?" — the question that follows "you are missing".** Next to
  every missing ingredient it now says what buying it would cost — or that it
  **cannot be bought at all**.

  The finding behind it is the real gain: of the 26 resources used in recipes,
  **seven cannot be bought anywhere** — Aslarite, Lindinium, Ouratite,
  Quantainium, Riccite, Savrilium, Torite. And **five of those are also on the
  dismantle blacklist**: neither purchasable nor recoverable from a dismantled
  item. Those are the real bottlenecks in crafting, and until now nothing said
  so.

  > ⚠ "Cannot be bought" is written exactly that way — never as "0 aUEC".
  > Otherwise somebody hunts a terminal for a bargain that never existed.

  > ⭐ **Goods bought at a terminal are always quality 500** — the base point.
  > An item made from them gets exactly ×1.000 on **every** property. It only
  > gets better with self-mined ore above that. That is why the quality now
  > stands next to the price: without it "buy" reads like an equivalent route
  > that merely costs money instead of time — and it is not.
  >
  > Measured across every recipe in build 4.10.0: **5,025 of 5,219** quality
  > effects have their base point at exactly Q 500.


  Prices come from the [UEX Corp](https://uexcorp.space) API, **at most once a
  day** and in the background. ⚠ They are **not bundled** — the same rule as
  for scmdb. Without a connection the last state stays; with none at all the
  line simply does not appear, and the page looks exactly as before.

  No trade routes, no per-terminal prices, no cargo planning: the watcher
  answers "buy or mine?", not "where do I sell highest?".

- ⭐⭐ **Scan signature — turning the scanner's number into a name.** The mining
  scanner in game shows a value and does not say what is behind it. Type it into
  the mining page and the watcher tells you **which ore** it is and **how many
  rocks** the deposit holds.

  | Input | Meaning |
  |---|---|
  | `8600` | this exact value |
  | `~8600` | ±10 % tolerance |
  | `12000-13000` | anything in between |

  > ⚠ Without the tilde **nothing** is rounded. If you are off, you get "no ore
  > has this signature" rather than a match that sends you to the wrong rock.

  Rarity limits how many rocks a deposit can hold — Quantainium is legendary, so
  at most two. A deposit of three cannot exist, and the tool does not claim one.

- ⭐ **Which refinery gets you the most** — every ore now lists all twenty
  refineries with their bonus, best first, plus the spread. And the spread is no
  rounding error: **Bexalite differs by 18 percentage points** between the best
  and the worst choice, Quartz by 16, Titanium by 15.

  Stations sharing a profile appear on one line (`CRU-L1 +1 others`). Ores where
  it makes no difference say so instead of showing ten zero rows.

- **What dismantling will NOT give back.** Six resources are on CIG's blacklist —
  Lindinium, Quantainium, Riccite, Ouratite, Stileron, Savrilium. Everything else
  returns at half. If a recipe uses one of them it now says so: a part made from
  it is a one-way street.

- **Percentage and range on every quality effect.** `× 0.867` has to be converted
  in your head — `−13.28 %` now stands next to it. And below it, what is
  achievable at all: `Q 0–1000 · ×1.2–0.8 · base 500`. Without that a factor does
  not tell you whether there is much left to gain.

- **Star Citizen Fan Content** — the official "Made by the Community" badge from
  the Fankit is now in the readme, and the full notice per the Fankit Agreement
  is also **inside the program** under "Thanks & Licenses". People who use a tool
  rarely read its readme.

- **One quality slider per material instead of one for all.** There used to be
  a single slider giving every ingredient the same quality — a situation you
  practically never have. Each material now has its own, starting at your
  actual stock value.

  That makes the real question askable: "I have 500 Iron — what do I get with
  900, and what does that change about the Riccite value?" A material that
  raises three properties still has just **one** slider; its three rows move
  together.

- **The stock list shows how a material is mined** — hand, vehicle or ship, as
  its own column.

- **The stock list is searchable** — the search box is always there now, not
  only from five entries on.

- **Delete a single entry** while editing it — a red button next to "Save
  change", with a confirmation naming the entry and amount.

- **Crafting filters by material:** "have the material" or "material missing",
  calculated against your stock. With 1597 blueprints that is 19 against 1573 —
  which is what makes the list usable.

  > ⚠ Calculated from **your list**, not your cargo hold. The watcher does not
  > know the latter.

- **A red "Clear stock" button** — with a confirmation, so nobody loses their
  stock by accident. The question names **how many entries** will go. Your
  stock is handwork that exists nowhere else, and the export button sits right
  next to it.

- ⭐ **Search by contract.** "Retake" used to find nothing although six
  blueprints come from contracts with that word. The search now also covers
  **contract name, faction and contract type** — "nine tails" finds three
  blueprints, "headhunters" 141.

  Above the results an overview answers the actual question: **what does this
  quest hold?** For "retake" that is `Retake Platforms From Nine Tails — 3
  blueprints` and `Need multiple CFP outposts retaken — 3 blueprints`.

  > **And the contracts are clickable.** One click narrows the list to that
  > contract's blueprints only; clicking it again releases the filter.

- ⭐⭐ **Two levels instead of one long list — category and subtype.** The type
  dropdown had thirty entries: "Armour (arms)", "Armour (legs)", "Helmet",
  "Backpack", "Clothing (jacket)" … Assembling a full set of armour meant
  hunting through all of them.

  There are now **seven groups** — ship weapons, ship modules, ship tools, FPS
  weapons, gear, armour, clothing — each with its own subtypes: ship weapons
  split into laser cannon (22), laser repeater (15), ballistic cannon (13),
  ballistic gatling (9), scattergun (6) and the rest; armour into helmet (84),
  torso (70), arms (69), legs (69), undersuit (11).

  > **What cannot be grouped stays on its own** — docking collars and the other
  > one-offs do not vanish into a catch-all.

  **Blueprint list and crafting share one grouping** — same blueprints, so the same way to search.

- **The subtype field now says that it is one**: instead of "All subtypes" it
  reads "12 subtypes — refine here" whenever there is something to pick.

- **Your own watches can be removed** — every row has an ×.

- ⚠ **When a watched item becomes available, you now see it.** The "watching"
  filter only checked clicked names — a match on a search pattern stayed
  invisible, so you watched something and were never told it had arrived. It
  now shows as an ordinary row with its info icon, drop-off and reputation.

- **The watcher now shows which contracts are running** — and keeps them across
  a restart. Until now an accepted contract was only a line in the log view;
  restarting the watcher lost it.

  This works because Star Citizen writes not just the acceptance to its log but
  every ending too. Across the logs of a single machine: 701 acceptances, 303
  completions, 112 withdrawals, 57 failures — each with the same mission id.
  The watcher walks the running log once and keeps score: accepted with no
  ending after it means still open.

  > **Finished ones disappear.** Someone running ten contracts in an evening
  > should not have to look at ten dead lines. Completion, withdrawal and
  > failure remove the contract from the display, immediately and while
  > running.

  **Shared** contracts count as well: if someone in your group passes one to
  you, you see just as clearly whether it holds blueprints for you.

  Two things the log cannot know, so they are not claimed: restarting the
  **game** starts a fresh log, and nothing is asserted about what ran before.
  And if a contract is lost to a bug, the game says nothing — for exactly that
  case every line can be dismissed with a click on the ×.

### Changed

- **Data now comes from the official SCMDB mirror.** Krovax set up a public
  repository for exactly this purpose
  ([KrovaxCode/SCMDB_DATA](https://github.com/KrovaxCode/SCMDB_DATA)) — "for
  programmatic consumers". That is steadier than going through the website,
  which sits behind bot protection. **scmdb.net stays as a fallback** should the
  mirror ever be unavailable. Thanks to Krovax 🙏
- **"Progress" is now "Blueprint progress".** With the new pages the old name
  would have been ambiguous.

### Fixed

- ⚠⚠ **Clicking "read the old logs again" brought back the full setup wizard on
  the next start** — on a tool that had been set up for weeks. And closing that
  wizard left you with nothing at all: the program quit **silently**, no overlay,
  no message, not a line in the problem report.

  Two mistakes in a chain:

  | | |
  |---|---|
  | How "first start" was detected | by the missing **read position** (`logstand.json`) — the very file that button deletes on purpose |
  | What cancelling did | quit the program, **always** — even with the setup complete |

  The tool now records a completed setup itself, and cancelling only quits on a
  **genuine** first start. Someone who dismisses the wizard wants to keep
  working, not to stop.

- ⚠⚠ **"Buy me a coffee" and "Discord" did nothing at all.** Both buttons at the
  bottom left said "opening", and then nothing ever happened — not even a line
  in the problem report.

  The cause sits in the Linux build: inside the AppImage the library paths point
  into our own unpacked bundle. Any system program started from there loads our
  libraries instead of its own and dies immediately. Python's `webbrowser`
  reports success anyway — it only checks that it **started** something, not
  that it survived.

  Half the links in the program already had the countermeasure, the other half
  did not. They all go through one place now: clean environment, `xdg-open`
  first, `webbrowser` only as a fallback — and if it really fails, the address
  appears in the status line instead of the button staying silent. The self-test
  no longer lets a direct `webbrowser` call through.

- ⚠⚠ **`SC_BP_NO_NET=1` did not switch off everything it promised.** The
  catalogue, prices, storage locations, server status and the update check
  honoured it — the **translation sources** and the **contract data** did not.
  Anyone setting that switch does not want half an assurance. Every fetch now
  honours it; the one exception remains the problem report, which only goes out
  on a button press anyway. The self-test no longer lets a module with network
  access pass that does not know the switch.

  The README also names **every** connection individually now, with how often
  it happens — it used to say "two things", and there are five.

- ⚠ **The numbers in the README were a patch old** — "655 of 722 blueprints"
  instead of the actual **670 of 738**. Numbers like that go stale with every
  game patch without anything noticing; the self-test now compares them against
  the real data.

- ⚠ **"Reset inventory" sat under "Report a problem" — nobody looks for it
  there.** It now sits at the end of the **Blueprint inventory** page, right
  below "Read the logs again". Side by side, the difference that matters also
  becomes visible: reading again **adds** what is missing. Resetting **throws
  away** and rebuilds from the logs.

- ⚠ **In a recipe you could no longer tell which range belonged to which
  value.** The lines "Q 0–1000 · ×0.9–1.1" piled up under the last value
  instead of sitting under their own — with three materials that meant three
  near-identical lines with no visible link to anything.

- ⚠ **Backticks showed up in the middle of on-screen text** — "`8600` for an
  exact match" instead of "8600". They come from the markup in the text file;
  Tk simply displays them. Affected were the scanner-reading help text and
  paragraphs under "What's new". The interface check now also trips on
  backticks, not just on asterisks.

- ⚠⚠ **The startup trace in the diagnostic report had become useless.** Instead
  of the startup steps it showed the same line twelve times, "Liste: zeichnen
  beginnt" — and that section is the only thing left after a hard crash: its
  last line says how far the program got.

  Two causes, both fixed:

  | What | Before | Now |
  |---|---|---|
  | Splitting startup ↔ usage | anything not starting with "Seite " counted as a startup step | split at the line that ends the startup |
  | Repetitions | every line on its own | summarised as "(12×)" |

  The old way was a list of prefixes — it broke the moment a new trace entry was
  added anywhere in the program. The new one cannot: whatever happens after
  startup is necessarily behind the boundary line.

- ⚠ **No contract at all was recognised in Swiss German.** The `live-CH`
  edition writes "**Uftrag** angenommen", "Uftrag abgschlosse", "Uftrag
  fehlgschlage" — without the "A". Read straight from the source, not guessed.
  Without those entries the watcher stayed silent there: no message, no skipped
  file, simply no contracts.

- ⚠⚠ **The percentages were cut off** — "× 1.047  +4.(" instead of "+4.70 %".
  The label had a fixed width of nine characters; when the percentage was added,
  Tk truncated it silently. Percentage now has its own column, and the self-test
  measures **every** label in a recipe against the width it gets.

- ⚠ **Same material, same quality, same location is now added up** instead of
  becoming a second row. Adding after every mining run otherwise left ten rows of
  the same pile within a week.

- ⚠ **"Remove" in the stock table was cut off** ("move"). It was packed after the
  columns and only got the leftovers.

- ⚠ **An open dropdown stayed put when switching pages** — opened in Crafting,
  then a click on "My stock", and the list kept floating above the new page. It
  now listens for its field being hidden.

- ⚠ **The scrollbar was practically invisible** — contrast **1.6 : 1** on an open
  list. Now 2.9 : 1 there, 3.6 : 1 on a page, plus a visible track and 10 instead
  of 8 pixels. Applies to every scroll area.

- ⚠ **Dropdown fields were as wide as their longest entry.** Among the 64
  manufacturers stands "Musashi Industrial & Starflight Concern" — the field grew
  to 314 pixels and the fourth filter no longer fitted the row. Now capped; the
  open list stays full width.

- ⚠ **The window left the monitor at large font sizes.** With two stacked
  monitors it ran into the second one. It now stays on its monitor unless you drag
  it. **"Very large" has been removed** as a font size — that step made the window
  taller than a screen.

- ⚠ **The stock amount could not be edited the way people do it.** When editing,
  the amount is already in the field; to add three you append `+3` and end up with
  `1.04+3` — which was rejected. Both work now and give the same result. Next to
  the field it shows what comes out while you type: "makes 4.04 SCU".

- ⚠ **The name suggestion sat 557 pixels below the input field**, down by the
  buttons. Now 15 pixels next to it — both measured.

- ⚠⚠ **In the stock list the amount could not be edited the way people do it.**
  When editing, the current amount is already in the field — to add three you
  append `+3` and end up with `1.04+3`. That was rejected ("enter an amount,
  for example 12.5") because only a **leading** sign counted.

  **Both** now work, and both give the same result: `+3` and `1.04+3` each turn
  1.04 into 4.04. Nobody has to know which form is meant.

- ⚠ **The hint about it was a punishment.** "Overwrite the amount — or type +5
  or -2 to add or subtract" described a mechanism in accountant's language
  without saying where the signs belong.

  The real explanation is no longer text: **next to the field it now shows what
  comes out** while you type — "makes 4.04 SCU", "makes 0 — the entry will be
  removed", "more than you have (1.04 SCU)". The hint shrank to one line with
  an example.

- ⚠ **The name suggestion sat 557 pixels below the input field** — down by the
  buttons while you type at the top. A suggestion you have to hunt for is not
  one. It now stands right next to the field (15 pixels); both measured.

- ⚠⚠ **The entire quality block had vanished** — sliders, effects, even the
  value behind "craft time". Affected rc37 and rc38.

  Cause: while adding the dismantle blacklist a variable was named `_dauer` and
  thereby shadowed the **function** of the same name in that file. A few lines
  later `_dauer(stufe['zeit'])` raised `TypeError: 'int' object is not
  callable`, aborting the build mid-recipe: everything from the craft time
  onwards was simply missing.

  > ⚠ The self-test missed it because it **built** the page but never
  > **expanded** a recipe row — which is where that code runs. It now does, and
  > additionally checks that no local name shadows a function of the same file.
  > Measured against the shipped rc38: both checks fire there, at exactly the
  > right line.

- ⚠ **Swiss German went unrecognised.** There is a separate variant of the
  German translation (`live-CH`) that says "**Bauplan überchoo**" instead of
  "Bauplan erhalten". Without the entry the watcher found **zero blueprints in
  silence** there — no error, no skipped file, just nothing.

  Only affects the fallback: a readable `global.ini` always wins. For a vanilla
  English install, whose text file sits inside `Data.p4k`, that list is all
  there is.

- ⚠ **A reordered translation would have blinded the watcher silently.** Only
  the part **before** the placeholder was taken from the game's text file. For
  "Received Blueprint: %s" that is right. Were CIG ever to reorder it — "%s has
  arrived" — nothing would stand in front, and detection would fall back to the
  bundled list, which then no longer fits. Again without any hint.

  No language phrases it that way today; the branch costs nothing and covers the
  day it happens.

  > ⚠ This is the path every blueprint find runs on. The self-test therefore
  > first proves that without a reordered phrasing the search pattern is
  > **character-identical** to the old one — measured, not claimed.

  Both findings come from the blueprint reader of the **KRT Basetool**
  (GPL-3.0), which reads the same `Game.log`. Thanks for that!

- ⚠⚠ **The ingredient list lied for more than one unit.** Typing 10 into the
  quantity box still showed the requirement for a single unit — "1.16 SCU" and
  "missing 1.16" while 11.6 were needed. The deduction was right, only the
  display was not. It now recalculates as you type and shows where the figure
  comes from: `11.6 SCU (1.16 × 10)`.

- ⚠⚠ **If material is short, NOTHING is deducted any more.** Previously it took
  what it could and reported the rest. Clicking with "quantity 10" while having
  material for three left you with an emptied stock and none of the ten items.

  If an ingredient is missing the item was never craftable — the click was a
  slip or a typo. The **shortfall** is now reported, not just the name, and the
  quantity you typed stays so you can correct it. (Stock could never go
  negative, but "swept to zero" is nearly as bad.)

- ⚠⚠ **Good values were shown in the warning colour.** The display coloured by
  the bare number: green from `× 1.000` up, gold below. For **852 of the 6524**
  quality effects in build 4.10.0 that is exactly backwards — there better
  quality lowers the number, and that is the improvement:

  | Property | Cases |
  |---|---|
  | Recoil Smoothness / Handling / Kick | 245 each |
  | Quantum Fuel Burn | 114 |
  | Damage Mitigation | 3 |

  On the FS-9 LMG the best possible recoil (`× 0.800`) sat in the warning
  colour and the worst (`× 1.200`) in green. The direction is now read **from
  the game data itself** rather than guessed from property names, so it holds
  even where the same property runs both ways. Rows where lower is better now
  say so.

  Cross-check: at quality 0 every value is now gold, at quality 1000 every
  value is green.

- ⚠ **"Power Pips" are not multipliers.** They appeared as `× -1.000` — a
  factor that cannot exist. They are in fact counts from **−3 to +3** in fixed
  quality bands, and they affect every power plant (598 of 6524 effects). They
  now read `-1` and `+3`, with sign. Detected by the value, not the name: a
  multiplier is always above zero.

- ⚠⚠ **The open dropdown lists could not be scrolled** — turning the wheel left
  the list where it was and moved the **page behind it** instead. As the field
  slid away, the list closed. The lower entries were therefore **unreachable**:
  everything past "microTech" among the 48 mining locations, everything past
  "Greycat Industrial" among the manufacturers.

  Cause: the mouse wheel is handled in one place for the whole program and finds
  its scroll area by walking up the parent chain from whatever sits under the
  pointer. The open list is a window of its own, but its parent is the dropdown
  field — which sits inside the scrollable page. So the chain walked out of the
  list and into the page behind it.

  The wheel is now caught at the list window itself and stops there; the page
  never sees it. Measured: against the old build the page moves by 10.3%, against
  the new one by 0.0%, and the list scrolls through to the last entry. Scrolling
  **next to** the list still closes it.

- ⚠ **The open list was too long.** It reached from the field to well below the
  window edge, and was clipped at the screen edge when the window sat low. Until
  now it was only limited by available *space* — which is vast on a large display.

  It now shows at most **15 rows**, anything beyond scrolls. That also makes the
  scrollbar visible, so you can tell there is more. For the 48 mining locations
  that is 497 pixels instead of 1090.

  On top of that a hard ceiling: a dropdown never grows taller than the
  **smallest possible** window (760 pixels). Otherwise enlarging the window
  would produce a list that no longer fits once you shrink it again.

- ⚠ **A completed contract kept showing as "accepted".** Reported on
  2026-08-30 for "Retake Platforms From Nine Tails": accepted in game at 01:18,
  completed at 01:59 — and when the watcher started at 02:22 it announced it as
  freshly accepted.

  Two faults propping each other up:

  1. At startup the watcher reads `Game.log` once, only to learn where it left
     off. In doing so it also collects every contract event. If nothing new had
     been written by the next pass, that collection was **not cleared** — it was
     evaluated a second time.
  2. The evaluation took *all* endings first and *all* acceptances second. In a
     section containing both, the ending therefore hit nothing and the acceptance
     put the contract back afterwards.

  Point 2 hits anyone starting the watcher while the game is already running:
  the first section then catches up on everything since the last run.

  The lists are now cleared before every read, and the events are walked **in log
  order**. Whatever is open at the end is shown. Cancelling a contract and taking
  it again straight away still shows it.

- ⚠ **The contract row in the list could not be dismissed.** The red marker only
  existed in the contract bar, not on the row below it — there was no way to get
  rid of the message.

  The row now belongs to its contract: it carries the same red marker, disappears
  by itself once the game reports the end, and can be dismissed by hand.

- ⚠ **The overlay always started at its smallest size**, however large you had
  dragged it. The size was saved — it was overwritten immediately.

  The cause was the minimum-width check from rc10: shortly after startup Tk
  reports width **1** for a window that is not shown yet, so the comparison
  always matched and the overlay was set to the minimum. It now only acts once
  the window is actually up. Verified: 900×400 stays 900×400, and a window
  remembered too narrow is still widened.

- ⚠ **In the stock list the search box lost the cursor after every keystroke.**
  The field was built **inside** the redraw routine, which clears the whole list
  area on every change — so each typed character destroyed the field itself. It
  is now created once, outside. Anything that can hold a cursor belongs outside
  the redraw.

- ⚠⚠ **"Report a problem" could not be opened without internet** — the window
  froze until a network timeout expired. Precisely the page you need when
  something is wrong. The diagnostic report asked scmdb.net for the current game
  version while being built, on the main thread. It now shows the **stored**
  catalogue version. Measured: **6.1 seconds down to 0.1**.

- ⚠⚠ **The server status page could crash the window** with no internet. The
  fetch runs in the background and calls back into the window; switching pages
  or closing the window meanwhile crashed in a thread where no error hook
  catches it. Every callback is now guarded.

- **Without a connection the status page says so** instead of "nothing fetched
  yet, click Check now" — advice that leads nowhere offline.

- **The dropdown no longer runs off screen.** It limited itself to the display
  but not to the window; with 38 materials and the window low on screen it was
  cut off. It is now at most as tall as the window and scrolls.

- ⚠ **The overlay's resize grip was missing entirely.** It hung on the
  blueprint list — fine while the list got the rest of the window. Since the
  active-contracts bar sits above it, the list can end up **shorter than the
  grip itself**. It now hangs on the window and is present at any height —
  checked at 190, 130 and 110 pixels — while still disappearing when collapsed.

- **The dismiss control on a contract line is now a crossed-out circle**, red
  and clearly larger. A cross means "close the window" everywhere else in the
  program; removing a single line is a different thing.

- ⚠⚠ **The overlay said 405 blueprints, the progress page 382 of 738.** Two
  numbers for the same thing, and neither explained the other.

  The cause was the catalogue on disk: written months ago, when magazines were
  still keyed as `FS-9 Magazine (75 cap)`. The inventory has long used
  `FS-9 Magazine (75)` — matching the quantity wording came later. **23
  magazines and batteries** counted as missing everywhere although they were
  owned.

  Catalogue keys are now rebuilt from the name on load. If everything already
  matches, nothing is touched.

- ⚠ **The open dropdown stayed put while scrolling.** It floats as its own
  window above the page, so scrolling the list underneath left it lying across
  unrelated rows. No focus change happens there, and focus was all it watched.

  It now also closes on **scrolling**, on **moving or resizing the window**, and
  on **Esc**. Scrolling inside the list itself still works.

- ⚠⚠ **"Nothing found" as soon as a category was selected** — now really fixed.
  The filter was right, but **a second place** discarded whole groups in
  advance, comparing catalogue type against the new top-level category. That
  never matches, so every group fell out. The shortcut is gone; the check now
  happens in exactly one place.

- ⭐ **The watcher now notices such cases itself.** If the dropdown says
  "Ship modules (157)" and the list stays empty, that is a contradiction — one
  number comes from the catalogue, the other from the filter. It is written to
  the error log and appears in the diagnostic report, instead of someone having
  to send a screenshot.

- **Mining lists materials first.** It used to show the 48 locations by
  default, but you arrive asking "where do I find titanium?", not "where am I?".

- ⚠⚠ **"Nothing found" as soon as a category was selected.** The list showed
  `0 of 738` although a category and subtype were chosen. The filter itself was
  right — the **drawing** aborted: rebuilding the dropdowns left the old layout
  callback pointing at destroyed widgets (`TclError: bad window path name`).
  Dead elements are now skipped. Found through the error log that recorded the crash while the screen showed only an empty list.

- ⚠ **The subtype could not be selected on the crafting page.** The check
  "does this subtype belong to the chosen category?" compared against a list of
  **pairs** rather than values, so it never matched and the selection was
  cleared immediately.

- **The button row on "Report a problem" now claims the space it needs**
  instead of wrapping — up to the screen width. Two fixed minimum widths had
  failed: how wide a button really gets is only known once it is drawn, and
  that differs per system.

- ⚠⚠ **Watch patterns matched inside words — and reported the wrong item.**
  The pattern `arden backpack` matched *W**arden** Backpack Purgatory Camo*:
  the watcher announced a piece of armour as available that has nothing to do
  with the one being watched.

  Patterns now match at **word boundaries** only — no letter or digit directly
  before or after. Hyphens and spaces count as boundaries, so `abc-mk4 legs
  grey` still matches.

  > **Why this matters here:** a squadron armour set means exactly one item per
  > slot. The colours were tested for months for camouflage; an "almost right"
  > piece is worthless.

  Found while proof-reading the stored watches.

- ⚠ **On "Report a problem" the five buttons stacked vertically.** The window's
  minimum width was 1100 px while the button row needs 869 px in German plus
  sidebar and margins. It is now 1160 px.

- **The armour role filter is gone again** — nobody searches by it.

- ⭐ **Filter by subtype — you can finally tell the weapons apart.** The
  blueprint list lumped all ship weapons together. There is now an extra
  dropdown: for ship weapons **Ballistic (32) · Laser (40) · Distortion (6) ·
  Neutron (6) · Tachyon (3)**, for armour the **roles** (combat, engineer,
  hunter, stealth, miner …).

  > **It only appears when there is something to choose.** Coolers would offer
  > sizes only, and those have their own field.

  This works by joining two sources: the catalogue knows the armour body parts,
  the recipe data knows the weapon type. Joined by name — **738 of 738**
  blueprints match.

- ⭐ **Crafting now has the same filters**: type, subtype or armour role,
  manufacturer, and "blueprint owned / missing". It previously had a search box
  only, and without knowing what to search for you paged through 1597 rows.

- **Mining gets dropdowns** for material and location — 38 and 48 entries you
  previously had to know by heart in order to type them.

  > All three pages use the same controls as the blueprint list: the way you
  > operate this tool should not change from page to page.

- ⚠ **"You are not watching anything" while nine watches were stored.** The
  watchlist holds two kinds: blueprints clicked in the catalogue — and your own
  watches with search patterns. The view showed only the first kind while the
  diagnostic report counted both. Your own watches now appear at the top of the
  view with their patterns.

- **Crafting takes a quantity.** Building ten in a row meant ten clicks — and on
  the eleventh the stock was wrong without anyone noticing. There is now a field
  next to the button: enter the number, click once, done. It resets to 1
  afterwards so the next click does not quietly deduct ten again.

- **The stock list can be exported and loaded back.** As a backup (`.json`),
  which loads again here, or as a spreadsheet (`.csv`) for reading and sharing.

  > Your stock is handwork that exists nowhere else: no log, no data source,
  > only what you typed. Without an export it is gone at the next machine.

- **The "Inventory" tab is now "Blueprint inventory".** With "My stock" next to
  it, one of the two names had to say which is which.

- **Two new pages: "Crafting" and "Mining".** They answer the question that
  comes after the blueprint — *what do I need, and where do I get it?*

  **Crafting** lists all **1,597** craftable items. One click shows the
  ingredients with amounts and the craft time. And because the watcher knows
  your collection, every row says whether you have the blueprint — 403 ticks out
  of 404 blueprints.

  > **Two** rows show a `?` instead of a tick. Three names cover several
  > different items ("BroadSpec" exists in S02 and S03, "Main Powerplant" for
  > Idris and Reclaimer). Your collection only knows the name, not the variant —
  > so we claim nothing.

  **Mining** answers both directions in one search: type a resource and you get
  its locations (Iron: 27). Type a location and you get everything found there
  (Daymar: 14 ores). Each entry says whether it is FPS, vehicle or ship mining.

  **The two are linked:** in a recipe every resource is clickable and jumps
  straight to its locations.

  ⚠ **What the watcher does not say: whether you can craft it.** It knows your
  blueprints, not your cargo hold. "Needs 0.3 SCU Iron" — yes. "You can build
  this now" — never.

  For probabilities and the refinery comparison **scmdb.net** remains the better
  place; the page links there.

- **My stock — and what your material quality makes of the product.**
  Suggested by **Horthy (KRT)** 🙏

  You enter what resources you have: **material, amount, quality, location**.
  Every ingredient in a recipe then shows whether it is there or how much is
  missing — and a button **"Crafting this now"** subtracts the ingredients, so
  you do not have to do the arithmetic.

  **And quality genuinely matters.** The recipes carry how strongly it changes
  the values of the finished item — for **1,524 of the 1,597 blueprints**. So
  the recipe shows what *your* material would produce:

  ```
  With your material
     Damage Mitigation    × 1.044     Ouratite · Q 720
     Min Temp             × 1.088     Aslarite · Q 800
  ```

  If material is on hand but below the required quality, it says so — otherwise
  you would read "missing 0.3" while 12 SCU sit in your stock.

  **When adding, the watcher suggests the materials that actually exist** — 26
  of them, from the recipes. Type "Aslerite" and you are offered "Aslarite",
  instead of silently never getting a match.

  **The stock is a sortable table**: column headers for material, amount,
  quality and location sort on click, and from six entries on a filter appears.
  Two entries of the same material in different places stay cleanly apart.

  **The recipe shows what you already have** — not just what is missing: "have
  0.02 of 0.09 · missing 0.07". Otherwise you set off to fetch 0.09 when 0.07
  would do.

  **And you can try out a quality.** A slider from 0 to 1000 shows what better
  or worse ore would yield — the same question you would otherwise ask by hand
  on scmdb.net, only with your stock as the starting point.

  ⚠ **The stock is kept by hand**, because the game gives nothing away: 17 MB of
  logs contain not one word about resources or crafting. That is why the watcher
  never says "you cannot build this", only "you are missing Iron". A stock that
  lags two entries behind must not become a liar.

- **Your name in the bug report.** On the "Report a problem" page you can enter
  a name that appears at the top of the report, so follow-up questions can be
  matched to you. **Optional** — empty stays empty, and nothing is ever
  pre-filled.

- ⚠ **With many sources for one blueprint you could not scroll to the bottom.**
  Expanding the origins — the "Hart Scraper Module" has twelve — left the lower
  entries out of view and out of reach.

  > Cause: the scroll length is built from **estimated** row heights. That holds
  > while every row is the same height; an expanded blueprint is several times
  > taller, and the estimate knew nothing about it.

  The list now re-measures whenever a built section differs from the estimate,
  shifts the following ones and extends the scroll area. It does this by itself
  rather than relying on someone remembering it at each click site.

- ⚠ **The reset control in the blueprint list could not be found.** It existed —
  as a small grey underlined text at the bottom right, next to the result count.
  It was missed entirely and filters were cleared by hand instead. What you
  cannot find is not there.

  It now sits **at the top**, in the row with "all / owned / new in game", far
  right and set apart, as a framed button with an ×. It still appears only when
  something is actually narrowed down — and now clears **everything**: the
  dropdowns, the search box and the state selection.

- **The blueprint list starts without filters.** Setting "docking collar, size 2,
  grade A" and returning to the tab later showed "Nothing found" — easily
  mistaken for an empty inventory. Filters and search box are cleared on
  reopening.

- ⚠ **"With your material" was shown even when none of it was in stock.** The
  line on the right said "you are missing 1.2", yet a factor was calculated
  below — from the slider default, not from your material. Anyone reading that
  takes the factor for their own result. The heading now says what it shows:
  "What quality 500 would give", whenever a value is being tried or the stock
  holds nothing.

- **The search fields on Crafting and Mining kept their contents.** Searching
  for "titan" and returning to the tab later still showed only titanium — easily
  mistaken for the whole list. They are empty again on reopening.

  > Cause: a page is built **once** and only shown and hidden after that.
  > Anything that should be fresh has to register for it.

- **Both search fields have a × to clear them**, shown only when something is in.

- ⚠ **Buttons cut off their own labels** — one read "e change" instead of "Save
  change", and in the overlay the contract line ended mid-word. That is not
  cosmetic: someone reading half a word goes looking for a bug that does not
  exist.

  Cause: the surface was sized with `measure()` but drawn with whatever font the
  system provides — and under **Wayland** that is only settled once the window
  is shown. Every button now measures itself three times: when built, when first
  shown, and once when idle. If it grows, its frame grows with it. Applies to
  all buttons including filter rows.

- ⚠ **The overlay could be dragged narrower than its own icon bar**, hiding the
  bell and the icons on the right — at 290 px not one of them was visible. It
  now has a minimum width derived from that bar (measured: 520 px for the title
  and ten icons), and a too-small saved size is raised on startup.

  > The first attempt did nothing because it asked the bar for its requested
  > width — but that bar runs with `pack_propagate(False)`, deliberately not
  > passing on its children's size, and reported **1 pixel**. The elements are
  > now added up individually.

 

- **The contract line in the overlay wraps instead of being cut off.**

- ⚠ **An open window would not come to the front under Wayland.** Clicking the
  overlay appeared to do nothing and only restarting helped. Under Wayland a
  window may not raise itself; what the compositor does accept is a window that
  **re-registers** itself, and that is what now happens — only under Wayland,
  and only when the window really is covered. Keyboard focus stays with the game.

- ⚠ **Buttons cut off their own labels.** One button read "e change" instead of
  "Save change". Cause: the surface was sized with `measure()` but drawn with
  whatever font the system actually provides — where those differ, the text
  runs past the edge and is clipped on both sides. Every button now measures
  itself after its text is set. This affected all buttons, not just one.
 

- ⚠ **Stock entries could not be corrected.** After a typo or after handing
  material to someone else, the only option was to delete the entry and retype
  it — which easily created a second name for the same material. Now **clicking
  a row** opens it in the fields above: change amount, quality and storage
  location, save, done.

  > **Add and subtract instead of doing the maths.** With an entry open you can
  > type `+5` or `-2` to add or remove. Handed everything over? Type the full
  > amount with a minus and the entry disappears. You cannot subtract more than
  > you have; the available amount is shown instead.

- ⚠ **A typo in a material name quietly broke your stock.** The suggestions
  could be ignored: enter `Aslerite` and the list looked right — but no recipe
  found the stock, and nobody learned why. Names are now **matched**: case,
  the mining spelling with brackets (`Aslarite (Raw)`), `Aluminium` versus
  `Aluminum` and a close typo are pulled onto the correct name and reported. A
  completely unknown name is **queried** rather than stored — with an "Add
  anyway" button for the case where you really do have something no recipe
  lists.

- **The location field said "Location".** That belongs to mining. This is where
  your material **sits**, so it now says "Storage location" — and stays
  optional, since not everyone uses several places. **Amount and quality are
  required:** without quality the watcher cannot work out what your material
  does to the finished item, which is the whole point of the stock list.

- **Comma and full stop both work for amounts.** Some type `12.5`, others
  `12,5`. The comma used to raise an error.

- **Clicking the overlay now really brings an open window to the front.** It
  used to stay behind the game, and the click seemed to do nothing. Cause:
  `lift()` alone is ignored under **Wayland** — a window may not raise itself
  there. Now "always on top" is set briefly and switched off again, which the
  compositor accepts. A **minimised** window is restored too; it used to stay
  collapsed. Affects the blueprint list, settings and "What's new".

  > **Your game keeps the keyboard.** The window comes forward but does not
  > grab input focus — if you are flying, you keep flying. Click into the
  > window when you want to type in it. Only at startup does it take focus,
  > because you started it yourself.

- ⚠ **The quality slider stuttered because 4 MB were read from disk on every
  mouse move.** The recipe file was re-read on **every** access — 22 ms per
  call, and the slider fires on every pixel. That came to over 600 ms of
  computing per second. The data now stays in memory and is only re-read when
  the file actually changes: **0.33 ms instead of 21.9 ms**. On top of that,
  dragging now only relabels the values instead of rebuilding them, which took
  care of the remaining flicker.

- ⚠ **The new data never arrived for anyone who already had a catalogue.**
  The fetch stopped as soon as the blueprint catalogue was current — which it is
  for every existing user. Crafting, Mining and Stock would have stayed empty
  until the next Star Citizen patch. Both fetches are now **always** checked;
  they carry their own "already current?" test and load nothing twice.
- **The quality scale was shown wrongly.** In the stock the field read
  "Quality %" and values appeared as "720 %". The recipes work with **0 to
  1000**. Anyone reading "72" in game and entering that would have got wrong
  results throughout — their ore would count as unusable when it is good.

- **"Network error" where the site had simply refused the request.** A 403 is a
  refusal, not a loose cable: the tool now says so plainly, keeps working with
  the data it already has — and no longer retries three times (which cost six
  seconds for nothing).

### Thanks

The idea for the resource stock came from **Horthy (KRT)** — and out of it grew the quality calculation that now shows what your own material makes of a blueprint. Thank you 🙏

And **Krovax** (SCMDB), who set up a public data mirror on request so tools like this one have a dependable source.

## v3.2.1 - 2026-08-29

### Fixed

- **Other tools are no longer written over.** Several programs mark blueprint
  contracts in the game and use the same `[BP]` mark: this one,
  **MrKraken's StarStrings** and others. Until now the watcher did not tell its own marks from anyone else's.
  All counted against the real 29 Aug 2026 release:

  - **17** of MrKraken's marks were **deleted** when details were written — and
    because the watcher then remembered the already-trimmed wording as the
    original, they never came back on reset either.
  - **297** more ended up **twice**.
  - **136** item names got their tag twice:
    `[CS1] Spark-G Missile (CS1)`.

  **The new rule is simple: where a mark already stands, no second one is
  added.** And whatever was there before our first insertion belongs to the
  player — it is restored on reset, even when another tool put it there.

  Where another tool's blueprint list already stands in a contract, the
  watcher's own list **replaces** it instead of sitting next to it — with
  **tick boxes**, the comparison against your own blueprints. Take the details
  back out and the other list is there again, character for character.

  If an item name already carries a tag in square brackets, it is left alone.

  **Thanks to MrKraken** for [StarStrings](https://github.com/MrKraken/StarStrings)
  — and sorry for writing over your work. 🙏

- **The watcher reported "details are in the game" where none of its own were.**
  It recognised the injection by the `[BP]` mark and by the blueprint list
  heading — both of which the other two tools write as well. Now only what is
  unique to the watcher counts: the **tick box**.

- **Tick boxes appeared in front of regions and delivery points.** In the game
  you read `[  ] Stanton System - Danger 4-6/10`, as if a region were something
  you could own. Cause: the blueprint blocks are structured with headings, and
  three of them carry lists — `# Blueprints` (4,379 lines), `# Delivery` (323)
  and `# Region` (239). Every one of them got ticked. Now only what sits under
  **Blueprints** gets a box; that removes **838** wrong boxes from a finished
  file. Same in German (`# Baupläne`, `# Abgabe`).

- **Installing a new base clears the original-wording file.** It belonged to the
  old file and would have written back an outdated state. The same note also
  protects the fresh file: the watcher has never written into something just
  installed, so there is nothing of its own to remove there.

### Changed

- **MrKraken is now credited in the readme.** He had long been on the "Thanks &
  Licences" page in the tool, but was missing from the readme.
- **The licence stated for StarStrings is corrected.** It said "CC BY-NC-SA
  4.0". The project states no licence at all — not in the repository, not in its
  readme. Attributing a licence the author never granted is wrong; it now says
  "no licence stated".

## v3.2.0 - 2026-08-29

### Added

- **When you accept a contract, the watcher now tells you whether blueprints are
  part of it — and which of those you are still missing.** Until now you only
  found out once the blueprint arrived. It appears in the list the moment you
  accept:

  ```
  Contract accepted: Retake Platforms From Nine Tails
    →  3 blueprints · you are missing: H4-PBF Ammo Carrier
  ```

  This is deliberately **not** contract management: no list, no tab, no second
  window. Just a line, like a blueprint find. The tool does not take on a second
  job — it answers its own question earlier.

  **If the catalogue does not know the contract, it stays quiet.** A wrong
  promise about blueprints would be worse than no message at all.

  Acceptance is detected through the key `mobiGlas_ui_MissionEvent_Activated`
  from the game's own files rather than through the wording — in German the
  **sub-objectives** are also called "Neuer Auftrag", so wording alone would fire
  at every step. It works the same way if your game runs in English.

### Changed

- **The thanks to testers no longer sit in the readme.** They belong in the
  changelog and on the "Thanks & Licenses" page inside the tool, where they
  remain in full.

## v3.1.0 - 2026-08-29

### Added

- **Caught-up blueprints are now reported, not just added silently.** When the
  watcher finds something in the logs — on startup or at the push of the button
  — it appears in the list, marked *caught up* so it doesn't look like a fresh
  find.

  Up to ten individually; above that it stays with the summary in the status
  bar. The reason for that limit: on the very first start the catch-up goes
  through **every** stored session — on a well-used machine that is over a
  hundred, and nobody wants to dismiss those one by one. Day to day it is zero
  to three, and those are exactly the ones you want to see.

### Fixed

- **The same blueprint counted twice when the game runs in German.** One
  source reads the **English** catalogue and writes
  `Ravager-212 Twin Shotgun Magazine (16 cap)`. Re-reading the logs picks up the
  same crate in whatever language Star Citizen runs in — in German
  `… (16 Schuss)`. To the Watcher those were two different blueprints.

  Measured against a real inventory: **405 shown, 403 actually held.** The bug is
  silent — nothing breaks, the number is simply too high.

  The quantity in brackets is now language-neutral: `(16 Schuss)` and `(16 cap)`
  are the same blueprint. **The number stays** — a 40-round and a 60-round
  magazine are different blueprints and must remain so. Brackets that do not
  start with a digit are untouched, so `Singe Cannon (S2)` keeps its name.

  An inventory already on disk is migrated on the next start: duplicates are
  merged into one entry, and the **older** find wins.

- **"Start with the system" never worked on Linux.** The Watcher wrote the
  AppImage's **temporary mount point** (`/tmp/.mount_SC-BP-ji95vH/…`) into the
  autostart file. That path gets a new random name on every launch, so after a
  reboot the entry pointed nowhere and the Watcher did not come up — with no
  error message, because the file looked perfectly fine.

  The cause was the order in the code: an AppImage also counts as "frozen", so
  that branch won and the real AppImage path was never reached. Now reversed.

  Found on 29 Aug 2026 on a machine where the entry had been dead ever since the
  move to Linux.


- **The floating lock sat seven pixels too far right.** The offset for it came
  from a measurement on a **different screen** (5120×1440 instead of 4096×1152)
  — symbols are 24 px wide there instead of 22, and an offset measured in pixels
  applies to exactly the one screen it was measured on.

  Measured again on the running program: without the offset it sits exactly on
  target. It is back to zero.

## v3.0.3 - 2026-08-28

### Fixed

- **Three places showed the key name instead of the text.** Most visibly on the
  rocket icon: its tooltip literally read `s_sp_start`. It now says what was
  meant — "Launch Star Citizen".

  The other two would have surfaced on the next failed download and in the
  version window.

  The cause is a fallback that hides too well: if the language table does not
  know a key, it returns **the key**. That beats crashing — but the fault stays
  invisible until someone sees it in the running program.

  The self-test now checks this: it collects **every** call with a fixed key
  across the program and matches it against the table. With over 600 entries
  that cannot be done by hand — and it was this check, not a person, that found
  all three.

  Reported by **der Autor** on 2026-08-28.

### Changed

- **It said "check daily for new versions", but checked hourly.** The interval
  has always been one hour; the text beside it said otherwise. It only came up
  once the check actually started repeating.

## v3.0.2 - 2026-08-28

### Fixed

- **A running watcher never learned about a new version.** The notice only
  appeared after a restart — anyone leaving the program running for days never
  saw it.

  It looked **exactly once**, two seconds after startup. The hourly interval in
  the check only limits how often it *may* ask; someone still has to ask. That
  now happens every hour.

  Reported by **der Autor** on 2026-08-28: v3.0.1 was out and the running watcher
  stayed quiet — even though it had already fetched it and had it in its cache.

- **An expected error made the problem report useless.** While downloading,
  progress arrives every second; if the window closes during that, every single
  update fails — caught, but logged each time.

  In one report that filled **50 of 50** slots with the same line, all within
  eight seconds. Every real error had been pushed out. This message is now only
  recorded the first time.

## v3.0.1 - 2026-08-28

### Fixed

> [!important]
> **If the watcher was closed while Star Citizen kept running, that session's
> blueprints were lost** — permanently. If that sounds familiar: press the new
> **Read the logs again** button once and they are back.

- **The running `Game.log` was only read on the very first start.** After that
  it counted as done: live reading resumed at the remembered position, and
  everything before it was unreachable. The file only moves to the backup folder
  on the next game start — until then the blueprint was missing with nothing to
  hint at it.

  Measured: the blueprint sat at byte 11,987,664, the read position at
  12,759,872. It would never have been found.

  The running file is now read in full on every start. That costs a fraction of
  a second — the catch-up goes through every stored log anyway — and duplicates
  cannot happen, the inventory checks every name.

  Reported by **der Autor**, hours after v3.0.0.

- **After a game restart the read position jumped to the end of the file instead
  of the start.** When Star Citizen creates a fresh `Game.log`, it is shorter
  than the remembered position. The comment there correctly says "a new game
  session has run" — but the code set the position to the **end** of the new
  file instead of reading from the beginning. Everything the fresh session had
  already reported was skipped.

### Added

- **A "Read the logs again" button** — in the overlay's title bar and in the
  settings under *Inventory*. It goes through every stored session again,
  including the ones already read, and fills in what is missing.

  It also helps when the game language was not yet detected on the first run:
  the logs were then searched with the wrong wording and still marked as read.

### Changed

- **Two texts that were no longer true.** The lock's hint described it as
  sitting "at the top right of the overlay" — it hasn't since v3.0.0. And the
  settings text still pointed to a second program start as the way back, even
  though the lock exists for exactly that.

## v3.0.0 - 2026-08-28

> [!important]
> **On Windows there is now an installer instead of a single `.exe`.** Updating
> therefore opens an installation window once — that is correct and not foreign
> software. The watcher restarts by itself afterwards. On Linux it stays one
> file: the AppImage.

A year after the first build, the narrow notification bar has grown into a tool
that fully answers „which blueprint do I have, and where do I get the rest?" —
without leaving the game.

### The main points

- **One window with everything in it.** Blueprint list to search and tick off,
  progress by area, settings, server status, „What's new" — instead of scattered
  little windows.
- **Where each blueprint drops.** One click shows the faction, the contract, the
  standing required and the payout — for **655 of 722** blueprints, sorted by
  the easiest route. „I'm missing X" is half the information; „X drops at
  Foxwell from Veteran" is all of it.
- **New in the game.** A filter shows what the current patch brought, and a
  dropdown next to it every earlier patch. Every blueprint carries the game
  version it first appeared in.
- **Details inside the game.** The watcher writes into contract texts **which**
  blueprints a contract hands out — with `[x]` for the ones you already have.
  And on request class, size and grade onto item names, so the tractor beam
  reads „Glacier (Mil/1/A)" rather than just „Glacier".
- **The overlay gets out of the way.** On request it only pops up briefly when a
  blueprint arrives; mouse clicks can be passed through to the game, and a lock
  in the bar brings it back. It can also fold down to just its title bar.
- **Reporting problems without guesswork.** A red button collects system,
  version, game state and the last errors into one report — no names, no paths.
  That is why the bugs in this changelog are described so precisely.
- **German and English, completely.** Switchable in the program. The blueprint
  message in the log is recognised in **any** game language — the watcher works
  out the wording by itself.
- **Windows and Linux from one codebase**, with autostart, self-update and a
  tray icon on both.

### Thanks

Without these three, v3.0.0 would be markedly worse. They tested on their own
machines and described faults well enough to find them:

- **Bomb20** (pr0) — that the tool could not be kept up to date on Linux, plus
  the crash on the very first start and a morning with four finds that would
  otherwise have hit every user.
- **Haldjas** (pr0) — pop-up mode and click-through go back to him; so does the
  way **there and back** for click-through, the installer that failed on the
  running file, and the console windows during updates.
- **Morkhan** — the item details in game, and the find that
  several reward tiers of one contract were overwriting each other in the
  catalogue: **797 blueprints** nobody had ever seen before.

The complete list of every single change is in the `v3.0.0-rc1` to `v3.0.0-rc99`
sections below.

## v3.0.0-rc99 - 2026-08-28

### Fixed

- **The green lock did not sit exactly on the lock in the bar.** A narrow edge
  of the symbol underneath showed on the right — it looked like two locks
  instead of one changing colour.

  The offset was **measured** from a screenshot, not estimated: the upper lock
  sat at x=1068–1091, of the lower one only x=1094–1098 was visible. At 24 px
  wide the lower one therefore starts at 1075 — **7 px further right**. The
  upper one now moves by exactly that.

  ⚠ The value is measured, its **cause is not known**: in a rebuild with the
  same Tk version and the same symbols, the lock sits exactly right without any
  offset. It is therefore a named constant in one place, and applies only to the
  visible state — pop-up mode calculates differently and is left alone.

## v3.0.0-rc98 - 2026-08-28

### Fixed

- **The lock was more opaque than the overlay beneath it.** With transparency
  turned down, passing clicks through showed two locks of different saturation
  on top of each other — the one in the bar showed through, the one above it did
  not.

  A separate window does **not** inherit the main window's transparency; it has
  to be given its own. Both now carry the same value, and it looks like one lock
  changing colour — as intended.

## v3.0.0-rc97 - 2026-08-28

### Fixed

- **On a second screen, the strip and lock jumped to the wrong monitor.** This
  affected pop-up mode: if the overlay sits on a monitor **above** the main
  screen, the green strip and its lock reappeared at the top edge of the main
  monitor.

  A monitor above the main screen works with **negative** Y values — that is a
  valid position, not a broken one. Remembering the position accounted for it;
  displaying it threw it away again: a `max(0, …)` clamped every height below
  zero to the top edge of the main monitor.

  The strip carried that line from the start; the lock inherited it when it
  moved next to the strip in rc94. Both are rid of it.

## v3.0.0-rc96 - 2026-08-28

### Fixed

- **On hiding, the lock took three seconds to return to its place.** When the
  overlay hides itself in pop-up mode, the lock belongs back at the handle
  strip — instead it stayed where the bar had just been.

  It was **exactly** the ten 300 ms retries from rc92. Those are meant for
  startup, where the bar is about to appear: while it is still being drawn, the
  lock waits instead of jumping to a guessed spot. But that waiting also ran
  when the overlay had **deliberately** gone away — waiting for something that
  is not coming.

  Both cases look the same at the button, but not at the window. Measured:

  | Case | Window | Button |
  |---|---|---|
  | startup, still being drawn | 1 | 0 |
  | deliberately hidden | 0 | 0 |

  The window is now asked. If it is gone, the lock moves at once.

  Reported by **Haldjas (pr0)** on 2026-08-28, including the exact separation
  from the six seconds the overlay itself stays up.

## v3.0.0-rc95 - 2026-08-28

### Changed

> [!important]
> **A found blueprint is green from now on — no more yellow „provisional".**
> With an additional tool every find from the `Game.log` was yellow first,
> until that tool confirmed it. That confirmation no longer exists, and neither
> does the yellow waiting.

- **The waiting state is gone, not just the colour.** The yellow dot meant „read
  from the Game.log, waiting for confirmation". Since the `Game.log` is the
  source, that confirmation can never arrive.

  What remained was a state with no way out: with the additional tool you saw
  permanent yellow — without it permanent green, at **exactly the same
  certainty**. Two colours for one statement are not information, they are a
  dead end.

  The whole mechanism went, not just the display: the register of unconfirmed
  rows, the matching of log names to foreign keys, the after-the-fact
  confirming of a row, the word „provisional" — and the yellow dot in the
  documentation, so nobody hunts for a symbol that does not exist.

## v3.0.0-rc94 - 2026-08-28

### Improved

- **In pop-up mode the lock now sits by the handle strip.** It sat at the top
  right corner of the remembered overlay position — correctly calculated, but
  on its own: the strip that shows where the overlay is waiting sits centred,
  with the lock a good two hundred pixels further right, where there is nothing
  to see.

  Two markers for the same thing belong together. It now reads as one: this is
  where the overlay waits, and this is the lock.

  Reported by **Haldjas (pr0)** on 2026-08-28.

## v3.0.0-rc93 - 2026-08-28

### Fixed

- **In pop-up mode the lock floated beside the overlay.** The rc92 fix worked
  for everyone who keeps the overlay visible — in „only on a new blueprint"
  mode the old behaviour remained.

  The reason: there the overlay is **hidden** at startup, before it has ever
  been drawn. That leaves no bar for the lock to align with, and the fallback
  used the position of an invisible window — measured, a never-drawn window
  reports width 1 and position 0. The lock ended up somewhere beside the
  overlay.

  It now hangs off the same remembered position as the handle strip, which in
  pop-up mode already shows where the overlay is waiting — and moves onto the
  bar as soon as the overlay pops up.

  Reported by **Haldjas (pr0)** on 2026-08-28. His problem report settled it:
  without the line `overlay_modus=popup` in it, why this hit him and not others
  would still be guesswork.

## v3.0.0-rc92 - 2026-08-28

### Fixed

- **After a restart the lock sat beside the overlay instead of on it.** Anyone
  who had click-through saved as on saw **two** locks after every start: one in
  the wrong place next to the window, one in the title bar. Only the first
  toggle moved it into place — and the next start began the same thing again.

  The cause is an old `tkinter` trap: the state is applied immediately before
  the window loop starts. The bar is already in the tree by then, but Tk has
  drawn nothing yet — neither „is visible" nor the measurements are true at that
  moment. So the lock went to a guessed position.

  It now **waits instead of guessing**: while the bar is not yet drawn, no lock
  is built at all; it retries until the bar is there. A briefly flashing lock in
  the wrong place would only have been half a fix.

  Reported by **Haldjas (pr0)** on 2026-08-28, with the full steps to reproduce.

## v3.0.0-rc91 - 2026-08-28

### Improved

- **One lock instead of two.** The green lock used to sit in the overlay's
  corner while the title bar still showed an open one — two locks, one of them
  stating the opposite of the truth.

  The green lock now sits **exactly on top of** the one in the title bar: same
  place, same size, same component. To the player it is one lock changing
  colour — closed and green means „clicks go to the game", open and grey means
  „the overlay catches them". You unlock where you locked.

  It remains a **separate window**, and that cannot change: passing clicks
  through applies to the whole window — a button in the bar would be just as
  unreachable as the rest. If the bar is collapsed or the overlay hidden in
  pop-up mode, the lock falls back to its old place in the corner.

## v3.0.0-rc90 - 2026-08-28

### Improved

- **The lock now sits permanently in the overlay's title bar.** Passing clicks
  through to the game was only reachable via Settings → Overlay; getting back
  was comfortable, through the lock that appears while it is active.

  A way there and back belongs in the same place. The title bar therefore
  carries an **open** lock — it means „the overlay catches clicks". One click
  closes it, and from then on the floating lock at the top right takes over, as
  before. No more detour through the settings.

  The button only appears where the system can pass clicks through at all —
  under native Wayland it would do nothing. Should it fail against expectation,
  the setting is rolled back rather than storing an „on" that has no effect.

  Suggested by **Haldjas (pr0)** on 2026-08-28.

## v3.0.0-rc89 - 2026-08-28

### Fixed

- **The dropdown promised more than the list showed.** After the patch-history
  fix it read „4.10.0 (24)" — with three rows below it.

  Two causes, both the same kind of mistake:

  **Two sources for one question.** The dropdown counted the history, the
  filter checks the `seit` stamp in the catalogue. But the number in brackets
  is a promise about how many rows will appear. It now counts the catalogue —
  what is not stamped cannot be shown anyway.

  **And the stamp arrived too late.** It was only caught up during the network
  tick, which runs at some point after startup in its own thread. Measured on
  2026-08-28: window built at 10:44:02, catalogue stamped at 10:44:03 — one
  second too late, and the list stayed wrong until the next opening. The window
  now catches the stamp up itself, **before** it reads the catalogue. This hits
  every user on the first start after a build with new history.

## v3.0.0-rc88 - 2026-08-28

### Fixed

- **The patch filter lost almost the entire patch.** The dropdown read
  „4.10.0 (3)" and the list showed three ship weapons. In truth 4.10.0 brought
  **24** blueprints — the 21 shipped ones had vanished from the view.

  Cause: the program layered its own observed history on top of the shipped
  one. For the same game version, the local one won outright. But what the
  program records itself is only ever the **increase since the last run** —
  here three weapons the source added two days later. Read as a complete patch
  list, that is bound to be wrong.

  Both lists are now **merged** rather than replaced, and the earlier date
  wins. The same applied to two local findings in a row: the second erased the
  first. That is fixed as well.

### Improved

- **The diagnostic report now states the patch history.** A new line below the
  catalogue state: which game versions the history holds, and with how many
  blueprints — for example `4.10.0 (24)`.

  The bug above could hide because the report only showed the catalogue state.
  That was perfectly fine; the history below it was not. Anyone reporting „the
  patch filter shows almost nothing" now has the numbers right there, with no
  need to open a file first.

## v3.0.0-rc87 - 2026-08-28

### Improved

- **Confirmation dialogs now look like the rest of the program.** Three
  places still showed Tk's grey system box: a light panel inside a dark window,
  a foreign font — and narrow and tall, turning a longer sentence into a column.

  It is now a dialog of its own, in the same colours and with the same buttons
  as everywhere else, **wide rather than tall** (620 px), centred over the
  window. Enter means yes, Escape means no.

  Affects: switching the text source · sending a problem report · resetting the
  inventory.

  The requirement behind it: the dialog should carry the program's own design —
  and be wide rather than tall.


- **The "In-game text" page now follows the order you read it in.** The text
  source first — where the base text comes from — then what gets written into
  it: blueprint details first, then the details on the item itself. Previously
  the write switch sat above the source it depends on.

### Fixed

- **Dialogs had German text but English buttons.** Switching the text source
  showed "Einsetzen?" above buttons labelled **Yes** and **No**.

  Those buttons do not come from the program's own language file but from Tk's
  own table — which is incomplete on many Linux systems. Measured on
  2026-08-28: Tk's locale was already set correctly to `de_de`, yet the German
  words were simply missing from the installation. On Windows Tk ships them,
  which is why it never showed up there.

  The program now supplies the words itself, and updates them on a language
  switch instead of setting them once at startup.

## v3.0.0-rc86 - 2026-08-28

### Fixed

- **Asterisks showed up as plain text on the "In-game text" page.** The
  explanation of the text source read "after that the `**entire game**` is in
  that language" — asterisks included.

  The `**bold**` markup in the language file is meant for whoever reads that
  file; a Tk label cannot mix formats and simply displays it. The credits page
  already stripped it, the settings rows did not — the same job in two places,
  one of them forgotten. Both now go through the same function.

  Spotted in a screenshot of rc85. The self-test had missed it: it looked for German text in the English interface, not for
  markup. **It now checks for this too** — and the check was verified by
  putting the bug back in.

## v3.0.0-rc85 - 2026-08-28

### Fixed

- **On Linux, description texts were cut off instead of wrapping — pushing the
  switches out of the window.** Every page with body text next to a control was
  affected: "In-game text", "Inventory", "Report a problem". At small window
  sizes sentences ended mid-word, and the switches on the right could not be
  reached at all.

  The cause sits one level deeper than it looks. The function that ties line
  wrapping to the window width asks the label for its own border size. Depending
  on the build, Tk returns such a measurement as a number, as text, **or as a
  Tcl object** — and on the last one `int()` raises a `TypeError`. Only
  `TclError` and `ValueError` were caught, and a `TypeError` is neither. So the
  error escaped and ended the function **before** it could set the wrap width.
  The text stayed on one long line — exactly the state this function exists to
  prevent.

  Why it surfaced only now: the Tk in the Windows build returns these values as
  numbers, the Tk in the Linux AppImage as Tcl objects. The bug could not occur
  on Windows.

  Spotted during the first Linux test round after updating to rc84 — first by
  the cut-off text, then confirmed in the problem report: **50 out of 50** recorded errors came from this single line.

  Measurements are now read with Tk's own converter, which understands all three
  forms. The same trap was present at two further points in the wrapping code
  and was removed there as well.

- **Uninstalling left the autostart entry behind.** The registry kept pointing
  at a file that no longer existed — Windows tried to start it at every sign-in
  and failed silently.

  The reason: the entry is written in **two** places. The installer creates it
  when you tick "Start with Windows" during setup, and it cleans up exactly that
  case. But turning autostart on **inside the program** writes the same value —
  and the uninstaller knew nothing about it.

  Spotted while cleaning up after a test run. It is the same autostart that made the update fail earlier that morning (code 5) —
  it was only half handled at both ends.

  The uninstaller now always removes the value, no matter who set it. Only that
  one value — autostart entries of other programs are left alone.

## v3.0.0-rc84 - 2026-08-28

### Fixed

- **Updating failed when autostart cut in halfway through.**
  Measured while updating rc75 → rc83: the installer got halfway and then stopped with

      An error occurred while trying to replace the existing file:
      DeleteFile failed; code 5. Access is denied.

  The Windows Restart Manager was **not** at fault — it had done its job. The
  setup log shows the whole chain:

      05:43:47  Shutting down applications using our files. (forced)
      05:43:55  << the watcher is running again — parent process explorer.exe >>
      05:44:17  DeleteFile: The existing file appears to be in use (5).

  Eight seconds after the shutdown, **autostart** brought the program back up.
  Windows processes autostart entries with a delay after `explorer.exe` starts;
  if the shell had restarted shortly before (a crash, a fresh sign-in), that
  delay lands right inside the running installation. The proof is the **parent
  process**: `explorer.exe` — had the watcher restarted itself, something else
  would be there.

  Deleting the running program cannot win that race: the installer closes it
  **once**, and it never sees what comes back afterwards. On its own it only
  retries four times, one second apart.

  The installer now follows up immediately before copying and terminates a
  program that has come back — three times in short succession, so it also
  catches an autostart firing at that very moment. Only on **updates**; a fresh
  installation waits no longer than before.

### Changed

- **A switch that says "off" now actually turns things off.** Both switches on
  the "In-game text" page only stored the setting — the text file was left
  untouched until someone pressed "Write now" under "By hand". Anyone who
  turned the details off, restarted the game and found everything unchanged
  concluded the tool was broken.

  The status box above made it worse: it promised "changes take effect the next
  time you start the game" — precisely what was not true.

  Measured while testing: switch off, status line reported "off", and **1,217**
  details were still sitting in the text file. The same trap caught a second
  switch, even though the note sat right next to it — the bold part gets read,
  the smaller one does not. That
  settled it: a note in the small print is not a fix.

  Flipping a switch now takes effect immediately — off means gone, on means
  there. Nothing is lost: the original wording is remembered and restored
  exactly when the details are removed. If something does remain, the status
  box now says so instead of reporting "nothing is being written".


- **"Launch Star Citizen" no longer appears twice.** The "In-game text" page had
  its own section for it — even though the button sits permanently in the
  bottom left of the sidebar, reachable from every page. The section is gone;
  the sidebar button is unchanged.

## v3.0.0-rc83 - 2026-08-28

### Fixed

- **The report now says whether the blueprint notes are in the game.**
  The most common support case is "I can't see your notes in the game any
  more". Behind it is almost always the same thing: a translation update or a
  game patch rewrote the game's text file and silently threw the notes out.
  The tool has no way of noticing.

  Until now the report only said which text source was selected — whether
  anything was actually in place could not be read from it, only guessed. That
  is exactly what happened with **Morkhan** on 28 Aug 2026.

  Two lines are new: whether the notes are in place, whether writing them is
  switched on at all, whether they are refreshed automatically — and which text
  file is meant. Anyone playing on Linux without a translation gets **no**
  warning: there is no such file there, and that is the normal state, not a
  fault.

- **Text was cut off instead of wrapped — everywhere it got tight.**
  It showed up in one place: the English warning line on the Game page ("Every
  translation update and every game patch wipes the details.") stuck out by
  5 pixels and was silently clipped.

  The cause was not the text but a sum with a missing term. The wrap limit
  bounds the **text** only; what a label ends up occupying is text plus border
  plus padding. With the limit set to the full available width, the label
  needed a few pixels more than it was given — and Tk clips an oversized child
  at its parent without an error or any other sign.

  The border is now read from the widget itself rather than guessed, and
  subtracted. This applies to **every** place that wraps automatically,
  including those that just barely fit today and would have tipped over with
  the next longer string. Measured afterwards: nothing is clipped any more,
  across 11 pages × 2 languages × 2 window sizes.

## v3.0.0-rc82 - 2026-08-28

### Fixed

- **A contract with several payout tiers lost nearly all its blueprints.**
  Contracts sharing a text key overwrote each other while the catalogue was
  built — the last one read won, the rest were dropped. Measured against game
  build 4.10.0: **123 of 353** contract keys are shared, **319** contracts were
  dropped, and **797 blueprint entries** were never shown to anyone. The bounty
  contract listed 8 blueprints instead of 25.

  Found by **Morkhan**, who kept pushing: "I still don't get shown which
  blueprints I can get from the beginner contract, only the ones from the
  highest tier." It wasn't the highest tier — it was the last one read. All
  tiers are now merged.

- **A catalogue already on disk would never have picked up this rebuild.** It
  was only refreshed when Star Citizen shipped a new version. It now carries
  its own build number — if its structure changes, it is rebuilt, patch or no
  patch.

### Changed

- **The heading now reads "POSSIBLE BLUEPRINTS FOR THIS MISSION TYPE".** It
  previously said "BLUEPRINTS FROM THIS CONTRACT" — promising more than the data
  can deliver. Read literally, you accept the contract and get nothing. Morkhan
  on 28 Aug 2026: "it's confusing no matter how you turn it." He was right, and
  the confusion sat in the heading, not in the list.


- **The `[BP 3/12]` count in the title is gone; it now reads just `[BP]`.** The
  number looked useful but was not true: a contract's list merges all payout
  tiers, and which of them your own tier grants cannot be resolved — 123 of 353
  contracts share their text key across tiers. "3 of 12" really meant "3 of 12
  that someone, somewhere, can get". The same number is gone from the list
  heading too.

  What remains is the honest part: **ticked means you have it** — regardless of
  whether this tier grants it, or where it came from.

- **Where tiers differ, the required rank is shown behind the blueprint.** For
  example "needs Head Contractor (38,000 XP)" next to plans only available far
  up, while others from the same contract drop from 800 XP. Shown only where it
  actually tells blueprints apart — if they all need the same rank, it is
  already stated above under "Min. reputation".

- **Contracts with tiers that grant nothing now say so.** "Note: 1 of the 3
  tiers of this contract give no blueprints at all."


### Changed

- **The „Diagnostics" tab is now called „Report a problem" and carries red.**
  Nobody looks under „Diagnostics" when something is stuck — least of all
  inside a collapsed menu, where it used to sit.

  The red works in two stages so that it means something: **the word is always
  red**, so the tab can be found. **The icon only turns red when errors have
  actually been recorded** — otherwise the watcher would sit on permanent alert
  while everything is fine, and nobody would take the colour seriously.

### Fixed

- **Revisiting a page left no trace in the report.** It was only written while a
  page was first built; if something went wrong on a later visit, the line was
  missing entirely rather than half — and the report promises that the last line
  without „ready" is where it stopped. It now says „showing", so you can tell
  „died while building" from „died while showing".
- **The error report only scrolled once the page was at the bottom.** The mouse
  wheel went to the page behind instead of the text field under the pointer, so
  you had to push the whole diagnostics page down before anything moved inside
  the report. Now whatever sits under the pointer scrolls, the way browsers do
  it. Reported by **Morkhan**.
- **The send button is red all the time**, not only on hover — a warning button
  you only see once the mouse is on it warns nobody.
- **The second reporting route is now called „GitHub issue"** instead of
  „Report a problem". Two buttons promised the same thing, while one opens the
  browser and needs a GitHub account.

## v3.0.0-rc81 - 2026-08-28

> **One button instead of nine steps: send the error report.**

### Added

- **The diagnostics page now sits in the main sidebar**, right below
  „Server status“ — no longer inside the collapsed „Advanced“ menu. Anyone
  who needs it has a problem, and will not look for it under a heading that
  reads „not for me“.
- **A red „Send error report" button.** If something is stuck, you press it —
  and the report is with the developer. No copying, no hunting for the right
  channel, no „message too long".

  It used to take nine steps: expand, copy, find Discord, paste, discover it is
  too long, save as a file, find that file again, upload, send. Now it takes
  one.

  **You see exactly what goes out beforehand** — the same text shown on the
  page, in a window to read through, and only then are you asked. Names, paths
  and credentials have already been stripped. Nothing happens without your
  yes.

## v3.0.0-rc80 - 2026-08-28

> **Imported blueprints get ticked off again — existing collections migrate themselves.**

### Fixed

- **Imported blueprints or those of a backup were not ticked off.** Anyone
  bringing their collection over from other tools, the KRT Profit
  Basetool, scmdb.net or their own backup saw empty boxes in the list — even
  though the blueprints were in the collection.

  The reason: names from those sources often carry the class suffix
  (`XL-1 (Mil/2/A)`), but it was only stripped when reading the game logs. So
  `xl-1 (mil/2/a)` and `xl-1` stood there as two separate entries and never
  found each other. That now happens centrally, no matter where a name comes
  from.

  This hit precisely those who have been playing longer and bring their
  collection with them. Found while following up a report from **Morkhan**.

  **Existing collections migrate themselves on first start.** The keys are
  rebuilt once and duplicate entries merged — the older find wins, because when
  a blueprint first turned up is the date that matters. Nothing is lost, nothing
  has to be done by hand.

- **The tool did not say that changes only take effect the next time the game
  starts.** Star Citizen reads the text file **once, while launching**. Anyone
  with the game running would install the details, read „in place (1608
  spots)" — and see nothing in game. The obvious conclusion: broken. The note
  now sits in the success message itself and in the status box under *In-game
  text*.

## v3.0.0-rc79 - 2026-08-28

> **Three finds from Morkhan's questions — one would have silently swallowed blueprints.**

### Fixed

- **Blueprints whose name carries a suffix stopped being ticked off.** Now that
  item details are written in, the game puts the name **including the suffix**
  into its log — `Blueprint received: Spectre (Sth/1/A)`. Only the five faction
  suffixes were stripped; everything new stayed stuck to the name, and the
  blueprint went into the collection under the wrong one. **344 weapons and 62
  missiles** would have been affected — and nobody would have noticed, because
  something was still being displayed. Found while following up a question from
  **Morkhan**.

- **A mission promised „12 blueprints" in its title and showed none below.**
  A mission has **more descriptions** in game than the catalogue knows —
  different destinations and cargo for the same mission. Measured:
  `Covalex_HaulCargo_SingleToMulti` lists three descriptions in the catalogue,
  the game's text file holds **eight**. Anyone hitting one of the other five saw
  the counter and nothing underneath. The route via foreign contract data had
  long solved this; our own route via the blueprint catalogue had not.
  Reported by **Morkhan**.

### Added

- **An exclamation mark in the contract title when blueprints come with
  conditions.** `[BP 0/19!]` instead of `[BP 0/19]`. In **332 of 818 contracts**
  (41 %) blueprints only drop at certain payout tiers or from a given rank —
  „only for the 256,500 / 264,000 aUEC mission", „only from Master rank". That
  was in the description text, but the contract list only showed the counter,
  and that is what you decide on. Reported by **Morkhan**, who flew a hauling
  mission repeatedly in which none could ever drop.

  ⚠️ Why it cannot be cleaner: all payout tiers of a mission share **one**
  description text in the game. Star Citizen shows the small variant the same
  text as the large one — there is no way to tell them apart.

## v3.0.0-rc78 - 2026-08-28

> **Passing clicks through to the game is no longer a one-way street.**

### Added

- **A lock on the overlay brings you back when clicks pass through to the
  game.** Until now this was a one-way street: turning the setting on made the
  overlay unreachable — no button, no bar, and certainly not the settings
  themselves. The only way back was starting the program a second time. Which
  means leaving the game — exactly what the setting is meant to avoid.

  There is now a small lock at the top right of the overlay, the one thing that
  stays clickable. One click and the overlay catches clicks again. It only
  appears when clicks really do pass through, and disappears by itself — also
  when you switch it over in the settings.

## v3.0.0-rc77 - 2026-08-27

> **„Original texts from the game" now works without a helper program.**

### Fixed

- **Choosing the „Original" text source often ran into a wall.** That source
  takes the English `global.ini` straight from your own `Data.p4k` — no
  download, no third-party translation. CIG compresses that file with **zstd**,
  though, and the bundled Python could not handle it. What was left was a
  message asking you to install 7-Zip — quite something for a tool you just
  download and run.

  The program now brings the decompressor along itself. This mainly affected
  anyone **playing in English who only wants the item details**, without a
  translation: for them this route was the only one.

  If you installed 7-Zip solely for this — you no longer need it.

## v3.0.0-rc76 - 2026-08-27

> **The tractor beam now tells you what you are looking at — and on Windows
> there is only one route left.**

> [!important]
> **Windows: the installer is the only download now.** The standalone
> `SC-BP-Watcher.exe` is no longer attached to releases as of this version.
>
> The reason concerns you, not us: an update used to place the new version
> **beside** the old file instead of replacing it. Anyone clicking their usual
> shortcut afterwards kept using the old version for months without noticing.
> With the installer that cannot happen.
>
> **If you have been using the standalone file:** download
> `SC-BP-Watcher-Setup.exe` once and install over it — your blueprint
> collection stays, it lives elsewhere anyway. You can delete the old file
> afterwards. Nothing changes on Linux.

### Fixed

- **On Windows there is only one download now: the installer.** The standalone
  `SC-BP-Watcher.exe` is gone.

  **What you get out of it:** no more wondering which of the two files is the
  right one. The watcher ends up in your start menu instead of sitting
  somewhere in your downloads folder. Updates genuinely replace the program
  rather than putting a second copy next to it — the most common reason someone
  keeps using an old version for months without noticing. Autostart is a
  checkbox during setup, and *Apps & Features* removes everything cleanly.

  The standalone file dates from the early days: an unsigned program without an
  installer looks less alarming, and the point back then was to earn trust at
  all. That is done — and two routes side by side mean twice as many places
  where something can go wrong. Better one route that works.

  Nothing changes on Linux: the AppImage stays.
- **Anyone still on v2.0.0 comes along anyway.** Their update path picks the
  first file ending in `.exe` — which is now the installer — and starts it
  afterwards. So it runs by itself and sets everything up properly. The
  blueprint collection moves across automatically on first start.
- **An update now installs where the program already is** — instead of putting a
  second copy beside it. v2.0.0 shipped only as a bare `.exe`, so all of its
  users run „portable" without ever choosing to. Without this, the installer
  would have gone to `%LOCALAPPDATA%\Programs` on the update after next and left
  the old file behind — anyone starting it from a shortcut would have kept
  using the old version forever.

### Added

- **Details on the item — class, size and grade now sit next to the name.**
  Aiming at something with the tractor beam used to show just „Glacier". It now
  reads **„Glacier (Mil/1/A)"** — military, size 1, grade A. Missiles are judged
  by something else, so they carry their seeker instead: **„'Arrow' I Missile
  (IR1)"** for infrared, `EM` for electromagnetic, `CS` for cross-section.
  Nobody expands a description mid-fight.

  **856 items** get such a note: 450 with class, size and grade, 344 weapons
  with their class (ballistic, laser, plasma …) and 62 missiles.

  The details come from the game's **own** text file — they have always been
  there, just inside the description you have to open first. The tool merely
  moves them to where you can actually see them.

  Suggested by **Morkhan**.

  Can be switched off under *In-game text → Details on the item*. To undo it,
  use „Remove again" — the original names come back to the character.

## v3.0.0-rc75 - 2026-08-27

> **The startup trace is back in the report.**

### Fixed

- **Usage pushed the startup trace out of the report.** rc74 wrote startup steps
  and page switches into one list, and the report only shows the last twelve
  lines — five clicks were enough to hide the entire startup. Precisely the part
  the trace was built for. Both now appear as **two separate sections**, each
  capped on its own; trimming the file keeps the startup part as well. Found in
  the first rc74 report, fifteen minutes after release.
- **The diagnostics page was the last line of its own report.** The report is
  built while that page is being drawn, so every trace ended with "Page
  diagnostics: building" and looked as if that was where it stopped. Those lines
  are now left out.

## v3.0.0-rc74 - 2026-08-27

> **A crash now leaves a trace.**

### Added

- **Hard crashes are recorded.** Until now the tool only caught Python errors.
  A crash that kills the process mid-instruction (from inside the Tk library,
  say) left **nothing behind**: no entry, no message, nothing to attach. From
  now on a handler writes the call path of every thread to a file, and the next
  diagnostic report shows it under "Hard crash during the previous run".
- **The trace now covers usage, not just startup.** It stopped after the last
  startup step — which page someone opened was recorded nowhere. Every page
  switch now writes two lines. If the second one is missing, it broke while
  building exactly that page. The file is capped so it cannot grow forever.

### Notes

- **The crash Bomb20 reported when opening "What's new" is not fixed by this,
  it is measurable.** It could not be reproduced here, and his report could not
  show it at all — that is the gap rc74 closes. If it happens again, it will be
  in the next report.

### Thanks

- **Bomb20** (pr0) — for a report that turned out to be about something
  bigger than a single crash: the tool was blind at that spot. And for sending
  it even though it looked like a false alarm.
- **Haldjas** (pr0) — for the counter-test on Windows: the
  update from rc71 to rc73 and the interface since rc61, both without findings.

## v3.0.0-rc73 - 2026-08-27

> **The thanks page now says what actually happened today.**

### Changed

- **The "Thanks & licences" page in the tool lists Bomb20's findings from
  today.** It still showed only his contribution from 25 Aug, while over this one
  morning he uncovered three bugs that would have hit **every** user on release
  day: the launch button for Star Citizen, the aborted download, and the restart
  that never came.
  - The thanks were properly recorded in both changelogs — but nobody sees those
    inside the tool. **Anyone missing from the tool has not been thanked.** The
    release checklist now names this third place explicitly.

### Confirmed

- **The restart after an update works** — verified on a second machine (CachyOS),
  from rc71 to rc72, without a single entry in the error log. So it does not
  depend on any quirk of one installation.

### Thanks

- **Bomb20** (pr0) — for a morning in which he sent three reports even
  though he actually had to work, and for his patience while his reports were
  first taken for user error. They never were.


## v3.0.0-rc72 - 2026-08-27

> **The update page now tells the truth** — it checks by itself, and the route to
> the stable version is no longer a dead end.

### Fixed

- **The page showed an outdated version number as long as it stayed open.** It
  asked **once per page build**. Anyone with the page open while a new version
  appeared kept seeing the old number on the button — and assumed they were up to
  date. Reported by **Bomb20** (pr0): "I still get 67 shown", while rc68
  had been published minutes earlier. It now checks every five minutes while the
  page is open.
  - Five minutes is the compromise: often enough that nobody misses a version,
    rare enough for GitHub's limit of 60 requests per hour.
- **The "Stable version" box was a dead end.** Instead of a button it said "First
  press 'Check now' above" — anyone wanting the stable version saw no route, just
  homework.
  - **The cause was too small a query:** the last **20** releases were fetched,
    and among 83 published releases not a single one of those was stable — only
    test versions. Now 100 are fetched (the most GitHub returns in one query),
    and it stays **one** request: the hourly limit counts requests, not entries.
  - Measured: 20 releases → 0 stable, 100 releases → 3.

### Thanks

- **Bomb20** (pr0) — for "I still get 67 shown". It sounded like a
  triviality and pointed at two bugs at once.


## v3.0.0-rc71 - 2026-08-27

> **The restart after an update works** — the cause was entirely different from
> what everyone assumed.

### Fixed

- **After an update the watcher shut down and never came back.** Reported by
  **Bomb20** (pr0) in the morning, reproduced here all through
  the day. Three attempts (rc67, rc68, rc70) failed to solve it, because they
  assumed the new version was crashing.
  - **It was not a crash.** The new version starts, finds the single-instance
    guard still occupied, considers itself the **second** instance and exits as
    designed — with return code 0. A cleanly exited process looks exactly like a
    crashed one afterwards, until someone reads the return code.
  - **Why the port stayed occupied:** the guard is closed with `close()` before
    the restart. But that does not wake the thread waiting in `accept()` — it
    stays blocked, the descriptor stays valid, the port stays taken.
    `shutdown()` aborts the waiting `accept()`; only then does `close()` actually
    release the port.
  - Proven, not assumed: the probe previously failed with `Address already in
    use` and now goes through. Self-test section 24 keeps it that way.

### Thanks

- **Bomb20** (pr0) — for the first report and for not letting go when it
  looked like a user error. He was right, we were not.


## v3.0.0-rc70 - 2026-08-27

> **If the restart fails, the report will now say why.**

### Fixed

- **`'Overlay' object has no attribute '_dx'` when dragging the overlay.** Tk
  does not always deliver a mouse motion after a click on the same window:
  press the button outside and drag into the overlay, and only the motion
  fires — leaving no starting point. Dragging did nothing once, and the error
  landed silently in the log. Reported by **Bomb20** (pr0, 25 Aug 2026 on
  rc18) and again on 27 Aug 2026 on rc69 — never fixed in between, because
  it breaks nothing you can see.

### Changed

- **A failed restart now leaves a trace.** The error output of the freshly
  started version used to go to `/dev/null` — which is why "it shuts down and
  never comes back" could not be diagnosed: the report contained **nothing** about
  it. It is now captured, and if the new version does not come up, its last words
  are attached to the error log and thus to the report.
  - This is not a fix but a measurement. After two attempts that did not solve
    the restart, there will be no third guess.

### Thanks

- **Bomb20** (pr0) — for the drag error that sat in reports for two days
  without anyone taking it seriously.


## v3.0.0-rc69 - 2026-08-27

> **For some, the update was never downloaded at all** — the progress display
> was to blame.

### Fixed

- **Click "get version", and nothing happened.** No progress, no restart, no
  message — after a restart the old version was still running. Reported by
  **Bomb20** (pr0): "I clicked get 68, but nothing came up about restart
  or install."
  - **The cause was the display, not the download.** Downloading runs in its own
    thread that reports progress to the window. That call can throw
    (`RuntimeError: main thread is not in main loop`) — and the exception took
    the **entire thread** with it, on the very first percent step. Bomb20's
    report showed the error three times, once per click.
  - Drawing is incidental, downloading is the point. Every display call in the
    update thread is now wrapped: if it fails, that is recorded and the work
    carries on.
- **"Check for updates" wrongly gave the all-clear.** Bomb20 was told "you have
  the latest, rc67" while rc68 had been published two minutes earlier. GitHub
  allows only **60 requests per hour per address** anonymously; anyone clicking a
  lot in one morning runs into it. The request failed — and was swallowed
  silently, so the old state was used instead.
  - "Nothing new" and "could not check" are opposites and are now kept apart.
    When the hourly limit is reached, the message says so and that it will work
    again within the hour.
  - **A check button that wrongly gives the all-clear is worse than none.**

### Thanks

- **Bomb20** (pr0) — for the third diagnostic report of the morning, sent
  at exactly the right moment. Without it, "nothing came up" could not have been
  told apart from "the download is stuck"; with it, the cause was there in one
  line.


## v3.0.0-rc68 - 2026-08-27

> **The update button is where you look for it** — and "Fassung" is now called
> "Version" throughout the German interface.

### Changed

- **The "Get the latest version" button now sits at the very top**, right below
  the version card. Previously it came after the button row and the daily
  toggle, which put it **below the edge** at the window's minimum size — someone
  who cannot find it will not update.
  - Making the window taller would have been the wrong answer: on a 1366×768
    laptop it would no longer fit at all. The most important button belongs at
    the top, not the window in the sky.
- **Both channel boxes are fully visible at minimum size too** — they hold the
  button that fetches the stable version specifically. The daily toggle moved
  below them; it is a side setting, the boxes are the point of the page.
- **"Finished versions only" is now "Stable version".** "Finished" sounds like
  something that is done — this tool is under continuous development.
- **"rcXX is already there" is now "rcXX is already installed"** — clearer, and
  the English string already said so.

### Thanks



## v3.0.0-rc67 - 2026-08-27

> **The restart after an update works on Linux** — and can no longer fail
> silently.

### Fixed

- **After an update the watcher shut down and never came back.** It downloaded
  the new version, installed it, closed itself — and stayed closed. Reported by
  **Bomb20** (pr0) with the decisive sentence "it does shut down but
  doesn't start", reproduced the same day on a second machine.
  - **The cause:** when starting the new version, only `APPIMAGE`, `APPDIR`,
    `OWD` and `ARGV0` were removed from the environment — `LD_LIBRARY_PATH`,
    `PYTHONHOME` and `PYTHONPATH` stayed. Inside an AppImage those point into the
    **extracted mount of the old version**. Two seconds later the old one exits,
    its mount disappears, and the new one looks for its libraries in a directory
    that no longer exists. It dies before a window appears.
  - The proper cleanup already existed (`saubere_umgebung`); the restart just
    carried its own incomplete copy. Both now live in `scbp/pfade.py` — **one**
    cleanup, used by everyone.
- **And it can no longer fail silently.** The old version only steps aside once
  the new one has survived its first seconds. If it dies, the watcher stays open
  and says so: "The new version did not come up." Previously the old one closed
  dutifully while the new one was already dead — leaving the machine without a
  watcher and without a word of explanation.
  - Same lesson as the launch button in rc65: **starting a program does not mean
    it is running.** `Popen` reports success as soon as the process exists.

### Thanks

- **Bomb20** (pr0) — for sticking with it. His matter-of-fact "it does
  shut down but doesn't start" pinned down the bug after it had first been
  dismissed as a user error. He was right, we were not.

## v3.0.0-rc66 - 2026-08-27

> **The export files keep themselves up to date** — and the file chooser finally
> looks like the system it runs on.

### Added

- **The export folder is updated with every new blueprint.** Until now the three
  files (KRT Profit Basetool, scmdb.net, full backup) were only written on a
  button press — anyone who had clicked once assumed they were current, while
  they stayed frozen at the moment of that click. Writing is now tied to the
  inventory itself: every find in the game, every catch-up at startup, every
  confirmation from the helper program and every import carries the files along.
  - **Fixed file names in the folder.** With a date in the name, three new files
    would appear there every day and nobody would know which one is current. The
    save dialog still suggests a name with a date — saving by hand means
    deliberately preserving a state.
  - **Previously stored dated files move to `Ältere/`** — moved, not deleted.
    Anything else in the folder is left alone.
- **A save button per format**, right next to the format, instead of one shared
  button further down.

### Fixed

- **"Save individually …" always saved the Basetool format.** The format was
  hard-coded; scmdb and the full backup were not reachable through the dialog at
  all.
- **The file chooser on Linux was the old Tk box** — a column list showing every
  hidden folder, no sorting, no preview. It now opens the desktop's own dialog
  (`kdialog` on KDE, otherwise `zenity`), everywhere a file or folder is chosen:
  import inventory, save inventory, game folder, folder of the helper program, own folder and
  the setup assistant. If neither is present, the Tk dialog remains as a
  fallback — **nothing depends on it.** Nothing changes on Windows and macOS,
  where Tk already passes through the real system dialog.
  - Folders already had this path; files did not. Both now live in one place
    (`scbp/dateiwahl.py`) instead of three.


### Thanks


## v3.0.0-rc65 - 2026-08-27

> **The launch button called the wrong program on Linux.**

### Fixed

- **The "Launch Star Citizen" button started nothing on Linux.** It said
  "Launching Star Citizen …" and then nothing happened — without any error. It
  called `lug-helper`, which **cannot launch the game at all**: it manages the
  Wine prefix, runners and DXVK, and has no launch option. The watcher now uses
  the `sc-launch.sh` launch script the helper creates inside the prefix, and
  finds it via the game folder (one level above `drive_c`) — no matter where
  someone installed it. Reported by **Bomb20** (pr0).
  - No more fallback to `lug-helper`: it would be found, the button would
    appear, and it would do nothing again. Anyone playing through Lutris or
    Heroic still enters their launch command in the `spielstarter` setting.


### Thanks

- **Bomb20** (pr0) — for reporting that Star Citizen could not be launched
  from the tool, and for the patience of sending two diagnostic reports in one
  morning. Without the second one it would not have come out that `lug-helper`
  cannot launch the game at all.

## v3.0.0-rc64 - 2026-08-27

> **The rebuild eats the message** — the same trap three times, in three
> different places.

### Fixed

- **"Check for updates" still reported nothing.** The rc63 crash was gone but no
  answer appeared: the button stayed on "Looking for a new version …".
  `neu_aufbauen()` destroys **every** child of the window — including the footer
  the message lives in. It was set and torn down milliseconds later. It now
  rebuilds first and reports afterwards.

- **Same trap after updating on Linux.** "Ready — restart now" was said at
  `after(0)` and swept away at `after(50)`. Order swapped.

- **At "very large" half the sidebar was missing.** "Launch Star Citizen", "Buy
  me a coffee" and "Discord" dropped out of the window — they are packed from
  the bottom, and whatever does not fit between tabs and footer falls out. The
  window's minimum size depends on the sidebar height, which depends on the
  font. The program always calculated this correctly; the calculation simply
  never ran after a font or language change. It is now part of the rebuild.

- **The two boxes under "What do you want to hear about?" were unequal.**
  `pack(expand=True)` distributes only the **surplus** evenly — whichever has
  more text stays wider. They now sit in a `grid` with `uniform`, the only
  guarantee in Tk that makes two columns truly equal; measured 545 px to
  545 px, same height.

- **At "very large" the buttons were cut off.** A named Tk font applies to every
  text instantly — but the drawn round buttons fix their canvas to the measured
  text width **once**, at build time. Measured on the overlay choice: canvas
  177 px, text 206 px, **29 px short**. Changing the font size now rebuilds the
  interface — as the language switch has always done — so every canvas measures
  anew.

### Notes

- **Self-test section 21.** Checks both halves: that a finished round button
  really does not grow on its own (otherwise the second check would pass
  vacuously), and that the font switch rebuilds **and then** reports.

## v3.0.0-rc63 - 2026-08-27

> **"Check for updates" checks again** — and the notice before an update finally
> shows up.

### Fixed

- **"Check for updates" answered with `name 'datei' is not defined`.** The
  button did not hold the *look* routine but the *fetch* one — download,
  install, step aside — using two variables that never existed in that
  function. Whether a new version was out or not, the status line said it had
  not worked. The button now reports what it finds: the version — or **"You
  have the latest version."** That sentence existed all along; nothing ever
  showed it.

- **The notice before an update never appeared, not once.** Since rc52 the
  watcher is meant to announce that it will close, run the installer and needs
  a double-click afterwards — a program that vanishes without a word looks like
  a crash. The dialog sat in that same dead function. It now runs in the real
  update, before installing, and the installer waits until it has been read.

- **The export folder never opened.** `os.startfile()` in the inventory window
  used an `os` that was never imported there, and the error fell silently into
  an `except Exception`. During the folder migration `t(...)` was used instead
  of `sprache.t(...)`, so the success message went missing. Both found by the
  new check below, not by hand.

### Notes

- **The self-test now looks for names that do not exist** (section 20, via
  `pyflakes`). This class of bug otherwise surfaces only on a **click**: Python
  resolves names at runtime, and when the callback ends in an `except`, nobody
  sees it. The check found three cases straight away. It runs in the build
  pipeline before every release; if `pyflakes` is missing on a dev machine it
  is skipped rather than failing.

### Changed

- **The ⓘ at the right edge of the blueprint list is bigger** — it opens the
  origin panel and was hard to recognise as a control at pure line size. New
  size set `ANTIPPBAR`, one step above the other in-line marks: 16 px instead
  of 14 at "normal", 22 instead of 18 at "very large". The status dots in the
  overlay are unchanged — nobody clicks those.

## v3.0.0-rc62 - 2026-08-27

> **The patch filter shows again what the patch brought.**

### Fixed

- **The patch filter found nothing and "new in game" stayed empty.** Anyone who
  used the Watcher before rc55 has a catalogue without origin stamps — stamping
  only happened on a rebuild, and a rebuild only happens on a new game version.
  So the dropdown showed "4.10.0 (21)" (it reads the history directly) while the
  list below said "Nothing found". The stamps are now filled in at startup, with
  no rebuild and no network needed.
- **The next patch would have been silent.** The comparison baseline
  (`bauplaene-gesehen.json`) also arrived only with rc55. Without it the rule
  "very first catalogue build — nothing is new" kicked in, and the next patch
  would have reported **zero** additions. If the file is missing, the existing
  catalogue is now used as the baseline: whatever is in it was in the game
  before.

### Notes

- **The self-test now covers this case** (section 19, eleven new checks). It paid
  off immediately: the catch-up ran *behind* the `SC_BP_NO_NET` network switch at
  first — anyone starting without a network would never have got a stamp, even
  though both history and catalogue sit on disk.

## v3.0.0-rc61 - 2026-08-27

> **The Discord announcement now says what it is about.**

### Added

- **The Discord release announcement is now a readable card.** Instead of
  `[Repo] New release published: v3.0.0-rc60` it shows the changelog section for
  **this** build — the same text the tool shows under "What's new". Test builds
  in gold with a "less thoroughly tested" note, finished ones in Xharig green,
  plus the program icon. after comparing with the
  StarStrings channel. Without a stored key nothing happens and the build stays
  green — a chat message must never turn a finished release red.

## v3.0.0-rc60 - 2026-08-27

> **What the diagnostics report revealed.** An invisible cross, eight errors per
> page switch — and a new check that finds both in advance from now on.

### Fixed

- **Eight log entries on every page switch.** `invalid command name …!label` —
  callbacks that adjust the line wrapping ran after their label had been
  destroyed. Nothing was visible: the hook in `fehler.py` caught them, they only
  filled up the report and buried what actually mattered. The same trap sat in
  the button row and in the drawn-border entry field; all three now check whether
  their widget still exists. Measured: 39 page switches, **0** errors.

- **The cross that closes the source box was invisible.** In the blueprint list
  it left an empty gap: the `schliessen` symbol only existed at button size while
  it was used at row size. `zeichen.bild()` silently returns `None` for a missing
  file — deliberately, so a missing symbol never halts the program, which is
  exactly what hid the bug. `tools/oberflaeche_pruefen.py` now checks for it.

## v3.0.0-rc59 - 2026-08-27

> **The readme is accurate again.** All screenshots redone, a separate set
> per language, and every symbol in them comes from the program's own set.

### Added

- **The coloured dots were still emoji in the running text.** The symbol key
  already showed the real images while the description below it kept using
  `🟢 🟡 🔵 ⭐` — two different renderings of the same symbol on one page.

- **The English readme now shows the English interface.** Until now it presented
  German screenshots — with eleven images, and a tool whose Linux users mostly
  run the English client, that is not a detail. `tools/sprachen_pruefen.py` now
  checks for it: it only counted sections and never looked at images.

- **Every screenshot in the readme is new.** The old ones were from v3.0.0-rc11
  and showed not just the replaced symbols but a build without the server status
  tab and without the patch filter. Two pages got their first screenshot at all:
  **Server status** and **Thanks & Licenses**.

- **The feature table in the readme used emoji instead of the real symbols.**
  `⚡ 📋 🧭 ⭐ 🔔 …` have nothing to do with the program's icon set and look
  different on every system. All sixteen now come from the same set as the
  interface.

- **A screenshot exposed the author's home path.** `screenshot-pfade.png` had
  been in the repo since v3.0.0-rc11, showing `/home/<user>/` three times — the
  very thing `pfade.kuerzen()` strips from error reports. Removed; the folder
  page gets no screenshot at all, since it necessarily shows paths. The server
  status tab took its place.

### Fixed

- **The filter buttons on "What's new" stayed German in English.** "Alles / Neu /
  Verbessert / Behoben" were hard-coded instead of living in `sprache.py` — right
  next to a properly translated changelog. Spotted on a screenshot of the English
  interface.

## v3.0.0-rc58 - 2026-08-27

> **What belongs to whom — in one place.** A new "Thanks & Licenses" tab that
> brings the licences and the people together. Plus names and symbols that
> finally match what they do.

### Added

- **The "Mission text" tab is now "In-game text".** The old name did not say
  **where** those texts appear.
- **The program icon now sits next to the version on "Update & About".** The page
  had no image at all after the author block moved to "Thanks & Licenses".

- **The readme showed symbols the tool no longer has.** The button legend in
  both readmes listed `☰`, `ⓘ`, `⟳`, `⏻` and `🗑` — two of them are long gone,
  the others look different now. It now shows the **actual image files** from
  `assets/symbole/`, so it can no longer go stale: swapping a symbol updates the
  readme picture by itself. Same for the message symbol key.
- **"Who built this" suddenly appeared twice.** The block naming the author,
  scmdb and StarStrings sat on "Update & About" — and
  the new "Thanks & Licenses" page listed the same projects again. It now lives
  only on "Thanks & Licenses", with the author **at the top**: a page listing
  other people's work has to name its own first.

- **The donation link was nowhere to be seen on GitHub.** The "Buy me a coffee"
  button has been in the tool for a long time — but the project page itself had
  nothing: no sponsor button, no mention in the readme. Anyone who had not
  installed the tool yet could not find it at all. Both are there now.

- **New "Thanks & Licenses" tab** under *Info*. Until now the program showed
  **no licence information at all** — neither its own (GPL-3.0) nor that of the
  bundled symbols, and third-party projects were only mentioned in passing where
  they happened to be used. There is now one place stating what belongs to whom:
  the program itself, the Lucide symbols, the scmdb data and
  StarStrings — each with its licence and a clickable link. Plus thanks to
  the people whose feedback turned into something.

## v3.0.0-rc57 - 2026-08-27

> **One icon set instead of fourteen glyphs.** The symbols in the notification
> bar had different sizes, mixed styles, and looked different on every operating
> system. Replaced with rendered images from a single, consistently drawn set.

### Changed

- **All symbols are the same size now — and come from one set.** The glyphs in
  the notification bar had different sizes, the bell being the largest. Three
  causes with the same root: *the font decided, not the program.* A glyph fills
  only 50–70 % of its box, each one differently; `🗑` and `▶` are solid shapes
  while `⚙ ⟳ ✕` are thin strokes; and every operating system picks a different
  fallback font. Replaced with rendered images from the **Lucide** set — all
  drawn on a 24×24 grid with the same stroke width.
- **The interface now looks identical on Windows, Linux and macOS.** It did not
  before: Windows used `Segoe UI Symbol`, other systems something else. Anyone
  developing on a Mac saw different glyphs than their users on Windows.
- **The coloured dots in front of blueprints are no longer emoji.** `🟢 🟡 🔵 ⭐`
  live outside the basic plane; Windows rendered them through the colour emoji
  font as coloured blocks that **ignored** the configured colour — in the very
  place you look at most often.
- **Launching Star Citizen now shows a rocket instead of a play arrow.** A `▶`
  means "play video" everywhere, not "start a program".
- **Clearing messages now shows an eraser instead of a bin.** The button deletes
  nothing — it only tidies the display, the blueprints stay. A bin promises
  destruction and puts people off clicking it.
- **"Setup" is now "Run setup".** A verb says something is about to happen; the
  noun alone sounded like a place to look things up.
- The height of the notification bar now grows with the configured font size. It
  was fixed at 26 pixels, which made symbols stick out at "large".

### Removed

- **The autostart switch is gone from the notification bar.** A power symbol
  means "turn the device off" everywhere, and it sat right next to the cross
  that really does close the program — two buttons that both looked like "off".
  The setting is unchanged under "General".
- **The setup assistant button is gone from the notification bar.** It remains
  available in the main window, top right — the settings are where everyone goes anyway once they notice something is off.

### Fixed

- **A help text pointed at a glyph that no longer existed.** "Use ☰ to open the
  blueprint list at any time" was still in the setup assistant, even though `☰`
  had been replaced by the clipboard back in v3.0.0-rc55. All texts now name the
  symbols in words instead of depicting them.

### Thanks


## v3.0.0 - 2026-08-29

> **One window for everything.** The blueprint list and the settings used to live in
> two separate windows, and you had to know which one held what. They are now together —
> tabs on the left, a visible folder for your files, and an installer instead of
> dragging a file somewhere by hand.

### The short version

- **The list shows what the patch brought into the game.** Next to "watching"
  there is now **🔵 new in game**. The catalogue stamps every blueprint with the
  game version it first appeared in; the filter shows the current patch. When the
  next one lands, the new ones move in and the old ones drop out — but the stamp
  stays, so you can still tell which patch a blueprint came with. A **patch
  dropdown** next to the other filters lets you look up any earlier patch, and it
  extends itself as patches arrive. 4.10.0 added 21.
- **A patch history of its own**, so that number is actually right. Comparison
  now runs against **every blueprint ever seen**, not against last week's
  catalogue. The first attempt reported 74 additions, 53 of which had been in
  the game for ages — the data source simply had not listed them for a while.
  And it could not be checked afterwards: scmdb only keeps the current game
  version, and the 4.9.0 data was already gone the same day. So the tool now
  records what each patch brought (`daten/patch-historie.json`, readable in the
  repo) — additions only, never the whole catalogue.
- **An installer for Windows** — download, run, done. No more moving files around.
- **One window instead of two**, with tabs on the left. Plus a tray icon to bring
  it back whenever you need it.
- **The overlay can step aside** and only appears when something is found — a
  narrow green strip stays at the edge, and the mouse brings it back.
- **Self-update now works on Linux too.** It used to fail there **every single
  time**; anyone on the AppImage had to fetch each version by hand.
- **Star Citizen can be launched from the tool**, and a diagnostic report collects
  everything a bug report needs at the press of a button — no names, no paths.

### Upgrading from v2.0.0

- **Your blueprint collection moves along by itself.** It used to sit hidden in
  `%APPDATA%`, now it lives visibly in `Documents\SC BP Watcher`. On the first
  start it is **copied**, not moved — the old folder stays untouched in case
  something is missing after all.
- **For this one update, use the setup rather than the button in the program.**
  The button works, but it still runs v2.0.0's update path — and on Windows
  that leaves a console window sitting there until you quit the program. A bug
  in the update path cannot fix itself; from v3.0.0 on it is sorted and the
  button is enough.
- **If you put the `.exe` somewhere by hand, delete it after installing.** The
  setup places the program in `%LOCALAPPDATA%\Programs\SC BP Watcher`. The old
  file would otherwise stay behind, and one day you would start the old version
  by accident.
- **On Linux there is nothing to do** — the AppImage replaces itself.

### Added

- **A "Server status" tab of its own.** Is Star Citizen up? If you cannot get
  into the game, you look for the fault on your own machine first — this
  answers that beforehand. It shows what CIG reports on its status page: the
  state of all three systems, plus the incidents of the last two months in full,
  update lines included. The layout follows the status page, and the states stay
  **in CIG's own wording** (`operational`, `maintenance`) — translating them
  would be a statement RSI never made. While the tab is open it checks once a
  minute; that costs almost nothing because it asks with `ETag` and an unchanged
  page is answered without content. The source is linked below it.
  ⚠️ These entries are **maintained by hand, not measured** — the page says so
  too, so nobody mistakes it for a measurement.
- **A button for „just give me the latest".** Until now you first had to
  understand what a channel is and pick the right one of the two boxes — anyone
  choosing the wrong one was offered nothing at all. There is now a full-width
  button above them that immediately fetches whatever is available, including a
  test build. It changes nothing about the setting below.

- **Star Citizen can be launched from the tool.** The „In-game details" page
  has a button that starts the game the way you already do: the RSI Launcher on
  Windows, `lug-helper` on Linux. If neither is found the button does not appear
  at all — anyone using a different route (Lutris, Heroic) sets `spielstarter`
  in the settings file. Suggested by Morkhan.

- **The mouse brings the overlay back.** In pop-up mode just move to where it sits — it
  reappears by itself and stays as long as the pointer is on it. Previously you had to
  restart the program for that, which no other overlay asks of you.

- **Restart right after an update.** It used to say „the new version runs on next start" —
  you had to quit and start it yourself. The fetch button now turns into **„⟳ Restart now"**
  once the download is done. The single-instance guard is closed first, otherwise the new
  copy would think it is the second one and quit immediately.

- **Start trace in the problem report.** A crash ends the program instantly — no report gets
  written, and all that remains is „it crashes". Every startup step is now written straight
  to disk; the last line in the report shows how far it got.

- **Get a release straight from the window.** Under each of the two cards („Stable
  releases only" / „Test builds too") there is a full-width button that downloads and
  installs the latest release of that channel — including going back from a test build to
  the last stable one.

- **Application menu entry (Linux).** The wizard offers it at the end, the settings any
  time. On Windows the installer handles this — on Linux the AppImage sat in the downloads
  folder and appeared in no menu. You can also put a keyboard shortcut on the entry to
  bring the overlay back.
- **Notification area icon (Windows).** Left click brings the window back, right click
  opens a small menu. The switch for it was already in the settings; the icon itself never
  existed.

- **The overlay can hold back.** Now selectable: permanently visible as before, or only
  popping up briefly when a blueprint actually arrives. You bring it back by starting the
  program again — you can put a system keyboard shortcut on the shortcut. Suggested by
  Haldjas (pr0): „when I get into the overlay with my mouse during combat, that
  will be unpleasant."
- **Mouse clicks can be passed through to the game.** The overlay stays visible but no
  longer catches clicks. On Windows via `WS_EX_TRANSPARENT`, on Linux via the XShape
  extension; under native Wayland it is not possible, and the setting says so instead of
  showing a switch that does nothing.
- **Starting the program a second time no longer opens a second copy** — it brings the
  running one to the front.

- **One window with tabs.** Blueprints on top, settings below, and everything only
  advanced users need collapsed at the bottom. The overlay stays as small as before; this
  window is what opens behind it.
- **An installer for Windows.** Start menu entry, optional desktop icon, optional
  autostart — and a proper uninstall. If you would rather not install anything, the plain
  `.exe` is still in the release.
- **Your files are now visible** under `Documents\SC BP Watcher`, split into blueprints,
  exports, settings and diagnostics. They used to sit hidden in the system — nobody looks
  there for their blueprint inventory. On first start they are **copied**, the old folder
  stays as a way back.
- **Import an existing inventory** — from the KRT Profit Basetool, from scmdb.net, from
  the file of the helper program or from your own backup. The format is recognised by its content, you
  just pick a file. Merged, never replaced.
- **Report a problem with one click.** "Report a problem" opens a pre-filled form; all
  you add is what happened. The report contains no names and no paths with your user name.
- **Test versions on request.** If you want to help checking, turn them on under *About*
  and get new versions before everyone else — through the same update notice.
- **Text size in four steps**, affecting text, icons and buttons alike.
- **Where blueprints without a contract come from.** 55 blueprints are not handed out by
  any regular contract — they come from named pools such as XenoThreat, RDC-Boss or
  RedWind. Instead of a question mark the source is shown, and you can filter by it.
- **What's new** as its own tab, split into new, improved and fixed.
- **Starter blueprints** are detected and entered — the eight everyone has from the
  start, marked with ◆.
- **Export your inventory** in three formats: KRT Profit Basetool, scmdb.net and a full
  backup.

### Changed

- **"Paths" moved to the advanced section.** The game folder and the helper program
  are found automatically; anyone who does need to step in is guided by the
  setup assistant, which explains what the page only shows as fields. A tab
  almost nobody needs was just in the way at the top.

- **Launching Star Citizen now sits at the bottom left**, in the accent green
  above "Advanced". The button used to live on the "Mission text" page — where
  blueprint wording is handled — and after that only in the overlay, so only
  while that was visible. Now it is there on **every** page.

- **A Discord button** below it, deliberately quieter: launching the game is what
  you keep this window open for, the Discord link is an offer. Two equally loud
  buttons cancel each other out.

- **"Check now" is now "Check for updates".** The old label never said what it
  checked for. "Update" would have been wrong — the button only looks, it
  fetches nothing.

- **„No release known yet" sounded like an error.** The button did not say what
  to do — it now reads „Press ‚Check now' above first". And the „Finished
  versions only" box is marked „recommended", so nobody has to guess what to
  pick. Both came up during Morkhan's test.

- **The tab is now called „Update & About".** Nobody looking for an update finds
  it under „About" — not even the author looked there.

- **The „launch Star Citizen" button sat where nobody would look for it.** It
  was on the „In-game details" page, which is about mission text — even the
  author could not find it again. It now sits as a green „▶" in the overlay's
  top bar with the other icons: anyone who wants to start the game does not have
  the main window open anyway. Hovering it explains what the click does.

- **You are asked before a translation is installed.** „German" and
  „StarStrings" replace the game’s text file completely — after that the whole
  game is in that language, not just the blueprint details. That was documented
  nowhere; now the help text says so, and a prompt appears before the first
  install. Confirmed once, it does not ask again. „Original" does not ask,
  because it does not change the language.

- **In pop-up mode the overlay leaves a narrow green strip behind.** Hover it and the
  overlay is back. The first attempt polled the mouse position — which cannot work under
  Wayland: measured, Tk reported the same coordinates twelve times in a row while the mouse
  moved across the screen. An application only learns the pointer position there while it is
  over one of **its own** windows. The strip is such a window — and it is more honest than
  an invisible magic zone: you can see where the overlay is waiting.

- **The problem report says which version an error came from** — and marks those from an
  older one. The store keeps the last ten across restarts; after an update it listed errors
  that had long been fixed, making the report look like nothing worked.

- **Up to twelve sources per blueprint** instead of three. Measured: more than half of
  all blueprints had sources cut off before. The easiest route is still shown first, the
  rest unfolds.
- **The source details appear on click** and can be closed again — in a small window they
  used to eat a third of the list.
- **Filter by type, class, size, grade and source**, on top of search and the
  "watched / owned / still missing" lists.
- **Collapse the overlay** (▾): it folds into its title bar.
- **No more save button** — changes take effect right away.

### Fixed

- **A collapsed overlay could not be opened again.** The button toggled, but
  nothing happened on screen — the tool was shut and stayed shut. Cause: on
  collapsing, the current window height was stored as the "open" height. Once
  the stored state and the actual geometry drifted apart, the next collapse
  wrote the **title bar height** as the open height; from then on the window
  "expanded" to its own size. The height is now only remembered while the window
  really is open, and expanding enforces a minimum height.
- **The resize grip covered the ✕ while collapsed.** It sits at the bottom
  right — on a window shrunk to title bar height that is the same spot as the
  top right, and you had to aim to close the tool at all. It now belongs to the
  **list** rather than the window — when the list is collapsed it has no height,
  so the grip is necessarily gone with it. Hiding it in time instead failed
  three times: a state that follows from how things are built is more reliable
  than one restored afterwards.
- **Blueprint names were unreadable without the helper program** — "Golemmc4Orepod"
  instead of "GOLEM MC-4 Ore Pod". The fallback ran `.title()` on the comparison
  key, which has no word boundaries left; the readable name sat right next to it
  in the cache the whole time. This affected **every Linux user**, because the helper
  program never runs there.
- **Self-update never arrived on Windows.** Clicking "get it" produced a warning
  and then nothing at all — except an orphaned 14 MB file in the program folder,
  once per attempt. Two separate bugs were behind it, either of which would have
  been enough on its own:

  The **wrong file** was fetched. Every release carries three assets, and the
  code took the first one ending in `.exe`. GitHub sorts alphabetically and a
  `-` sorts before a `.`, so `SC-BP-Watcher-Setup.exe` came first. The installer
  was moved on top of the program file without ever being run: opening the
  watcher afterwards gave you a setup window.

  And the swap could not have happened anyway. After the app exits, the
  bootloader stays alive to clean up its folder under `%TEMP%`; when a file
  there stayed locked it sat in a "Failed to remove temporary directory" dialog
  — holding the very `.exe` the helper script was waiting to be released. After
  two minutes it gave up. The user would have had to dismiss a warning nobody
  knew was part of the update.

  **On Windows the installer is now launched** instead of the program swapping
  its own file. It closes the running watcher itself, replaces it, keeps the
  "Apps & Features" entry current and starts it back up. On Linux the proven
  AppImage swap stays as it was.

- **The tray icon never appeared on Windows.** It was created on every start and
  failed at the same spot every time, visible only in the error report:
  `argument 11: OverflowError: int too long to convert`. The call that creates
  the window had no type declarations, and without them Python passes every
  value as a 32-bit number — the handle involved is wider than that on 64-bit
  Windows. The same mistake sat in the window procedure's return type. Shutdown
  now cleans the icon up for real, too: the previous route was not allowed to
  work from outside and failed silently.

- **The version shown in "Apps & Features" stayed put.** Only the per-user
  registry branch was checked. Anyone who picked "for all users" during install
  has their entry in the machine branch, which was never updated — so Windows
  kept showing a version that no longer existed. Both branches are searched now.
  On top of that the installer no longer asks "just me" or "all users": the
  program lands in your own user folder either way, which removes the question
  and any administrator prompt when updating.

- **The icons in the bar looked mangled on Windows.** `Segoe UI` contains
  **not one** of the fourteen glyphs — Windows picked a fallback per character
  and reached for **Segoe UI Emoji**: colourful, square emoji images in a slim
  dark bar, at uneven widths (10 to 21 pixels at the same size). That is also
  why the icons could never be evened out via the font size — they came from
  different font files. Windows now explicitly asks for **Segoe UI Symbol**:
  all fourteen glyphs monochrome, in the configured text colour, with half the
  spread. On Linux this was never a problem and nothing changes.

- **The overlay stayed German when you switched to English.** Changing the
  language gave you an English window and a German status bar:
  „8 Baupläne · Log ✓ · ohne Zusatzprogramm · geprüft", plus the waiting message and
  the autostart text. English versions of those strings had existed all along —
  nobody used them, the code kept assembling the German ones. On top of that
  the overlay never heard about a language change at all; only the settings
  window relabelled itself.
  The catalogue watch message „newly craftable in game“ had the same
  problem. Messages **already sitting in the bar** when you switched stayed
  German too — „Keine Log-Sicherungen gefunden", for one. They had been written
  into the line as finished sentences, frozen in the language of the moment;
  only a restart cleared them. Messages now carry their text key along and are
  rewritten on a language change — including the date, which reads differently
  in English (2026-08-22 rather than 22.08.2026).

- **The hint on the ▶ launch button overwrote the status bar.** It was the only
  one of the ten icons without a tooltip; instead it wrote into the status bar
  and afterwards restored a value that was never kept up to date — so a
  blueprint message was gone after the mouse passed over the icon.

- **The logo was missing from the finished build.** On „Update & About" the
  program loaded `assets/xharig.png`, but the build never packed that file — it
  never showed when starting from source, where the file is present.

- **The „ⓘ" on the overlay opened a separate window with its own update logic** —
  and that one had no restart button. Anyone going that way downloaded the new
  version and was then left with a sentence instead of a button. It now opens the
  main window on „What's new", with the „Update & About" tab right beside it.
  **One route instead of two.** Reported by Morkhan.
- **Stretched buttons only filled half the width.** Mostly affected the buttons
  below the two update boxes. Reported by Morkhan.

- **Updating through the info window never arrived.** Anyone using the green
  „ⓘ" on the overlay instead of the settings page only got the line „the new
  version runs on next start" — **and no button for it**. On Windows that line
  is not even true: a helper script only swaps the file once the program has
  quit, and gives up after two minutes. Anyone who kept playing ended up with no
  update at all. The same „⟳ Restart now" button as in the settings is now
  there. Reported by Morkhan.
- **A console window flashed up briefly during updates.** The helper script has
  run invisibly since v3.0.0 — the `taskkill` before it, which clears away an
  already running script, was overlooked. Reported by Morkhan.

- **Five failures used to happen silently.** If the settings, the watchlist, the
  „new" markers, the autostart entry or a saved report could not be written,
  nothing happened at all — the setting was simply back to its old value after a
  restart, and the error report said nothing. Those places now report.

- **The error report left the game language empty.** It showed only a dash even
  though detection worked perfectly — the query returned two values, the report
  expected one, and the error was swallowed silently. It now states what is being
  searched for in the log **and where the wording comes from**: the game's
  `global.ini` or the built-in table. That is the first question whenever someone
  says „it doesn't detect my blueprints".
- **Truncated descriptions in three places.** On a narrow window a few pixels
  were missing and the last characters fell off. Affected were the update
  channels, „Write details into mission text" and „How often to look".

- **The setup wizard did not remember the chosen text source.** It fetched and
  installed the texts but never stored the choice — afterwards none of the three
  sources was selected under „In-game details". Reported by Haldjas.
- **Updating on Windows spawned console windows.** The helper script that
  swaps the running `.exe` looped forever while the file was locked — and it
  stays locked until the program quits. Every further click on „get" started
  another window. It now gives up after two minutes, stays invisible, and an
  already running helper is stopped first.
- **„Check now" did not check.** The button showed „Looking for a new version …" and did
  nothing else. Anyone with a stale cache could not get out of it — one tester was still
  offered rc12 while running rc18. It now really asks, reports the result and updates the
  display.
- **Self-update took the Windows path on Linux** and reported „[Errno 2] No such file or
  directory: 'cmd'". The guard against foreign programs compared our own code against
  `APPDIR` — but PyInstaller extracts into a directory of its own, so the comparison always
  failed. The filename decides now.
- **Self-update could have overwritten other programs.** It treated any file the `APPIMAGE`
  environment variable pointed at as its own — and that variable is set in **every** program
  started from an AppImage. Now our own code must come from the matching `APPDIR`, and a
  second guard rejects any target whose filename does not belong to this program.
- **Self-update always failed on Linux.** The download went to `/tmp` and was installed
  with `os.replace()` — and on virtually every Linux `/tmp` is a separate filesystem.
  `os.replace` cannot move across filesystems; it ends in „[Errno 18] Invalid cross-device
  link". The comment in the code always promised „next to the running program" — now the
  code does too, and installing became atomic along the way.
- **Crash on the very first start** (`SIGSEGV`), reported by Bomb20. The wizard created its
  **own** Tk instance and destroyed it at the end; the overlay then created a second one.
  After the first is destroyed, fonts, images and pending callbacks live on pointing at a
  dead interpreter — whether that goes well is a matter of timing. His „it ran fine with
  debugging on" is the fingerprint of exactly that. There is now only **one** Tk instance in
  the whole program.
- **The `[SCBPW]` markers were visible in game.** The contract title read „Security
  Patrol**[SCBPW]** [BP 3/6]**[/SCBPW]**". They made sure inserted text could be removed
  exactly — but nobody wants to read that in their game. There is no marker in the text at
  all now: the **wording before the insertion** is remembered, and removing restores it.
  That is more precise than before. Verified with `tools/injektion_pruefen.py` against the
  real file: inserting and removing leaves all 743 passages character-for-character as they
  were.
- **In game only the number showed, not which blueprints.** A contract has one title but
  often a dozen descriptions — one for „to the ruin station", one for „to the distribution
  centre" and so on. The contract data names only **one** of them; the rest stayed empty.
  The title said „[BP 0/12]", and anyone opening the description to see *which* twelve
  found nothing. Measured: 51 Covalex descriptions in the game, 7 of them with details.
  They are now filled via the shared key prefix.
- **„Personal weapon" and „FPS weapon" were two groups for the same thing** — 87 under one
  key, two under the other.
- **„Rows in the overlay" had no effect.** The setting was saved and never read; the
  overlay used a fixed 200. The configured value now applies, with 20 as the default — no
  one collects 200 blueprints in one session anyway.
- **„Browse" opened no dialog** — neither for the Star Citizen folder nor for your own
  files. Both do now, and on Linux with the system's dialog instead of Tk's grey one.
- **The last blueprints in the list overlapped.** X11 uses 16-bit window coordinates; all
  722 in one frame come to about 33000 pixels, putting 16 rows past the limit. The list is
  now shown in blocks when needed — nothing is hidden.
- **The scrollbar could not be grabbed.** The handle was drawn with a minimum height but
  tested against the calculated one — hitting its lower half counted as „beside it".
- **The window started off-screen.** With no remembered position Tk placed it at `+0+0`;
  with a portrait monitor on the left there is no picture there. Startup and „Reset window
  position" now centre it on the main screen.
- **Autostart was out of sync between overlay and settings.** Both read their state only
  when drawn.
- **The window icon was missing from every finished build** — on both systems. The file
  was not shipped with the program at all.

### Thanks

This release owes a great deal to two testers who took the trouble not just to
notice problems, but to describe them precisely enough to be found:

- **Haldjas** (pr0) — the pop-up mode suggestion; plus the setup that
  failed on the running file, the console windows during updates, the missing
  tray icon, the crash after restarting, the font size that never reached the
  overlay, the text source the wizard forgot — and the observation that
  explained everything: „it stays on rc25".
- **Bomb20** (pr0) — the crash on the very first start (a bug only new users
  would ever have hit), the „check now" button that did nothing, and the note
  that the „German" text source translates the entire game.
- **Morkhan** (KRT) — the suggestion to launch Star Citizen straight from
  the tool.

The blueprint details are based on openly published contract data and on
**scmdb.net**.

## v2.0.0 - 2026-08-24

**The Windows overlay has become a standalone tool for Windows and Linux — and on
request it writes blueprint details straight into the game.**

Verified against a real Star Citizen installation, with both a German **and** an
English client.

### Own source

- **`Game.log` is the source.** Your collection is maintained by the tool itself; on
  first start the stored session logs are read. If a gap remains, the tool says so
  instead of presenting an incomplete list as complete.
- **The game language works itself out.** The in-game blueprint message is localised;
  the tool derives the wording from your own logs — it knows over 700 blueprint names,
  and where one appears in a log line, the text before it is the phrase. German and
  English are measured; other languages it figures out by itself.

### Blueprint list

- **Every blueprint to look up**, with search, filters and progress. Search covers name,
  category, class (`military`, `stealth`, `civilian`, …), manufacturer and grade.
- **Where each blueprint comes from** — faction, contract, required standing, payout
  **and where the contract can be picked up**.
- **Four sections** to show and hide: ship parts, FPS weapons, armor & clothing, other.
  Ordered by section rather than alphabetically.
- **Watchlist by click.** When a watched blueprint shows up the tool says so loudly —
  and removes the fulfilled wish by itself.

### Blueprint details in game

- **Every contract that awards blueprints** gets the list inside its mission text — with
  tick boxes: ticked for what you own, empty for what you lack. Plus a marker in the
  title (`[BP 2/3]`), visible in the contract list itself. **681 text spots**, German and
  English.
- **Several ways to get the base text:** a German translation,
  [StarStrings](https://github.com/MrKraken/StarStrings) by MrKraken — or the English
  originals from your own `Data.p4k`, with no download at all.
- **Undo is byte-exact.** StarStrings users keep it: its markup stays, ours is added.
- You are **asked**, never surprised. Nothing is preselected.
- **It stays current by itself.** On startup and every six hours after, the tool checks
  for a newer translation, newer blueprint data — or a `global.ini` that a game patch
  has replaced. All three are re-applied automatically.
  - **Why this is not a nicety:** every translation update and every patch rewrites the
    file, so the details are simply **gone** — and after a patch, contracts award
    different blueprints. Neither is noticeable, because the game runs fine either way.
    Without this check you eventually play on wrong data.
  - Only what the player set up themselves is ever touched.

### Using it

- **Setup wizard** in five steps, repeatable at any time — and a **settings window** for
  everything at once.
- **German and English**, switchable, effective immediately.
- Hover explanations on every icon, adjustable opacity (which matters with a single
  screen), sound, autostart.
- **Update notice with a version history** — including releases you skipped.

### Distribution

- **Ready-made files for both systems**, built by GitHub on every version tag. The
  AppImage is built in an Ubuntu 22.04 container so it starts on common systems.
- ⚠️ **Important for Arch, Fedora and openSUSE:** that same container was also a trap.
  The bundled Python looked for its certificate store under the Ubuntu path
  `/usr/lib/ssl`, which does not exist there — **every** HTTPS connection failed
  silently. No blueprint catalogue, no translation, no update notice; the program
  started but could load nothing. The program now looks for the store in all the usual
  places. On Ubuntu and Debian this never showed up.
- **Nothing third-party is bundled.** The blueprint catalogue (scmdb), the translation
  and StarStrings are fetched at runtime, from their own addresses, on your machine.

### Thanks

The in-game blueprint details build on openly published contract data (813
contracts, German and English) and on **scmdb.net**.
Without either, this release would not exist.

## v2.0.0-rc1 - 2026-08-24

> **A pre-release for testing.** Feature-complete and thoroughly tested, but never
> yet run against a real Star Citizen installation other than the author's — that
> is what testers help with. Feedback welcome as an [issue](../../issues).

**The Windows overlay has become a standalone tool for Windows and Linux.** The
blueprint inventory is kept by the tool itself, and for most blueprints it now says where to get them.

### Added

- **Runs on Linux.** One codebase for both systems, not a second branch. Where files live is decided in one place (`scbp/pfade.py`): `%APPDATA%` and `C:\Program Files` on Windows, `~/.config` and the Wine prefix on Linux (searched where lug-helper, Lutris, Bottles and Heroic put their installations).
- **Its own blueprint inventory** (`bestand.json`), with a note where each entry came from. Written via a temporary file and a rename, so a crash mid-write cannot corrupt it; the previous state is kept as a backup.
- **Catch-up on start.** The stored logs of earlier sessions are read and quietly added — nothing is lost if you played without the watcher running. On the very first start the *current* log is read from the beginning too, otherwise the session in progress would be the one gap.
- **An honest gap notice.** If the stored logs do not reach back to the last known state, the watcher says so as its own line (ℹ) instead of passing off an incomplete list as your inventory. That is what the tick-off list is for.
- **Blueprint catalogue with origins** (`scbp/katalog.py`). 714 blueprints; for 655 of them it lists faction, contract, required standing with reputation points, payout in aUEC and reputation gain — sorted by the easiest route, at most three sources each. The 12 MB source dump is not kept but boiled down to 347 KB, fetched once per game version with retries.
- **Management window** (`scbp/bestandsfenster.py`): searchable list grouped by type, filters *all / owned / missing*, progress count, tick entries with a click, expand origins with a click.
- **Watchlist by click** (`scbp/merkliste.py`). The star turns any entry into a wish — when it appears the watcher announces it in gold. **Fulfilled wishes remove themselves** once the blueprint reaches your inventory. Externally added patterns keep working.
- **Setup wizard** (`scbp/assistent.py`) — four steps, **repeatable at any time** from the title bar. Language, finding Star Citizen (with a browse button and validation *as you type* — any level works, even the `Game.log` itself), collecting past blueprints, done. Repeatability is deliberate: someone who is not comfortable with computers should be able to redo something without knowing which menu it hides in.
- **German and English, switchable** (`scbp/sprache.py`). The default follows the system, but the `sprache` field in `einstellungen.json` overrides it — running an English system and still wanting to read German is a legitimate choice. Switching takes effect immediately.
- **The tool works out the in-game language by itself.** The blueprint message in the log is localised; only the German wording had ever been measured, the English ones were guesses and other languages were not covered at all. It now derives the phrase from your own logs: it knows over 700 blueprint names — if a log line contains one, the text in front of it is the phrase. Two distinct matches are required so coincidence is ruled out. Verified against an invented French build.
- **Update notice and version history** (`scbp/aktualisierung.py`, `scbp/versionsfenster.py`). The tool checks at most once a day; when something new exists, ⓘ in the title bar turns green. Behind it is the version history — **including older releases**, so you can read what you skipped. Downloads come from `github.com` only; anything else is refused.
- **Ready-made files for both systems, built by GitHub** on every version tag. The Linux build runs in an Ubuntu 22.04 container (glibc 2.35) — built against a newer glibc it would not start on common systems at all. The build aborts if the tag and `__version__` disagree.
- **Own paths can be entered** (`einstellungen.json`), and the file is created automatically with the searched locations listed next to each field. Check interval and sound are configurable too.
- **Start script for Linux** (`SC-BP-Watcher starten.sh`), which checks for `tkinter` first and names the right package per distribution.
- **Self-test** (`tools/selbsttest.py`) that reconstructs an installation in a throwaway folder and works through the known pitfalls.
- **Project page in English and German** — English is the default page, German is one click away at the top.

### Fixed

- **The watcher would have crashed on start under Linux.** The `size_nw_se` mouse cursor on the resize handle only exists on Windows; elsewhere Tk raises an error before the window ever appears.
- **Window position from someone else's machine.** The remembered position was applied unchecked. On a machine with a different monitor setup the window sat outside every screen — invisible, and on macOS it took the program down with it. It is now checked for plausibility, and the built-in default carries **no position at all**, only a size. Where the overlay belongs is something everyone drags into place themselves.
- **Endless loop without the helper program.** On start the watcher waited until its file became readable — without the helper program, forever. Under Linux it would never have come up.
- **The catalogue watch did nothing without the helper program.** "What became newly craftable" depended on a file of the helper program. Without it, the scmdb data now takes over.
- **Sound without `winsound`.** That module does not exist on Linux; tkinter rings the bell there instead.

### Changed

- **The status line shows your own inventory**, not the helper program's count, and whether it is working with or without the helper program. Reason: the helper program demonstrably counts too low — the P4-AR Rifle is missing from it although the Fabricator lists it as owned. Starter blueprints were never "received" and appear in no log. Its number is a lower bound, not an inventory.
- **Starting no longer requires the file of the helper program**, only that Star Citizen itself is found. If it is not, the wizard **asks** — instead of showing a message and quitting, which would have meant editing a JSON file by hand and restarting. Nobody does that.
- **Brand colour** moved to `#9ce430`; the overlay was still running on the pre-logo-change green.

### Removed

- **The "build the EXE yourself" script.** Since GitHub builds the files, nobody needs it — and it had already gone stale: built without `--add-data`, the resulting executable would have had neither the changelog nor the catalogue data.

## v1.5.0 - 2026-08-11

### Added

- **Value fallback via scmdb.net.** When the catalogue of the helper program does not know an item, the watcher now takes type, size, grade, class and manufacturer from scmdb's crafting data (`versions.json` → `crafting_items-<version>.json`). Blueprints missing from the catalogue finally get a tag too — QuadraCell, FR-66 and the skin variants among them. Plain `urllib` from the standard library, no extra package.
  - Cached locally; refetched only when a **new game version** appears (checked every 6 hours).
  - Without a connection the last state applies, without a cache everything behaves as before v1.5.0 — the watcher never aborts over it.
  - Can be switched off with `SC_BP_NO_NET=1`.
- **Start with Windows — voluntarily.** New `⏻` switch in the title bar (green = on, grey = off). It adds or removes an entry under `HKCU\…\CurrentVersion\Run`. Nothing is enabled without asking, and the state lives only in the registry — there is no second source of truth to drift apart from.
  - Started from source it registers `pythonw.exe`, not `python.exe`: otherwise a console window would sit open after every login and steal focus from the game.
- **New app icon.** Dark round emblem in Xharig green: segmented scanner ring, blueprint sheet with a cube, horizontal scan beam. Built from two artworks — a detailed one from 40 pixels up and a **simplified one for 16–32 pixels** (solid cube instead of wireframe, no corner brackets). A single motif across all sizes would have turned to mush when small.

### Worth knowing

- **Order of precedence:** `bp-overrides.json` → catalogue of the helper program / game data → scmdb. scmdb only fills gaps and never overrides. Reason: a comparison against 56 messages from the game log produced **55 exact matches** on size, grade and class — but for the *Elsen* cooler scmdb says grade A while both the game log *and* `components.ini` agree on B (the manufacturer is wrong there too). An excellent source, but not an infallible one.
- **The scmdb data is deliberately NOT bundled.** It is fetched on the user's machine directly from scmdb.net, the way a browser would. scmdb is licensed CC BY-NC-ND 4.0; shipping a copy would be redistribution and would conflict with that licence as well as this project's GPL. Requests carry an honest identifier so the operator can see who is asking.
- **Armour and FPS weapons still get no tag.** scmdb assigns `size` and `grade` to every item, helmets included — taken at face value, every piece of armour would carry an invented "Grade A, Size 1". Class and grade are therefore only used when scmdb lists a `componentClass` (actual ship components); ship weapons get size only.

## v1.4.0 - 2026-08-02

### Changed

- **Licence changed from MIT to GNU GPL v3.0** (version 3 only, `SPDX-License-Identifier: GPL-3.0-only`). The source is being opened: a single public repository instead of the planned split into a private source and a public distribution repository. The GPL lets anyone use and modify the code, but requires the source to come along under the same licence when distributed.
- `README.en.md`: new **"Star Citizen Fan Content"** section with the wording required by RSI and a link to the official page — a prerequisite for public distribution.

### Fixed

- **Hard-coded local path removed.** `OVERRIDES_FILE` pointed at a directory that only exists on the developer's machine — for everybody else it led nowhere, and opening the source would have made the path public. The optional overrides file is now looked for in the user's own folder; a different location can be given via `SC_BP_OVERRIDES`. With neither, the catalogue of the helper program applies unchanged.

## v1.3.0 - 2026-07-31

### Added

- **Catalogue watch — reports what became NEWLY craftable in the game.** Until now the watcher only reported what *you* unlocked. It now also keeps an eye on `bp_item_types.json`, the list of everything that has a blueprint at all. It is refreshed with each patch; when something is added it appears as 🔵 **newly craftable**. That way you notice when CIG adds an item that simply had no blueprint before.
- **Watchlist for wanted items:** if `watchlist.json` exists, matches from it are announced prominently in gold with ⭐ and their own sound (`<title> — now craftable!`). Format: `{"eintraege": [{"titel": "…", "muster": ["substring", …]}]}`, patterns lowercase, matched as substrings. Without the file the watcher simply reports every addition.
- The comparison state lives in `catalog-seen.json` and **survives restarts** — otherwise half the catalogue would arrive as "new" after every start. The very first start only establishes the baseline and reports nothing.

### Fixed

- **Widening the window did nothing:** the list width was hard-coded at `312` pixels. Dragging the window wider still gave you the same narrow content — long blueprint names stayed cut off. The list now follows every resize; long subtitles wrap instead of disappearing off the edge.
- **Default size** raised from `341x1098` to `440x1098` (the right edge stays put) so the longer catalogue-watch messages fit without wrapping.

### Notes

- The catalogue file is read only **once a minute**, and even then only if its timestamp changed — it only ever changes with patches.
- Catalogue lines are notifications only: they are never confirmed to 🟢, because they have nothing to do with your own unlocks.
- The watcher keeps its catalogue state in a **separate** file — so a second tool working on the same data cannot steal its notification.

## v1.2.0 - 2026-07-30

### Added

- **Instant reporting from `Game.log`:** the watcher now reads Star Citizen's log itself and shows a new blueprint **within seconds** instead of waiting for the export of the helper program. Background: the export file is rewritten only every few minutes — measured on 2026-07-30, **2.5 minutes** passed between the unlock in game (21:23:49) and the export (21:26:24). Reading the log closes exactly that gap.
- **Two-stage display:** blueprints freshly read from the log appear as 🟡 **provisional**; once the helper program catches up, the line is confirmed to 🟢 and refreshed with its data. The file of the helper program remains the authoritative source — type, size, grade and class still come from its catalogue.
- **Name matching between log and helper program:** ship components appear in the log with a suffix (`7CA 'Nargun' (Civ/3/A)`) and without it in the helper program — the suffix is stripped (and doubles as a fallback for the `M/A/1` tag if an item is not yet in the catalogue after a patch). Genuine name brackets such as `(30 cap)` or `Singe Cannon (S2)` are left alone. Where translations differ (seen: `(12 Schuss)` in the log versus `(12 cap)` in the helper program), a fallback match without the bracket applies — but only when it is unambiguous. Verified against all 127 stored log backups: 148 blueprint messages, 147 exact matches, the remaining one via the fallback.
- **Automatic log discovery** and detection of a game restart (rotated log).
- **Status line** now also shows whether the log is being read.

### Fixed

- **"Newest on top" never worked:** new lines were inserted using `winfo_children()` — that is the order of *creation*, not the order in the window. From the third entry on, every new arrival ended up **below** the older ones. `pack_slaves()` is used now.
- **`MAX_ROWS` had no effect:** the setting was documented in the README but never applied in the code — the list grew without limit. The oldest lines beyond `MAX_ROWS` (default 200) are now dropped.
- **Type lookup refreshes itself:** if a just-unlocked item is not yet in `bp_item_types.json`, the file is reloaded once instead of immediately showing `—`.

### Notes

- Log reading recognises the **German** in-game message. With another game language it does not apply — the tool then behaves as before. *(Resolved in v2.0.0: the wording is now worked out automatically.)*
- Still read-only: `Game.log` is only ever read, never modified.

## v1.1.0 - 2026-07-19

### Added

- **Size / grade / class per blueprint** as a compact `class/grade/size` tag, e.g. `M/A/1` (Military · Grade A · Size 1). Letters: **M** Military, **S** Stealth, **I** Industrial, **C** Civilian, **K** Competition. Ship weapons only have a size → `–/–/2`; FPS weapons and armour have none of it → no tag. Data from the catalogue of the helper program plus manual corrections from `bp-overrides.json` (which take precedence).
- **The window remembers position and size:** on moving, resizing and closing, the geometry is saved and restored on the next start.

### Changed

- **Default start position** is now the upper monitor rather than the gaming monitor, so you no longer tab out of Star Citizen by accident. *(Removed again in v2.0.0 — a fixed position from someone else's setup is invisible on yours.)*

## v1.0.3 - 2026-06-29

### Added

- **GitHub release** with the finished `SC-BP-Watcher.exe` attached — download, double-click, done (no Python, no building it yourself)

### Changed

- README: "download the ready-made `.exe`" is now the **recommended** way to start

## v1.0.2 - 2026-06-29

### Added

- **App icon** in the Xharig style (dark background, Xharig green, scope ring with a "new" dot) — `icon.ico` for the executable, `assets/icon.png` as a preview
- The executable is now built with the icon
- The window and taskbar icon is also set when starting from source
- Reproducible icon generator (needs Pillow, which the tool itself does not)

## v1.0.1 - 2026-06-29

### Added

- **A note** that SC BP Watcher is an independent, unofficial companion tool

### Changed

- The prerequisites highlighted at the top of the README

## v1.0.0 - 2026-06-29

First release.

### Added

- Live overlay (borderless, always on top, translucent) showing new Star Citizen blueprints in real time
- Background monitoring of `sc_bp_erledigt.json` (3-second interval, its own thread)
- Per arrival: 🟢 name · type · time, newest on top
- Sound on every new blueprint
- Window movable (title bar) and resizable (◢ handle), clear the list (🗑), close (✕)
- Type shown in whichever language the source provides
- Automatic path discovery
- Start via a batch file (no console window) or as a standalone executable
