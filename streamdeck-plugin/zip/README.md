# VerseKit for Stream Deck: profiles

Deutsch: LIESMICH.md

### What you need to know
Profiles for VerseKit 5.15.0 (profile edition 13). The plugin brings them itself. There is nothing to download or import by hand.

- **The game keys go through the game.** What Star Citizen 5.0 takes as an action, the plugin triggers directly, without a key press and also when the game window is not in front. You enter no keys in the game for this.
- **They also work without VerseKit.** Game actions, the values from the game telemetry and the push-to-talk keys go straight from the plugin, even when VerseKit is closed. Only the keys of VerseKit itself (open pages, overlay, main window and the like) need VerseKit running.
- **Only the push-to-talk keys are a real key press**, so that the microphone opens when you press and not only when you let go.
- **Profile through VerseKit.** "Set up Stream Deck" in VerseKit installs the plugin, and the plugin offers each connected Stream Deck its own profile: the Stream Deck software asks "Install profile?", one device after the other if you have several. Every shipped profile carries the VerseKit version in its name.
- **The consent for the game** is asked for by "Set up": VerseKit writes the two lines for the game telemetry and the triggering of actions into the `user.cfg` after you said yes. You do not have to touch the file.
- **Seven colours.** The key "Colour" steps through the main colours (with amber). Warnings stay orange, with amber they turn yellow, and red stays red.
- **Back to your own profile:** with the key "Back" in the VerseKit profile. You set nothing up. On the Stream Deck + XL, the XL and every deck with 8 × 4 keys it is in the top row of the page "VerseKit" (overview). On the MK.2, the Mini and the smaller sizes it is on the "Overview" of the VerseKit area too. On the Neo and Plus it is on the right of the page with "Map" and "mobiGlas", which every area has.
- **From your own profile to the VerseKit profile:** Drag the key "Open VerseKit profile" from the category VerseKit onto your own profile, also as a step of a multi action. With "Back" you return to your profile.
- On the sub page "More" of the page VerseKit, "Website" and "GitHub" open the website and the GitHub project in the browser, "Guide" opens the Stream Deck page of the VerseKit website with this guide and "FAQ" its section with the frequent questions.

### No Stream Deck?

You do not necessarily need a Stream Deck. A phone or tablet works without any Stream Deck, and on the screen there is the virtual Stream Deck by Elgato.

#### 1. Phone or tablet instead of a Stream Deck

- **Stream Deck Mobile:** Elgato's app works together with the Stream Deck software on your PC and is free with 6 keys. VerseKit brings the 3 × 2 profile for that. With Stream Deck Mobile Pro up to 64 keys are possible, then the profiles 3 × 4, 5 × 3 and 8 × 4 fit too.
- **Touch Portal:** It also turns a phone or tablet into a key pad. VerseKit brings the plugin and four ready-made pages. This needs Windows and the Pro version of Touch Portal.

[Set up VerseKit with Touch Portal](https://versekit.xharig.com/touchportal/)

[Elgato: use Stream Deck Mobile for free](https://www.elgato.com/explorer/products/stream-deck/how-you-can-use-stream-deck-for-free/)

#### 2. Virtual Stream Deck on the screen

**Important first:** It does not work without any device at all. You can only use the virtual Stream Deck if one of these devices was connected at least once in the last 30 days: a Stream Deck, Stream Deck Mobile with a Pro licence, a Corsair Scimitar Elite Wireless SE or a Corsair Xeneon Edge. You also need Stream Deck 7.0 or newer and Windows 11 or macOS 13 or newer.

**Tip:** Plugging in a Stream Deck at least once every 30 days is enough, and the cheapest model will do.

1. **Add it:** At the top left of the Stream Deck window, click the device name and choose “Add Virtual Device”.
2. **Set the size:** Click the slider symbol to the right of the name “Virtual Stream Deck” and set the size under “Grid”, for example 8 × 4. A new deck starts at 3 × 2.
3. **Set up in VerseKit:** Open the page “Keys & Stream Deck” and click “Set up Stream Deck”.
4. **Accept the profile:** Answer the question “Install profile?” with yes.

![At the top left of the Stream Deck software (German) the list of devices, an arrow points to “Add Virtual Device”](https://versekit.xharig.com/assets/streamdeck/virtuell-hinzufuegen.png)

![The Stream Deck software (German): an arrow points to the slider symbol next to the name “Virtual Stream Deck”, below it the field “Raster” (Grid) with 8 × 4](https://versekit.xharig.com/assets/streamdeck/virtuell-raster.png)

VerseKit brings a profile for four sizes: 8 × 4, 5 × 3, 3 × 4 and 3 × 2.

![The VerseKit profiles in the four sizes 8 × 4, 5 × 3, 3 × 4 and 3 × 2](https://versekit.xharig.com/assets/streamdeck/virtuell-groessen.png)

[Elgato: add a virtual Stream Deck](https://help.elgato.com/hc/en-us/articles/35492041288337-Elgato-Stream-Deck-How-to-Add-and-Remove-a-Virtual-Device-Virtual-Stream-Deck)

### Your own layout

You do not like our layout? Then build your own. This works with the virtual Stream Deck just as with every real device.

#### 1. Copy our profile

1. In the Stream Deck window, click the name of the profile at the top left below the device name and choose “Edit Profiles…”.
2. Right-click your VerseKit profile there and choose “Duplicate”.
3. Give the copy a name of its own with “Rename”, for example “My layout”. The original stays as it is.

![At the top left of the Stream Deck software the list of profiles, an arrow points to “Edit Profiles”](https://versekit.xharig.com/assets/streamdeck/eigenes-profil-en.png)

![The settings with the profiles (German), an arrow points to “Duplicate” in the menu of a profile](https://versekit.xharig.com/assets/streamdeck/eigenes-duplizieren.png)

The pictures show the Stream Deck software in German.

#### 2. Replace the keys that switch pages

**Important:** Our keys that switch pages belong to the original. These are the areas, the keys of the selection pages, “More ›” and the arrows to turn pages. In a copy they lead back to the original, and a freshly dragged “Switch page” only shows a warning sign when pressed.

1. In VerseKit, on the page “Keys & Stream Deck”, turn off the switches “VerseKit profile when the game starts” and “Switch page automatically”. Otherwise VerseKit takes you away from your profile.
2. In your copy, delete all keys that switch pages, on every page. As long as one of them is left, the copy can jump to the original when you open it.
3. In their place drag the key “Go to Page” or “Next Page” of Stream Deck. You find it with the search field on the right. For “Go to Page” you set under “Page” at the bottom where it jumps.

![The search for “seite” (1), below it “Go to Page” (2), being dragged onto an empty slot (3)](https://versekit.xharig.com/assets/streamdeck/eigenes-gehe-zu-seite.png)

![The settings of the key “Go to Page”, an arrow points to the field “Page”](https://versekit.xharig.com/assets/streamdeck/eigenes-seite-einstellen.png)

In the first picture you type “page” into the search field at 1, take “Go to Page” at 2 and drag it onto the slot at 3. In the second picture you set the target under “Page”.

Our large profiles have many pages. If you only need a few, an empty profile is quicker (step 4).

#### 3. Move keys, delete them and get new ones

1. To move a key, drag it onto another slot. To delete it, right-click it and choose “Delete”. The trash can at the bottom right of its settings works too.
2. New keys are on the right in the tab “Actions” in the group “VerseKit”. Drag them onto an empty slot.
3. For a key of the game take “Game action”, for values and warning lamps “Telemetry value”. What the key does or shows you choose in its settings at the bottom.

#### 4. Start from an empty profile

1. Click the name of the profile at the top left and choose “New Profile”.
2. Drag the keys from the group “VerseKit” onto the empty slots.
3. You add another page with the plus sign under the device.
4. To move between the pages take “Go to Page” or “Next Page” of Stream Deck.

Here too you turn off the two switches from step 2 in VerseKit.

#### 5. Change the size of the virtual deck

Click the slider symbol to the right of “Virtual Stream Deck” and set columns and rows under “Grid”. A picture of it is under “No Stream Deck?”. VerseKit leaves your own profile without our page keys alone when you do this.

#### 6. What happens with an update of VerseKit

- Your copy stays as it is. VerseKit only reads the profiles of the Stream Deck software and writes nothing into them.
- A new edition of our profiles comes as a profile of its own next to it, and the Stream Deck software asks “Install profile?” for it.
- New keys do not appear in your copy by themselves. You get them from the list.
- The pictures on the VerseKit keys are painted by the plugin. They can look different after an update.

### Which profile for which device?
The plugin offers every device its own profile, in the language of VerseKit (German or English). Pick your device to see what it carries.

| Device | What the profile carries |
|---|---|
| Stream Deck XL (8 × 4 keys) | Pages by task with value keys, warning lamps and switches. |
| Stream Deck Mobile and virtual Stream Deck (3 × 2, 3 × 4, 5 × 3 or 8 × 4 keys) | At 8 × 4 the same pages as the XL, at 5 × 3 as the MK.2, at 3 × 2 as the Mini. 3 × 4 has an order of its own for upright use: the four areas on the left, “Accept” and “Decline” at the bottom of every page. |
| Stream Deck MK.2 and standard (15 keys) | The pages by task with selection pages. Flight, Work and On foot on the left, VerseKit on the selection pages, “Accept” and “Decline” on every page. |
| Stream Deck Neo (8 keys) | The pages by task. The top left key pages through the pages of a task. |
| Stream Deck Mini (6 keys, only the most important keys) | The pages by task with selection pages. The top left key is the area, a start page leads to all four areas. |
| Stream Deck + (8 keys and 4 dials) | The pages of the Neo and four dials on every page. |
| Stream Deck + XL (9 × 4 keys and 6 dials) | The XL keys in columns 1 to 8, a ninth column and the six dials (section "Stream Deck + XL" below). |

The Stream Deck + XL is a different device from the Stream Deck XL. Not every device is tried yet. Please report problems with device and language in the Discord.

### Set up
1. **Click "Set up Stream Deck" in VerseKit** (page "Keys & Stream Deck"). VerseKit installs the plugin.
2. **Install the profile:** the Stream Deck software asks "Install profile?" for each connected device. Say yes. A device plugged in later gets its profile with "Install profile" in its row.
3. **Give the consent:** "Set up" asks whether VerseKit may write the lines for the game telemetry and the triggering of actions into `user.cfg`. Click "Turn on now". While the game is running, VerseKit writes them after you close it. They count from the next start of the game. If they are missing, a hint with the same button appears on "Keys & Stream Deck" › "Stream Deck".
4. **Open with the game:** the profile is linked to `StarCitizen.exe` and opens with the game. If the deck jumps to another profile whenever you change windows outside the game, one of your own profiles is set as "Default" for all programs. Remove "Default" from it or pick VerseKit by hand.

**Another size on Mobile and the virtual Stream Deck:** the plugin takes the largest profile that fits the size you set. When you change the size, the deck goes to the same page of the profile that fits. The first time for each size the Stream Deck software asks "Install profile?" once. This needs Stream Deck 7.0 or newer. How to add a virtual deck is described under “No Stream Deck?”.

**Several Stream Decks:** "Set up" offers each connected device its profile one after another. A device plugged in later gets it with "Install profile" in its row.

![The hint in VerseKit with the button "Turn on now" (for step 3)](https://versekit.xharig.com/assets/streamdeck/freigabe.png)

### Change keys and dials yourself
You can change every key and every dial. You do it in the Stream Deck software on your computer, not in VerseKit. You need no experience: every step below is one action.

#### 1. Find the new profile after an update
1. Open the Stream Deck software on your computer.
2. At the top left your device is shown large, directly below it the profile, both with an arrow to open the list. If you have several devices, choose your device first. Then click the arrow at the profile.
3. Look for the profile that starts with "VerseKit" and carries the new version, for example "VerseKit Plus XL 5.14". The software leaves your old profile alone and adds the new one next to it. If the name exists already, the new one carries an addition such as "Copy".
4. Try the new profile. Your own changes are only in the old one.
5. Delete the old one only when you like the new one: click the arrow at the profile, choose "Edit Profiles …" and delete the old profile there. The software asks to confirm ("Are you sure you want to delete this profile?"), confirm it.

![Top left in the Stream Deck software: the device name and below it the open list of profiles, two of them from VerseKit](https://versekit.xharig.com/assets/streamdeck/anleitung-profil.png)

The pictures show the Stream Deck software in German.

#### 2. Add a key
1. At the top right of the Stream Deck software choose the tab "Actions". Below it is a search field with the list of actions.
2. Under the search field choose the switch "Keys". As an example type "crime" into the search field: the key "CrimeStat" appears. If "Dials" is chosen the list stays empty, because "CrimeStat" is only a key. If you cannot find an action, check whether "Keys" or "Dials" is chosen.
3. Without a search, open the group "VerseKit". It holds every VerseKit key, for example "Switch page", "Game action", "Emote" and "Telemetry value".
4. Drag the action (in the example "CrimeStat") with the mouse onto an empty slot of your device.
5. Click the key if you want to set something. Its settings are at the bottom, with the field "Title" at the top. As long as no key is clicked it says "Select a key to configure its action."

#### 3. Swap, move or delete a key
1. To delete: click the key and then, at the bottom right next to the name of the action, the trash can. The software may ask ("Are you sure you want to delete this action?"), confirm it. The slot is empty afterwards.
2. A second way to delete: right-click the key and choose "Delete". "Cut", "Copy" and "Duplicate" are there too.
3. To swap: drag the new action onto the empty slot afterwards.
4. To move: drag the key onto another slot.
5. To get it back: your old profile keeps your old layout. You get the factory layout back in VerseKit on the page "Keys & Stream Deck" with "Install profile" in the row of your device. The Stream Deck software then asks whether to install the profile.

#### 4. Assign a dial (Stream Deck + and + XL)
1. At the top right of the Stream Deck software choose the tab "Actions" and under the search field the switch "Dials".
2. On "Dials" only actions for dials appear. If you cannot find an action, check whether "Keys" or "Dials" is chosen: a pure key such as "CrimeStat" is not there.
3. Drag an action from the group "VerseKit" onto a dial. Only actions a dial can do appear: "Pilot", "Contract card", "Navigation", "Instruments", "Game action", "Emote", "Telemetry value" and more.
4. Click the dial. Its settings are at the bottom.
5. For "Pilot", "Contract card", "Navigation" and "Instruments" choose under "Tab at start" which tab appears first.
6. In use, turning and tapping the field switch the tab, pressing changes the view.

![The list of actions on "Dials" with the group "VerseKit" open](https://versekit.xharig.com/assets/streamdeck/anleitung-regler-liste.png)

![The settings of the dial "Pilot" with "Tab at start"](https://versekit.xharig.com/assets/streamdeck/anleitung-regler-einstellungen.png)

The pictures show the Stream Deck software in German.

#### 5. Switch the page and pick a game action
1. You add a new page with the plus sign under the device.
2. For a page switch drag the key "Go to Page" of Stream Deck (use the search field) onto a key and click it.
3. Under "Page" set the page the key should jump to. Our key "Switch page" belongs to the VerseKit profile and has no choice.
4. For a key of the game drag the action "Game action" onto a key and click it.
5. Under "Game action" type into the field "Search …" and then choose the action of the game under "Pick an action".
6. You need no key in the game for the action: the plugin triggers it directly through the game. If the key shows "NOT ENABLED", follow section 7.

#### 6. Keep your own picture
1. Give the key your own picture in the Stream Deck software.
2. Click the key.
3. Turn on "Keep my own picture" at the bottom.
4. VerseKit then no longer paints this key: your picture stays, VerseKit no longer shows symbol, name and state there.

#### 7. Allow the actions in the game
The keys for game actions go through the game telemetry. If a key shows "NOT ENABLED" or does nothing, do this:

1. In VerseKit click "Turn on now" under "Keys & Stream Deck" › "Stream Deck".
2. Close the game and start it again.
3. If still nothing happens: press Esc in the game and choose "Options".
4. Open the tab "Comms, FOIP, VR & Head Tracking" (German "Komms, FOIP, VR & Head-Tracking").
5. At the very bottom set "Game Telemetry Actions" ("Spieltelemetrie-Aktionen") to "Yes".

#### 8. Change the colours
There are two ways: the key "Color" on the device for a quick choice, and the settings in the Stream Deck software for everything exact.

Quickly on the device:

1. Press "VerseKit" (bottom left on the Stream Deck + XL). A second press leads to the page "More". On the other devices the key is on the page "More" of the VerseKit area too.
2. Press "Color" (on the Stream Deck + XL top row, fourth key from the left). Each press moves all VerseKit keys and dials on by one colour: green, blue, turquoise, violet, pink, white, amber.
3. If you deleted the key, drag "Choose color" from the group "VerseKit" onto an empty slot.

Exactly in the Stream Deck software:

1. Click a VerseKit key or a dial and scroll down to the colours in the settings at the bottom.
2. "Colour of this key": "Own colour" colours only this one, "Like all keys" takes it back.
3. "Colours of all keys": choose "Colourful (by kind, as the profiles)", "One colour for all" or "Choose per kind". Below, click a colour field. The last field opens the free colour picker.
4. As long as you never chose anything, the list shows "Colourful" although all keys are green. If you really want colourful, choose "One colour for all" first and then "Colourful".

What counts:

- A key's own colour always comes first.
- The key "Color" and "Colours of all keys" change the same setting, the last choice counts. The key switches it to "One colour for all".
- With "One colour for all" the weapon keys, red otherwise, get this colour too. Yellow for warnings and red for errors always stay.
- Keys of the Stream Deck software itself (page changes, hotkeys, websites) keep their picture.

![The settings "Colour of this key" and "Colours of all keys" with the colour fields](https://versekit.xharig.com/assets/streamdeck/anleitung-farben.png)

The picture shows the Stream Deck software in German.

### Push-to-talk keys
The push-to-talk keys press the key that stands for the action in your key bindings of the game. Enter nothing else: all other actions, emotes included, the game takes through its telemetry, so no keys have to be entered in the game for them.

### Stream Deck + XL
Columns 1 to 8 carry the keys of the XL, new are the ninth column and the six dials (turn left, turn right, press, and each dial's strip says what it does).

The dials: Pilot, Place, Contract, Instruments, Ship, Performance, VerseKit and, on the page Body, the vitals. Dials that only show something never trigger a game action. Not yet tried on every device: whether the dials send left and right the right way round and whether pressing the dial arrives. Please report if something is swapped.

### Where am I?
On the Stream Deck + XL the areas on the left (Flight, Work, On Foot, VerseKit) switch between the groups of pages.

The XL, and Stream Deck Mobile and the virtual deck at 8 × 4, have the same four areas on the left, with one selection page for each area:

1. The first press on an area opens its selection page. Every page has a large key of its own there.
2. The next press on the same area opens its first page.
3. Every further press turns to the next page, and after the last one to the first again.
4. Hold the key and you get back to the selection page.

The dots on the key show which page you are on. You don't have to turn pages: every page also opens directly from the keys of the selection page.

On the smaller devices it works the same way, with fewer keys:

- **MK.2 and 5 × 3:** Flight, Work and On foot are on the left. “VerseKit” is at the bottom middle of every selection page.
- **3 × 4:** All four areas are on the left. Where a selection does not fit one page, “More ›” leads to the next one.
- **Mini and 3 × 2:** Only the area you are in is at the top left. Hold it to get to the selection page, hold it there once more to get to the start page with all four areas, “Accept” and “Decline”.
- **Neo and Plus:** The top left key pages through the pages of a task.

A page that does not fit the keys is split: you turn through it with the area, and the dots show where you are. The profile version stands in the name of the profile in the Stream Deck software.

### Frequently asked questions

#### Where are the new keys and dials after the update?
The Stream Deck software does not change your old profile. The new keys and dials are in the new profile that starts with "VerseKit", next to the old one. Choose it at the top left in the Stream Deck software. Your own changes stay in the old profile until you delete it.

[Find the new profile, step by step](https://versekit.xharig.com/streamdeck/#selbst-aendern)

#### How do I swap a key?
Open the Stream Deck software, click the key and then the trash can at the bottom right (or right-click › "Delete"). Then drag the new action from the group "VerseKit" onto the empty slot. If you cannot find an action, check under the search field whether "Keys" or "Dials" is chosen: a key such as "CrimeStat" does not appear on "Dials".

[Change keys and dials yourself](https://versekit.xharig.com/streamdeck/#selbst-aendern)

#### A key does nothing in the game
Check in this order: is the Stream Deck software running? Is the plugin installed ("Set up Stream Deck" in VerseKit)? Is the consent for the game given (hint "Turn on now" in VerseKit, then a restart of the game)? Does the key show "NOT ENABLED" or a plug icon (see below)?

#### How do I get back to my own profile?
Press the key "Back". It is the action "Switch Profile" of the Stream Deck software without a target and comes ready in the VerseKit profile. If you always want one certain profile, click the key in the Stream Deck software and pick it at "Profile".

#### What happens when I quit Star Citizen?
You get back to your own profile with the key "Back". Entering the profile opens the "On foot" page, and in the running game the page of your seat if VerseKit knows it and automatic pages are on.

#### I have several VerseKit profiles
The Stream Deck software puts a new profile beside the old one, and a plugin may neither delete profiles nor unlink them from the game. Delete old VerseKit profiles yourself in the Stream Deck software, otherwise the old one may appear when the game starts. The name of the new profile carries the VerseKit version that installed it.

#### A key says "NOT ENABLED"
Star Citizen may not take the action from VerseKit yet. In VerseKit, "Keys & Stream Deck" › "Stream Deck", click "Turn on now" and restart the game.

![The hint in VerseKit with the button "Turn on now"](https://versekit.xharig.com/assets/streamdeck/freigabe.png)

#### A key shows a plug icon
The key needs VerseKit running (the keys of VerseKit itself: pages, overlay, main window, mining scanner). Start VerseKit. If the plug stays, click "Set up Stream Deck" once more in VerseKit on "Keys & Stream Deck".

#### The iPad shows old key images
Switch the profile once and back. If that does not help, close and reopen the Stream Deck app on the iPad and check that the computer is on the same network.

#### Why do weapons not fire from the deck?
The deck triggers actions of the game, no mouse clicks. Firing sits on the mouse in the game and is therefore not on the deck.

#### Can I change keys myself?
Yes, in the Stream Deck software on the computer. Your changes do not move into a new profile: the old profile stays in the list. Export your changed profile (gear icon › Profiles › right-click › Export), then you can get it back at any time.

#### Does it work on Mac or Linux?
The profiles and the plugin are built for Windows and tried there.

#### How do I get the profile onto more Stream Decks?
In VerseKit, Settings › Keys & Stream Deck › Stream Deck has the button "Install profile" for every device there is a ready-made profile for, even when it is not connected right now. The Stream Deck app then asks whether to install the profile.

### The new layout (since profile edition 8)
The plugin offers every Stream Deck a newly built profile (Stream Deck software: "Install profile?"). Your old profile stays in the list until you delete it. Nothing is overwritten.
- **Pages by task:** Flight, Combat, Mining, Salvage, Scanning, Ship, Turret, Vehicle and Body. The deck switches when you change seats and, if you turn it on in VerseKit (Keys & Stream Deck), also with the working mode (flight, combat, scanning, mining, salvage).
- **Values, lamps and switches:** value keys show a number, bar, ring or scale. A value that is missing shows a dash, never a zero. Warning lamps change colour on warning and danger. Switches follow the state in the game. Where the game gives no state, the key is a plain action key.
- **Dials (Stream Deck + and + XL):** Pilot, Place, Contract, Instruments, Ship, Performance, VerseKit and, on the page Body, the vitals (All, Oxygen, Hunger/Thirst, Temperature). Dials that only show something never trigger a game action.
- **Smaller devices:** what does not fit one page stands on follow-up pages ("Name (2)", on the Neo and Plus "Name 2"). Everything your old profile had stands on the pages "More actions". On Neo and Plus the top left key pages through the pages of a task.
- **Performance dial:** a short press turns to the next tab, a long press runs the action of the tab, turning sets the power of the tab.
- Not tested on every device yet. Please report problems with device and language in the Discord.

### Version history

#### 5.15.0 (profile edition 13)
- On the XL, MK.2, Mini, on Stream Deck Mobile and on the virtual decks, Flight, Work, On foot and VerseKit now open a selection with one large key for each page instead of turning through follow-up pages. The profile is offered to you once more. The old one is kept. Neo, + and + XL keep their profile (edition 11).
- Virtual Stream Decks have a profile of their own, and Stream Deck Mobile comes in smaller sizes too (8 × 4, 5 × 3, 3 × 4 and 3 × 2).
- Emotes that Star Citizen has switched off carry the note “switched off in the game” in the selection.
- On the English profiles the plus and minus keys read English too.
- The arrow on the pager key is as large as the other symbols, and the row of dots of the page keys stays fully on the key.

#### 5.14.0 (profile edition 11)
- When Star Citizen starts, the deck switches to the VerseKit profile by itself. The new key "Back" takes you back to your own profile. The profile is offered to you once more. The old one is kept.
- New key "Open VerseKit profile" for your own profile: it takes you to the VerseKit profile, and "Back" takes you back again.
- Mini, Neo, MK.2 and XL now also have the keys they were missing, for example scan angle, salvage modifiers, stance and role.
- The CrimeStat key and the Pilot dial show the level ("CS 1" to "CS 5"), the ship field shows the maker and the weapons, the contract field the reward.
- The setup questions no longer come twice and name the device. The profiles carry the name of the device.
- The finance keys show the result of the day and of the week, the same number as VerseKit.

#### 5.13.0 (profile edition 8)
- New layout for all Stream Decks (pages by task, value keys, warning lamps, switches, dials for Pilot, Place, Ship, Performance, VerseKit and vitals). The profile is offered to you once more. The old one is kept.
- The keys go straight through the game (193 game actions to choose from) and work without VerseKit. Only the push-to-talk keys remain a key press.
- The game telemetry can come from another PC. "Set up" writes the consent into the `user.cfg` after you said yes.
- Amber as a seventh main colour. Names and the balance on the dials read better.
- Door lock, boost and switch states show the state in the game.
- The Performance dial pages through its tabs on a short press, radar and life support included.
- The deck can follow your working mode as well.

#### 5.12.0 (profile edition 5)
- Four dials with tabs (Pilot, Contract card, Navigation, Instruments): the Stream Deck + XL gets the page "Dials", the Stream Deck + its own profile with the pages of the Neo and the four dials on every page. Both profiles are offered to you once more.
- Lights, doors, the landing request and the landing gear go through the game telemetry on request, only when you press the key yourself. For this "Game Telemetry Actions" must be set to Yes in the game.
- New key "CrimeStat" and game symbols for the telemetry.

#### 5.7.0 (up to profile edition 4)
- Free colours (colourful, one colour, per kind or per key), larger text, a page "Telemetry" and keys that change colour with the level.
- First version: profiles for Stream Deck Mini, Neo, MK.2, XL, + XL and Mobile, each in English and German. The VerseKit plugin opens pages in VerseKit and shows the state of overlay, main window and mining scanner.

### Feedback
Please report bugs, missing keys or wishes in the VerseKit Discord, ideally with device, profile language and a picture.
