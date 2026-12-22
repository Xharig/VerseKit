# VerseKit for Stream Deck: profiles

Deutsch: LIESMICH.md

### What you need to know
Profiles for VerseKit 5.13.0 (profile edition 8). The plugin brings them itself; there is nothing to download or import by hand.

- **The game keys go through the game.** What Star Citizen 5.0 takes as an action, the plugin triggers directly, without a key press and also when the game window is not in front. You enter no keys in the game for this.
- **They also work without VerseKit.** Game actions, the values from the game telemetry and the push-to-talk keys go straight from the plugin, even when VerseKit is closed. Only the keys of VerseKit itself (open pages, overlay, main window and the like) need VerseKit running.
- **Only the push-to-talk keys are a real key press**, so that the microphone opens when you press and not only when you let go.
- **Profile through VerseKit.** "Set up Stream Deck" in VerseKit installs the plugin, and the plugin offers each connected Stream Deck its own profile: the Stream Deck software asks "Install profile?", one device after the other if you have several. Every shipped profile carries the VerseKit version in its name.
- **The consent for the game** is asked for by "Set up": VerseKit writes the two lines for the game telemetry and the triggering of actions into the `user.cfg` after you said yes. You do not have to touch the file.
- **Seven colours.** The key "Colour" steps through the main colours (with amber); warnings stay orange, with amber they turn yellow, and red stays red.
- **Back to your own profile:** with the key you put in your own profile for it, for example your Main key. A long press on the key "VerseKit" is not a way back (see the questions below).
- On the sub page "More" of the page VerseKit, "Website" and "GitHub" open the website and the GitHub project in the browser, "Guide" opens the Stream Deck page of the VerseKit website with this guide and "FAQ" its section with the frequent questions.

### Which profile for which device?
The plugin offers every device its own profile, in the language of VerseKit (German or English). Pick your device to see what it carries.

| Device | What the profile carries |
|---|---|
| Stream Deck XL (8 × 4 keys) | Pages by task with value keys, warning lamps and switches. |
| Stream Deck Mobile on iPad or iPhone (8 × 4 keys) | The same pages as the XL. |
| Stream Deck MK.2 and standard (15 keys) | The pages by task; what does not fit one page stands on follow-up pages. |
| Stream Deck Neo (8 keys) | The pages by task; the top left key pages through the pages of a task. |
| Stream Deck Mini (6 keys, only the most important keys) | The most important keys; the top left key pages through the pages of a task. |
| Stream Deck + (8 keys and 4 dials) | The pages of the Neo and four dials on every page. |
| Stream Deck + XL (9 × 4 keys and 6 dials) | The XL keys in columns 1 to 8, a ninth column and the six dials (section "Stream Deck + XL" below). |

The Stream Deck + XL is a different device from the Stream Deck XL. Not every device is tried yet; please report problems with device and language in the Discord.

### Set up
1. **Click "Set up Stream Deck" in VerseKit** (page "Keys & Stream Deck"). VerseKit installs the plugin.
2. **Install the profile:** the Stream Deck software asks "Install profile?" for each connected device. Say yes. A device plugged in later gets its profile with "Install profile" in its row.
3. **Give the consent:** "Set up" asks whether VerseKit may write the lines for the game telemetry and the triggering of actions into `user.cfg`. Click "Turn on now". While the game is running, VerseKit writes them after you close it. They count from the next start of the game. If they are missing, a hint with the same button appears on "Keys & Stream Deck" › "Stream Deck".
4. **Open with the game:** the profile is linked to `StarCitizen.exe` and opens with the game. If the deck jumps to another profile whenever you change windows outside the game, one of your own profiles is set as "Default" for all programs; remove "Default" from it or pick VerseKit by hand.

**Several Stream Decks:** "Set up" offers each connected device its profile one after another; a device plugged in later gets it with "Install profile" in its row.

![The hint in VerseKit with the button "Turn on now" (for step 3)](https://versekit.xharig.com/assets/streamdeck/freigabe.png)

### Push-to-talk keys
The push-to-talk keys press the key that stands for the action in your key bindings of the game. Enter nothing else: all other actions, emotes included, the game takes through its telemetry, so no keys have to be entered in the game for them.

### Stream Deck + XL
Columns 1 to 8 carry the keys of the XL, new are the ninth column and the six dials (turn left, turn right, press; each dial's strip says what it does).

The dials: Pilot, Place, Contract, Instruments, Ship, Performance, VerseKit and, on the page Body, the vitals. Dials that only show something never trigger a game action. Not yet tried on every device: whether the dials send left and right the right way round and whether pressing the dial arrives. Please report if something is swapped.

### Where am I?
On the Stream Deck + XL the areas on the left (Flight, Work, On Foot, VerseKit) switch between the groups of pages. On the smaller devices the top left key pages through the pages of a task. The profile version stands in the name of the profile in the Stream Deck software.

### Frequently asked questions

#### A key does nothing in the game
Check in this order: is the Stream Deck software running? Is the plugin installed ("Set up Stream Deck" in VerseKit)? Is the consent for the game given (hint "Turn on now" in VerseKit, then a restart of the game)? Does the key show "NOT ENABLED" or a plug icon (see below)?

#### How do I get back to my own profile?
With a key of your own profile that switches to it, for example your Main key with the "Switch Profile" action of the Stream Deck software. A plugin may not see your own profiles or name them. It can only ask for "the previous one", and the Stream Deck software knows that one only if the plugin itself switched to the VerseKit profile. If you switched by hand, there is none. A long press on the key "VerseKit" is therefore no reliable way back.

#### What happens when I quit Star Citizen?
The plugin asks for the previous profile when the game ends. If you came to the VerseKit profile by hand, the Stream Deck software knows no previous profile and the VerseKit profile stays; switch back with your own Main key. Entering the profile opens the "On foot" page, and in the running game the page of your seat if VerseKit knows it and automatic pages are on.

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
In VerseKit, Settings › Keys & Stream Deck › Stream Deck has one row per connected device with the button "Install profile", also for one plugged in later. The Stream Deck app then asks whether to install the profile.

### The new layout (profile edition 8)
The plugin offers every Stream Deck a newly built profile (Stream Deck software: "Install profile?"). Your old profile stays in the list until you delete it; nothing is overwritten.
- **Pages by task:** Flight, Combat, Mining, Salvage, Scanning, Ship, Turret, Vehicle and Body. The deck switches when you change seats and, if you turn it on in VerseKit (Keys & Stream Deck), also with the working mode (flight, combat, scanning, mining, salvage).
- **Values, lamps and switches:** value keys show a number, bar, ring or scale; a value that is missing shows a dash, never a zero. Warning lamps change colour on warning and danger. Switches follow the state in the game; where the game gives no state, the key is a plain action key.
- **Dials (Stream Deck + and + XL):** Pilot, Place, Contract, Instruments, Ship, Performance, VerseKit and, on the page Body, the vitals (All, Oxygen, Hunger/Thirst, Temperature). Dials that only show something never trigger a game action.
- **Smaller devices:** what does not fit one page stands on follow-up pages ("Name 2"); everything your old profile had stands on the pages "More actions". On Neo, Plus and Mini the top left key pages through the pages of a task.
- **Performance dial:** a short press turns to the next tab, a long press runs the action of the tab, turning sets the power of the tab.
- Not tested on every device yet. Please report problems with device and language in the Discord.

### Version history

#### 5.13.0 (profile edition 8)
- New layout for all Stream Decks (pages by task, value keys, warning lamps, switches, dials for Pilot, Place, Ship, Performance, VerseKit and vitals). The profile is offered to you once more; the old one is kept.
- The keys go straight through the game (193 game actions to choose from) and work without VerseKit; only the push-to-talk keys remain a key press.
- The game telemetry can come from another PC; "Set up" writes the consent into the `user.cfg` after you said yes.
- Amber as a seventh main colour; names and the balance on the dials read better.
- Door lock, boost and switch states show the state in the game.
- The Performance dial pages through its tabs on a short press, radar and life support included.
- The deck can follow your working mode as well.

#### 5.12.0 (profile edition 5)
- Four dials with tabs (Pilot, Contract card, Navigation, Instruments): the Stream Deck + XL gets the page "Dials", the Stream Deck + its own profile with the pages of the Neo and the four dials on every page. Both profiles are offered to you once more.
- Lights, doors, the landing request and the landing gear go through the game telemetry on request, only when you press the key yourself. For this "Game Telemetry Actions" must be set to Yes in the game.
- New key "CrimeStat" and game symbols for the telemetry.

#### 5.7.0 (up to profile edition 4)
- Free colours (colourful, one colour, per kind or per key), larger text, a page "Telemetry" and keys that change colour with the level.
- First version: profiles for Stream Deck Mini, Neo, MK.2, XL, + XL and Mobile, each in English and German; the VerseKit plugin opens pages in VerseKit and shows the state of overlay, main window and mining scanner.

### Feedback
Please report bugs, missing keys or wishes in the VerseKit Discord, ideally with device, profile language and a picture.
