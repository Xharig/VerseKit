/* Der Rundgang.
   ⚠ Gruppen, Namen und Reihenfolge folgen dem Menü des Programms (`NAV` in
   `crates/versekit-ui/src/sample.rs`, davor Übersicht und `TOP_PAGE`). Wer
   dort eine Seite verschiebt oder umbenennt, zieht diese Liste mit.
   Vorn steht das Overlay, das eigene Fenster über dem Spiel. Eine Gruppe ohne
   Namen ist der Kopf des Menüs: ihre Einträge stehen ohne Überschrift.
   Jede Station zeigt ihr Bild aus assets/. Die englischen Bilder heissen wie
   die deutschen, nur mit "-en" vor der Endung; so erzeugt sie
   tools/bildwerkzeug (Modus `webseite`). */
// Site root, taken from this script's own address, so that "/" and "/en/"
// load the same assets and files.
var WURZEL = document.currentScript.src.replace(/assets\/[^\/]*$/, "");

var GRUPPEN = [
  {de:"Telemetrie", en:"Telemetry", eintraege:[
    {reiter:"telemetrie", bild:"telemetrie-biometrie.png", de:"Biometrie und Dashboard", en:"Biometrics and dashboard",
     bde:"Die Übersicht zeigt die Spieltelemetrie: ein Skelett in deiner Farbe, verletzte Körperteile leuchten in der Farbe des Med-Betts, bei niedriger Gesundheit warnt die Hülle. Dazu Kacheln mit deinen Werten, Presets und Farben je Stand, auch ohne laufendes Spiel (gedimmt). Eine Tafel zeigt alle zehn Warnlampen mit ihrem Symbol in einem Feld, die Warnkacheln stehen auf Grün, Gelb oder Rot. Gelesen wird nur auf deinem PC, nichts wird hochgeladen.",
     ben:"The overview shows the game telemetry: a skeleton in your colour, hurt body parts light up in the colour of the medical bed, and at low health the outline warns. Plus tiles with your values, presets and colours per state, also without a running game (dimmed). A board shows all ten warning lamps with their symbols in one field, the warning tiles show green, yellow or red. It reads on your PC only, nothing is uploaded."},
    {reiter:"telemetrie_overlay", bild:"telemetrie-overlay.png", de:"Overlay mit Kompass", en:"Overlay with compass",
     bde:"Im Overlay zeigt der Reiter „Dashboard“ Mini-Kacheln mit Namen, darüber das Kompass-Band. Bei Hunger, Durst oder Gesundheit unter der Schwelle klappt eine Warnung auf, auf Wunsch mit Warnton.",
     ben:"In the overlay the “Dashboard” tab shows mini tiles with names, with the compass band above them. A warning opens when hunger, thirst or health fall below the threshold, with a warning sound if you like."}
  ]},
  {de:"Overlay", en:"Overlay", eintraege:[
    {reiter:"overlay", bild:"screenshot-overlay.png", de:"Overlay", en:"Overlay",
     bde:"Das kleine Fenster über dem Spiel: schmal, immer im Vordergrund, durchscheinend. Es zeigt deine laufenden Aufträge und Raffinerie-Aufträge mit Restzeit, auf Wunsch auch die Fabrikator-Aufträge und unter dem Kontostand, was du heute verdient hast, und lässt auf Wunsch Mausklicks durch.",
     ben:"The small window over the game: narrow, always on top, see-through. It shows your running contracts and refinery jobs with the time left, your fabricator jobs too if you like, and under the balance what you earned today, and it can let mouse clicks pass through."}
  ]},
  {de:"", en:"", eintraege:[
    {reiter:"uebersicht", bild:"screenshot-uebersicht.png", de:"Übersicht", en:"Overview",
     bde:"Das Wichtigste auf einen Blick: Baupläne, Übersetzung je Kanal, dein Rechner, Server-Lage. Kacheln ein- und ausblenden und verschieben, Seiten mit der Nadel anheften.",
     ben:"The essentials at a glance: blueprints, translation per channel, your PC, server status. Show, hide and move the tiles, pin pages with the pin."},
    {reiter:"notizen", bild:"screenshot-notizen.png", de:"Notizen", en:"Notes",
     bde:"Dein Notizblock im Programm. Fett, Kursiv, Aufzählung und kleine Tabellen per Knopf oder mit Strg+B, Strg+I und Strg+U. Die erste Zeile ist der Name der Notiz.",
     ben:"Your notepad inside the program. Bold, italic, lists and small tables with a button or with Ctrl+B, Ctrl+I and Ctrl+U. The first line is the name of the note."}
  ]},
  {de:"Industrie", en:"Industry", eintraege:[
    {reiter:"liste", bild:"screenshot-liste.png", de:"Bauplan-Katalog", en:"Blueprint catalogue",
     bde:"Alle Baupläne durchsuchen, nach Art gruppiert, mit fünf Filtern und Häkchen per Klick. Drei Reiter: Liste, Fortschritt (je Art, wie weit du bist) und Scans. Am Crafting-Terminal trägt F10 den Bauplan unter der Maus ein, unsichere Treffer warten im Reiter Scans auf deine Wahl.",
     ben:"Search every blueprint, grouped by type, with five filters and tick boxes. Three tabs: List, Progress (per type, how far along you are) and Scans. At the crafting terminal F10 enters the blueprint under the mouse, unsure hits wait in the Scans tab for your choice."},
    {reiter:"liste_scans", bild:"screenshot-liste-scans.png", de:"Bauplan-Katalog: Scans", en:"Blueprint catalogue: Scans",
     bde:"Der Reiter „Scans“ der Liste. Oben stehen die offenen Rückfragen: Hat VerseKit am Crafting-Terminal einen Bauplan nicht sicher gelesen, siehst du Zeit, Bild und das Gelesene und wählst, welcher Bauplan es war, oder „Keiner davon“. „Alle verwerfen“ räumt die Rückfragen weg. Darunter steht, was du zuletzt gescannt hast, mit Zeit, Bauplan und Ergebnis (erfasst, schon da, Rückfrage oder nichts erkannt). Sicher gelesene Baupläne kommen direkt in die Liste.",
     ben:"The “Scans” tab of the list. At the top are the open questions: if VerseKit did not read a blueprint with certainty at the crafting terminal, you see the time, the picture and what was read, and you choose which blueprint it was, or “None of these”. “Discard all” clears the questions. Below it is what you scanned last, with time, blueprint and result (captured, already there, question or nothing recognised). Blueprints read with certainty go straight into the list."},
    {reiter:"konten", bild:"screenshot-konten.png", de:"Baupläne je Account", en:"Blueprints per account",
     bde:"Spielst du mit mehreren Accounts, hat jeder seine eigene Bauplan-Liste, auch rückwirkend aus den aufgehobenen Logs. Oben im Katalog schaltest du mit „Account:“ um, Overlay und Zähler folgen dem Account, der gerade spielt. Die Baupläne der anderen gehen nie ans Basetool.",
     ben:"If you play with more than one account, each has its own blueprint list, also back through the logs you kept. At the top of the catalogue you switch with “Account:”, overlay and counters follow the account that is playing. The blueprints of the others never go to the Basetool."},
    {reiter:"herstellung", bild:"screenshot-herstellung.png", de:"Herstellung", en:"Crafting",
     bde:"Zutaten, Mengen und Herstellzeit zu jedem Gegenstand, und ob du den Bauplan dafür hast. Unter „Für Schiff“ stehen nur Teile, die in eines deiner Schiffe passen. Was am Fabrikator läuft, trägst du samt der Zeit aus dem Spiel ein: VerseKit zeigt die Restzeit und meldet „fertig“. Der Reiter „Was ich farmen muss“ rechnet dein Lager gegen alles, was du bauen willst, über alle Posten zusammen. Die Suche versteht auch „S3“ oder „Größe 3“, und der Reiter „Verlauf“ zeigt jedes Abziehen vom Lager und nimmt es auf Wunsch zurück.",
     ben:"Ingredients, amounts and crafting time for every item, and whether you have the blueprint. “For ship” shows only parts that fit one of your ships. Enter what runs at the fabricator with the time from the game: VerseKit shows the time left and tells you when it is done. The tab “What to farm” measures your storage against everything you want to build, across all items at once. The search also understands “S3” or “size 3”, and the tab “History” lists every removal from storage and can undo it."},
    {reiter:"bergbau", bild:"screenshot-bergbau.png", de:"Bergbau", en:"Mining",
     bde:"Rohstoff eintippen und die Fundorte sehen, oder den Ort eintippen und sehen, was es dort gibt. Darunter deine Raffinerie-Aufträge, je Erz einklappbar, und die neun Verfahren mit Ausbeute, Tempo und Kosten aus den Spieldaten. Der Reiter „Raffinerien“ zeigt, was jede Raffinerie aus deinem Erz macht, Aufschlag und Abschlag je Material, der beste Ort grün. Mehrere Rohstoffe mit Komma („Lindinium, Savrilium“) zeigen die Orte, an denen alles zusammen vorkommt, mit einem System davor nur dort. Fundorte und Erze sind anklickbar und springen hin. Der Reiter „Signatur-Tabelle“ nennt den Signaturwert je Rohstoff für 1 bis 4 Brocken. Den Wert aus dem Spiel eintippen zeigt, was vor dir liegt. F9 liest das Raffinerie-Terminal im Spiel.",
     ben:"Type a material to see where it is found, or type a location to see what is there. Below it your refinery jobs, each ore folds away, and the nine methods with yield, speed and cost from the game data. The tab “Refineries” shows what every refinery makes of your ore, bonus and penalty per material, the best place in green. Several materials with commas (“Lindinium, Savrilium”) show the places where all of them occur, with a system in front only there. Locations and ores are links that jump to them. The tab “Signature table” gives the signature per material for 1 to 4 rocks. Type the value from the game to see what is in front of you. F9 reads the refinery terminal in the game."},
    {reiter:"bergung", bild:"screenshot-bergung.png", de:"Zerlegen & Bergen", en:"Dismantle & Salvage",
     bde:"Was ein Wrack ab Werk an Bord hat, was die Teile im Laden wert sind und was der Fabricator beim Zerlegen zurückgibt.",
     ben:"What a wreck carries from the factory, what those parts are worth in a shop and what the fabricator gives back when you dismantle."}
  ]},
  {de:"Handel & Geld", en:"Trade & money", eintraege:[
    {reiter:"laeden", bild:"screenshot-laeden.png", de:"Shops", en:"Shops",
     bde:"Wo das fertige Teil im Regal steht und was es dort kostet. Der günstigste Laden steht oben. Oder du wählst einen Ort und siehst seine Shops, ein Klick zeigt das ganze Angebot mit Preis.",
     ben:"Where the finished part sits on the shelf and what it costs. Cheapest shop first. Or pick a location to see its shops, one click shows everything a shop sells with its price."},
    {reiter:"verkauf", bild:"screenshot-verkauf.png", de:"Handel: Waren", en:"Trade: Goods",
     bde:"Eine Seite mit zwei Reitern. Unter „Waren“ siehst du, wo du deine Ware los wirst, sortiert danach, wie viel ein Ort auf einmal abnimmt, und wo du sie am günstigsten bekommst. Auf Wunsch „Nur Raumstationen“, etwa für eine beladene Hull C.",
     ben:"One page with two tabs. Under “Goods” you see where to sell your cargo, sorted by how much a location takes at once, and where to buy it cheapest. Optionally “Space stations only”, say for a loaded Hull C."},
    {reiter:"routen", bild:"screenshot-routen.png", de:"Handel: Fahrten", en:"Trade: Trade runs",
     bde:"Sag, wo du stehst, wie viel reinpasst und was du ausgeben willst, auf Wunsch auch wohin es gehen soll. Dann rechnet VerseKit, welche Fahrt sich lohnt, mit Zwischenstopp ab zwei Fahrten. Jede Route steht als Karte da, mit einer Zeile je Station.",
     ben:"Say where you are, how much fits and what you want to spend, and if you like where you want to go. VerseKit works out which run pays, with a stop in between from two runs on. Every route is a card with one line per station."},
    {reiter:"finanzen", bild:"screenshot-finanzen.png", de:"Finanzen", en:"Finances",
     bde:"Dein Konto in aUEC, wie es das Spiel-Log zeigt, und was heute, in der letzten Sitzung, in 7 Tagen oder im Monat hereingekommen und rausgegangen ist. Einnahmen und Ausgaben nach Quelle, nach Ware und nach Ort, dazu aUEC pro Spielstunde und der Vergleich mit dem Zeitraum davor. Eine Abbuchung kurz vor dem Ausparken steht als „Wahrscheinlich: Schiff bereitgestellt“ im Kontoverlauf.",
     ben:"Your account in aUEC as the game log shows it, and what came in and went out today, in the last session, in 7 days or in the month. Income and spending by source, by commodity and by place, plus aUEC per hour played and a comparison with the period before. A debit shortly before a ship leaves the hangar shows as “Probably: ship delivered” in the account history."},
    {reiter:"kartellbank", bild:"screenshot-kartellbank.png", de:"Kartellbank", en:"Cartel Bank",
     bde:"Mit dem KRT Profit Basetool verbunden: deine Konten mit Stand und dem Verlauf der letzten 30 Tage. Einzahlungen, Auszahlungen und Überweisungen beantragst du hier. Das Bild zeigt Beispieldaten.",
     ben:"Connected to the KRT Profit Basetool: your accounts with balance and the history of the last 30 days. Request deposits, withdrawals and transfers here. The picture shows sample data."}
  ]},
  {de:"Flotte & Lager", en:"Fleet & storage", eintraege:[
    {reiter:"hangar", bild:"screenshot-hangar.png", de:"Mein Hangar", en:"My hangar",
     bde:"Deine Flotte: von Hand eintragen, aus dem Browser senden oder eine Datei einlesen, dazu der Reiter „Flottenanalyse“. Jedes Schiff zeigt seine Steckplätze aus den Spieldaten, jeden Platz einzeln. Eine Ausstattung teilst du als Code oder Datei, Schiffe schiebst du zwischen Geplant und Mein Hangar.",
     ben:"Your fleet: enter ships by hand, send them from the browser or read a file, plus the tab “Fleet analysis”. Every ship shows its slots from the game data, each slot on its own. Share a loadout as a code or a file, and move ships between Planned and My hangar."},
    {reiter:"meinlager", bild:"screenshot-meinlager.png", de:"Mein Lager", en:"My Inventory",
     bde:"Rohstoffe, Verkaufsware und Items an einer Stelle, mit Art, Ort, Güte und Menge. Käufe und Verkäufe im Laden schlägt VerseKit aus dem Log vor. Liest es das Raffinerie-Terminal, wird die Station dein Lagerort, wenn sie sicher in der Ortsliste steht. Aus dem Game.log kennt die Seite den Füllstand je Ort („Stand hh:mm“). Nach einem Patch bringt „Umziehen“ alles an deinen neuen Heimatort und warnt, wenn ein Ort überfüllt wäre.",
     ben:"Materials, goods for sale and items in one place, with type, location, quality and amount. VerseKit suggests your purchases and sales in shops from the log. When it reads the refinery terminal, the station becomes your location if it is surely in the list of places. From the Game.log the page knows the fill level per location (“as of hh:mm”). After a patch, “Move home” takes everything to your new home location and warns if a place would be overfilled."},
    {reiter:"staffellager", bild:"screenshot-staffellager.png", de:"Lager der Einheit", en:"Unit storage",
     bde:"Mit dem KRT Profit Basetool verbunden: was im gemeinsamen Lager deiner Einheit liegt. Logistiker sehen, wem was gehört, und buchen direkt.",
     ben:"Connected to the KRT Profit Basetool: what is in your unit's shared storage. Logisticians see who owns what and book directly."},
    {reiter:"orgalager", bild:"screenshot-orga-lager.png", de:"Orga-Lager", en:"Org stock",
     bde:"Mit dem Panel deiner Orga verbunden: was die Mitglieder an Bestand geteilt haben, mit Menge, Güte, Ort und Mitglied, dazu die Summe je Ware. Dein eigenes Lager ändert das nie. Das Bild zeigt Beispieldaten.",
     ben:"Connected to your org's panel: the stock the members have shared, with amount, quality, location and member, plus the total per item. It never changes your own inventory. The picture shows sample data."}
  ]},
  {de:"Aufträge & NPCs", en:"Contracts & NPCs", eintraege:[
    {reiter:"auftragsfinder", bild:"screenshot-auftragsfinder.png", de:"Auftragsfinder", en:"Contract finder",
     bde:"Alle Aufträge aus den Spieldaten auf zwei Zeilen je Auftrag, mit Rang, Ruf, Belohnung, Wartezeit und deinen Bauplänen. Aufgeklappt steht oben, wo du ihn annimmst und welchen Rang und Ruf du brauchst, darunter, was zu tun ist und welche Baupläne dir fehlen. Verlangt er noch einen zweiten Ruf, etwa bei der Gilde, steht der dabei. Neue Aufträge tragen die Marke „Neu“, Aufträge, die weitere freischalten, die Marke „Start“. Filtern nach Auftraggeber, System, deinem Rang, Startaufträgen und neu in einer Spielversion. Das Bild zeigt Beispieldaten.",
     ben:"Every contract from the game data on two lines each, with rank, reputation, payout, cooldown and your blueprints. Open one to see at the top where you accept it and which rank and reputation you need, below that what to do and which blueprints you lack. If it asks for a second reputation, the guild's for example, that is listed too. New contracts carry the mark “New”, contracts that unlock further ones the mark “Start”. Filter by giver, system, your rank, starter contracts and new in a game version. The picture shows sample data."},
    {reiter:"auftragslog", bild:"screenshot-auftragslog.png", de:"Auftragsprotokoll", en:"Contract log",
     bde:"Welchen Auftrag du wann gespielt hast und welcher Bauplan dabei herauskam.",
     ben:"Which contract you played when, and which blueprint came out of it."},
    {reiter:"wikelo", bild:"screenshot-wikelo.png", de:"Wikelo", en:"Wikelo",
     bde:"Alle Angebote des Banu-Händlers Wikelo aus den Spieldaten, mit Belohnung, Abgabe, Ruf und Rang. Zu jeder Abgabe steht, ob dein Lager reicht, und ein Klick führt zu Bergbau oder Shops. Filter wie „machbar mit Lager“, dazu „Neu im Patch“ und „Mein Bedarf“.",
     ben:"Every offer of the Banu trader Wikelo from the game data, with reward, hand-in, reputation and rank. For each hand-in you see whether your stock is enough, and a click leads to mining or the shops. Filters such as “doable from stock”, plus “New in the patch” and “My need”."},
    {reiter:"auftraege_bt", bild:"screenshot-auftraege-bt.png", de:"Aufträge (Basetool)", en:"Job orders (Basetool)",
     bde:"Mit dem KRT Profit Basetool verbunden: „Meine“, „Ich arbeite daran“ und „Zu bearbeiten“. Nur zum Lesen, geschrieben wird nichts.",
     ben:"Connected to the KRT Profit Basetool: “Mine”, “I work on” and “To process”. Read only, nothing is written."},
    {reiter:"orgaauftraege", bild:"screenshot-orga-auftraege.png", de:"Orga-Aufträge", en:"Org orders",
     bde:"Die Aufträge deiner Orga mit ihrem Fortschritt. Eine Lieferung buchst du nur, wenn du das Recht dafür gegeben hast. Das Bild zeigt Beispieldaten.",
     ben:"Your org's orders with their progress. You book a delivery only if you have granted that right. The picture shows sample data."},
    {reiter:"bedarf", bild:"screenshot-bedarf.png", de:"Bedarf der Einheit", en:"Unit demand",
     bde:"Mit dem KRT Profit Basetool verbunden: was die offenen Aufträge deiner Einheit noch brauchen, und was du davon schon hast.",
     ben:"Connected to the KRT Profit Basetool: what your unit's open orders still need, and what of it you already have."},
    {reiter:"einkaufsliste", bild:"screenshot-einkaufsliste.png", de:"Einkaufsliste", en:"Shopping list",
     bde:"Die Rechnung über alle Schiffe: kaufen oder selbst bauen, mit Summe und Einkaufsroute. Hakst du den letzten Posten eines Schiffs ab, steht es auf Einsatzbereit.",
     ben:"The bill across all your ships: buy or build, with a total and a shopping route. Tick off the last item of a ship and it is set to Ready."}
  ]},
  {de:"FPS", en:"FPS", eintraege:[
    {reiter:"contested", bild:"screenshot-contested.png", de:"Contested Zones", en:"Contested Zones",
     bde:"Wann der Executive Hangar öffnet, mit den fünf Lampen und den nächsten Öffnungen in deiner Ortszeit, dazu eigene Timer.",
     ben:"When the Executive Hangar opens, with the five lamps and the next openings in your local time, plus timers of your own."}
  ]},
  {de:"Statistik", en:"Statistics", eintraege:[
    {reiter:"statistik", bild:"screenshot-statistik.png", de:"Übersicht", en:"Overview",
     bde:"Spielzeit, Sitzungen, abgeschlossene Aufträge und Quantensprünge, dazu deine Verletzungen nach leicht, mittel und schwer und eine Wärmekarte, wann du spielst. Für „7 Tage“, „30 Tage“, „Jahr“, „Alles“ oder einen eigenen Zeitraum, mit der Änderung zum Zeitraum davor. Bleibt erhalten, auch wenn die Logs gelöscht werden.",
     ben:"Play time, sessions, completed contracts and quantum jumps, plus your injuries by minor, moderate and severe and a heat map of when you play. For “7 days”, “30 days”, “Year”, “All” or a range of your own, with the change against the period before. Kept even when the logs are deleted."},
    {reiter:"statistik_schiffe", bild:"screenshot-statistik-schiffe.png", de:"Schiffe & Ausrüstung", en:"Ships & equipment",
     bde:"Womit du fliegst, was du verlierst und welche Waffen du trägst.",
     ben:"What you fly, what you lose and which weapons you carry."},
    {reiter:"statistik_auftraege", bild:"screenshot-statistik-auftraege.png", de:"Aufträge", en:"Contracts",
     bde:"Wie deine Aufträge ausgingen (abgeschlossen, fehlgeschlagen, abgebrochen) und welche du am häufigsten spielst.",
     ben:"How your contracts ended (completed, failed, abandoned) and which ones you play most."},
    {reiter:"statistik_quantum", bild:"screenshot-statistik-quantum.png", de:"Quantenreisen", en:"Quantum travel",
     bde:"Deine Quantensprünge: wohin du am häufigsten springst und wo deine Reisen beginnen, die Ziele mit Ortsnamen statt Nummer.",
     ben:"Your quantum jumps: where you travel most and where your trips begin, with place names instead of numbers."},
    {reiter:"statistik_stabil", bild:"screenshot-statistik-stabil.png", de:"Stabilität", en:"Stability",
     bde:"Wie deine Sitzungen endeten: sauber beendet, abgestürzt oder die Verbindung verloren, und warum.",
     ben:"How your sessions ended: closed cleanly, crashed or disconnected, and why."},
    {reiter:"statistik_flugbuch", bild:"screenshot-statistik-flugbuch.png", de:"Flugbuch", en:"Flight log",
     bde:"Neu gebaut: Jede Sitzung hat eine Kopfzeile, darunter stehen ihre Reiseabschnitte, in vier Ansichten. Spielstart und -ende, Ortswechsel, eigene Quantensprünge, Aufträge mit ihren Bauplänen, Verletzungen und Tode stehen der Reihe nach da. Die vielen Zeilen „Unterwegs“ ohne Bezug sind weg. Bleibt auf deinem Rechner, Export nur auf Wunsch.",
     ben:"Rebuilt: every session has a header line, with its travel sections below, in four views. Game start and end, location changes, your own quantum jumps, contracts with their blueprints, injuries and deaths stand in order. The many unrelated “Underway” lines are gone. Stays on your PC, export only if you want it."}
  ]},
  {de:"Einstellungen", en:"Settings", eintraege:[
    {reiter:"allgemein", bild:"screenshot-allgemein.png", de:"Allgemein", en:"General",
     bde:"Start mit Windows, Sprache und 24-Stunden-Uhr, das Aussehen mit sieben Farbschemata und stufenloser Größe, dazu der Datenschutz: wie sich VerseKit im Hintergrund verhält. Alle Kästen stehen untereinander gleich breit.",
     ben:"Start with Windows, language and 24-hour clock, the look with seven colour schemes and a smooth size, plus privacy: how VerseKit behaves in the background. All boxes stand one below the other with the same width."},
    {reiter:"toene", bild:"screenshot-toene.png", de:"Töne & Warnungen", en:"Sounds & warnings",
     bde:"Lautstärke und jeder Ton mit Schalter und „Anhören“, die Töne beim Scannen, die Warnungen bei Hunger, Durst, Gesundheit und Helm und die Systemmeldungen.",
     ben:"Volume and every sound with its switch and “Listen”, the sounds when scanning, the warnings for hunger, thirst, health and helmet, and the system messages."},
    {reiter:"anzeige", bild:"screenshot-anzeige.png", de:"Overlay", en:"Overlay",
     bde:"Alles zum kleinen Fenster über dem Spiel auf drei Reitern: Inhalt, Sichtbarkeit und Verhalten (wann und wo es erscheint, wie durchsichtig es ist, ob Klicks durchgehen) und die Info-Leiste. Dazu die Spielwerte im Overlay und der Helm auf einer eigenen Karte.",
     ben:"Everything about the small window above the game on three tabs: content, visibility and behaviour (when and where it shows, how transparent it is, whether clicks pass through) and the info bar. Plus the game values in the overlay and the helmet on a card of its own."},
    {reiter:"streamdeck", bild:"screenshot-streamdeck.png", de:"Tasten & Stream Deck", en:"Keys & Stream Deck",
     bde:"Drei Reiter. „Tastenkürzel“ legt die Tasten fürs Overlay fest, zu Fuß auf den frei liegenden F-Tasten (etwa Alt+F12 fürs Overlay, F9 Raffinerie-Scan, F10 Bauplan-Scan). Im Reiter „Stream Deck“ installiert „Einrichten“ Plugin und Profil, „Eintragen“ legt fehlende Spieltasten mit einem Klick an, mit erprobten Tasten und Rückweg. Der Reiter „Touch Portal“ macht Tablet oder Handy zum Tastenfeld (nur Windows, Touch Portal Pro): ein Knopf legt Plugin, Symbole und vier fertige Seiten an, mit Live-Werten und Tasten, die Türen, Licht und Energie zeigen.",
     ben:"Three tabs. “Shortcuts” sets the keys for the overlay, on the F keys that are free on foot (for example Alt+F12 for the overlay, F9 refinery scan, F10 blueprint scan). In the tab “Stream Deck” “Set up” installs plugin and profile, “Add keys” adds missing game keys in one click, with proven keys and a way back. The tab “Touch Portal” turns a tablet or phone into a key pad (Windows only, Touch Portal Pro): one button sets up plugin, icons and four ready pages, with live values and keys that show doors, lights and power."},
    {reiter:"ordner", bild:"screenshot-ordner.png", de:"Spiel & Daten", en:"Game & data",
     bde:"Drei Reiter: Wo Star Citizen liegt und wohin VerseKit deine Daten schreibt (beim Umziehen kommt alles mit), die Startprogramme, die mit dem Spiel starten, und Sichern & Zurücksetzen, auch ohne fremde Werkzeuge. Dazu die Module: Blende aus, was du nicht brauchst.",
     ben:"Three tabs: where Star Citizen lives and where VerseKit keeps your data (moving it takes everything along), the startup programs that start with the game, and Backup & reset, without any other tool. Plus the modules: hide what you do not need."},
    {reiter:"basetool", bild:"screenshot-basetool.png", de:"Verbindungen", en:"Connections",
     bde:"Drei Reiter. Im ersten gleichst du Baupläne, Lager und Hangar mit dem KRT Profit Basetool ab, in beide Richtungen und nur wenn du es verbindest. Im zweiten verbindest du VerseKit mit dem Panel deiner Orga, wenn deren Server den offenen VerseKit-Orga-Standard spricht. Der dritte enthält die Dienste (UEX, scmdb.net).",
     ben:"Three tabs. In the first you sync blueprints, storage and hangar with the KRT Profit Basetool, both ways and only if you connect it. In the second you connect VerseKit to your org's panel, if its server speaks the open VerseKit org standard. The third holds the services (UEX, scmdb.net)."}
  ]},
  {de:"Spiel-Einstellungen", en:"Game settings", eintraege:[
    {reiter:"spiel", bild:"screenshot-auftragstexte.png", de:"Spiel", en:"Game",
     bde:"VerseKit schreibt in die Auftragstexte, welche Baupläne dabei sind und welche dir fehlen. Dazu zeigt es dir deine user.cfg. Grafik, Steuerung und user.cfg kopierst du von einem Kanal in einen anderen, etwa von LIVE ins PTU.",
     ben:"VerseKit writes into the contract texts which blueprints are included and which you lack. It also shows you your user.cfg. Graphics, controls and user.cfg can be copied from one channel to another, for example from LIVE to PTU."},
    {reiter:"uebersetzung", bild:"screenshot-uebersetzung.png", de:"Übersetzung", en:"Translation",
     bde:"Deutsch, Englisch, Français, Italiano, Español, Português, Türkçe, Bayrisch und Nederlands von Luftwerft und Dymerz, StarStrings von MrKraken oder eine eigene Adresse. Je Kanal eine Karte: LIVE, HOTFIX, PTU, EPTU und Tech-Preview, auf Wunsch „Wie LIVE“. Jede Sprache lässt sich umbenennen, etwa „Deutsch (Crew)“. Neue Sprachen von Luftwerft erscheinen von selbst.",
     ben:"German, English, French, Italian, Spanish, Portuguese, Turkish, Bavarian and Dutch from Luftwerft and Dymerz, StarStrings from MrKraken or an address of your own. One card per channel: LIVE, HOTFIX, PTU, EPTU and Tech Preview, or “Same as LIVE”."},
    {reiter:"grafik", bild:"screenshot-grafik.png", de:"Grafik", en:"Graphics",
     bde:"Fenstermodus, Upscaling, Bewegungsunschärfe, Schärfen: die wichtigsten Grafik-Schalter, ohne ins Spiel zu müssen. VerseKit sichert vorher die Datei. Sind LIVE und PTU installiert, wählst du oben die Installation. Die Karte Shader-Cache leert die Shader-Speicher nach einem Patch.",
     ben:"Window mode, upscaling, motion blur, sharpening: the most important graphics switches without starting the game. VerseKit backs up the file first. With LIVE and PTU installed you pick the installation at the top. The Shader cache card empties the shader caches after a patch."},
    {reiter:"blickwinkel", bild:"screenshot-blickwinkel.png", de:"FOV", en:"Field of view",
     bde:"Sitzt du richtig vor deinem Bildschirm? Breite mit einer Bankkarte messen, Abstand angeben, fertig. Auflösung und Sichtfeld trägst du wie im Spielmenü ein, VerseKit schreibt sie bei geschlossenem Spiel in die Einstellungsdatei, mit Sicherung.",
     ben:"Are you sitting right in front of your screen? Measure the width with a bank card, enter the distance, done. Enter resolution and field of view as in the game menu, VerseKit writes them into the settings file while the game is closed, with a backup."},
    {reiter:"joysticks", bild:"screenshot-joysticks.png", de:"Steuerung", en:"Controls",
     bde:"Welcher Stick welche Nummer hat, ob alle verbunden sind, und was auf welcher Taste liegt. Dazu die Reiter „Joystick-Karte“ und „Tastaturkarte“, siehe die nächsten Stationen.",
     ben:"Which stick has which number, whether all are connected, and what is bound to which button. Plus the tabs “Joystick map” and “Keyboard map”, see the next stops."},
    {reiter:"joystickkarte", bild:"screenshot-joystickkarte.png", de:"Joystick-Karte", en:"Joystick map",
     bde:"Dein Stick als Bild: Jeder Knopf, Hat, Abzug und jede Achse hat einen Kasten mit einer Linie zu seiner Stelle am Griff, darin steht, was auf ihm liegt, in der Farbe seines Bereichs. „Alle“ zeigt die beiden Sticks nebeneinander und darunter deine Pedale. Drückst du einen Knopf, leuchtet er kurz auf. Hat dein Stick kein Bild, zeigt die Karte eine Liste von allem, was auf ihm liegt. „Als Bild speichern“ macht ein Bild zum Ausdrucken, ohne Namen und Pfade.",
     ben:"Your stick as a picture: every button, hat, trigger and axis has a box with a line to its place on the grip, saying what is bound to it, in the colour of its part of the game. “All” shows the two sticks side by side and your pedals below them. Press a button and it lights up for a moment. If your stick has no picture, the map shows a list of everything that is bound to it. “Save as picture” makes a picture to print, without names and paths."},
    {reiter:"tastaturkarte", bild:"screenshot-tastaturkarte.png", de:"Tastaturkarte", en:"Keyboard map",
     bde:"Welche Taste tut was? Tastatur, Ziffernblock und Maus in deinem Layout, grün umrandet ist, was beim Fliegen, zu Fuß, im Bergbau oder im Fahrzeug etwas tut, auch mit Umschalt, Strg oder Alt. Ein Klick nennt die Aktion mit ihrem Namen aus dem Spiel und für viele einen Satz für Einsteiger. Nur zum Ansehen.",
     ben:"Which key does what? Keyboard, number pad and mouse in your layout. Outlined in green is what does something in flight, on foot, mining or in a vehicle, also with Shift, Ctrl or Alt. A click names the action as the game calls it, and for many a sentence for beginners. For looking only."},
    {reiter:"belegung", bild:"screenshot-belegung.png", de:"Belegungen nach dem Patch", en:"Bindings after a patch",
     bde:"Hat ein Patch deine Tasten oder Stick-Belegungen verworfen, zeigt die Seite „Steuerung“, was gegenüber einem anderen Kanal oder deinem gemerkten Stand fehlt. „Gewählte übernehmen“ holt sie zurück, belegte Tasten werden nicht überschrieben, vorher liegt eine Kopie der Datei daneben.",
     ben:"If a patch dropped your key or stick bindings, the page “Controls” shows what is missing compared with another channel or the state VerseKit kept. “Apply selected” brings them back. Keys that are taken are not overwritten, and a copy of the file is made first."},
    {reiter:"achsen", bild:"screenshot-achsen.png", de:"Achsen & Kurven", en:"Axes & curves",
     bde:"Je Gerät ein Reiter, links die Achsen, rechts die gewählte Achse mit großer Kurve. Totzone, Sättigung und Kurve stellst du je Achse ein und siehst, was im Spiel ankommt.",
     ben:"One tab per device, the axes on the left, the chosen axis with a large curve on the right. Set dead zone, saturation and curve per axis and see what reaches the game."}
  ]},
  {de:"Info", en:"Info", eintraege:[
    {reiter:"ueber", bild:"screenshot-ueber.png", de:"Update & Über", en:"Update & About",
     bde:"Welche Version du hast und was neu ist. Updates holt VerseKit selbst und spielt sie ein, sobald Star Citizen geschlossen ist. Testversionen kommen nur, wenn du sie wählst.",
     ben:"Which version you have and what is new. VerseKit fetches updates itself and installs them once Star Citizen is closed. Test versions only come if you choose them."},
    {reiter:"patchaenderungen", bild:"screenshot-patchaenderungen.png", de:"Geänderte Spielwerte", en:"Changed game values",
     bde:"Was in einem Patch anders ist als in einem anderen. Oben wählst du „Was ist neu in … verglichen mit …“, darunter stehen Suche, Abschnitte und Karten mit „alt → neu“. Blau heißt besser, Gelb schlechter. Gleiche Änderungen an vielen Teilen stehen in einem Sammelkasten. VerseKit speichert nach jedem Patch den Stand selbst, auch wenn erkul.games den Patch noch nicht kennt.",
     ben:"What differs between one patch and another. At the top you choose “What is new in … compared with …”, below it are the search, the sections and cards with “old → new”. Blue means better, yellow worse. A change many parts share stands in one box. VerseKit saves the state after every patch itself, even if erkul.games does not know the patch yet."},
    {reiter:"serverstatus", bild:"screenshot-serverstatus.png", de:"Serverstatus", en:"Server status",
     bde:"Läuft Star Citizen gerade? Was CIG meldet, frischt sich jede Minute selbst auf.",
     ben:"Is Star Citizen up? What CIG reports, refreshing itself every minute."},
    {reiter:"handlesuche", bild:"screenshot-handlesuche.png", de:"Handle-Suche", en:"Handle search",
     bde:"Wer steckt hinter einem Handle oder einer Org? Name, Organisationen, Rang und Mitglieder, freundlich, neutral, feindlich oder beobachtet markiert. Der Reiter Beziehungen zeigt alle Markierungen, mit Export und Import. „Liste laden“ holt die Liste deiner Org von einer https-Adresse.",
     ben:"Who is behind a handle or an org? Name, organizations, rank and members, marked friendly, neutral, hostile or watched. The Relations tab shows every mark, with export and import. “Load list” fetches your org's list from an https address."},
    {reiter:"danke", bild:"screenshot-danke.png", de:"Danke & Lizenzen", en:"Thanks & Licenses",
     bde:"Wer geholfen hat, steht im Programm. Wer einen Fehler meldet, wird namentlich genannt.",
     ben:"Everyone who helped is named in the program. Whoever reports a bug is named."}
  ]}
];

/* Die Farbschemata des Programms (`crates/versekit-core/src/theme.rs`) — Namen wie im Programm,
   Punkt in Akzentfarbe auf Grundfarbe. Bilder: tools/bildwerkzeug, Modus `farbschemata`.
   Prüfung 217 hält fest, dass jedes Schema hier steht und seine Bilder hat. */
var FARBSCHEMATA = [
  {schema:"original", de:"VerseKit (Original)", en:"VerseKit (original)", akzent:"#9ce430", grund:"#10141c"},
  {schema:"krt", de:"KRT (Orange)", en:"KRT (orange)", akzent:"#e77e23", grund:"#000000"},
  {schema:"eis", de:"Eis (Cyan)", en:"Ice (cyan)", akzent:"#38d6f5", grund:"#0b1219"},
  {schema:"blau", de:"Blau", en:"Blue", akzent:"#3b90ff", grund:"#0c1122"},
  {schema:"nebel", de:"Nebel (Violett)", en:"Nebula (violet)", akzent:"#a78bfa", grund:"#131020"},
  {schema:"glut", de:"Glut (Rot)", en:"Ember (red)", akzent:"#ff5a4f", grund:"#151515"},
  {schema:"kontrast", de:"Hoher Kontrast", en:"High contrast", akzent:"#ffd400", grund:"#000000"}
];
var farbLage = "original";

var sprLage = "de";
var lage = 0;
var flach = [];

function bauen(){
  var ziel = document.getElementById("reiter");
  if (!ziel) return;       // the tour lives on rundgang/ only
  ziel.innerHTML = "";
  flach = [];
  var nr = 0;
  for (var g = 0; g < GRUPPEN.length; g++){
    // A group without a name keeps the gap above its entries, without a heading.
    var kopf = document.createElement("div");
    kopf.className = "gruppe";
    kopf.textContent = GRUPPEN[g][sprLage];
    if (!GRUPPEN[g][sprLage]) kopf.setAttribute("aria-hidden", "true");
    ziel.appendChild(kopf);
    for (var e = 0; e < GRUPPEN[g].eintraege.length; e++){
      var eintrag = GRUPPEN[g].eintraege[e];
      flach.push(eintrag);
      var knopf = document.createElement("button");
      knopf.type = "button";
      knopf.textContent = eintrag[sprLage];
      knopf.setAttribute("data-nr", nr);
      knopf.onclick = (function(i){ return function(){ zeigen(i); }; })(nr);
      ziel.appendChild(knopf);
      nr++;
    }
  }
  zeigen(lage);
}

function zeigen(i){
  lage = i;
  var eintrag = flach[i];
  var datei = eintrag.bild;
  if (sprLage === "en"){
    datei = datei.replace(/\.(png|jpg)$/, "-en.$1");
  }
  // „Darstellung" zeigt das gewählte Farbschema, darunter die Auswahl.
  var farben = document.getElementById("farben");
  farben.hidden = (eintrag.reiter !== "darstellung");
  if (eintrag.reiter === "darstellung"){
    datei = "screenshot-farbschema-" + farbLage + (sprLage === "en" ? "-en" : "") + ".png";
    farbenBauen();
  }
  var bild = document.getElementById("tourbild");
  bild.src = WURZEL + "assets/" + datei;
  bild.alt = eintrag[sprLage] + " in VerseKit";
  if (bild.classList.contains("zoom")) zoomBeschriften(bild);
  document.getElementById("tourtext").textContent =
    eintrag[sprLage === "de" ? "bde" : "ben"];
  var knoepfe = document.querySelectorAll("#reiter button");
  for (var k = 0; k < knoepfe.length; k++){
    knoepfe[k].className = (k === i) ? "an" : "";
    knoepfe[k].setAttribute("aria-pressed", k === i ? "true" : "false");
  }
}

function farbenBauen(){
  var ziel = document.getElementById("farben");
  ziel.innerHTML = "";
  for (var f = 0; f < FARBSCHEMATA.length; f++){
    var schema = FARBSCHEMATA[f];
    var knopf = document.createElement("button");
    knopf.type = "button";
    knopf.className = (schema.schema === farbLage) ? "an" : "";
    knopf.setAttribute("aria-pressed", schema.schema === farbLage ? "true" : "false");
    var punkt = document.createElement("span");
    punkt.className = "punkt";
    punkt.style.background = schema.akzent;
    punkt.style.boxShadow = "0 0 0 3px " + schema.grund + ", 0 0 0 4px #555";
    knopf.appendChild(punkt);
    knopf.appendChild(document.createTextNode(schema[sprLage]));
    knopf.onclick = (function(k){ return function(){ farbLage = k; zeigen(lage); }; })(schema.schema);
    ziel.appendChild(knopf);
  }
}

function sprache(s){
  sprLage = s;
  document.documentElement.lang = s;
  document.getElementById("knopf-de").className = (s === "de") ? "an" : "";
  document.getElementById("knopf-en").className = (s === "en") ? "an" : "";
  var texte = document.querySelectorAll("[data-de]");
  for (var i = 0; i < texte.length; i++){
    texte[i].textContent = texte[i].getAttribute("data-" + s);
  }
  // Feste Bilder: die englische Fassung trägt "-en" vor der Endung.
  var bilder = document.querySelectorAll("img[data-bild]");
  for (var b = 0; b < bilder.length; b++){
    var name = bilder[b].getAttribute("data-bild");
    bilder[b].src = WURZEL + "assets/" + (s === "en" ? name.replace(/\.png$/, "-en.png") : name);
  }
  zahlZeigen();
  filmSprache();
  anderesZeigen();
  bauen();
  verlaufLaden();
}

/* Der große Knopf oben lädt direkt die Datei für das System des Besuchers.
   Nur Windows und Linux gibt es — Mac, Telefon und Unbekanntes springen
   zum Abschnitt Herunterladen, wo beide Dateien stehen.
   Die Texte laufen über data-de/data-en, damit `sprache()` sie mitnimmt. */
var system = (function(){
  var p = ((navigator.userAgentData && navigator.userAgentData.platform) ||
           navigator.platform || "") + " " + navigator.userAgent;
  if (/Android|iPhone|iPad/i.test(p)) return null;
  if (/Win/i.test(p)) return "windows";
  if (/Linux|X11/i.test(p)) return "linux";
  return null;
})();

// Every `.knopf-system` button (top of the page and the closing band) gets
// the file for the visitor's system; its text sits in `.knopf-text`, next to
// the icon.
function knopfRichten(){
  if (!system) return;
  var name = system === "windows" ? "Windows" : "Linux";
  var knoepfe = document.querySelectorAll(".knopf-system");
  for (var i = 0; i < knoepfe.length; i++){
    var text = knoepfe[i].querySelector(".knopf-text");
    knoepfe[i].href = "https://xharig.com/" + system;
    text.setAttribute("data-de", "Für " + name + " herunterladen");
    text.setAttribute("data-en", "Download for " + name);
    text.textContent = text.getAttribute("data-" + sprLage);
  }
  anderesZeigen();
}

function anderesZeigen(){
  if (!system || !document.getElementById("anderes")) return;
  var andere = system === "windows" ? "Linux" : "Windows";
  document.getElementById("anderes-link").textContent = sprLage === "de"
    ? "Andere Systeme: " + andere : "Other systems: " + andere;
  document.getElementById("anderes").hidden = false;
}

/* Das Video in der Sprache der Seite. Es startet nie von selbst: Vorschaubild,
   abgespielt wird erst auf Klick über die Bedienleiste des Browsers. */
var film = document.getElementById("film");
var FILM_STAND = "?v=5";

function filmSprache(){
  if (!film) return;       // the video is on the start page only
  var ziel = WURZEL + "assets/video/versekit-" + sprLage + ".mp4" + FILM_STAND;
  if (film.getAttribute("src") === ziel) return;
  film.pause();
  film.setAttribute("poster", WURZEL + "assets/video/versekit-" + sprLage + ".jpg" + FILM_STAND);
  film.setAttribute("src", ziel);
  film.setAttribute("aria-label", sprLage === "de"
    ? "VerseKit in 92 Sekunden" : "VerseKit in 92 seconds");
}
knopfRichten();

/* Downloadzahl: Summe aller Release-Dateien aller Versionen — dieselbe Zahl,
   die der Discord-Kanal zeigt. Ueber 100 Releases → alle Seiten lesen.
   Zehn Minuten im sessionStorage, damit Blaettern nicht jedes Mal fragt
   (GitHub erlaubt 60 Abfragen je Stunde und Besucher). */
var downloads = null;
var fassung = null;      // Nummer der neuesten fertigen Fassung, z. B. "v3.53.2"
var groessen = null;     // {windows: Bytes, linux: Bytes} der neuesten Fassung
var vtLink = null;       // VirusTotal-Bericht der neuesten Setup.exe

/* GitHub nennt zu jedem Anhang die SHA-256 (`digest`), und VirusTotal fuehrt
   den Bericht unter genau dieser Pruefsumme. Fehlt sie, bleibt der Link auf
   der Release-Seite stehen — dort steht die Zeile aus dem Bau. */
function vtAus(release){
  for (var k = 0; k < release.assets.length; k++){
    var a = release.assets[k];
    if (a.name === "VerseKit-Setup.exe" && /^sha256:[0-9a-f]{64}$/.test(a.digest || ""))
      return "https://www.virustotal.com/gui/file/" + a.digest.slice(7);
  }
  return null;
}

// Sets an element's text if the page has it; the numbers appear on the start
// page (fact sheet) and on herunterladen/ (version line, VirusTotal link).
function textSetzen(id, text){
  var el = document.getElementById(id);
  if (el) el.textContent = text;
  return el;
}

function zeigeZeile(id){
  var el = document.getElementById(id);
  if (el) el.hidden = false;
}

function vtZeigen(){
  var link = document.getElementById("vt-bericht");
  if (vtLink && link) link.href = vtLink;
}

function groessenAus(release){
  var g = {};
  for (var k = 0; k < release.assets.length; k++){
    var n = release.assets[k].name;
    if (/\.exe$/i.test(n)) g.windows = release.assets[k].size;
    if (/\.AppImage$/i.test(n)) g.linux = release.assets[k].size;
  }
  return (g.windows || g.linux) ? g : null;
}

function mb(bytes){
  var z = Math.round(bytes / 1048576);
  return z.toLocaleString(sprLage === "de" ? "de-DE" : "en-US") + " MB";
}

function kennzahlenZeigen(){
  if (fassung){
    textSetzen("kz-version-wert", fassung);
    textSetzen("fassung", fassung);
    zeigeZeile("kz-version");
  }
  if (groessen){
    var teile = [];
    if (groessen.windows) teile.push("Windows " + mb(groessen.windows));
    if (groessen.linux) teile.push("Linux " + mb(groessen.linux));
    textSetzen("kz-groesse-wert", teile.join(", "));
    zeigeZeile("kz-groesse");
  }
}

function zahlZeigen(){
  kennzahlenZeigen();
  if (downloads === null) return;
  textSetzen("downloads-zahl", downloads.toLocaleString(sprLage === "de" ? "de-DE" : "en-US"));
  zeigeZeile("downloads");
}

function zahlHolen(seite, summe){
  /* Never from the browser cache: Safari on an iPhone kept showing a two
     weeks old version (v3.70.1) from it, a private tab showed the right one.
     The ten minutes in the sessionStorage still spare the GitHub limit. */
  fetch("https://api.github.com/repos/Xharig/VerseKit/releases?per_page=100&page=" + seite, {cache: "no-store"})
    .then(function(r){ if (!r.ok) throw r.status; return r.json(); })
    .then(function(liste){
      for (var i = 0; i < liste.length; i++){
        /* Die Liste kommt neueste zuerst. Testfassungen (-rc) ueberspringen —
           die Knoepfe laden ebenfalls nur fertige Fassungen. */
        if (fassung === null && !liste[i].prerelease && !liste[i].draft){
          fassung = liste[i].tag_name;
          groessen = groessenAus(liste[i]);
          vtLink = vtAus(liste[i]);
          vtZeigen();
        }
        for (var k = 0; k < liste[i].assets.length; k++){
          /* Every installation fetches aktiv.json once a day, to be counted.
             That is no download. */
          if (liste[i].assets[k].name === "aktiv.json") continue;
          summe += liste[i].assets[k].download_count;
        }
      }
      if (liste.length === 100) return zahlHolen(seite + 1, summe);
      downloads = summe;
      try { sessionStorage.setItem("vk-downloads", JSON.stringify({n:summe, v:fassung, g:groessen, vt:vtLink, t:Date.now()})); } catch (e) {}
      zahlZeigen();
    })
    .catch(function(){});
}

try {
  var gemerkt = JSON.parse(sessionStorage.getItem("vk-downloads") || "null");
  if (gemerkt && Date.now() - gemerkt.t < 600000){
    downloads = gemerkt.n;
    if (gemerkt.v) fassung = gemerkt.v;
    if (gemerkt.g) groessen = gemerkt.g;
    if (gemerkt.vt){
      vtLink = gemerkt.vt;
      vtZeigen();
    }
  }
} catch (e) {}
if (downloads === null) zahlHolen(1, 0); else zahlZeigen();

/* Der Verlauf.
   ⚠ Es gibt KEINE Kopie der Changelogs auf dieser Seite. Gelesen werden
   CHANGELOG.md (deutsch) und CHANGELOG.en.md (englisch) aus dem Repo — GitHub
   Pages liefert sie vom selben Server aus wie diese Seite, es geht also
   nichts an Dritte. Eine abgeschriebene Liste waere die zweite Wahrheit und
   veraltete still beim naechsten Release.
   ⚠ Der Umwandler kennt nur, was die Changelogs wirklich benutzen:
   "## Version", "### Abschnitt", Aufzaehlungen (zwei Ebenen), "> " als
   Vorspann, "> [!important]" als Kasten, **fett**, `Code` und [Links](...).
   Alles wird VOR dem Einsetzen maskiert — kein Text aus der Datei wird je
   als HTML ausgefuehrt. */
var VERLAUF_DATEI = {de:"CHANGELOG.md", en:"CHANGELOG.en.md"};
var VERLAUF_ERSTE = 15;          // so viele Versionen stehen sofort da
var verlaufDaten = {};           // Sprache -> Liste der Versionen
var verlaufAlle = false;
var verlaufGeladen = null;
var verlaufFilter = "";          // "", "neu", "bess" oder "fix"

/* Every change is a card of its own, as on the page "What's new" in the
   program. The same rules as crates/versekit-core/src/changelog.rs: the
   heading names the kind, the name stands before the first colon, the card
   shows the first sentence and keeps the rest folded. */
var ARTEN = [
  ["fix", ["behoben", "fixed", "korrigiert", "bugfix"]],
  ["bess", ["geändert", "changed", "verbessert", "improved", "entfernt", "removed", "bedienung"]],
  ["neu", ["hinzugefügt", "added", "neu", "new"]]
];
var ART_WORT = {de:{neu:"Neu", bess:"Verbessert", fix:"Behoben"}, en:{neu:"New", bess:"Improved", fix:"Fixed"}};
var KURZFORMEN = ["bzw", "ca", "Nr", "inkl", "evtl", "etc", "vs", "e.g", "i.e", "St"];

function artVon(ueberschrift, bisher){
  var klein = ueberschrift.toLowerCase();
  for (var i = 0; i < ARTEN.length; i++){
    for (var k = 0; k < ARTEN[i][1].length; k++)
      if (klein.indexOf(ARTEN[i][1][k]) >= 0) return ARTEN[i][0];
  }
  return bisher;
}

// Where the first sentence ends (behind its mark) if another one follows,
// else the whole length. Marks inside brackets or „quotes“ end none.
function satzEnde(text){
  var tiefe = 0, zitat = false;
  for (var i = 0; i < text.length; i++){
    var c = text.charAt(i);
    if (c === "(") tiefe++;
    else if (c === ")") tiefe--;
    else if (c === "„") zitat = true;
    else if (c === "“" && zitat) zitat = false;
    else if ((c === "." || c === "!" || c === "?") && tiefe <= 0 && !zitat){
      var hinten = text.slice(i + 1);
      var naechstes = hinten.replace(/^\s+/, "").charAt(0);
      var gross = naechstes && naechstes === naechstes.toUpperCase() && naechstes !== naechstes.toLowerCase();
      var fassung = /^\s+\d+\.\d/.test(hinten);   // a sentence may begin with "5.9"
      if (hinten.charAt(0) !== " " || !(gross || fassung || (naechstes && "„“\"(*".indexOf(naechstes) >= 0))) continue;
      var wort = text.slice(0, i).split(/[ („]/).pop();
      if (c === "." && (wort.length === 1 || /^\d{1,2}$/.test(wort) || KURZFORMEN.indexOf(wort) >= 0)) continue;
      return i + 1;
    }
  }
  return text.length;
}

function punktTeile(text){
  var m = /^\*\*(.{1,90}?):\*\*\s*(.*)$/.exec(text) || /^([^.!?:]{1,90}):\s+(.*)$/.exec(text);
  var name = m ? m[1] : "", leib = m ? m[2] : text;
  var ende = satzEnde(leib);
  return {name: name, satz: leib.slice(0, ende), rest: leib.slice(ende).trim()};
}

function karte(punkt, art){
  var teile = punktTeile(punkt.text.join(" "));
  var unter = "";
  for (var k = 0; k < punkt.unter.length; k++) unter += "<li>" + zeile(punkt.unter[k].join(" ")) + "</li>";
  var kopf = (teile.name ? '<strong class="name">' + zeile(teile.name) + "</strong>" : "") +
    '<span class="satz">' + zeile(teile.satz) + "</span>";
  var klasse = 'class="punkt ' + art + '" title="' + ART_WORT[sprLage][art] + '"';
  if (!teile.rest && !unter) return "<div " + klasse + ">" + kopf + "</div>";
  return "<details " + klasse + "><summary>" + kopf + '</summary><div class="rest">' +
    (teile.rest ? "<p>" + zeile(teile.rest) + "</p>" : "") + (unter ? "<ul>" + unter + "</ul>" : "") +
    "</div></details>";
}

function maske(s){
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
          .replace(/"/g, "&quot;");
}

function zeile(s){
  var t = maske(s);
  t = t.replace(/`([^`]+)`/g, "<code>$1</code>");
  // Fett darf Kursives enthalten, etwa **Eigener Bereich *Schiffe***.
  t = t.replace(/\*\*((?:[^*]|\*[^*]+\*)+)\*\*/g, "<strong>$1</strong>");
  t = t.replace(/\*([^*\s][^*]*)\*/g, "<em>$1</em>");
  t = t.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, function(_, text, ziel){
    // Nur echte Adressen und Verweise auf Dateien im Repo — kein "javascript:".
    if (/^https:\/\//.test(ziel)) return '<a href="' + ziel + '">' + text + "</a>";
    if (/^[\w.\/#-]+$/.test(ziel))
      return '<a href="https://github.com/Xharig/VerseKit/blob/main/' + ziel + '">' + text + "</a>";
    return text;
  });
  return t;
}

function umwandeln(zeilen){
  var html = "", absatz = [], liste = null, zitat = null, art = "neu";

  function absatzEnde(){
    if (absatz.length) html += "<p>" + zeile(absatz.join(" ")) + "</p>";
    absatz = [];
  }
  function listeEnde(){
    if (!liste) return;
    for (var i = 0; i < liste.length; i++) html += karte(liste[i], art);
    liste = null;
  }
  function zitatEnde(){
    if (!zitat) return;
    var teile = [], jetzt = [];
    for (var i = 0; i < zitat.zeilen.length; i++){
      if (zitat.zeilen[i] === "") { if (jetzt.length) teile.push(jetzt); jetzt = []; }
      else jetzt.push(zitat.zeilen[i]);
    }
    if (jetzt.length) teile.push(jetzt);
    var innen = "";
    for (var t = 0; t < teile.length; t++) innen += "<p>" + zeile(teile[t].join(" ")) + "</p>";
    html += '<div class="' + (zitat.kasten ? "kasten" : "vorspann") + '">' + innen + "</div>";
    zitat = null;
  }
  function allesEnde(){ absatzEnde(); listeEnde(); zitatEnde(); }

  for (var n = 0; n < zeilen.length; n++){
    var z = zeilen[n];
    if (/^>/.test(z)){
      absatzEnde(); listeEnde();
      var rest = z.replace(/^> ?/, "");
      if (/^\[!\w+\]/.test(rest)){
        zitatEnde();
        zitat = {kasten:true, zeilen:[]};
        rest = rest.replace(/^\[!\w+\]\s*/, "");
        if (rest) zitat.zeilen.push(rest);
        continue;
      }
      if (!zitat) zitat = {kasten:false, zeilen:[]};
      zitat.zeilen.push(rest.trim());
      continue;
    }
    zitatEnde();
    if (/^### /.test(z)){
      allesEnde();
      art = artVon(z.slice(4), art);
      html += '<h3 data-art="' + art + '">' + zeile(z.slice(4)) + "</h3>";
      continue;
    }
    if (/^- /.test(z)){
      absatzEnde();
      if (!liste) liste = [];
      liste.push({text:[z.slice(2)], unter:[]});
      continue;
    }
    if (/^\s{2,}- /.test(z) && liste){
      liste[liste.length - 1].unter.push([z.replace(/^\s+- /, "")]);
      continue;
    }
    if (/^\s+\S/.test(z) && liste){
      // Fortsetzung des letzten Punkts (oder Unterpunkts)
      var letzter = liste[liste.length - 1];
      var ziel = letzter.unter.length ? letzter.unter[letzter.unter.length - 1] : letzter.text;
      ziel.push(z.trim());
      continue;
    }
    if (z.trim() === ""){ absatzEnde(); continue; }
    listeEnde();
    absatz.push(z.trim());
  }
  allesEnde();
  return html;
}

// Release dates as "DD.MM.YYYY" and "D Mon YYYY"; UTC, so no time zone
// moves a date by one day.
var DATUM = {
  de: new Intl.DateTimeFormat("de-DE", {dateStyle: "medium", timeZone: "UTC"}),
  en: new Intl.DateTimeFormat("en-GB", {dateStyle: "medium", timeZone: "UTC"})
};

// The kinds of a version (for the filter) and the first sentence of its lead
// (shown while it is closed).
function versionLesen(v){
  var art = "neu", vorspann = [], vorbei = false;
  v.arten = {};
  for (var n = 0; n < v.zeilen.length; n++){
    var z = v.zeilen[n];
    if (/^>/.test(z) && !vorbei){ vorspann.push(z.replace(/^> ?/, "").replace(/^\[!\w+\]\s*/, "").trim()); continue; }
    if (vorspann.length) vorbei = true;
    if (/^### /.test(z)) art = artVon(z.slice(4), art);
    else if (/^[-*] /.test(z)) v.arten[art] = true;
  }
  var satz = vorspann.filter(Boolean).join(" ");
  v.kurz = satz.slice(0, satzEnde(satz));
}

function zerlegen(text){
  var bloecke = text.split(/\n(?=## )/), liste = [];
  for (var i = 0; i < bloecke.length; i++){
    var kopf = bloecke[i].split("\n", 1)[0];
    var m = /^## (v[\w.\-]+)\s*-\s*(\d{4})-(\d{2})-(\d{2})/.exec(kopf);
    if (!m) continue;      // Titel der Datei und "Unveroeffentlicht" fallen weg
    liste.push({
      nummer: m[1],
      datum: DATUM[sprLage].format(new Date(Date.UTC(+m[2], m[3] - 1, +m[4]))),
      test: /-(rc|beta|alpha|dev)/.test(m[1]),
      roh: bloecke[i].toLowerCase(),
      zeilen: bloecke[i].split("\n").slice(1),
      html: null
    });
    versionLesen(liste[liste.length - 1]);
  }
  return liste;
}

// Empty rows in the shape of closed versions, shown until the changelog is there.
function platzhalterZeigen(){
  var ziel = document.getElementById("verlauf");
  var reihe = '<div class="platzhalter" aria-hidden="true"><i></i><i></i><i></i></div>';
  ziel.classList.remove("angekommen");
  ziel.setAttribute("aria-busy", "true");
  ziel.innerHTML = new Array(7).join(reihe);
}

function verlaufLaden(){
  if (!document.getElementById("verlauf")) return;   // aenderungen/ only
  if (verlaufGeladen === sprLage) return;
  document.getElementById("verlauf-suche").placeholder =
    sprLage === "de" ? "Suchen, z. B. Hangar oder 3.50 …" : "Search, e.g. hangar or 3.50 …";
  document.getElementById("verlauf-suche").setAttribute("aria-label", sprLage === "de" ? "Änderungen durchsuchen" : "Search the changes");
  var leeren = document.getElementById("verlauf-leeren");
  leeren.title = sprLage === "de" ? "Suche leeren" : "Clear search";
  leeren.setAttribute("aria-label", leeren.title);
  if (verlaufDaten[sprLage]){ verlaufGeladen = sprLage; verlaufZeigen(); return; }
  var spr = sprLage;
  document.getElementById("verlauf-zahl").textContent = spr === "de" ? "Wird geladen …" : "Loading …";
  platzhalterZeigen();
  fetch(WURZEL + VERLAUF_DATEI[spr])
    .then(function(r){ if (!r.ok) throw r.status; return r.text(); })
    .then(function(text){
      verlaufDaten[spr] = zerlegen(text);
      if (spr === sprLage){
        verlaufGeladen = spr;
        verlaufZeigen();
        document.getElementById("verlauf").classList.add("angekommen");
      }
    })
    .catch(function(){
      // Ohne Datei bleibt der Weg zu GitHub — die Seite bricht nicht.
      var ziel = document.getElementById("verlauf");
      ziel.innerHTML = "";
      ziel.removeAttribute("aria-busy");
      document.getElementById("verlauf-zahl").innerHTML =
        (spr === "de" ? "Der Verlauf ließ sich nicht laden. " : "The history could not be loaded. ") +
        '<a href="https://github.com/Xharig/VerseKit/blob/main/' + VERLAUF_DATEI[spr] + '">' +
        (spr === "de" ? "Auf GitHub lesen" : "Read it on GitHub") + "</a>";
    });
}

function filterWaehlen(art){
  verlaufFilter = art;
  verlaufZeigen();
}

function sucheLeeren(){
  var feld = document.getElementById("verlauf-suche");
  feld.value = "";
  verlaufZeigen();
  feld.focus();
}

function verlaufZeigen(){
  var feld = document.getElementById("verlauf-suche");
  document.getElementById("verlauf-leeren").hidden = !feld.value;
  var alle = verlaufDaten[sprLage];
  if (!alle) return;
  var suche = feld.value.trim().toLowerCase();
  var mitTest = document.getElementById("verlauf-test").checked;
  var treffer = [], sichtbar = 0;
  for (var i = 0; i < alle.length; i++){
    if (alle[i].test && !mitTest) continue;
    sichtbar++;            // Grundmenge fuer „X von Y" — ohne ausgeblendete Testfassungen
    if (suche && alle[i].roh.indexOf(suche) < 0) continue;
    if (verlaufFilter && !alle[i].arten[verlaufFilter]) continue;
    treffer.push(alle[i]);
  }
  // While searching every match, otherwise the newest ones first.
  var zeigen = (suche || verlaufAlle) ? treffer : treffer.slice(0, VERLAUF_ERSTE);
  var ziel = document.getElementById("verlauf");
  ziel.innerHTML = "";
  ziel.removeAttribute("aria-busy");
  ziel.setAttribute("data-filter", verlaufFilter);
  var knoepfe = document.querySelectorAll("#verlauf-filter button");
  for (var f = 0; f < knoepfe.length; f++)
    knoepfe[f].setAttribute("aria-pressed", String(knoepfe[f].getAttribute("data-art") === verlaufFilter));
  for (var k = 0; k < zeigen.length; k++){
    var v = zeigen[k];
    var kasten = document.createElement("details");
    kasten.className = "version";
    var kopf = document.createElement("summary");
    kopf.innerHTML = '<span class="nummer">' + maske(v.nummer) + '</span><span class="datum">' +
      v.datum + "</span>" + (v.test ? '<span class="test">' + (sprLage === "de" ? "Testfassung" : "Test build") + "</span>" : "") +
      (v.kurz ? '<span class="kurz">' + zeile(v.kurz) + "</span>" : "");
    kasten.appendChild(kopf);
    var inhalt = document.createElement("div");
    inhalt.className = "inhalt";
    kasten.appendChild(inhalt);
    // Erst beim Aufklappen umwandeln — 290 Versionen auf einmal braucht niemand.
    kasten.addEventListener("toggle", (function(v, inhalt){
      return function(){
        if (!this.open || inhalt.innerHTML) return;
        if (v.html === null) v.html = umwandeln(v.zeilen);
        inhalt.innerHTML = v.html;
      };
    })(v, inhalt));
    // Only the newest version is open; a filter opens every version it lists.
    if ((k === 0 && !suche) || verlaufFilter) kasten.open = true;
    ziel.appendChild(kasten);
  }
  var zahl = sprLage === "de"
    ? (suche ? treffer.length + " von " + sichtbar + " Versionen passen"
             : "Zeigt " + zeigen.length + " von " + treffer.length + " Versionen")
    : (suche ? treffer.length + " of " + sichtbar + " versions match"
             : "Showing " + zeigen.length + " of " + treffer.length + " versions");
  document.getElementById("verlauf-zahl").textContent = zahl;
  document.getElementById("verlauf-mehr").hidden =
    !!suche || zeigen.length >= treffer.length;
}

/* Anchor addresses of the former single page lead to the pages that hold
   those parts now, so old links keep working. */
var ALTE_ADRESSEN = {
  "#alle-aenderungen": "aenderungen/", "#aenderungen": "aenderungen/",
  "#fragen-alle": "fragen/", "#fragen": "fragen/",
  "#laden": "herunterladen/", "#sicher": "herunterladen/#sicher",
  "#tour": "rundgang/", "#ansichten": "rundgang/"
};

/* Each language has its own address: German at "/", English at "/en/", and
   every sub-page the same below it ("/rundgang/", "/en/rundgang/"; generated
   by tools/seite_en_bauen.py). The page language comes from <html lang>,
   never from the browser: search engines read the page with an English
   browser and would otherwise never see the German text. A language picked
   once (button, bar or closing the bar) is remembered and opens directly
   from then on. Without a choice, a bar offers the other version when the
   browser prefers it. */
var seitenSprache = document.documentElement.lang === "en" ? "en" : "de";
// This page's place below the language root, e.g. "" or "rundgang/".
var seitenPfad = location.href.split("#")[0].split("?")[0]
  .slice(WURZEL.length).replace(/^en\//, "").replace(/index\.html$/, "");
function alteAdresseUmleiten(){
  if (seitenPfad === "" && ALTE_ADRESSEN[location.hash]){
    location.replace(WURZEL + (seitenSprache === "en" ? "en/" : "") + ALTE_ADRESSEN[location.hash]);
  }
}
alteAdresseUmleiten();
window.addEventListener("hashchange", alteAdresseUmleiten);
var ADRESSE = {de: WURZEL + seitenPfad, en: WURZEL + "en/" + seitenPfad};
var gewaehlt = null;
try { gewaehlt = localStorage.getItem("vk-sprache"); } catch (e) {}

function spracheMerken(s){
  try { localStorage.setItem("vk-sprache", s); } catch (e) {}
}

function spracheWechseln(s, event){
  spracheMerken(s);
  if (event) event.preventDefault();
  if (s === seitenSprache) return;
  location.href = ADRESSE[s] + location.hash;
}

if ((gewaehlt === "de" || gewaehlt === "en") && gewaehlt !== seitenSprache){
  location.replace(ADRESSE[gewaehlt] + location.hash);
}

var browserSprache = ((navigator.languages && navigator.languages[0]) ||
                      navigator.language || "de").toLowerCase();
var browserWill = browserSprache.indexOf("de") === 0 ? "de" : "en";
if (!gewaehlt && browserWill !== seitenSprache){
  document.getElementById("hinweis-sprache-text").textContent = browserWill === "en"
    ? "This page is also available in English." : "Diese Seite gibt es auch auf Deutsch.";
  var hinweisLink = document.getElementById("hinweis-sprache-link");
  hinweisLink.textContent = browserWill === "en" ? "English version" : "Zur deutschen Fassung";
  hinweisLink.href = ADRESSE[browserWill];
  hinweisLink.lang = browserWill;
  hinweisLink.addEventListener("click", function(event){ spracheWechseln(browserWill, event); });
  var hinweisZu = document.getElementById("hinweis-sprache-zu");
  hinweisZu.setAttribute("aria-label", seitenSprache === "de" ? "Hinweis schließen" : "Close notice");
  hinweisZu.title = hinweisZu.getAttribute("aria-label");
  hinweisZu.addEventListener("click", function(){
    spracheMerken(seitenSprache);
    document.getElementById("hinweis-sprache").hidden = true;
  });
  document.getElementById("hinweis-sprache").hidden = false;
}

sprache(seitenSprache);

/* Event handlers instead of onclick and the like in the HTML: the content
   security policy of the page allows no inline code. */
function beiEreignis(id, art, handler){
  var el = document.getElementById(id);
  if (el) el.addEventListener(art, handler);
}
beiEreignis("knopf-de", "click", function(event){ spracheWechseln("de", event); });
beiEreignis("knopf-en", "click", function(event){ spracheWechseln("en", event); });
beiEreignis("knopf-aeltere", "click", function(){ verlaufAlle = true; verlaufZeigen(); });
beiEreignis("verlauf-suche", "input", verlaufZeigen);
beiEreignis("verlauf-suche", "keydown", function(event){ if (event.key === "Escape") sucheLeeren(); });
beiEreignis("verlauf-leeren", "click", sucheLeeren);
beiEreignis("verlauf-test", "change", verlaufZeigen);
beiEreignis("verlauf-filter", "click", function(event){
  var knopf = event.target.closest("button");
  if (knopf) filterWaehlen(knopf.getAttribute("data-art"));
});

/* Click to enlarge: every img.zoom opens in a plain lightbox. Enter or Space
   on the focused picture does the same; Escape, a click, the close button or
   the browser's back button shuts it and focus returns to the picture. No
   library, no inline code. */
var lbBox = null, lbBild = null, lbZu = null, lbZurueck = null;

function zoomBeschriften(img){
  img.setAttribute("aria-label", (img.alt ? img.alt + ". " : "") +
    (seitenSprache === "de" ? "Zum Vergrößern anklicken" : "Click to enlarge"));
}

function lightboxBauen(){
  lbBox = document.createElement("div");
  lbBox.className = "lightbox";
  lbBox.hidden = true;
  lbBox.setAttribute("role", "dialog");
  lbBox.setAttribute("aria-modal", "true");
  lbBild = document.createElement("img");
  lbZu = document.createElement("button");
  lbZu.type = "button";
  lbZu.className = "lightbox-zu";
  var xText = seitenSprache === "de" ? "Bild schließen" : "Close picture";
  lbZu.setAttribute("aria-label", xText);
  lbZu.title = xText;
  var svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("class", "ic");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "2");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  svg.setAttribute("aria-hidden", "true");
  var d1 = document.createElementNS("http://www.w3.org/2000/svg", "path");
  d1.setAttribute("d", "M18 6 6 18");
  var d2 = document.createElementNS("http://www.w3.org/2000/svg", "path");
  d2.setAttribute("d", "m6 6 12 12");
  svg.appendChild(d1);
  svg.appendChild(d2);
  lbZu.appendChild(svg);
  lbBox.appendChild(lbBild);
  lbBox.appendChild(lbZu);
  lbBox.addEventListener("click", lightboxZu);
  document.body.appendChild(lbBox);
}

function lightboxAuf(img){
  if (!lbBox) lightboxBauen();
  lbZurueck = img;
  lbBild.src = img.currentSrc || img.src;
  lbBild.alt = img.alt;
  lbBox.hidden = false;
  document.body.classList.add("lb-offen");
  // An entry of its own in the history, so that "back" closes the picture and stays on the page.
  history.pushState({lightbox: true}, "");
  lbZu.focus();
}

/* Closed by the visitor: the history entry of the picture goes with it. */
function lightboxZu(){
  if (!lbBox || lbBox.hidden) return;
  lightboxWeg();
  if (history.state && history.state.lightbox) history.back();
}

function lightboxWeg(){
  if (!lbBox || lbBox.hidden) return;
  lbBox.hidden = true;
  document.body.classList.remove("lb-offen");
  if (lbZurueck) lbZurueck.focus();
}

(function(){
  var bilder = document.querySelectorAll("img.zoom");
  for (var z = 0; z < bilder.length; z++){
    bilder[z].tabIndex = 0;
    bilder[z].setAttribute("role", "button");
    zoomBeschriften(bilder[z]);
  }
  window.addEventListener("popstate", lightboxWeg);
  document.addEventListener("click", function(event){
    var ziel = event.target.closest ? event.target.closest("img.zoom") : null;
    if (ziel) lightboxAuf(ziel);
  });
  document.addEventListener("keydown", function(event){
    if (lbBox && !lbBox.hidden){
      if (event.key === "Escape"){ lightboxZu(); }
      else if (event.key === "Tab"){ event.preventDefault(); lbZu.focus(); }
      return;
    }
    if ((event.key === "Enter" || event.key === " ") && event.target.classList &&
        event.target.classList.contains("zoom")){
      event.preventDefault();
      lightboxAuf(event.target);
    }
  });
})();
