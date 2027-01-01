# Changelog

**Deutsch** · [English](CHANGELOG.en.md)

Alle wichtigen Änderungen an diesem Projekt werden hier dokumentiert.

Das Projekt nutzt SemVer: `MAJOR.MINOR.PATCH`.

## v5.15.0-rc1 - 2027-01-01

> Testversion 5.15.0-rc1: Du meldest Fehler direkt in VerseKit, siehst vorher, was
> öffentlich wird, und liest die Antwort unter „Meine Meldungen“. Dazu kommen eine
> Landehilfe, das Farbschema „Blau“, Stream-Deck-Profile für weitere Größen und
> Bilder für drei weitere Geräte in der Joystick-Karte.

### Neu

- **Fehler melden über GitHub, mit Antworten in VerseKit:** Du wählst Art und Bereich und siehst vor dem Senden, was öffentlich auf GitHub steht und was privat beim Entwickler bleibt. Ein GitHub-Konto brauchst du nicht. Unter „Meine Meldungen“ liest du Antworten und schreibst zurück. Ältere Fassungen senden weiter, ihre Berichte bleiben privat.
- **Antworten im Overlay:** Gibt es auf eine deiner Meldungen eine neue Antwort, steht im offenen Overlay eine Zeile über den Reitern, dazu ein Hinweis mit dem Titel und eine Zahl am Reiter „Hinweise“. Ein Klick öffnet „Meine Meldungen“. Der Text der Antwort steht nicht im Overlay. Dasselbe passiert, wenn eine deiner Meldungen erledigt ist. Abschalten kannst du es in den Einstellungen des Overlays.
- **Overlay, neue Hinweise:** Was kommt, während das Overlay eingeklappt oder versteckt ist, zählt beim Aufklappen noch als neu, auch ohne Reiter.
- **Landehilfe:** Eine neue Kachel rechnet aus Radarhöhe und Sinkrate, wie lange es bis zum Boden dauert. Unter 10 Sekunden wird sie gelb, unter 5 Sekunden rot. Auf breiten Kacheln stehen Abstand und Sinkrate daneben. Über unebenem Boden ist die Zeit eine Schätzung. Anregung: HoboKit (Hobo Security).
- **Kacheln nur bei Bedarf:** Im Reiter „Anpassen“ wählst du für jede Kachel des Dashboards, wann sie erscheint: immer, nur bei einer Warnung oder nur beim Sinken. „Nur bei einer Warnung“ steht nur bei Kacheln zur Wahl, die eine Warnung kennen. Das gilt in der Übersicht und im Overlay. Ab Werk steht alles auf „Immer“. Anregung: HoboKit (Hobo Security).
- **Presets weitergeben:** Du speicherst ein Preset als Datei und öffnest die Datei eines anderen Spielers. Vor dem Hinzufügen siehst du, was drinsteht. Es kommt immer als neues Preset dazu, und in der Datei steht nichts über dich. Anregung: HoboKit (Hobo Security).
- **Hinter dem Auftrag steht, was du gerade brauchst:** Im Overlay schaltest du bei den laufenden Aufträgen zwischen „Baupläne“ und „Aktuelles Ziel“ um. Mit dem Ziel steht der Wortlaut des Spiels direkt hinter dem Titel, weitere Ziele werden gezählt. Dieselbe Wahl gibt es in den Einstellungen des Overlays. Ab Werk bleibt es bei den Bauplänen.
- **Ausstattungen mit dem KRT Profit Basetool abgleichen:** Ein eigener Schalter im Hangar-Bereich gleicht die Ausstattungen der verknüpften Schiffe in beide Richtungen ab. Vor dem ersten Mal siehst du eine Vorschau. Konflikte und Löschungen fragt VerseKit nach, vorher sichert es den Hangar. Welche Ausstattung im Spiel eingebaut ist, bleibt bei dir. Dafür braucht es im Basetool drei zusätzliche Erlaubnisse, sonst bleibt alles wie bisher.
- **Farbschema „Blau“:** Unter „Darstellung“ gibt es ein siebtes Farbschema in kräftigem Blau. Es gilt wie die anderen für das Overlay und alle Fenster. Wunsch von MDCommander.
- **Stream Deck, virtuelle Decks und Stream Deck Mobile in jeder Größe:** Das virtuelle Stream Deck bekommt jetzt ein eigenes Profil, und Stream Deck Mobile auch in kleineren Größen. Es gibt sie in 8 × 4, 5 × 3, 3 × 4 und 3 × 2, das Plugin nimmt die größte, die passt. Änderst du die Größe, wechselt das Deck auf dieselbe Seite im passenden Profil. Je Größe fragt die Stream-Deck-Software einmal, ob sie das Profil installieren soll. Größenwechsel erkennt sie ab Version 7.0. Dein bisheriges Profil bleibt, wie es ist.
- **Joystick-Karte, Stick anlernen:** Der Schubhebel Virpil MongoosT-50CM3, der Logitech X52 und der Logitech X56 haben jetzt ein Bild. Ihre Knopfnummern sind nicht verlässlich bekannt, deshalb lernst du sie einmal an: Im Bild blinkt eine Stelle, du drückst sie am Gerät, und VerseKit merkt sich die Nummer für dieses Gerät. Du kannst Stellen überspringen, einen Schritt zurückgehen, eine einzelne Stelle neu anlernen oder alles verwerfen. Liegt ein Knopf schon an einer anderen Stelle, fragt VerseKit nach. An deiner Belegung ändert sich nichts. Was in keinem Bild zu sehen ist, steht unter „Weitere Eingaben“. Geprüft ist das bisher nur mit nachgestellten Eingaben. Hast du eines der Geräte, sag gern Bescheid, ob alles passt.
- **Stream Deck, abgeschaltete Emotes:** Emotes, die Star Citizen gerade abgeschaltet hat, tragen in der Auswahl den Hinweis „im Spiel abgeschaltet“. Zurzeit sind das zum Beispiel Verbeugen, Tanzen, Schlafen und Verspotten. Schaltet das Spiel sie wieder ein, verschwindet der Hinweis von selbst. Deine Tasten bleiben, wie sie sind.
- **Lizenztexte:** VerseKit liefert jetzt die Lizenztexte aller verwendeten freien Bibliotheken mit. Du findest sie unter „Danke & Lizenzen“ und als Datei „LIZENZEN-Bibliotheken.txt“ neben dem Programm, unter Linux im AppImage unter `usr/share/doc/versekit`.
- **Notizen, Markdown:** Schreibst du `**fett**`, `*kursiv*`, `~~durchgestrichen~~`, `- ` oder `1. `, formatiert VerseKit den Text sofort, auch in den Notizen über dem Spiel. Auch eingefügter Markdown-Text mit Listen und Tabellen erscheint gleich formatiert. Strg+Z holt die Zeichen zurück, und „Als Markdown kopieren“ gibt dir die Notiz als Markdown-Text. Idee von Horthy [KRT].
- **Aktive Installationen zählen:** VerseKit holt einmal am Tag die kleine Datei `aktiv.json` aus dem Release seiner eigenen Version bei GitHub, damit sich zählen lässt, wie viele Installationen es je Version gibt. Das gilt für alle, auch wenn du bei „Nutzung zählen lassen“ mit „Nein“ geantwortet hast. Mit geht nur die Kennung mit der Versionsnummer, GitHub sieht wie bei jedem Abruf die IP-Adresse, und Xharig sieht nur eine Summe. Mit `VERSEKIT_NO_NET=1` unterbleibt es. Einzelheiten stehen in der Datenschutz-Erklärung.

### Geändert

- **Fehler melden:** „GitHub-Formular …“ und „Angaben kopieren“ gibt es nicht mehr. „Als ZIP speichern“ erscheint, wenn das Senden nicht geklappt hat oder gerade nicht geht, und lässt deinen Text stehen.
- **Stream Deck mit 32 Tasten, Auswahl statt Blättern:** Auf dem XL, auf Stream Deck Mobile und auf dem virtuellen Deck in 8 × 4 öffnet ein Druck auf Flug, Arbeit, Zu Fuß oder VerseKit jetzt eine Auswahl mit einer großen Taste je Seite. Jede Seite geht über ihre Taste auf, Folgeblätter gibt es nicht mehr. Ein weiterer Druck auf denselben Bereich öffnet seine erste Seite und blättert dann weiter, lang gedrückt kommst du zur Auswahl zurück. Punkte und ein kleiner Name auf der Taste zeigen, welche Seite offen ist. Kein Text und kein Punkt berührt mehr die Ecken der Taste, lange Namen stehen zweizeilig. Auf den englischen Profilen stehen jetzt auch die Plus- und Minus-Tasten auf Englisch. Die Stream-Deck-Software fragt einmal, ob sie das neue Profil installieren soll.
- **Stream Deck MK.2, Mini und kleine Größen, Auswahl statt Blättern:** Auch der MK.2, der Mini und die Größen 5 × 3, 3 × 4 und 3 × 2 von Stream Deck Mobile und den virtuellen Decks öffnen jetzt eine Auswahl mit einer großen Taste je Seite. Passt eine Seite nicht auf die Tasten, ist sie geteilt, und die Taste des Bereichs blättert hindurch. Bei 5 × 3 und 3 × 4 liegen „Annehmen“ und „Ablehnen“ auf jeder Seite, bei 3 × 2 auf einer Startseite, die du erreichst, wenn du auf der Auswahl den Bereich lang drückst. Keine Aktion des bisherigen Profils fehlt. Die Stream-Deck-Software fragt einmal, ob sie das neue Profil installieren soll. Neo, + und + XL bleiben wie bisher.
- **Schiffe ohne Frachtangabe:** Wo die Spieldaten keine Fracht nennen, steht jetzt „unbekannt“ statt „0 SCU“.
- **Hangar, Name im RSI-Store:** Für weitere Schiffe kennt VerseKit den Namen aus dem RSI-Store, zum Beispiel „Carrack w/C8X“, „Dragonfly Black“ oder „600i Explorer“, und ordnet Käufe unter diesem Namen dem Schiff zu.

### Behoben

- **Overlay, Hilfetexte:** Ein Hilfetext ragt nicht mehr rechts aus einem schmalen Overlay.
- **Nach oben:** Der Knopf „Nach oben“ wirkt auch dann, wenn sich die Liste im selben Moment verschiebt, zum Beispiel weil der Streifen zum Katalog erscheint, und die Liste springt danach nicht mehr von selbst.
- **Baupläne bei Aufträgen:** Aufträge ohne Bauplan-Belohnung, etwa viele „Verified Bounty“, zeigten den Bauplan-Stand eines anderen Auftrags mit gleichem Titel. Jetzt steht dort kein Stand mehr, im Overlay und auf der Übersicht. Unteraufträge zählen ihre eigenen Baupläne. Dafür liest VerseKit den Katalog einmal neu aus den Spieldaten.
- **Warnlampe Kühlung:** Die Lampe COOL stand immer auf „aus“, auch mit laufenden Kühlern. Sind die Kühler eingeschaltet, zeigt sie jetzt „In Ordnung“, Warnungen bleiben wie bisher. Gemeldet von Lord Cyberus [KRT].
- **Erster Start:** Auf einem frischen Rechner erschien „Fehler melden (1)“, weil der Ordner für die Spieltasten des Stream Decks noch fehlte. VerseKit legt ihn jetzt selbst an.
- **Ältere Version:** Nach dem Zurückgehen auf eine ältere Version bleiben die XP in den Auftragstiteln erhalten, sofern diese ältere Version 5.15.0-rc1 oder neuer ist. VerseKit liest die Daten dafür neu aus den Spieldaten, auch die Stufen der Raffinerie-Verfahren.
- **Qualität je Rezeptplatz:** Die Qualität eines selbst gebauten Teils wird jetzt am Platz im Rezept gespeichert. Hätte ein Bauplan zwei gleich benannte Plätze, bekäme jeder seinen eigenen Regler. Derzeit gibt es im Spiel keinen solchen Bauplan.
- **Batterieplatz des Schiffs:** In der Ausstattung steht er jetzt als „fest verbaut“, statt „Größe unbekannt“ und eine Liste aller Batterien zu zeigen (zum Beispiel bei der Gladius). Die Batterien in Radaren bleiben wählbar.
- **Hersteller bei Bauplänen:** Die Helme Novikov und Pembroke nennen jetzt ihren Hersteller Caldera. Bauplan-Katalog, „Herstellung“, Wertetabelle und Shops zeigen bei jedem Gegenstand denselben Hersteller, und zwar den aus der Beschreibung im Spiel. Der Schild Glacis kommt jetzt zum Beispiel überall von Basilisk.
- **Fertigung, Bergbau-Gadgets:** Die herstellbaren Bergbau-Gadgets wie OptiMax oder BoreMax stehen unter „Utility · Gadgets“ statt unter „Sonstiges“.
- **Basetool-Abgleich:** Eine Antwort auf eine Rückfrage gilt nur noch für das, was auf der Karte stand: Haben sich die Mengen im Lager inzwischen geändert oder ist das Schiff oder der Bauplan wieder hier, fragt VerseKit neu.
- **Stream Deck, Blättertaste:** Der Pfeil auf der Taste zum Blättern ist jetzt so groß wie die anderen Symbole.
- **Stream Deck, Punkte der Seitentasten:** Bei vielen Unterseiten bleibt die Punktreihe ganz auf der Taste.
- **Biometrie:** Das Skelett war in den Farbschemata mit orangem, rotem und gelbem Akzent bräunlich oder trüb. Jetzt ist es dort hellgrau. Gemeldet von Lord Cyberus [KRT].
- **Zerlegen, Dauer:** Zerlegen zeigt wieder die richtige Dauer statt 0 Sekunden.

## v5.14.0 - 2026-12-29

> Update 5.14.0 zeigt gleiche Angaben überall gleich: Baupläne, Belohnungen, Finanzen,
> Lager und Statistik stimmen auf Seite, Overlay und Stream Deck überein. Dazu kommen
> ein neuer Auftragsfinder, farbige Warnkacheln mit eigenen Symbolen, ein Skelett in
> der Biometrie-Karte und der Weg zurück auf dein eigenes Stream-Deck-Profil.

### Neu

- **Lange Seiten:** Suche, Filter und Spaltenköpfe bleiben oben stehen, nur die Liste läuft darunter durch. Nach etwa einer Fensterhöhe erscheint unten rechts ein Knopf „Nach oben“.
- **Stream Deck, automatischer Wechsel und Taste „Zurück“:** Startet Star Citizen, wechselt dein Stream Deck von selbst auf das VerseKit-Profil. Mit der neuen Taste „Zurück“ kommst du wieder auf dein eigenes Profil. Sie ersetzt den langen Druck auf „VerseKit“, dafür das neue Profil einrichten. Den Wechsel kannst du auf der Seite „Stream Deck“ abschalten.
- **Stream Deck, Taste „VerseKit-Profil öffnen“:** Die neue Taste legst du auf dein eigenes Profil, auch als Schritt einer Multi-Aktion. Sie öffnet das VerseKit-Profil, mit „Zurück“ kommst du wieder auf dein eigenes. Sie geht auch ohne laufendes VerseKit.
- **Stream Deck, mehr Tasten auf kleinen Geräten:** Auf Mini, Neo, MK.2 und XL gibt es jetzt auch die Tasten, die dort fehlten, zum Beispiel Scan-Winkel, Salvage-Modifier, Haltung und Rolle. Auch sie kommen mit dem neuen Profil.
- **Joystick-Karte, VKB Gladiator links:** Der VKB Gladiator NXT EVO für die linke Hand hat jetzt auch sein eigenes Bild. VerseKit erkennt ihn am Namen.
- **Bergbau:** Die QV Breaker Stations in Nyx stehen als eigener Ort mit Savrilium und Torit in der Liste.
- **Flottenanalyse:** Neuer Bereich „Crafting / Fertigung“ und neue Schiffe wie M60, Marauder und Hyūn. Die Daten stammen von Maluh.
- **Handelsrouten aus dem Basetool, für Mitglieder mit Basetool-Verbindung:** Unter „Handel“ kannst du im Reiter „Fahrten“ neben der Rechnung von VerseKit auch die Handelsrouten des KRT Profit Basetools suchen, speichern und Schritt für Schritt abfliegen. Das geht, sobald das Basetool sie freigibt und du beim Basetool in den Einstellungen die Erlaubnis dafür erteilst. Ohne Verbindung bleibt die Seite, wie sie ist.
- **Einrichtung fragt zuerst nach dem Datenordner:** Auf einem neuen Rechner fragt VerseKit, wo deine Daten liegen sollen, und speichert vorher nichts. Lässt sich der Ordner nicht beschreiben, sagt es dir, warum. Danke an tpihl.
- **Auftragsfinder, neue Aufträge:** Aufträge aus dem neuesten Patch tragen die Marke „Neu“, und ein Auswahlfeld zeigt nur die Neuen einer Spielversion.
- **Menü:** Unter Allgemein kannst du abschalten, dass beim Springen auf eine Seite ihre Menügruppe zuklappt.
- **Zweiter nötiger Ruf:** Verlangt ein Auftrag zusätzlich einen Rang bei einer Gilde oder einen zweiten Rang, steht er jetzt dabei: im Auftragsfinder, unter „Woher?“ und in den Texten im Spiel.
- **Startaufträge:** Der Auftragsfinder markiert Aufträge, die weitere freischalten, mit „Start“, sagt wie viele, und lässt sich auf sie eingrenzen.
- **Ruf-Stufen an allen Rängen:** Im Reputationsmenü steht jetzt auch an den Rängen, an denen die Zahl bisher fehlte, ab wie viel Ruf sie beginnen. Tragen Auftraggeber und Gilde denselben Rangnamen, stehen beide Werte da, zum Beispiel „[ab 1.650, Gilde 2.600]“.
- **Stream Deck, Puls-Kurve:** Die Kurve zeigt jetzt deinen echten Puls. Je schneller dein Herz schlägt, desto enger und höher stehen die Zacken.

### Geändert

- **Warnkacheln:** Die Warnkacheln für dein Schiff zeigen jetzt Grün, Gelb oder Rot, haben eigene Symbole und kürzere, größere Titel, auch auf dem Stream Deck. Statt „Leuchtet schwach“ und „Leuchtet stark“ steht dort „Warnung“ oder „Kritisch“. Kein Titel verschwindet mehr, auch nicht beim Quantenantrieb. Die Kachel „Warnlampen“ zeigt in jedem Feld das Symbol. (Danke an Lord Cyberus)
- **Biometrie, neue Figur:** Statt der Flächen zeigt die Karte ein Skelett in deiner Farbe. Verletzte Körperteile leuchten in der Farbe des Med-Betts; bei niedriger Gesundheit warnt die Hülle.
- **Alte Stream-Deck-Profile:** Statt zwei Meldungen sagt jetzt eine für jedes Gerät, welches VerseKit-Profil du behältst und welche weg können.
- **Seite „Geänderte Spielwerte“ neu:** Eine Seite ohne Reiter und ohne Knopf „Vergleichen“. Oben wählst du „Was ist neu in … verglichen mit …“, darunter stehen Suche, Abschnitte und Karten mit „alt → neu“; Blau heißt besser, Gelb schlechter. Gleiche Änderungen an vielen Teilen stehen in einem Sammelkasten, und was es vorher schon gab, heißt nicht mehr „neu“, sondern „Jetzt mit“ diesen Werten.
- **Auftragsfinder:** Er ist jetzt eine Liste mit Rang, Ruf, Belohnung, Wartezeit und deinen Bauplänen. Klappst du einen Auftrag auf, stehen oben, wo du ihn annimmst und welchen Rang und Ruf du brauchst, darunter, was zu tun ist. Leere [CONTRACTOR]-Einträge sind weg. „Aufträge & Protokoll“ heißt jetzt „Auftragsprotokoll“ und steht direkt darunter. Hat ein Auftraggeber mehrere Rang-Leitern, etwa Covalex, stehen sie in der Rang-Auswahl getrennt.
- **Weniger Arbeitsspeicher:** VerseKit braucht deutlich weniger Arbeitsspeicher. Auch der Wechsel zwischen LIVE und PTU braucht viel weniger und liest die Spieldaten nicht jedes Mal neu.
- **Stream Deck, mehr auf einen Blick:** Die CrimeStat-Taste und der Pilot-Regler zeigen die Stufe („CS 1“ bis „CS 5“) statt nur „GESUCHT“. Das Schiff-Feld zeigt Hersteller und Waffen, das Auftragsfeld die Belohnung. Der Ring der Quantum-Taste läuft auf der Reise mit der Restzeit leer.
- **Basetool:** VerseKit ist für die neuen Katalogrechte des Basetools vorbereitet. Bitte verbinde dich einmal neu, sobald VerseKit darauf hinweist.
- **Fehlerbericht:** Er nennt, warum keine Telemetrie-Passphrase gefunden wurde, ohne sie zu zeigen.
- **Stream Deck:** Der Schalter „Regler kompakt“ ist weg, weil die neuen Regler ihn nicht mehr nutzen. Einfache Regler zeigen immer Name und Wert.

### Behoben

- **Hangar und Basetool:** Der Abgleich legt Schiffe nicht mehr doppelt an, vorhandene Doppel werden zusammengelegt, außer sie sind verschieden bestückt. Vorher legt VerseKit eine Kopie des Hangars an. Beim Verknüpfen bleibt auch der Schiffsname im Basetool erhalten.
- **Stream Deck:** Die Seite zeigt jetzt alle Geräte, für die es ein fertiges Profil gibt, auch wenn sie gerade nicht angeschlossen sind.
- **Herstellung:** Bei Kühlern, Kraftwerken und Quantenantrieben zeigt die Wertetabelle jetzt auch Kühlleistung, Energie, Tempo und Treibstoffverbrauch je nach Qualität.
- **Handel, Stückware:** Waren, die du im Spiel einzeln in der Hand trägst, etwa die Cryptokeys, zählt der Handel jetzt in Stück statt in SCU. Nimmt nur eine Stadt eine Ware ab, sagt die Route das.
- **Verkauf von Handgepäck:** Verkaufst du Waren, die du in der Hand trägst, steht im Kontoauszug der Betrag ohne die falsche Angabe „1 SCU“, und VerseKit schlägt nicht mehr vor, 1 SCU auszubuchen.
- **Absturz beim Aufwachen:** VerseKit stürzt nicht mehr ab, wenn der Bildschirm aus dem Energiesparen aufwacht.
- **Baupläne, Visiere sind keine Magazine:** Visiere, Laufaufsätze und Unterlaufaufsätze heißen nicht mehr „Magazin“. Overlay, Bauplan-Suche, Filter, Fortschritt und die Suche der Herstellung unterscheiden sie jetzt.
- **Shops:** Der Axiom L-22 Repeater steht nicht mehr an den Orten des ATVS Repeater.
- **Schiffswerte, Fracht:** Die Anvil Auxilia zeigt ihre Fracht von 2 SCU an.
- **Datenordner:** Ein vorhandener Datenordner wird gesichert, bevor VerseKit ihn übernimmt.
- **Telemetrie:** Nach einem Wechsel der Telemetrie-Adresse endet die alte Verbindung.
- **Stream Deck, Spielaktionen einschalten:** Eine Zeile in deiner `user.cfg`, die das Spiel nicht liest, verhindert das Einschalten nicht mehr. Danke an Autobrake.
- **Stream Deck, Abfragen beim Einrichten:** Sie kommen nicht mehr doppelt, und du siehst vorher, für welches Gerät sie sind. Die Profile tragen den Gerätenamen.
- **Stream Deck, deutsche Reglernamen:** Vier Regler hießen im deutschen Stream-Deck-Programm noch englisch.
- **Linux:** Während der Launcher patcht, liest VerseKit das Spielarchiv nicht mehr, auch wenn das Spiel außerhalb von `drive_c` liegt. Fehlt das Laufwerk mit deinen Daten, schreibt VerseKit nicht mehr auf die Systemplatte. Der Menüfilter findet „Beim Anmelden starten“, und beim Entfernen der eigenen Daten verschwinden auch die Einträge im Schlüsselbund. Eine Sicherheitslücke in einem fremden Baustein (zbus) ist geschlossen.
- **Baupläne, eine Zahl überall:** Overlay, Bauplan-Katalog, Herstellung und Stream Deck zeigen jetzt dieselbe Zahl an Bauplänen. Baupläne, die du besitzt, werden nicht mehr ausgeblendet, auch wenn es für sie keinen bekannten Weg gibt. Mehrdeutige Namen und Einträge ohne Rezept oder Katalogeintrag stehen als „davon …“ dahinter. Der alte Name „Parallax“ wird zur „Parallax Energy Assault Rifle“. Im Katalog stehen Baupläne ohne Katalogeintrag als eigene Zeilen, sodass „alle“, „habe ich“ und „fehlt mir“ aufgehen; spielt ein zweiter Account, steht sein Name an seiner Zahl. Gemeldet von Morkhan.
- **Finanzen, „heute“ ist überall gleich:** Startseite, Finanzen, Overlay und Stream Deck nennen dasselbe Ergebnis. Auf dem Stream Deck heißt es jetzt „Ergebnis“ statt „Umsatz“.
- **Belohnung und Ruf:** Auftragsfinder, Baupläne, Finanzen und Stream Deck nennen dieselbe Belohnung, ungefähre Werte überall mit „ca.“. Der Ruf ist überall der Anteil des Auftraggebers.
- **Lager und Mengen:** Volle Terminals zählen beim Wert deines Lagers nirgends mehr mit. Mengen in SCU und Stück, „Noch zu besorgen“ und der Bedarf der Einheit stehen überall gleich da, auch die Zahl am Schiff im Hangar.
- **Statistik:** Kacheln und Seiten zeigen dieselben Zahlen. „Letzte 7 Tage“ meint überall dieselben sieben Tage, abgeschlossene Aufträge und Quantensprünge zählen nur deine eigenen, das Auftragsprotokoll zeigt deine Ortszeit.
- **Stream Deck und Touch Portal:** Raffinerie-Taste und laufende Aufträge zählen wie Seite und Overlay. Startseite und Auftragsprotokoll zeigen genau die Aufträge als offen, die auch das Overlay zeigt.
- **Bergbau:** Seite, Overlay und Lager nennen zu einer Scannerzahl und einem Erz überall dasselbe. Beste Raffinerie und Teilepreise stimmen in allen Ansichten überein.
- **Raffinerie-Methoden, Tempo:** VerseKit zeigt jetzt alle neun Tempostufen des Spiels. Bei Gaskin und XCR steht nicht mehr „lohnt nie“, und als schnellste Methode wird XCR empfohlen.
- **Executive-Hangar und Raffinerie:** Seite, Overlay, Stream Deck und Touch Portal zeigen dieselbe Phase und dieselbe Restzeit, auch während des Neustarts.
- **Overlay, laufende Aufträge:** Mehrere laufende Aufträge mit demselben Titel werden sofort alle gezählt.
- **Update-Suche:** Antwortet GitHub einmal nicht rechtzeitig, meldet VerseKit das nicht mehr als Fehler. Danke an Rhinopias.
- **Hauptfenster:** Es bleibt bei ausgelastetem Rechner nicht mehr stehen, während es nachsieht, ob das Spiel läuft.
- **Auftragsziele:** Platzhalter wie „%ls“ aus dem Spiel stehen nicht mehr im Text.
- **Stream Deck:** „Tasten anzeigen“ wirkt auch auf den neuen Tasten, und Warnungen wie „nicht belegt“ stehen dort jetzt ebenfalls.

## v5.13.2 - 2026-12-23

> 5.13.2 behebt einen Fehler beim ersten Start, wenn Windows den Ordner „Dokumente“
> sperrt.

### Behoben

- **Erster Start bei gesperrtem „Dokumente“:** Sperrt der Windows-Ordnerschutz den Ordner „Dokumente“, kommen neue Nutzer jetzt in die Einrichtung und können einen anderen Datenordner wählen. VerseKit erklärt auch, wie du es in Windows zulässt. Gemeldet von tpihl.

## v5.13.1 - 2026-12-22

> 5.13.1 bringt den Auftragsfinder zurück ins Menü und stellt klar, von wem der
> Hangar-Exporter stammt.

### Behoben

- **Auftragsfinder wieder im Menü:** Die Seite „Auftragsfinder“ steht wieder in der Gruppe „Aufträge & NPCs“ (als erste Seite) und lässt sich anheften. Die erwarteten Gegner unter einem Auftrag, die 5.13.0 angekündigt hat, waren bisher nicht erreichbar.
- **Hangar-Exporter, falscher Urheber im Text:** Auf der Seite „Hangar“ stand, der Hangar-Exporter sei von VerseKit. Er ist die Browser-Erweiterung von Drachennarr; die Texte sagen es jetzt richtig.
- **Stream Deck, Zahlen auf englischen Decks:** Auf englischen Stream Decks stehen Zahlen jetzt englisch geschrieben (21.5°, 1,013 hPa, 1.2 M) statt mit deutschem Komma und Tausenderpunkt.
- **Stream Deck + XL, Regler „Auftrag“ und „Alles“:** Zielmarken, Zeit und Werte überdecken sich nicht mehr.

## v5.13.0 - 2026-12-22

> 5.13.0 bringt das neue Stream Deck: neu geordnete Seiten und Regler, Tasten, die direkt
> übers Spiel gehen und auch ohne VerseKit laufen, und sieben Farben. Dazu kommen die
> Joystick-Karte, eine lesbare Liste der geänderten Spielwerte, eine Sicherung vor dem
> Schreiben einer Spieldatei und Korrekturen bei der Standardbelegung, den Bauplänen
> und der Telemetrie-Kachel „Standort“.

### Neu

- **Stream Deck neu gedacht:** Das Stream Deck + XL ist komplett neu geordnet: vier Bereiche links (Flug, Arbeit, Zu Fuß, VerseKit), sechs Regler unten, Werte und Warnlampen auf einen Blick und sieben Farben. Auf der Webseite kannst du es vorher im Browser durchklicken. Danke an Parsul [KRT], ByOdinsBart, LeerosTavanic [KRT] und moRytox [KRT] für Meldungen und Ideen.
- **Stream Deck, neues Profil einrichten:** Liegt an einem Deck noch ein älteres VerseKit-Profil, sagt VerseKit das auf jeder Seite und öffnet mit „Jetzt einrichten“ die passende Profildatei. „Profil installieren“ öffnet ebenfalls die Profildatei selbst. Das alte Profil löschst du im Stream-Deck-Programm.
- **Stream Deck, neues Layout für alle Geräte (Profil-Ausgabe 8):** Seiten nach Aufgabe (Flug, Kampf, Bergbau, Bergung, Scannen, Schiff, Geschütz, Fahrzeug, Körper), Wertetasten mit Zahl, Balken, Ring oder Skala, Warnlampen, Schalter, die dem Stand im Spiel folgen, und Regler für Pilot, Ort, Auftrag, Instrumente, Schiff, Leistung, VerseKit und Vitalwerte. Fehlt ein Wert, steht ein Strich statt einer Null. Das Profil wird dir einmal neu angeboten, dein altes bleibt erhalten; alles, was es konnte, steht im neuen (auf kleineren Geräten auf den Seiten „Weitere“). Das Deck wechselt auf Wunsch auch beim Arbeitsmodus die Seite (Einstellung unter Tasten & Stream Deck). Der Regler Leistung blättert beim kurzen Drücken durch seine Reiter und führt beim langen Drücken die Aktion des Reiters aus. Als Hauptfarbe gibt es zusätzlich Bernstein.
- **Stream Deck, Schalter zeigen den Stand richtig:** Ausgeschaltetes G-Safe, ein nicht gesetztes Tempolimit und der entkoppelte Flug stehen als „aus“ bzw. „an“ da und nicht mehr als „fehlt“ (gilt auch für Dashboard und Overlay). Auf den Seiten Flug und Schiff stehen Waffen vor Schilden, wie im Spiel.
- **Stream Deck, Tasten gehen direkt über das Spiel:** Was Star Citizen 5.0 als Aktion annimmt, löst VerseKit ohne Tastendruck aus, auch wenn das Spielfenster nicht vorne ist. Damit geht auch „Gestaffeltes Feuer“. Nur die Sprechtasten bleiben Tastendrücke, damit das Mikrofon beim Drücken aufgeht und nicht erst beim Loslassen. Die Helm-Taste nutzt die Aktion, die das Spiel von außen annimmt, und die Regler für das Tempolimit verstellen es über das Spiel. Was das Spiel auf einen Druck geantwortet hat, steht mit Namen in `tasten.log`.
- **Stream Deck, Entkoppelt und Tempolimit:** Die Seiten Schiff, Geschütz und Fahrzeug haben jetzt den Schalter „Entkoppelt“, die Seite Schiff auch „Tempolimit“ (an der Stelle der Werte Kraftwerk und Kühler, die du weiter selbst belegen kannst). Eine Cruise-Taste, die eine frühere Fassung in eine Begrenzer-Taste umgewandelt hat, ist wieder Cruise. „Alle Systeme“ zeigt den Stand aller Systeme und nicht nur den der Kraftwerke.
- **Stream Deck, Version im Profilnamen:** Jedes mitgelieferte Profil trägt die Version im Namen.
- **Auftragsfinder, erwartete Gegner:** Unter einem Auftrag steht eine Zeile wie „Gegner: Kriminelle, 3 Wellen: 4 sehr leicht, 3 leicht, 1 mittel“. Sie stammt aus den Spieldaten: das Schiff mit seinem Namen, wo die Daten eines nennen, sonst die Stärke, sonst die Schiffsart (zum Beispiel „schwere Jäger“ oder die Baureihe), sonst „Gegner (Art unbekannt)“. Schiffe, die du begleitest, verteidigst oder bergen sollst, zählen nie als Gegner; wo ein Platz mehrere Schiffe zur Wahl lässt, steht „oder“. Die Zahlen sind die der Spieldaten und können im Spiel abweichen (Hinweis beim Überfahren, dort auch jede Welle einzeln). Nur in VerseKit, nichts davon in der Auftragsbeschreibung im Spiel. Idee von ByOdinsBart.
- **Stream Deck, Hinweis auf das neue Profil „… Kopie“:** Nach „Einrichten“ sagt die Seite, dass Elgato ein neues Profil neben das alte legt und das alte aktiv lässt, und wie du im Stream-Deck-Programm umschaltest. Der Hinweis bleibt, bis du „Verstanden“ drückst; VerseKit schaltet und löscht nichts selbst.
- **Stream Deck, neue Taste und neuer Regler „Zahlen“ (Idee von LeerosTavanic [KRT]):** Zeigt eine Zahl aus VerseKit: den Umsatz (Einnahmen minus Ausgaben, oder nur die Einnahmen) dieser Sitzung, von heute oder der letzten 7 Tage, dazu die Baupläne („vorhanden/gesamt“) und die in dieser Sitzung neu dazugekommenen. Beträge, die nur geschätzt sind, stehen mit „~“ davor; große Beträge kürzen sich (`1,2M`), ein Minus bleibt sichtbar, im Streamer-Modus stehen Punkte statt der Beträge. Ein Druck öffnet die Finanzen bzw. den Bauplan-Katalog. Auf einem Regler (Stream Deck +, + XL) schaltet Drehen oder Antippen durch deine eigene Liste, in den Eigenschaften wählst du die Werte und ihre Reihenfolge; der gewählte Platz bleibt nach einem Neustart. VerseKit rechnet die Zahlen im Hintergrund etwa einmal je Minute und schickt sie nur, wenn sie sich ändern. Die fertigen Profile bleiben unverändert; die Aktion steht in der Liste des Stream-Deck-Programms.
- **Steuerung › Belegung, Antippen oder Drücken je Belegung:** Seit Spielversion 5.0 reagieren manche Aktionen (zum Beispiel Türen und die Modi) nur noch auf ein kurzes Antippen; die Seite zeigt je Belegung, wie das Spiel sie nimmt, und stellt sie auf Klick auf „Drücken“ (nur diese Einstellung, mit Kopie vorher und bei geschlossenem Spiel). Eigene Einstellungen an einer Belegung, etwa „Drücken“, bleiben bei allen Schreibwegen von VerseKit erhalten.
- **Steuerung, neuer Reiter „Joystick-Karte“:** Dein Stick als Bild, zunächst der Griff Virpil Constellation Alpha / Alpha Prime (links und rechts). Jeder Knopf, Hat, Abzug und jede Achse hat einen Kasten mit einer Linie zu seiner Stelle am Griff; darin steht, was auf ihm liegt, in der Farbe seines Bereichs. „Beide“ zeigt zwei Sticks nebeneinander (bei schmalem Fenster untereinander), ein einzelner Stick steht groß allein; die Wahl bleibt gemerkt. Drückst du einen Knopf, schiebst den Hat oder bewegst eine Achse deutlich, leuchtet es kurz auf (VerseKit liest nur mit, solange die Karte offen ist, und greift dafür nicht auf den Stick zu; zwei gleiche Sticks leuchten beide). Das Suchfeld findet eine Aktion oder einen Knopf, „Nur doppelt belegte“ zeigt Knöpfe, auf denen mehr als eine Aktion liegt. Fehlen nach einem Patch Belegungen, stehen sie orange im Kasten, mit einem Knopf zur Karte „Fehlende Belegungen übernehmen“; Zeilen deiner Datei, die das Spiel nicht kennt, stehen ebenfalls orange. Eingaben ohne Platz am Griff stehen im Kasten „Weitere Eingaben“. „Als Bild speichern“ macht ein großes Bild ohne Namen und Pfade. Hat ein Stick kein Bild (anderer Hersteller, „Anderer Griff“), zeigt die Karte eine Liste von allem, was auf ihm liegt; Pedale und Schubhebel sind eigene Geräte. Die Virpil ACE Flight Pedals (sie melden sich als „VPC Rudder Pedals“) haben ein eigenes Bild mit drei Kästen: linkes Pedal, rechtes Pedal und Ruder (beide Pedale gegeneinander); andere Pedale bleiben eine Liste, und „Pedale ohne Bild“ stellt das auch bei den Virpil-Pedalen ein. Wer Pedale hat, bekommt oben die Wahl „Alle“ (die beiden Griffe nebeneinander, die Pedale darunter in der Mitte, bei schmalem Fenster alles untereinander), daneben „Beide Sticks“ und jedes Gerät einzeln; die Wahl bleibt gemerkt. Suche, Filter und „Als Bild speichern“ gelten für alles, was zu sehen ist. Die Karte steht auch bei laufendem Spiel sofort da, nie mit „frei“ auf Verdacht. Wie jede Seite lässt sie sich anheften.

- **Joystick-Karte, Thrustmaster SOL-R 2:** Die Karte kennt jetzt auch die beiden Griffe der SOL-R 2 (links und rechts). Jeder Stick zeigt den Griff oben und seine Basis darunter, mit Kästen für alle Knöpfe 1 bis 44 und die Achsen X, Y, RZ und den Schieber. VerseKit erkennt die Sticks an ihrem Namen („Sol-R [L] Flightstick“, „Sol-R [R] Flightstick“) und fragt nicht nach. Der Hat jedes Sticks, den das Spiel ab Werk als Blickrichtung (`hat1_*`) schickt, steht im selben Kasten wie die Knöpfe, die er sonst gibt (rechter Stick 41 bis 44, linker Stick 31 bis 34); beide Schreibweisen zeigen auf dieselbe Stelle. Auch die Knöpfe über 32 leuchten beim Drücken auf. Die Bilder sind selbst erzeugte Illustrationen. Die Knöpfe 24 bis 29 (Abzug, kurzer Hebel, Daumenstick) tragen nur ihre Nummer, ohne Deutung, bis ihre Bedeutung sicher ist. Danke an LeerosTavanic [KRT] und Explosivo-GT für die Belegung der Knöpfe und die Bilder des Sticks.
- **Joystick-Karte, weitere Geräte:** Die Karte zeigt jetzt auch die Thrustmaster T.16000M (für die linke und die rechte Hand, die du mit dem Schalter unter der Basis wählst), den TWCS, den Stick und die Schubhebel des Warthog und den VKB Gladiator NXT EVO für die rechte Hand. TWCS, Warthog und Gladiator erkennt VerseKit an ihrem Namen und fragt nicht nach; die T.16000M meldet ihre Hand nicht, hier wählst du sie selbst. Beim Warthog-Schubhebel steht die Blickrichtung (Knöpfe 2 bis 6) in einem Kasten; Maus-Nub, Knopf 15 und die Raststellungen 29 und 30 stehen unter „Weitere Eingaben“. Die Nummern stammen aus den Handbüchern und sind noch von keinem Besitzer bestätigt; beim Gladiator gilt die Werkseinstellung. Wo Tasten dicht beieinander liegen (die Blöcke der T.16000M, die Tasten auf der Basis der SOL-R 2, F1 bis F3 am Gladiator), steht die Nummer jeder Taste auf ihr selbst; sie leuchtet dort auch bei Druck. Die Bilder sind selbst erzeugte Illustrationen. Danke an SirFrog [KRT] für die Belegung des Gladiators.
- **Stream Deck auch ohne VerseKit:** Spielaktionen, Anzeigen aus der Telemetrie und Sprechtasten gehen direkt aus dem Plugin, auch wenn VerseKit geschlossen ist. Nur die Tasten von VerseKit selbst brauchen VerseKit.
- **Spieltelemetrie von einem anderen PC:** Läuft Star Citizen auf einem anderen Rechner deines Netzes, trägst du dessen Namen oder Adresse ein (bei der Passphrase oder in den Eigenschaften einer Stream-Deck-Taste). Im Spiel muss dort „Zugriff auf lokale Dienste“ auf „Extern“ stehen. Nur fürs eigene Netz, die Verbindung ist nicht verschlüsselt.
- **Alle 193 Spielaktionen auswählbar:** die Taste „Spielaktion“ bietet jede Aktion des Spiels an, auch solche ohne eigene Taste, etwa „Licht aus“ oder „VTOL an“.

### Verbessert

- **Hangar, Ausstattung: Werte nach Qualität:** Unter einem selbst hergestellten Teil stehen jetzt die Werte bei den eingestellten Qualitäten gegen das gekaufte Teil, in derselben Tabelle wie auf der Seite Herstellung. Ein Regler wirkt sofort. Wo das Erzeugnis des Bauplans nicht bekannt ist, steht „Unbekannt“. Liegt die Qualität zwischen zwei Bereichen oder unter dem ersten, zählt jetzt der nächste Bereich; ein Faktor von 0 gilt als Wert; mischen sich bei einer Eigenschaft Arten von Änderungen, gibt es dafür keine Werte. Hat ein Bauplan zwei Plätze gleichen Namens, steht dort „Nicht eindeutig“.
- **Spieltexte, neue Vorgabe „Englisch · aus dem Spiel“:** Wer nie eine Übersetzung gewählt hat, bekommt die Originaltexte mit den Angaben von VerseKit (Bauplan-Liste, Ruf-Belohnung im Titel, Angaben am Namen, Bauplan-Block, Werte ab Werk); Rufschwelle im Titel und Ruf-Stufen an Rängen bleiben aus. Der Einrichtungsassistent hat sie vorausgewählt. Wer etwas gewählt hat, auch „Nicht anfassen“, oder wessen Spiel von Hand auf eine andere Sprache gestellt ist, an dem ändert sich nichts.
- **Update & Über, der Hilfetext der stabilen Version stimmt wieder:** Er nannte „samstags, höchstens wöchentlich“, eine Regel, die es nicht gibt. Jetzt steht dort: „Meldet nur geprüfte Versionen. Für die meisten die richtige Wahl.“
- **Signatur-Scanner: lieber nichts als eine falsche Zahl:** Bei schlecht lesbaren Ziffern zeigt der Scanner keine Zahl mehr, die nicht in der Liste der möglichen Werte steht und nur knapp passt. Sonst wurde etwa ein Wert in Pixelschrift falsch gelesen.
- **Wikelo: „Mein Bedarf“ heißt jetzt „Wunschliste“:** Der Reiter und die Knöpfe („Auf die Wunschliste“, „Von der Wunschliste nehmen“) tragen den neuen Namen, die Hilfetexte und die Übersichtskarte auch. Gemeldet von Blackd0g84.
- **Info › Geänderte Spielwerte lesbar:** Die Liste nennt Gegenstände mit ihrem Namen aus den Spieltexten (zum Beispiel „Morozov-SH First Legion“ statt `item_Name_rrs_specialist_heavy_core_01_05_01`), der Textschlüssel steht nur noch beim Überfahren. Einträge ohne Namen im Spiel stehen nicht in der Liste, sondern als eine Zeile mit der Anzahl; fehlen die Spieltexte, sagt die Seite das. Die Bereiche heißen „Gegenstände“, „Baupläne“, „Aufträge“, „Wikelo“, „Herstellung“ und so weiter statt wie die internen Tabellen, gleichartige sind zusammengefasst, rein interne Tabellen fehlen, Unbekanntes steht unter „Sonstiges“. Werte ohne Klartextnamen werden gezählt statt mit ihrem Pfad gezeigt. Derselbe Eintrag aus mehreren Tabellen steht nur einmal da, und die Suche findet die Klartextnamen.
- **Die Sicherung vor dem Schreiben einer Spieldatei hält das Fenster nicht mehr an:** Sie packte bisher den ganzen Datenordner, bevor die Datei geschrieben wurde, und hielt dabei die Sperre der Spieldateien (bei vielen Daten mehrere Sekunden). Jetzt hält VerseKit nur den Stand der kleinen Dateien fest, das dauert Millisekunden, schreibt sofort weiter und packt die Sicherung im Hintergrund, ohne die Sperre. Die Sicherung enthält weiter den Stand vor dem Schreiben; die Kopie neben der Datei entsteht wie bisher zuerst, ohne Kopie wird nicht geschrieben. Eine abgebrochene Sicherung (`.teil`) zählt nie als Sicherung und wird bei der nächsten weggeräumt.
- **Stream Deck, Türschloss, Boost und Schalterstände:** Die Türschloss-Taste leuchtet jetzt als „an“, wenn die Türen verriegelt sind. Die Boost-Taste richtet sich nach der Leistung des Boosts. Auf Stream Deck XL und Mobile zeigen auch die Tasten für Triebwerke, Waffen, Schilde und Tempolimit ihren Stand. Ein Druck auf „G-Kraft“ setzt die G-Anzeige zurück, ein Druck auf „Aufgabe“ schaltet den Arbeitsmodus weiter.

### Behoben

- **Aufträge mit zwei Varianten:** Heißen zwei Varianten eines Auftrags gleich, haben aber verschiedene Beschreibungen (zum Beispiel „All Things Come To An End“ bei Vaughn), stehen die Baupläne jetzt in beiden Beschreibungen. Im Overlay zählt außerdem der angenommene Auftrag mit seiner eigenen Bauplan-Liste, nicht mit der Summe aller gleichnamigen. Danach einmal die Spieltexte neu eintragen. Gemeldet von IndelibleSix.
- **Die Karte „Sicherung“ zeigt die wirklich letzte Sicherung:** Automatische Sicherungen zählten vorher nicht, die Karte nannte nur die letzte von Hand. Jetzt steht dort die neueste, mit dem Hinweis, ob sie von Hand oder automatisch entstanden ist.
- **Schnelles Hin und Her zwischen LIVE und PTU hält nicht mehr so viel Speicher fest:** Nach einem Kanalwechsel liefen der Neubau des Bauplan-Katalogs und das erneute Lesen der Spielwerte weiter, auch wenn schon wieder gewechselt war; beim schnellen Wechseln stapelten sich mehrere Lesungen des Spielarchivs. Jetzt hört eine überholte Lesung auf, und der Katalogbau wartet eine Sekunde. Gemessen auf einer Kopie echter Daten bei acht schnellen Wechseln: Spitze 2,0 bis 2,8 GB statt 4,9 GB, und der Speicher wächst nicht mehr von Wechsel zu Wechsel. Ein einzelner Wechsel braucht kurzzeitig weiter bis etwa 2,4 GB und gibt danach alles zurück.
- **Serverstatus, letzte Meldungen:** Die Seite zeigt jetzt die letzten fünf Meldungen mit ihren Update-Zeilen, auch wenn sie älter als zwei Monate sind (vorher stand dort oft nur eine). Durchgestrichener Text von CIG wird weggelassen. „Im Browser geöffnet“ steht jetzt beim angeklickten Link und nicht mehr unter „Jetzt aktualisieren“.
- **VerseKit endet wirklich, wenn du das Hauptfenster schließt und danach beendest:** Vorher blieb manchmal ein unsichtbarer Rest im Hintergrund, der Speicher hielt und den nächsten Start störte. Er schließt sich jetzt selbst, sobald kein Overlay mehr läuft.
- **Neu belegen unter Windows erkennt jetzt jeden Knopf, auch über Knopf 32, Hats und Achsen wie Pedale:** Die Aktion entscheidet: Eine Knopf-Aktion nimmt nur Knöpfe und Hats, eine Achsen-Aktion nur die Achse mit dem größten Weg; ist die Art unbekannt, gewinnt der Knopf.
- **Stream Deck, der Kontostand verschwindet nicht mehr, wenn das Spiel ihn kurz nicht schickt:** Etwa im Ladebildschirm zeigt die Taste den letzten Stand weiter, gedämpft als älterer Wert. Läuft das Spiel nicht, zeigt sie nichts Altes.
- **Kanal kopieren, die Schärfe steht nicht mehr in der Grafikdatei eines Kanals ab 5.0:** Die Zeile gibt es dort nicht mehr, VerseKit lässt sie beim Kopieren weg. Für ältere Kanäle bleibt die Datei Byte für Byte gleich.
- **Basetool, ein Gegenstand, der dort den Ort wechselt, behält seinen Einkaufspreis:** Das gilt nur, wenn genau eine Zeile verschwunden und genau eine neu ist und Ware, Menge und Gestohlen-Marke gleich sind. Sonst bleibt der Preis leer, VerseKit rät keinen.
- **Stream Deck: VerseKit nimmt dir keine Taste mehr weg:** Eine Taste, die du selbst belegt hast, bleibt, auch mit Umschalt, Strg oder Alt links. Nur Alt Gr, Strg+Alt und Alt+F4 kann das Deck nicht drücken; dann bleibt deine Taste und die Seite sagt es nur. Einen Vorschlag, den du je Aktion bestätigst, gibt es allein für Werkstasten und für Tasten, die VerseKit selbst eingetragen hat. Die Leiste in der Übersicht zählt nur noch Tasten, die wirklich fehlen und die VerseKit eintragen darf. Hat das Radar keinen Strom, steht auf den Ping- und Scan-Tasten „Radar aus“. Im Auftrags-Regler steht unter einem kurzen Auftragsnamen der Auftraggeber. Anleitung und FAQ zeigen den Hinweis zur Freigabe als Bild. Hältst du die Taste VerseKit, füllt sich ein Balken bis „Loslassen“; gibt es kein voriges Profil, weil du von Hand umgeschaltet hast, steht „Kein Profil“ darauf. Das Profil öffnet sich auf „Zu Fuß“ (im laufenden Spiel auf der Seite zu deinem Sitz), und das Profil heißt nach der VerseKit-Version. Bist du von Hand ins VerseKit-Profil gewechselt, führt deine eigene Taste zurück.
- **Steuerung › Belegung, einmal alle Tasten zurückholen, die eine ältere Version fürs Stream Deck geändert hat:** Die Seite zeigt dazu einmal eine ruhige Karte mit „Alle zurückholen“ und „So lassen“. Danach fragt sie nicht mehr.
- **Steuerung › Belegung, die Karte „Fehlende Belegungen übernehmen“ ist keine Sackgasse mehr:** Liegt der Knopf einer verlorenen Taste auf einer anderen Aktion, gibt es je Zeile „Zusätzlich eintragen“, „Ersetzen“ oder „So lassen“. Ein Tausch von „festlegen“ und „umschalten“ derselben Funktion zählt nicht als fehlend.
- **Steuerung › Belegung, „So lassen, wie es ist“:** Die Karte hat einen ruhigen zweiten Knopf, der deine jetzige Belegung merkt; VerseKit bietet dann nur noch Neueres an. Die Zahl, das Orange und die Liste kommen aus derselben Quelle.
- **Einrichtung, „Bestätigen“ blieb bei „Star Citizen finden“ grau (gemeldet von Jhavvy, wie in 5.12.1):** Hattest du einen Ordner bestätigt und dann einen anderen eingetragen, blieb der Knopf für immer grau. Jetzt ist er frei, sobald der Ordner gültig ist. Die Protokolle früherer Sitzungen werden im Hintergrund gelesen; kein Schritt wartet darauf, und beim Bestätigen eines anderen Ordners wird der neue gelesen. Ein mit „Als Pfad kopieren“ eingefügter Ordner und ein Laufwerk allein (etwa `E:\`) werden erkannt, und ein schon eingetragener Ordner wird beim Öffnen geprüft wie ein neu eingetippter.
- **VerseKit schließt sofort, auch beim Update:** Bisher konnte das Fenster beim Beenden 10 bis 20 Sekunden hängen, weil die Tabelle der Auftragstitel erst Stück für Stück freigegeben wurde. Das passiert jetzt im Hintergrund oder gar nicht mehr. Dazu lädt die Auftragsliste schneller.
- **Das Fenster wartet beim Start nicht mehr auf andere VerseKit-Programme:** Die Hinweise zur ersten Sicherung und zum Stern auf GitHub und die Merkzeit eines wartenden Updates werden im Hintergrund gespeichert. Beim Beenden werden sie noch zu Ende geschrieben, es geht nichts verloren.
- **Spiel gleich neu gestartet:** Startest du Star Citizen über den RSI Launcher neu, erkennt VerseKit das Spiel ab dem ersten Moment und schreibt in dieser Zeit nicht in Spieldateien. Der geöffnete RSI Launcher allein sperrt das Schreiben nicht.
- **Steuerung, Standardbelegung fehlte, wenn dieselbe Aktion in einem anderen Bereich umbelegt war:** Hattest du zum Beispiel die Gierachse nur für das Gamepad im Schiff und auf einem Stick im Fahrzeug umbelegt, strich VerseKit die Standardbelegung der Achse für alle Bereiche. Jetzt gilt deine Zeile nur für ihren eigenen Bereich, die anderen behalten ihre Standardbelegung (Reiter „Belegung“, Joystick-Karte und Karte „Fehlende Belegungen übernehmen“).
- **Baupläne mit Zusatz im Namen standen im Bestand als „unbekannt“ (gemeldet von Serima-Elplaga):** Eine fremde Textdatei schreibt Zusätze wie `<EM4>[BP]</EM4>` in die Gegenstandsnamen, und das Log trägt sie weiter. VerseKit entfernt sie jetzt beim Einlesen und bereinigt den vorhandenen Bestand einmal. Gibt es den Bauplan schon ohne Zusatz, wird er mit dem früheren Datum zusammengeführt, nichts geht verloren, und der Bestand davor bleibt daneben erhalten. Namen mit eigenen Klammern bleiben unverändert.
- **Selbsttest, Hinweis „Schiffsteile: nur 2594 statt 3951“ blieb nach dem Update stehen (gemeldet von Serima-Elplaga):** Ein gespeicherter Befund gilt nur für das Programm, das ihn erzeugt hat; nach einem Update zeigt VerseKit ihn nicht mehr, und der nächste Stand wird neu geprüft.
- **Bericht, Abschnitt „Eingabegeräte“ unter Linux (gemeldet von Serima-Elplaga):** Der Abschnitt las nur Sticks mit Joystick-Treiber des Kernels. Jetzt liest er zusätzlich die Geräteliste des Systems und nennt auch Sticks und Gamepads, die nur eine Ereignisdatei haben. Es wird nur gelesen.
- **Stream-Deck-Leiste und Karte „Fehlende Belegungen übernehmen“ schoben sich hin und her:** Eine Taste, die du über die Karte zurückgeholt hast, fasst die Leiste nicht mehr an. Eine ruhende Taste bleibt ruhig.
- **Stream-Deck-Leiste, vor der Karte zurückgehalten:** Solange die Karte eine Taste von dir zurückholen würde, setzt die Leiste auf dieser Aktion keine andere ein. Die Seite sagt dazu, warum.
- **Steuerung, Karte „Fehlende Belegungen übernehmen“:** Der Knopf ist gesperrt, solange nichts zum Übernehmen angehakt ist, und die Meldung nach dem Übernehmen endet nicht mehr auf „Kopie der alten Datei:“, wenn es keine Kopie gab.
- **Stream Deck, „Eigenes Bild behalten“ fehlte bei den meisten Tasten (gemeldet von SirHinkebein):** Der Schalter stand nur in den Einstellungen von Spielaktion und Emote. Jetzt steht er bei jeder VerseKit-Taste, nicht bei den Reglern.
- **Overlay, Zahnrad lag in einem schmalen Fenster auf dem Titel „VerseKit“:** Reicht der Platz nicht für Titel und Knöpfe, weicht der Titel (erst gekürzt, dann weg), alle Knöpfe bleiben erreichbar.
- **Telemetrie-Kachel „Standort“ und andere lange Textwerte wurden abgeschnitten:** Die Kachel zeigt nur noch den Ort selbst (etwa die Station), der ganze Pfad steht beim Darüberfahren. Passt der Name in der Übersicht nicht in eine Zeile, nimmt er zwei, sonst endet er auf „…“. Im Overlay-Dashboard läuft nichts mehr aus der Kachel: Ist der Name zu lang, nimmt VerseKit erst eine Kurzform („People's Station Alpha“, bei Lagrange-Stationen das Kürzel wie „HUR-L3“) und kürzt danach in der Mitte („People's … Alpha“). Textwerte (Standort, Hoheitsgebiet, Spielername) nehmen auf kleinen Kacheln zwei Plätze in der Breite ein, Zahlenkacheln bleiben klein. In der Zeilenansicht geben „Standort“ und „Hoheitsgebiet“ die Beschriftung zugunsten des Werts ab. Die Kurzform gilt auch auf den Stream-Deck-Tasten und -Reglern und im Touch-Portal-Zustand.
- **Deinstallieren, die Sicherung vor dem Löschen deckte nicht jeden Datenordner ab:** Blieb neben dem aktuellen Ordner ein älterer Datenordner unter einem früheren Namen liegen, wurde er mitgelöscht, kam aber nicht in die Sicherung. Jetzt bekommt jeder Datenordner, der gelöscht wird, eine eigene Sicherung daneben, und das Fenster nennt alle Dateien. Schlägt eine fehl, wird nichts gelöscht. Die Frage nennt jetzt auch die automatischen Sicherungen und die vor einem Versionswechsel.
- **Gemerkte Zeitpunkte lasen sich auf Deutsch als „2026-12-20 15:57“:** Auf den Seiten „Joystick-Reihenfolge“, „Belegung übertragen“, „Gerätesätze“ und „Grafik“ steht das Datum jetzt als „20.12.2026 15:57“ (englisch bleibt „2026-12-20 15:57“). Gespeichert wird weiter wie bisher, alte Werte werden weiter gelesen.
- **Steuerung › Belegung, „Antippen oder Drücken“ ist übersichtlicher:** Eine Zeile je Belegung mit den Spalten Aktion, Taste oder Knopf und Reaktion, der Knopf steht rechts in derselben Zeile und alle Knöpfe sind gleich breit. Zuerst kommen die Sticks, dann die Tastatur. Die Reaktion steht in Alltagswörtern („nur kurz antippen“, „sofort beim Drücken“) statt in Millisekunden.
- **Flugbuch, mehrere „Unbekannter Ort“ hintereinander sind eine Zeile:** Statt acht gleicher Zeilen steht eine, zum Beispiel „Unbekannter Ort · 03:16 bis 03:24 · 8 Punkte“. Alle Ereignisse darunter bleiben vollständig und in derselben Folge; ein bekannter Ort oder eine Reise dazwischen trennt weiter. Dazu heißt es bei einem früher besuchten Ort jetzt „besucht um …“ statt „schon besucht um …“.

## v5.12.1 - 2026-12-21

> 5.12.1 behebt einen Fehler in der Einrichtung: Sie nimmt den Spielordner wieder an.
> Danke an Jhavvy für die Meldung.

### Behoben

- **Einrichtung, „Bestätigen“ blieb bei „Star Citizen finden“ grau (gemeldet von Jhavvy):** Hattest du einen Ordner bestätigt und dann einen anderen eingetragen, blieb der Knopf für immer grau. Jetzt ist er frei, sobald der Ordner gültig ist. Die Protokolle früherer Sitzungen werden im Hintergrund gelesen; kein Schritt wartet darauf, und beim Bestätigen eines anderen Ordners wird der neue gelesen.
- **Einrichtung, Ordner mit Anführungszeichen:** Ein mit „Als Pfad kopieren“ eingefügter Ordner wird erkannt. Auch ein Laufwerk allein (etwa `E:\`) wird von seiner Wurzel aus durchsucht.
- **Einrichtung, ein schon eingetragener Ordner** wird beim Öffnen geprüft wie ein neu eingetippter, auch wenn er darunter erst gesucht werden muss.

## v5.12.0 - 2026-12-19

> 5.12.0 unterstützt die offizielle Telemetrie von Star Citizen 5.0 vollständig und bringt
> vier Regler mit Reitern auf das Stream Deck + und + XL. Deine Steuerung und die Spieldateien
> sind bei jedem Schreiben besser geschützt, die Seitenleiste und das Flugbuch sind
> übersichtlicher, und die Probleme vom Patchtag von 5.0 sind behoben.

### Neu

- **Overlay, Punkt mit Zahl am Reiter „Hinweise“:** Kommt ein neuer Hinweis, während ein anderer Reiter offen ist, zeigt der Reiter „Hinweise“ einen kleinen Punkt in der Akzentfarbe mit der Zahl der ungesehenen Hinweise (ab zehn „9+“). Öffnest du den Reiter, ist alles gesehen und der Punkt weg. Derselbe Text zählt nur einmal, ein Hinweis, der von selbst verschwindet, zählt nicht mehr mit, und Funde zählen nicht. Kein Reiterwechsel, kein Aufklappen, kein Ton; bei sehr schmalem Overlay bleibt nur der Punkt ohne Zahl, und kein Reitername wird dafür gekürzt.
- **Basetool-Aufträge zeigen mehr:** Die Seite „Aufträge (Basetool)“ nennt jetzt die Priorität, den Ansprechpartner, wer am Auftrag arbeitet (du bist mit „du“ markiert) und wann er zuletzt geändert wurde. Bei aUEC-Aufträgen steht dazu, was noch offen ist, ob zu viel gezahlt wurde und ob die Abrechnung im Basetool noch aussteht. Das Lesen bleibt wie bisher: nur lesen, nichts davon wird gespeichert, der Schalter bleibt standardmäßig aus.
- **Stream Deck, Spielaktionen über die offizielle Telemetrie:** Licht, Türen (auf, zu, umschalten, sperren, entsperren), Landeanfrage und Fahrwerk löst VerseKit auf Wunsch über die Telemetrie des Spiels aus, wenn du die Taste drückst. Dafür braucht die Taste keine Tastenbelegung und keine Admin-Rechte, und sie zeigt „Über Spiel“. Voraussetzung: Im Spiel steht „Spieltelemetrie-Aktionen“ auf Ja. Antwortet das Spiel mit „zu schnell“, „gesperrt“ oder „jetzt nicht“, steht das kurz auf der Taste; ist die Option aus, sagt die Seite „Spiel“ den Weg durchs Menü, und die Taste drückt wie bisher die Spieltaste. Ausgelöst wird nur, wenn du selbst drückst, nie von der Telemetrie, einem Zeitgeber oder Anti-AFK.
- **Stream Deck + und + XL, die vier Regler im mitgelieferten Profil:** Das + XL bekommt die Seite „Regler“ (Pilot, Auftrag, Navigation, Instrumente; Taste auf Info), das Stream Deck + ein eigenes Profil mit den Seiten des Neo und den vier Reglern auf jeder Seite. In den Einstellungen jedes dieser Regler wählst du den Reiter beim Start. Beide Profile werden dir einmal neu angeboten (Ausgabe 5)
- **Nutzung zählen, Stream-Deck- und Touch-Portal-Plugin:** Die tägliche Meldung sagt, ob ein Plugin verbunden war (ja oder nein) und welche Fassung das Stream-Deck-Plugin hat, ohne Gerät, Tasten oder Kennung. Auf der Statistikseite zeigt „Auf einen Blick“ dazu eine Kachel und der Bereich „Stream Deck und Touch Portal“ die Aufteilung je Fassung. Ältere Meldungen zählen als „unbekannt“
- **Basetool, Leihschiffe ändern (Zusage an greluc):** In „Mein Hangar“ hat jedes Leihschiff, das dir das Basetool gibt, die Knöpfe „Ausblenden“ / „Wieder zeigen“ und „Ort ändern“. Jede Änderung geht nur auf deinen Klick hinaus, nie von selbst, und lehnt das Basetool eine Änderung ab, steht dessen Grund dabei (etwa `REMOVED_ELSEWHERE` oder `VERSION_CONFLICT`). Dafür steht der Vertrag mit dem Basetool jetzt auf v1.30.0; sein neues Feld `rsiName` (Schiff nach dem Namen aus dem RSI-Shop) liest VerseKit noch nicht.
- **Stream Deck + und + XL, vier Regler mit Reitern auf dem Touch-Streifen:** „Pilot“ (Name mit CrimeStat-Schild und „GESUCHT“, Gesetz mit Hoheitsgebiet und Schutzzone, Sitz mit Rolle und Arbeitsmodus), „Auftragskarte“ (Titel und Auftraggeber des verfolgten Auftrags, Ziel, Restzeit), „Navigation“ (LOC: Ort und Sternsystem; QT: Quantum-Ziel, Ankunft, Strecke und Fortschritt, mit Umschalter ETA, DST und SPD) und „Instrumente“ (ALL, HDG, SPD, ALT, ATM, G mit Höhe, Steigrate, Kurs, Tempo, Atmosphäre und G-Kraft). Drehen wechselt den Reiter, Tippen auf den Streifen wählt ihn, Drücken wechselt die Darstellung. Die Bedienung löst nie eine Spielaktion aus. Was das Spiel nicht schickt, steht als leerer Wert. Kommt aus der Spieltelemetrie
- **Symbole des Spiels bei der Spieltelemetrie:** CrimeStat, Hoheitsgebiet, Schutzzone, Gesundheit, Sauerstoff, Hunger, Durst, Körpertemperatur, Strahlung, atembare Luft, Quantum, Täusch- und Störkörper und Ort zeigen jetzt die Symbole aus dem Spiel statt allgemeiner Symbole, eingefärbt in den Farben von VerseKit. Der CrimeStat zeigt das Schild des Spiels mit so vielen Sternen wie die Stufe, bei 0 mit Haken. Beim Hoheitsgebiet steht das Wappen der UEE bzw. der Advocacy, wenn der Name es nennt. Die Symbole stammen von Cloud Imperium Games und stehen mit deren Erlaubnis in VerseKit, nur für Software zu Star Citizen. Ihr Lizenzhinweis liegt bei den Dateien und steht unter „Danke & Lizenzen“.
- **Stream Deck, Taste „CrimeStat“:** Zeigt das Schild des Spiels mit den Sternen deiner Stufe, ab Stufe 1 darunter „GESUCHT“, bei 0 ruhig. Kommt aus der Spieltelemetrie (ab Star Citizen 5.0). Drücken tut nichts. Auch die Telemetrie-Werttaste zeigt bei CrimeStat das Schild mit den Sternen.
- **Stream Deck, eigenes Tastenbild behalten (gemeldet von SirHinkebein):** In den Tasteneinstellungen jeder Taste gibt es den Schalter „Eigenes Bild behalten“. Ist er an, malt VerseKit diese Taste nicht mehr, sondern gibt ihr einmal dein Bild aus dem Stream-Deck-Programm zurück und lässt es dann in Ruhe. Aus (Standard) malt VerseKit die Taste wie bisher.
- **Stream Deck, Regler und „Im Blick“ abgesichert:** Eine Prüfung stellt sicher, dass jeder Regler der mitgelieferten Profile links, rechts und beim Drücken je eine eigene Spielaktion hat und dass die Taste „Im Blick“ (Ziel im Fadenkreuz) in jedem Profil außer dem Mini liegt. An einer echten Belegungsdatei geprüft: „Eintragen“ findet für alle 169 Aktionen der Profile eine Taste, und jede lässt sich mit einem Klick eintragen.
- **Flottenanalyse hält sich selbst aktuell:** VerseKit holt die Daten des Fleetmanifests von Maluh (Spielabläufe, Schiffe, mitgelieferte Fahrzeuge) einmal am Tag von GitHub und hält sie in deinem Datenordner (`flottenmanifest.json`). Die Aufteilung der Seite bleibt gleich. Ohne Netz, bei einem Fehler oder einer unbrauchbaren Antwort gelten die eingebauten Daten oder der letzte gute Abruf, ohne Meldung; ältere Daten ersetzen nie neuere. Mit `VERSEKIT_NO_NET=1` wird nichts geholt. Die Datenschutzerklärung nennt den Abruf.
- **Flottenanalyse, Schiffe, die im Fleetmanifest noch fehlen:** Ein Schiff aus deinem Hangar, das Maluh noch nicht aufgenommen hat (etwa die Origin M60), ordnet VerseKit vorläufig nach Laufbahn und Rolle aus den Spieldaten ein (Combat / Interceptor zu den Jägern) und zeigt es mit „vorläufig“ an, dazu ein Hinweis unter den Karten. Was Maluh einschätzt, gilt immer vor der Einordnung aus den Spieldaten. Die Schiffswerte aus den Spieldaten werden dafür einmal neu gelesen.
- **Telemetrie, Kachel „Universumszeit“:** Datum und Uhrzeit im Spiel, wie der Server sie führt (etwa „2991-10-15 23:55“). Die Kachel steht in keiner Vorlage; du fügst sie in Übersicht oder Overlay aus der Liste hinzu.
- **Spieltelemetrie im Spiel einschalten, per Knopf:** Unter dem Schalter „Spieltelemetrie lesen“ gibt es ab Star Citizen 5.0 den Knopf „Telemetrie im Spiel einschalten“. Ein Klick schreibt `server.game.telemetry.enabled = 1` in die `user.cfg` des gewählten Kanals (Windows und Linux). Zwei Schalter daneben, beide aus, nehmen auf Wunsch die Spielaktionen für das Stream Deck und FPS und Ping dazu. Es passiert nur auf deinen Klick, nur bei geschlossenem Spiel und erst nach einer Kopie der Datei; eine Zeile, die schon dasteht, wird ersetzt statt doppelt geschrieben. „Wieder ausschalten“ entfernt genau diese Zeilen. Danach steht der Hinweis, dass das Spiel neu starten muss.

### Verbessert

- **Steuerung, „Fehlende Belegungen übernehmen“ kurz und lesbar:** Die Karte sagt in einem Satz, wie viele Tasten sich zurückholen lassen („3 Tasten lassen sich zurückholen“), und hat rechts eine einzige Auswahl „Quelle“ statt mehrerer Listen untereinander. Vorgewählt ist dein gemerkter Stand von vor dem Patch, sonst die Sicherung desselben Kanals; andere Kanäle (PTU, TECH-PREVIEW) wählst du nur an und sie zählen nie als „fehlt“. Gibt die Vorauswahl nichts her, steht dort ruhig „Alles da“. Die Zeilen sind eine Tabelle mit Aktion, Jetzt und Danach, mit dem Namen der Aktion und den Tasten so, wie die Liste „Belegung je Aktion“ sie schreibt („Strg rechts + 8“); die technischen Namen stehen nur noch im Hovertext. Offen steht nur, was sich übernehmen lässt. Was nicht geht, weil die Taste schon belegt ist, weggefallene Aktionen und umnummerierte Sticks liegen in zugeklappten Zeilen, aufgeklappt mit Klartext, wer die Taste hat. Ein Knopf („3 Tasten übernehmen“) und ein Hinweis, wenn das Spiel läuft, statt je einem pro Quelle. Nach dem Übernehmen heißt es „1 Belegung übernommen“. Die Zeilen werden auch bei schmalem Fenster und großer Schrift nicht abgeschnitten.
- **Spieldateien, Schutz vor Verlust bei jedem Schreiben (nach Meldung von Explosivo):** Bevor VerseKit eine Datei des Spiels ändert (Belegung, `user.cfg`, `attributes.xml`, `global.ini`), liegt jetzt dreierlei bereit: die Kopie neben der Datei (wie bisher, die letzten zehn), dazu einmalig der Stand vor dem allerersten Schreiben als `<Datei>.versekit-vorher`, den nichts je überschreibt, und eine vollständige Sicherung im Datenordner (`auto-…-schreiben-…zip`, höchstens eine je zehn Minuten, die letzten fünf bleiben, getrennt von den Tagessicherungen). Lässt sich die Kopie nicht anlegen oder ist sie nicht so groß wie die Datei, schreibt VerseKit nichts und sagt dir, dass du die Schreibrechte des Ordners prüfen sollst. Die Merkliste deiner Stick-Tasten (`steuerung_sicherung.json`) wird nicht durch einen Stand ersetzt, der weniger als die Hälfte der Stick-Zeilen hat.
- **Telemetrie-Vorlagen:** „Generell“ zeigt jetzt auch CrimeStat, Hoheitsgebiet und Schutzzone. „Flug“ bekommt die Warnlampen-Tafel, Täusch- und Störkörper sowie die Quantum-Reise mit Ankunftszeit und Ziel. „Zu Fuß“ bekommt die Strahlung. Hast du eine Vorlage nie verändert, bekommt sie die neuen Kacheln von selbst. Hast du sie angepasst, bleibt sie genau so, wie du sie eingestellt hast. Die neuen Werte fügst du dort unten aus der Liste hinzu, oder du setzt die Vorlage zurück.
- **Seitenleiste, Einstellungen zusammengefasst (gemeldet von J00ker):** Die sechs Einstellungsseiten (Allgemein, Töne & Warnungen, Overlay, Tasten & Stream Deck, Spiel & Daten, Verbindungen) stehen in der Seitenleiste nur noch als ein Eintrag „Einstellungen“. Oben auf der Seite wechselst du über Reiter zwischen ihnen. Die Suche, die Sprünge aus anderen Seiten und angeheftete Seiten gehen unverändert dorthin, und die Gruppen mit den Seiten für das laufende Spiel bleiben offen wie bisher.
- **Seitenleiste nach Tätigkeit gegliedert (Wunsch von J00ker):** Die Gruppen heißen jetzt Industrie, Handel & Geld, Flotte & Lager, Aufträge & NPCs und FPS, danach folgen Statistik, Einstellungen, Spiel-Einstellungen und Info. Jede Seite steht genau einmal. Die Suche in der Leiste findet weiter alles, und gemerkte auf- oder zugeklappte Gruppen älterer Versionen richten nichts an.
- **Fehlerbericht, auch für Wünsche (gemeldet von J00ker):** Über dem Feld für deinen Satz wählst du jetzt zwischen „Fehler melden“ und „Wunsch oder Verbesserung“. Der Bericht trägt die Art in der Kopfzeile und fragt bei einem Wunsch „Was wünschst du dir?“. Der Versand bleibt derselbe.
- **Flugbuch, übersichtlicher (Meldung von J00ker):** Die Ansicht „Reisen“ zeigt pro Sitzung nur noch die Orte, ohne Reise-Zeilen „A → B“ und ohne Zeilen darunter; die Kopfzeile der Sitzung mit Orten, Sprüngen und Schiff bleibt. Wer die frühere Ansicht „Nur Stationen“ gemerkt hatte, landet auf „Reisen“. Dazu steht in jeder Ansicht das Neueste oben, innerhalb einer Sitzung wie auch bei den Zeilen unter einem Ort; die Sitzungen selbst standen schon neueste zuerst. Man muss nicht mehr nach unten scrollen, um die letzten Stationen zu sehen. Die Ansicht wird gemerkt. Der Export (Text und JSON) bleibt in zeitlicher Reihenfolge.
- **Fehlerbericht, Abschnitt „Eingabegeräte“ (gemeldet von Pinhead92):** Der Bericht listet jetzt jedes Eingabegerät, das Windows meldet oder das in deinen Spieldateien steht, je eine Zeile: Name, Hersteller- und Produktnummer (VID/PID), welche Geräteart es meldet (Joystick, Gamepad, Mehrachsengerät, Simulation …), ob VerseKit es als Stick erkennt, und welche Nummer das Spiel ihm gibt (`js1`, Log). Damit lässt sich klären, warum ein Throttle oder Pedale auf der Seite Steuerung fehlen. Pfade und Seriennummern kommen nicht in den Bericht.
- **Lizenz von Cloud Imperium Games, Hinweise:** VerseKit steht jetzt überall als inoffiziell und unabhängig da (Programm, Webseite, README), und neben jedem Spenden-Knopf steht, dass Spenden an Xharig gehen, RSI und CIG sie nicht einsammeln und Spender keine Vorteile bekommen. Der Installer erklärt vor der Installation, was VerseKit tut, was nicht, welche Daten es nutzt und wo es Hilfe gibt. Die Datenschutzerklärung sagt ausdrücklich, dass die Telemetrie auf deinem PC bleibt.
- **Spieltelemetrie, genauer nach der offiziellen Beschreibung:** Ein Kennwort nimmt VerseKit jetzt so an, wie das Spiel es erlaubt (bis 128 druckbare ASCII-Zeichen, kein Leerzeichen am Anfang oder Ende); ein „-“ am Rand ist kein Grund mehr, es abzulehnen. Sperrt das Spiel kurz nach zu vielen falschen Kennwörtern, oder hat es noch keins, steht das jetzt als eigener Hinweis da statt „Kennwort falsch“. Ein vom Spiel abgewiesenes Kennwort schickt VerseKit nicht noch einmal, bis sich das Kennwort ändert, und nach einer Sperre wartet es zuerst 1 Sekunde, dann jeweils doppelt so lange bis höchstens 30 Sekunden.
- **Infoleiste und Overlay, weniger Bildschirm-Scan, Werte direkt vom Spiel:** Ist die Spieltelemetrie an, kommen FPS, Server-FPS, Ping und Shard jetzt direkt vom Spiel; Ping steht bei den Server-FPS, die Server-Bildzeit beim Darüberfahren. Den Bildschirm liest VerseKit nur noch für das, was die Telemetrie nicht schickt, und startet das Lesen sonst gar nicht erst. Die Spielerzahl schickt das Spiel nicht: der Schalter heißt deshalb jetzt „Spielerzahl per Scan“. Woher jeder Wert kommt (Telemetrie, Bildschirm oder Game.log), steht beim Darüberfahren und im Fehlerbericht.
- **Shard kürzer:** Die Kachel „Shard“ in Übersicht, Overlay, Stream Deck und Touch Portal zeigt jetzt „PTU use1b · 010“ statt „ptu_use1b_13459838_010“, wie die Zeile des Overlays. Der volle Name steht beim Darüberfahren.
- **Finanzen, Warenkäufe als „ca.“:** Ein Warenkauf am Terminal steht im Log nur als Kaufanfrage, ob er durchging, zeigt es nicht. Solche Käufe stehen jetzt als „ca.“ in den Ausgaben, im Ergebnis, in der Zeile „Handel“ der Quellen und im Kontoauszug; eine Zeile unter den Kacheln nennt den Betrag.
- **Sicherung vor Update und vor Testfassung enthält jetzt die Steuerung (nach Meldung von Explosivo):** Die selbstgemachten Sicherungen vor einem Update, vor einem Versionswechsel und beim Start der Testfassung nehmen jetzt auch deine Belegung mit (aktive Belegung, Spieleinstellungen und gespeicherte Profile aller Kanäle), wie die Sicherungen nach Zeitplan und auf Knopfdruck. Bisher fehlte sie genau dort.
- **Nach dem Beenden von Star Citizen geht das Schreiben nach 30 Sekunden statt nach 5 Minuten:** Sieht VerseKit in der Prozessliste, dass das Spiel weg ist, darf es Belegung, `user.cfg`, `attributes.xml` und die anderen Spieldateien schon 30 Sekunden nach dem letzten Schreiben der Game.log ändern, dieselbe Zeit wie die Fußzeile. Vorher gab es auf den Seiten Steuerung, Achsen, Grafik, Spieltexte und Shader 5 Minuten lang die Meldung „Star Citizen läuft“, obwohl die Fußzeile „läuft nicht“ sagte. Solange die 30 Sekunden laufen, steht dort „Star Citizen wurde gerade beendet. Gleich geht es weiter.“. Läuft der Prozess noch, oder lässt sich die Prozessliste nicht lesen, bleibt es beim Sperren wie bisher (bei nicht lesbarer Liste 5 Minuten). Das Stream-Deck-Feld zählt die Sekunden rückwärts, statt „1 min“ zu zeigen.
- **Neue Übersetzung während des Spiels sagt, dass sie erst nach einem Neustart gilt:** Holt VerseKit eine Übersetzung (im Hintergrund, per Knopf auf der Seite Übersetzung oder beim Ergänzen fehlender Texte), während Star Citizen läuft, steht in der Meldung jetzt dazu: „Gilt erst, wenn du Star Citizen neu startest.“ Das Spiel liest seine Texte nur beim Start. Bei geschlossenem Spiel bleibt der Text wie bisher.
- **Deinstallation bietet vorher eine Sicherung an:** Wer beim Deinstallieren auch die Daten löschen will, wird zuerst gefragt, ob eine Sicherung angelegt werden soll („Ja“ ist vorgewählt). Sie liegt als Datei neben dem Datenordner, wird danach noch einmal gelesen und bleibt auch dann liegen, wenn die Daten gelöscht werden. Misslingt sie, werden die Daten nicht gelöscht.
- **Datenordner wechseln nimmt die Sicherung vom ersten Start mit:** Der Ordner „Sicherungen“ mit der Sicherung vom ersten Start geht jetzt mit in den neuen Datenordner, statt im alten liegen zu bleiben. Nur der Ordner für den Installer von Updates bleibt, und die Seite sagt es.
- **Spieltelemetrie für Star Citizen 5.0:** Am PTU-Stand 13461600 geprüft: VerseKit liest die Telemetrie von 5.0 vollständig, auch Ort, Rechtsraum, Schutzzone, Quantum-Sprung, verfolgten Auftrag und die Leistungswerte. Die Passphrase nimmt VerseKit jetzt immer zuerst aus deinem Spielprofil, auch nach „Neu generieren“; ein früher eingefügtes Kennwort steht ihr nicht mehr im Weg. Einfügen musst du nur, wenn das Spiel auf einem anderen Rechner läuft. Die Hinweise nennen den Weg im Spiel: Esc → Optionen → Reiter „Komms, FOIP, VR & Head-Tracking“ → ganz unten. Der verfolgte Auftrag bleibt jetzt stehen (das Spiel schickt ihn nur einmal, VerseKit merkt ihn sich), der Shard wird gezeigt, und VerseKit folgt dem Port aus der `user.cfg` (`grpc.client.server.port`). Fehlen die Leistungs- und Netzwerkwerte, weil „Spieltelemetrie-Debuginfos“ im Spiel aus ist, sagt die Übersicht es.

### Behoben

- **Steuerung, „Fehlende Belegungen übernehmen“ hörte nicht auf:** Hatte eine Aktion vor dem Patch zwei Tasten in zwei Gruppen (etwa die Türsperren in Schiff und Fahrzeug) und gehören beide jetzt in eine Gruppe, bot VerseKit nach jedem Übernehmen die jeweils andere an, ohne Ende. Jetzt zählt die Aktion als wiederhergestellt, sobald die Datei eine der beiden Tasten hält; fehlt sie ganz, wird die Taste der Schiffsgruppe angeboten. Außerdem prüft VerseKit die Tasten gegen das, was nach deinem Klick in der Datei steht: Tauschen zwei Aktionen im selben Klick ihre Tasten, braucht es einen Klick statt drei. Eine Taste wird nie doppelt vergeben, und eine Belegung, die du nicht angehakt hast, wird nie überschrieben.
- **Basetool, „Versuch es später“ nach dem Patch:** Fragt das Basetool nach einem Patch erst nach deiner neuen Home Location (Fehler `RELOCATION_PENDING`), sagte VerseKit „Versuch es später“, obwohl Warten nichts hilft. Jetzt steht dort, dass du im Basetool deine neue Home Location wählen sollst, mit dem Knopf „Home Location wählen“, der direkt auf die Wahl-Seite des Basetools führt, auch in der Kopfzeile von „Mein Hangar“ und „Mein Lager“. Lager und Schiffe pausieren dann, lokale Änderungen bleiben erhalten, die übrigen Bereiche gleichen weiter ab, und nach deiner Wahl geht alles beim nächsten Abgleich von selbst hinaus.
- **Overlay, Hinweis „Basetool wartet auf dich“:** Wartet das Basetool darauf, dass du dort etwas tust (neue Home Location wählen oder neue Bedingungen annehmen), steht im Reiter „Hinweise“ eine kurze Zeile mit Punkt am Reiter, einmal als neu je Anlass, auch ohne laufendes Spiel. Sie geht von selbst weg, sobald der Abgleich wieder durchgeht oder das Hauptfenster zu ist (dann läuft kein Abgleich). Ein Klick auf die Zeile (nie von selbst) öffnet die passende Seite im Browser: bei der Home Location direkt die Wahl-Seite.
- **Overlay, Telemetrie-Hinweis im Reiter „Hinweise“:** Der Hinweis, dass die Spieltelemetrie im Spiel aus ist (oder ihr Dienst nicht läuft), steht jetzt als Zeile im Reiter „Hinweise“ statt über den Kacheln des Dashboards, nur solange Star Citizen läuft, und verschwindet von selbst, sobald Werte kommen. Das Dashboard zeigt beim Warten nur noch leere Kacheln. Ebenso stehen die Hinweise zum Telemetrie-Kennwort (fehlt, vom Spiel abgewiesen, Spiel sperrt kurz, Spiel hat noch keins) jetzt kurz im Reiter „Hinweise“ statt als lange Zeile im Dashboard. Nur „Spieltelemetrie ist in VerseKit aus“ bleibt als Zeile im Dashboard, weil du das selbst so eingestellt hast. Zudem gilt die Telemetrie als an, wenn die `user.cfg` sie einschaltet und im Profil des Spiels noch keine Zeile dazu steht (etwa vor dem ersten Start einer neuen Fassung). Steht sie im Profil ausdrücklich aus, bleibt es aus.
- **Steuerung, Umziehen der Türen verlor Stick-Tasten (gemeldet von Explosivo):** „Umziehen“ (Türen und Anschlüsse in die neue Gruppe) behielt je Art nur eine Zeile und ließ weitere Stick-, Pad- und Maus-Tasten derselben Aktion fallen, ohne ein Wort. Jetzt bleibt jede Zeile erhalten: Was der neue Ort nicht schon hat, kommt als zusätzliche Belegung dazu. Eine Gegenprüfung vergleicht danach alle Stick-, Pad- und Maus-Zeilen vor und nach der Änderung und schreibt nichts, wenn eine fehlt. Das gilt auch beim Übertragen der Belegung auf einen anderen Kanal.
- **Waren mit Güte, Selbsttest „nur 37 statt 62“:** Liest VerseKit die Waren neu und findet weit weniger als die Liste schon hält (etwa weil die Spieltexte die Waren anders benennen), bleibt jetzt die bisherige Liste stehen und der Fehlerlog sagt es. Vorher ersetzte die kleine Liste die gute, und Lager und Verkauf kannten viele Waren nicht mehr (gemeldet von Pinhead92).
- **Achsen & Kurven zeigte nicht alle Joysticks (gemeldet von Pinhead92):** Die Seite hatte nur für Geräte einen Reiter, für die das Spiel schon eigene Achseinstellungen gespeichert hatte. Ein Throttle oder Pedale mit Werkseinstellungen fehlten deshalb. Jetzt hat jedes Gerät aus deiner Belegung einen Reiter, mit den Achsen, die du belegt hast. Stellst du dort Totzone oder Sättigung ein, legt VerseKit den Eintrag für das Gerät in der Belegungsdatei an, unter genau dem Namen, den das Spiel dem Gerät gibt. Das Übertragen der Achsen von einem anderen Gerät („Auf … übertragen“) geht jetzt auch auf ein solches Gerät.
- **Baupläne, die nur über gesperrte Aufträge kämen:** Ein Bauplan, dessen einzige Quelle Aufträge sind, die das Spiel gesperrt hat (`notForRelease`, `workInProgress`), zeigte in der Bauplan-Liste „Sonderquelle … CIG bestimmt, wann“, obwohl es dafür keine Quelle gibt. Jetzt steht dort „Keine Bezugsquelle bekannt“. Ein Topf ohne jeden Auftrag (Ereignisse) bleibt Sonderquelle. Am PTU-Stand 13459838 betrifft das 38 Baupläne (Sonderquelle 93 → 55, ohne Quelle 858 → 896). Auf der Seite „Crafting“ steht bei einem Bauplan ohne Quelle jetzt der Hinweis „Zu diesem Bauplan ist keine Bezugsquelle bekannt.“, vorher stand dort nichts.
- **Webseite, Startseite:** Der übrig gebliebene Abschnitt „Neu in 5.8.0“ ist von der Startseite verschwunden.
- **Selbsttest nach SC 5.0, Fehlalarm „Schiffsteile: nur 2594 statt 3951“:** Das Spiel hat bei Kleidungsstücken die austauschbaren Plätze entfernt, deshalb liegen rund 1500 davon nicht mehr in der Teileliste. Das ist kein Fehler beim Lesen, und die Meldung kam zu Unrecht. Der Selbsttest zählt in der Teileliste jetzt keine Kleidung mehr mit, weder vorher noch nachher; fehlen echte Schiffsteile, meldet er es weiterhin.
- **Fenster hing beim ersten Start nach dem Update bis zu 15 Sekunden (gemeldet von Horthy):** Die Zählung der Seiten (nur mit deiner Zustimmung zur Nutzungsmeldung) wartete im ersten Bild auf die Schreibsperre, die das Fenster mit dem Overlay teilt, und hielt das Fenster so lange an. Jetzt zählt ein eigener Hintergrund-Thread der Reihe nach, das Fenster wartet nie darauf; beim Beenden werden ausstehende Zählschritte noch kurz nachgeholt, ohne dass das Beenden hängt. Ohne deine Zustimmung wird weiterhin nichts gezählt und nichts gesendet. Dauert der Start des Overlays unter der Schreibsperre länger als eine Sekunde, schreibt er die Dauer in den Startverlauf, damit ein Fehlerbericht den Halter nennt.

### Entfernt

- **Anti-AFK:** Die Funktion, die nach einer Weile ohne Eingabe von selbst die Taste „Visier abwischen“ im Spiel drückte, ist entfernt, samt Schalter, Wartezeit, Tastenkürzel, Knopf im Overlay, Taste für Stream Deck und Touch Portal, Joystick-Wache und Zeile im Fehlerbericht. Grund: Die neuen Regeln von CIG für Entwickler erlauben kein Programm, das das Spiel von selbst bedient. VerseKit drückt jetzt nie mehr von selbst eine Taste im Spiel, nur noch, wenn du selbst eine Taste am Stream Deck oder in Touch Portal drückst. Wer Anti-AFK benutzt hat, bekommt beim ersten Start einmal einen kurzen Hinweis; die alten Einstellungen räumt VerseKit still auf, alle anderen bleiben, wie sie sind. Eine Stream-Deck-Taste Anti-AFK auf deinem Deck zeigt danach nichts mehr an; du kannst sie löschen.
- **Empfehlungscode:** Der Link mit dem Empfehlungscode für Star Citizen ist aus dem Programm, der Webseite und den READMEs entfernt. Die Marke „Made by the Community“ bleibt, als Bild ohne Link.

## v5.11.0 - 2026-12-17

> 5.11.0 bereitet VerseKit auf Star Citizen 5.0 vor: neue Telemetrie-Felder, Ränge, die es
> nicht mehr gibt, und eine Steuerungsseite, die geänderte Standardtasten zeigt. Notizen
> liegen auf Wunsch über dem Spiel, LIVE und PTU schaltest du in der Titelleiste um, und die
> Nutzungszählung läuft nur noch mit deiner Zustimmung.

### Neu

- **Notizen über dem Spiel:** Ziehe einen Zettel auf der Seite „Notizen“ links aus dem Fenster, dann liegt er an dieser Stelle in einem kleinen Fenster über dem Spiel, nicht im Overlay. Dasselbe geht mit dem Knopf „Über dem Spiel zeigen“. Was du dort schreibst, steht auch auf der Seite und umgekehrt. Im kleinen Fenster wählst du die Papierfarbe und machst den Zettel in Stufen durchsichtig, beides merkt sich jeder Zettel. „Als Abhakliste zeigen“ macht aus einem Zettel eine Liste mit Haken, auf der Seite und über dem Spiel; Enter legt den nächsten Punkt an, der Text bleibt daneben erhalten. Das X nimmt den Zettel wieder vom Spiel, gelöscht wird er nicht. Das Schloss des Overlays gilt auch hier: gesperrt gehen alle Klicks ins Spiel. Ein- und ausblenden geht mit einem frei wählbaren Tastenkürzel (Seite „Tastenkürzel“), der neuen Stream-Deck-Taste „Notizen über dem Spiel an/aus“ und dem Notiz-Knopf des Overlays (bei schmalem Overlay hinter „⋯“). Sind sie ausgeblendet, sagt das die Seite „Notizen“ und holt sie mit einem Knopf zurück.
- **Übersicht, Kachel „In dieser Sitzung besucht“:** Zeigt die Orte, an denen du in der laufenden Spielsitzung warst, den neuesten zuerst. Wie die anderen Kacheln lässt sie sich verschieben und ausblenden.
- **Statistik, Rechtsgebiete:** Die Übersicht zählt, welche Rechtsgebiete du betreten hast und wie oft, nach der Meldung im Game.log und in jeder Spielsprache gleich. Der Schalter „Rechtsgebiete zeigen“ blendet die Zahl aus. Alle Protokolle werden einmal neu ausgewertet.
- **Mein Hangar, Claim-Zeiten und Gebühr:** Fährst du in der Hangar-Liste über einen Schiffsnamen, zeigt der Hinweis jetzt aus den Spieldaten die Claim-Wartezeit, die kürzeste Claim-Zeit und die Gebühr zum Beschleunigen. Steht ein Schiff im Pledge unter dem Namen des RSI-Shops, findet VerseKit es auch darüber, solange der Name nur zu einem Schiff passt.
- **Titelleiste, Kanalwechsel LIVE und PTU:** In der Titelleiste stehen die Kanäle, die du installiert und schon gestartet hast. Ein Klick darauf stellt VerseKit um, danach lesen alle Seiten, das Overlay und die Steuerung die Daten dieses Kanals. Läuft das Spiel in einem anderen Kanal, fragt VerseKit im Fenster und im Overlay, ob es umschalten soll, und bietet danach „Zu LIVE“ an; ohne Klick schaltet nichts um. Der gewählte Kanal ist hervorgehoben. Solange ein Testkanal gelesen wird, gehen keine Daten ans Basetool oder an Orga-Server, und deine LIVE-Daten bleiben unberührt. Die Frage lässt sich unter Einstellungen › Overlay abschalten. Hat LIVE den Stand des Testkanals erreicht, bietet VerseKit an, dessen Daten in den Papierkorb zu legen.
- **Overlay, Abschusszähler:** Läuft ein Kopfgeld-Dauerauftrag wie „A Call to Arms“, zeigt das Overlay darunter die Abschüsse dieser Spielsitzung und was sie gebracht haben. Ein Schalter blendet die Zeile aus. Die Finanzen buchen jeden Abschuss als Nebeneinkommen „Kopfgeld je Abschuss“; die Belohnung gleich nach dem Ende eines Auftrags wird nicht doppelt gebucht. Alle Protokolle werden einmal neu ausgewertet.
- **Steuerung, Belegung merken und geänderte Standardtasten:** Mit „Diesen Stand merken“ hält VerseKit deine Belegung in seinem Datenordner fest, die Datei des Spiels bleibt unverändert. Nach einem Patch zeigt die Seite, was fehlt, anders ist oder neu belegt wurde, und holt es zurück. Hat das Spiel Standardtasten geändert, listet sie die Aktionen, die du nicht selbst belegt hast, und „Alte Taste behalten“ schreibt die alte Taste als eigene Belegung, vorher mit Sicherung. „Letzte Änderung zurücknehmen“ legt die Datei wieder so hin, wie sie vorher war. Mit „js1 und js2 tauschen“ hängst du alle Belegungen zweier Stick-Nummern um, Kurven und Totzonen bleiben beim Stick. Beim Start erinnert VerseKit einmal, wenn Belegungen fehlen oder Standardtasten sich geändert haben (abschaltbar, „Nach einem Patch erinnern“). Die Tastaturkarte markiert verlorene und verschobene Tasten.
- **Stream Deck, Spieltasten unter Linux:** Die Spieltasten gehen unter Linux über `/dev/uinput` ins Spiel, wie von einer echten Tastatur, unter X11 und Wayland, auch in Wine und Proton. Unter X11 (auch XWayland) erkennt VerseKit, ob das Spiel vorn liegt. Darf dein Konto `/dev/uinput` nicht beschreiben, sagt das der Inspektor der Taste mit den nötigen Befehlen für die Regel und die Gruppe `input`.
- **Namen führen zur Seite:** Namen von Rohstoffen, Bauplänen, Gegenständen mit Rezept, Shops, Handelsposten, Schiffen im Hangar, gespielten Aufträgen und Waren der Preisliste sind Links (Akzentfarbe, Hand-Zeiger, Hinweis, wohin es führt). Ein Klick öffnet den Eintrag über den Sprung des Hauptfensters, der Weg zurück steht oben. Auch Routenüberschriften, Leihschiffe, Einkaufsstopps, Wikelo-Angebote und die Namen der Lagervorschläge führen hin. Ein Sprung zu einem Schiff öffnet dessen Kasten samt Warenkorb darin, ein Sprung zu einem Bergbau-Ort öffnet seine Zeile.
- **Telemetrie, Felder von Star Citizen 5.0:** VerseKit liest, was Star Citizen 5.0 an Telemetrie dazubringt: Betriebsmodus, Ort, Hoheitsgebiet, Waffenruhe-Zone, Verbrechensstatus, Spielername, Quantumreise, den verfolgten Auftrag sowie Leistungs- und Netzwerkwerte. Es sind Werte zum Auswählen, keine Voreinstellung enthält sie. Sie wurden noch an keinem laufenden Spiel gesehen; auf LIVE 4.10 bleibt alles wie bisher.
- **Spielregeln, Rang nicht erreichbar:** Verlangt ein Auftrag einen Rang, den keine Rufskala mehr kennt, steht „Rang nicht erreichbar“ in den Spieltext-Hinweisen, in der Auftragssuche und im Bauplan-Detail. Ein Bauplan, den nur solche Aufträge geben, ist im Katalog so markiert. Beim Patch-Vergleich gelten Unterschiede, die nur von der Schreibweise kommen („_“ statt Leerzeichen, Groß- und Kleinschreibung), nicht als Änderung.
- **Fragen, Waren verkaufen:** Die Seite „Fragen“ erklärt mit Bild, wie du die besten Orte für eine Ware samt Menge findest und wie du die Reihenfolge der Stationen auf der Handelsseite bekommst.

### Verbessert

- **Nutzungszählung nur nach deiner Zustimmung:** VerseKit zählt nichts und sendet nichts, bevor du es erlaubt hast. Beim ersten Start fragt ein kleines Fenster einmal, mit zwei gleich großen Knöpfen „Ja, zählen“ und „Nein“. Wer die Zählung bisher an hatte, wird nach diesem Update einmal gefragt; wer sie schon abgeschaltet hatte, wird nicht gefragt und bleibt aus. Die Antwort bleibt gespeichert, und unter Einstellungen › Allgemein › Datenschutz lässt sie sich jederzeit ändern.
- **Notizen, Zettel aus dem Fenster ziehen:** Zieht man einen Zettel über den Fensterrand hinaus, bleibt die Vorschau nicht mehr am Rand hängen, sondern folgt der Maus in einem kleinen eigenen Fenster, mit dem Hinweis, dass Loslassen die Notiz über das Spiel legt. Das Fenster nimmt weder Klicks noch den Fokus.
- **Finanzen, Kopfgeld im Kontoauszug:** Die Prämien eines Dauerauftrags wie „A Call to Arms“ stehen als eine Zeile je Tag (mit Summe und Zahl der Abschüsse) statt als eine Zeile je Zahlung. Die Uhrzeit der Zeile ist die der letzten Zahlung des Tages. Summen und Kontostand ändern sich nicht.
- **Kanalwechsel LIVE und PTU ohne Hänger:** Ein Klick auf den Kanal in der Titelleiste schaltet sofort um, die Seiten werden im Hintergrund neu gelesen. Das Fenster bleibt bedienbar, die Fußleiste zeigt „Wechsle zu PTU …“, und die Kanalknöpfe warten so lange. Vorher stand das Fenster mehrere Sekunden, bei laufendem Spiel bis zu einer halben Minute.
- **Hänger-Frage:** Antwortet VerseKit nicht, fragt ein eigenes VerseKit-Fenster mit den Knöpfen „Warten“ und „Beenden und neu starten“. Vorher stand eine Windows-Box mit „Yes/No“ unter deutschem Text.
- **Routen, Feld „Geld“:** Das Feld startet mit deinem aktuellen Kontostand aus der Finanzen-Seite (aus der Telemetrie oder dem zuletzt eingetragenen Stand) statt mit festen 500.000. Ist keiner bekannt, bleibt es bei 500.000. Was du selbst eintippst, wird nicht überschrieben.
- **Spieltexte, Ruf-Belohnung im Auftragstitel:** Der Schalter ist jetzt von Haus aus an. Wer die Angabe nicht möchte, schaltet sie unter „Spieltexte“ ab; wer den Schalter schon abgeschaltet hat, bei dem bleibt er aus.
- **Sicherung, Kopplungscode des Hangar-Empfängers:** Er kommt nicht mehr mit in die Sicherungs-ZIP, wie schon der Beta-Code. Beim Zurückspielen wurde er schon bisher nicht übernommen. Auch eine Einstellungsdatei, die mit einer Bytemarke (BOM) beginnt, verliert in der Sicherung Beta-Code und Kopplungscode.
- **Update, Herkunftsnachweis:** Hält der Nachweis von GitHub der Prüfung nicht stand, oder fehlt er bei einer Version ab 5.3.0, spielt VerseKit das Update nicht ein, löscht die Datei und sagt es dir. Bisher stand das nur im Protokoll. Ist GitHub gerade nicht erreichbar, versucht VerseKit es später erneut, statt ungeprüft einzuspielen.
- **Was ist neu, eine Karte je Änderung:** Jeder Punkt einer Version ist eine Karte mit einem Streifen in der Farbe seiner Art: Name und erster Satz sind sichtbar, der Rest klappt per Klick (oder Enter) auf. Nur die neueste Version ist offen, eine geschlossene zeigt Datum und den ersten Satz ihres Vorspanns. Die Änderungsseite der Webseite hat dieselben Karten, Filterknöpfe und auf dem Handy die volle Breite. Der Abschnitt von 5.10.0 ist auf einen Satz je Punkt gekürzt.
- **Schiffsplätze aus den Spieldaten:** „Passt in dein Schiff“ auf der Herstellungsseite liest die Plätze zuerst aus den Spieldaten. Erkul gilt nur noch für Schiffe, die den Spieldaten fehlen, und ein solches Schiff ist beim Satz, unter dem Schiffsfilter und bei der Platzzahl im Hangar als „von erkul.games“ gekennzeichnet.
- **Baupläne, Bergbau-Gadgets:** Bergbau-Gadgets haben eine eigene Art „Bergbau-Gadget“ und stehen in der Liste bei den Schiffswerkzeugen.
- **Update, Sicherung davor mit Balken:** Die Fußleiste zeigt nach dem Download „Sicherung vor dem Update: x von y Dateien“ mit Balken, danach das Einspielen. Von Hand sichern und zurückspielen hatte den Balken schon.
- **Stream Deck, eigene Wahl für „Tasten anzeigen“:** Hast du bei einer Taste im Stream-Deck-Programm selbst gewählt, ob die Spieltaste unter dem Namen stehen soll, bleibt das so. Nur Tasten ohne eigene Wahl folgen dem Schalter in VerseKit. „Wie alle Tasten“ nimmt die eigene Wahl zurück.
- **Fragen als Fenster in der Mitte:** Fragen vor dem Löschen oder Überschreiben stehen nicht mehr unten auf der Seite, wo man sie übersehen konnte, sondern als Fenster in der Mitte; Esc oder ein Klick daneben bricht ab. Das gilt für Achsen, Sticks, fremde Baupläne, das Leeren und Verschieben des Lagers, das Verwerfen von Grafikänderungen, das Vergessen von Wracks, das Kopieren der Einstellungen zwischen Kanälen und das Beenden einer Freigabe.
- **Anti-AFK, Hinweis:** Der Hinweis sagt jetzt, dass CIG keine Drittprogramme genehmigt und vor automatisiertem Spiel warnt (Risiko für das Konto). Vorher stand dort, CIG habe sich nicht geäußert.

### Behoben

- **Sicherung, Datenordner ist ein Laufwerk:** Lag der Datenordner direkt auf einem Laufwerk (zum Beispiel `D:\`), brach jede Sicherung mit „Zugriff verweigert“ ab. Die Sicherung nimmt jetzt nur die Ordner und Dateien von VerseKit mit, nichts Fremdes daneben, und ein Ordner, der sich nicht lesen lässt, wird ausgelassen statt sie abzubrechen. Gemeldet von TheRealDante.
- **Lager-Scan, Namen mit Anführungszeichen:** Liest die Texterkennung das schließende Anführungszeichen eines Namens als „n“ (zum Beispiel `Pyro RYT "Black Cherryn`), setzt VerseKit es zurück, aber nur, wenn der Katalog den Namen danach genau trifft. Beide Karten gelten dann als sicher, und der kürzere Name ohne Zusatz („Mirage“) fällt weg. Offene Fragen in `lagerscans.json` merken sich außerdem die Zeilen und die Sicherheit jeder Lesung; ältere Dateien lassen sich weiter lesen.
- **Flugbuch, Raststationen im Keeger-Gürtel:** Orte wie `rs_asmbl_keeger_01` erscheinen nicht mehr mit dem rohen Schlüssel, sondern als „Raststation im Gürtel Keeger 1“. Das gilt für Ankunft, gewähltes Ziel und die Quantensprünge der Statistik. Ein Ort, dessen Schlüssel kein Muster kennt, steht jetzt in Worten da (ohne Unterstriche), nie als Schlüssel.
- **Beschreibungen von Gegenständen ohne Markierungen:** Im Spielfenster „Vehikel-Ausrüstungsmanager“ stand vor den Blöcken „VERSEKIT: BAUPLAN & HERSTELLUNG“ und „WERTE AB WERK“ die Markierung `<EM4>` roh im Text, ebenso beim Haken „[x]“ bei einem vorhandenen Bauplan. Die Überschriften stehen jetzt als reiner Text; bereits eingespielte Blöcke mit Markierung werden beim nächsten Einspielen ersetzt. Die Titel der Aufträge bleiben unverändert.
- **Bauplanliste nach dem Kanalwechsel:** Die Liste baut ihren Katalog aus den Spieldaten des Kanals, zu dem du gewechselt hast. Bisher blieb sie bei den Spieldaten des Kanals davor, bis VerseKit neu gestartet wurde.
- **Flugbuch, Absturz nach dem Kanalwechsel:** Das Flugbuch stürzte ab, wenn der sichtbare Ausschnitt der Liste nach einem Wechsel zwischen LIVE und PTU leer war. Jetzt zeigt es dann einfach keine Zeile.
- **Update, Pause nach fehlgeschlagenen Downloads:** Die Pause verdoppelt sich bis auf eine Stunde und bleibt dort, bis ein Download gelingt oder eine neue Version kommt. Vorher sprang sie nach einer Stunde zurück auf zehn Minuten.
- **Schiffsmarkt, Argo MPUV Tractor:** Der Frachtraum kommt aus den Spieldaten, auch wenn das Spiel das Schiff nur „Argo MPUV“ nennt, und die MPUV-Varianten werden nicht vermischt.
- **Bauplan-Katalog, zweites Konto mit gleichem Handle:** Dein Testkanal-Konto (eigene Kennung) trug zusätzlich „LIVE“, weil ältere LIVE-Protokolle nur das Handle nennen, und erschien deshalb als zweites „Xharig“ statt „Xharig (PTU)“. Der Kanal wird nur noch gemerkt, wenn das Protokoll die Kennung nennt. Bereits falsch gemerkte Kanäle werden beim ersten Start einmal neu bestimmt.
- **Finanzen, Hinweistext:** Er nannte Warenkäufe am Terminal noch als nicht erfasst, obwohl sie gebucht werden.
- **Datenschutzhinweise, Bildschirm unter Linux:** Dort stand, VerseKit lese unter Linux den Bildschirm nicht. Unter X11 (auch XWayland) lesen ihn der Signatur-Scanner und das Spielbild für das Signatur-Fenster, sobald du sie benutzt. Text und Webseite sagen das jetzt.
- **Shader-Cache, Frage und Fortschritt:** Nach „Nur alte Shader löschen“ waren die beiden Wege grau und die Karte zeigte nichts, weil die Frage unter den Knöpfen der letzten Karte außer Sicht stand. Die Frage ist jetzt ein Fenster in der Mitte, lange Listen scrollen, die Knöpfe bleiben im Bild. Beim Suchen und Leeren sagt die Karte das oben und zeigt „x von y Dateien“ mit Balken; danach bleibt stehen, was frei wurde.
- **Flugbuch und Statistik, erzeugte Orte:** Quantenziele wie `hurdyn_cluster_001_sand_red_{GUID}.socpak` aus dem Log von 4.10.3 standen roh da. Ein Firmen-Cluster heißt jetzt „Cluster Hurston Dynamics 1 (Sand)“, jeder andere solche Schlüssel steht in Worten, ohne Kennung und Dateiendung.
- **Geänderte Spielwerte, Rufstufen im Selbsttest:** Ein aus dem Archiv gelesener Stand ließ die Rufstufen aus, darum meldete der Selbsttest im PTU sie fälschlich als verschwunden. Rund um einen Kanalwechsel konnte außerdem ein Stand aus den LIVE-Zwischenspeichern als PTU-Stand gelten.

## v5.10.0 - 2026-12-10

> 5.10.0 bringt die neue Seite „Wikelo“ mit allen Angeboten des Banu-Händlers
> und eine Tastaturkarte, die zeigt, welche Tasten etwas tun. Wer mit mehreren
> Accounts spielt, hat die Baupläne je Account, nach einem Patch verlorene
> Belegungen lassen sich übernehmen, und mit Touch Portal wird ein Tablet oder
> Handy zum Tastenfeld.

### Neu

- **Nutzungsmeldung, Alter bis 60 Tage:** Die tägliche Meldung ohne Kennung nennt das Alter der Installation jetzt bis 60 statt bis 31 Tage (nie das Datum), damit zählbar ist, wer im zweiten Monat noch dabei ist.
- **Tastaturkarte:** Ein neuer Reiter unter „Steuerung“ zeigt auf Tastatur und Maus, welche Tasten etwas tun, und erklärt jede Aktion per Klick.
- **Baupläne je Account:** Wer mit mehreren Accounts spielt, hat für jeden eine eigene Bauplan-Liste, auch rückwirkend aus den aufgehobenen Logs.
- **Neue Seite „Wikelo“ (Beschaffung):** Alle Angebote des Banu-Händlers mit Belohnung, Abgabe und Ruf, und ob dein Lager dafür reicht. Die Idee kommt von Morkhan, danke dafür.
- **Stern-Hinweis:** Nach zwei Wochen oder 10 Spielstunden fragt VerseKit ein einziges Mal nach einem Stern auf GitHub; abschaltbar unter „Datenschutz“, gesendet wird nichts.
- **Handel, nur Raumstationen:** Ein Schalter auf „Routen“ und „Verkaufen“ beschränkt Kauf und Verkauf auf Terminals auf Raumstationen, etwa für eine beladene Hull C. Auf Wunsch aus der Community.
- **Herstellung, Größensuche:** Die Suche versteht „S3“, „Size 3“ und „Größe 3“, auch mit weiterem Text. Danke an Pinhead92 für den Wunsch.
- **Bergbau, Sprung zwischen Erz und Ort:** Fundorte und Erze sind anklickbar und führen direkt zueinander. Danke an Zwearsch für den Wunsch.
- **Touch Portal (nur Windows):** Ein neues Plugin macht Tablet oder Handy zum Tastenfeld mit Spielaktionen und Live-Werten; braucht Touch Portal Pro. Danke an Pinhead92 [KRT] für den Wunsch.
- **Bergbau, Signatur-Tabelle:** Ein neuer Reiter zeigt den Signaturwert je Rohstoff für 1 bis 4 Brocken und findet zum gesehenen Wert den Rohstoff. Auf Wunsch aus der Community.
- **Telemetrie, Körperfigur:** Neu gezeichnet wie im Spiel, verletzte Teile sind nach Schwere eingefärbt.
- **Herstellung, Verlauf:** Jedes „Vom Lager abziehen“ steht im neuen Reiter „Verlauf“ und lässt sich zurücknehmen. Danke an Pinhead92 für den Wunsch.
- **Bergbau, mehrere Suchwörter:** Mit Komma getrennt stehen die Orte oben, an denen alle gesuchten Erze zusammen vorkommen. Danke an Pinhead92 [KRT] für den Wunsch.
- **Spieltexte, Ruf-Belohnung im Auftragstitel:** Ein neuer Schalter schreibt in den Titel, wie viel Ruf der Auftrag bringt (aus, bis du ihn einschaltest).
- **Spieltexte, zurück zum Original:** Ein Knopf setzt wieder die englischen Originaltexte des Spiels ein, die Angaben von VerseKit bleiben drin. Danke an Katschaeng für die Frage.
- **Statistik, Zeitraum:** Die sechs Statistik-Seiten zeigen 7 Tage, 30 Tage, Jahr, Alles oder einen eigenen Zeitraum, mit Vergleich zum Zeitraum davor.
- **Statistik, Atemluft und Aufprall:** Drei neue Kacheln zählen Erstickungen, Druckverluste und tödliche Kollisionen am Steuer.
- **Mein Hangar, Schiffe und Flottenanalyse:** Der Hangar hat die Reiter „Schiffe“ und „Flottenanalyse“, drei Wege zum Eintragen und je Schiff die Schalter „Schmelzen“, „CCU“ und „Behalten“.
- **Basetool, Leihschiffe und Aufträge:** Leihschiffe stehen in „Mein Hangar“, und die neue Seite „Aufträge (Basetool)“ zeigt deine Aufträge, beides wird nur gelesen.
- **Diagnose, Als ZIP speichern:** Der Bericht lässt sich geschwärzt als ZIP in den Downloads-Ordner legen, gesendet wird dabei nichts.
- **Darstellung, Kontrast und Bewegung:** Zwei neue Schalter verstärken den Kontrast und beruhigen Bewegungen, und ein Rechtsklick auf Texte öffnet „Kopieren“.
- **Overlay, Dashboard als Zeilen:** Ein Schalter zeigt statt der Ringkacheln je Wert eine Zeile mit Name und Wert.
- **Selbsttest nach dem Patch:** Nach jedem neuen Spielstand prüft VerseKit, ob die Spieldaten richtig gelesen werden, und meldet sich nur, wenn etwas auffällt.
- **Tasten & Stream Deck, Tasten in alter Gruppe:** Hat das Spiel eine Aktion verschoben, holt ein Knopf deine Belegung in die neue Gruppe, mit einer Kopie der Datei daneben.

### Verbessert

- **Finanzen, echte Beträge:** Während die Spieltelemetrie läuft, bekommen die Buchungen im Kontoauszug den echten Betrag.
- **Finanzen, geteilte Aufträge:** War jemand mit im Auftrag, wird nicht mehr der volle Lohn gebucht, sondern „Anteil unbekannt“.
- **Finanzen, Kontostand:** Mit Spieltelemetrie übernimmt VerseKit den echten Kontostand und zeigt Abweichungen als Abgleich; abschaltbar.
- **Telemetrie:** VerseKit schickt das Kennwort mit, das SC 5.0 von Apps verlangt; es bleibt auf diesem Rechner.
- **Bergbau, Ortsnamen:** Gleichartige Punkte stehen nur einmal, gleichnamige sind unterscheidbar, und die Art eines Ortes steht als Wort da.
- **Lager der Einheit, Einbuchen:** Fehlst du selbst in der Besitzer-Auswahl, sagt VerseKit warum und wie du das änderst.
- **Verbindungen, Basetool oder Orga:** Beide Reiter sagen oben, für wen sie sind. Danke an Pinhead92 [KRT] für den Hinweis.
- **Rückmeldung an 21 weiteren Stellen:** Lange Läufe sperren ihre Knöpfe und sagen warum, und Fehlschläge nennen, wo es schiefging.
- **Datenordner verschieben:** Die Anzeige nennt den Fortschritt mit einem Balken.
- **Handel und Bergung, Daten aus dem Spiel:** Frachtraum und Wrackteile kommen aus den Spieldaten; Test- und Tutorial-Kopien von Schiffen fallen weg.
- **Mein Hangar, Schiffssuche:** Die Suche ignoriert Akzente, und Schiffe, die UEX nicht kennt, kommen aus den Spieldaten.
- **Spieldaten, Listen:** Shop-Gegenstände, Bergbau-Liste und Scan-Signaturen kommen aus den Spieldaten, das behebt fehlende Signaturen im PTU.
- **Bauplan-Katalog, Aufträge:** Stufen, Orte und Belohnungen der Aufträge kommen zuerst aus den Spieldaten.
- **Geänderte Spielwerte:** Flug-, Treibstoff-, Kampf- und Bergbauwerte liest die Seite selbst aus den Spieldaten, beim ersten Vergleich stehen darum viele als neu da.
- **Lager, Waren und Lagerorte:** Waren, die UEX nicht kennt, und die Lagerorte kommen aus den Spieldaten.
- **Basetool-Abgleich:** Konzept- und Pledge-Schiffe gehen richtig hinaus, und ein abgelehnter Abgleich nennt den Grund.
- **Lagerscan, Menge:** Hat der Scan keine Menge gelesen, fragt VerseKit danach und bucht erst mit einer Zahl.
- **Overlay:** Bei Telemetrie wird nur neu gezeichnet, wenn sich etwas ändert, und Kontostand und „Heute verdient“ stehen auch ohne sie.
- **Übersicht:** Die Update-Zeile steht nur, solange ein Update wartet.
- **Herstellung, „vorgemerkt“:** Das Wort „geplant“ heißt überall „vorgemerkt“, wie der Knopf „Zum Farmen vormerken“.
- **Stream Deck, Rechte:** Läuft das Spiel oder VerseKit mit Administratorrechten, erklärt der Inspektor, warum die Spieltasten nichts tun.
- **Zweiter Start:** Ein zweiter Start holt das laufende VerseKit nach vorn.

### Behoben

- **Handle-Suche, Marken:** Marken stehen bei Spieler und Orga in derselben Reihenfolge direkt am Namen.
- **Overlay, Helm-Erinnerung:** Die Erinnerung kommt auch, wenn VerseKit erst nach dem Aufsetzen des Helms gestartet wurde.
- **Overlay, Info-Leiste:** Der Schiffsname steht auch nach einem Start mitten in der Sitzung sofort da.
- **Finanzen, Warenkauf am Terminal:** Ein Warenkauf steht als eigene Buchung da und zählt als Ausgabe im Handel. Danke an rabbiteatter für die Meldung.
- **Spieltexte ohne Übersetzung:** Fehlt dem Spiel eine deutsche Übersetzung, steht jetzt der englische Name statt eines Platzhalters.
- **Übersicht, Hänger mit angehefteter Finanzen-Karte:** Die Karte rechnet nebenher, die Übersicht ruckelt und steht nicht mehr.
- **Steuerung, Belegungen nach einem Patch:** Was Star Citizen 5.0 an eigenen Belegungen verworfen hat, lässt sich auf der Seite „Steuerung“ wieder übernehmen.
- **Finanzen, Beginn und Spielzeit einer Sitzung:** Alle Ansichten nennen für dieselbe Sitzung denselben Beginn und dieselbe Spielzeit.
- **Finanzen und Statistik, Aufträge desselben Namens:** Mehrere Abgaben desselben Auftrags zählen jetzt einzeln.
- **Finanzen, Einnahmen laut Telemetrie:** Beträge ohne Grund im Log zählen jetzt auch in den Kacheln und Summen.
- **Basetool-Abgleich nach einem Aussetzer:** Nach einer kurzen Störung des Anmeldedienstes versucht es der Abgleich selbst wieder.
- **Basetool-Abgleich, „Im Basetool entfernt“:** Umgezogene Baupläne werden neu verknüpft und verschwinden aus der Liste. Danke an greluc für die genaue Meldung.
- **Baupläne doppelt in der Liste:** Baupläne mit Klassen-Kürzel stehen nur noch einmal da, die Sammlung von vorher liegt als Sicherung daneben.
- **Auftragsprotokoll, Sperrzeit nach einem Abbruch:** Auch Sperrzeiten nach einem Abbruch werden gezeigt, danach heißt es „wieder verfügbar“.
- **Overlay, Heute verdient:** Ist der Schalter an, steht die Zeile immer da; geschaltet wird nur noch unter Einstellungen › Overlay.
- **Bergbau, Suche nach einem System:** Glaciem Ring, Keeger Belt und Aaron Halo sind unter ihrem Namen zu finden. Danke an Pinhead92 [KRT] für die Meldung.
- **Raffinerie-Methoden:** Methoden mit dem Tempo „Very Low“, „Low“ oder „High Speed“ werden wieder gelesen.
- **Speichern in einem synchronisierten Ordner:** Hält ein anderes Programm eine Datei kurz fest, versucht VerseKit das Speichern erneut statt aufzugeben.

## v5.9.0 - 2026-12-02

> Das erste Update am Patchday Mittwoch: Ab jetzt kommen Updates einmal die
> Woche, dazwischen nur dringende Hotfixes. 5.9.0 bringt die Übersicht ohne
> Spiel, „Heute verdient“ im Overlay, den Füllstand im Lager und eigene Daten
> für Testkanäle. Dazu ist VerseKit schon für Star Citizen 5.0 vorbereitet;
> auf LIVE 4.10 bleibt alles wie gewohnt.

### Neu

- **Overlay, Heute verdient:** Unter dem Kontostand steht, was du am heutigen
  Tag verdient hast. Beim Überfahren erscheinen die einzelnen Posten. Die Zeile
  lässt sich ausblenden.
- **Mein Lager, Füllstand:** Jeder Ort zeigt, wie voll er ist, gelesen aus dem
  Game.log, mit „Stand hh:mm“. Der Wert kommt nur, wenn du etwas ziehst. Ein
  Umzug warnt, wenn das Ziel zu voll würde.
- **Testkanäle mit eigenen Daten:** Was Sitzungen im PTU schreiben (Baupläne,
  Lager, Finanzen, Statistik, Flugbuch, Aufträge), liegt getrennt von deinen
  LIVE-Daten. Oben steht dann „PTU-Daten“. Unter Installation & Pfade lassen
  sich die Testdaten in den Papierkorb legen.
- **Warnlampen-Tafel:** Alle zehn Warnlampen in einem Feld, auf der Übersicht
  und im Overlay.
- **Hänger-Wächter:** Antwortet das Fenster zehn Sekunden nicht, schreibt
  VerseKit einen Bericht ins Fehlerprotokoll. Ein zweiter Start bei hängendem
  Fenster fragt: warten oder beenden und neu starten.

### Verbessert

- **Übersicht ohne Spiel:** Die Telemetrie-Kacheln stehen gedimmt da und lassen
  sich mit X entfernen, auch wenn das Spiel nicht läuft.
- **Anpassen:** Ausgeblendete Werte erscheinen als kleine Kacheln mit Symbol
  und Beispielwert, statt nur als Name. Werte, die erst mit Star Citizen 5.0
  kommen, sind markiert.
- **Finanzen, Kontoverlauf:** Eine Abbuchung kurz vor dem Ausparken steht als
  „Wahrscheinlich: Schiff bereitgestellt“.
- **Flugbuch und Statistik:** Quantum-Ziele tragen den Ortsnamen statt einer
  Nummer.
- **Overlay:** Die Reiter sind jetzt ab Werk an, auch für alle, die den
  Schalter nie angefasst haben. Wer sie ausgeschaltet hat, behält seine Wahl.
- **Speicher:** Gleichzeitige Lesungen der Spieldaten teilen sich die Data.p4k,
  die Spitze sinkt von etwa 630 auf 316 MB. Die Schiffsplätze brauchen rund
  330 MB weniger.
- **Sehr breite Fenster:** Einzelne Karten werden nicht mehr endlos breit.
- **Vorbereitet für Star Citizen 5.0:** Grafikseite (Schärfen entfällt,
  Planetenstreuung neu), Stream-Deck-Tasten für Modus und Türen tippen statt
  halten, neue Gegenstände, Ortsnamen und Herstellungsarten, Signatur-Scanner
  mit den kleinen Felsen, Hinweis auf den Telemetrie-Schalter des Spiels.
  Das greift erst mit 5.0; auf LIVE 4.10 bleibt alles wie bisher.

### Behoben

- **Golem:** Der Bergbau-Platz nahm keinen Laser an.
- **Aufträge:** Eine Wartezeit, die das Spiel als Liste angibt, wird gelesen
  und als Spanne gezeigt.
- **Telemetrie:** Startet das Spiel keinen Dienst, sagen Seite und Overlay das,
  statt nur zu warten.
- **Testfassung auf einer Datenkopie:** Sie liest die echte Versionsliste und
  installiert nie etwas.

## v5.8.2 - 2026-12-01

> Das Flugbuch ist neu gebaut, Kaufen und Verkaufen und Routen stehen auf
> einer Seite „Handel“, und die Einstellungen sind in sechs Seiten sortiert.
> Dazu mehrere Fehler behoben, darunter die Spielzeit je Account und das
> Desktop-Symbol nach einem Update.

### Neu

- **Flugbuch:** Es zeigt Sitzungen mit Kopfzeile und Reiseabschnitte, dazu
  vier Ansichten. Die vielen Zeilen „Unterwegs“ ohne Bezug sind weg. Tode
  stehen ohne „vermutet“.
- **Handel:** Kaufen & Verkaufen und Routen sind eine Seite mit den Reitern
  „Waren“ und „Fahrten“.
- **Statistik, Spielzeit:** Die Spielzeit steht gesamt („auf N Accounts“) und
  je Account. Die Kopfzeile zählt weiter alle Accounts.
- **Nutzungszählung:** Die anonyme Zählung erfasst jetzt mehr: welche
  Funktionen genutzt werden, grob wie lange das Fenster offen ist und wie weit
  die Einrichtung kam. Weiter ohne Personendaten. Die Datenschutzseite erklärt
  es genau.

### Verbessert

- **Einstellungen:** Sechs Seiten mit Kästen, alle Kästen untereinander gleich
  breit. Unnötiges ist raus. Overlay hat drei Reiter, der Helm eine eigene
  Karte.
- **Reiter:** Mehrere Seiten haben jetzt Karteireiter: Spiel, Geänderte
  Spielwerte, Danke & Lizenzen, Contested Zones, Tasten & Stream Deck.
- **Statistik:** Eine Seite statt mehrerer. aUEC steht nur noch einmal da: Ware
  und Ort sind nach Finanzen umgezogen.
- **Overlay-Reiter:** Klein und in einer Zeile, auch bei 115 % Skalierung. Die
  Reiter heißen „Baupläne“ und „Hinweise“. Die Stick-Reiter sind angepasst.
- **Wortwahl:** Überall „Bauplan-Katalog“ und „Shop-Katalog“. Beträge heißen
  „laut Spieldaten“.
- **Hinweise zum Katalog:** Je ein Satz statt zwei.
- **Helm-Erinnerung:** Ab Werk nach 10 Sekunden statt nach 60.

### Behoben

- **Desktop-Symbol:** Ein Update legte ein gelöschtes Symbol neu an. Das
  passiert nicht mehr. Gemeldet von Aeternitas26.
- **Spielzeit:** Ein umbenannter Handle zählte in der Statistik als fremder
  Account. VerseKit erkennt den Account jetzt an seiner Kennung. Gemeldet von
  Morkhan.
- **„Neu im Spiel“:** Es zeigte nach einem Hotfix immer 0. Jetzt zählt der
  jüngste Patch mit Bauplänen.
- **Schiffsname:** Der eigene Name von Varianten (Gladius Valiant, ATLS GEO)
  landet beim richtigen Schiff.
- **scmdb:** Baupläne konnten doppelt an scmdb.net gemeldet werden, wenn
  mehrere Verbindungen gleichzeitig liefen.
- **Staffellager-Scan:** Die Meldung „kein Schreibrecht“ kam zu Unrecht. Das
  Recht wird jetzt vor dem Abruf geprüft, der Grund steht im Fehlerlog.
- **Schwund-Warnung:** Die Meldung „Schwund 483 statt 485“ kam zu Unrecht, wenn
  Bestände zusammengelegt wurden.
- **Protokoll:** Eine stille Sitzung vor der Annahme beendete einen Auftrag zu
  früh. „Läuft“ und „nicht mehr offen“ stimmen jetzt.
- **Zweitstart:** Läuft schon eine Testfassung mit anderer Datenablage, öffnet
  das Startmenü sie nicht. VerseKit sagt das jetzt in einer Meldung.
- **Stream Deck:** Der Fehler „Eintrag gesperrt“ schrieb alle 2 Sekunden ins
  Fehlerlog. Fehlt beim Lager-Kürzel das Spiel, steht ein Hinweis statt eines
  Fehlers.
- **Spiel-Seite:** Der Knopf „Spielwerte & Warnungen“ sprang auf die falsche
  Karte. Jetzt öffnet er die Karte Warnungen.
- **Hilfetexte:** Fürs Spielbild stand „Hauptfenster unter Overlay“. Richtig
  ist „Bergbau › Signatur“.
- **Testfassungen:** Auf einer Datenkopie fragen sie GitHub nicht mehr nach
  Updates. Bisher stand im Protokoll der Fehler „the file is not there“.

## v5.8.1 - 2026-11-30

> Das Dashboard im Overlay ist wieder klein: Ring und Wert, der Name beim
> Darüberfahren, und das Overlay lässt sich wieder kleiner ziehen.

### Behoben

- **Overlay-Dashboard:** Die Kacheln waren riesig, nur zwei in einer Reihe,
  und das Overlay ließ sich nicht mehr kleiner ziehen. Jetzt stehen kleine
  Kacheln mit Ring und Wert nebeneinander, der Name erscheint beim
  Darüberfahren. Die gezogene Größe bleibt, passt nicht alles hinein, rollt
  das Dashboard. Namen auf den Kacheln gibt es weiter als Schalter, ab Werk aus.
  Nach der Vorlage von Lord Cyberus [KRT]. Ohne laufendes Spiel stehen die
  Kacheln gedimmt mit einem Platzhalter da statt nur einer Textzeile.
- **Overlay-Reiter:** Die Reiter hängen jetzt direkt an der Leiste, unter ihr
  oder über ihr, je nachdem wo sie steht. Die Statuszeile steht beim Inhalt.
  Das Symbol zum Herauslösen fällt weg: Einen Reiter zieht man am Namen aus
  dem Overlay. Das Dashboard im Overlay zeigt keine Preset-Reiter mehr, das
  Preset folgt dem Sitz oder der Wahl auf der Übersicht. Der herausgezogene
  Kompass hat keine Kopfzeile mehr: man zieht ihn am Band, der Weg zurück
  erscheint beim Darüberfahren. Der Hinweis beim Darüberfahren rutscht nicht
  mehr nach einer Sekunde hinter das Overlay.
  Nach der Vorlage von Lord Cyberus [KRT].
- **Tasten & Stream Deck:** Die Seite stand in zwei Teilen mit einer leeren
  Spalte. Jetzt stehen links die Tastenkürzel, rechts das Stream-Deck-Plugin
  und die fehlenden Tasten.
- **Stream Deck:** Solange VerseKit nicht lief oder neu startete, wartete ein
  Seitenwechsel bis zu einige Sekunden auf die Bilder. Das Plugin prüft jetzt
  nebenher, ob VerseKit da ist, und die Tasten warten nie darauf.
- **Rauschstufe:** Die Kachel zeigte immer 0, auch mit Drogen im Blut. Das
  Spiel sendet die Stufe nicht und den Drogenspiegel in Prozent gar nicht.
  Jetzt bleibt die Kachel leer und blendet sich mit den leeren Kacheln aus,
  bis das Spiel eine Stufe sendet.
- **Biometrie:** Eine leichte Verletzung (Stufe 3) blieb nach dem Tod stehen.
  Tod und Neustart im Spiel löschen jetzt alle Verletzungen.

## v5.8.0 - 2026-11-29

> VerseKit liest jetzt die lokale Telemetrie des Spiels, nur auf eurem PC.
> Daraus entstehen ein Dashboard mit über 120 Werten, eine Biometrie-Karte,
> ein Overlay mit Reitern, Warnungen und ein Kontoverlauf. Das Stream Deck
> bekommt frei wählbare Farben und größere Schrift. Dazu mehrere Fehler
> behoben, darunter eine Gesundheit, die Verletzungen löschte.

### Neu

- **Spieltelemetrie:** VerseKit liest die Telemetrie, die das Spiel auf eurem
  PC schreibt. Nichts wird hochgeladen. Einschalten unter Spiel › Spiel
  „Spieltelemetrie lesen“ (ab Werk an); das setzt eine Benutzervariable,
  danach den RSI Launcher einmal neu starten. Läuft auf LIVE 4.10.3.
- **Telemetrie-Dashboard:** Auf der Übersicht zeigt VerseKit über 120 Werte
  als Kacheln. Presets sind Reiter, die Kacheln sind kompakt und färben sich
  nach Stand. Das Preset folgt eurem Sitz: im Schiff „Flug“, zu Fuß „FPS“.
  Kacheln ohne Wert blendet VerseKit aus, etwa Schilde und Quantum auf LIVE
  4.10.3, weil das Spiel sie dort nicht sendet.
- **Reiter „Anpassen“:** Auf der Übersicht schaltet ihr Kacheln ein und aus
  und holt Ausgeblendetes zurück.
- **Biometrie-Karte:** Eine Figur nach Spielvorlage zeigt verletzte
  Körperteile nach Behandlungsstufe: T1 rot, T2 orange, T3 gelb. Eine Leiste
  zeigt Gesundheit, Temperatur, Puls, Sauerstoff und Rauschstufe. Die Karte
  lässt sich in der Größe ziehen. Wunsch von Lord Cyberus [KRT].
- **Overlay mit Reitern:** Blaupausen, Aufträge, Dashboard, Logs und
  Sonstiges. Jeder Reiter lässt sich herausziehen und rastet ein wie das
  Overlay. Im Fahrzeug zeigt ein Kompass die Richtung, ab Werk aus. Wunsch von
  Lord Cyberus [KRT] und J00ker.
- **Auftrags-Countdown:** Nach einem Auftrag zeigt VerseKit, wann ihr ihn
  wieder annehmen könnt. Wunsch von Lord Cyberus [KRT].
- **Overlay-Warnungen:** Bei Hunger, Durst und Gesundheit meldet sich das
  Overlay.
- **Helm-Erinnerung:** Ist der Helm länger als 60 Sekunden ab, zeigt das
  Overlay eine Zeile. Zeit und Ton sind einstellbar. Wunsch von Explosivo-GT
  [KRT].
- **Flugbuch:** „Nur besuchte Orte“ zeigt eine Zeile je Station. „Zerstört
  durch“ nennt den Namen; ein Klick darauf öffnet die Handle-Suche. Wunsch von
  J00ker.
- **Finanzen:** Der Kontoverlauf nennt den Grund jeder Buchung, dazu kommt der
  Gewinn je Sitzung.
- **Hangar:** „Zuletzt geflogen“ sowie Flugzeit, Starts, Landungen und
  Höchsttempo je Schiff.

### Verbessert

- **Stream Deck, Farben:** Die Farben sind frei wählbar: bunt, eine Farbe für
  alle oder je Taste. Dafür bringt das Plugin die Profil-Ausgabe 4 mit; die
  Stream-Deck-Software fragt einmal je Gerät „Profil installieren?“, bei
  mehreren Geräten nacheinander. Eigene Änderungen am alten Profil wandern
  nicht mit; es bleibt, bis ihr es löscht. Wunsch von LeerosTavanic [KRT].
- **Stream Deck, Schrift:** Größer auf Tasten und Reglern. Gemeldet von
  SirHinkebein [KRT].
- **Stream Deck, Seiten und Regler:** Die Seite folgt eurem Sitz, die Regler
  zeigen Werte, Tasten färben sich nach Stand. Neu ist die Seite „Telemetrie“
  über Info.
- **Farbschemata:** Alle Schemata haben ein eigenes Grün für „gut“.
- **Overlay-Dashboard:** Es wächst mit, rollt bei Bedarf und zeigt Namen
  ganz.

### Behoben

- **Gesundheit:** Bei einer Verletzung zeigte sie 100 % und löschte die
  Verletzung.
- **aUEC auf dem Stream Deck:** Regler und Taste zeigten nie den Kontostand.
- **Signatur-Modell:** Es zeigte den alten Fundort statt des gezogenen
  Rahmens. Gemeldet von Shanus86.
- **Frische Installation:** Bei laufendem Spiel wartete die Statistik bis
  Spielende und konnte einfrieren. Ein zweiter Start meldet jetzt ein
  hängendes Fenster. Gemeldet von Chapnagarach [KRT].
- **Stream Deck:** Bei geschlossenem VerseKit kamen die Tasten einzeln über
  Minuten. Ein langsamer Seitenwechsel sperrte alle Seitentasten bis zum
  Neustart. Bei zwei Geräten bekam nur eines das neue Profil.

## v5.7.0 - 2026-11-28

> VerseKit steuert jetzt das Stream Deck: ein eigenes Plugin mit fertigen
> Profilen für jede Gerätegröße, eine neue Seite „Tasten & Stream Deck“ und
> ein Klick, der fehlende Tasten im Spiel einträgt. Dazu viele Fehler behoben,
> von Mein Lager über den Bauplan-Scan bis zur Einrichtung, und ein
> Datenordner auf einem zweiten Laufwerk bleibt, wo er ist.

### Neu

- **Stream-Deck-Plugin:** VerseKit bringt ein eigenes Plugin für die
  Elgato-Software mit, samt Profilen für jede Gerätegröße von Mini bis
  Stream Deck + XL.
  Die Tasten tragen Kurznamen und Symbole im Hausstil, Seitentasten sind
  magenta, Waffen, Schilde und andere Bereiche haben eigene Farben. Unter
  Tasten & Stream Deck richtet „Stream Deck einrichten“ alles mit einem Klick
  ein; nach einem VerseKit-Update zieht das Plugin selbst nach. Farben je
  Bereich als Idee von oGundalf.
- **Seite „Tasten & Stream Deck“:** Alle Tastenkürzel von VerseKit und alles
  zum Stream Deck stehen auf einer Seite, mit Schaltern für „Tasten anzeigen“
  (die Spieltaste klein unter jedem Symbol), „Regler kompakt“ und „Seite
  automatisch wechseln“.
- **Fehlende Tasten eintragen:** Hat eine Taste des Decks im Spiel keine
  Belegung, zeigt VerseKit das auf der Taste, in einer Leiste und in einem
  Zähler. „Fehlende Stream-Deck-Tasten eintragen“ belegt sie mit sicheren,
  freien Tasten, auf Wunsch auch gelöschte; die Datei von vorher lässt sich
  zurückholen. Joystick, Gamepad und Maus bleiben unberührt.
- **Regler (Stream Deck +):** Die Regler zeigen Namen oder, kompakt, ein
  großes Symbol, dazu einen Info-Regler mit Contested-Zeit, Schiff und Status.
  Die Texte der Regler stehen auch in der Elgato-Software auf Deutsch.
- **Seitenwechsel:** Verlasst ihr den Pilotensitz, springt das Deck auf die
  Seite „Zu Fuß“. Nach einem Emote springt es zurück (Tippen) oder bleibt
  (Halten). Wunsch von Autobrake, Tippen und Halten als Idee von vonCurryWurst.
- **Sicher drücken:** Gefährliche Tasten wie Auswerfen wollen gehalten werden;
  Tasten, die das Spiel nur beim Halten auslöst, hält das Deck so lange wie im
  Spiel. Das Deck funktioniert auch, wenn VerseKit gerade nicht läuft.
- **Profile zum Herunterladen:** Jedes Release trägt die Stream-Deck-Profile
  als ZIP mit Anleitung, dazu gibt es auf der Webseite eine eigene Seite
  „Stream Deck“ mit Einrichtung und häufigen Fragen.
- **scmdb.net:** Beim Verbinden meldet VerseKit alle Baupläne, die scmdb.net
  noch nicht kennt, beim ersten Mal den ganzen Bestand. Wunsch von MindBurnt.

### Verbessert

- **Dogfight auf MK.2, Neo und Mini:** „Ziel sperren“ liegt jetzt vorn,
  „Raketen +“ dahinter. Dazu Helm und „Bergbau/Bergung M“ an den richtigen
  Plätzen und klarere Texte. Gemeldet von vonCurryWurst.
- **Mein Hangar › Hangar Extension:** Unter „Oder eine Datei einlesen“
  öffnet je ein Knopf die Hangar Extension für Firefox, Chrome und Edge.
- **Mein Lager › Lager-Scans:** Liest ein Scan nichts, sagt VerseKit jetzt den
  Grund (Spiel nicht vorn, Zeiger außerhalb, keine Texterkennung, keine Karte
  am Zeiger). Bei Windows-Skalierung wie 150 % am 4K-Bildschirm trifft der
  Scan die richtige Stelle. Gemeldet von SirHinkebein.
- **Beta-Update:** Lädt eine neue Beta noch hoch, fragt ein Klick auf das
  Update erneut nach, statt euch zum Herunterladen von Hand zu schicken.
- **Webseite:** Alle Bilder zeigen den Stand von 5.7.0, dazu ein Bild zum
  Stream Deck.
- **Bauplan-Scan:** Fragt seltener nach, etwa bei Armbrüsten wie der
  Nighthunter.
- **Ladeanzeigen:** Sicherung schreiben und einspielen zeigt einen Balken
  „n von m Dateien“; Assistent, Start des RSI Launchers, Übersichtskacheln und
  Profilbilder zeigen, dass sie laden. Jeder Balken nennt Bildschirmlesern,
  was er zählt.

### Behoben

- **Baupläne doppelt in der Übersetzung:** Derselbe Bauplan unter zwei
  übersetzten Namen, etwa bei Bergbaulasern, steht wieder einmal da.
- **Datenordner auf einem zweiten Laufwerk:** War das Laufwerk beim Start
  noch nicht bereit, wechselte VerseKit auf einen anderen Ordner und wirkte
  leer. Jetzt wartet es kurz und sagt, welches Laufwerk fehlt. Ein Umzug des
  Datenordners nimmt auch die Kanal-Ordner mit, und „Jetzt neu starten“
  startet das ganze Programm samt Overlay neu.
- **Mein Lager:** Schiffskomponenten standen doppelt da, etwa „MegaFlux“ und
  „Mil/3/B MegaFlux“; vorhandene Doppel werden zusammengeführt. Gescannte Orte
  wie „QV Logistics Station“ nimmt es auch von Hand an. Gemeldet von Lord
  Cyberus [KRT].
- **Fehlerton beim Tippen:** Holte das Overlay-Kürzel das Hauptfenster zurück,
  piepte Windows bei jedem Buchstaben. Gemeldet von Horthy [KRT].
- **Einrichtung:** Verweigerte Windows die Verknüpfungen oder den Eintrag unter
  „Apps & Features“, brach sie ab. Jetzt installiert sie weiter und sagt, was
  fehlt. Gemeldet von Keendary [KRT].
- **Fracht:** MOLE mit 32 SCU Fracht und 96 SCU Erz getrennt, 890 Jump mit 388
  SCU, Retaliator und Aurora Mk II mit Frachtmodulen.
- **Nach Spielende und Patch:** Die Bauplan-Liste wartete nach dem Spiel fünf
  Minuten, „Neu einsetzen“ neben dem Overlay bis zu zwei, und nach einem Patch
  wartete das Einlesen, solange der Shader-Lauf des Spiels lief.
- **Französisch:** Die Veil hatte Größe 2.

## v5.6.4 - 2026-11-26

> Eine Fehlerbehebung für alle, die ihren Hangar aus Opera GX oder einem
> ähnlichen Browser an VerseKit senden.

### Behoben

- **Hangar-Kopplung in Opera GX (Fehler 405):** „An VerseKit senden“ endete
  in manchen Browsern mit Fehler 405, und keine Schiffe kamen an. Der Browser
  fragt vorher nach, ob er senden darf; VerseKit beantwortet diese Frage
  jetzt und nimmt die Schiffe an. Unter Mein Hangar nennt eine abgelehnte
  Anfrage jetzt auch, wie der Browser gesendet hat. Gemeldet von pr3d4t0r16.

## v5.6.3 - 2026-11-26

> Eine Verkaufsroute für viele Waren, drei neue Tastenkürzel fürs Overlay und
> ein Overlay, das bei Aufträgen mitwächst. Dazu ein Hänger in Mein Lager
> behoben und ein schnellerer Start der Finanzen.

### Neu

- **Verkaufsroute für viele Waren:** Unter Handel › Kaufen & Verkaufen zeigt die neue
  Ansicht „Route“, wie ihr alle gewählten Waren über wenige Stationen am
  besten loswerdet: welche Station zuerst, was wo, mit Strecke und Erlös. Ist
  eine Station voll oder habt ihr schon verkauft, rechnet ein Klick den Rest
  neu. Wunsch von ottpossum.
- **Drei neue Tastenkürzel:** „Mining-Scanner an/aus“, „Overlay leeren“ und
  „Signatur anlernen“ stehen unter Einstellungen › Overlay bei den anderen
  Kürzeln. Sie tun dasselbe wie das Auge, der Radiergummi und der Anlernknopf
  in der Leiste des Overlays; die Statuszeile sagt, was passiert ist. Ohne
  eure Taste bleiben sie aus.

### Verbessert

- **Aufträge im Overlay ohne Scrollen:** Laufende Aufträge stehen kürzer da.
  Aufträge, deren Baupläne ihr schon alle habt, stehen in einer Zeile; ein
  Klick zeigt ihre Ziele. Das Overlay wächst mit, bis zum Bildschirmrand,
  statt dass ihr es hochziehen müsst.
- **Finanzen starten schneller:** VerseKit merkt sich die Belohnungen der
  Aufträge in einer Datei im Datenordner. Ab dem zweiten Öffnen ist die Seite
  sofort da statt nach einigen Sekunden.

### Behoben

- **Mein Lager hing beim Bestätigen eines Scans:** Wer im Reiter „Lager-Scans“
  eine Rückfrage beantwortete, sah das Fenster hängen. Jetzt wird erst
  gebucht und dann die Rückfrage entfernt; schlägt die Buchung fehl, bleibt
  die Frage stehen. Lange Ortsnamen brechen nur noch zwischen Wörtern um.
- **Overlay leer nach einem Treiber-Update:** Verliert Windows die Grafik,
  startet das Overlay neu, bis zu dreimal, statt leer zu bleiben.
- **Keine Titelleiste mehr am Overlay:** Das Overlay trägt den Rahmen von
  Windows gar nicht mehr, auch nicht für einen Augenblick.

## v5.6.2 - 2026-11-25

> Eine Fehlerbehebung für alle, die VerseKit mit dem Stream Deck oder einem
> anderen Tastenprogramm bedienen.

### Behoben

- **Titelleiste am Overlay:** Wer Anti-AFK oder ein anderes Kürzel über das
  Stream Deck auslöste, sah kurz eine Windows-Titelleiste über dem Overlay.
  Das Overlay lässt den Rahmen jetzt auch beim Wechsel des aktiven Fensters
  unsichtbar.

## v5.6.1 - 2026-11-25

> „Lohnt sich der Stein?“ erscheint jetzt auch im Spiel, und ihr wählt, welche
> Laser feuern. Dazu ein besserer Raffinerie-Scan, Tasten nach eurer
> Tastaturlage und überall eine Anzeige, wenn VerseKit gerade arbeitet.

### Neu

- **Tastenkürzel für Anti-AFK:** Anti-AFK lässt sich jetzt mit einer Taste ein-
  und ausschalten, auch im laufenden Spiel, wie mit dem Klick auf den Knopf in
  der Leiste des Overlays. Die Taste stellt ihr unter Einstellungen › Overlay
  neben den anderen Kürzeln ein; ohne eure Taste bleibt das Kürzel aus. Die
  Statuszeile sagt „Anti-AFK: an“ oder „aus“. Wunsch von daheque16.
- **Update-Stufe „Betatester“:** Unter Info › Update & Über bekommt ihr mit
  einem persönlichen Beta-Code unfertige Funktionen vor allen anderen. Die
  Beta-Dateien liegen verschlüsselt auf GitHub, ohne passenden Code wird nichts
  angeboten.

### Verbessert

- **Lohnt sich der Stein?: welche Laser feuern:** In der Karte unter Bergbau ›
  Ausrüstung hat jeder Laser des Schiffs ein Häkchen. Wer allein oder zu zweit
  fliegt, lässt nur die besetzten an; VerseKit merkt sich das je Schiff. Die
  Zeile nennt die Laser und die Leistung statt „Gas“: „alle 3 Laser, je 65 %“,
  „Helix II auf 90 %“ oder „mehr Laser nötig (mit Helix II allein)“.
- **Anzeige, wenn VerseKit arbeitet:** Wo ihr etwas angestoßen habt, steht
  jetzt, dass es läuft. Bei der Übersetzung „aus dem Spiel“ zeigt die Karte,
  dass sie aufs Spielende wartet, was sie lädt und wie weit der Katalog ist.
  Ebenso beim Bestand einlesen, im Lager der Einheit, beim Absenden eines
  Fehlerberichts und bei der Suche nach dem Spielordner.
- **Bank:** Der Knopf „Im Basetool“ in den Anträgen öffnet nur noch Adressen
  des Basetools.

### Behoben

- **Mauszeiger an der Info-Leiste:** Wer im Spiel weit nach oben schaute, sah
  den Mauszeiger an der Info-Leiste, und sie fing Blick und Klicks ab. Sie
  reicht jetzt wie das Overlay alles durch, solange das Spiel den Zeiger
  versteckt, auch bei offenem Schloss (Einstellungen › Overlay).
- **Lohnt sich der Stein? im Spiel:** Die Zeile unter der Signatur kam nicht,
  weil die Signatur nach dem Scan verschwindet. VerseKit sucht das Scan-Feld
  jetzt bis drei Minuten nach der letzten Signatur und zeigt die Zeile, solange
  das Feld zu sehen ist.
- **Ausprobieren mit Tausenderpunkt:** „150.000“ wurde als 150 kg gelesen.
- **Raffinerie-Scan:** Bei manchen Bildschirmen schnitt VerseKit die
  Materialnamen links ab. Zeilen wie Tungsten fehlten dann, und eine Ausbeute
  von 98 konnte als 90 erscheinen. Lesen die Durchgänge eine 0 und eine 8 an
  derselben Stelle, fragt VerseKit jetzt nach, statt zu raten.
- **Steuerung nach Tastaturlage:** Die Seite Steuerung zeigte Tasten nach
  US-Tastatur (auf deutscher Tastatur Y statt Z), und Neubelegen nahm das
  Zeichen statt der Taste. Gemeldet von SirHinkebein [KRT].

## v5.6.0 - 2026-11-23

> Neue Seite „Finanzen“ mit aUEC-Konto und Kontoauszug, ein Lager-Scan für
> Mein Lager und ein Reiter „Signatur“ im Bergbau. Dazu „Lohnt sich der
> Stein?“, eine neu gegliederte Ausstattung, Einzahlungen bei der Kartellbank
> und eine Pinnadel auf jeder Seite.

### Neu

- **Finanzen als aUEC-Konto:** Unter Handel › Finanzen führt VerseKit euer
  aUEC-Konto mit Kontostand und einem Kontoauszug mit Uhrzeit. Ihr könnt jeden
  Eintrag korrigieren; Schiffsverkäufe stehen mit dem vollen Betrag darin.
  Aufträge zählen mit ihrer Summe: feste Beträge ohne Zusatz, aus scmdb
  geschätzte mit „ca.“, Quests ohne Bauplan ebenso. Aufträge, bei denen ihr
  vorher einzahlt (etwa „Goods for the Getting“), stehen als Ausgabe mit dem
  Zusatz „Einsatz (Buy-in)“. Aktuell haben 83 von 102 Aufträgen einen Betrag.
- **Lager-Scan:** Unter Mein Lager › Lager-Scan liest VerseKit die Karten am
  Lager-Terminal: Erzzeile, Ziffern und Namen von Bauplänen, Komponenten,
  Rüstungen und FPS-Waffen. Was sicher gelesen ist, bucht ihr in Mein Lager
  ein; was unsicher ist, fragt nach.
- **Bergbau › Signatur:** Die eigenen Ziffern haben einen eigenen Reiter
  „Signatur“. Ziffern klappen auf, die Bilder stehen als Kärtchen da, und
  „Doppelte entfernen“ räumt gleiche Bilder weg. Verdächtige Ziffern stehen
  gelb vorn. Unbrauchbare Muster lehnt VerseKit schon beim Anlernen ab. Eigene
  Ziffern löscht ihr einzeln, „Bild verwerfen“ geht immer.
- **Bergbau › Lohnt sich der Stein?:** Nach dem Scan zeigt VerseKit, ob sich
  der Stein aufbrechen lässt, welches Gas passt und was er wert ist, mit der
  Ausrüstung aus eurem Mein Hangar. Die Zeilen erscheinen auch im Overlay.
  Wunsch von Shockwaffel.
- **Fehlende Spielnamen:** Auf der Seite „Spiel“ steht eine Liste der Namen,
  die im Spiel fehlen: 105 Lücken, 7 davon hat VerseKit selbst gebildet, die
  übrigen bleiben bewusst leer.
- **Kartellbank: Einzahlung beantragen:** Unter Kartellbank beantragt ihr eine
  Einzahlung. Wird ein Antrag abgelehnt, steht bei „Meine Anträge“
  „abgelehnt“ und „Grund: …“.
- **Token bei UEX holen:** Unter Einstellungen › UEX öffnet der Knopf „Token
  bei UEX holen“ direkt „Meine Apps“.
- **Neue Antworten in der FAQ:** Die FAQ auf der Webseite hat eine
  Tastentabelle, drei neue Fragen, den UEX-Token mit Bild und die
  Signatur-Ziffern mit Bild.

### Verbessert

- **Mein Hangar › Ausstattung neu gegliedert:** Die Ausstattung hat Bereiche
  und Blöcke je Teil, die Herkunft steht als Schild daneben, und das Raster
  passt für alle Größen. Mischt ein Platz Herkünfte, steht „gemischt“. Feste
  Erzbehälter brauchen nur eine Zeile, der Bergbau ist immer grün.
- **Bergbau › Raffinerien:** Die Stufen der Raffinerien stammen jetzt aus den
  Spieldaten von 4.10.3, etwa Ferron hoch und Kazen niedrig.
- **Signatur: „Nächstes Bild“ mit Spiel vorn:** Die Taste nimmt nur auf, wenn
  Star Citizen vorn ist, und nie ein Bild doppelt. Öffnet ihr das Overlay ohne
  Werte, springt es zum Reiter „Signatur“.
- **Einstellungen › Overlay:** Alle Tastenkürzel stehen in einer Karte, auch
  F8 und Umschalt+F8 für den Lager-Scan.
- **Pinnadel auf jeder Seite:** Finanzen, Kartellbank, Update & Über, die
  Orga-Seiten und Signatur lassen sich an die Startseite heften. Die
  Orga-Karten zeigen keine rohen Schlüssel mehr.
- **Bauplan-Liste › Scans:** Das Bild der Rückfrage ist größer und wächst, wenn
  ihr mit der Maus darüberfahrt. „SO Helix“ fragt nicht mehr nach, wenn drei
  Lesungen gleich sind.
- **Raffinerie-Scan:** Der Hinweis steht oben mittig und nicht mehr im Foto.
  VerseKit gleicht ab, statt anzuhängen, und ein fertiger Auftrag steht
  nicht mehr doppelt in Overlay und Seite.
- **Danke-Seite:** Bushwick4711 ist richtig geschrieben.

### Behoben

- **Signatur las Tempo und Abstand:** Die Signatur verwechselte Zahlen mit
  Tempo, Abstand oder Ringzahlen. Jetzt gehört zu jeder Zahl ein Ortszeichen.
  Gemerkte Bilder zählen richtig („Gemerktes Bild 1 von 3“), und Verwerfen
  geht immer. Gemeldet von Horthy.
- **Klick auf „Signatur“ im Bergbau:** Der Reiter zeigte nur „Kommt mit dem
  Bau dieser Seite“. Jetzt öffnet er die Seite.
- **Übersicht fror ein:** Die Finanzen-Karte las bei jedem Aufruf neu und hielt
  das Fenster bis zu neun Sekunden an. Jetzt merkt sich VerseKit das Gelesene,
  die Übersicht öffnet in etwa einer Viertelsekunde und das Hauptfenster
  bleibt bedienbar.
- **Sprachpaket-Vorsilbe „[CIV.S2.C]“:** Namen mit dieser Vorsilbe wurden
  nicht erkannt, 103 Baupläne blieben ohne Zuordnung. Jetzt werden sie
  zugeordnet. Gemeldet von ottpossum.
- **Raffinerie: Auftrag doppelt:** Derselbe fertige Auftrag stand zweimal in
  der Liste (122 und 230 cSCU), und als Zustand blieb „abholen“. Jetzt steht
  er einmal mit dem richtigen Stand da.
- **Update-Suche: kurzer Serveraussetzer:** Antwortete der Update-Server
  einmal nicht rechtzeitig (etwa HTTP 504), stand das als Fehler zum Melden
  da. Jetzt ist es nur ein Hinweis, die nächste Suche holt es nach.

## v5.5.0 - 2026-11-21

> Baupläne erfasst ihr jetzt direkt am Crafting-Terminal: Maus drauf, F10.
> Dazu ein eigener Ton je Scan-Ergebnis, Standardtasten auf den F-Tasten,
> Sicherungen je Kanal und von selbst, und „Geänderte Spielwerte“ vergleicht
> selbst zwei gespeicherte Stände.

### Neu

- **Eigener Ton je Scan-Ergebnis:** Bauplan-Scan, Raffinerie-Scan und
  Spielbild-Taste klingen jetzt je nach Ergebnis anders: ein leises Klicken
  beim Drücken, dann „Erfasst“, „Schon da“, „Rückfrage“ oder „Nichts erkannt /
  Fehler“. Unter Einstellungen › Overlay › Töne hört ihr jeden Ton mit seinem
  Namen an. Die Zeile „Star Citizen ist nicht im Vordergrund“ verschwindet von
  selbst, sobald das Spiel wieder vorne ist.
- **Flugbuch: Feinschliff:** Lange Zeilen im Zeitstrahl brechen jetzt um,
  statt abgeschnitten zu werden, in jeder Schriftgröße und in beiden Sprachen;
  der Zeitstrahl bleibt dabei flüssig. Das Flugbuch lässt sich wie die anderen
  Seiten an die Startseite heften. Die Wörter sind schärfer: „Erhaltene
  Baupläne“ und „Todesfälle (vermutet)“ stehen an der Kennzahl und am Schalter
  gleich. „Eigene Sprünge“ zählt nur die Sprünge eurer eigenen Schiffe.
- **Sicherung mit user.cfg und Charakter-Vorlagen, je Kanal:** Eine Sicherung
  nimmt jetzt von jedem installierten Kanal (LIVE, PTU) die Steuerung, die
  Spiel-Einstellungen, die user.cfg und die Charakter-Vorlagen mit. Beim
  Einspielen kommen Profile und Vorlagen auf das erste Ja zurück, die aktive
  Belegung, die Spiel-Einstellungen und die user.cfg erst auf ein zweites. Was
  ersetzt wird, bekommt vorher eine Kopie, eure Sprachzeilen in der user.cfg
  bleiben. Ältere Sicherungen spielt ihr wie bisher ein.
- **Vorschau vor dem Einspielen:** Vor der Rückfrage seht ihr, wie viele
  Dateien ersetzt werden, neu dazukommen oder gleich bleiben, für die Ablage
  und je Kanal. Auf Wunsch zeigt die Liste jede geänderte Datei.
- **Automatische Sicherungen:** VerseKit sichert beim ersten Start des Tages
  und nach jedem Spielende von selbst. Auf der Seite „Sichern & Zurücksetzen“
  schaltet ihr beides einzeln ab und stellt ein, wie viele Sicherungen bleiben
  (1 bis 50, voreingestellt 10). Die neueste bleibt immer. Ein Knopf öffnet den
  Ordner der automatischen Sicherungen zum Einspielen.
- **Grafik und Blickwinkel je Installation:** Sind LIVE und PTU installiert,
  wählt ihr oben auf den Seiten „Grafik“ und „Blickwinkel“, welche
  Installation ihr seht und ändert. Geschrieben wird nur bei geschlossenem
  Spiel, mit einer Sicherung der Datei daneben. Der Renderer gilt weiter für
  die zuletzt gestartete Fassung.
- **Auflösung und Sichtfeld ins Spiel schreiben:** Auf der Seite „Blickwinkel“
  tragt ihr Breite, Höhe und das Sichtfeld wie im Spielmenü ein. VerseKit
  rechnet es in den gespeicherten senkrechten Wert um, legt vorher eine
  Sicherung der Einstellungsdatei an und schreibt nie bei laufendem Spiel.
  „Neutralen Wert einsetzen“ trägt den Winkel ein, der zu eurem Bildschirm
  passt.
- **Fenster je Startprogramm:** Jedes Startprogramm öffnet auf Wunsch
  minimiert, maximiert oder ganz ohne Fenster. Das gilt unter Windows für
  Programme, die den Fensterwunsch ihres Starts beachten, die meisten tun das.
- **Sprachen umbenennen:** In der Übersetzungsliste gebt ihr jeder Sprache
  einen eigenen Namen, etwa „Deutsch (Crew)“. Leer lassen bringt den üblichen
  Namen zurück. Geschrieben wird dadurch nichts ins Spiel.
- **Statistik als Bericht:** Neben dem Speichern als Datei gibt es die
  Statistik als eine HTML-Seite zum Lesen, Drucken oder Weitergeben, mit
  Zahlen, Wärmekarte und Sitzungen. Sie enthält keinen Spielernamen und lädt
  nichts aus dem Netz.
- **Bauplan erfassen am Crafting-Terminal:** Fehlt ein Bauplan in eurer Liste,
  legt am Crafting-Terminal die Maus auf ihn, bis sein Name daneben steht,
  und drückt F10. VerseKit liest den Namen, vergleicht ihn mit der
  Bauplan-Liste und trägt ihn als erhalten ein. Kurz mitten im Bild steht
  „Bauplan erfasst“, „Schon erfasst“ oder „Kein Bauplan erkannt“, dazu ein
  Ton. Was nicht sicher gelesen ist, wird nicht eingetragen: Im Reiter „Scans“
  der Bauplan-Liste steht dann eine Rückfrage als Tabellenzeile, mit Uhrzeit,
  dem gelesenen Text und einem Bild vom Namen, und ihr wählt, welcher es war;
  „Alle verwerfen“ räumt sie weg. Der Reiter zeigt, wie viele Rückfragen offen
  sind. Darunter stehen die letzten Scans mit Ergebnis und Uhrzeit; ein Klick
  sucht den Bauplan in der Liste. Die Taste steht unter Einstellungen ›
  Overlay. Nur unter Windows. Danke an Luftwerft und Choopa für die Tipps.
- **Nutzung zählt die gewählte Übersetzung:** Die tägliche Meldung nennt jetzt
  auch, welche Übersetzung für LIVE gewählt ist, nur als Quelle (etwa „Dymerz
  Deutsch“), nie eine eigene Adresse. So sehe ich, welche Übersetzungen
  gebraucht werden. Abschalten wie bisher unter Einstellungen.
- **Neue Standardtasten auf den F-Tasten:** Zu Fuß sind die F-Tasten im Spiel
  frei, darum liegen die Tastenkürzel für neue Nutzer jetzt dort: Overlay
  Alt+F12, Raffinerie-Scan F9, Bauplan-Scan F10, Handle-Suche Alt+F8,
  Spielbild Alt+F10, Hauptfenster Alt+F11. Wer VerseKit schon nutzt, behält
  seine bisherigen Tasten; ändern lassen sie sich unter Einstellungen ›
  Overlay.
- **Meldung im Spiel nach dem Raffinerie-Scan:** Nach dem Lesen am
  Raffinerie-Terminal per Tastenkombination steht kurz mitten im Bild, was
  dabei herauskam: „Raffinerie erfasst“ mit der Zahl der Materialien, „Schon
  erfasst“, wenn der Auftrag schon in der Liste stand, „Unsicher“ mit der Zahl
  der Werte, die ihr prüfen solltet, oder „Kein Raffinerie-Auftrag erkannt“,
  dazu ein kurzer Ton. Während des Lesens steht „Raffinerie wird gelesen …“.
  Mein Lager öffnet sich danach mit dem Gelesenen, nur wenn etwas gelesen
  wurde.
- **Meldung im Spiel nach dem Spielbild:** Die Taste für das Spielbild sagt
  mitten im Bild „Spielbild aufgenommen“ oder warum es nicht ging.
- **Einstellungen auf andere Kanäle kopieren:** Auf der Seite „Spiel“ übernehmt
  ihr Grafik, Steuerung und eure user.cfg von einem Kanal in einen anderen,
  etwa von LIVE ins PTU. Ihr wählt Quelle und Ziel, kreuzt an, was mitgehen
  soll, und bestätigt eine Rückfrage. Was im Ziel ersetzt wird, bekommt vorher
  eine Sicherung daneben, und die Sprachzeilen des Ziels bleiben. Das geht nur
  bei geschlossenem Spiel, danach seht ihr, was kopiert wurde.
- **Routen: Ziel wählen:** Nach dem Start gibt es ein Feld „Wohin soll es
  gehen?“. Mit Ziel zeigt VerseKit die Fahrten direkt von A nach B, dazu Wege
  mit Zwischenstopp, sobald es welche gibt (ab zwei Fahrten). Ein Knopf tauscht
  Start und Ziel. Ohne Ziel bleibt alles wie bisher. Wunsch von oGundalf.
- **Eigener Patch-Vergleich:** Auf der Seite „Geänderte Spielwerte“ vergleicht
  VerseKit zwei Spielstände selbst. Nach jedem Patch speichert es den Stand im
  Hintergrund, je Kanal die letzten vier, zusammen höchstens 64 MB. Ihr wählt
  zwei Stände und seht, was sich geändert hat. Jede Zeile nennt, in wie vielen
  Einträgen die Änderung vorkommt, mit bis zu drei Beispielen. Ein Filter
  zeigt nur eine Art der Änderung: Wert, Text, Form, Neu oder Weg.
- **Kennzahlen und Ruf-Skalen:** Je Bereich steht, wie viele Einträge alt und
  neu da sind und wie viele neu hinzukamen, wegfielen oder sich änderten.
  Neu aufgebaute Ruf-Skalen stehen daneben.
- **Karte „Lücken“:** Sie zeigt, wo VerseKit nach dem Patch etwas nicht mehr
  findet oder nicht mehr lesen kann. Die Lücken stehen in drei Klassen: bricht,
  sieht anders aus, neu oder geändert.
- **Texte werden nur gezählt:** Der Vergleich zählt geänderte Texte auf
  Englisch und Deutsch, zeigt sie aber nicht an.
- **Testkanäle:** Ihre Vergleiche bleiben lokal, werden nicht exportiert und
  sind im Streamer-Modus verborgen.
- **Eigener UEX-Token (freiwillig):** Unter Einstellungen → Allgemein → Abrufe bei
  UEX könnt ihr euren eigenen Token von uexcorp.space eintragen (Meine Apps →
  Anwendung anlegen → Bearer-Token kopieren). Dann fragt VerseKit Preise, Shops
  und Schiffe unter eurem Namen ab. Der Token bleibt im Geheimnisspeicher
  eures Rechners und wird nie angezeigt. Lehnt UEX ihn ab, sagt die Einstellung
  Bescheid und alles läuft ohne Token weiter. Ohne Token ändert sich nichts.
- **Alle Sprachen von Luftwerft, auch neue von selbst:** VerseKit liest die
  Sprachliste des SC Launch Configurator (Ammax, Choopa) und zeigt jede dort
  genannte Sprache unter „Übersetzung“, für LIVE und PTU. Neu dabei:
  Português (Brasil). Kommt bei Luftwerft eine Sprache dazu, erscheint sie ohne
  neue Version von VerseKit. Fällt eine gewählte Sprache aus der Liste, bleibt
  sie gewählt und die Seite weist darauf hin. Ohne Netz gelten die bekannten
  Sprachen. Die beiden Portugiesisch-Quellen von Luftwerft heißen jetzt PT und
  BR, die von Dymerz BR.

### Verbessert

- **Routen lassen sich vorlesen:** Jede Route steht als Karte da. Oben eine
  Zeile mit Gewinn, Startgeld, Strecke und Zahl der Fahrten, darunter eine
  kleine Tabelle mit einer Zeile je Station (Ort, Kaufen, Menge, Verkaufen,
  Gewinn dieses Abschnitts). Auch bei „Direkt“ steht jetzt der Gewinn. Die
  Knopfgruppen haben Überschriften, die Knöpfe heißen „2 Fahrten“ statt „2
  Stationen“. Einheiten wie SCU und Gm und der Vorrat sind beim Überfahren
  erklärt, und alte Preise warnen mit „Veraltet“.
- **Ruf ohne bekannte Menge wird jetzt angezeigt:** Gibt ein Auftrag Ruf, aber
  die Spieldaten nennen die Menge nicht, steht der Ruf trotzdem in der
  Auftragsliste und im Auftragstext, mit dem Zusatz „Menge unbekannt“. Er
  fällt nicht mehr stillschweigend weg. Wo die Menge in den Spieldaten an
  anderer Stelle steht, liest VerseKit sie dort.
- **Danke-Seite:** Der Eintrag zum SC Launch Configurator dankt jetzt auch für
  die Tipps beim Bau des Bauplan-Scans und bei der Verbesserung des
  Raffinerie-Scans.
- **Zusammengelegte Materialien und Schiffstypen im Basetool:** Legt das
  Basetool zwei Einträge zusammen, zieht VerseKit mit. Eure Lagerzeile bekommt
  den neuen Namen und steht mit einer vorhandenen Zeile desselben Postens
  zusammen; verknüpfte Schiffe bleiben verknüpft. Es entsteht keine zweite
  Zeile und kein zweites Schiff.
- **Materialien, die das Basetool nicht mehr führt:** Lässt sich ein Material
  dort nicht mehr einbuchen, schickt VerseKit den Zugang nicht immer wieder,
  sondern sagt es an der Zeile. Ausbuchen und Umlagern gehen weiter.
- **Fortschritt beim Katalog-Aufbau:** Nach einem Patch baut VerseKit den
  Bauplan-Katalog aus den Spieldaten neu auf, und das dauert einige Minuten.
  Jetzt seht ihr dabei, dass es arbeitet: Balken, Prozent, „Schritt 4 von 9“
  mit dem Namen des Schritts und die Zeit. Das steht in der Fußleiste des
  Hauptfensters, in der Bauplan-Liste und im Overlay beim Start. Wartet
  VerseKit nur auf das Spielende, sagt es das und zeigt keinen Balken. Ist
  der Katalog fertig, steht kurz da, wie viele Baupläne er hat; scheitert der
  Aufbau, steht das ebenfalls da. Gemeldet von moRy [KRT]
- **Raffinerien als Reiter im Bergbau:** Die Tabelle der Raffinerien ist jetzt
  ein Reiter der Seite „Bergbau“, wie „Was ich farmen muss“ in der
  Herstellung. Ihr schaltet oben zwischen „Bergbau“ und „Raffinerien“ um, die
  Seite merkt sich den Reiter. „Alle Raffinerien vergleichen“ unter einem Erz
  öffnet den Reiter, angeheftete Kacheln und eine gewählte Startseite führen
  dorthin wie bisher.
- **Raffinerie-Scan erkennt verlesene Materialnamen:** Liest die
  Texterkennung im Namen eine Ziffer statt eines Buchstabens oder „rn“ statt
  „m“ („C0RUNDURN“, „lR0N“), vergleicht VerseKit ein zweites Mal mit diesen
  Verwechslungen ausgeglichen. Übernommen wird nur ein Material, das danach
  höchstens 15 % abweicht und klar vor dem nächsten liegt; sonst lässt
  VerseKit die Zeile weg, statt zu raten.

### Behoben

- **Kurzzeichen in allen Übersetzungen:** Kannte VerseKit ein Wort der
  Beschreibung nicht (etwa „Grootte“ auf Niederländisch), fehlte im Kurzzeichen
  ein Teil, aus „(Ind/1/B)“ wurde „(Ind/-/B)“. Gegenstände, deren Name in der
  Übersetzung fehlt (bei Dymerz etwa Radare), bekamen gar keins. Jetzt füllt
  das englische Original jede Lücke. Geprüft mit Deutsch, Englisch,
  Niederländisch, Französisch, Italienisch, Portugiesisch, Spanisch, Türkisch
  und Bayrisch.
- **Übersetzung, Testkanäle:** Folgt PTU der Übersetzung von LIVE, steht jetzt
  da, warum Sprache und Quelle dort grau sind. Gibt es die Übersetzung von LIVE
  für den Testkanal nicht, sagt die Karte das, statt still bei der alten
  Sprache zu bleiben.
- **Hinweiskästen schnitten Text ab:** Lange Hinweise, etwa „Gut zu wissen“
  auf der Seite Übersetzung, brechen jetzt um.
- **Raffinerie-Scan las nur den Ort:** War die Schrift der Spaltenköpfe klein
  oder verlesen, fand VerseKit die Tabelle nicht und las nur „Levski“. Jetzt
  erkennt es die Tabelle auch an verstümmelten Köpfen. Danke an J00ker für die
  Meldung mit Bild.
- **Mein Hangar: Meldungen verschwanden:** Nach dem ersten Einlesen klappte
  der Bereich „Hinzufügen“ zu, und mit ihm verschwanden die Meldungen, auch
  Fehler wie „nicht gespeichert“. Jetzt stehen sie immer über der Liste, der
  Bereich bleibt, wie ihr ihn lasst, und „Entfernen“ sagt, was entfernt wurde.
- **Farm-Kachel der Übersicht zählte zu wenig:** Sie rechnete nur mit den
  Gegenständen aus „Herstellen“, die Seite „Was farmen“ auch mit den Teilen
  auf „bauen“ der Schiffe im Hangar und auf der Wunschliste. Jetzt zeigen
  beide dasselbe.
- **Flugbuch: die zuletzt gespielte Sitzung fehlte:** Nach Spielende zeigte
  das Flugbuch die letzte Sitzung erst, wenn die Seite „Aufträge“ einmal
  offen war. Jetzt liest es beim Öffnen und beim Aktualisieren selbst die
  Protokolle nach, auch die aktuelle `Game.log`.
- **Anti-AFK meldete fälschlich „Administrator“:** Kam ein Tastendruck nicht
  sofort zurück, schaltete Anti-AFK ab und riet, VerseKit als Administrator
  zu starten, auch wenn das Spiel gar nicht so lief. Jetzt bekommt der
  Tastendruck eine zweite Chance, und Anti-AFK läuft weiter, wenn Windows die
  Eingabe gesehen hat. Den Administrator-Hinweis gibt es nur noch, wenn das
  Spiel wirklich als Administrator läuft; sonst sagt eine eigene Meldung, dass
  der Tastendruck nicht ankam. Der Grund steht im Fehlerbericht.
- **Lager hing an einer alten Material-Kennung:** Kannte das Basetool ein
  Material nach einer Zusammenlegung nicht mehr unter seiner alten Kennung,
  lehnte es die Buchung bei jedem Abgleich ab. Jetzt fragt VerseKit nach und
  bucht auf das neue Material, sobald das Basetool es zuordnet.
- **„Wird geschrieben …“ blieb hängen:** Lief das Spiel noch oder war es
  gerade erst geschlossen, hielt VerseKit die Sprachdatei des Spiels gesperrt,
  während es im Hintergrund auf die Spieldaten wartete. „Namen ins Spiel
  schreiben“ und „Neu einsetzen“ warteten dann minutenlang oder bis zum
  Neustart. Jetzt bleibt die Sprachdatei frei, solange gewartet wird. Hält
  doch einmal etwas zu lange fest, nennt der Fehlerbericht, welcher Teil von
  VerseKit es ist und seit wann.
- **Pieptöne in Serie:** Wurden mit einem Spiel-Update viele Teile auf einmal
  herstellbar, piepte das Overlay für jedes einzeln. Jetzt gibt es einen Ton
  für alle zusammen, und laut nur, wenn ein Teil von der Merkliste dabei ist
  (Gemeldet von Horthy).
- **„Neu herstellbar“ ohne Spiel-Update:** Baute VerseKit den Katalog für
  dieselbe Spielversion neu, meldete es manche Teile als neu herstellbar,
  obwohl sich im Spiel nichts geändert hatte. Jetzt meldet es nur nach einem
  echten Spiel-Update.
- **Raffinerie-Werte im Fehlerbericht:** Konnte VerseKit nicht alle neun
  Verarbeitungsmethoden aus den Spieldaten lesen, stand das mehrmals
  hintereinander im Fehlerbericht. Jetzt steht es dort einmal, zusammen mit
  der Zeile, die nicht zu lesen war. Die Bergbau-Seite rechnet in dem Fall wie
  bisher mit ihrer eigenen Tabelle (Gemeldet von Horthy).
- **PTU zog bei „Wie LIVE“ nicht mit:** Hattet ihr den Schalter „Wie LIVE“
  nie selbst umgelegt, stand er zwar auf an, aber nur, solange PTU und LIVE
  dieselbe Übersetzung hatten. Stellte ihr LIVE um, etwa auf Englisch, blieb
  das PTU auf der alten Sprache stehen. Jetzt merkt sich VerseKit vor dem
  Umstellen, welche Kanäle mitgehen, und das PTU zieht nach.
- **Basetool: „Zugriff verweigert“ beim Anmeldeschlüssel:** Lasen oder
  schrieben Overlay und Hauptfenster den gespeicherten Schlüssel im selben
  Augenblick, konnte Windows einem der beiden den Zugriff verweigern, und die
  Verbindung meldete einen Fehler. Jetzt schreibt jedes Fenster über eine
  eigene Zwischendatei und versucht es kurz noch einmal, solange das andere
  die Datei gerade hält.
- **Kurzzeichen wie „(Mil/3/B)“ in jeder Spielsprache:** VerseKit las Größe,
  Güte und Klasse nur aus deutschen und englischen Beschreibungen. Auf
  Französisch und in anderen Sprachen fehlten die Kurzzeichen hinter den
  Namen. Jetzt versteht es auch die französischen Angaben, und wo eine Sprache
  unbekannt ist, nimmt es das Kurzzeichen aus dem englischen Original des
  Spiels. Auf Englisch bekamen viele Waffen die Größe ihres Magazins oder
  ihrer Batterie, etwa „(Bal/45/-)“; jetzt steht dort wie im Deutschen nur
  „(Bal)“.

## v5.4.2 - 2026-11-18

> Nachbesserung zu 5.4.1: Eigene Schiffsnamen bekommen im Hangar ihr
> Namensfeld zurück, Schiffe landen nicht mehr doppelt im Basetool, und
> „Fehler melden“ zählt nur noch echte Fehler.

### Behoben

- **Eigene Schiffsnamen, Feld fehlte im Hangar:** Bei Schiffen mit eigenem
  Namen stand in „Mein Hangar“ statt des Namensfelds „In der Sprachdatei
  nicht gefunden“. VerseKit hatte sich den Werksnamen nicht mehr gemerkt,
  nachdem die Übersetzung neu geladen wurde, und hielt den eigenen Namen für
  den Werksnamen. Jetzt holt es den Werksnamen in so einem Fall aus den
  Spieldaten und merkt ihn sich wieder. Eure Namen bleiben, im Spiel und in
  VerseKit.
- **Schiffe im Basetool doppelt:** Kam der Hersteller eines Schiffs erst
  später dazu, etwa durch einen Import, legte der Abgleich das Schiff im
  Basetool ein zweites Mal an. Jetzt behält jedes Schiff seine Kennung, und
  es bleibt bei dem einen Eintrag.
- **„Fehler melden“ zählte Fehler, die keine waren:** Wartete die
  Update-Prüfung auf die Stundengrenze von GitHub, zählte jede Wartezeit als
  Fehler, und der Knopf zeigte etwa „(10)“. Warten ist jetzt ein Hinweis,
  kein Fehler. Gemeldet von Morkhan

## v5.4.1 - 2026-11-16

> Nachbesserung zu 5.4.0: Das Overlay startet sofort, auch wenn ihr das
> Spiel direkt nach dem Update startet. Dazu zählen gleichnamige Aufträge
> jetzt einzeln.

### Behoben

- **Overlay blieb bei „Starte …“:** 5.4 baut den Bauplan-Katalog nach dem
  Update einmal neu und liest dafür die Spieldaten, aber nie, während das
  Spiel läuft. Lief das Spiel schon, wartete das Overlay auf diesen Neubau
  und blieb leer, bis das Spiel wieder geschlossen war. Jetzt nimmt es sofort
  den letzten Katalog, und der Neubau folgt, wenn das Spiel zu ist. Dasselbe
  gilt für die Seiten, die den Katalog beim Öffnen holen.
- **Zwei Aufträge mit gleichem Namen:** Das Spiel lässt denselben Auftrag
  zweimal laufen, etwa einmal angenommen und einmal geteilt. Die Leiste im
  Overlay zählte beide als einen, und scheiterte einer, verschwand auch der
  andere. Jetzt steht so ein Auftrag einmal in der Leiste mit „2×“ davor, der
  Kopf zählt beide, und ein Ende trifft nur seinen eigenen Auftrag. Das
  Auftragsprotokoll und die Statistik führen beide.

## v5.4.0 - 2026-11-16

> VerseKit verbindet sich mit dem Panel eurer Orga und zeigt deren Lager,
> Baupläne und Aufträge neben euren eigenen. Dazu kommt das Flugbuch, und
> überall heißt es jetzt VerseKit, auch bei Programmdatei und Datenordner. Kommt ihr von 4.12, startet VerseKit nach dem Update einmal
> über die Verknüpfung im Startmenü oder auf dem Desktop.

### Neu

- **Flugbuch:** Neue Seite unter „Statistiken“. Das Flugbuch zeichnet für
  jede Sitzung auf, was in welcher Reihenfolge passiert ist: Spielstart und
  -ende, Ortswechsel, gewählte Ziele, eigene Quantensprünge, Serverwechsel,
  Verbindungsabbrüche, Verletzungen und Tode, dazu eure Aufträge und die
  Baupläne, die sie gebracht haben. Ihr wählt eine Sitzung, schaltet
  Ereignisarten ein und aus und sucht im Zeitstrahl. Tode sind vermutet: das
  Spiel schreibt dafür keine eigene Zeile, VerseKit erkennt sie am Körper, der
  zurückbleibt. Ein Sprung zählt nur, wenn er mit eurem Schiff geschah; fliegt
  ihr als Passagier mit, fehlt er. Das Flugbuch bleibt auf eurem Rechner und
  sendet nichts. Wollt ihr einen Flug weitergeben, exportiert ihr ihn selbst
  als Text oder JSON (Zwischenablage oder Datei, mit Vorschau). Der Export
  enthält nur Zeit (UTC), Art, Ortsnamen, Schiffsklasse, Auftragstitel,
  Ergebnis und Bauplannamen, nie Shard, Handle oder Nummern.
- **Geplante Teile in der Herstellung:** Unter den Fabrikator-Aufträgen steht
  eine zugeklappte Karte „Vorgemerkt“ mit allem, was ihr einplant: dem
  Merkzettel und den Teilen der Schiffe im Hangar und auf der Wunschliste, je
  Herkunft gruppiert. Den Merkzettel ändert ihr gleich dort (weniger, mehr,
  streichen, mit Rückgängig); die Schiffsteile gehören dem Hangar und sind nur
  zu lesen, ein Link führt dorthin. Darunter steht, was an Material noch
  fehlt, und ein Knopf zu „Was ich farmen muss“. In der Liste zeigt jedes
  Teil, wie oft ihr es schon eingeplant habt („◆ 3×“, mit Anteil der Schiffe
  im Hover), der Schalter „Geplant“ zeigt nur diese Teile, und im Teil steht
  die Zeile „Geplant“ zum Ändern der Stückzahl. Ob die Karte offen oder zu
  ist, merkt sich VerseKit. (Wunsch von Aeternitas26)
- **Orga verbinden:** Unter Einstellungen › Orga verbinden verbindet sich
  VerseKit über den offenen Orga-Standard (versekit-org v1) mit dem Panel
  eurer Orga. Adresse eintragen, Code im Browser der Orga bestätigen und
  selbst wählen, welche Rechte VerseKit bekommt; Verbindung prüfen und
  trennen. Ohne Verbindung bleibt alles davon unsichtbar.
- **Daten eurer Orga in VerseKit:** Unter Einstellungen › Orga verbinden
  schaltet ihr je Orga und Bereich ein (ab Werk aus), was VerseKit zeigen
  soll: den Bestand, die Baupläne und die Aufträge der Orga, soweit ihr im
  Panel das Recht gegeben habt. Der Bestand steht auf der neuen Seite
  „Orga-Lager“ (Suche, Filter, Summe je Ware) und neben euren Rohstoffen in
  Herstellung und „Was ich farmen muss“; eure Zahlen ändert er nie. In der
  Bauplan-Liste zeigt ein Abzeichen, wie viele Mitglieder einen Bauplan haben
  (mit Filter und den Namen in der geöffneten Zeile), die Herstellung sagt es
  bei einem fehlenden Bauplan. Die neue Seite „Orga-Aufträge“ zeigt die
  Aufträge mit Fortschritt und bucht auf Wunsch eine Lieferung, höchstens
  einmal, auch wenn ihr nach einem Netzfehler noch einmal klickt. Das Teilen
  geht nie von selbst: „Bestand teilen“ und „Meine Baupläne teilen“ zeigen
  vorher in einer Karte, was hinausgeht und was nicht (Preise, gestohlene
  Ware, Namen, die VerseKit nicht sicher kennt, Startbaupläne), und die Orga
  ersetzt damit, was sie von euch hat. „Teilen beenden“ löscht es dort. Die
  Daten der Orga bleiben nur im Arbeitsspeicher, mit `VERSEKIT_NO_NET` fragt
  VerseKit keine Orga an (nur ein Testserver auf dem eigenen Rechner).
- **Für Orgas:** eine Beschreibung des Standards zum Einbauen ins eigene
  Panel, ein fertiger Orga-Server zum Selbsthosten (eigene Versionsreihe ab
  1.0.0, mit Verwaltung für die Orga-Leitung) und das Prüfwerkzeug
  versekit-orgcheck.
- **Eigener Patch-Vergleich (Grundlage):** VerseKit hält nach jedem Neubau der
  Spieldaten den Stand seiner Listen fest (Baupläne, Aufträge, Rezepte,
  Gegenstände, Schiffe, Teile, Ruf), bis zu vier je Spielkanal und zusammen
  höchstens 64 MB, nur auf eurem Rechner. Nach dem nächsten Patch vergleicht es
  den neuen Stand mit dem davor und legt die Änderungen unter „Geänderte
  Spielwerte“ ab, in der Form, die die Seite schon kennt: je Wert alt und neu.
  Eine Änderung, die viele Einträge gleich trifft, steht als eine Zeile mit
  Zähler. Der erste Stand legt nur die Grundlage, den Vergleich zeigt erst der
  nächste Patch. Die Stände kommen nicht in die Sicherung, nicht in
  Fehlerberichte und nicht in Exporte. Eine eigene Ansicht mit Kennzahlen und
  Warnungen folgt.

### Verbessert

- **Mein Lager, Tastatur:** Nach dem Erfassen springt der Cursor zurück in das
  erste Feld („Ware“, „Rohstoff“ oder „Gegenstand“). Tab geht von der Menge
  direkt zur Qualität; der Schalter SCU/cSCU kommt danach und bleibt mit der
  Maus erreichbar. Das X in den Feldern ist kein Halt der Tab-Taste mehr; ein
  Feld leert die Tastatur mit Strg+A und Entf.
- **Kaufen & Verkaufen, Menge rechnet:** Das Mengenfeld beim Verkauf rechnet
  wie Mein Lager: „4,5“ ist die Menge, „30+2“ wird ausgerechnet, „+8“ und
  „-2“ buchen auf die Menge, die in Mein Lager liegt. Mit Enter wird die
  Rechnung durch ihr Ergebnis ersetzt. Gilt für SCU, cSCU und Stück; bei
  Stück bleibt das Ergebnis ganzzahlig und die Seite sagt es.
- **Raffinerie-Scan liest sicherer:** VerseKit bringt jetzt die Ziffern der
  Terminalschrift mit. Neue Spieler müssen sie nicht erst selbst anlernen,
  damit die Strichnull 0 von der 8 getrennt wird; was ihr selbst anlernt,
  geht vor. Zellen, in denen die Erkennung gar keine Zahl fand (oft die
  Ausbeute), liest der Scan jetzt an ihrem Platz mit diesen Ziffern nach,
  statt sie leer zu lassen. An einem Prüfsatz von 35 Aufträgen, bei dem die
  Ziffern jeweils aus den anderen Aufträgen gelernt wurden, stimmen so 207
  statt 190 von 268 Zeilen ganz, bei den buchbaren Zeilen 126 statt 110 von
  147; falsch gelesene Felder gehen von 13 auf 10 zurück. Die Zahlen gelten
  für diesen Satz und die Schrift des Spiels, nicht für jeden Bildschirm.
- **Fundorte der Rohstoffe aus den Spieldaten:** Wo ein Rohstoff liegt, liest
  VerseKit jetzt aus den Spieldaten deiner Installation (Monde, Planeten und die
  Punkte der Asteroidenfelder), nicht mehr nur von scmdb.net. Farm- und
  Bergbau-Seite zeigen dieselben Orte. Die Farm-Seite sagt klein, woher sie
  stammen, und nennt Rohstoffe, für die kein Fundort bekannt ist, statt nichts
  zu zeigen. Bei den Lagrange-Punkten kennt das Spiel mehr Punkte als scmdb.net.
  Gelesen wird einmal nach jedem Patch im Hintergrund, bei geschlossenem Spiel;
  ohne Spieldaten bleibt scmdb.net die Quelle.
- **„Was ich farmen muss“ schlanker:** Die Karte „Vorgemerkt“ steht jetzt in
  der Herstellung; die Farm-Seite zeigt in ihrem Kopf, wie viele Teile geplant
  sind (dieselbe Zahl wie die Karte), und hat einen Knopf „Zur Herstellung“.
  Auch die Teile eurer Schiffe waren schon in der Summe, standen aber nicht in
  der Liste; jetzt ist beides dieselbe Rechnung.
- **Schneller zwischen verwandten Seiten:** Auf der Bauplan-Liste führt ein
  Knopf zum Fortschritt, dort einer zurück zur Liste. In der Herstellung führt
  die Karte „Vorgemerkt“ mit einem Knopf zur Farm-Seite.
- **Bauplan-Erkennung ohne eigene Seite:** Die Seite „Bauplan-Erkennung“ gibt
  es nicht mehr, und nichts von ihr geht verloren. Die Karte „Erkannte
  Meldung“ steht jetzt in Einstellungen › Allgemein unter den Karten zu Account
  und fremden Bauplänen. „Katalog auffrischen“ bleibt auf der Bauplan-Liste, und
  der Knopf „Erkennung in den Einstellungen“ führt von dort zu den Einstellungen.
  Eine angeheftete Karte oder Startseite, die auf die alte Seite zeigte, öffnet
  Einstellungen › Allgemein.
- **„Jetzt bauen“:** Das Feld neben „Bauen“ in der Herstellung heißt jetzt
  „Jetzt bauen“. Die Zahl darin gilt fürs Bauen und auch fürs Vormerken.
- **Qualität als Zahl eintippen:** In „Mein Hangar“ › Ausstattung & Warenkorb
  steht rechts neben jedem Qualitätsregler eines selbst gebauten Teils jetzt
  ein Eingabefeld. Tippt eine Zahl von 0 bis 1000 ein (zum Beispiel glatt 750)
  und bestätigt mit Enter oder wechselt das Feld; Regler und Zahl zeigen immer
  dasselbe. Etwas anderes als eine Zahl von 0 bis 1000 wird nicht übernommen
  und springt auf den alten Wert zurück, Escape verwirft die Eingabe. (Wunsch
  von Aeternitas26)
- **Region der Aufträge auch ohne scmdb:** Die Zeile „# Region“ in den
  Auftragsangaben kommt jetzt auch für Aufträge aus den Spieldaten, die kein
  Angebotsort festlegt (zum Beispiel die Wikelo-Aufträge). VerseKit liest dafür
  die Ortsabfragen der Aufträge und nennt die Systeme und Planeten, zu denen
  sie führen; die Zielorte stehen dadurch ebenfalls in der Region. Die Region
  steht auch ohne Internet da, scmdb.net ergänzt nur, was die Spieldaten nicht
  hergeben. Der Katalog baut sich nach dem Update einmal neu auf.
- **Überall VerseKit:** Die Programmdatei heißt jetzt `VerseKit.exe` (vorher
  `SC-BP-Watcher.exe`). Der Installer beendet beide, ersetzt die alte Datei und
  biegt den Start mit Windows auf die neue um. Der Datenordner unter
  „Dokumente“ heißt jetzt `VerseKit`; VerseKit benennt ihn nur um, wenn das
  sicher ist (gleiches Laufwerk, nicht in OneDrive, der neue Name ist frei, die
  Einstellungen sind lesbar), sonst bleibt er unter seinem alten Namen und
  VerseKit sagt es. Daten gehen dabei nie verloren. Nach dem Umzug findet
  Version 5.2 oder früher den Ordner nicht mehr. Der Name steht jetzt auch in
  Texten, Anleitungen und auf der Webseite überall in einem Wort, ohne
  Bindestrich; die Zeile „ehemals SC BP Watcher“ ist weg. Neue Sicherungen
  heißen `VerseKit-Sicherung-…`; ältere mit `Verse-Kit-Sicherung-…` erkennt
  und spielt VerseKit weiter ein und lässt sie, wie sie heißen.
- **Einmal neu einrichten:** Windows merkt sich den Pfad der Programmdatei.
  Habt ihr sie an die Taskleiste geheftet oder für sie eine Firewall-Regel,
  eine Ausnahme im Virenschutz oder einen Zugriffsschutz für Ordner angelegt,
  richtet das für `VerseKit.exe` einmal neu ein. SmartScreen kennt den neuen
  Dateinamen noch nicht und fragt unter Umständen einmal nach.
- **Umgebungsvariablen mit `VERSEKIT_`:** Variablen für eigene Tests beginnen
  jetzt mit `VERSEKIT_`, zum Beispiel `VERSEKIT_NO_NET`. Die alten Namen gelten
  weiter, solange der neue nicht gesetzt ist.
- **Deinstallation:** Sie nimmt eure Daten unter allen Namen mit, die VerseKit
  je hatte.

### Behoben

- **Mein Lager, Eingabe von Waren:** Die händische Erfassung kennt jetzt alle
  Waren des Katalogs, auch die ohne Ankaufpreis wie „Recycled Material
  Composite“ oder „Scrap“ (gemeldet von Horthy, Freilanze). Die Abkürzung
  „RMC“ findet die Ware über die Anfangsbuchstaben ihrer Wörter; das gilt für
  jedes Vorschlagsfeld, ab drei Buchstaben.
- **Bauplan-Liste blieb leer, wenn ein Kanalordner auf einen anderen
  zeigt:** Ist ein Kanalordner (zum Beispiel HOTFIX) eine Verknüpfung auf den
  Ordner eines anderen (LIVE), zählen beide jetzt als ein Kanal, LIVE zuerst.
  Dieselbe Spieldatei erkennt VerseKit auch, wenn der Pfad anders geschrieben
  ist (Groß- und Kleinschreibung, Schrägstriche); so springt der zuletzt
  gebaute Katalog ein, solange das Spiel läuft oder der Launcher patcht, und
  die Liste bleibt nicht leer. Wartet der Aufbau, steht dort jetzt, worauf
  (Spielende oder Launcher), und eure gesammelten Baupläne erscheinen mit
  Namen als „nicht im Katalog“. Der Auftragsmonitor sucht den Ordner mit der
  Game.log später noch einmal, wenn es beim Start keinen gibt. (Meldung von
  Kuehlwagen [KRT] und Katscheng)
- **Lager-Abgleich mit dem Basetool, Umzug eines Postens:** Das Basetool hält
  Änderungen zurück, in denen ein Posten auf 0 geht, ohne dass im selben Satz
  dieselbe Ware dazukommt. Bei einem Umzug an einen anderen Ort konnten
  Abgang und Zugang in verschiedenen Sätzen landen, und der Abgang blieb
  hängen. Alle Posten einer Ware gehen jetzt im selben Satz hinaus, ein Satz
  wird nur zwischen zwei Waren getrennt.
- **Raffinerie-Scan, Menge statt Ausbeute:** Liest ein Durchgang den Kopf der
  Spalte „Menge“ nicht, bekam die Ausbeute die Zahlen der Menge. Die Spalte
  wird jetzt aus den Köpfen der anderen Durchgänge ergänzt.
- **Kaufen & Verkaufen:** Das Mengenfeld beim Verkauf schneidet die Menge
  nicht mehr auf ganze SCU ab. „0,1“ zählt als ein Zehntel SCU, bei cSCU nach
  der Einstellung von Mein Lager als ein Hundertstel je cSCU. Stückware (zum
  Beispiel Saldynium) wird in Stück eingegeben, das Feld sagt „Stück“, und die
  Summe rechnet Preis je SCU mal Größe eines Stücks mal Stück. Ist die Größe
  eines Stücks nicht bekannt, steht die Menge in Stück da, Erlös und Summe
  fehlen, und die Seite sagt es.
- **Update-Prüfung:** Releases des Orga-Servers gelten nie als Update von
  VerseKit.
- **Auftragslog und Statistik › Aufträge:** Lange Titel von Aufträgen brechen
  in mehrere Zeilen um, statt mit „…“ abgeschnitten zu werden.
- **Mein Lager:** Das Schild „Verkauf“ ragt nicht mehr über den Rand, und lange
  Namen wie „Construction Materials“ stehen ganz da; wo der Platz dafür nicht
  reicht, zeigt die Liste die kompakte Ansicht.
- **Testkanäle mit Verschwiegenheitspflicht werden nicht mehr bearbeitet:**
  VerseKit erkennt, liest und beschreibt Testkanäle, deren Inhalte unter
  Verschwiegenheit stehen, nicht mehr; sie fehlen auch in den Listen und
  Auswahlfeldern. Was frühere Versionen dort geschrieben haben, nimmt
  VerseKit beim ersten Start einmal zurück: die Auftragsangaben, die ersetzte
  Textdatei (aus der Kopie, die VerseKit vor dem ersten Ersetzen angelegt
  hat), die Sprachzeile in der user.cfg und die eigenen Daten dieser Kanäle.
  PTU bleibt wie bisher.
- **Datenordner: Zeiger an allen Stellen gleich:** Wählt ihr einen anderen
  Datenordner, zieht ihn um oder benennt VerseKit ihn in „VerseKit“ um,
  schreibt VerseKit den Zeiger darauf überall dorthin, wo eine Version ihn
  sucht, auch für ältere Versionen. Startet ihr danach noch einmal eine
  ältere Version, findet sie eure Daten, statt einen leeren Ordner anzulegen.
- **Datenordner nicht gefunden:** Zeigt der Zeiger auf einen Ordner, den es
  nicht gibt (zum Beispiel eine getrennte Festplatte), legt VerseKit dort
  keinen leeren Ordner mehr an. Es sucht an den bekannten Orten nach Ordnern
  mit euren Daten: findet es genau einen, nimmt es ihn; sonst sagt es
  „Datenordner nicht gefunden“ und nennt, was es gefunden hat.
- **Warnung „Weniger Baupläne als sonst“ bleibt nach dem Update:** Die Marke
  für den höchsten Stand zieht mit, wenn der Zeiger an seinen neuen Ort
  umzieht.
- **Sicherung bei jedem Versionswechsel:** Läuft eine andere Version als beim
  letzten Start (auch eine ältere), legt VerseKit eine Sicherung an, bevor es
  etwas umbenennt oder verschiebt. Scheitert die Sicherung vor einem Update,
  sagt VerseKit es und fragt, ob trotzdem aktualisiert werden soll; ohne
  Antwort gibt es kein Update.

## v5.3.7 - 2026-11-16

> Nachbesserung zu 5.3.5: Auch das Overlay selbst bleibt unter Linux mit KDE
> jetzt an seinem Platz.

### Behoben

- **Overlay-Platz (Linux, KDE):** Nach dem Start stand das Overlay unter KDE
  nicht an der gewählten Ecke, sondern dort, wo KDE es hingesetzt hatte, und
  VerseKit merkte sich diesen Platz sogar. VerseKit stellt das Overlay jetzt
  sofort an seinen Platz zurück, wie seit 5.3.5 die Info-Leiste (Gemeldet von
  Rhino).

## v5.3.6 - 2026-11-16

> Nachbesserung zu 5.3.5: Ins Suchfeld der Info-Leiste könnt ihr jetzt auch
> unter Linux mit KDE tippen.

### Behoben

- **Suchfeld der Info-Leiste (Linux, KDE):** Das Suchfeld nahm unter KDE
  keine Eingabe an, weil KDE die Tastatur sofort wieder an das Spiel
  zurückgab. VerseKit bittet KDE jetzt, die Leiste zum Tippen zu aktivieren,
  und gibt die Aktivierung danach an das Spiel zurück (Gemeldet von
  rurudotorg).

## v5.3.5 - 2026-11-16

> Kleine Nachbesserung zu 5.3.4: Die Info-Leiste über dem Spiel bleibt dort,
> wo ihr sie hinzieht, auch unter Linux mit KDE.

### Behoben

- **Info-Leiste springt zurück (Linux, KDE):** KDE setzte die Leiste bei
  jeder Änderung ihrer Breite wieder in die Mitte, auf zwei Drittel der
  Bildschirmhöhe, mitten ins Blickfeld. VerseKit stellt sie jetzt sofort
  wieder dorthin, wo ihr sie hingezogen habt (Gemeldet von rurudotorg).
- **Info-Leiste auf Bildschirmen mit unterschiedlicher Skalierung
  (Windows):** Die Leiste kam beim Ziehen nur einen Teil des Weges weit. Ihre
  Position rechnet VerseKit jetzt mit der Skalierung des Bildschirms um, auf
  dem sie steht.

## v5.3.4 - 2026-11-14

> Kleine Nachbesserung zu 5.3.3: Mehrere Schiffe desselben Typs im Hangar
> werden einzeln gezählt, und VerseKit kommt mit kurz gesperrten Dateien und
> einem anfangs nicht lesbaren Game.log besser zurecht.

### Behoben

- **Mehrere gleiche Schiffe im Hangar:** Zwei Skylark (eine einzeln, eine im
  Paket der Centaurus) standen als eine Karte da. Die Karte zeigt jetzt „2×“
  und jedes Schiff mit Herkunft und Versicherung; ein neuer Import zählt die
  Schiffe neu, auch im Wechsel von JSON und CSV. Ausrüstung und Basetool
  bleiben je Typ. Die Hangardatei hat dafür ein neues Format, die alte Datei
  liegt vorher als `hangar.bak.json` daneben (Gemeldet von Aeternitas26).
- **Fehlende scmdb-Datei ist kein Fehler mehr:** Hat scmdb für einen neuen Stand
  noch keine Datei, steht das nur als Hinweis im Protokoll, solange der eigene
  Katalog aus der Data.p4k steht.
- **Overlay liest das laufende Game.log später erneut:** Scheitert das erste
  Einlesen beim Start, versucht der Watcher es alle 10 Sekunden wieder, statt
  ohne Shard und Aufträge weiterzulaufen.
- **Abgleich mit einer kurz gesperrten Datei:** Hält ein anderes Programm die
  Zieldatei kurz offen, wartet VerseKit bis zu 4 Sekunden mit wachsendem
  Abstand, bevor es einen Fehler meldet; die Datei geht nie verloren.

## v5.3.3 - 2026-11-14

> Sammelt eure Meldungen der letzten Tage und macht VerseKit fit für den
> nächsten großen Patch: Auftragsangaben kommen ganz aus euren eigenen
> Spieldaten, das Overlay verliert den Shard nicht mehr, und die Joystick-
> Reihenfolge lässt sich mit einem Klick berichtigen.

### Neu

- **Joystick-Reihenfolge berichtigen:** VerseKit merkt sich, welcher Stick
  welche Nummer hat, und meldet beim Start, wenn das Spiel sie vertauscht hat.
  Unter Steuerung zeigt eine Vorschau, welche Belegungen umziehen; ein Klick
  hängt sie wieder an den richtigen Stick. Vorher legt VerseKit eine
  Sicherung an, Rückgängig geht in derselben Sitzung. Bei laufendem Spiel
  ändert VerseKit nichts, baugleiche Sticks werden nie geraten.
- **Mining-Scanner unter Linux:** Unter Linux mit X11 (auch XWayland) liest
  der Mining-Scanner jetzt die Signatur; die Lesung steht im Overlay. Die
  Raffinerie liest unter Linux noch nicht mit.

### Verbessert

- **Ohne Basetool-Verbindung keine Basetool-Reste:** Ohne Verbindung zeigt
  VerseKit keine Basetool-Schalter und -Hinweise mehr: den Schalter
  „Kartellbank“ im Overlay, „Jetzt abgleichen“ im Menüfilter, die Ortspflicht
  in Mein Lager und die Zeile „Basetool“ in der Kachel „Dienste“. Gespeicherte
  Schalter bleiben unverändert.
- **Kontostände der Kartellbank im Overlay abschaltbar:** Das Overlay zeigte
  die Konten der Kartellbank immer. Jetzt gibt es dafür unter Overlay ›
  Anzeigen im Overlay › „Kartellbank“ einen eigenen Schalter, ab Werk aus.
  Die Zeile mit den offenen Anträgen, die Zeile der Warteschlange und die
  Meldung über neue Einträge darin bleiben davon unberührt. Wer die
  Kontostände im Overlay sehen will, schaltet sie dort wieder ein.
- **Bestand einlesen aus Lexicore:** Die Sicherung („Backup exportieren“)
  und die Datei `owned\LIVE.json` von Lexicore lassen sich jetzt einlesen.
  Baupläne, die VerseKit nicht kennt, kommen markiert mit hinein; wo die
  Sicherung ein Datum vermerkt hat, übernimmt VerseKit es.
- **Auftragsangaben auch ohne Internet:** Nach einem Patch bleiben die
  Auftragsangaben im Spieltext vollständig, auch ohne Internet: Ruf,
  Wartezeiten und Bedingungen richten sich nach dem Spielstand aus den
  Spieldaten statt nach UEX.
- **Spielordner aus dem RSI Launcher:** VerseKit erkennt die Installation,
  die der Launcher wirklich startet, auch nach einer Neuinstallation ohne
  Game.log. Weicht der eingestellte Spielordner ab, bietet VerseKit ihn mit
  einem Klick an; umgestellt wird nur, wenn noch keiner eingestellt ist.
- **Auftragsangaben aus den eigenen Spieldaten:** Auftragstitel der
  Auftraggeber, Regionen, Ränge und die Angaben zu Bauplan und Herstellung
  kommen jetzt aus der Data.p4k statt von scmdb. Gibt es einen Bauplan laut
  Spieldaten nur während des Auftrags statt beim Abschluss, steht „[BP]?“ am
  Titel.

### Behoben

- **Overlay verliert den Shard nicht mehr:** Zeigte das Overlay „Kein Shard“,
  obwohl das Spiel auf einem Shard lief, kam er erst mit dem nächsten Beitritt
  zurück. Jetzt holt VerseKit ihn aus dem laufenden Game.log nach: bei
  „Alles neu einlesen“, nach kurzem Aussetzen der Spielerkennung und wenn ein
  neues Game.log beginnt, das länger ist als das alte.
- **Hangar-Import, Shiv:** Die CSV der Hangar Extension kennt Grey’s Market
  jetzt: das Schiff heißt dort wie im JSON „Shiv“ statt „Grey's Shiv“, und
  ein Import im Wechsel trägt es nicht mehr aus und neu ein (Gemeldet von
  Aeternitas26).
- **Auftraggeber:** Ein Auftraggeber mit Platzhalter wird wie der Titel
  gefüllt; bleibt ein Platzhalter übrig oder fehlt der Text, steht kein
  Auftraggeber da statt des Rohtexts.
- **Schiffsfracht mit Gerätegitter:** Ein kleines Frachtgitter an einem
  Geräteplatz ließ die Frachtangabe eines Schiffs verschwinden. Jetzt zählt
  nur die Fracht der Frachträume, und die Angabe bleibt stehen.
- **Testkanäle wie PTU:** Die Auftragsangaben im Spieltext eines Testkanals
  kommen jetzt aus den Spieldaten dieses Kanals statt aus denen des
  Hauptkanals. Hat ein Kanal keine eigenen Daten, schreibt VerseKit dort keine
  Angaben und sagt es im Protokoll.
- **Tray-Menü:** Das Menü am Symbol im Infobereich nimmt seine Auswahl nur
  noch aus dem geöffneten Menü, nicht mehr aus Nachrichten anderer Programme.
- **Sprachen für eigene Textquellen:** Die Liste der Spielsprachen kommt aus
  den Spieldaten und nicht mehr aus einer festen Liste: mit Traditionell
  Chinesisch und Lateinamerikanischem Spanisch, ohne Polnisch und Türkisch,
  die es im Spiel seit 4.10.3 nicht mehr gibt.
- **Tankdüsen im Bestand:** Baupläne, die als „@Nozzle_…_Name“ im Bestand
  standen, bekommen beim Laden ihren Namen (z. B. „Marlin“); neu gefundene
  werden gleich unter dem Namen eingetragen.
- **Schiffsplätze (erkul):** Eine Schiffsvariante (z. B. Zeus Mk II MR)
  bekommt nicht mehr die Plätze einer anderen Variante derselben Familie
  (Zeus ES); gibt es für die Variante keine Daten, bleibt sie ohne.

- **Update ohne Fehlermeldungen:** Die Sicherung vor dem Update brach ab,
  wenn gerade der Katalog neu gebaut wurde („anderer Prozess hat einen Teil
  der Datei gesperrt“). Sie überspringt jetzt Sperrdateien und schreibt den
  Rest. Der erste Start nach dem Update meldet nicht mehr „Zugriff
  verweigert“, wenn die Setup-Datei noch kurz läuft; sie wird bei einem
  späteren Start entfernt. (Gemeldet von Karasimsek)
- **Absturz-Hinweis auch ohne Versionsdatei:** Konnte VerseKit bei einem
  Absturz die Versionsdatei nicht schreiben, kam beim nächsten Start kein
  Hinweis. Jetzt kommt er.
- **„Neu craftbar“ kam immer wieder:** Das Overlay meldete denselben Bauplan
  nach jedem Neustart erneut. Gemeldetes bleibt jetzt gemerkt.
- **Signatur-Scan pausierte trotz Spiel vorn:** Kurz eingeblendete Fenster
  wie Overlay, Tray oder eine Windows-Benachrichtigung halten den Scan nicht
  mehr an. (Gemeldet von MindBurnt)
- **Sicherung ohne Spieldaten-Caches:** Die zwei Caches der Spieldaten
  kommen nicht mehr in die Sicherung; VerseKit baut sie selbst neu.
- **Nicht beschreibbarer Datenordner:** Kann VerseKit die gelesenen
  Spieldaten nicht speichern, liest es die Data.p4k nicht mehr bei jeder
  Seite neu und meldet den Fehler einmal.
- **Kürzel einschalten:** Liegt die Standardtaste schon auf einem anderen
  Kürzel, springt der Schalter nicht mehr zurück; VerseKit nimmt eine freie
  Ausweichtaste.
- **Schiffsfracht mit Pods:** Prospector, Golem und MOLE zählen ihre Pods
  mit. Schiffe ohne Frachtangabe in den Spieldaten (135c, Nomad) zeigen
  keine Frachtzeile mehr statt „0 SCU“.
- **Kaputte Setup-Datei:** Ein beschädigter Installer öffnet beim Update
  kein Windows-Fehlerfenster mehr.
- **Herstellung „Name A bis Z“:** Die Liste sortierte dabei zuerst nach Größe
  und erst dann nach Name. Jetzt geht „Name A bis Z“ nur nach dem Namen; die
  bisherige Ordnung heißt „Größe, dann Name“ und bleibt der Standard.
  Gemeldet von Aeternitas26
- **Fabrikator-Zeile in der Herstellung:** „2 in Arbeit, 4 wartend, 10 im
  Verlauf“ las sich wie eigene Aufträge. Die Zeile sagt jetzt, was der
  Fabrikator höchstens fasst. Gemeldet von Aeternitas26
- **Was ich farmen muss:** Steht ein Material mehrmals da, nennt jede Zeile
  jetzt ihre Mindestqualität („ab Q 500“). Vorschlag von Aeternitas26

## v5.3.2 - 2026-11-13

> 5.3.1 brachte die Auftragsangaben nur zurück, wenn VerseKit seine Bauplan-Liste
> neu baute. Mit 5.3.2 geschieht das nach dem Update von selbst.

### Behoben

- **Auftragsangaben nach dem Update auf 5.3.1:** Wer die Bauplan-Liste schon
  nach dem Patch 4.10.3 gebaut hatte, behielt sie, und die Auftragstexte
  blieben ohne Angaben, auch mit „Neu einsetzen“. Jetzt baut VerseKit die
  Liste nach dem Update einmal neu, und die Angaben stehen ab dem nächsten
  Spielstart wieder an den Aufträgen. Gemeldet von Karasimsek

## v5.3.1 - 2026-11-13

> Seit dem Patch 4.10.3 fehlten in den Auftragstexten im Spiel die Angaben
> von VerseKit. Mit 5.3.1 sind sie wieder da, und die Bauplan-Liste folgt
> einem Patch ohne Neustart.

### Behoben

- **Bauplan-Liste nach einem Patch:** Lief VerseKit während eines Patches,
  blieb die Bauplan-Liste im Hauptfenster auf dem alten Stand, bis VerseKit
  neu gestartet wurde, und „neu im Spiel“ zeigte nichts. VerseKit las die
  Spieldaten außerdem schon, während der Launcher sie noch schrieb, und
  nannte den neuen Stand nach einem älteren Zweig der Spieldaten („4.10.0“
  statt „4.10.3“), sodass scmdb.net zu diesem Stand nichts fand. Jetzt
  wartet VerseKit mit dem Lesen, bis der Launcher fertig ist, die offene
  Liste übernimmt den neuen Katalog von selbst, und der Stand heißt wie im
  Launcher. Was VerseKit schon unter dem alten Namen als neu erkannt hatte,
  zählt jetzt zum richtigen Patch.
- **Orte an Aufträgen ohne Angaben von scmdb.net:** Kannte scmdb.net einen
  Auftrag nicht, stand bei „Annehmen in“ zum Beispiel „Nyx,
  ＠generic_locations_blank, Nyx I, Nyx II“: Das System stand als Ort in
  der Liste, und ein Ort, den das Spiel absichtlich ohne Namen lässt,
  erschien als roher Textschlüssel. Jetzt liest VerseKit das System aus
  den Spieldaten und stellt es voran („Nyx: Nyx I, Nyx II, Nyx III“), und
  Orte ohne Namen fallen weg.
- **Keine Angaben an Aufträgen nach dem Patch:** Fehlten die Angaben von
  scmdb.net zum Katalog, wie nach dem Patch auf 4.10.3, schrieb VerseKit an
  keinen einzigen Auftrag Baupläne, Ruf oder Wartezeit, auch nicht mit
  „Neu einsetzen“. Die Gegenstände bekamen ihre Angaben. Welche Zeilen der
  Spieltexte zu einem Auftrag gehören, kam allein von scmdb.net. Jetzt
  liest VerseKit das aus den Spieldaten, und die Auftragsangaben stehen
  auch ohne scmdb.net im Spiel. Gemeldet von Karasimsek
- **scmdb.net: „expected value at line 1 column 1“:** Fragte VerseKit bei
  scmdb.net eine Datei ab, die es dort nicht gibt, antwortete scmdb.net mit
  seiner Startseite statt mit einem „nicht gefunden“, und im Fehlerbericht
  stand diese unverständliche Meldung. Jetzt gilt eine solche Antwort als
  „Datei nicht da“, wie beim Spiegel von scmdb.net.
- **Schiffswerte beim Überfahren und Slots im Hangar stimmen wieder:** Die
  Constellation Mk IV Andromeda, die Constellation Mk IV Aquila und die
  Aurora Mk I zeigten Werte und Slots eines anderen Schiffs, die Andromeda
  die der Aegis Idris-M (1.326 SCU Fracht, 243 × 127 × 57,5 m, 110 m/s SCM).
  Die Suche über die Wortteile des Namens hielt die Idris für die Andromeda,
  weil `m` mit `Mk` beginnt und `idris` eine Abkürzung von `industries` ist.
  Jetzt braucht ein Treffer mindestens ein Wort, das der Name wirklich hat;
  die Endung `_GS` des Spiels stört nicht mehr, und bei zwei gleich guten
  Treffern gilt das Schiff ohne `_GS`.
- **Fracht und Preis im Fenster beim Überfahren:** Schiffe mit Frachtraum
  außerhalb der Frachtgitter (die Bergbau-Pods von Mole, Prospector und Golem,
  der Frachtbereich der 135c) zeigten eine zu niedrige Fracht, bei Prospector,
  Golem und 135c „0 SCU“; jetzt fehlt die Zeile. Eine Fracht, die nicht in die
  Box des Schiffs passt, fällt ebenfalls weg. Die C8R Pisces zeigt jetzt ihren
  Kaufpreis, auch wenn die Preisliste sie als „C8R Pisces Rescue“ führt.
- **Shader-Lauf nach einem Patch hält VerseKit nicht mehr auf:** Nach einem
  Patch startet der RSI Launcher einen Shader-Lauf des Spiels. VerseKit hielt
  ihn für ein laufendes Spiel, und Updates, das Einlesen der neuen Spieldaten
  und das Schreiben ins Spiel blieben liegen, bis der Lauf zu Ende war. Jetzt
  zählt nur das Spiel selbst; der Shader-Lauf und der Launcher halten nichts
  mehr auf.

## v5.3.0 - 2026-11-13

> Die Kartellbank kommt ins Programm, Raffinerie-Aufträge gleichen sich
> mit dem Basetool ab, und Waffen und Komponenten zeigen ihre Werte direkt
> im Spiel. Updates kommen jetzt auch an, wenn VerseKit nur mit dem Spiel
> läuft, und nach einem Patch holt VerseKit die neuen Spieldaten von selbst.

### Neu

- **Werte direkt im Spiel:** Schaust du dir im Terminal, im Frachtaufzug oder
  im Inventar eine Waffe oder Komponente an, stehen unter der Beschreibung
  jetzt ihre Werte ab Werk, damit du vor dem Kauf vergleichen kannst.
  Schiffswaffen zeigen DPS, Alpha, Feuerrate, Reichweite,
  Geschossgeschwindigkeit, Durchschlag, Streuung, Strom, EM, Munition und
  Haltbarkeit; Handwaffen Schaden, Reichweite und Magazin; Schilde
  Schild-HP, Regeneration, die Wartezeit nach Treffer und nach Ausfall,
  Widerstand und Absorption; Kühler ihre Kühlleistung und Kraftwerke ihre
  Leistung in Pips, beide dazu Strom, EM, IR, Haltbarkeit, Distortion und
  Widerstände;
  Quantenantriebe Geschwindigkeit, Treibstoff, Auflade- und Abkühlzeit;
  Raketen Schaden, Radius, Zielerfassung und Geschwindigkeit; Rüstungen
  Widerstände, Temperaturbereich und Strahlung. Die Werte kommen aus den
  Spieldaten deiner Installation. Bei herstellbaren Teilen stehen sie über
  den Bauplan-Angaben. Ein- und ausschalten unter
  Spiel-Einstellungen › Spiel › „Werte in den Beschreibungen“.
- **Schiffswerte beim Überfahren:** Fährst du in „Mein Hangar“ mit der Maus
  über einen Schiffsnamen, zeigt ein kleines Fenster die Grundwerte des
  Schiffs: SCM-Geschwindigkeit, Maße (Länge × Breite × Höhe), Fracht in SCU
  und den günstigsten Kaufpreis im Spiel. So vergleichst du zwei Schiffe,
  ohne hin und her zu klicken. Die Werte kommen aus den Spieldaten deiner
  Installation, der Preis aus den Händlerpreisen; was fehlt, wird
  weggelassen. Wunsch von MindBurnt [R/SC]
- **Kartellbank:** Die neue Seite „Kartellbank“ unter Handel zeigt deine
  Konten der Kartellbank aus dem Basetool mit Stand und dem Verlauf der
  letzten 30 Tage, auf Klick die letzten Buchungen und die
  Tagesstände eines Kontos. Einzahlungen, Auszahlungen und Überweisungen
  beantragst du direkt hier, offene Anträge korrigierst du oder ziehst sie
  zurück. Bankmitarbeiter sehen mit einem eigenen Schalter ihre
  Warteschlange; bearbeitet wird sie weiter im Basetool, jeder Eintrag
  führt mit einem Klick dorthin. Das Overlay zeigt die Kontostände, offene
  Anträge und die Warteschlange und meldet neue Einträge darin; ein Klick
  öffnet die Seite. Bankdaten bleiben nur im Speicher und werden nie auf
  der Festplatte abgelegt. Einschalten unter Einstellungen › „Verbindung &
  Abgleich“ › „Kartellbank anzeigen“.
- **Raffinerie-Aufträge mit dem Basetool abgleichen:** Raffinerie-Aufträge,
  die VerseKit am Terminal liest, legt es im Basetool an und hält dort die
  Endzeit aktuell. Aufträge, die du im Basetool anlegst, kommen als
  Zeitgeber zu VerseKit, und das Overlay meldet sie, wenn sie fertig sind.
  Buchst du die Ausbeute in Mein Lager, gilt der Auftrag im Basetool als
  abgeholt; die Ware selbst kommt wie bisher über den Lager-Abgleich hin,
  also nie doppelt. Einschalten unter Einstellungen › „Verbindung &
  Abgleich“ › „Raffinerieaufträge abgleichen“.
- **Schutzzone verlassen, Waffen frei:** Verlässt du eine Schutzzone, zeigt das
  Overlay in einem gelben Kasten „Schutzzone verlassen, Waffen frei“ und
  öffnet sich dafür kurz, auch wenn es eingeklappt ist oder nur als Streifen
  wartet. Betrittst du eine Schutzzone, steht dort „Schutzzone betreten,
  Kampf verboten“, ohne das Overlay zu öffnen. VerseKit liest dafür die
  Meldung, die das Spiel selbst einblendet, in jeder Spielsprache. Ein- und
  ausschalten unter Overlay › Anzeigen im Overlay › „Schutzzone-Hinweis“, ab
  Werk an.
- **Hauptfenster beim Start:** Startest du VerseKit selbst, öffnet sich jetzt
  das Hauptfenster. Bisher war ohne laufendes Spiel nichts zu sehen außer dem
  Symbol neben der Uhr. Beim Start mit dem System bleibt das Fenster zu. Ein-
  und ausschalten unter Einstellungen › Allgemein › „Hauptfenster beim Start
  öffnen“, ab Werk an, auch in der Einrichtung. Gemeldet von oGundalf
- **Info-Leiste auch ohne Spiel sichtbar:** Die schmale Leiste mit Server-Shard
  und Bildraten bleibt jetzt auch ohne laufendes Star Citizen auf dem
  Bildschirm, damit sie niemand übersieht. Wer sie ohne Spiel ausgeschaltet
  hat, behält seine Wahl. Ein- und ausschalten unter Einstellungen › Overlay ›
  Info-Leiste › „Auch ohne laufendes Spiel zeigen“.

### Verbessert

- **Hangar-Exporter direkt aus dem Chrome Web Store:** Die Knöpfe für Chrome
  und Edge öffnen jetzt den Eintrag im Chrome Web Store, Edge installiert von
  dort. Der Weg über das Entwicklerpaket entfällt.
- **Updates mit Herkunftsnachweis:** Jede neue Version bekommt beim Bau auf
  GitHub einen signierten Nachweis, dass sie genau aus diesem Projekt und
  diesem Release stammt. GitHub hebt ihn getrennt von den Download-Dateien
  auf, sodass ein ausgetauschter Download auffällt. VerseKit prüft den
  Nachweis nach jedem Update-Download selbst und schreibt das Ergebnis in den
  Fehlerbericht unter „Letzter Update-Versuch“. Ein Update hält das noch
  nicht auf, ältere Versionen haben keinen Nachweis. Wer eine Datei von Hand
  prüfen möchte, findet den Weg in der Sicherheitsseite (`SECURITY.md`).
- **Updates kommen auch an, wenn VerseKit nur mit dem Spiel läuft:**
  Während Star Citizen läuft, spielt VerseKit nie ein Update ein. Wer
  VerseKit nur zusammen mit dem Spiel startet und beendet, blieb deshalb auf
  einer alten Version. Unter Windows wird ein wartendes Update jetzt
  eingespielt, wenn du VerseKit beendest und das Spiel zu ist, ohne Fenster
  und ohne dass VerseKit danach wieder aufgeht. Meldet sich Windows gerade
  ab oder fährt herunter, lässt VerseKit das Update bis zum nächsten Mal
  liegen. Wartet ein Update einen Tag oder länger, steht im Overlay und im
  Hauptfenster deutlich, seit wann, mit dem Knopf „Jetzt aktualisieren“.
  Solange das Spiel läuft, ist der Knopf ausgegraut und sagt, warum.

### Behoben

- **Absturz beim Ziehen auf einen anderen Bildschirm:** Zog man das Fenster
  von einem Bildschirm auf den anderen, konnte VerseKit einfrieren und
  abstürzen, Hauptfenster und Overlay zugleich. Das geschah, wenn Windows
  die Grafikkarte kurz zurücksetzte. Jetzt startet VerseKit in diesem Fall
  nach einem kurzen Moment von selbst neu, statt abzustürzen. Gemeldet von
  Autobrake
- **Bauplan-Angaben an neuen Aufträgen nach einem Patch:** Nach einem Patch
  fehlten die Bauplan-Angaben an neuen Aufträgen im Spiel. VerseKit las die
  neuen Spieldaten nicht in jedem Fall von selbst ein, und ein neuer Katalog
  führte nicht dazu, dass die Angaben im Spiel neu geschrieben wurden. Jetzt
  liest VerseKit die neuen Spieldaten von selbst ein, sobald das Spiel nach
  dem Patch geschlossen ist, auch wenn nur das Overlay läuft und keine Seite
  offen ist, und schreibt die Angaben danach neu. Die Spieldaten liest
  VerseKit wie bisher nur bei geschlossenem Spiel, die neuen Angaben stehen
  also ab dem nächsten Spielstart. Gemeldet von Bushwick4712
- **Bergbau-Daten nach einem Patch:** Die Bergbau-Daten blieben nach einem
  Patch auf dem alten Stand, wenn VerseKit beim Patch nicht lief. Jetzt
  holt VerseKit die Daten zum neuen Spielstand von selbst, gleich beim
  Start und danach alle sechs Stunden, auch wenn keine Seite offen ist.
  Gemeldet von Bushwick4712
- **scmdb.net: „Anschluss belegt“, obwohl nichts anderes lief:** Unter
  Windows konnte der Anschluss der Verbindung nach dem Beenden von
  VerseKit belegt bleiben, und der nächste Start kam nicht an scmdb.net.
  Jetzt gibt VerseKit den Anschluss beim Beenden wirklich frei. Gemeldet
  von oGundalf
- **C-788 Cannon: Feuerrate und DPS unter der Beschreibung:** Dort standen
  40 Schuss pro Minute und 650 DPS. Die Spieldaten nennen für die Waffe 50
  Schuss pro Minute und zusätzlich eine Pause von 40 pro Minute, die bei
  einer Waffe mit nur einem Schuss in der Schleife nicht bremst. Jetzt
  stehen dort 50 Schuss pro Minute und 813 DPS, wie auf erkul.games. Alle
  anderen Schiffswaffen der Größe 4 bleiben, wie sie waren.
- **Schrotwaffen in der Herstellungs-Tabelle:** Die Tabelle eines
  herstellbaren Teils rechnete bei Schrotwaffen nur eine Kugel pro Schuss
  (bei der Salvation 60 DPS). Jetzt zählt sie alle Kugeln, wie die Werte
  unter der Beschreibung und wie erkul.games (480 DPS).
- **Tastenkombinationen: Meldungen mit kurzem Namen:** Wolltest du eine
  Tastenkombination wählen, die schon eine andere belegt, oder war eine
  doppelt belegt, nannte die Meldung die ganze Zeile der Einstellungen, zum
  Beispiel „Tastenkombination: Handle-Suche“. Jetzt steht nur der Name:
  „Handle-Suche“, „Spielbild“, „Hauptfenster“, „Raffinerie lesen“ oder
  „Overlay“.

## v5.2.10 - 2026-11-11

> Der Signatur-Scanner liest jetzt auch, wenn direkt hinter der Signatur ein
> heller Planet steht, und jedes Symbol im Overlay erklärt sich beim
> Darüberfahren.

### Behoben

- **Signatur-Scanner vor hellem Planeten:** In der Drake Golem steht die
  Signatur unter dem mittleren Cockpit-Bildschirm. Liegt dahinter ein heller
  Planet im Dunst, ist er genauso hell wie die Ziffern und reicht bis an ihre
  Unterkante. Die Suche hielt Ziffern und Planet für ein einziges, viel zu
  großes Feld und las nie eine Ziffer. Findet der Scanner nichts, sucht er
  jetzt ein zweites Mal und lässt dabei hellen Grund aus. Was er bisher
  gelesen hat, liest er genau wie vorher. Gemeldet von oGundalf

### Verbessert

- **Hinweise an allen Symbolen im Overlay:** Fährst du mit dem Zeiger auf
  ein Symbol, steht jetzt überall ein kurzer Hinweis daneben, auch bei den
  Symbolen vor den Meldungen (grünes Häkchen, blauer Kreis, goldener
  Stern), bei den Lampen des Executive Hangars, bei offenen Zielen eines
  Auftrags und am Griff zum Vergrößern. Die Hinweise der Leiste standen
  schon da; neu ist, dass der Hinweis am Griff und am Server nicht mehr am
  Fensterrand abgeschnitten wird. Der Hinweis sucht sich außerdem den Platz
  über, unter oder neben dem Symbol, bleibt ganz auf dem Bildschirm des
  Overlays (auch am Rand, in der Ecke und mit mehreren Monitoren) und
  verdeckt das Symbol nie. In den FAQ erklärt ein neuer Eintrag
  „Was bedeuten die Symbole im Overlay?“ alle Symbole mit Bild. Angeregt
  von [KRT]Parsul

## v5.2.9 - 2026-11-10

> Die Einrichtung kommt jetzt auch bei einem Spiel weiter, das noch nie
> gestartet wurde und deshalb noch keine Game.log hat.

### Behoben

- **Einrichtung ohne Game.log:** Wer Star Citizen frisch installiert und
  noch nie gestartet hat, kam im Schritt „Star Citizen finden“ nicht weiter,
  weil dort eine Game.log verlangt wurde. Jetzt gilt der Ordner als
  gefunden, sobald das Spiel darin installiert ist (an der Data.p4k oder an
  Bin64/StarCitizen.exe erkannt). Der Ordner darüber und der Ordner des
  RSI Launchers genügen weiter. Fehlt die Game.log noch, sagt die
  Einrichtung das und VerseKit wartet ruhig, bis das Spiel sie beim ersten
  Start anlegt. Gemeldet von Blackd0g84

### Verbessert

- **Spielsuche auf allen festen Laufwerken:** Die automatische Suche schaut
  jetzt auf jedem festen Laufwerk an den üblichen Stellen nach (zum Beispiel
  `G:\StarCitizen`), nicht mehr nur in den Programmordnern von C: bis H:.
  Netzlaufwerke und Wechseldatenträger lässt sie aus.

## v5.2.8 - 2026-11-10

> Die Auftragsangaben kommen nach dem Update jetzt von selbst ins Spiel, Shops
> zeigt alle Ladenwaren bis zum Wasser, und „Fehler melden“ leuchtet nur noch
> bei echten Fehlern.

### Verbessert

- **Shops zeigt alle Ladenwaren:** auch Getränke, Essen, Medizin, Kleidung,
  Lackierungen und Einrichtung, mit Laden und Preis (zum Beispiel Vestal
  Water bei Ellroy's in New Babbage). Der erweiterte Katalog kommt nach dem
  Update von selbst, ohne dass du die Seite öffnen musst.

### Behoben

- **Auftragsangaben nach dem Update:** VerseKit baut den veralteten Katalog
  jetzt von selbst kurz nach dem Start neu (bei laufendem Spiel nach dem
  Spielende) und trägt danach die Auftragsangaben selbst in die Spieltexte
  ein. Die Seite Baupläne muss dafür nicht mehr geöffnet werden.
- **„Neu einsetzen“** meldet nicht mehr „Auftragsangaben eingetragen“,
  solange die Spieldaten noch neu gelesen werden; die Meldung sagt dann,
  dass die Angaben nachkommen.
- **„Fehler melden“ leuchtete ohne Fehler:** Abweichungen zwischen deinen
  Spieldaten und scmdb.net stehen im Fehlerbericht jetzt als Hinweis.
- **Verkäufe am Warenterminal ohne passende Kistenliste** füllen nicht mehr
  das Fehlerprotokoll. Sie erscheinen jetzt als „angefragt“ statt zu fehlen,
  alte Logs werden dafür einmal neu gelesen. Gemeldet von LOGGAN89
- **Fehlerbericht:** schwärzt jetzt auch Laden- und Terminalkennungen in
  Logzeilen und nimmt Logzeilen, die VerseKit nicht deuten kann, geschwärzt
  als Beispiel mit.

## v5.2.7 - 2026-11-09

> Verkäufe am Terminal und Einnahmen in der Statistik, Wartezeit, Buy-in und
> Ruf für jeden Auftrag, ein Tastenkürzel fürs Hauptfenster, ein Deinstaller,
> der sauber aufräumt, und die Raffinerie liest deutlich mehr.

### Neu

- **Tastenkürzel für das Hauptfenster:** Alt+Umschalt+F holt das Hauptfenster
  nach vorn, auch aus dem laufenden Spiel, und öffnet es wieder, wenn es
  geschlossen ist. Unter Overlay › Tastenkürzel änderbar und abschaltbar.
- **Verkäufe am Warenterminal:** VerseKit liest Verkäufe am Terminal aus dem
  Log und schlägt sie fürs Lager vor. „Bestätigt“ heißt: genau die verkauften
  Kisten fehlen danach. Sonst steht der Verkauf als „angefragt“ da und wird
  nur per Einzelklick gebucht, nicht mit „Alle buchen“.
- **Einnahmen in der Statistik:** Die Statistik zeigt jetzt auch, was du
  einnimmst, nach Ware und Ort, und stellt es den Ausgaben gegenüber.
  Geschätzte Summen tragen „ca.“. Aufträge zählen mit Betrag nur, wenn das
  Spiel eine feste Auszahlung vorgibt (selten), sonst nur als Anzahl.
- **Auftragsangaben für jeden Auftrag:** Jeder Auftrag zeigt im Spiel
  Wartezeit, Buy-in, Ruf und Rang, gelesen aus deinen eigenen Spieldaten,
  nicht mehr nur Aufträge mit Bauplänen. Die Rangschwellen im Ruf kommen
  ebenfalls aus der Data.p4k.

### Verbessert

- **Raffinerie lesen: abgekürzte Namen.** Kürzt das Terminal einen Namen ab
  („HEPH (RAW)“), zählt er, wenn genau ein Rohstoff so beginnt
  (Hephaestanite).

### Behoben

- **Raffinerie lesen: englisches Terminal.** Las die Texterkennung die
  Spaltenüberschrift „YIELD“ leicht falsch („YIELO“, „YtELD“), fand VerseKit
  die Tabelle nicht oder schrieb die eingesetzte Menge (QTY) ins Feld der
  Ausbeute. Die Überschrift wird jetzt auch so erkannt. Eine Überschrift, die
  nur eine der vier Lesungen erkennt, gilt für alle. QTY und ANZ. landen nie
  mehr in der Ausbeute. Ohne Überschrift bleibt die Ausbeute lieber leer („?“).
- **Raffinerie lesen: Null mit Schrägstrich.** Das Terminal schreibt die Null
  durchgestrichen. Las die Texterkennung sie als „Ø“ oder „e“, blieb die Zahl
  leer oder verlor eine Ziffer (330 wurde 33); las sie eine 8 vorne als 0,
  fiel die Ziffer weg (874 wurde 74). Jetzt zählen solche Zeichen als 0 bzw.
  vorne als 8 und laufen durch die Prüfung von 0 und 8.
- **Raffinerie lesen: Station ohne Tabelle.** Der Ort über dem Stationsprofil
  wird auch übernommen, wenn die Tabelle selbst nicht lesbar war.
- **Selbst-Update: Pause nach einem gescheiterten Download.** Nach einem
  gescheiterten Download versucht VerseKit es frühestens nach 10 Minuten
  wieder, danach in wachsendem Abstand bis zu einer Stunde, auch über
  Neustarts hinweg. Ein Klick wartet 30 Sekunden und sagt, warum.
  Gemeldet von Morkhan [KRT]
- **„Neueste Version holen“** ist ausgegraut, wenn die neueste Version
  schon läuft, und lädt sie nicht noch einmal.
- **GitHub gestört statt „offline“:** Antwortet GitHub mit einer Störung
  (z. B. HTTP 504), steht jetzt „GitHub ist gerade gestört“ statt
  „vermutlich offline“.
- **Fehlerbericht:** zeigt unter „Letzter Update-Versuch“ auch gescheiterte
  Downloads, mit Grund und ob von Hand oder automatisch. Gemeldet von
  Aeternitas26 [KRT]
- **Deinstallieren: VerseKit wird vorher beendet, auf Wunsch samt Daten.**
  Lief VerseKit noch, blieb die Programmdatei beim Deinstallieren liegen
  („Zugriff verweigert“). Der Deinstaller beendet VerseKit jetzt selbst.
  Läuft es als Administrator und lässt sich nicht beenden, sagt er das,
  statt halb fertig liegenzubleiben, und das Setup ebenso. Beim
  Deinstallieren von Hand fragt er außerdem, ob auch deine VerseKit-Daten
  gelöscht werden sollen (ab Werk „Nein“). Gelöscht wird nur, was VerseKit
  selbst angelegt hat. Meldung und Wunsch von Keendary [KRT]
- **Handle-Suche: Zahl der Organisationen.** Wer „Organisationen zeigen“ im
  Hauptfenster änderte, sah in der Info-Leiste weiter die alte Zahl, bis
  VerseKit neu startete. Jetzt gilt die neue Zahl sofort.

## v5.2.6 - 2026-11-08

> Das Linux-AppImage startet jetzt auch auf schlanken Systemen ohne die
> Tastatur-Bibliotheken.

### Behoben

- **Linux: AppImage startete nicht ohne libxkbcommon.** Fehlten auf dem
  System die Tastatur-Bibliotheken, brach VerseKit gleich beim Start ab.
  Das AppImage bringt sie jetzt selbst mit, und jedes Release wird vor dem
  Veröffentlichen ohne sie gestartet.

## v5.2.5 - 2026-11-08

> Die Ausstattung im Hangar zeigt Gimbals mit ihren Waffen, getauschte
> Türme samt Waffenplätzen und überall lesbare Namen.

### Behoben

- **Ausstattung: Gimbals und ihre Waffen.** Ein Gimbal ist jetzt ein Platz
  mit seiner Waffe als Unterplatz darunter. Der Remote Turret der Shiv zeigt
  „4 × Schiffswaffe S3“ mit den Gimbals und darunter je Gimbal seine Waffe
  statt „8 × Waffe, gemischt“. Im Gimbal-Platz stehen Gimbals dieser Größe
  und Waffen zur Wahl, wie im Spiel; eine Waffe direkt eingesetzt nimmt den
  Unterplatz weg. Ein getauschter Turm bringt seine Gimbals samt Waffenplatz
  mit, etwa der TMSB-5 in der F7C-M Super Hornet Mk II. Eine ältere
  Ausstattung mit derselben Waffe auf Gimbal und Waffenplatz behält den
  Gimbal, die Waffe sitzt darin. Meldung von Aeternitas26 [KRT]
- **Ausstattung: eine Regel für alle Zeilen.** Gleiche Plätze in derselben
  Halterung stehen in einer Zeile, der Pfeil öffnet jeden einzeln. Ein Platz,
  in dem weitere Plätze hängen (Turm, Gimbal, Gestell, Bergbaukopf, Radar mit
  Batterie), steht nie mit einem Platz ohne Unterplätze zusammen; seine
  Unterplätze folgen direkt darunter. Ist darunter schon etwas gewählt, steht
  er allein, damit ein Tausch der anderen nichts löscht. Meldung von
  Aeternitas26 [KRT]
- **Ausstattung: lesbare Namen.** Statt „WeaponGun“, „MiningModifier“ oder
  „Turret“ steht die Art in Worten, statt „id:5566“ der Name des Teils
  (SNS-R7X). Die Batterie unter dem Radar der MOLE steht bei ihrem Radar.
  Meldung von Aeternitas26 [KRT]
- **Hangar: nichts Verwaistes zählt.** Ein Eintrag der Ausstattung, zu dem
  das Schiff keinen Platz (mehr) hat, bleibt gespeichert, zählt aber nicht
  als offen und wird nicht mit abgehakt. Das Schiff wird wieder von selbst
  einsatzbereit. Meldung von Aeternitas26 [KRT]

## v5.2.4 - 2026-11-08

> Geänderte Spielwerte zeigen jetzt, ob ein Wert besser oder schlechter
> wurde, mit Suche und Sprung zum Bauplan. Dazu eine größere kleinste
> Schrift, ein schlankerer Hangar-Kopf und ein Overlay, das sich für den
> Fabrikator öffnen kann.

### Neu

- **Geänderte Spielwerte: besser oder schlechter.** Jede Änderung zeigt
  in Blau, ob der Wert besser wurde, und in Gelb, ob er schlechter wurde,
  zum Beispiel mehr Schaden, Reichweite oder Schildpunkte als besser,
  mehr Hitze, Masse oder Signatur als schlechter. Was sich nicht bewerten
  lässt, bleibt gedämpft. Eine Zeile über der Liste erklärt die Farben.
- **Geänderte Spielwerte: Suche.** Ein Suchfeld über der Liste findet ein
  Teil nach Name oder Bereich und ein geändertes Feld nach seinem Namen.
- **Geänderte Spielwerte: Sprung zum Bauplan.** Ist ein neues oder
  geändertes Teil ein Bauplan, trägt es einen Chip „Bauplan“. Ein Klick
  öffnet die Bauplan-Liste genau auf diesem Bauplan.
- **Overlay öffnet sich für den Fabrikator.** Unter „Das Overlay öffnet
  sich bei“ gibt es jetzt „Fabrikator fertig“, wie bei der Raffinerie.
  Ab Werk aus.

### Verbessert

- **Größere kleinste Schrift.** Hinweise und Erklärungen unter den
  Einstellungen sind von 11,5 auf 12,0 pt gewachsen. Meldung von fok
- **Hangar: schlanker Kopf.** Der Hinweis zum Hangar steht links in einer
  schmalen Karte, rechts daneben öffnen zwei Knöpfe „Schiffe holen oder
  eintragen“ und „Flottenanalyse“.
- **Bergbau liest die Raffinerie-Verfahren selbst.** Wer Bergbau vor
  Herstellung öffnete, sah bisher die von Hand geschriebene Tabelle. Jetzt
  liest die Seite die Werte aus den Spieldaten, wenn sie fehlen und das
  Spiel zu ist.
- **HOTFIX ohne Testhinweis.** HOTFIX ist eine Fassung von LIVE, die Seiten
  warnen dort nicht mehr vor vertraulichen Testdaten.

### Behoben

- Auf der Einkaufsliste wurde eine lange Zeile im Korb breiter als die
  Karte, jetzt bricht sie um.

## v5.2.3 - 2026-11-08

> Das Windows-Update löst keinen Virenalarm mehr aus: VerseKit startet
> das geprüfte Setup direkt, ohne Kopie von sich im Temp-Ordner.

### Behoben

- **Virenscanner hält das Update für Schadsoftware.** Bitdefender und
  andere Wächter stoppten das Windows-Update und stuften danach VerseKit
  selbst als Schädling ein, weil das Programm eine Kopie von sich im
  Temp-Ordner anlegte und startete. Jetzt startet VerseKit das geprüfte
  Setup direkt aus seinem Ordner unter `%LOCALAPPDATA%\VerseKit\Update`.
  VerseKit schließt sich erst, wenn das Setup wirklich läuft. Das Setup
  wartet, bis VerseKit zu ist, spielt das Update ein und startet VerseKit
  wieder, auch wenn das Update abbricht. Stoppt ein Scanner das Setup,
  bleibt VerseKit offen, meldet den Fehler und versucht das automatische
  Update erst nach einem Tag erneut. Läuft gerade eine Sicherung, wartet
  das Update, bis sie fertig ist. Meldung von KillingJoke271 [KRT]

## v5.2.2 - 2026-11-08

> Zwei schnelle Korrekturen zu 5.2.1: kein falscher Absturz-Hinweis nach
> dem Update und keine Taste mehr für zwei Kürzel.

### Behoben

- **Absturz-Hinweis nach dem Update.** Hatte die alte Fassung 4.x einmal
  einen Absturz festgehalten, meldete 5.2.1 ihn nach dem Update als neu.
  Der Hinweis kommt jetzt nur für einen Absturz aus 5.0 oder neuer, der
  vom letzten Start stammt oder höchstens sieben Tage alt ist. Der
  Fehlerbericht zeigt einen alten Absturz weiter, mit dem Hinweis, dass er
  aus einer alten Fassung stammt.
- **Spielbild und Overlay auf derselben Taste.** Lag dein Overlay-Kürzel
  auf Alt+Umschalt+B, nahm das neue Spielbild-Kürzel dieselbe Taste, und
  ein Druck tat beides. Jetzt bekommt keine Taste zwei Kürzel. Ein
  unverändertes Kürzel weicht auf eine freie Taste aus (zuerst
  Alt+Umschalt+N). Ein selbst gewähltes, schon belegtes Kürzel wird nicht
  angemeldet, und die Zeile in den Overlay-Einstellungen sagt, wer die
  Taste hat. Die Auswahl nimmt keine belegte Taste mehr an.

## v5.2.1 - 2026-11-08

> Shops nach Ort, Fabrikator-Aufträge und Markierungen wie IRIS sind neu.
> Der Raffinerie-Scan setzt die Station als Lagerort, die Verfahren kommen
> aus den Spieldaten. Der Abgleich mit dem Basetool sendet nur noch, was
> sich geändert hat, und im Hangar passen nur noch Teile des eigenen Schiffs.

### Neu

- **Hinweis nach einem Absturz.** Ist VerseKit beim letzten Mal
  abgestürzt, sagt es das beim nächsten Start einmal. „Bericht ansehen“
  öffnet „Fehler melden“. Dort liest du den Bericht und sendest ihn nur,
  wenn du willst. „Nicht senden“ verwirft den Absturz. Wunsch von
  Blackd0g84
- **Einsatzbereit und Einkaufsliste gehören zusammen.** Stellst du ein
  Schiff auf Einsatzbereit, fragt VerseKit, ob die offenen Posten seiner
  Einkaufsliste als eingebaut abgehakt werden sollen. Hakst du den letzten
  Posten eines Schiffs ab, steht es von selbst auf Einsatzbereit.
  Schaltest du es aus, bleibt es aus, bis ein neuer Posten dazukommt und
  abgehakt ist. Wunsch von Aeternitas26 [KRT]
- **Markierungen wie IRIS.** Neben Freundlich, Neutral und Feindlich gibt
  es „Beobachtet“. Beziehungen übernimmt VerseKit auch aus TOML-Listen im
  Format sc-social-overlay, die Farben werden zu Haltungen. Eine Org kann
  ihre Liste unter einer https-Adresse teilen. „Liste laden“ holt sie auf
  Klick und ergänzt nur neue Namen, deine eigenen Markierungen bleiben.
  Wunsch von Kuehlwagen [KRT]
- **Fabrikator-Aufträge.** Auf der Seite Herstellung trägst du ein, was
  am Fabrikator läuft, mit der Zeit aus dem Spiel. Zwei laufen
  gleichzeitig, die übrigen rücken nach. VerseKit zeigt die Restzeit,
  meldet „fertig“ und zeigt die Aufträge auf Wunsch im Overlay.
- **Shops nach Ort und Shop.** Unter Shops wählst du einen Ort und siehst
  seine Shops. Ein Klick zeigt das ganze Angebot eines Shops mit Preis,
  von dort geht es wie gewohnt in die Einkaufsliste. Einen Shop wie
  CenterMass findest du auch direkt über seinen Namen im Feld „Ort oder
  Shop“. Wunsch von Blackd0g84
- **Raffinerie-Verfahren aus den Spieldaten.** Ausbeute, Tempo und Kosten
  der neun Verfahren liest VerseKit jetzt aus deiner Data.p4k, so wie das
  Terminal sie zeigt. Fünf Verfahren hatten in der alten Tabelle
  vertauschte Werte, die Empfehlung stimmt jetzt mit dem Spiel überein.
  Ohne gelesene Daten gilt weiter die Tabelle.
- **Geänderte Spielwerte: größte Änderungen und ungelesene Patches.** Zum
  gewählten Patch zeigt eine Karte, welche Werte am stärksten gestiegen
  und gefallen sind. Der Zähler nennt jetzt auch, was unverändert blieb.
  Neue Patches seit deinem letzten Besuch sind als ungelesen markiert, ein
  Knopf markiert alle als gelesen.
- **Verletzungen in der Statistik.** Meldet das Spiel eine Verletzung im
  Protokoll, zählt die Statistik sie nach leicht, mittel und schwer, auf
  Deutsch und Englisch.

### Verbessert

- **Basetool: nur senden, was sich geändert hat.** Ohne Änderung schickt
  VerseKit keine Anfrage mehr. Ein Posten, den das Basetool abgelehnt hat,
  geht erst wieder raus, wenn er sich ändert, du den Abgleich-Knopf
  drückst oder ein Tag vergangen ist. Meldet das Basetool ein volles
  Budget, wartet VerseKit die genannte Zeit ab, auch über einen Neustart,
  und sendet danach. Hinweis von greluc
- **Basetool: Pause sichtbar.** Bittet das Basetool VerseKit um eine
  Pause, zeigt die Verbindungsseite, bis wann und warum. Danach gleicht
  VerseKit von selbst weiter ab.
- **Raffinerie-Ort aus dem Terminal.** „Bildschirm lesen“ erkennt auch
  die Station oben im Raffinerie-Terminal und setzt sie als Lagerort, wenn
  sie sicher in der Ortsliste steht. Sonst bleibt der zuletzt benutzte
  Ort. Du kannst ihn jederzeit ändern.
- **Raffinerie-Ausbeute: Lagerort.** Das Feld startet mit dem zuletzt
  benutzten Ort. Ist es leer, wird es markiert, und der Eintragen-Knopf
  führt dich dorthin, bevor ohne Ort gespeichert wird.
- **Übersetzung schont das Abruflimit von GitHub.** Die Prüfung auf eine
  neue Fassung merkt sich die letzte Antwort und fragt nur noch, ob sich
  etwas geändert hat. Ist das Limit erreicht, pausiert sie bis zur
  genannten Zeit.
- **Vier Einstellungen wirken.** Auf der Seite Allgemein tun jetzt alle
  vier, was sie sagen: „Grafikkarte nutzen“ (nach einem Neustart), die
  24-Stunden-Uhr für alle Uhrzeiten, der Ton „Raffinerie fertig“ und die
  Lautstärke aller Töne. Unter Windows klingt der Ton bei neuen Bauplänen
  jetzt wie der eingebaute Ton von VerseKit.
- **Spielbild mit Wartezeit und Tastenkürzel.** „Spielbild holen“ wartet
  5, 10, 20 oder 30 Sekunden (ab Werk 10) und zählt sichtbar herunter.
  So kannst du im Spiel erst den Scanner anschalten und scannen. „Warten
  abbrechen“ hält es an. Im Spiel nimmt Alt+Umschalt+B das Bild sofort
  auf, einstellbar unter Overlay bei den Tastenkürzeln.
- **Startmenü unter Windows.** Die Zeile „Eintrag im Startmenü“ steht
  jetzt auch unter Windows. Dort legt der Installer den Eintrag an.
- **Testfassung erkennbar.** Läuft VerseKit als Testfassung oder auf
  einer Testkopie der Daten, sagt das die Kopfzeile neben der Version.
  So verwechselst du es nicht mit deinem echten VerseKit.
- **Testkanal-Hinweis genauer.** Seiten mit Spieldaten aus PTU, EPTU oder
  TECH-PREVIEW nennen den Kanal und sagen, dass sich die Daten bis LIVE
  noch ändern können. Auch Mein Hangar zeigt den Hinweis jetzt.
- **Kräftigeres Rot in allen Farbschemata.** Fehler, Absagen und
  Gefahrenknöpfe stehen jetzt in einem klar erkennbaren Rot, das sich von
  Gold, Gelb und Orange deutlich abhebt. Meldung von Parsul [KRT]
- **Menü am Symbol neben der Uhr in VerseKit-Farben.** Ein Rechtsklick
  öffnet das Menü dunkel in den Farben von VerseKit, der Eintrag unter
  der Maus leuchtet grün. Es öffnet und schließt wie gewohnt und stört das
  Spiel nicht.
- **Notizen: Zettelliste mit Eckwinkeln.** Die Liste der Zettel trägt die
  Eckwinkel wie die anderen großen Listen.
- **Handle-Suche: Das Kürzel markiert den letzten Handle.** Du kannst
  gleich drübertippen. Wunsch von Kuehlwagen [KRT]

### Behoben

- **Basetool: Items über den Klassennamen.** Schiffsteile und Geräte wie
  CoverAll, MegaFlux, Mirage, Okunis, AD6B Ballistic Gatling oder M5A
  Cannon gehen mit ihrem Klassennamen ohne Anzeigenamen ins Basetool und
  werden nicht mehr als mehrdeutig abgelehnt. Rohstoffe bleiben wie sie
  sind. Hinweis von greluc
- **Teilen ins Lager der Einheit.** Klappt das Teilen gerade nicht (Netz,
  volles Budget beim Basetool), bleibt der Posten bei dir eingetragen und
  VerseKit holt das Teilen selbst nach, auch nach einem Neustart. Neu
  eintragen musst du nichts, die Meldung sagt das. Geteilt
  wird dabei nur einmal, auch wenn die erste Antwort unterwegs verloren
  ging.
- **„Was ist neu“ fasste Versionen zusammen.** Die Seite zeigte 5.1.0 bis
  5.1.4 als einen Eintrag „v5.1“. Jetzt steht jede Version für sich. Im
  Kopf steht nur noch die Versionsnummer, ohne Datum. Die Texte sind in
  kürzeren Sätzen gesetzt.
- **„Was ist neu“ mischte die Sprachen.** Die Versionen 4.12.1 bis 4.12.5
  standen auf der deutschen Seite auf Englisch und auf der englischen Seite
  auf Deutsch. Beide Fassungen sind jetzt im Programm, und die Seite wählt
  den Text der GitHub-Releases nach der Sprache richtig.
- **Alter Name in den Kennungen.** Übersetzung, Update-Prüfung und
  Rangliste melden sich bei den Servern als VerseKit mit Versionsnummer,
  nicht mehr mit dem alten Namen.
- **Datenschutzerklärung vollständig.** Sie nennt jetzt auch „Liste
  laden“, die Handle-Suche und den Takt der Contested Zones, und UEX mit
  der Adresse, die wirklich gefragt wird.
- **Mein Lager: Abzeichen über dem Ort.** Bei langen Namen mit Kürzel
  ragten die Abzeichen in der Items-Liste in die Spalte Ort. Was nicht
  passt, steht jetzt im Abzeichen „+n“.
- **Hangar: Flight Blades nur fürs eigene Schiff.** Der Platz für das
  Flight Blade bietet nur noch die Blades des eigenen Schiffs an, nicht
  mehr die aller Schiffe.
- **Hangar: Lacke nur fürs eigene Schiff.** Der Lack-Platz bietet nur noch
  die Lacke des eigenen Schiffs an. Wo die Spieldaten das nicht sagen,
  gibt es keine Auswahl statt einer falschen.
- **Titel der Testkopie übersetzt.** Das Fenster einer Testkopie heißt
  auf Englisch jetzt „test copy“.
- **scmdb nur über https.** Eine Umleitung auf eine unverschlüsselte
  Adresse wird nicht mehr befolgt.
- **Mein Lager sagt, warum ein Posten nicht geteilt werden kann.** Wo der
  Knopf „Ins Lager der Einheit“ fehlte, steht jetzt ein grauer Knopf mit
  dem Grund. Etwa kennt das Basetool den Posten noch nicht, nennt keine
  Aufteilung, oder du bist in keiner Einheit.
- **Speicher beim Start und in der Statistik.** Beim Start des Overlays
  und bei der Spielzeit las VerseKit ein sehr großes Spielprotokoll noch
  einmal ganz ein, bei 500 MB bis zu 1 GB. Jetzt liest es in Stücken und
  bleibt bei wenigen MB. Das gilt auch für den Auftragsverlauf und für
  das Mitlesen nach einer langen Pause.

## v5.2.0 - 2026-11-07

> Die Ausstattung im Hangar kommt jetzt aus den Spieldaten. Jeder Steckplatz
> steht einzeln da, und die Ausstattung lässt sich teilen. Dazu liest der
> Raffinerie-Scan das deutsche Terminal und lange Listen.

### Neu

- **Steckplätze aus den Spieldaten.** Jedes Schiff zeigt seine Plätze bis
  ganz unten. Das sind Turm und Waffen, Gestell und Raketen, Bergbaukopf und
  Module. Gelesen wird nur, wenn Star Citizen geschlossen ist.
- **Jeder Platz einzeln.** Gleiche Plätze stehen in einer Zeile. Der Pfeil
  am Ende öffnet jeden Platz für sich. Jede Liste endet mit „Leer lassen“.
- **Ausstattung teilen.** Du teilst sie als Code für Discord oder als Datei.
  Beim Einfügen siehst du vorher, was ankommt. Die Ausstattung eines anderen
  Schiffs desselben Typs lässt sich übernehmen.
- **Schiffe verschieben.** Du verschiebst Schiffe zwischen Geplant und Mein
  Hangar, samt Ausstattung, Name und Notiz.
- **Fest verbaute Teile.** Plätze, die man im Spiel nicht umrüsten kann,
  stehen mit ihrem Teil und „fest verbaut“ da. Dort gibt es keine Auswahl
  und keinen Warenkorb.
- **Lange Listen in der Raffinerie.** Du scannst, scrollst im Terminal und
  scannst noch einmal. Beide Scans werden ein Auftrag. Doppelte Zeilen
  zählen einmal.

### Verbessert

- **Ausstattung nach Turm getrennt.** Die Waffen von Nasen- und Kugelturm
  der F7C-M stehen in eigenen Zeilen.
- **Bergbau.** Die aufgeklappten Fundorte haben Streifen. Die Anteile rechts
  bleiben bei ihrem Ort.

### Behoben

- **Meteor ohne Flügelgestelle.** Raketengestelle, die Erkul nicht als
  tauschbar führt, fehlten in der Ausstattung. Gemeldet von Aeternitas26
  [KRT]
- **Raven EX doppelt.** Ein Schiff, das UEX zweimal führt, steht nur noch
  einmal in der Liste. Gemeldet von Aeternitas26 [KRT]
- **Raffinerie-Scan las im deutschen Spiel nichts.** Den gekürzten Kopf
  „AUSBEU“ und die eng gesetzten Spaltenköpfe erkennt VerseKit jetzt. Die
  Spalte „ANZ.“ beim Einrichten rutscht nicht mehr in die Ausbeute.
- **Herstellung.** Der Klick auf ein Material führte bei breitem Fenster
  nicht zum Bergbau.

## v5.1.4 - 2026-11-06

> Alle Seiten sehen einheitlich aus. VerseKit hat eine eigene Titelleiste.
> Übersetzung und Achsen sind neue Seiten. Dazu kommt ein Fix für das
> Mining-HUD.

### Neu

- **Eigene Titelleiste.** VerseKit zeichnet die Leiste oben selbst, mit
  größerem Namen und eigenen Knöpfen. Unter Windows 11 erscheinen die
  Snap-Layouts am Maximieren-Knopf.
- **Übersetzung neu.** Je Kanal gibt es eine Karte mit Sprachliste und
  Quellen. Testkanäle und HOTFIX können „Wie LIVE“ folgen. Die eigene
  Adresse ist ein Knopf.
- **Achsen & Kurven neu.** Geräte sind Reiter. Links steht die Achsenliste,
  rechts die gewählte Achse mit großer Kurve. „In die Belegungsdatei
  schreiben“ steht fest unten.
- **Shader-Cache auf der Seite Grafik.** Die Karte zeigt die Größe, wann
  zuletzt geleert wurde und ob seit dem letzten Patch geleert wurde.
- **„Nutzung zählen lassen“ wieder abschaltbar.** Der Schalter steht unter
  Einstellungen › Allgemein › Datenschutz. Aus heißt: nichts wird gesendet.

### Verbessert

- **Alle Seiten aus einem Guss.** Karten im Raster, kürzere Texte,
  einheitliche Schriftgrößen, nichts abgeschnitten. Overlay, Handle-Suche
  und das Signaturfenster sind neu aufgeteilt.
- **Mein Lager.** Der Abgleich braucht einen Ort. Der letzte Ort bleibt
  stehen. Neue Posten gehen sofort hinaus. Ausgelassenes wird genannt.
- **„Fehler melden“** zählt nur neue Fehler dieser Version.
- **Star Citizen 5.0.** Orte und das Spielprotokoll sind vorbereitet. Ein
  Auftrag nach einem Verbindungsabbruch gilt nicht mehr als offen.
- **Spieldaten** werden nicht gelesen, solange das Spiel läuft.

### Behoben

- **Mining-HUD unlesbar.** Bei drei Bergbau-Modulen landeten die
  Bauplan-Angaben in der Namenszeile, die das Spiel im Cockpit zeigt. Sie
  stehen jetzt in der Beschreibung. Gemeldet von greluc
- **Hauptfenster oben aus dem Bild.** Bei Bildschirmen mit verschiedener
  Skalierung lag das Fenster teils außerhalb. Es bleibt jetzt sichtbar.
  Gemeldet von greluc
- **„Keine Übersetzung“** nimmt VerseKits Angaben jetzt zuerst aus dem Kanal.
- **HOTFIX und EPTU** fehlten in einigen Kanallisten.

## v5.1.3 - 2026-11-06

> Kürzel gehen jetzt auch mit einer einzelnen Taste wie F13. Dazu kommen
> kleine Korrekturen rund um Overlay und Tastenkürzel.

### Neu

- **Kürzel ohne Zusatztaste.** Ein Kürzel geht jetzt auch ohne Strg, Alt
  oder Umschalt, wenn die Taste nie getippt wird. Das sind F1 bis F24,
  Pause, Rollen, Einfg und Num / * - +. Ein Beispiel ist F13 allein für die
  Handle-Suche. Buchstaben und Ziffern brauchen weiter eine Zusatztaste,
  damit das Tippen im Spiel nicht abgefangen wird. Angeregt von Kuehlwagen
- **Kürzel der Handle-Suche ab Werk an.** Alt+Umschalt+H springt direkt in
  die Handle-Suche der Info-Leiste, auch im laufenden Spiel. Du änderst oder
  schaltest es aus unter Overlay › „Tastenkombination: Handle-Suche“.

### Behoben

- **Speicher bei vollem Spielprotokoll.** Schreibt das Spiel sein Log mit
  Meldungen voll, etwa mit Millionen Zeilen „Überwachter Raum ausgefallen“,
  wuchs VerseKit auf viele Gigabyte. Jetzt liest es nur noch das Neue und
  bleibt klein.
- **„In die Mitte holen“ ohne Spiel.** Hast du „Auch ohne laufendes
  Spiel zeigen“ ausgeschaltet, holte der Knopf das Overlay zurück, man sah
  aber nichts. Jetzt sagt er, warum, und wie du es trotzdem einblendest.
  Gemeldet von Morkhan
- **Tastenkürzel der Handle-Suche nach Klick ins Spiel.** Wer mit der Maus
  zurück ins Spiel klickte statt Esc zu drücken, konnte das Kürzel danach
  nicht mehr nutzen. Jetzt greift es wieder. Gemeldet von Kuehlwagen
- **Hauptfenster größer als der Bildschirm.** Das Fenster war zuletzt größer
  gemerkt, als der Bildschirm jetzt Platz hat. Das kam von anderer
  Skalierung oder Oberflächengröße. Dann lag die Titelleiste außer
  Reichweite. Jetzt öffnet es höchstens so groß wie der Bildschirm und ganz
  darauf. Gemeldet von greluc

## v5.1.2 - 2026-11-05

> Das Overlay ist ohne laufendes Spiel wieder ab Werk sichtbar.

### Behoben

- **Overlay ohne Spiel wieder sichtbar.** Seit 5.1.1 wartete das Overlay
  ohne laufendes Star Citizen unsichtbar, viele hielten es für
  verschwunden. Jetzt ist „Auch ohne laufendes Spiel zeigen“ ab Werk an.
  Wer es ausgeschaltet hat, behält seine Wahl. Gemeldet von Morkhan und
  Rhino
- **Kein totes Fenster in der Taskleiste unter Linux.** Wartete das Overlay
  verborgen, stand es als leeres Fenster in der Taskleiste und ließ sich
  nicht anklicken. Jetzt verschwindet es dort ganz. Gemeldet von Rhino

## v5.1.1 - 2026-11-05

> Handle-Suche und Beziehungen liegen auf einer Seite. Der Notizblock
> formatiert mit einer Knopfleiste. Unter Module schaltest du Herstellung,
> Bergbau und Beschaffung getrennt. Das Overlay wartet ohne laufendes Spiel
> verborgen.

### Neu

- **Handle-Suche mit zwei Reitern.** Handle-Suche und Beziehungen sind
  jetzt eine Seite mit den Reitern „Suche“ und „Beziehungen“. Der alte
  Menüpunkt Beziehungen führt direkt auf seinen Reiter.
- **Notizblock mit Knopfleiste.** Die Knopfleiste kennt Fett, Kursiv,
  Unterstrichen, Durchgestrichen, Aufzählung, Nummerierung und kleine
  Tabellen. Dazu gibt es Strg+B, Strg+I und Strg+U. Die Formatierung siehst
  du direkt. Markdown-Zeichen tauchen im Text nicht auf.
- **Raffinerie je Erz einklappbar.** Unter Bergbau lässt sich jedes Erz
  einer Raffinerie zuklappen. Lange Aufträge bleiben übersichtlich.
- **Overlay wartet ohne Spiel verborgen.** Läuft Star Citizen nicht, ist
  das Overlay unsichtbar und fängt keine Klicks ab. Wer es trotzdem sehen
  will, schaltet unter Einstellungen › Overlay „Auch ohne laufendes Spiel
  zeigen“ ein. Gemeldet von fok

### Verbessert

- **Overlay ohne reine Zustandszeilen.** Der wartende Streifen ist nur
  noch das Auge. „Star Citizen läuft nicht“, der Countdown, „Bleibt,
  solange …“ und „Warte auf neue Baupläne“ fallen weg. Gemeldet von fok
- **Einkaufsroute bleibt im System.** Gibt es ein Teil in einem System, das
  du ohnehin anfliegst, nimmt die Route diesen Laden. Sie springt nicht für
  einen etwas günstigeren Preis in ein anderes System.
- **Spielkanäle neben „Start des Spiels“.** Unter Installation & Pfade
  steht die Karte Spielkanäle jetzt in derselben Reihe wie die anderen.
- **Pinnadel für Handle-Suche und Beziehungen.** Beide Seiten haben
  oben neben dem Titel die Pinnadel wie die anderen Seiten. Ein Klick
  heftet sie als Karte auf die Übersicht, ein zweiter löst sie wieder.
- **Herstellung und Bergbau getrennt.** Unter Einstellungen › Module gibt es
  jetzt zwei Module statt „Herstellen, Bergbau & Raffinerien“. Das eine
  heißt „Herstellung“ (mit „Was ich farmen muss“), das andere „Bergbau &
  Raffinerien“. Wer nur minen will, blendet die Herstellung aus und
  umgekehrt. Hattest du das alte Modul aus, bleiben beide aus.
- **Info-Leiste rastet am Rand ein.** Wie das Overlay springt die
  Info-Leiste an den Bildschirmrand, wenn du sie knapp davor loslässt, und
  bleibt ganz auf dem Bildschirm. Angeregt von Kuehlwagen
- **Modul Beschaffung.** Einkaufsliste und Contested Zones lassen sich jetzt
  zusammen ausblenden. Die Einkaufsliste hing bisher am Modul Schiffe.
  Hattest du das aus, bleibt auch Beschaffung aus.
- **Karten auf mehr Seiten.** „Sichern & Zurücksetzen“, „Spiel“, „Achsen &
  Kurven“ und „Update & Über“ zeigen jeden Block in einer eigenen Karte, wie
  „Installation & Pfade“. Große Zwischenüberschriften sind Kartentitel
  geworden. Nichts steht mehr lose zwischen den Karten.
- **Einheitliche Kartenüberschriften.** Jede Karte trägt ihren Titel gleich.
  Er ist fett und grün, eine Stufe größer als der Text darunter und in
  normaler Schreibweise statt in kleinen grünen Großbuchstaben.
- **Raffinerie-Tabelle wächst mit dem Fenster.** Die Spalten teilen sich die
  ganze Breite. Bei Platz werden die Zeilen höher, bis zum unteren Rand. Die
  Erznamen stehen so groß wie die Werte daneben.
- **Bayrisch in der Reihe von Deutsch.** Unter Übersetzung steht die
  bayrische Fassung von Luftwerft jetzt in derselben Reihe wie die
  deutschen. Sie heißt „Bayrisch (Luftwerft) [FUN]“ und trägt direkt daneben
  den Hinweis „work in progress“.

### Behoben

- **Grafik-Seite zuckte.** Lag zwischen zwei Bildern eine kurze Pause,
  las die Seite den Rechner neu ein und klappte den Kasten „Dein Rechner
  laut Spiel“ kurz zusammen. Alles darunter sprang. Jetzt bleibt die
  Anzeige stehen, bis die neuen Werte da sind.
- **Einstufung des Spiels fehlte.** VerseKit suchte die Einstufung
  („Final rating“) nur in den 40 neuesten Spiel-Logs. Wer seit der
  letzten Einstufung öfter gespielt hat, sah „Noch nicht eingestuft“.
  Jetzt wird jedes alte Log einmal durchsucht, danach nur noch die neuen.
- **Vorschau „Lage des Fensters“ winzig.** Ohne Spielbild zeigte die
  Vorschau die gemerkte Stelle der Signatur maßstabsgetreu. Auf breiten
  Bildschirmen war sie kaum zu sehen. Jetzt steht dort wie beim Suchrahmen
  eine gut lesbare Signatur. Mit Spielbild bleibt es die echte Stelle.
- **Handle-Suche vergaß nichts.** „Gefundene Handles speichern, Tage“
  galt nur für die Frage an die RSI-Seite. „Zuletzt gesucht“ zeigte
  trotzdem ältere Handles. Jetzt verschwinden Handles nach den eingestellten
  Tagen aus der Liste und aus dem Speicher. Die Liste zeigt höchstens 5
  Handles statt 8.
- **Spielkanäle in Mini-Schrift.** Unter Installation & Pfade steht der
  Block „Spielkanäle“ jetzt als Karte wie die anderen, in normaler Schrift.
- **Lange Menüs der Herstellung liefen aus dem Fenster.** Die Auswahl
  „Für Schiff“ und die Kategorien sind jetzt höchstens so hoch wie das
  Fenster und lassen sich scrollen.
- **Erzkapseln passten angeblich in jedes Bergbauschiff.** „Passt in“
  verglich nur Art und Größe. Jetzt passt eine Kapsel nur in Schiffe ihres
  Herstellers. Argo passt in die MOLE, MISC in die Prospector, Drake und
  GOLEM in die Golem. Die „MISC Enhanced Ore Pod“ baut Argo, sie passt in
  MOLE und Prospector. Die Zeile heißt dazu „Passt in deine Schiffe“.
- **„Für Schiff“ fand bei manchen Schiffen keine Komponenten.** Bei Schiffen
  wie F7C-M Super Hornet Mk II, F8C, Arrow, Eclipse oder Polaris zeigte die
  Herstellung mit „Für Schiff“ nur Waffen. Kühler, Kraftwerke, Schilde und
  Quantenantriebe fehlten. Ihre Steckplätze werden jetzt vollständig
  gezählt, auch bei „Passt in dein Schiff“.

## v5.1.0 - 2026-11-05

> Das Overlay zeigt mehr und lässt sich genauer einstellen. Mein Lager kennt
> Verkäufe und den Umzug nach dem Patch. Die Übersetzung gilt jetzt in jedem
> Spielkanal.

### Neu

- **Herstellbare Module je Schiff.** In der Herstellung wählst du unter
  „Für Schiff“ eines deiner Schiffe aus Mein Hangar. Die Liste zeigt dann
  nur Teile, die in eine Halterung des Schiffs passen, mit und ohne
  Bauplan. Auf der Schiffskarte im Hangar springt „Herstellbare Teile“
  direkt dorthin. Vorgeschlagen von LunaticSmile [KRT]
- **Verkäufe im Laden als Vorschlag in Mein Lager.** Was du im Spiel im
  Laden verkaufst, schlägt Mein Lager unter „Laut Log neu“ zum Abbuchen vor.
  Du buchst oder verwirfst jeden Verkauf einzeln. Mit „Alle buchen“ geht es
  auch auf einmal. Du kannst es zurücknehmen. Warenverkäufe am
  Handelsterminal erkennt VerseKit nicht. Die Statistik zählt Verkäufe nicht
  mit.
- **Umzug nach dem Patch.** Mein Lager › „Umziehen“ bringt alle Posten an
  deinen neuen Heimatort. Es entfernt, was der Patch nicht sichert, nämlich
  Nahrung, Getränke, Pens und Injektoren sowie Magazine. Welche Arten gehen,
  stellst du vorher ein. Erze und Minerale bleiben ab Werk. Beide Lager
  werden vorher gesichert. Danach zeigt VerseKit die entfernten Posten zum
  Abgleich im Spiel. Der Umzug lässt sich rückgängig machen.
- **Orgs suchen.** Das Suchfeld in der Info-Leiste und auf der Seite
  Handle-Suche nimmt jetzt auch die SID oder den ganzen Namen einer Org.
- **Seite Beziehungen.** In der Info-Gruppe verwaltest du deine
  markierten Handles und Orgs, mit Export und Import. Die Handle-Suche
  zeigt „Zuletzt gesucht“ und hat den Knopf „Beziehungen verwalten“. Ein
  markierter Handle lässt sich einzeln löschen, mit Rückgängig.
- **Tastenkürzel für die Handle-Suche.** Ein Druck setzt den Cursor ins
  Suchfeld der Info-Leiste. Enter sucht. Esc gibt die Tastatur ans Spiel
  zurück. Ab Werk ist es aus, die Tasten sind Alt+Umschalt+H. Du schaltest
  es unter Einstellungen › Overlay ein. Vorgeschlagen von Kuehlwagen
- **Block „Anzeigen im Overlay“.** Unter Einstellungen › Overlay schaltest
  du Server, Ort, laufende Aufträge, Raffinerie-Aufträge und den
  Update-Hinweis einzeln ein und aus. Ab Werk ist alles an. Der Schalter
  „Auftrags-Hinweis“ klappt das Overlay nur noch auf.
- **Raffinerie-Aufträge im Overlay.** Unter den Aufträgen stehen deine
  Raffinerie-Aufträge mit der Restzeit. Fertige sind hervorgehoben.
- **Übersetzung in jedem Spielkanal.** PTU, Tech-Preview und EPTU
  bekommen wie LIVE die Textdatei, die Sprache und die Bauplan-Angaben in
  den Beschreibungen.

### Verbessert

- **„Die Einheit sucht: …“ beim Scannen.** Unter der Signatur-Zeile im
  Overlay steht wieder, was deine Einheit von den Erzen hinter der
  Signatur braucht, wie in 4.12.
- **„In die Mitte holen“ samt Größe.** Der Knopf setzt das Overlay jetzt
  auch auf die Startgröße zurück, nicht nur in die Mitte.
- **Anlernen von Signaturen.** Ein angelerntes Bild hilft jetzt auch bei
  leicht anderer Darstellung der Zahl (heller, verschoben, unscharf).
- **Auftragszähler „3/10“.** Der Kopf der Aufträge im Overlay zählt
  laufende Aufträge gegen die Höchstzahl. Die Höchstzahl stellst du im
  Block „Anzeigen im Overlay“ ein, ab Werk 10.
- **Overlay ab 2 Zeilen.** Die Zeilenzahl lässt sich bis auf 2 senken,
  vorher ging es nur bis 5.
- **Info-Leiste ab Werk im Spiel an.** Sie steht über dem laufenden
  Spiel. Ohne Spiel bleibt sie aus. Wer sie schon ein- oder
  ausgeschaltet hat, behält seine Wahl.
- **Signaturfenster beim Bergbau.** Du wählst, ob es „Über der Signatur“
  steht oder „In der Info-Leiste“. Die Info-Leiste bleibt dabei an. Vorher
  blieb das Fenster zu. Die Größe stellst du per Schieberegler ein. Es ist
  deutlich kleiner als bisher. Ab Werk ist es etwa halb so groß wie früher
  „Mittel“. Eine gewählte Größe bleibt. Die Anzeige bleibt 5 bis 15 Sekunden
  stehen, nachdem die Zahl im Spiel verschwunden ist. Vorher waren es 1,5.
  Angeregt von P6
- **Overlay rastet am Bildschirmrand ein.** Du kannst es nicht mehr aus
  dem Bildschirm ziehen. Lässt du es knapp vor einem Rand los, springt es
  an den Rand. Angeregt von Kuehlwagen
- **Tasten F13 bis F24 für die Tastenkürzel.** Die Auswahl der Kürzel
  reicht jetzt bis F24. Angeregt von Kuehlwagen
- **Notizen mit Überschrift.** Die erste Zeile steht im Feld als
  Überschrift, weil sie der Name der Notiz ist.
- **Fehlerbericht fragt nach einem Satz.** Ohne Satz fragt der erste
  Klick auf „Absenden“ danach. Der zweite Klick schickt den Bericht
  trotzdem.
- **Übersetzung zeigt den Stand der Datei zuerst.** Die Statuszeile nennt
  zuerst den Stand der Datei, zum Beispiel „Stand 04.11.2026 13:09 für
  4.10.2-live…“. Danach kommt die Abholzeit. Die Menüzeile im Spiel heißt
  „VerseKit“ ohne Bindestrich.
- **Übersetzung bleibt, wie du sie gewählt hast.** Überschreibt ein anderes
  Programm wie SCDL die Textdatei oder die Sprache, stellt VerseKit sie
  zurück. Das passiert beim Start, alle 5 Minuten, nach dem Spiel und vor
  dem Spielstart aus VerseKit. Das Hauptfenster sieht auch ohne Overlay alle
  5 Minuten nach.
- **Spanisch von Luftwerft statt Thord82.** Die spanische Übersetzung von
  Thord82 wird nicht mehr angeboten. Hattest du sie gewählt, wechselt
  VerseKit auf die spanische Übersetzung von Luftwerft. Thord82 bleibt auf
  der Danke-Seite. Luftwerft steht dort bei den Übersetzungen vorn.
- **Abschnittstitel in der Akzentfarbe.** Die kleinen Titel über den
  Karten haben jetzt die Akzentfarbe des Farbschemas.
- **Startmenü und Ablagesymbol unter Linux.** Der Startmenü-Eintrag steht
  nur noch unter „Spiele“. Der Hilfetext zum Ablagesymbol sagt, dass
  Schließen dort das Hauptfenster beendet.

### Behoben

- **Fremde Textdatei wird ersetzt.** Lag eine fremde global.ini im
  Spielordner, zum Beispiel selbst geladene StarStrings, ließ VerseKit sie
  liegen. Jetzt ersetzt es sie durch die gewählte Datei und sichert die
  fremde daneben. Gemeldet von SirFrog [KRT]
- **Englisch aus dem Spiel.** Die Auswahl holt immer die englische
  Originaldatei, auch wenn schon eine andere englische Datei im
  Spielordner lag. Die alte Datei bleibt als Sicherung daneben.
- **Mausrad über der Contested-Karte.** Das Mausrad scrollt die Seite
  wieder. Strg + Mausrad zoomt die Karte. Nach einem Klick in die Karte
  zoomt das Mausrad allein, bis der Zeiger sie verlässt. Gemeldet von |TSA*
  Shockwave

## v5.0.2 - 2026-11-04

> Der Bauplan-Abschnitt unter einer Beschreibung bleibt kurz, auch wenn
> sich viele Varianten eines Gegenstands diese Beschreibung teilen.

### Verbessert

- **Kürzerer Bauplan-Abschnitt bei vielen Varianten** — Viele Waffen und
  Rüstungen zeigen im Spiel für alle Lackierungen dieselbe Beschreibung.
  Bisher stand dort für jede Variante eine eigene Zeile, und bei sieben
  Varianten rutschte die Qualität aus dem sichtbaren Bereich. Ab vier
  Varianten zählt VerseKit sie jetzt („Bauplan: [  ] 6 Varianten fehlen —
  aus …“), eine einzelne vorhandene oder fehlende Variante steht weiter mit
  Namen da. Ganz ausblenden lässt sich der Abschnitt wie bisher unter
  Spiel-Einstellungen › Spiel › „Bauplan-Angaben in den Beschreibungen“.
  Angeregt von TomLov

## v5.0.1 - 2026-11-03

> Baupläne mit einem Kürzel vor dem Namen landen wieder im Katalog, und
> eine ältere deutsche Übersetzung steht nicht mehr zur Auswahl.

### Verbessert

- **Eine deutsche Übersetzung weniger** — Eine ältere deutsche Übersetzung
  wird nicht mehr angeboten. Hattest du sie gewählt, wechselt VerseKit beim
  nächsten Auffrischen von selbst auf die deutsche Übersetzung von
  Luftwerft.

### Behoben

- **Baupläne mit Kürzel vor dem Namen** — Wurde ein Bauplan gefunden,
  während eine Übersetzung mit Kürzeln wie `[CIV-S2-A]` oder `[E-S1]` vor
  den Namen installiert war, stand er als „nicht im Katalog“. VerseKit
  erkennt diese Namen jetzt. Gemeldet von George_Rotfuchs

## v5.0.0 - 2026-11-02

> VerseKit 5.0 ist neu gebaut, in Rust. Es ist schneller und läuft als ein
> Programm unter Windows und Linux. Alles, was 4.12 konnte, ist drin, dazu
> das Neue aus dieser Liste.

> [!important]
> **Was 5.0 noch nicht kann**
> - Beim Scannen fehlt im Overlay noch die Zeile „Die Einheit sucht: …“.
> - Ein neuer Bauplan geht erst mit dem 5-Minuten-Takt ans Basetool, nicht
>   sofort.
> - „In die Mitte holen“ setzt nur die Lage zurück, nicht die Größe.
> - Linux ist weniger erprobt als Windows: Ablagesymbol, Autostart und der
>   Startmenü-Eintrag haben Einschränkungen.
>
> Der Umstieg von 4.12 läuft über das normale Update, deine Daten werden
> vorher gesichert. 4.12 bleibt über den Tag v4.12.0 abrufbar.

### Neu

- **Einkaufskorb aus den Shops** — In Shops legst du jedes Teil mit einer
  Menge in die Einkaufsliste, zum Beispiel eine ganze FPS-Ausrüstung. Die
  Einkaufsliste rechnet die Kosten zusammen, zeigt zu jedem Teil alle
  Einkaufsorte und plant die Route mit den wenigsten Stopps. Unterwegs
  hakst du jeden Stopp ab. Eine Zusammenstellung speicherst du als Vorlage
  unter einem Namen (etwa „FPS-Set Schwer“) und lädst sie später wieder.
  Vorgeschlagen von Katschaeng (KRT)
- **Hangar-Exporter für Firefox wird mitgeliefert** — Der Installer legt
  die von Mozilla signierte Erweiterung von Drachennarr gleich mit ab. Auf
  der Hangarseite und im Einrichtungsassistenten gibt es je einen Knopf
  für Firefox, Chrome und Edge.
- **Käufe im Laden landen als Vorschlag in Mein Lager** — Was du im Spiel
  im Laden kaufst, schlägt dir Mein Lager unter „Laut Log neu“ zum
  Übernehmen vor, mit dem Preis je Stück. Du übernimmst oder verwirfst
  jeden Kauf einzeln oder alle auf einmal und kannst es zurücknehmen;
  gebucht wird nie von allein. Stationen, die das Spiel kürzer schreibt als
  deine Ortsliste (etwa „Checkmate“ für „Checkmate Station“ oder „Pyro
  Gateway“), findet VerseKit selbst in der Liste. Ein Ort, den die Liste
  noch nicht kennt, kommt beim Übernehmen in deine Ortsliste, und ein Kauf
  ohne Ort wird ohne Ort gebucht; beides steht vorher am Knopf.
  Zurücknehmen nimmt auch den neuen Ort wieder heraus. Der Block lässt
  sich einklappen, und Art, Ort und Suche stehen direkt über der Liste und
  filtern auch die Vorschläge. Die Statistik zeigt, was du im Laden
  ausgegeben hast. Unter Einstellungen › Erkennung lässt sich das
  abschalten.
- **Die Sicherung nimmt deine Steuerung mit** — Zur Sicherung gehören jetzt
  auch deine aktive Belegung und die gespeicherten Steuerungsprofile aus dem
  Spielordner. Beim Einspielen fragt VerseKit getrennt, ob die Profile
  zurückgelegt werden und ob auch die aktive Belegung ersetzt wird. Bei
  laufendem Spiel passiert nichts, und vorher entsteht immer eine Kopie.
- **Sichern mit einem Klick** — Auf der Seite Sichern & Zurücksetzen führen
  „Sicherung erstellen“ und „Sicherung einspielen“ direkt zum Dialog. Die
  Kachel Sicherung in der Übersicht hat den Link „Jetzt sichern“.
- **Scanner erkennt ROC, Handabbau und Asteroiden mit mehreren Brocken** —
  Die Scan-Signatur zeigt wieder ROC/Boden und Handabbau, und bei Asteroiden
  zählt der Scanner die Brocken, zum Beispiel „2× Asteroid (C-Type)“ bei
  9400.
- **Infozeile zur Werkbank auf der Seite Herstellung** — Unter dem Kopf der
  Seite steht eine Zeile mit den Grenzen der Werkbank, zum Beispiel
  „Fabrikator: 2 in Arbeit, 4 wartend, 10 im Verlauf · Zerlegen 4/4“.
- **Streamer-Modus** — Unter Einstellungen › Allgemein › Datenschutz
  schaltest du ihn an. Spielername, Pfade, Org und Einheit, Basetool-Name
  und Gerätecodes erscheinen dann als „[Geschwärzt]“, auf jeder Seite und im
  Overlay. Solange er an ist, zeigt die Kopfzeile den Knopf „Streamer-Modus
  an“. Ab Werk ist er aus. Die Kopieren-Knöpfe kopieren weiter den
  Klartext.
- **Das Overlay klappt bei den Ereignissen auf, die du wählst** — Unter
  Einstellungen › Overlay legst du je Ereignis fest, ob es das Overlay
  aufklappt: Bauplan, Scanner-Treffer, Auftrag, fertige Raffinerie und
  Katalogeintrag. Ab Werk klappt nur der Bauplan auf, wie in 4.12.
  Vorgeschlagen von MindBurnt [R/SC]
- **Baupläne nach Zeitraum** — Die Bauplan-Liste hat den Filter „Erhalten“
  mit heute, 7 Tage, 14 Tage und dieser Monat. Dann steht die Liste flach,
  neueste zuerst, jede Zeile mit Datum und Quelle. Ein Klick auf „+N diese
  Woche“ in der Kachel Baupläne öffnet die Liste dieser Woche; die Kachel
  zeigt auch heute und diesen Monat.
- **Shader-Cache: nur alte löschen** — Unter Spiel-Einstellungen ›
  Shader-Cache löscht „Nur alte Shader löschen“ die Ordner älterer
  Star-Citizen-Versionen; installierte und unklare Ordner bleiben stehen.
  „Alles löschen“ bleibt die zweite Wahl. Jede Fundstelle hat einen
  Schalter mit Größe, danach zeigt ein Fenster, was frei wurde. Läuft das
  Spiel, wird nichts gelöscht.
- **Deine Daten werden vorher gesichert.** Beim ersten Start von VerseKit 5
  sichert das Programm deine Daten aus 4.12 samt Steuerung im Ordner
  „Sicherungen“ deines Datenordners, bevor es irgendetwas ändert. Klappt
  das nicht, etwa weil Platz fehlt, startet VerseKit nicht weiter und
  bietet „Erneut versuchen“, „Ordner wählen“ und „Beenden“. Danach sagt
  dir die Übersicht einmal, wo die Sicherung liegt.
- **Linux: Startmenü, Ton und Systemmeldung** — Unter Einstellungen ›
  Allgemein trägst du VerseKit ins Startmenü ein oder nimmst es wieder
  heraus; ein Update zieht Name und Symbol des Eintrags nach, und der
  Eintrag des SC BP Watcher wird übernommen. Der Signalton kommt über die
  Klänge deines Desktops, die Systemmeldung über `notify-send`; fehlt es,
  sagt die Einstellung das. Den Spielordner findet VerseKit jetzt auch bei
  Heroic, Bottles als Flatpak und Steam mit Proton. Unter Wayland steht
  unter der Tastenkombination ein fertiger Befehl zum Kopieren für ein
  Kürzel deines Desktops. Ablagesymbol und Scanner gibt es nur unter
  Windows, die Einstellung sagt das.
- **Info-Leiste über dem Spiel:** Eine eigene schmale Leiste zeigt Shard,
  deine FPS, Server-FPS und Spieler, beim Bergbau rechts das
  Scanner-Ergebnis, und in der Mitte steht das Suchfeld der Handle-Suche.
  Du schaltest sie unter „Einstellungen › Overlay“ ein. Bei offenem
  Schloss ziehst du sie an ihren Platz, VerseKit merkt ihn sich.
  Vorgeschlagen von Shockwaffel (KRT)
- **Handle-Suche:** Ein Handle im Suchfeld der Info-Leiste öffnet eine
  Karte über dem Spiel, wie bei der Handle Query von Kuehlwagen (KRT), dem
  Vorbild dieser Suche. Im Hauptfenster hat die Suche eine eigene Seite mit
  Name, Orgs, Rang, SID und Profil; Enter sucht, Strg+Enter holt neu.
  Jeden Handle stufst du als freundlich, neutral oder feindlich ein, die
  Liste lässt sich exportieren und einspielen, und ein Log-Monitor zeigt,
  wer dir im Spiel begegnet. Vorgeschlagen von Shockwaffel (KRT)
- **Spieler auf Shard und Server:** Unter Einstellungen › Overlay ›
  Info-Leiste schaltest du deine FPS, die Server-FPS und die Spieler auf
  Shard und Server einzeln ein. Die Werte liest VerseKit aus dem Spielbild,
  sie bleiben auf deinem Rechner. Vorgeschlagen von Shockwaffel (KRT)
- **Org-Mitglieder und Verlauf:** Ein Klick auf eine Organisation in der
  Handle-Suche zeigt ihre Mitglieder, ein Klick auf ein Mitglied sucht es.
  Die zuletzt gesuchten Handles stehen im leeren Suchfeld. Vorgeschlagen
  von Shockwaffel (KRT)
- **Größe von Overlay und Leiste:** Overlay und Info-Leiste lassen sich
  größer stellen als das Hauptfenster, von 100 bis 200 %. Vorgeschlagen
  von Shockwaffel (KRT)
- **Notnamen für Teile ohne Spieltext:** Liefert das Spiel für ein Teil
  keinen Namen (drei Radare), trägt VerseKit einen Notnamen ein, damit der
  Bauplan-Hinweis auch dort steht.
- **Linux mit KDE: Overlay ohne Startzusatz:** Im Vollbild liegt das
  Overlay von selbst über dem Spiel, ein Startzusatz ist nicht mehr nötig.

### Verbessert

- **Zurück zur Ergebnisliste in Shops** — Wer in Shops ein Teil öffnet,
  kommt mit „Zurück zur Ergebnisliste“ oder dem Zurück-Pfeil oben wieder
  zur Liste. Suchtext und Filter bleiben dabei stehen. Vorgeschlagen von
  Katschaeng (KRT)
- **Suchzeilen fallen auf** — Jede Suche hat jetzt einen grünen Rand, eine
  Lupe und einen helleren Grund, beim Hineinklicken wird der Rand voll grün.
  So findest du sie auf jeder Seite sofort. Vorgeschlagen von P6 (KRT)
- **Notizen: die Liste nutzt das ganze Fenster** — Die Liste der Zettel
  reicht bis zum unteren Fensterrand und wächst mit dem Fenster; bei vielen
  Zetteln rollt sie.
- **Übersetzungen alle 5 Minuten geprüft** — VerseKit sieht alle 5 Minuten
  nach einer neuen Übersetzung, auch nach einem Patch. Die Statuszeile zeigt
  jetzt dazu, wann sie zuletzt geholt wurde, zum Beispiel „Stand 16.09.2026
  · geholt heute 14:30 · aktuell, nachgesehen heute 14:35“.
- **Schließen versteckt das Hauptfenster** — Das X schließt das Hauptfenster
  nur noch, VerseKit läuft weiter. Zurück holst du es über das Symbol neben
  der Uhr, das Zahnrad im Overlay oder einen zweiten Start. Ohne laufendes
  Overlay, während eine Sicherung geschrieben wird und bei Update oder
  Neustart beendet sich VerseKit wie bisher.
- **Einkaufsroute per Maus sortieren** — Die Stopps der Einkaufsroute
  ziehst du am Griff links in die gewünschte Reihenfolge; eine Linie zeigt
  das Ziel. Die Pfeile bleiben für die Tastatur.
- **Farbschema KRT** — Unter der Kopfleiste läuft eine orange Linie, die
  Farben folgen der Vorlage von greluc (KRT).
- **Overlay und Hauptfenster schreiben nicht mehr durcheinander** — Läuft
  beides gleichzeitig, warten die Programme beim Speichern aufeinander,
  damit kein Eintrag verloren geht.
- **Karten in Contested Zones bleiben im Rahmen** — Mausrad und Ziehen
  lassen die Karte nicht mehr aus dem Rahmen laufen, der kleinste Zoom zeigt
  die ganze Karte. Ein Doppelklick stellt die ganze Karte wieder her.
- **Basetool auf einer Testkopie: dein Schlüssel bleibt** — Läuft VerseKit
  mit einer Kopie deiner Daten (`--daten`) und dem Schlüssel deiner echten
  Installation, löscht „Trennen“ nur die Anmeldung der Kopie, nie den
  Schlüssel. Für Prüfläufe gegen das Basetool begrenzt
  `VERSEKIT_BASETOOL_WRITE_MAX` die Änderungen des ganzen Laufs (`0` holt
  nur), und `VERSEKIT_BASETOOL_JOURNAL=1` schreibt jede Anfrage ohne Inhalt
  mit Zeit, Status und Größe nach `Diagnose\basetool-anfragen.log`.
- **Updates kommen von selbst** — VerseKit sieht alle zehn Minuten nach
  einer neuen Version, lädt sie mit Prüfsumme und spielt sie ein, sobald
  Star Citizen zu ist. Die Schalter „Nach neuen Versionen sehen“ und
  „Updates automatisch einspielen“ aus 4.12 gibt es nicht mehr; wer sie
  dort ausgeschaltet hatte, bekommt die Updates jetzt trotzdem.
- **Überall „VerseKit“** — Startmenü, „Apps & Features“ und der Start mit
  Windows heißen jetzt VerseKit. Ein vorhandener Autostart-Eintrag wird
  übernommen; war er ausgeschaltet, bleibt er aus.
- **Eigener Account unter „Allgemein“** — Die Einstellung steht jetzt als
  erste auf der Seite „Allgemein“, die Baupläne anderer Accounts darunter.
  Der Einrichtungsassistent hat einen eigenen Schritt „Dein Account“: ein
  erkannter Account wird bestätigt, bei mehreren wählst du deinen.
- **Versionsnummer nur im Hauptfenster:** Die Leiste des Overlays zeigt
  nur noch den Namen. Vorgeschlagen von Shockwaffel (KRT)
- **Bauplan-Hinweise an fast allen Teilen:** Der Hinweis am Gegenstand im
  Spiel steht jetzt auch an Armen, Helmen und Lasern wie dem Helix II.
  Gemeldet von Shockwaffel (KRT)
- **Signatur-Fenster mit Spielbild und Suchrahmen:** Das Spielbild für den
  Suchrahmen ist deutlich größer, und beide Spielbilder wachsen mit dem
  Fenster. Das größere Bild: Vorgeschlagen von Shockwaffel (KRT)
- **Hinweisfenster:** Die Hinweise der Overlay-Knöpfe erscheinen in einem
  eigenen kleinen Fenster und werden nicht mehr abgeschnitten.
- **Grafik-Einstufung gemerkt:** Die Grafik-Seite behält die Einstufung
  deines Rechners, auch wenn das Spiel sie lange nicht mehr ins Log
  schreibt, und sagt, wann zuletzt eingestuft wurde.
- **Scanner prüft die letzte Ziffer:** Die letzte Ziffer einer Signatur
  wird auf 0 oder 5 geprüft, unbekannte Werte brauchen mehr gleiche
  Lesungen, bevor sie gelten.
- **Alte Erklärzeilen verschwinden:** Erklärzeilen aus 4.x verschwinden
  beim ersten Start aus der Einstellungsdatei.

### Behoben

- **Scanner liest blasse Ziffern** — Liest bei keinem Schwellenwert eine
  Zahl, liest der Scanner die Ziffern bei höheren Schwellen noch einmal,
  zum Beispiel eine blasse 6, die wie eine 8 aussieht. Gemeldet von
  Bushwick4711 (KRT)
- **Anti-AFK drückt deine Taste für „Visier abwischen“.** Mit HOTAS oder
  Joysticks löst Anti-AFK zuverlässig aus, ein Stick in Ruhe zählt nicht
  als Eingabe. Hast du die Aktion im Spiel umgelegt, etwa auf Alt + K,
  drückt Anti-AFK genau diese Taste, sonst Alt + X. Welche Taste gesendet
  wird, steht auf der Seite Spiel. Eine gehaltene Taste zählt nur einmal
  als Eingabe, und ob Tasten von Makro-Software zählen, stellst du dort
  selbst ein. Gemeldet von Bushwick4711 (KRT)
- **Overlay nach der Ersteinrichtung** — Am Ende des
  Einrichtungsassistenten startet das Overlay wieder. Bisher beendete es
  sich sofort, weil es das noch offene Hauptfenster für einen zweiten Start
  hielt. Beim Neustart nach dem Einspielen einer Sicherung konnte das
  ebenfalls passieren.
- **Erster Start mit `--daten` auf einem leeren Ordner.** VerseKit legt
  dort eine neue Testkopie an und richtet sie mit dem Assistenten ein.
  Bisher lief das Fenster mit Beispielwerten: ein erfundener Datenordner,
  ein Update auf 5.1, eine Spielzeit und keine Suche nach Star Citizen.
  Im Schritt Datenordner steht jetzt der Ordner der Kopie, und
  „Durchsuchen …“ sagt, dass er beim Start mit `--daten` festgelegt ist.
- **Baupläne nach einem Handle-Wechsel** — Wer seinen RSI-Handle geändert
  hatte, dessen neue Sitzungen galten als fremder Account, und die
  Baupläne daraus fehlten ohne Hinweis. VerseKit erkennt den eigenen
  Account jetzt an seiner festen Account-Nummer aus dem Spielprotokoll. Ein
  aus 4.12 übernommener Account lernt die Nummer aus einer Sitzung mit dem
  alten Handle, früher übersprungene Sitzungen werden einmal nachgelesen.
  Gemeldet von bushwick
- **Nicht gezählte Baupläne werden gezeigt** — Baupläne aus Sitzungen
  eines anderen Accounts zählen weiter nicht, VerseKit sagt aber, wie viele
  es sind: unter „Allgemein“ beim eigenen Account, auf der Übersicht an der
  Bauplan-Kachel und im Fehlerbericht. „Alle Accounts zählen“ nimmt sie
  mit. Gemeldet von bushwick
- **Kein geratener Account bei Gleichstand** — Haben zwei Accounts gleich
  viele Protokolle, legt VerseKit keinen fest und zählt alle, bis du deinen
  wählst.
- **Menüsuche findet den eigenen Account** — „Account“, „Handle“, „Konto“
  oder „Spielername“ führen zu „Allgemein › Eigener Account“. Lange Treffer
  in der Seitenleiste brechen um, statt abgeschnitten zu werden.
- **Ein zweiter Start endet nie mehr still** — Startest du VerseKit noch
  einmal, während der Einrichtungsassistent oder das Fenster der Sicherung
  beim ersten Start offen ist, holt der zweite Start dieses Fenster nach
  vorn. Bisher konnte es verdeckt liegen, und jeder weitere Doppelklick
  schien nichts zu tun. Hängt das laufende VerseKit, sagt dir eine Meldung,
  was zu tun ist. Gemeldet von Shockwaffel (KRT)
- **Beenden über das X des Overlays beendet alles:** Bisher blieb ein
  offenes Hauptfenster als Prozess stehen.
- **Knopf „Was ist neu“ öffnet die Galerie:** Unter Update & Über führte
  der Knopf bisher nicht dorthin.
- **Suchfeld nach dem Einblenden:** Nach Aus- und Einblenden der
  Info-Leiste ließ sich nicht mehr ins Suchfeld klicken.

## v4.12.5 - 2026-10-30

> Auf der Seite Übersetzung gibt es zwei neue Sprachen von Luftwerft:
> Nederlands und Português, für die Hauptinstallation und das PTU. Wer im
> Fehlerbericht ein Bild anhängt, schaltet die Zustimmung zum Senden gleich
> mit ein. Und die Bauplan-Liste bleibt nach einem Sprung aus dem
> Fortschritt nicht mehr leer.

### Neu

- **Zwei neue Übersetzungen von Luftwerft** — Nederlands und Português, je
  für die Hauptinstallation und das PTU, wählbar unter „Übersetzung“. Weil
  das Spiel nur seine eigenen Sprachen lädt, tritt Nederlands an die Stelle
  von Englisch und Português an die von Português (Brasil).

### Behoben

- **Bilder im Fehlerbericht** — wer ein Bild anhängt, schaltet damit den
  Schalter „Ich möchte den Bericht an den Entwickler senden“ gleich mit ein.
  Ohne Zustimmung nennt der Hinweis jetzt den Schalter statt eines Hakens.
  Gemeldet von John-Red
- **Auswahllisten bleiben offen** — eine aufgeklappte Liste (etwa Art oder
  Größe in der Bauplan-Liste) schließt sich nicht mehr von selbst, wenn sich
  im Fenster etwas auffrischt, sondern erst bei einer Wahl, einem Klick
  daneben oder wenn das Fenster bewegt wird.
- **Einbuchen ins Lager der Einheit** — nach der Wahl eines Gegenstands kommt
  die getippte Menge zuverlässig in der Buchung an, und alle Knöpfe des
  Formulars reagieren.
- **Leere Bauplan-Liste nach dem Fortschritt** — wer aus dem
  Bauplan-Fortschritt in die Liste springt und danach eine Art wählt
  (etwa „Ausrüstung“), sieht wieder deren Baupläne statt einer leeren Liste.

## v4.12.4 - 2026-10-29

> Wer seinen Spielernamen gewechselt hat, bekommt seine Baupläne wieder
> gezählt, auch die seitdem verpassten. Baupläne aus Sitzungen eines anderen
> Accounts zeigt die Seite Erkennung jetzt als Zahl an. Dazu liest der
> Signatur-Scanner blasse Werte, an denen er bisher scheiterte.

### Behoben

- **Baupläne nach einem neuen Spielernamen** — nach einem Wechsel des
  Spielernamens (Handle) zählt VerseKit die Baupläne wieder, auch die schon
  verpassten. Der Account wird an seiner festen Kennung erkannt, ein
  Zweitaccount bleibt getrennt. Wurden Baupläne aus Sitzungen eines anderen
  Accounts nicht gezählt, sagt das ein Hinweis auf der Seite Erkennung,
  samt dem Weg über „Alle Accounts“. Gemeldet von Bushwick4711 (KRT)
- **Signatur-Scanner liest blasse Werte** — findet er bei einem blassen
  Ortungssymbol keine sichere Zahl (etwa wenn eine 6 wie eine 8 aussieht),
  versucht er es mit strengeren Einstellungen erneut, statt nichts zu
  zeigen. Gemeldet von Bushwick4711 (KRT)

## v4.12.3 - 2026-10-28

> Der Signatur-Scanner liest die Zahl wie seit 4.12.1. Findet er dabei
> nichts Sicheres, liest er sie zusätzlich so wie bis 4.12.0. Wo er seit
> 4.12.1 schlechter las, erkennt er die Zahl so wieder. Sonst ändert sich
> nichts.

### Behoben

- **Signatur-Scanner liest wieder zuverlässig** — findet der Scanner keine
  sichere Zahl, liest er sie zusätzlich auf die Art von 4.12.0. Was er
  schon sicher liest, bleibt wie bisher, auch kleine Ziffern auf sehr
  breiten Bildschirmen. Neu angelernte Ziffern speichert er je Lesart
  getrennt. Was vor 4.12.1 angelernt wurde, gilt nur noch für die Lesart
  von 4.12.0, aus der es stammt, und stört die neue nicht mehr.
  Gemeldet von Bushwick4712 (KRT), Vorschlag von ProCodeX

## v4.12.2 - 2026-10-25

> Das Profit Basetool hat seine Anmelde-Adresse geändert. Mit dieser Fassung
> verbindet sich VerseKit wieder. Einmal neu anmelden ist nötig, alte
> Anmeldungen nimmt das Basetool nicht mehr an. Sonst ändert sich nichts.

### Behoben

- **Basetool verbindet sich wieder** — VerseKit nutzt die neue
  Anmelde-Adresse des Profit Basetools. Nach dem Update einmal auf der Seite
  Basetool neu anmelden.

## v4.12.1 - 2026-10-25

> Der Signatur-Scanner liest kleine Ziffern jetzt auch auf sehr breiten
> Bildschirmen richtig: Eine „56,000" wird nicht mehr als „16,000" gelesen.
> Sonst ändert sich in dieser Fassung nichts.

### Behoben

- **Signatur-Scanner liest kleine Ziffern richtig** — auf sehr breiten
  Bildschirmen (etwa 3840 × 1080) wurden kleine Ziffern verwechselt, zum
  Beispiel 56,000 als 16,000. Jetzt stimmen die Werte. Gemeldet von ProCodeX

## v4.12.0 - 2026-10-19

> Verse-Kit reagiert spürbar flotter: Mein Lager und Lager der Einheit
> bauen sich nicht mehr bei jedem Klick komplett neu auf, und das Overlay
> ruckelt beim Verschieben nicht mehr, auch wenn im Hintergrund gerechnet
> wird. Auch aus dem Bearbeiten-Feld in Mein Lager lässt sich ein Posten
> jetzt ins Lager der Einheit geben, und Edelsteine stehen nicht mehr als
> „Pflanze" da.

### Verbessert

- **Overlay und Seitenwechsel flüssiger** — Overlay und Hauptfenster
  ruckeln beim Verschieben und Vergrößern nicht mehr, auch wenn im
  Hintergrund gerechnet wird, und Seitenwechsel gehen schneller. Solange du
  klickst, ziehst oder die Maus im Hauptfenster bewegst, hakt nichts mehr
  dazwischen. Gemeldet von greluc (KRT)
- **Mein Lager baut sich nicht mehr bei jedem Klick neu auf** — Gruppen
  auf- und zuklappen, einen Posten zum Bearbeiten anklicken, Abbrechen und
  das Teilen-Feld öffnen oder schließen ändern nur noch die betroffene
  Zeile; die Liste bleibt stehen. Im Bearbeiten-Feld gibt es dazu den Knopf
  „Ins Lager der Einheit geben" bzw. „Zurücknehmen", wo das am Posten geht.
  Unter der Liste steht jetzt „Verkaufswert höchstens" mit aUEC.
- **Lager der Einheit baut sich nicht mehr bei jedem Klick neu auf** —
  Posten auf- und zuklappen, Buchungsfelder und das Einbuchen-Feld öffnen,
  Abbrechen und Hinweise beim Ausfüllen ändern nur noch die betroffene
  Stelle; die
  Liste und das schon Eingetippte bleiben stehen.

### Behoben

- **Mein Lager: Edelsteine stehen nicht mehr als „Pflanze" da** — mit
  Basetool-Abgleich wurden Aphorite, Beradom, Dolivine, Feynmaline, Glacosite,
  Janalite und Ouratite als Pflanze geführt. Jetzt stehen sie wieder als
  Mineral bzw. Erz. Gemeldet von P6 (KRT)

## v4.11.2 - 2026-10-19

> Im Hangar entstehen keine Doppel mehr, wenn Schiffe aus dem Basetool
> und dieselben aus einer JSON- oder CSV-Datei zusammenkommen, und die
> Versicherung kommt im Basetool an. Dazu liest der Signatur-Scanner ab
> Werk deutlich mehr — dank eingesandter Scan-Bilder.

### Verbessert

- **Signatur-Scanner liest ab Werk deutlich mehr** — die mitgelieferten
  Ziffernmuster sind um eingesandte Scan-Bilder erweitert. Bei diesen Bildern
  stieg die Trefferzahl ohne eigenes Anlernen von 10 auf 22 von 32, und
  „6,340" wird nicht mehr als 6,740 gelesen. Mit Scan-Bildern von
  Aeternitas26 (KRT) und P6 (KRT)
- **Hangar-Import mit dem Basetool-Abgleich: Hinweis beim Import** — dort
  steht nun, dass das Basetool Vorrang hat: Der Import ergänzt bei Schiffen
  von dort nur, was fehlt. Gemeldet von P6 (KRT)

### Behoben

- **Hangar: kein Doppel mehr nach Import und Basetool-Abgleich** — Schiffe,
  die aus dem Basetool kamen, und dieselben Schiffe aus der JSON- oder
  CSV-Datei standen zweimal im Hangar und gingen danach auch zweimal ins
  Basetool. Jetzt wird daraus ein Schiff, auch bei schon vorhandenen
  Doppeln, und ins Basetool geht je Schiffstyp nur eines. Ein übrig
  gebliebenes zweites Schiff im Basetool wird zum Entfernen angeboten, nicht
  still gelöscht. Gemeldet von P6 (KRT)
- **Basetool: Versicherung kommt an und bleibt** — wurde der Hangar im
  Basetool gelöscht, legte der nächste Abgleich Schiffe ohne Versicherung
  neu an. Das passiert nicht mehr. Ohne Stand vom letzten Abgleich (beim
  ersten Verknüpfen oder nach neuem Verbinden) gilt eine im Basetool
  eingetragene Versicherung, statt einen Abgleich später überschrieben zu
  werden; fehlt sie dort, geht die aus Verse-Kit hinaus. Gemeldet von P6
  (KRT)
- **Fehlerbericht: verschobener Dokumente-Ordner wird geschwärzt** — liegt
  der Dokumente-Ordner nicht im Benutzerordner, etwa auf einem anderen
  Laufwerk, stand sein Pfad bisher samt Namen im Bericht. Jetzt steht dort
  `<dokumente>`.

## v4.11.1 - 2026-10-18

> Eine Fehlerbehebung: Der Filter „weg beim Aufsteigen" in der
> Bauplan-Liste lässt Verse-Kit nicht mehr einfrieren.

### Behoben

- **Bauplan-Liste: „weg beim Aufsteigen" friert nicht mehr ein** — der
  Filter ging für jeden fehlenden Bauplan alle Aufträge einzeln durch, und
  die Liste stand dabei viele Sekunden still. Jeder weitere Klick auf den
  Filter in der Zwischenzeit hängte dieselbe Wartezeit noch einmal an, bis
  Verse-Kit nicht mehr reagierte. Jetzt steht die Liste mit diesem Filter
  sofort da. Gemeldet von Drachennarr

## v4.11.0 - 2026-10-18

> Seiten öffnen deutlich schneller, wenn du zu ihnen zurückkommst, und
> Zurück und Vor bringen dich wie im Browser zur zuletzt besuchten Seite. Im Hangar stehen mitgelieferte Beiboote wie die Skylark der
> Centaurus jetzt mit drin. Und der Abgleich mit dem Basetool läuft ruhiger:
> Eine Massenänderung, die auf deine Bestätigung wartet, geht nicht mehr alle
> paar Minuten neu hinaus.

### Neu

- **Beiboote im Hangar** — nach dem Import stehen mitgelieferte Fahrzeuge
  wie die Skylark der Constellation Mk V Centaurus oder die P-52 Merlin der
  Mk IV Andromeda mit im Hangar, gekennzeichnet als „laut Katalog". Jeder
  Eintrag stützt sich auf eine Angabe von RSI; was der Pledge selbst nennt,
  wird nicht doppelt eingetragen.
- **Zurück und Vor wie im Browser** — zwei Pfeile oben links neben der
  Versionsnummer blättern durch die zuletzt besuchten Seiten, ebenso Alt +
  Pfeil links/rechts und die Seitentasten der Maus. Ein Pfeil ist grau, wenn
  es in seine Richtung nichts gibt. Vorgeschlagen von Morkhan (KRT)

### Verbessert

- **Fehlerbericht mit Anti-AFK** — der Bericht nennt jetzt, ob Anti-AFK an
  ist, wie oft es gedrückt hat und warum es zuletzt abgeschaltet wurde.
- **Übersetzung holen, ohne dass das Fenster einfriert** — Textquelle
  wählen, eigene Adresse übernehmen, nach Neuem suchen und einen Nebenkanal
  holen laufen jetzt im Hintergrund. „Absenden" packt auch die Scan-Bilder
  im Hintergrund.
- **Seiten öffnen schneller** — Mein Lager, Was ich farmen muss,
  Einkaufsliste, Grafik und Geänderte Spielwerte bauen sich beim
  Wiederkommen nur noch neu auf, wenn sich ihre Daten geändert haben; die
  Übersicht baut nur noch ihre Kacheln neu. Geänderte Spielwerte fragt erkul
  dabei im Hintergrund, statt den Seitenwechsel warten zu lassen. Katalog,
  Rezepte und Rechnerangaben werden nicht mehr bei jedem Seitenwechsel neu
  gelesen; das macht auch das erste Öffnen vieler Seiten schneller.
- **Lager der Einheit: Mitgliederliste nur noch, wo du Logistiker bist** —
  das Basetool sagt jetzt bei jeder Einheit selbst, ob du dort Logistiker
  bist. Verse-Kit ruft die Mitgliederliste nur noch für diese Einheiten ab,
  statt alle paar Minuten jede Einheit durchzuprobieren; im Basetool-Log
  steht dafür keine Absage mehr. Die Rolle wird jetzt auch erkannt, wenn
  Buchen aus ist. Mit einem älteren Basetool fragt Verse-Kit wie bisher.
  Vorgeschlagen von greluc (KRT)

### Behoben

- **Nur noch ein Verse-Kit zugleich** — zwei schnelle Starts hintereinander
  öffnen kein zweites Verse-Kit mehr; der zweite holt das laufende nach
  vorn. Unter Windows konnten bisher zwei nebeneinander laufen.
- **Fehlerbericht: Mein Lager vollständig** — die Zeile zählt jetzt
  Rohstoffe, Waren und Items und klebt nicht mehr an ihrer Beschriftung.
- **Einstellungen nach dem Update-Neustart** — ist die Einstellungsdatei
  beim Start kurz gesperrt, wartet Verse-Kit einen Moment und liest sie
  erneut, statt mit Standardwerten zu starten.
- **Basetool: eine zurückgehaltene Massenänderung wird nicht mehr alle paar
  Minuten neu geschickt** — hält das Basetool eine große Änderung an
  Lager, Bauplänen oder Hangar zurück, bis du sie im Browser bestätigst,
  wartet Verse-Kit mit diesem Bereich, statt sie bei jedem Abgleich neu zu
  senden, und zeigt den Knopf zur Bestätigung beim jeweiligen Bereich. Dein
  Bestätigungslink bleibt so gültig; auch Teilen in Mein Lager wartet so
  lange. Läuft die Bestätigung ab, schickt „Jetzt abgleichen" sie noch
  einmal. Gemeldet von greluc (KRT)
- **Basetool-Lager: ein Ort außerhalb des Ortskatalogs leert keine Posten
  mehr** — steht ein Ort nicht mehr im Ortskatalog des Basetools, bleiben
  die Posten dort im Basetool unverändert, statt auf 0 gesetzt zu werden.
  Gemeldet von greluc (KRT)
- **Mein Lager: fehlende Aufteilung wird nachgeholt** — kennt Verse-Kit zu
  einem Posten noch nicht, wie viel davon in der Einheit liegt, holt der
  Abgleich einmal am Tag den vollen Stand des Basetools, statt den Posten
  weiter als ganz persönlich zu zeigen.
- **Steuerung, „Deine Geräte"** — wer die Sticks ansteckt und danach das
  Spiel startet, sieht sie jetzt mit ihrer Nummer als „bereit", sobald das
  Spiel sie eingetragen hat. Bisher blieben sie auf „ohne Nummer" stehen,
  bis man die Seite neu öffnete. „Neu angesteckt" nennt außerdem alle
  angesteckten Geräte statt nur des letzten, abgezogene stehen in einer
  eigenen Zeile.

## v4.10.0 - 2026-10-18

> Rohstoff- und Handelslager sind jetzt ein Lager: **Mein Lager** unter
> Flotte & Logistik, mit den Reitern Material und Items. Dort lassen sich
> auch Rüstung, Waffen oder Artefakte eintragen und mit dem Basetool ins
> Lager der Einheit geben. Die Seitenleiste ist aufgebaut wie im Basetool
> und lässt sich filtern, und ein neuer Knopf im Overlay hält dich im Spiel,
> wenn du kurz weg bist.

### Neu

- **Anti-AFK (nur Windows)** — ein neuer Knopf in der Overlay-Leiste drückt
  alle fünf Minuten einmal Linke Alt + X (Visier abwischen), damit Star
  Citizen dich nicht wegen Untätigkeit hinauswirft. Gesendet wird nur,
  solange das Spiel im Vordergrund ist und du so lange weder Tastatur, Maus
  noch Joystick, HOTAS oder Gamepad benutzt hast. Standardmäßig aus und
  nach jedem Start wieder aus; grün heißt an. Angeregt von Blackd0g84 (KRT)
- **Seitenleiste wie im Basetool** — die Gruppen heißen und stehen wie in
  der Seitenleiste des KRT Profit Basetools: Baupläne, Flotte & Logistik
  (Hangar, Wunschliste, Mein Lager, Lager der Einheit), Herstellung, Abbau &
  Bergung, Handel, Beschaffung (Bedarf der Einheit, Einkaufsliste),
  Statistik und Einstellungen mit „Verbindung & Abgleich". Ausgeschaltete
  Module blenden ihre Reiter aus, leere Gruppen verschwinden.
- **Menü filtern** — ein Feld unter der Übersicht: Tippen lässt nur passende
  Einträge stehen, ihre Gruppen offen; Enter öffnet den ersten Treffer,
  Escape leert das Feld.
- **Items von Hand eintragen** — in „Mein Lager" neben Rohstoff und Ware
  jetzt auch Gegenstände aus der Warenliste: Artefakte, Rüstung, Kleidung,
  Waffen, Komponenten, Medaillen … mit Stückzahl und Ort. Der Abgleich mit
  dem Basetool findet sie über ihre Kennung, nicht über den Namen.
- **Mein Lager** fasst Rohstofflager und Handelslager zusammen. Oben die
  Reiter Material und Items, darunter Filter nach Art (Erz, Raffiniert,
  Mineral, Handelsware, Schiffskomponente, Rüstung …), Ort und Zweck (zum
  Herstellen oder zum Verkaufen) und eine Suche. Eintragen, Raffinerie-Ausbeute
  und Bildschirm lesen, Sichern und Löschen sind als Klappbereiche dabei; alle
  Posten bleiben, wo sie waren.
- **Ins Lager der Einheit geben und zurücknehmen** — mit Verbindung zum
  Basetool tragen eigene Posten in „Mein Lager" einen Knopf, der Ware oder
  Items in das Lager einer deiner Einheiten gibt; du bleibst der Besitzer.
  Zurücknehmen geht genauso. Ein Umschalter Alle / Persönlich / Gemeinsam
  zeigt, was davon wo liegt; ein geteiltes Item zählt dabei nie doppelt.
- **Klasse, Größe und Grad an Gegenständen** — in beiden Lagern steht am
  Item das Kürzel wie `(Mil/3/A)`, ohne Netz und ohne Basetool.

### Verbessert

- **Raffinerie-Ausbeute versteht „Stk"** — `Stk`, `Stk.`, `Stück`, `pcs`
  oder `pc` am Zeilenende (auch direkt an der Zahl, `5Stk`) heißt: die Menge
  ist eine Stückzahl. Stückware mit cSCU oder SCU dahinter zählt weiter in
  Stück, jetzt mit Hinweis; SCU-Ware mit Stück-Wort wird nicht übernommen,
  der Grund steht dabei, und die Zeile bleibt nach dem Übernehmen im Feld
  stehen. Die Vorschau schreibt Stückware in Stück.
- **Gegenstände wie TS-2 oder FR-66** stehen jetzt unter Items mit ihrer
  Art statt als „1 Stück" in der Handelsware.
- **Lager der Einheit ist kompakter** — wie Mein Lager mit den Reitern
  Material und Items, Filter nach Art und Ort und einer Zeile je Posten mit
  Art, Kürzel, Ort, Qualität und Menge; aufgeklappt eine Zeile je Besitzer,
  die sechs Buchungen als Symbole mit Erklärtext beim Überfahren. Mengen
  stehen in beiden Lagern im selben Format.
- **Die Warenliste wartet nicht mehr** — sie liegt dem Programm bei und wird
  im Hintergrund aufgefrischt, statt beim ersten Öffnen des Formulars
  geholt zu werden.
- **Lager löschen nach einem Patch** räumt die Ware und die Items getrennt,
  je mit eigener Rückfrage.
- Wer Rohstoff- oder Handelslager schon benutzt hat, sieht in Mein Lager
  einmal einen Hinweis, wo beides jetzt liegt. Angeheftete Karten und alle
  Sprünge zu den alten Seiten führen nach Mein Lager.

### Behoben

- **Steuerung: Änderungen bei laufendem Spiel gingen verloren** — Star
  Citizen überschrieb sie beim Beenden. Belegen, Zurücksetzen, Einlesen,
  Kennungstausch, Achsen & Kurven, Gerätesätze und das Zurückholen der
  Steuerung aus einer Sicherung schreiben jetzt nichts, solange das Spiel
  läuft, und sagen, dass es erst geschlossen werden muss.
- **Sicherungen stapelten sich im Profilordner des Spiels** — Verse-Kit
  behält dort je Datei nur noch die zehn neuesten eigenen Sicherungen und
  räumt ältere beim nächsten Speichern weg.

## v4.9.1 - 2026-10-17

> Die Warenauswahl beim Einbuchen findet jetzt, was man sucht: Wer „TS-“
> tippt, bekommt den TS-2 ganz oben statt irgendwo unter tausend Treffern.
> Die Liste ist beim ersten Mal schneller geladen, und Komponenten wie der
> MegaFlux lassen sich wieder buchen.

### Behoben

- **Warenauswahl zeigte den Gesuchten nicht** — „TS-“ lieferte über
  tausend Treffer, weil es in vielen Namen steckt. Jetzt stehen Namen, die
  mit dem Getippten beginnen, oben, danach solche mit passendem Wortanfang.
- **„Keine Ware mit diesem Namen“, obwohl die Liste noch lud** — bis sie
  da ist, steht jetzt der Ladehinweis. Das erste Laden geht etwa viermal so
  schnell.
- **MegaFlux und ähnliche Komponenten wurden abgelehnt** („passt auf
  mehrere Waren“), obwohl sie aus der Liste gewählt waren. Gebucht wird
  jetzt über die eindeutige Kennung des Basetools.
- **Einbuchen-Formular ging zu oder baute sich mehrfach neu auf** — der
  Abgleich mit dem Basetool zeichnete die ganze Seite bei jeder Meldung
  neu. Jetzt bleibt das offene Formular samt Getipptem stehen; nur die
  Liste darunter wird erneuert, wenn sich wirklich etwas geändert hat.

## v4.9.0 - 2026-10-17

> Einbuchen ins Lager der Einheit geht jetzt per Auswahlliste: Rüstung,
> Waffen, Komponenten und Waren antippen, Verse-Kit klärt den Namen vorher mit
> dem Basetool. Das Overlay darf über dem Spiel bleiben, denn in der Ego-Sicht
> und im Flug reicht es Maus und Klicks einfach durch. Und Edelsteine aus der
> Raffinerie kommen wieder in voller Stückzahl im Lager an.

### Verbessert

- **Warenauswahl beim Einbuchen ins Lager der Einheit** — das Feld „Ware"
  ist jetzt eine Auswahlliste mit den Gegenständen und Waren von UEX:
  Rüstungen, Waffen, Komponenten, Kleidung, Verbrauchsgüter, Rohstoffe und
  Handelswaren. Tippen filtert die Liste, rechts steht die Art. Eine
  ausgewählte Ware stellt Stück oder SCU passend ein. Vor dem Buchen wird
  die Ware beim Basetool nachgeschlagen: Ist sie nicht eindeutig, stehen die
  passenden Treffer samt Art zum Anklicken da; kennt das Basetool sie nicht
  oder passt Stück/SCU nicht, geht keine Buchung hinaus.
- **Besitzer beim Einbuchen** — vorausgewählt ist jetzt der eigene
  Spielname statt des ersten Mitglieds der Liste.

### Behoben

- **Overlay schluckt im Spiel Blick und Schuss** — in der Ego-Sicht und im
  Flug versteckt Star Citizen den Mauszeiger, er wandert aber weiter. Fuhr er
  über das Overlay, landeten Mausbewegung und Klicks dort statt im Spiel.
  Jetzt reicht das Overlay alles durch, solange der Zeiger versteckt ist, und
  ist wie gewohnt bedienbar, sobald er sichtbar ist (mobiGlas, Menüs,
  Desktop). Das Schloss braucht es dafür nicht; abschaltbar unter
  Einstellungen → Overlay.
- **Edelsteine aus der Raffinerie-Ausbeute um den Faktor 100 zu klein** —
  Stückware wie Glacosite, Dolivine oder Feynmaline landete aus dem Feld
  „Raffinerie-Ausbeute eintragen" als Hundertstel im Lager (5 Stück wurden
  0,05). Jetzt kommt die Stückzahl so an, wie sie eingetippt ist, auch mit
  angehängtem cSCU oder SCU.
- **Gütegrad fehlte im Namen von rund hundert Komponenten** — steht in der
  Beschreibung „Grad: A", hieß es im Namen trotzdem „Spicule (Sth/2/–)".
  Jetzt steht dort „(Sth/2/A)", passend zur Beschreibung.

## v4.8.2 - 2026-10-17

> Das Lager der Einheit erklärt sich jetzt selbst: Die Karte auf der
> Übersicht sagt, was drinsteckt, und wer kein Logistiker ist, liest auf der
> Seite, wie seine Sachen trotzdem ins Lager der Einheit kommen.

### Verbessert

- **Hinweis zum Einlagern im Lager der Einheit** — wer kein Logistiker ist,
  sieht auf der Seite, wer dort bucht, wie eigene Sachen über das Basetool
  in das Lager der Einheit kommen und dass das Rohstofflager in der
  Werkstatt das persönliche Lager bleibt. Ist „Als Logistiker buchen" an,
  das Basetool führt dich aber nicht als Logistiker der Einheit, sagt die
  Seite das, statt einfach keinen Knopf zu zeigen.

### Behoben

- **Karte „Lager der Einheit" ohne Erklärtext** — angeheftet auf der
  Übersicht stand dort nur ein interner Name statt der Beschreibung.

## v4.8.1 - 2026-10-17

> Eine schnelle Korrektur zur Basetool-Seite: „Erlaubnis erteilen" scheitert
> nicht mehr an Erlaubnissen, die das Basetool noch freischaltet, die Hinweise
> sagen, welcher Bereich etwas braucht, und die Seite springt beim
> Aktualisieren nicht mehr.

### Behoben

- **„Erlaubnis erteilen" scheiterte mit „invalid_scope"** — Verse-Kit fragt
  nur noch Erlaubnisse an, die das Basetool auch anbietet. Was es noch nicht
  anbietet, steht beim Bereich als Hinweis; der Knopf erscheint, sobald das
  Basetool die Erlaubnis freischaltet. Gemeldet von Drachennarr
- **Hinweise nannten immer die Baupläne** — „Für den Abgleich fehlt die
  Erlaubnis für Baupläne" stand auch dann da, wenn ein anderer Bereich etwas
  brauchte. Jetzt heißt es allgemein, beim jeweiligen Bereich.
- **Die Basetool-Seite baute sich sichtbar neu auf** — beim Erteilen einer
  Erlaubnis und bei jedem Abgleich sprang sie nach oben und wieder zurück.
  Jetzt wird der neue Stand in einem Zug getauscht, die Rollstelle bleibt.

## v4.8.0 - 2026-10-17

> Das Lager deiner Einheit ist da: Unter *Basetool* siehst du, was im
> gemeinsamen Lager liegt — nach Items, Rohstoffen, Handelsware und
> Komponenten. Logistiker sehen dazu, wem was gehört, und buchen direkt aus
> Verse-Kit.

> [!important]
> Für das Lager der Einheit, die Aufträge im Bedarf und die Einheit am Schiff
> fragt Verse-Kit neue Erlaubnisse an. Wer schon verbunden ist, bestätigt sie
> einmal unter *Basetool → Verbindung* mit „Erlaubnis erteilen".

### Neu

- **Lager der Einheit** — neuer Reiter unter *Basetool*: was im gemeinsamen
  Lager deiner Einheiten liegt, mit Ort, Qualität, Menge und Reservierungen.
  Als Logistiker klappst du einen Posten auf und siehst die Besitzer.
- **Buchen als Logistiker** — einbuchen, ausbuchen, verkaufen, verschieben
  (Ort, Mitglied, Einheit), Notiz, Gestohlen-Marke und Reservierungen, direkt
  am Eintrag. Ab Werk aus, einzuschalten unter *Basetool → Verbindung*.
- **Aufträge einzeln im Bedarf** — Logistiker sehen die offenen Aufträge
  ihrer Einheit mit Nummer, Auftraggeber und Kommentar.
- **Einheit am Schiff** — im Hangar lässt sich jetzt wählen, zu welcher
  Einheit ein Schiff im Basetool gehört.

### Verbessert

- **Fehlerbericht mit deinem Namen vorausgefüllt** — das Feld *Dein Name*
  trägt jetzt deinen Spiel-Account, damit Rückfragen ankommen. Du siehst es
  vor dem Senden und kannst es ändern oder leeren.

### Behoben

- **„Jetzt nachsehen" baut nicht mehr das ganze Fenster neu** — nur noch die
  Update-Seite. Der Update-Knopf oben zeigt eine gefundene Version sofort.
  Gemeldet von Haldjas
- **Versteckte Dateien im Datenordner blockieren nichts mehr** — VerseKit
  macht sie beim Start wieder überschreibbar. Vorher gingen dadurch
  Einstellungen wie die „Neu"-Marken und der Sicherungsstand der
  Spieltexte verloren. Gemeldet von Haldjas
- **Die Bauplan-Datei des SC Extractors lässt sich wieder einlesen** — unter
  *Bestand einlesen* erkennt VerseKit jetzt auch das neue Dateiformat des
  Basetools, das der Extractor seit 2.10 schreibt. Bisher hieß es dort
  „Diese Datei kenne ich nicht". Gemeldet von Drachennarr
- **Hangar-Import aus der Hangar Extension** — mit neueren Fassungen der
  Erweiterung kommen die Schiffe wieder mit sauberen Namen an
  (`Reliant Kore`, `Prowler Utility`), und Sondereditionen bleiben vom
  Grundschiff getrennt. Fahrzeuge, die einem Schiff im Pledge beiliegen
  (etwa der G12 der 600i Explorer), landen jetzt auch im Hangar, als Teil
  von dessen Paket. Gemeldet von AlyxOne

## v4.7.0 - 2026-10-16

> Dein Hangar sagt jetzt, was deine Flotte kann: welche Spielbereiche sie
> abdeckt, wo eine Lücke ist und welcher Snub sein Mutterschiff vermisst. Und
> an jedem Echtgeld-Schiff steht, ob es sich schmelzen oder per CCU upgraden
> lässt — praktisch, wenn das nächste Kaufevent kommt.

### Neu

- **Flottenanalyse im Hangar** — aufklappbar über deiner Schiffsliste: welche
  Spielbereiche deine Schiffe abdecken (Fracht, Bergbau, Bergung, Jäger …),
  in Haupt- oder Nebenrolle, wo eine Lücke ist und welche Snubs ohne ihr
  Mutterschiff dastehen. Dazu eine Übersicht, was sich schmelzen oder per CCU
  upgraden lässt. Idee und Schiffsdaten aus dem Fleetmanifest von
  Maluh (KRT).
- **Schmelz-Status an den Echtgeld-Schiffen** — der Import aus dem CSV der
  Hangar Extension bringt mit, ob ein Pledge schmelzbar ist. Fehlt die
  Angabe, setzt du sie an der Schiffskarte; ob CCU geht, steht in den
  Schiffsdaten. Vorschlag von Maluh (KRT)

## v4.6.0 - 2026-10-15

> Was Verse-Kit über einen Gegenstand weiß, steht jetzt im Spiel direkt
> darunter: ob du den Bauplan hast, aus welchem Auftrag er kommt, was das
> Herstellen braucht und wo es das Teil am günstigsten gibt. Im Auftragstitel
> steht dazu, ab wie viel Ruf ein Auftrag zu haben ist. Und unter Linux
> schaltet ein Schalter MangoHud ein.

### Neu

- **Linux: Mit MangoHud starten** — unter *Installation & Pfade* gibt es einen
  Schalter, der beim Start über „RSI Launcher starten" MangoHud einschaltet:
  Bilder pro Sekunde, Prozessor- und Grafikkarten-Last direkt im Spiel.
  MangoHud selbst kommt aus der Paketverwaltung; fehlt es, steht dort, woher.
  Vorgeschlagen von Rhino.
- **Rufschwelle im Auftragstitel** — in der Auftragsliste steht in der
  Bauplan-Marke, ab wie viel Ruf der Auftrag zu haben ist:
  „[BP 10.000 Rep]". Nur wo alle Stufen dieselbe Schwelle haben; auf der
  Seite *Spiel* abschaltbar.
- **Bauplan-Angaben in den Beschreibungen** — unter der Beschreibung jedes
  herstellbaren Gegenstands steht im Spiel, ob du den Bauplan hast, aus
  welchem Auftrag er kommt (der leichteste zuerst), wie viele Zutaten und wie
  viel Zeit das Herstellen braucht und wo es das Teil am günstigsten zu kaufen
  gibt. Auf der Seite *Spiel* abschaltbar.

### Verbessert

- **Beschädigte Einstellungsdatei** — lässt sich die Datei nicht mehr lesen,
  holt Verse-Kit den Stand vor deiner letzten Änderung zurück und sagt es
  dir. Vorher galten
  still die Standardwerte, und die nächste Änderung überschrieb alle übrigen
  Einstellungen.

## v4.5.0 - 2026-10-15

> Dein Hangar teilt mit dem Basetool jetzt mehr als Schiff und Versicherung:
> Eigene Schiffsnamen und „Einsatzbereit" gehen in beide Richtungen.
> „Was noch fehlt" heißt jetzt Einkaufsliste, fasst gleiche Teile zusammen,
> und die Stopps der Route lassen sich in die Reihenfolge ziehen, in der du
> fliegst. Und der Hangar reagiert deutlich schneller.

### Neu

- **Schiffsnamen und „Einsatzbereit" im Basetool** — der eigene Name aus dem
  Hangar geht ins Basetool, ein dort geänderter Name kommt zurück und steht
  auch im Spiel. Dazu hat jede Schiffskarte den Haken „Einsatzbereit", der
  mit „Fitted" im Basetool abgeglichen wird.
- **Einkaufsroute umsortieren** — Stopps lassen sich am Griff links in die
  Reihenfolge ziehen, in der du sie anfliegst. Die Reihenfolge bleibt.

### Verbessert

- **„Was noch fehlt" heißt jetzt Einkaufsliste** — der Name sagt, wofür
  die Seite da ist.
- **Hangar und Einkaufsliste reagieren deutlich schneller** — Teile wählen,
  ändern und abhaken geht ohne spürbare Wartezeit.
- **Gleiche Teile in einer Zeile** — im Warenkorb, in der Einkaufsliste und
  in der Route: „8 × M5A Cannon" statt acht Zeilen, mit Summe und
  Stückpreis. Ein Haken gilt für alle.
- **Warenkorb im Hangar zugeklappt** — die Zahl offener Posten steht im
  Kopf, aufgeklappt bleibt er beim Ändern offen.
- **Hangar: Schiffe mit Stern und eigenem Namen stehen oben** — wie im
  Abrufterminal im Spiel.
- **Teile ohne Laden stehen mit Namen da** — mit dem Hinweis, dass sie oft
  aus Events oder Paketen stammen.
- **Hangar: Event- und Paket-Komponenten wählbar** — Kühler, Kraftwerke,
  Schilde, Quantenantriebe, Radar und Waffen, die kein Laden führt (etwa
  Helios IP-20), lassen sich als eingebaut eintragen. Flight Blades ebenso,
  je Schiff nur die passenden.

### Behoben

- **Abgehakte Posten kamen wieder** — wer im Hangar etwas änderte, nachdem
  in der Einkaufsliste etwas abgehakt war, überschrieb die Haken. Jetzt
  bleiben beide Änderungen.
- **Hangar zeigte Abgehaktes weiter im Warenkorb** — was in der
  Einkaufsliste abgehakt wurde, verschwindet jetzt auch im Hangar.
- **Kein Kürzel bei 30 Komponenten** — etwa die Kraftwerke Ginzel,
  Fortitude, Trommel und StarHeart standen im Spiel ganz ohne Klasse, Größe
  und Güte. Nach dem Update und einem Neustart von Star Citizen ist es da.
- **Farmliste verwies auf die falsche Seite** — Selbst herstellen wählt man
  im Warenkorb des Hangars.
- **Einkaufsroute: gleicher Steckplatz an zwei Schiffen** — einer der beiden
  Posten fehlte auf der Route.
- **Einkaufsroute ohne Laden** — führt kein Laden die Teile, stand dort
  „Nichts zu kaufen — du stellst alles selbst her".

## v4.4.2 - 2026-10-15

> Kühler, Kraftwerke und viele andere Komponenten zeigen im Spiel jetzt auch
> ihre Güte im Kürzel hinter dem Namen — etwa `(Mil/2/B)` statt `(Mil/2/–)`.

### Behoben

- **Güte fehlte im Kürzel am Gegenstand** — bei rund 200 Komponenten stand
  statt der Güte ein Strich, weil die deutsche Übersetzung sie dort
  „Güteklasse" oder „Güte" nennt. Nach dem Update und einem Neustart von
  Star Citizen steht sie da.

## v4.4.1 - 2026-10-15

> Die Knöpfe auf der Basetool-Seite tun wieder, was draufsteht — und der
> Reiter „Bedarf der Einheit" erscheint nur noch, wenn er eingeschaltet ist.

### Behoben

- **Basetool: Knöpfe ohne Wirkung** — „Auch im Basetool entfernen" bei hier
  entfernten Bauplänen griff auf die Schiffsliste, und eine Freigabe, die
  während eines laufenden Abgleichs kam, ging verloren. Jetzt kommt jede
  Entscheidung an, die Fußzeile bestätigt sie, und der Abgleich läuft gleich
  danach.
- **„Bedarf der Einheit" trotz ausgeschaltetem Schalter** — der Reiter stand
  in der Leiste, obwohl der Bereich aus war, und ein Klick führte nur zurück
  zur Verbindung.

## v4.4.0 - 2026-10-15

> Mehr Ordnung in der Reiterleiste: Alles zum KRT Profit Basetool steht jetzt
> in einer eigenen Gruppe gleich unter den Bauplänen — und wer es nicht
> braucht, blendet es als Modul aus. Wer von der Übersicht aus springt, sieht
> in der Leiste nur noch, was dazugehört.

### Verbessert

- **Basetool an einer Stelle** — in der Reiteransicht hat das KRT Profit
  Basetool jetzt eine eigene Gruppe direkt unter den Bauplänen, mit
  „Verbindung & Abgleich" und „Bedarf der Einheit". In der Kartenansicht steht
  der Bereich Basetool ebenfalls gleich hinter den Bauplänen.
- **Basetool als Modul** — unter *Einstellungen → Module* lässt es sich wie
  Handel oder Bergung ausblenden; derselbe Schalter gilt für beide Ansichten.
- **Aus der Übersicht in die Reiterleiste** — wer von der Übersicht aus eine
  Seite öffnet, sieht in der Leiste nur noch deren Gruppe aufgeklappt. Ein
  Klick direkt in der Leiste verhält sich wie bisher.
- **Fehler melden: Knöpfe immer sichtbar** — „Fehlerbericht absenden",
  „GitHub Issue" und „Angaben kopieren" stehen fest oben unter der Überschrift
  und rollen nicht mehr mit.

## v4.3.0 - 2026-10-14

> Ein Bild sagt oft mehr als ein Satz: Dem Fehlerbericht lassen sich jetzt
> Bildschirmfotos beifügen, die mit „Absenden“ direkt beim Entwickler landen.
> Und der Bericht zeigt jetzt auch, an welcher Stelle im Programm ein Fehler
> passiert ist — damit lässt er sich meist schon beim ersten Mal finden.

### Neu

- **Bilder im Fehlerbericht** — auf der Seite *Fehler melden* hängst du bis
  zu vier Bilder (PNG oder JPG) an, jedes lässt sich wieder entfernen. Sie
  gehen nur mit „Absenden“ hinaus und so, wie sie sind; versteckte
  Zusatzangaben wie der Aufnahmeort und der Dateiname gehen nicht mit.
  Angehängt wird nie etwas von selbst. Vorschlag von Parsul (KRT)

### Verbessert

- **Fehlerbericht zeigt, wo ein Fehler geschah** — unter den Fehlern der
  laufenden Fassung stehen jetzt die letzten Stellen im Programm, an denen er
  auftrat, mit Pfaden ohne deinen Namen. Fehler aus älteren Fassungen bekommen
  nur eine Zeile. Gemeldet von Parsul (KRT)

## v4.2.3 - 2026-10-14

> Noch eine kleine Fehlerbehebung: Wer das Hauptfenster schließt, bekommt
> keine unnötigen Einträge mehr im Fehlerbericht.

### Behoben

- **Fehlereinträge beim Schließen des Hauptfensters** — kurz nach dem
  Schließen griffen noch Hintergrundarbeiten (Seiten vorbereiten,
  Fußzeilen-Text) in das Fenster und hinterließen `TclError`-Einträge im
  Fehlerbericht. Gemeldet von Parsul (KRT)

## v4.2.2 - 2026-10-14

> Eine Fehlerbehebung für alle, deren „Dokumente“ in OneDrive liegen und vom
> Windows-Ordnerschutz bewacht werden: Verse-Kit klopft dort nicht mehr bei
> jedem Start an, wenn dein Datenordner längst woanders liegt.

### Behoben

- **Blockierter Zugriff auf den alten Ordner** — wer seinen Datenordner aus
  „Dokumente“ wegverlegt hat, bekam bei eingeschaltetem überwachtem
  Ordnerzugriff bei jedem Start eine Windows-Meldung: Verse-Kit versuchte
  immer wieder, dort einen Verweis auf den neuen Ordner abzulegen. Ein
  gesperrter Ordner wird jetzt in Ruhe gelassen, und der Fehlerbericht nennt
  die Sperre. Gemeldet von Parsul (KRT)

## v4.2.1 - 2026-10-12

> Eine kleine Fehlerbehebung zum Basetool-Abgleich: Nach dem Schließen des
> Hauptfensters landet kein unnötiger Eintrag mehr im Fehlerbericht.

### Behoben

- **Basetool-Abgleich bei geschlossenem Hauptfenster** — der Abgleich wollte
  die Seite „Bedarf" eines bereits geschlossenen Fensters neu aufbauen und
  schrieb dabei einen Fehler ins Protokoll.

## v4.2.0 - 2026-10-12

> Handeln mit Überblick: Trag im Handelslager ein, was du je SCU bezahlt hast,
> und Verse-Kit zeigt dir den Gewinn — je Posten und an jedem Verkaufsort. Und
> wenn ein Raffinerie-Auftrag fertig ist, meldet sich jetzt auch Windows bzw.
> Linux, nicht nur das Overlay.

### Neu

- **Gewinn im Handelslager** — ein neues, freiwilliges Feld „Bezahlt je SCU".
  Die Tabelle zeigt je Posten den Gewinn am besten bekannten Ankaufsort, unten
  steht „Gewinn höchstens". Legst du denselben Stapel zu einem anderen Preis
  nach, rechnet Verse-Kit den Durchschnitt.
- **Gewinn je Verkaufsort** — unter „Kaufen & Verkaufen" steht unter dem Erlös
  jedes Orts, was dir der Verkauf dort einbringt.
- **Systemmeldung bei fertiger Raffinerie** — zusätzlich zur Zeile im Overlay
  eine Mitteilung von Windows (am Symbol neben der Uhr) bzw. Linux
  (`notify-send`). Abschaltbar unter Einstellungen → Allgemein.

## v4.1.7 - 2026-10-12

> Diese Fassung macht Verse-Kit sicherer. Eine Sicherung von jemand anderem
> kann keine Programme mehr mitbringen, die beim Spielstart von selbst laufen,
> Updates kommen nur noch aus dem eigenen Projekt, und Verse-Kit öffnet im
> Browser nur noch echte Webadressen.

### Behoben

- **Sicherung einspielen startet keine fremden Programme mehr** —
  Startprogramme aus einer Sicherung kommen ausgeschaltet an, ein eigener
  Startbefehl für Star Citizen wird nicht übernommen. Was hier schon genauso
  eingeschaltet war, bleibt an. Nach dem Einspielen zeigt Verse-Kit, was
  ausgeschaltet wurde; prüfen und einschalten unter „Für Fortgeschrittene" →
  „Startprogramme". Auch eine eigene Adresse für die Übersetzung kommt nicht
  aus der Sicherung. Programmdateien aus einer Sicherung werden nicht
  eingespielt, und ein Spielordner, der nicht auf ein lokales Laufwerk zeigt,
  wird geleert.
- **Updates nur aus dem eigenen Projekt** — Verse-Kit lädt Updates nur noch
  aus den Releases von Verse-Kit auf GitHub, auch wenn ein Zwischenspeicher
  etwas anderes behauptet.
- **Nur noch Webadressen im Browser** — Verse-Kit öffnet nur Adressen mit
  `http://` oder `https://`. Adressen, die das Basetool schickt (Anmeldung,
  Bestätigung), müssen zum Basetool gehören.
- **Spieltexte bleiben sauber** — ein Zeilenumbruch in Daten von scmdb kann
  keine zusätzlichen Zeilen mehr in die Sprachdatei des Spiels schreiben.

## v4.1.6 - 2026-10-12

> Die Bauplan-Liste ist oben aufgeräumter: Der kleine Knopf „Datei speichern …"
> ist weg. Deine Dateien fürs Profit Basetool und für scmdb.net hält Verse-Kit
> weiterhin von allein aktuell.

### Verbessert

- **Aufgeräumte Kopfzeile der Bauplan-Liste** — der Knopf „Datei speichern …"
  ist weg. Die Dateien fürs Profit Basetool und für scmdb.net findest du wie
  bisher unter *Einstellungen → Sichern & Zurücksetzen → Bestand ausgeben*;
  sie werden bei jedem neuen Bauplan ohnehin von allein aktualisiert.

## v4.1.5 - 2026-10-11

> Nach einem Spiel-Patch holt Verse-Kit die neueste Fassung deiner Übersetzung
> sofort, statt bis zu einer Stunde zu warten — und sieht danach alle zehn
> Minuten nach, bis sie da ist. Der Wechsel zwischen Karten- und Reiteransicht
> geht jetzt ohne Nachladen.

### Verbessert

- **Übersetzung gleich nach dem Spiel-Patch** — Verse-Kit erkennt einen Patch
  sofort, auch einen, der lief, während Verse-Kit aus war, und holt die
  neueste Fassung der gewählten Übersetzung. Hat sie noch nicht nachgezogen,
  wird alle zehn Minuten nachgesehen.
- **Ansicht wechseln ohne Nachladen** — beim Umschalten zwischen Karten- und
  Reiteransicht bleiben alle Seiten stehen; nur Leiste, Band und Startseite
  stellen sich um. Vorher wurde danach alles neu aufgebaut, und das Fenster
  stockte noch einige Sekunden. Gemeldet von Drachennarr

### Behoben

- **`@…`-Platzhalter im Spiel nach einem Patch** — solange die gewählte
  Übersetzung den neuen Spielstand noch nicht kennt, stehen die neuen Texte
  vorerst englisch da statt etwa als `@IASI_JOURNAL_TITLE`. Kommt ihre neue
  Fassung, gilt wieder sie. Gemeldet von Bushwick4712 (KRT)

## v4.1.4 - 2026-10-11

> Der Wechsel zwischen Karten- und Reiteransicht geht spürbar schneller: Die
> neue Ansicht steht sofort da, die alte wird erst danach im Hintergrund
> weggeräumt.

### Verbessert

- **Ansicht wechseln ohne Hänger** — beim Umschalten zwischen Karten- und
  Reiteransicht (und nach einem Sprach- oder Schriftwechsel) hielt das
  Fenster mehrere Sekunden still, bis die alte Ansicht abgebaut war. Jetzt
  erscheint die neue sofort. Gemeldet von Drachennarr

## v4.1.3 - 2026-10-11

> Eine kleine Korrektur: Schiebeschalter, die beim Umlegen ihre Seite neu
> aufbauen, hinterlassen keinen Eintrag mehr im Fehlerprotokoll.

### Behoben

- Ein Schiebeschalter, der beim Umlegen seine eigene Seite neu aufbaut, schrieb
  danach einen Fehler ins Protokoll — der landete dann in jedem Fehlerbericht.

## v4.1.2 - 2026-10-11

> Die anonyme Nutzungszählung kennt jetzt auch die Neuerungen von 4.0: ob die
> Karten- oder die Reiteransicht genutzt wird, welche Startseiten-Kacheln
> ausgeblendet sind und wie oft die neuen Knöpfe gebraucht werden. Wie immer
> ohne Kennung und abschaltbar.

### Verbessert

- **Nutzung zählen** meldet zusätzlich, ob du die Karten- oder die
  Reiteransicht nutzt, welche Kacheln der Startseite du ausgeblendet hast und
  ob der Basetool-Bereich an ist. Dazu zählt es, wie oft die Knöpfe auf den
  Karten (Jetzt abgleichen, Raffinerie-Scanner, Mining-Scanner, Übersetzung)
  und die Galerie „Was ist neu" genutzt werden — nur die Anzahl, nichts
  über dich. Steht vollständig in der Datenschutzerklärung; abschaltbar unter
  *Einstellungen → Allgemein → Nutzung zählen*.

## v4.1.1 - 2026-10-11

> Mehr Sicherheit für deine Daten: Verse-Kit speichert Bestand, Lager und
> Protokolle so, dass bei einem Absturz nichts verloren geht, und holt eine
> beschädigte Datei aus der Vorgängerfassung zurück. Dazu weniger Einfrieren
> und weniger stille Fehler.

### Verbessert

- **Deine Daten sind besser geschützt** — Bestand, beide Lager,
  Auftragsprotokoll, Merkliste, Hangar, Spielzeit und Statistik: Ist eine
  Datei beschädigt, legt Verse-Kit sie beiseite, holt die Vorgängerfassung
  zurück und schreibt es ins Fehlerprotokoll, statt still mit einem leeren
  Stand weiterzumachen. Beim Speichern gibt es keinen Moment mehr ohne die
  Hauptdatei. Gefunden von Drachennarr (KRT)
- **Steuerung und Grafik des Spiels** werden so geschrieben, dass die Datei
  nie halb oder leer zurückbleibt, auch wenn das Schreiben scheitert.
  Gefunden von Drachennarr (KRT)
- **Fenster frieren nicht mehr ein** beim Katalog-Holen, beim Absenden eines
  Fehlerberichts und beim Prüfen der Übersetzung. Gefunden von Drachennarr
  (KRT)
- **Das Fehlerprotokoll** zählt einen wiederholten Fehler, statt mit ihm alle
  Plätze zu füllen — andere Fehler bleiben sichtbar. Gefunden von Drachennarr
  (KRT)

### Behoben

- **Rückmeldungen aus dem Hintergrund gingen verloren** — etwa der
  Fortschritt beim Update, das Ergebnis eines Stick-Knopfs beim Belegen oder
  die frischen Zahlen der Statistik, wenn gerade ein anderes Fenster offen
  war. Gefunden von Drachennarr (KRT)
- **Zwei gleichzeitig gespeicherte Einstellungen** konnten sich gegenseitig
  überschreiben. Gefunden von Drachennarr (KRT)
- **Linux: Autostart** startete nicht, wenn das AppImage in einem Ordner mit
  Leerzeichen lag. Gefunden von Drachennarr (KRT)
- **Linux: Ein Update** tauscht das AppImage nur noch mit geprüfter
  Prüfsumme. Gefunden von Drachennarr (KRT)
- **scmdb-Verbindung:** Eine fremde Webseite kann die Ereignisse auch über
  einen auf deinen Rechner umgelenkten Namen nicht mehr lesen. Gefunden von
  Drachennarr (KRT)
- **Fehlerbericht:** Scheitert das Schwärzen eines Werts, geht ein Platzhalter
  hinaus statt des Klartexts. Gefunden von Drachennarr (KRT)

## v4.1.0 - 2026-10-11

> Verse-Kit weiß jetzt, wo du bist und wie oft es dich erwischt hat: Die
> Übersicht und das Overlay zeigen deinen Standort, die Statistik zählt deine
> Tode und verlorenen Schiffe — alles aus deinen eigenen Spielprotokollen.

### Neu

- **Tode in der Statistik** — die Übersicht zählt jetzt deine Tode und
  verlorenen Schiffe, mit dem letzten Tod und dem Schiff, das du am häufigsten
  verlierst. Ein Tod zählt, wenn das Spiel deine eigene Leiche anlegt; ein
  zerstörtes Schiff, aus dem du lebend herauskommst, ist keiner. Funktioniert
  in jeder Spielsprache, und vorhandene Logs werden einmal nachgelesen.
  Vorschlag von Drachennarr (KRT)
- **Standort auf der Übersicht und im Overlay** — eine neue Kachel zeigt, an
  welcher Station, Stadt oder welchem Außenposten du gerade bist, seit wann,
  und von wo du zuletzt aufgebrochen bist; im Overlay steht der Ort in einer
  Zeile, solange das Spiel läuft. Das Spiel nennt einen Ort im Protokoll nur als
  Nummer; den Namen lernt Verse-Kit aus deinen Logs, sobald du dort einmal
  das Inventar geöffnet hast. Vorschlag von Drachennarr (KRT)

## v4.0.3 - 2026-10-11

> Grafik-Einstellungen kommen jetzt auch an, wenn Star Citizen gerade läuft:
> Verse-Kit merkt sie vor und schreibt sie nach dem Spielende.

### Behoben

- **Grafik-Einstellungen kamen im Spiel nicht an** — solange Star Citizen
  lief, durfte Verse-Kit nicht schreiben (das Spiel überschreibt die Datei
  selbst), und das war kaum zu sehen. Jetzt steht „Ins Spiel schreiben“ fest
  oben auf der Grafik-Seite, daneben, was noch nicht geschrieben ist. Läuft
  das Spiel, merkt Verse-Kit die Änderungen vor und schreibt sie von selbst,
  sobald es beendet ist; beim nächsten Start gelten sie. Vorgemerktes geht
  beim Wechsel der Seite nicht mehr verloren

## v4.0.2 - 2026-10-11

> Die Danke-Seite beschreibt eine der Übersetzungen wieder richtig.

### Behoben

- **Danke-Seite: Text zu einer Übersetzung** — er stammte noch aus der
  Zeit, als es nur diese eine Übersetzung gab. Jetzt steht dort, dass sie eine
  der Übersetzungen ist, die Verse-Kit zur Auswahl anbietet

## v4.0.1 - 2026-10-11

> Die Karten wachsen jetzt mit ihrem Text mit.

### Behoben

- **Zusammengedrückter Öffnen-Knopf** — kam man von einer Seite zurück zur
  Startseite, war bei Karten mit längerem Text der Knopf „Öffnen“ nur noch
  ein schmaler Strich. Jetzt wächst die Karte mit, und die Knöpfe einer
  Reihe stehen weiter auf einer Linie

## v4.0.0 - 2026-10-11

> Verse-Kit 4.0 bringt eine zweite Art, sich zurechtzufinden: die
> Kartenansicht. Jeder Bereich als Karte mit kurzer Erklärung, deine
> meistgenutzten Seiten angeheftet auf der Startseite und für Einheiten im
> KRT Profit Basetool alles an einem Ort. Wer die Reiter links mag, behält
> sie — umschalten geht oben rechts.

> [!important]
> Bestehende Installationen bleiben in der Reiteransicht; die Kartenansicht
> ist oben rechts einen Klick entfernt. Was ist neu, Sicherung und Fehler
> melden stehen jetzt unten rechts, Update & Über erreichst du über „Update“
> oben rechts.

### Neu

- **Kartenansicht** — jeder Bereich als Karte mit kurzer Erklärung. Ein Klick
  öffnet den Bereich mit seinen Unterpunkten, ein zweiter die Seite; oben
  zeigt eine Pfadzeile, wo du bist, das Haus führt zurück zur Startseite.
  Umschalten oben rechts zwischen Kartenansicht und Reiteransicht. Neue
  Installationen starten mit Karten, bestehende behalten ihre Reiter
- **Deine Karten** — mit der Nadel an jeder Unterkarte und neben jeder
  Seitenüberschrift heftest du Seiten an die Startseite und schiebst sie in
  die Reihenfolge, die dir passt
- **Basetool als eigene Karte** — Verbindung, Bedarf, Lager, Handelslager,
  Hangar und Baupläne für Einheiten im KRT Profit Basetool gebündelt an einem
  Ort; über „Startseite anpassen“ ausblendbar

### Verbessert

- **Knöpfe direkt auf den Karten** — Scannen auf der Raffinerie-Kachel und
  der Raffinerie-Scanner auf den Rohstofflager-Karten (liest das
  Raffinerie-Terminal, sobald du ins Spiel wechselst), der Mining-Scanner zum
  Ein- und Ausschalten auf der Bergbau-Karte (grün, solange er an ist),
  Prüfen und Neu einlesen auf der Übersetzungs-Karte
- **Jetzt abgleichen als eigene Karte** im Bereich Basetool — mit
  Erklärung, was abgeglichen wird und wann das von selbst passiert
- **Jetzt abgleichen oben auf jeder Basetool-Seite** — Rohstofflager,
  Handelslager, Hangar, Bauplan-Liste und Bedarf haben den Knopf oben neben
  der Überschrift, sobald der Abgleich eingeschaltet ist
- **Drei Kacheln nebeneinander** — „Auf einen Blick“ nutzt die Breite besser
- **Startseite anpassen** — oben rechts neben der Überschrift: Hauptbereiche
  ein- und ausblenden, Kacheln wählen und festlegen, ob „Auf einen Blick“
  oder „Deine Karten“ zuerst steht. Die Auswahl klappt direkt über den
  Kacheln auf
- **Aufgeräumter Fuß** — Sicherung und Was ist neu stehen jetzt unten neben
  „Fehler melden“; den Knopf „Schließen“ gibt es nicht mehr, das Fenster
  schließt über das X. In der Kartenansicht sitzen Logo, RSI Launcher,
  Kaffee und Discord in einem Band über der Statusleiste
- **Info** — enthält nur noch Spielwerte, Serverstatus und Danke; Was ist neu,
  Über und Diagnose sind über Kopf und Fuß erreichbar
- **Signatur auch rückwärts** — auf der Bergbau-Seite einen Rohstoff
  eintippen, z. B. Quantanium, und die Signaturen für 1, 2, 3 … Brocken
  stehen darunter

### Behoben

- **Signatur ohne Treffer** — der Hinweis zeigte „10 %%“ statt „10 %“

## v3.98.2 - 2026-10-10

> Aufträge im Overlay stimmen jetzt auch mit Gruppe und nach einem
> Serverwechsel, und Verse-Kit öffnet sich auf der Übersicht.

### Verbessert

- **Start auf der Übersicht** — öffnet sich das große Fenster beim Start,
  nach einem Update oder über „Verse-Kit öffnen“ im Infobereich, steht es jetzt auf
  der Übersicht statt auf der Bauplan-Liste. Auch der Einrichtungsassistent
  endet mit „Übersicht öffnen“
- **Aufträge nach einem Serverwechsel** — meldet sich ein Auftrag nach dem
  Wechsel nicht mehr, steht er grau mit dem Hinweis „vermutlich weg“ da und
  verschwindet mit dem Spielende. Meldet er sich wieder, ist er wieder normal

### Behoben

- **Geteilte Aufträge** — ein Auftrag, den die Gruppe teilt, stand als
  laufender Auftrag im Overlay, auch wenn man ihn nie angenommen hat. Jetzt
  erscheint er erst mit der Annahme
- **Auftrag ausblenden** — ein ausgeblendeter Auftrag kam nach jedem
  Neustart von Verse-Kit wieder. Jetzt bleibt er weg
- **Übersicht: Kacheln verschieben** — danach stand die Ansicht auf einer
  leeren Stelle, und man musste erst scrollen

## v3.98.1 - 2026-10-10

> Die Übersetzungs-Kachel passt jetzt auch bei großer Schrift.

### Behoben

- **Übersicht: Übersetzungs-Kachel** — die Auswahl der Übersetzung wurde
  bei großer Schrift rechts abgeschnitten

## v3.98.0 - 2026-10-10

> Verse-Kit hat jetzt eine Startseite: Baupläne, Lager, Raffinerie,
> Übersetzung und dein Rechner auf einen Blick, in Kacheln, die du selbst
> anordnest. Die Raffinerie zählt deine Aufträge herunter und meldet sich im
> Overlay, wenn sie fertig sind. Und die Grafik lässt sich jetzt Bereich für
> Bereich einstellen.

### Neu

- **Übersicht** — eine Startseite mit dem Wichtigsten auf einen Blick: Spiel,
  Baupläne mit Fortschritt, Übersetzung je Kanal (direkt umstellbar),
  Spielzeit, dein Rechner laut Spiel, die Lage von Servern, Basetool und
  Update, dein Lager, offene Aufträge mit Bauplänen, Neu im Patch, die
  Merkliste, der Bedarf der Einheit, die letzten Funde und die letzte
  Sicherung. Kacheln lassen sich ein- und ausblenden und per Ziehen umsortieren.
  Das Zahnrad im Overlay öffnet jetzt diese Seite, und von dort lässt sich
  mit einem Klick nach einer neuen Übersetzung sehen
- **Raffinerie-Timer** — Strg+Alt+R am Terminal liest jetzt auch die
  Restzeit jedes laufenden Auftrags. Die Übersicht zählt sie herunter, und
  das Overlay meldet, sobald ein Auftrag fertig ist (nur Windows)
- **Fehler melden auf jeder Seite** — ein roter Knopf unten in der Fußzeile
  führt direkt zum Fehlerbericht

### Verbessert

- **Grafik: Qualität je Bereich** — Objektdetails, Schatten, Texturen, Wolken
  und die übrigen Bereiche einzeln einstellen, mit genau den Stufen, die das
  Spiel für den Bereich kennt. Die Gesamtqualität setzt alle Bereiche so, wie
  es das Spiel bei dieser Stufe tut
- **Grafik: Befehle aus der user.cfg** — Bildrate begrenzen, Bildrate im
  Hintergrund und die Leistungsanzeige im Spiel lassen sich jetzt auf der
  Grafik-Seite einstellen
- **Übersetzung schneller aktuell** — Verse-Kit sieht nach jedem Spielende
  und danach stündlich nach einer neuen Übersetzung, statt alle sechs Stunden

## v3.97.1 - 2026-10-10

> Zwei Klarstellungen auf der neuen Grafik-Seite.

### Behoben

- **Grafik: Überschrift der Einstufung** — sie sagt jetzt, was der Balken
  zeigt: wie das Spiel deinen Rechner einstuft
- **Grafik: Fußzeile** — auf dieser Seite steht jetzt, dass Änderungen erst
  mit „Ins Spiel schreiben" gelten, nicht sofort

## v3.97.0 - 2026-10-10

> Grafik einstellen, ohne ins Spiel zu müssen — samt der Einstufung, die das
> Spiel selbst für deinen Rechner vornimmt, und dem Hinweis, was du zuerst
> runterstellst. Dazu der Bedarf deiner Einheit aus dem KRT Profit Basetool,
> das Raffinerie-Terminal per Tastenkombination und alle Spiel-Einstellungen
> in einer Gruppe.

### Neu

- **Bedarf der Einheit** — unter Werkstatt steht, was die offenen Aufträge
  deiner Einheit im KRT Profit Basetool noch brauchen: Rohstoffe mit
  Mindestgüte und Gegenstände, daneben, was du davon im Lager hast, und ob du
  den Bauplan besitzt. Der Reiter erscheint nur mit Basetool-Verbindung
  (Einstellungen → Basetool → „Bedarf der Einheit"). Nur lesend und anonym;
  gespeichert wird davon nichts. Beim Minen sagt das Overlay unter der
  Scan-Signatur, ob die Einheit das Erz gerade sucht
- **Raffinerie per Tastenkombination lesen** — Strg+Alt+R liest im Spiel das
  Raffinerie-Terminal, danach öffnet sich das Lager mit den gelesenen Zeilen.
  Änderbar unter Einstellungen → Overlay (nur Windows)
- **Tierteile und weitere Pflanzen im Lager** — Kopion Horn, Marok Gem,
  Valakkar Fang, Ranta Dung, Quasi-Grazer-Ei und -Zunge und weitere Pflanzen
  lassen sich jetzt mit Güte eintragen. Die Liste liest Verse-Kit nach jedem
  Patch selbst aus deinem Spiel
- **Grafik** — Renderer (Vulkan/DirectX 11), Fenstermodus, VSync, Upscaling
  samt Technik und Modell, Bewegungsunschärfe, Filmkörnung, Schärfen und
  chromatische Aberration einstellen, ohne ins Spiel zu müssen. Geschrieben
  wird nur bei geschlossenem Spiel, vorher wird die Datei gesichert. Darüber
  steht, was das Spiel über deinen Rechner misst: Leistungsindex und seine
  Einstufung von Niedrig bis Ultra, dazu, welche deiner Einstellungen über
  oder unter dem liegen, was das Spiel für deinen Rechner vorschlägt.
  Vorschlag von Blackd0g84 (KRT)
- **Was ist neu als Galerie** — nach einem Update zeigt Verse-Kit die
  wichtigsten Neuerungen einmal mit Bild, kurzem Text und dem Weg dorthin;
  „Ansehen" springt direkt auf die Seite. Weggeklickt, kommt sie erst beim
  nächsten Update wieder
- **Häufige Fragen auf der Webseite** — scmdb.net verbinden, Windows-Warnung,
  Tastenkombinationen, Daten sichern, Basetool verbinden

### Verbessert

- **Spiel-Einstellungen in einer eigenen Gruppe** — Spiel, Übersetzung, FOV,
  Steuerung, Achsen & Kurven und das Leeren des Shader-Caches stehen jetzt
  zusammen in der Seitenleiste. Der Shader-Cache hat einen eigenen Reiter statt
  eines Knopfs unten auf *Sichern & Zurücksetzen*. Vorschlag von Blackd0g84 (KRT)
- **Pflanzen, Tierteile, Saldynium und Jaclium zählen in Stück**, nicht mehr
  in SCU — wie im Spiel
- **Kaufen & Verkaufen: Stückware je Stück** — Edelsteine, Saldynium,
  Jaclium, Tierteile und Pflanzen stehen in einem eigenen Block mit dem Preis
  je Stück (Saldynium: rund 34.000 aUEC statt 34 Mio. „je SCU"). Die
  Stückgröße liest Verse-Kit aus deinem Spiel
- **Was ich farmen muss rechnet je Kiste** — am Fertigungsterminal kommt eine
  Zutat aus einer Kiste; zwei Kisten mit je 2 SCU ergeben keine Portion von
  3 SCU mehr
- **Scharfe Darstellung ab Werk an** — bei Windows-Skalierung über 100 % ist
  Verse-Kit gestochen scharf. Gemeldet von greluc

### Behoben

- **Falscher Hersteller bei einigen Teilen** — Elsen, Fresnel LMG, Glacis,
  Holdstrong, Lawson, Stellate und Thlilye zeigen jetzt den Hersteller, den
  das Spiel nennt
- **Nutzungsmeldung nach Verbindungsfehler** — der nächste Versuch kommt nach
  zehn Minuten statt nach einer Stunde

## v3.96.1 - 2026-10-07

> Ein geändertes Prüfintervall gilt jetzt sofort und steht sichtbar auf der
> Seite „Allgemein". Friert das Fenster ein, zeigt der Fehlerbericht, wie
> lange und was in dem Moment im Hintergrund lief.

### Verbessert

- **Prüfintervall der Game.log unter „Allgemein"** — wie oft Verse-Kit in die
  Game.log sieht (1 bis 60 Sekunden, Standard 3), steht jetzt auf der Seite
  „Allgemein" statt versteckt unter „Erkennung". Vorgeschlagen von sotth

### Behoben

- **Geändertes Prüfintervall galt erst nach einem Neustart** — das Fenster
  bestätigte den neuen Wert sofort, Verse-Kit sah aber bis zum nächsten Start
  im alten Takt nach. Jetzt gilt er sofort
- **Fehlerbericht zeigt, wenn das Fenster hängt** — steht die Oberfläche
  länger als zwei Sekunden still, steht im Bericht, wie lange und was in dem
  Moment im Hintergrund lief. Gemeldet von sotth

## v3.96.0 - 2026-10-06

> Updates scheitern nicht mehr still an einer alten Protokolldatei, und
> Verse-Kit schließt sich nicht mehr scheinbar grundlos: Kommt ein Update
> gleich nach dem Start oder klappt es nicht, geht danach das Hauptfenster
> auf und sagt, was passiert ist. Der Fehlerbericht zeigt jetzt auch, was
> beim letzten Update-Versuch geschah.

### Behoben

- **Update brach sofort ab, Verse-Kit schloss sich** — ließ sich eine alte
  Datei im eigenen Ordner nicht überschreiben (etwa weil sie versteckt war),
  scheiterte jedes Update, ohne etwas zu installieren. Solche Dateien werden
  jetzt wieder überschrieben, das gilt auch für Startverlauf, Fehlerprotokoll
  und Versionsabgleich. Gemeldet von Haldjas
- **Kein Neustart in Schleife** — ist ein automatisches Update gescheitert,
  wird dieselbe Version einen Tag lang nicht von selbst erneut versucht; von
  Hand geht es jederzeit. Gemeldet von Haldjas

### Verbessert

- **Automatisches Update gleich nach dem Start** — die neue Version öffnet
  danach das Hauptfenster mit der Meldung, auf welche Version aktualisiert
  wurde, statt unsichtbar weiterzulaufen. Ebenso nach einem Update, das nicht
  geklappt hat. Gemeldet von Haldjas
- **Fehlerbericht zeigt den letzten Update-Versuch** — Protokoll des
  Update-Helfers, Ausgang des Setups, eine liegengebliebene Laufmarke, wann
  zuletzt nach neuen Versionen gesehen wurde, und ob sich eigene Dateien nicht
  überschreiben lassen (schreibgeschützt, versteckt). Gemeldet von Haldjas

## v3.95.1 - 2026-10-05

> Bauteile tragen auch mit der Luftwerft-Übersetzung wieder ihre Größe im
> Namen, also „Glacier (Mil/1/A)" statt „Glacier (Mil/–/A)".

### Behoben

- **Größe im Kürzel hinter dem Namen** — wird jetzt auch gelesen, wenn die
  Übersetzung sie ohne „S" schreibt („Größe: 1")

## v3.95.0 - 2026-10-05

> Das Rohstofflager rechnet jetzt in Kisten wie das Spiel. Jede Portion beim
> Herstellen kommt aus einer Kiste, in der genug liegt, und zu kleine Reste
> sind als „nur verkaufen" markiert.

### Neu

- **Kisten im Rohstofflager** — jeder eingetragene Posten bleibt eine eigene
  Kiste, auch bei gleichem Material, gleicher Güte und gleichem Ort; solche
  Kisten stehen unter einer aufklappbaren Sammelzeile
- **„Rest — nur verkaufen"** — eine Kiste, die für kein Rezept mehr reicht,
  ist gelb markiert

### Verbessert

- **Herstellen wie am Terminal** — jede Portion kommt aus einer einzigen Kiste,
  die sie ganz fasst; bei gleicher Güte die kleinste passende. „Bestes" und
  „Schlechtestes Material" wählen ebenso je Kiste, statt Güten zu mischen
- **Vorhanden und Fehlmenge** zählen nur Kisten, die eine Portion fassen

## v3.94.3 - 2026-10-05

> Der Verse-Kit-Hinweis im Hauptmenü des Spiels braucht nur noch eine Zeile —
> das Menü verrutscht nicht mehr.

### Behoben

- **Hauptmenü nach unten verschoben** — Name und Adresse stehen in einer
  Zeile ohne Leerzeile davor; der Versionskasten überdeckt „Dem Universum
  beitreten" nicht mehr

## v3.94.2 - 2026-10-05

> Die Qualitätsregler stehen jetzt direkt unter „Hergestellt" — einstellen
> und abziehen, ohne zu rollen.

### Behoben

- **Regler zu weit unten** — Füllknöpfe und Qualitätsregler stehen gleich
  unter „Hergestellt — vom Lager abziehen", vor der Zutatenliste; die Werte
  des Gegenstands folgen am Ende

## v3.94.1 - 2026-10-05

> In der Herstellung steht alles Bedienbare jetzt beisammen: Qualität
> einstellen, bestes oder schlechtestes Material, Hergestellt — ohne zu
> rollen. Die Werte folgen darunter.

### Verbessert

- **Herstellung kompakter** — Füllknöpfe, Qualitätsregler und
  „Hergestellt — vom Lager abziehen" stehen direkt untereinander, die
  Werte des Gegenstands darunter
- **Kürzere Texte** im aufgeklappten Rezept

## v3.94.0 - 2026-10-05

> Der Raffinerie-Scanner lernt jetzt alle Ziffern aus deinen Korrekturen:
> Mit jeder nachgetippten Zeile liest er die Terminal-Schrift sicherer — und
> was er nicht sicher erkennt, rät er nicht.

### Verbessert

- **Lernen für alle Ziffern** — nachgetippte Werte lehren den Scanner jede
  Ziffer; unsichere Zellen liest er damit selbst, auch verwechselte 3 und 5
  oder eine Zahl, die die Texterkennung gar nicht lesen konnte
- **Kein falscher Wert als sicher** — 0 und 8 gelten nur bei deutlichem
  Unterschied als erkannt, sonst bleibt die Zeile zum Prüfen markiert

## v3.93.2 - 2026-10-05

> Der Raffinerie-Scanner lässt keine Zeile mehr aus: Auch was er nur teils
> lesen konnte, steht im Feld — eine unlesbare Zahl als „?" zum Ergänzen.

### Behoben

- **Zeilen fehlten im Feld** — Zeilen, deren Zahlen die Lesungen
  unterschiedlich oder nur als Buchstaben lasen, stehen jetzt als Vorschlag
  da; eine nicht lesbare Zahl erscheint als „?"
- **Zahl in der falschen Spalte** — wurde die Qualität nur als Buchstaben
  gelesen, rutschte die Ausbeute in die Qualität
- **Verse-Kit fehlte im Hauptmenü des Spiels** — mit der Übersetzung der
  Luftwerft stehen Name und Webadresse wieder im Versionskasten

## v3.93.1 - 2026-10-05

> Der Raffinerie-Scanner liest wieder so gut wie früher und besser: Unsicher
> gelesene Zeilen landen jetzt als Vorschlag im Feld, statt zu fehlen.

### Verbessert

- **Schärfere Lesung** — das Terminalbild wird wieder hochwertig vergrößert,
  dadurch liest der Scanner mehr Zahlen sicher
- **Unsichere Zeilen als Vorschlag** — sie stehen mit der besten Lesung im
  Feld und werden zum Prüfen genannt; was du korrigierst, lernt der Scanner

### Behoben

- **„Keine Raffinerie-Liste zu erkennen" bei gefundenem Auftrag** — die
  Meldung kommt nur noch, wenn wirklich keine Liste auf dem Bildschirm war

## v3.93.0 - 2026-10-05

> „Bildschirm lesen" ist zurück: Der Raffinerie-Scanner liest das Terminal
> wieder, jetzt ohne Umweg über PowerShell, und sagt, welcher Auftrag fertig
> ist. Dazu ein Filter für alles, was du zum Farmen vorgemerkt hast.

### Neu

- **„Bildschirm lesen" wieder an** — die Texterkennung läuft jetzt direkt
  in Verse-Kit, ohne ein Hilfsprogramm zu starten, das Virenschutz-Programme
  für einen Angriff halten
- **Fertige Aufträge erkennen** — in der Auswahl steht „Fertig" oder „Läuft
  noch" vor jedem gelesenen Auftrag
- **Der Scanner lernt aus deinen Korrekturen** — tippst du eine unsicher
  gelesene Zeile nach, merkt er sich die Ziffern; mit der Zeit liest er 0 und
  8 der Terminal-Schrift selbst sicher

- **Filter „vorgemerkt" in der Bauplan-Liste** — zeigt nur die zum Farmen
  vorgemerkten Baupläne; ein Klick auf die Raute nimmt einen wieder heraus

### Verbessert

- **„beobachtet" heißt jetzt „Merkliste"** — derselbe Name wie überall sonst
  im Werkzeug

### Behoben

- **Rohstofflager in schmalem Fenster** — Menge und Qualität beim einzelnen
  Eintragen ragten über den Rand hinaus

## v3.92.1 - 2026-10-05

> Suchen fühlt sich wieder flüssig an: Was du tippst, steht sofort im Feld,
> und die Bauplan-Liste wechselt ohne leeres Zwischenbild auf die Treffer.

### Behoben

- Tippen in Suchfeldern reagiert sofort, und die Bauplan-Liste baut deutlich
  schneller auf — die alte Liste bleibt stehen, bis die neue fertig ist
- Der erste Buchstabe geht nicht mehr verloren und bleibt nicht grau stehen,
  wenn man markierten Text in einem Feld überschreibt
- Der Trefferzähler der Bauplan-Liste wird beim Tippen nicht mehr
  abgeschnitten oder mit Resten der alten Zahl gezeigt
- Auch „Mein Hangar" und „Steuerung" filtern beim Tippen deutlich schneller
  und halten die Oberfläche nicht mehr fest

## v3.92.0 - 2026-10-05

> Wo gibt es Gold am günstigsten? Der Reiter „Verkauf" heißt jetzt „Kaufen &
> Verkaufen" und beantwortet auch diese Frage — ohne Umweg über eine
> Webseite. Oben umschalten, Ware suchen, und die Terminals stehen da, die
> billigste Stelle zuerst.

### Neu

- **Kaufen & Verkaufen** — der Reiter „Verkauf" heißt jetzt so und hat oben
  den Umschalter **Verkaufen | Kaufen**; die Wahl bleibt gemerkt
- **Kaufen:** Ware suchen und sehen, welche Terminals sie verkaufen — die
  günstigste Stelle zuerst, mit Preis je SCU, Ort und System, Vorrat (leer
  und fast leer in Rot), Kistengrößen und Alter der Meldung
- **Kaufen ohne Suche:** die günstigsten Einkaufspreise je Ware, oben, was
  beim Weiterverkauf am meisten übrig lässt — mit **Alle Waren | Aus dem
  Bergbau** wie beim Verkaufen

### Verbessert

- Der Signatur-Scanner braucht deutlich weniger Rechenzeit: Nach einem Fund
  sucht er nur noch um die Signatur herum, und ohne Signatur sieht er
  seltener nach. Das Spiel läuft dadurch flüssiger, erkannt wird dasselbe.

### Behoben

- Baupläne werden wieder abgehakt, wenn die Übersetzung den Gegenstandsnamen
  mit übersetzt (etwa „Helix II Bergbaulaser" statt „Helix II Mining
  Laser"). Schon so gespeicherte Baupläne werden beim nächsten Start
  zugeordnet.

## v3.91.2 - 2026-10-05

> Tippen in den Suchfeldern stockt nicht mehr: Die Liste wird erst neu
> aufgebaut, wenn du kurz innehältst, nicht mehr zwischen zwei Buchstaben.

### Behoben

- **Suchfelder stockten beim Tippen** — Bauplan-Liste, Herstellung, Shops,
  Verkauf, Lager, Hangar und Bergbau bauten ihre Ergebnisse schon nach
  200 ms Pause neu auf, also mitten im Wort; jeder Neuaufbau hielt die
  Eingabe bis zu zwei Sekunden fest. Jetzt wartet die Suche 400 ms, und die
  Bauplan-Liste baut ihre Zeilen verdeckt um

## v3.91.1 - 2026-10-05

> Windows Defender hat Verse-Kit fälschlich als Trojaner gemeldet und
> entfernt. Auslöser war die Texterkennung des Raffinerie-Scanners — sie ist
> abgeschaltet, bis es einen Weg gibt, den kein Virenschutz missversteht.

> [!important]
> Hat Windows Verse-Kit entfernt: diese Version neu installieren. Der
> Raffinerie-Knopf „Bildschirm lesen" sagt bis auf Weiteres nur, dass er
> abgeschaltet ist — Abtippen geht wie gewohnt.

### Behoben

- **Windows Defender meldete Verse-Kit als Trojaner** — der
  Raffinerie-Scanner startet keine Texterkennung im Hintergrund mehr.
  Gemeldet von Parsul (KRT)

## v3.91.0 - 2026-10-05

> Der Raffinerie-Scanner liest jetzt lieber zu wenig als falsch: Zahlen, bei
> denen die Terminal-Schrift Verwechslungen zulässt, tippst du lieber selbst
> nach. Und stehen mehrere Aufträge auf dem Bildschirm, wählst du, welcher
> ins Lager soll.

### Neu

- **Raffinerie-Scanner: mehrere Aufträge** — stehen zwei Auftragskarten
  nebeneinander, liest der Scanner beide und zeigt je Auftrag einen Knopf mit
  den ersten Rohstoffen und der Summe; der gewählte kommt ins Feld

### Behoben

- **Raffinerie-Scanner setzte falsche Zahlen ein** — die Null der
  Terminal-Schrift wurde als 8 gelesen. Zahlen mit 0 oder 8 stehen jetzt
  unter „nicht sicher" und werden nicht mehr eingesetzt

## v3.90.0 - 2026-10-04

> Was zum KRT Profit Basetool gehört, erkennst du jetzt auf einen Blick: Die
> Knöpfe dafür stehen in dessen Orange.

### Verbessert

- **Basetool-Knöpfe in KRT-Orange** — „Jetzt übertragen" im Lager, die
  Knöpfe auf der Basetool-Seite und der Export im Basetool-Format, in jedem
  Farbschema

## v3.89.0 - 2026-10-04

> Im Rohstofflager klappst du jetzt auf, was du wirklich nutzt: die
> Einzeleingabe, die Raffinerie-Ausbeute mit Scanner oder beides. Und unten
> wird kein Knopf mehr abgeschnitten.

### Verbessert

- **Rohstofflager: Einzeleingabe einklappbar** — wie die Raffinerie-Ausbeute;
  jeder Block merkt sich, ob er offen ist. Beim Berichtigen eines Postens
  klappt die Eingabe von selbst auf
- **Raffinerie-Scanner: Bild für den Fehlerbericht** — war eine Lesung leer
  oder unsicher, hebt Verse-Kit das Bild auf (die letzten drei) und schickt es
  mit, wenn du einen Fehlerbericht mit Bildern absendest. Gefunden: nur die
  Tabelle des Terminals; nichts gefunden: das verkleinerte Spielbild
- **Raffinerie-Scanner liest vorsichtiger** — eine Zahl gilt nur, wenn alle
  Lesungen sie gleich sehen; sonst steht der Rohstoff unter „nicht sicher"

### Behoben

- **„Lager löschen" war abgeschnitten** — „Jetzt übertragen" und „Lager
  löschen" stehen jetzt in einer eigenen Reihe
- **Raffinerie-Scanner auf breiten Bildschirmen** — er sucht das Terminal
  jetzt selbst auf dem ganzen Bild, auch auf 32:9, und lässt das
  Stationsprofil links daneben aus

## v3.88.0 - 2026-10-04

> Schluss mit Abtippen am Raffinerie-Terminal: Verse-Kit liest den
> Bildschirm und setzt die Ausbeute zum Gegenlesen ins Feld — eingetragen
> wird erst auf deinen Klick. Das Rohstofflager ist kompakter, zeigt Mengen
> wie das Spiel und überträgt auf Knopfdruck sofort ans Basetool.

### Neu

- **Raffinerie: „Bildschirm lesen"** — liest das Raffinerie-Terminal mit der
  Texterkennung von Windows und setzt Material, Qualität und Menge in das
  Feld „Raffinerie-Ausbeute eintragen". Ins Lager kommt nichts, bevor du
  „Posten eintragen" drückst; Zeilen, die nicht sicher lesbar waren, werden
  genannt statt geraten. Vorerst nur unter Windows
- **Rohstofflager: „Jetzt übertragen"** — gleicht das Lager sofort mit dem
  KRT Profit Basetool ab; der Knopf erscheint nur, solange der
  Lager-Abgleich verbunden ist
- **Nutzung zählen** — die tägliche Meldung zählt jetzt auch, wie oft im
  Lager von Hand eingetragen, eine Ausbeute eingetragen, der Bildschirm
  gelesen oder übertragen wurde. Nur die Anzahl, keine Mengen oder Namen
- **Verse-Kit im Hauptmenü** — im Versionskasten des Spiels stehen jetzt
  Version und Adresse von Verse-Kit, hinter den Zeilen anderer Werkzeuge,
  die unangetastet bleiben

### Verbessert

- **Angaben im Spiel kommen sofort zurück** — schreibt ein anderes Werkzeug
  die Textdatei des Spiels neu, trägt Verse-Kit seine Angaben nach wenigen
  Sekunden wieder ein statt erst nach Stunden

- **Rohstofflager: Mengen wie im Spiel** — SCU stehen mit drei
  Nachkommastellen (0,020 · 3,960), ganze Mengen ohne
- **Rohstofflager: Edelsteine zuerst** — Stückware steht als eigener Block
  oben, die SCU-Ware darunter; die Spaltensortierung gilt in jedem Block
- **Rohstofflager: kompakter** — Menge und Qualität stehen nebeneinander,
  die doppelte Erklärung oben ist weg

### Behoben

- **Bekannte Fehler in CIGs Spieldaten berichtigt** — wo die Spieldaten
  nachweislich danebenliegen, rechnet Verse-Kit mit dem gemeinten Wert und
  sagt es dazu: Aztalan-Beine (Schadensminderung bei Qualität 0 ×0,9 statt
  ×9), Bauplan DayBreak (stand als FullForce da), Ruf beim Red-Wind-Auftrag
  „Straightforward Cargo Recovery" (Red Wind Linehaul statt Citizens For
  Prosperity) und das LH86-Magazin aus dem NorthRock-Boss-Topf
- **Ruf-Angaben wurden bei jedem Eintragen neu geladen** — sie kommen jetzt
  nur noch, wenn sich der Spielstand ändert

## v3.87.1 - 2026-10-04

> Auf sehr breiten Bildschirmen ist der neutrale Blickwinkel im Spiel gar
> nicht einstellbar. Die FOV-Seite sagt das jetzt, statt einen Wert zum
> Eintragen und einen unmöglichen Sitzabstand zu nennen.

### Behoben

- **FOV-Seite auf 32:9** — liegt der neutrale Wert unter dem kleinsten, den
  das Spiel zulässt, steht dort „nicht einstellbar" und der Rat, den
  kleinsten Wert zu nehmen; am kleinsten Wert heißt es „Passt"

## v3.87.0 - 2026-10-04

> Der Verkauf zeigt auf Knopfdruck alles, was du abbauen kannst, sortiert
> nach Wert — so bleibt kein Riccite mehr liegen. Neue Schiffe heißen nach
> einem Patch wieder richtig, die Update-Suche findet auch auf Rechnern ohne
> passendes Zertifikat wieder neue Versionen, und die FOV-Seite liest den
> Wert aus dem Spiel jetzt richtig.

> [!important]
> Wer seit Wochen keine Update-Meldung mehr bekommen hat: Diese Version
> einmal von Hand laden und installieren — danach kommen Updates wieder von
> selbst.

### Neu

- **Verkauf: „Alle Waren" und „Aus dem Bergbau"** — der zweite Knopf zeigt
  jedes Erz, das man abbauen kann, vollständig und nach Preis sortiert

### Behoben

- **FOV-Seite verglich zwei verschiedene Winkel** — der Wert aus dem Spiel
  steht jetzt so da wie im Menü unter „Sichtfeld", und die Bewertung stimmt.
  Liegt der neutrale Wert unter dem, was das Spiel zulässt, steht das dabei

- **Neue Schiffe als `@vehicle_Name…` im Flottenmanager** — wer die
  Originaltexte eingerichtet hat, bekommt sie nach jedem Spiel-Patch frisch
  aus dem Spiel. Gemeldet von Bushwick4712 (KRT)
- **Update-Suche scheiterte still an einem fehlenden Zertifikat** — sie geht
  dann über die Verbindung von Windows und findet neue Versionen wieder.
  Gemeldet von Bushwick4712 (KRT)
- **Abgeschnittene Werte in der Herstellung** — bei großer Schrift stehen
  Faktor und Spanne unter dem Regler statt rechts abgeschnitten
- **„Aufprallwucht" ist der Schaden** — die Herstellung nennt die Eigenschaft
  jetzt „Schaden (Aufprallkraft)", bei Mining-Lasern „Laserleistung" wie im
  Spiel. Gemeldet von Bushwick4712 (KRT)
- **MaxOx-Waffen standen unter Aegis Dynamics** — NDB- und NN-Waffen zeigen
  jetzt ihren richtigen Hersteller

## v3.86.1 - 2026-10-04

> „Was noch fehlt" zeigt wieder nur, was deinen Schiffen fehlt.

### Behoben

- **Vorgemerkte Baupläne unter „Was noch fehlt"** — was du zum Bauen
  vormerkst, steht nur noch unter „Was ich farmen muss", nicht mehr als
  Schiffsteil

## v3.86.0 - 2026-10-04

> Die Bauplan-Liste erklärt ihre Zeichen jetzt selbst: Oben steht eine
> Legende, die beim Rollen stehen bleibt, und Stern und Vormerken sind
> gleich groß und stehen in jeder Zeile an derselben Stelle. Im Hangar
> findest du deine Schiffe jetzt über ein Suchfeld, statt zu rollen.

### Neu

- **Legende in der Bauplan-Liste** — Stern, Vormerken und Startbauplan sind
  oben erklärt und bleiben beim Rollen sichtbar
- **Suchfeld im Hangar** — oben fest über der Liste, findet Schiffe nach Name
  und nach dem eigenen Namen im Spiel

### Verbessert

- **Stern und Vormerken gleich groß** — beide Zeichen stehen in jeder Zeile
  an derselben Stelle, auch wenn eines davon fehlt
- **Vormerken nur, was du herstellen kannst** — das Zeichen sitzt nur an
  Bauplänen, die du hast; schon Vorgemerktes lässt sich weiter herunternehmen
- **Startbaupläne mit eigenem Zeichen** — ein Geschenk statt der Raute, die
  jetzt fürs Vormerken steht
- **Hangar kürzer erklärt** — die Texte oben sind auf das Nötige gekürzt

### Behoben

- **Vormerken mal da, mal nicht** — das Zeichen sprang je nach Zeile an eine
  andere Stelle
- **Trefferzahl abgeschnitten** — die Zahl rechts neben den Auswahlfeldern
  steht wieder vollständig da
- **Benanntes Schiff ohne Namensfeld** — ein Schiff, dem du schon einen Namen
  im Spiel gegeben hast, lässt sich wieder umbenennen (etwa die F7C-M Super
  Hornet Mk II)

## v3.85.0 - 2026-10-04

> Direkt aus der Bauplan-Liste zum Farmen vormerken — und an jeder Zeile
> sehen, was schon vorgemerkt ist. Dazu ein Name, überall gleich
> geschrieben.

### Neu

- **Zum Farmen vormerken in der Bauplan-Liste** — an jedem Bauplan, den du
  hast, sitzt ein Zeichen: ein Klick merkt ihn mit seinen Rohstoffen unter
  „Was ich farmen muss" vor, ein zweiter nimmt ihn wieder herunter.
  Vorgemerktes steht in Markenfarbe

### Verbessert

- **Tippen in der Bauplan-Liste** — die Merkliste wird beim Filtern nicht
  mehr für jede Zeile neu gelesen

### Behoben

- **„Vorgemerkt" abgeschnitten** — in der Herstellung steht der Hinweis
  jetzt in einer eigenen Zeile unter den Knöpfen

- **Einheitlicher Name** — in allen Texten steht jetzt Verse-Kit, nicht
  mal so, mal so
- **Scharfe Darstellung ohne Test-Vermerk** — die Option ist fertig und
  heißt auch so

## v3.84.0 - 2026-10-04

> Weniger Warten beim Umschalten: Der Hangar baut seine Schiffe stückweise
> auf, große Spieldateien werden nur noch gelesen, wenn sie sich geändert
> haben, und jeder Seitenwechsel ist ein Stück leichter.

### Verbessert

- **Hangar schneller** — die Schiffskarten entstehen nach und nach, die
  ersten sofort, der Rest beim Hinrollen. Die Schiffsnamen aus der
  Sprachdatei des Spiels werden nur noch neu gelesen, wenn sich die Datei
  geändert hat — auch nach dem Schließen und erneuten Öffnen des Fensters
- **Steuerung schneller** — die Sprachdatei des Spiels wird nicht mehr bei
  jedem Aufbau neu gelesen
- **Jeder Seitenwechsel leichter** — das Mitschreiben für den
  Fehlerbericht bremst beim Umschalten nicht mehr

## v3.83.0 - 2026-10-04

> Schneller umschalten: Verse-Kit baut die Seiten jetzt vor, während du
> nichts tust — beim Anklicken stehen sie sofort da. Läuft Star Citizen,
> wartet es damit.

### Verbessert

- **Seiten stehen sofort da** — ist das Fenster offen und du klickst
  gerade nicht, baut Verse-Kit die übrigen Seiten nacheinander vor, die
  meistbenutzten zuerst. Jede Eingabe hat Vorrang, und solange Star Citizen
  läuft, wird nichts vorgebaut

## v3.82.0 - 2026-10-04

> Ein Bild im ganzen Programm: Jede Liste hat jetzt Streifen, damit du
> Zeilen leichter auseinanderhältst. Dazu lassen sich Filter mit einem Klick
> zurücksetzen, und das Programm nennt sich überall Verse-Kit.

### Verbessert

- **Streifen in allen Listen** — ab der zweiten Zeile ist jede zweite
  heller hinterlegt: Bergbau, Raffinerien, Herstellung samt Zutaten, Shops,
  Was ich farmen muss, Einkaufsliste, Ausstattung, Zerlegen, Aufträge &
  Protokoll, Bauplan-Liste, Bauplan-Fortschritt, Statistik, Steuerung,
  Achsen, Patch-Änderungen und Serverstatus
- **Bergbau aufgeräumt** — oben die Signatur-Werkzeuge, darunter Suche,
  Filter und die Liste. Die Suchfelder in Bergbau und Herstellung gehen über
  die volle Breite und sagen im Feld, was hineingehört
- **Jedes Eingabefeld sagt, was hineingehört** — Lager, Handelslager,
  Verkauf, Hangar, Wunschliste, Bergung, Shops, Zerlegen, Ausstattung,
  Einstellungen, Einrichtung und Anlernen zeigen im leeren Feld einen
  Hinweis mit Beispiel; Suchfelder ohne Beschriftung daneben

### Behoben

- **Zurücksetzen fehlte in den Filtern** — in Herstellung, Bergbau und den
  übrigen Seiten mit Auswahlfeldern steht rechts „Zurücksetzen", sobald
  etwas gewählt ist
- **„Passt in keines deiner Schiffe" bei Rüstung** — der Hinweis steht nur
  noch bei Schiffsteilen; Rüstung, Kleidung und FPS-Waffen bekommen ihn
  nicht mehr
- **Alter Name in den Texten** — wo „der Watcher" stand, steht jetzt
  Verse-Kit

## v3.81.0 - 2026-10-04

> SCU oder cSCU? VerseKit passt jetzt auf, dass Raffinerie-Zahlen nicht
> hundertfach im Lager landen. Die Shops zeigen von Anfang an, dass es dort
> auch Schiffe gibt, und die Seitenleiste ist neu sortiert.

### Neu

- **Einheit direkt in der Zeile** — beim Eintragen der Raffinerie-Ausbeute
  darf eine Zeile ihre Einheit selbst nennen (`Stileron 330 43 cSCU`). Dann
  gilt sie, egal was oben eingestellt ist
- **Warnung bei verwechselter Einheit** — eine Menge ab 100 SCU oder eine
  Kommazahl in cSCU bekommt einen Hinweis, bevor sie eingetragen wird. Beim
  Eintippen steht außerdem da, was im Lager ankommt (`= 0,43 SCU im Lager`)

### Verbessert

- **Shops zeigen die Schiffe** — ohne Eingabe stehen alle Bereiche zum
  Anklicken da, die Schiffe zuerst. Das Suchfeld sagt „Teil, Schiff oder
  Hersteller", und die Zählzeile nennt Teile und Schiffe
- **Seitenleiste neu sortiert** — die Werkstatt folgt dem Ablauf:
  Herstellung, Was ich farmen muss, Rohstofflager, Bergbau, Raffinerien. Die
  Shops stehen jetzt unter „Handel & Einkauf"
- **Streifen im Lager** — im Rohstofflager und im Handelslager ist ab der
  zweiten Zeile jede zweite heller hinterlegt, zugeklappt wie aufgeklappt.
  Der Posten, den du gerade bearbeitest, hebt sich noch einmal ab

## v3.80.0 - 2026-10-04

> Bestes und schlechtestes Material rechnen jetzt genau wie das
> Fertigungsterminal: Reicht eine Güte nicht, wird mit der nächsten
> aufgefüllt. Dazu steht im Lager die Einheit an jeder Menge, und
> Aufklappen lässt die Liste stehen, wo du warst.

### Verbessert

- **Bestes / Schlechtestes Material wie im Spiel** — reicht die beste (bzw.
  schlechteste) Güte nicht für die Menge, wird mit der nächsten aufgefüllt.
  Der Regler zeigt die Durchschnittsgüte, „hast du" zählt den ganzen
  Bestand, und abgezogen wird in genau dieser Reihenfolge. Ändert sich die
  Anzahl, wird neu gerechnet
- **Einheit an jeder Menge im Rohstofflager** — SCU oder Stück steht direkt
  an der Zahl
- **Zutatenzeilen in der Herstellung** — Güte-Hinweis und Kaufpreis stehen
  in einer eigenen Zeile und schieben sich nicht mehr über den
  Materialnamen

### Behoben

- **Seite sprang beim Aufklappen nach oben** — im Bergbau, im Rohstofflager
  und überall, wo sich etwas aufklappen oder löschen lässt, bleibt die
  geklickte Zeile jetzt an ihrer Stelle
- **Abgeschnittene Knopfzeile in der Herstellung** — die Rückmeldung nach
  „Hergestellt" steht jetzt in einer eigenen Zeile darunter und bricht um;
  „Zum Farmen vormerken" wird nicht mehr aus dem Fenster geschoben

## v3.79.0 - 2026-10-04

> Herstellen wie am Terminal im Spiel: Bestes oder schlechtestes Material
> mit einem Klick, die Güte auch genau eintippen — und abgezogen wird genau
> das Material, das du eingestellt hast. Dazu ein aufgeräumtes Rohstofflager.

### Neu

- **Bestes / Schlechtestes Material** — in der Herstellung füllt ein Klick
  jede Zutat mit der besten oder der schlechtesten Güte aus deinem Lager, wie
  am Fertigungsterminal. Die Wahl bleibt gespeichert
- **Güte per Hand eingeben** — neben jedem Qualitätsregler steht ein Feld.
  Tippst du eine Güte ein, läuft der Regler mit; ziehst du am Regler, steht
  der Wert im Feld
- **Von „Was ich farmen muss" direkt zur Herstellung** — ein Klick auf einen
  vorgemerkten Gegenstand öffnet sein Rezept. Baust du ihn dort, sinkt die
  vorgemerkte Stückzahl um genau die gebaute Menge, und abgezogen wird auch
  nur das Material dafür: zehn vorgemerkt, einen gebaut, bleiben neun

### Verbessert

- **Es wird das eingestellte Material abgezogen** — „Hergestellt" nimmt
  zuerst die Posten genau der eingestellten Güte, dann die nächstbessere.
  Gutes Material bleibt liegen, wenn du mit schlechterem baust

- **Gleiche Materialien gebündelt** — liegt ein Material in mehreren Güten
  oder an mehreren Orten, zeigt das Lager eine Zeile mit Gesamtmenge,
  Güte-Spanne (etwa 500–900) und Ort bzw. Zahl der Orte. Ein Klick klappt die
  einzelnen Posten auf und wieder zu. Suchst du nach einem Ort, klappt das
  passende Material von selbst auf

## v3.78.0 - 2026-10-04

> Ein Reiter weniger: Die eigenen Schiffsnamen für das Abrufterminal vergibst
> du jetzt direkt im Hangar, an jedem Schiff. Und beim Anlernen der Ziffern
> ist das Bild deutlich größer.

### Verbessert

- **Namen im Spiel direkt im Hangar** — jedes Schiff im Hangar hat ein Feld
  „Name im Spiel" samt Stern; was du einträgst, landet wie bisher von selbst
  im Spiel. Die Suche im Hangar findet ein Schiff auch über deinen eigenen
  Namen. Der eigene Reiter „Schiffe benennen" entfällt
- **Anlernen mit größerem Bild** — der gescannte Ausschnitt wird im
  Anlern-Fenster mehrfach vergrößert, die Ziffern sind gut zu lesen

## v3.77.1 - 2026-10-04

> Eine Absicherung im Hintergrund: Eingabefelder, Schalter und Regler hängen
> jetzt fest an ihrem Fenster.

### Behoben

- **Felder, die aufs Tippen nicht reagierten** — Such- und Eingabefelder,
  Schalter und Regler sind jetzt fest an ihr Fenster gebunden. Lief nebenher
  ein zweites Fenster des Programms, konnte eine Suche sonst still ins Leere
  laufen

## v3.77.0 - 2026-10-04

> Das große Fenster schließt jetzt, ohne das Overlay anzuhalten: Es ist
> sofort weg, aufgeräumt wird danach in kleinen Schritten.

### Verbessert

- **Schließen des Hauptfensters ohne Hänger** — bisher stand das Overlay
  beim Schließen bis zu einer Sekunde still, je mehr Seiten offen waren,
  desto länger. Jetzt verschwindet das Fenster sofort, und der Abbau läuft
  in kleinen Portionen, zwischen denen das Overlay weiter reagiert

## v3.76.0 - 2026-10-04

> VerseKit ist flotter geworden: Lange Listen wie die Steuerung bauen beim
> Öffnen nur noch, was du siehst, und „Was ist neu" klappt ältere Versionen
> erst auf, wenn du sie anklickst.

### Verbessert

- **Steuerung und andere lange Listen öffnen schneller** — beim ersten
  Öffnen werden nur die sichtbaren Zeilen eingerichtet, der Rest kommt beim
  Rollen. Auf der Steuerung geht das Öffnen damit rund eine Sekunde schneller
- **„Was ist neu" öffnet schneller** — ältere Versionen werden erst gebaut,
  wenn du sie aufklappst

## v3.75.0 - 2026-10-04

> Von der Farmliste geht es jetzt mit einem Klick dorthin, wo du farmen
> kannst: Rohstoff anklicken, und der Bergbau zeigt ihn aufgeklappt mit allen
> Fundorten. Außerdem startet VerseKit spürbar schneller.

### Verbessert

- **Von der Farmliste direkt zu den Fundorten** — ein Klick auf einen
  Rohstoff unter „Was ich farmen muss" öffnet den Bergbau mit genau diesem
  Rohstoff, aufgeklappt mit allen Orten, an denen es ihn gibt
- **Schnellerer Start** — die Textdatei des Spiels wird je Programmlauf nur
  noch einmal aus der `Data.p4k` gelesen statt dreimal, und die Suche darin
  dauert Hundertstel statt Sekunden. Gerade beim ersten Start nach der
  Installation oder nach einem Spiel-Patch reagiert VerseKit dadurch deutlich
  früher

### Behoben

- **Der Sprung in den Bergbau wirkte nur beim ersten Mal** — ab dem zweiten
  Besuch stand die Bergbau-Seite leer da statt beim gewählten Rohstoff

## v3.74.0 - 2026-10-03

> Die Farmliste rechnet jetzt mit Stückzahlen: Wer zwei Rüstungen bauen will
> — eine für sich, eine für einen Freund —, stellt am vorgemerkten Teil auf 2,
> und die Summe oben zeigt sofort, wie viel insgesamt zu farmen ist. Im
> Bergbau stehen die Lagrange-Punkte jetzt so da, wie sie im Spiel heißen, und
> die Issue-Council-Suche findet auch alte, übersetzte Auftragstitel.

### Neu

- **Stückzahl an vorgemerkten Teilen** — mit Minus und Plus neben
  „Streichen" stellst du ein, wie oft ein Teil gebaut werden soll. Die Summe
  der fehlenden Rohstoffe rechnet sofort mit

### Verbessert

- **„Was ich farmen muss" zeigt zuerst die Summe** — was dir insgesamt an
  Rohstoffen fehlt, samt Fundorten, steht jetzt oben. Die vorgemerkten
  Bauteile mit ihren Zutaten folgen darunter

- **Der Käfer im Auftragsverlauf reagiert sofort** — die englischen Titel
  werden schon beim Öffnen der Seite im Hintergrund geladen, statt beim
  ersten Klick

### Behoben

- **Bergbau-Orte heißen jetzt wie im Spiel** — statt „Lagrange B" steht dort
  „ARC L5 · CRU L4 · MIC L3", statt „Pyro Belt (Cool 2)" „PYR6 L1–L5". Die
  alten Namen waren Vorlagen aus den Daten, die im Spiel niemand findet. Die
  Suche findet den Punkt auch mit Strich („CRU-L4"). Zwei Vorlagen ohne Ort im
  Spiel sagen das jetzt dazu
- **Issue-Council-Suche bei alten übersetzten Titeln** — ein Auftrag, der
  noch mit einer früheren Übersetzung im Verlauf steht („Notfall: Blinding
  Hope in Schwierigkeiten"), wird jetzt mit dem englischen Titel gesucht
  („Emergency: Blinding Hope in Trouble") statt auf Deutsch. Und englische
  Ortsangaben wie „Fuel Tanks" bleiben im Suchbegriff, statt wegzufallen.
  Gemeldet von Zwaersch

## v3.73.0 - 2026-10-03

> Hängt ein Auftrag? Im Auftragsverlauf sitzt jetzt an jeder Zeile ein Käfer,
> der den Auftrag im Issue Council sucht — mit dem englischen Titel, auch wenn
> du das Spiel auf Deutsch spielst. So siehst du sofort, ob der Fehler schon
> gemeldet ist, und kannst ihn bestätigen.

### Neu

- **Aufträge im Issue Council suchen** — der Käfer an jeder Zeile im
  Auftragsverlauf öffnet die Suche im Issue Council. Gesucht wird immer mit
  dem englischen Originaltitel; Marken wie `[BP]` und eingesetzte Namen oder
  Orte fallen dabei weg, damit die Suche alle Aufträge dieser Art findet.
  Vorschlag von Zwaersch
- **Verweis zum Spectrum-Forum** — oben im Auftragsverlauf, für alles, was
  im Issue Council noch keine Meldung hat

## v3.72.0 - 2026-10-03

> Zwei kleine Verbesserungen: Beim Benennen von Schiffen steht jetzt dabei,
> dass der Name auch für die Schiffe anderer Spieler gilt. Und das
> Hauptfenster heißt „Verse-Kit — Einstellungen" — wer streamt, kann das
> Overlay damit in OBS gezielt einblenden.

### Verbessert

- **Schiffe benennen sagt jetzt klar, wo der Name überall steht** — ein
  eigener Name gilt für jedes Schiff dieses Musters im Spiel, auch für die
  Schiffe anderer Spieler beim Scannen. Der Hinweis auf der Seite nennt das
  jetzt, damit niemand im Spiel davon überrascht wird
- **Das Hauptfenster heißt jetzt „Verse-Kit — Einstellungen"** — so lässt es
  sich vom Overlay unterscheiden. Wer streamt, kann das Overlay in OBS als
  eigene Fensteraufnahme zeigen, ohne dass versehentlich das Hauptfenster im
  Bild landet

## v3.71.0 - 2026-10-03

> VerseKit soll leichter zu bedienen werden. Dafür zählt die anonyme
> Nutzungsmeldung jetzt auch, welche Seiten geöffnet werden und wie viele
> Klicks es bis dorthin braucht — so lässt sich sehen, was schwer zu finden
> ist, und es kann nach vorn rücken. Wer das nicht möchte, schaltet es unter
> *Einstellungen → Allgemein* ab; dann wird gar nichts gezählt.

### Neu

- **Nutzung zählen umfasst jetzt auch die Seiten** — die tägliche, anonyme
  Meldung sagt zusätzlich, welche Seiten im Hauptfenster wie oft geöffnet
  werden und wie viele Klicks es bis dorthin braucht. So lässt sich sehen,
  was schwer zu finden ist. Nur Seiten-Kennungen, keine Inhalte, keine
  Suchbegriffe. Wer *Nutzung zählen lassen* ausschaltet, wird gar nicht erst
  mitgezählt

## v3.70.4 - 2026-10-03

> Eine Wartungsfassung: Der Quelltext ist aufgeräumt, an der Bedienung
> ändert sich nichts.

### Verbessert

- **Aufgeräumter Quelltext** — die Erklärungen im Code beschreiben nur noch,
  was er tut

## v3.70.3 - 2026-10-02

> Der Lager-Abgleich mit dem Basetool sortiert jetzt richtig: Materialien ins
> Rohstofflager mit ihrer Qualität, Items ins Handelslager in ganzen Stück.
> Was schon falsch einsortiert war, räumt der nächste Abgleich von selbst auf.

### Behoben

- **Basetool-Lager: Materialien und Items landen im richtigen Lager** —
  Materialien kommen ins Rohstofflager und behalten ihre Qualität, Items
  kommen ins Handelslager und zählen in ganzen Stück. Bisher landeten manche
  Materialien ohne Qualität im Handelslager und Items im Rohstofflager; beim
  nächsten Abgleich hätte das Material im Basetool ausgebucht werden können.
  Falsch Einsortiertes zieht beim nächsten Abgleich von selbst um, ohne dass
  im Basetool etwas aus- oder eingebucht wird. Alte Posten, die im Basetool
  unter Qualität 0 stehen, bekommen dabei ihre echte Qualität aus dem
  Rohstofflager. Im Handelslager zeigen Items ihre Stückzahl und lassen sich
  dort auch ändern. Gemeldet von greluc (KRT)

## v3.70.2 - 2026-10-02

> Die Übersetzungen von Luftwerft lassen sich wieder einsetzen, und die
> Übersetzungsseite beschränkt sich auf LIVE und PTU.

### Verbessert

- **Übersetzung: nur noch LIVE und PTU** — Tech-Preview steht nicht mehr
  zur Wahl

### Behoben

- **Übersetzung: Luftwerft lädt wieder** — jede Luftwerft-Sprache brach mit
  „Hat nicht geklappt: 'repo'" ab, in jedem Kanal

## v3.70.1 - 2026-10-02

> Ein schneller Nachschlag zu den Shops: Wer einen Ort gewählt hat und dann
> ein Teil anklickt, sieht jetzt wieder direkt dessen Läden.

### Behoben

- **Shops: ein Teil anklicken zeigt wieder seine Läden** — mit gewähltem Ort
  sprang die Seite nach dem Klick zurück auf die ganze Liste, die Läden
  standen unsichtbar darunter. Die Zeile über der Liste nennt außerdem die
  Zahl der Teile am gewählten Ort statt aller

## v3.70.0 - 2026-10-02

> Wo bekomme ich das hier, wo ich gerade stehe? In den Shops wählst du jetzt
> einen Ort und siehst nur, was dort im Regal steht. Dazu tippt es sich in
> allen Suchfeldern wieder flüssig.

### Neu

- **Shops: nach Ort filtern** — ein eigenes Feld „Ort": tippen, Ort aus der
  Liste wählen, und Suche und Auswahlmenüs zeigen nur noch, was dort verkauft
  wird. Beim gewählten Teil stehen dann nur die Läden an diesem Ort. Beim
  ersten Öffnen nach dem Update lädt die Seite ihre Daten einmal neu (knapp
  eine Minute)

### Verbessert

- **Basetool-Abgleich schneller bei Lager und Hangar** — änderst du etwas im
  Rohstofflager, Handelslager oder Hangar, gleicht Verse-Kit nach rund
  20 Sekunden ab, wie schon bei den Bauplänen. Bisher kam es erst mit dem
  nächsten Fünf-Minuten-Takt beim Basetool an
- **Kästchen eindeutig** — ausgeschaltet zeigen sie jetzt einen leeren Kreis
  wie in der Bauplan-Liste, eingeschaltet einen grünen Haken. Vorher stand
  auch im ausgeschalteten Zustand ein grauer Haken da, etwa bei „als gestohlen
  markiert" im Handelslager

### Behoben

- **Kein Ruckeln mehr beim Tippen in Suchfeldern** — Bauplan-Liste, Shops,
  Herstellung, Bergbau, Lager und alle Auswahlfelder bauten ihre Liste bei
  jedem Buchstaben neu auf. Jetzt erst, wenn du kurz innehältst; das Feld
  selbst reagiert sofort
- **Shops: das Suchfeld versprach „Ware, Shop oder Ort"** — gesucht wurde aber
  nur nach Teil und Hersteller. Dafür gibt es jetzt das Ortsfeld
- **Bauplan-Liste: alle Wege erreichbar** — hat ein Bauplan viele Wege (etwa
  zwölf beim Comer Scraper Module), ragten die aufgeklappten „weiteren Wege"
  unten aus dem Fenster und ließen sich nicht rollen. Jetzt rollen sie in
  einem eigenen Bereich

## v3.69.0 - 2026-10-02

> Im Auftragstext siehst du wieder für Stanton, Pyro und Nyx getrennt, welche
> Baupläne dir noch fehlen. Dazu kommt das Auftragsende bei scmdb.net nur noch
> einmal an.

### Verbessert

- **Nutzung zählen** meldet zusätzlich, ob neue Versionen bei dir von selbst
  eingespielt werden (ja/nein). So sehe ich, wie viele die automatischen
  Updates nutzen. Steht in der Datenschutz-Erklärung, abschaltbar wie bisher

### Behoben

- **Baupläne im Auftragstext wieder je System** — gibt ein Auftrag in
  Stanton, Pyro und Nyx verschiedene Baupläne her, steht im Spiel wieder für
  jedes System eine eigene Liste. Seit dem Wechsel der Datenquelle war es eine
  gemeinsame, und man sah nicht mehr, wo einem noch etwas fehlt. Gemeldet von
  Zwaersch (KRT)
- **scmdb.net: Auftragsende nur noch einmal** — wer sich mit einem laufenden
  Auftrag ausloggt, meldete das Ende bisher zweimal, das zweite Mal ohne
  Auftragsnamen. Jetzt kommt genau ein Ende an

## v3.68.0 - 2026-10-01

> Läuft Windows bei dir mit 150 % Skalierung, etwa am 4K-Bildschirm, und wirkt
> Verse-Kit verwaschen? Dann probier die neue scharfe Darstellung: gleiche
> Größe, aber gestochen scharf.

### Neu

- **Scharfe Darstellung (Test)** — bei Windows-Skalierung über 100 % zeichnet
  Verse-Kit selbst in voller Auflösung, statt von Windows hochgerechnet zu
  werden. Fenster, Seiten und Overlay bleiben so groß und dort, wo sie waren,
  sind aber scharf. Einschalten unter *Einstellungen → Darstellung*, wirkt nach
  einem Neustart. Ab Werk aus, solange es getestet wird. Gemeldet von greluc
  (KRT)

## v3.67.0 - 2026-10-01

> Du trackst deine Baupläne auf scmdb.net? Dann musst du ab jetzt nichts mehr
> exportieren und hochladen: Verse-Kit meldet neue Baupläne und laufende
> Aufträge direkt dorthin — ohne zusätzliches Programm, einfach einschalten.

### Neu

- **Mit scmdb.net verbinden** — Verse-Kit meldet neue Baupläne und laufende
  Aufträge direkt an scmdb.net, ganz ohne Export und Hochladen. Einschalten
  unter *Einstellungen → Allgemein*, dann auf scmdb.net oben rechts „Watcher"
  aktivieren — die Seite muss dafür offen sein. Übernommen wird nur aus LIVE
  und HOTFIX, Baupläne immer unter ihrem englischen Namen, damit scmdb sie
  sicher zuordnet. Ab Werk aus. Danke an Krovax (scmdb) für die Schnittstelle

### Verbessert

- **Basetool-Abgleich vorsichtiger** — nach einem Fehler wartet Verse-Kit
  länger, bevor es neu versucht. Sperrt das Basetool die Verbindung oder fehlt
  ein Recht, versucht es gar nicht mehr von selbst, sondern erst beim nächsten
  Start oder auf „Jetzt abgleichen". Abgeglichen wird nur, wenn feststeht,
  welcher Account deiner ist, und Baupläne, die nur in den Protokollen eines
  anderen Accounts stehen, gehen nicht hinaus. Gemeldet von greluc (KRT)
- **Zugangsdaten unter Linux** — lehnt dein Schlüsselbund das Speichern ab,
  sagt Verse-Kit das jetzt, statt still in eine Datei auszuweichen. Ist die
  Datei mit den Zugangsdaten für andere lesbar, wird sie abgesichert oder
  nicht benutzt. Der Hinweis „liegt in einer Datei" erscheint nur noch, wenn es
  wirklich so ist. Gemeldet von greluc (KRT)
- **Trennen** löscht jetzt auch die Vorgängerfassung des abgeglichenen Stands.
  Die Datenschutz-Erklärung sagt genauer, was zum Basetool-Abgleich auf deinem
  Rechner liegt und wohin es mitwandert. Gemeldet von greluc (KRT)

## v3.66.0 - 2026-10-01

> Nach einem Patch flackert es, Texturen spinnen oder das Spiel ruckelt? Oft
> hilft es, die alten Shader wegzuwerfen. Das geht jetzt mit einem Knopf —
> Verse-Kit findet die Ordner selbst und lässt deine Grafikeinstellungen in
> Ruhe.

### Neu

- **Shader-Cache leeren** — ein Knopf unter *Einstellungen → Sichern &
  Zurücksetzen* leert die Shader-Speicher von Star Citizen und der
  Grafiktreiber sowie alte Absturzberichte. Hilft bei Grafikfehlern oder
  Rucklern nach einem Patch. Findet die Ordner selbst, unter Linux auch im
  Wine-Präfix; die Grafikeinstellungen bleiben erhalten, und solange das Spiel
  läuft, passiert nichts. Vorschlag von Blackd0g84 (KRT)

## v3.65.0 - 2026-10-01

> Wie viele nutzen Verse-Kit eigentlich wirklich? Die Downloads verraten das
> nicht — deshalb meldet sich das Werkzeug jetzt einmal am Tag, ganz ohne
> Kennung. So sehe ich, was gebraucht wird und wohin die Arbeit gehen soll.

> [!important]
> **Verse-Kit zählt jetzt mit, wie viele es nutzen.** Einmal am Tag meldet es
> Version, System, Sprache und welche Bereiche an sind — ohne Kennung, Namen
> oder Handle. Abschalten: *Einstellungen → Allgemein → Nutzung zählen*. Was
> genau hinausgeht, steht in der Datenschutz-Erklärung.

### Neu

- **Nutzung zählen** — einmal am Tag eine Meldung ohne Kennung, damit sich
  sehen lässt, wie viele Verse-Kit wirklich nutzen und welche Bereiche. Ab
  Werk an, unter *Einstellungen → Allgemein* abschaltbar. Vorschlag von
  Choopa (Luftwerft)

## v3.64.2 - 2026-10-01

> Beim Einlesen in scmdb.net müssen jetzt kaum noch Baupläne von Hand
> zugeordnet werden — Magazine landen beim Magazin, nicht bei der Waffe.

### Behoben

- **scmdb.net ordnet Magazine und Schilde richtig zu** — Magazine mit
  „(… Schuss)", Namen mit Anführungszeichen und der Oracle-Helm kamen bisher
  als Rückfrage an, und der Vorschlag für ein Magazin war die Waffe. Nur wo
  ein Name wirklich zu mehreren Teilen passt, fragt scmdb noch nach.
  Gemeldet von Zwaersch (KRT)

## v3.64.1 - 2026-10-01

> Deinen Bauplan-Bestand kannst du wieder bei scmdb.net einlesen. Und wer in
> der Bauplan-Liste auf „Datei speichern …" klickt, landet jetzt direkt bei
> allen Formaten auf einen Blick.

### Verbessert

- **„Datei speichern …" in der Bauplan-Liste führt zu *Sichern &
  Zurücksetzen → Bestand ausgeben*** — dort stehen Basetool, scmdb.net und
  die vollständige Sicherung nebeneinander. Der Knopf „In die Ablage" in der
  Liste entfällt; die Ablage liegt auf derselben Seite. Gemeldet von
  Zwaersch (KRT)

### Behoben

- **scmdb.net nimmt die ausgegebene Datei wieder an** — beim Einlesen unter
  „Import Watcher History" kam bisher „Unrecognized format". Gemeldet von
  Zwaersch (KRT)

## v3.64.0 - 2026-09-30

> Im Hangar lassen sich jetzt Racks und Lackierungen tauschen — nur die, die
> wirklich an dein Schiff passen, und nach einem Rack-Tausch mit den richtigen
> Plätzen darunter. Dazu steht in jedem Auftragstext mit Bauplan-Angaben, wem
> er Ruf bringt und in welcher Region er spielt.

### Neu

- **Racks und Lackierungen tauschen** — unter *Mein Hangar → Ausstattung*
  lassen sich Raketen-, Torpedo- und Bomben-Racks sowie Lackierungen wählen,
  und zwar nur die, die wirklich an dein Schiff passen. Nach einem Rack-Tausch
  stehen dessen Plätze darunter — an der Eclipse etwa 20 Bomben statt
  3 Torpedos.

### Verbessert

- **Wem ein Auftrag Ruf bringt und wo er spielt** — Partei und Art
  („Headhunters +150 Standing") und die Region („Pyro (Bloom)") stehen jetzt
  in jedem Auftragstext mit Bauplan-Angaben, die Ruf-Zeilen blau
  hervorgehoben.

### Behoben

- **Leere Auswahl bei Torpedos und Raketen in eingebauten Racks** — dort stehen
  jetzt die passenden Torpedos und Raketen zur Wahl.

## v3.63.1 - 2026-09-30

> Wer mit hoher Auflösung spielt, hat es gemerkt: Der Signatur-Scanner kam
> mit der großen HUD-Schrift kaum zurecht, und Anlernen änderte daran nichts.
> Jetzt greift das Anlernen auch bei großer Schrift: ein paar Scans
> beibringen, und er liest sie.

### Behoben

- **Der Signatur-Scanner las große HUD-Schrift kaum** — bei hohen Auflösungen
  hielt er die Stecknadel vor der Zahl für eine Ziffer, und zusammengeflossene
  Ziffern wie „400" blieben ungetrennt. Anlernen half deshalb nicht; jetzt
  greift es. Gemeldet von F_i_r_e (KRT)

## v3.63.0 - 2026-09-29

> Der grüne Update-Knopf oben erledigt jetzt alles selbst: ein Klick, eine
> kurze Rückfrage, und die neue Version ist drauf. Bist du gerade im Spiel,
> wähl „Nach dem Spiel" — dann aktualisiert sich VerseKit, sobald du
> Star Citizen beendest.

### Verbessert

- **Der Update-Knopf oben installiert jetzt direkt** — ist er grün, fragt ein
  Klick kurz nach und spielt die neue Version gleich ein. Läuft Star Citizen,
  kannst du stattdessen „Nach dem Spiel" wählen. Ohne neue Version führt er
  wie bisher zu „Update & Über". Vorschlag von Blackd0g84 (KRT)

## v3.62.4 - 2026-09-29

> Oben in der Kopfzeile sitzt jetzt ein Update-Knopf. Gibt es eine neue
> Version, wird er grün und sagt dir gleich, welche — ein Klick, und du bist
> bei „Update & Über".

### Neu

- **Update-Knopf oben in der Kopfzeile** — neben „Was ist neu". Gibt es eine
  neue Version, wird er grün und nennt sie; ein Klick führt zu „Update &
  Über". Vorschlag von Blackd0g84 (KRT)

## v3.62.3 - 2026-09-29

> Eine kleine Korrektur: Bendix, Torrez, RN-7s und die anderen Düsen zum
> Betanken stehen jetzt als „Treibstoffdüse" in der Liste, wie im Spiel —
> nicht mehr als „Andockkragen".

### Behoben

- **Treibstoffdüsen hießen „Andockkragen"** — Bendix, Torrez, RN-7s und die
  anderen stehen jetzt unter „Treibstoffdüse", wie im Spiel. Gemeldet von
  Parsul (KRT)

## v3.62.2 - 2026-09-29

> Verse-Kit fragt jetzt bei der Einrichtung, wo deine Daten liegen sollen —
> und prüft, ob es dort überhaupt speichern darf. Liegt „Dokumente" bei dir in
> OneDrive und sperrt Windows den Ordner, kommt die Einrichtung von selbst und
> hilft beim Umziehen. Neue Ordner heißen jetzt „Verse-Kit".

### Verbessert

- **Die Einrichtung fragt, wo deine Daten liegen sollen** — mit Vorschlag,
  „Durchsuchen …" und der Prüfung, ob Verse-Kit dort speichern darf. Neu
  angelegt heißt der Ordner jetzt „Verse-Kit"; ein vorhandener
  „SC BP Watcher"-Ordner bleibt, wie er ist. Gemeldet von Parsul (KRT)
- **Bergbau: Knopf „Jetzt holen"**, wenn die Bergbau-Daten noch fehlen

### Behoben

- **Nichts wurde gespeichert, und niemand erfuhr es** — lag der Datenordner
  an einer Stelle, an der Windows das Schreiben sperrt (etwa „Dokumente" in
  OneDrive), gingen Einstellungen, Bestand, Statistik und Bergbau-Daten still
  verloren. Jetzt kommt in dem Fall die Einrichtung und fragt nach einem
  anderen Ordner; auch der Fehlerbericht sagt es. Gemeldet von Parsul (KRT)
- **Datenordner umstellen klappte nicht, wenn der alte gesperrt war** —
  gemeldet von Parsul (KRT)
- **Bergbau-Seite blieb auf „noch nicht geladen"**, auch nachdem die Daten da
  waren — sie baut sich jetzt beim nächsten Öffnen neu auf. Der Schalter für
  den Signatur-Scanner fehlte dabei ganz; er ist jetzt immer da. Gemeldet von
  Parsul (KRT)

## v3.62.1 - 2026-09-29

> Zwei Nachbesserungen: Wer die Leiste des Overlays unten hat, bekommt die
> Erklärtexte der Knöpfe jetzt über dem Mauszeiger statt halb auf der
> Taskleiste. Und Seiten, die im Hintergrund nachladen, bleiben nicht mehr
> hängen.

### Behoben

- **Seiten, die im Hintergrund nachladen, blieben manchmal stehen** — etwa
  Routen, Läden, Serverstatus, Preise oder die Suche nach einer neuen
  Version. Das Ergebnis kommt jetzt verlässlich an, auch wenn gerade ein
  Dialog offen ist oder das Fenster zugeht, und das Fehlerprotokoll bleibt
  frei von „main thread is not in main loop"
- **Hinweise am Bildschirmrand abgeschnitten** — steht die Leiste des
  Overlays unten, erscheinen die Erklärtexte der Knöpfe jetzt immer über dem
  Mauszeiger statt auf der Taskleiste. Am rechten Rand rücken sie nach links,
  lange Texte brechen um. Gemeldet von Aeternitas26 (KRT)

## v3.62.0 - 2026-09-29

> Dein Hangar kommt jetzt auch aus anderen Flotten-Werkzeugen: Schiffslisten
> aus Fleetview, Fleetyards und StarJump liest Verse-Kit direkt ein — dieselben
> Dateien, die auch das KRT Profit Basetool nimmt. Was schon da ist, bleibt,
> und nichts landet doppelt.

### Neu

- **Hangar aus Fleetview, Fleetyards und StarJump** — unter *Meine Schiffe*
  liest „Exportdatei wählen …" jetzt auch die Schiffslisten aus Fleetview (CCU
  Game), Fleetyards und StarJump FleetViewer (JSON). Sie ergänzen nur:
  ausgetragen wird dabei nichts, schon vorhandene Schiffe werden erkannt.
  Wunschschiffe aus Fleetyards landen auf der Wunschliste. Jedes Schiff zeigt,
  aus welcher Liste es kam

## v3.61.1 - 2026-09-28

> Zwei Nachbesserungen am Basetool-Abgleich: Das Rohstofflager kommt jetzt
> vollständig im Basetool an, auch wenn du dasselbe Material in mehreren
> Qualitäten hast. Und die Basetool-Seite bleibt beim Klicken sichtbar.

### Behoben

- **Basetool: Lager kam nur teilweise an** — Rohstoffe, die das Basetool als
  Handelsware führt (z. B. Titan, Agricium, Aslarit, Druckeis), bucht es ohne
  Qualität. Mehrere Qualitäten desselben Materials am selben Ort gehen jetzt
  als ein Posten hinaus, statt mit „VERSION_CONFLICT" abgelehnt zu werden
- **Basetool-Seite wurde schwarz**, wenn man heruntergerollt hatte und dann
  einen Schalter oder Knopf anklickte — die Seite bleibt jetzt sichtbar, an
  derselben Stelle

## v3.61.0 - 2026-09-28

> **Verse-Kit spricht jetzt mit dem KRT Profit Basetool.** Was du im Spiel
> freischaltest, einlagerst und im Hangar hast, landet auf Wunsch direkt in
> deinem Basetool — und was dort dazukommt, hier. Einmal verbinden, Bereiche
> einschalten, fertig.

### Neu

- **Reiter „Basetool"** unter *Einstellungen*: Verse-Kit mit dem KRT Profit
  Basetool verbinden — mit einem Code, den du im Browser eintippst. Kein
  Passwort in Verse-Kit, ab Werk ist alles aus
- **Baupläne abgleichen** — in beide Richtungen. Im Basetool Gelöschtes kommt
  nie still zurück; was du hier entfernst, fragt dich, bevor es dort
  verschwindet
- **Lager abgleichen** — Rohstoff- und Handelslager mit deinem persönlichen
  Lager im Basetool. Stehen auf beiden Seiten verschiedene Mengen, entscheidest
  du
- **Hangar abgleichen** — deine Schiffe mit deinem Basetool-Hangar. Vorhandene
  werden verknüpft statt doppelt angelegt; Kaufdaten gehen nie hinaus
- **Datenschutzerklärung** (`PRIVACY.md`) mit allem, was dabei übertragen wird

### Verbessert

- Im Hangar steht bei Schiffen, die aus dem Basetool kamen, „aus dem Basetool"

## v3.60.1 - 2026-09-28

> Eine kleine Aufräum-Fassung: Der Fehlerbericht nennt keine Formulierung
> mehr, die es in Verse-Kit gar nicht gibt.

### Behoben

- Im Fehlerbericht stand unter *Spielsprache* die schweizerdeutsche
  Formulierung „Bauplan überchoo", obwohl Verse-Kit diese Übersetzung gar
  nicht anbietet

## v3.60.0 - 2026-09-28

> **Du entscheidest, was als „alle Baupläne" gilt.** Star Citizen kann rund
> 1.600 Dinge herstellen — über Aufträge zu bekommen sind davon 738. Der Rest
> kommt aus Kiosken, aus Events oder hängt an gar keiner Mission. Bisher hat
> Verse-Kit diesen Rest gar nicht erst geführt; jetzt kannst du ihn dazuschalten.

### Neu

- **„Auch Baupläne ohne bekannten Weg"** unter *Erkennung* — eingeschaltet
  stehen alle **1.591** in Liste und Fortschritt statt 738. **Ab Werk aus**,
  damit dein Fortschritt die Zahl bleibt, die du kennst. Vorschlag von Choopa
- **Acht weitere Übersetzungen vom SC Launch Configurator** (Luftwerft) —
  Deutsch, Englisch, Français, Italiano, Español, Boarisch, Nederlands und
  Português, für LIVE und PTU, von
  seinem Entwickler für die Nutzung hier freigegeben. Sie kommen mit seinem
  eigenen Hinweis: Da wird noch gefeilt

### Verbessert

- **Die Textquellen stehen nach Sprache gruppiert** — alle deutschen in der
  ersten Reihe, alle englischen in der zweiten, jede weitere Sprache in einer
  eigenen
- **„Nicht anfassen" gibt es jetzt auch für die Hauptinstallation** — bisher
  nur für PTU & Co. Dabei steht vorher klar da, was daran hängt: Ohne
  Textdatei trägt Verse-Kit **keine Bauplan-Angaben** ins Spiel ein, weil sie
  genau dort hineingeschrieben werden. Erkannt und gezählt werden die
  Baupläne weiterhin
- **Der Einrichtungsassistent bietet alle Übersetzungen an** — bisher drei von
  vierzehn. Dazu die **eigene Adresse**, das **Farbschema mit Vorschau** und
  die Frage, **welche Baupläne zählen** sollen: alles Dinge, die man sonst erst
  findet, wenn man die Einstellungen durchsucht
- **Die Einrichtung passt sich ihrem Inhalt an** und hebt die gewählte
  Textquelle hervor
- Der Katalog führt jetzt auch die Baupläne mit, zu denen kein Weg bekannt ist
  — mit Art, Größe, Güte und Hersteller. Er wird dafür beim ersten Start
  einmal neu geholt

### Behoben

- **Update-Hinweis und automatisches Update kamen manchmal nicht an** — fand
  Verse-Kit im Hintergrund eine neue Fassung, brach das Nachsehen ab, bevor es
  sie melden konnte
- **Die Größenauswahl in der Einrichtung** hieß noch „Klein / Normal / Groß /
  Sehr groß", während die Einstellungen längst „Auto / Full HD / WQHD / UHD"
  anbieten — zwei Namen für dieselbe Sache
- Der Schritt hieß **„Anzeige"**, die Einstellungsseite dahinter
  **„Darstellung"** — jetzt beides gleich
- **Ein Versprechen zurückgenommen:** Zum Schluss stand „du musst dich durch
  keine Menüs klicken". Das stimmte nicht — jetzt steht dort, wo der Knopf für
  die Wiederholung ist und dass in der Einrichtung nur die wichtigsten
  Einstellungen stehen

## v3.59.1 - 2026-09-28

> **Zwei Sachen, die ein Blick von außen gefunden hat.** Im
> Einrichtungsassistenten standen drei Sprachquellen zur Wahl — wer keine davon
> wollte, musste raten, dass einfach Weiterklicken genau das tut. Und das
> Gemeinschafts-Zeichen im Fuß wurde bei hoher Windows-Skalierung matschig.

### Verbessert

- **„Nicht anfassen" im Einrichtungsassistenten** — ein vierter Knopf unter den
  Sprachquellen sagt ausdrücklich, dass nichts geladen und nichts an der
  Spielinstallation verändert wird. Genau wie auf dem Reiter „Übersetzung", und
  nachholen lässt es sich dort jederzeit. Vorschlag von Choopa

### Behoben

- **„Made by the Community" war bei hoher Skalierung unscharf** — das Zeichen
  wurde aus einem großen Bild heruntergerechnet, und das ging nur in ganzen
  Schritten. Jetzt liegen die Größen fertig bei und werden nicht mehr
  angefasst. Gemeldet von Choopa

## v3.59.0 - 2026-09-28

> **Deine Sprache, dein Kanal.** Ein neuer Reiter „Übersetzung" stellt die
> Textdatei des Spiels je Kanal ein — LIVE mit Bauplan-Angaben, PTU & Co.
> mit ihrer eigenen Fassung. Dazu kommen Französisch, Italienisch, Spanisch,
> Portugiesisch, Türkisch und eine zweite deutsche Übersetzung, und wer eine
> andere nutzen will, trägt einfach ihre Adresse ein.

### Neu

- **Reiter „Übersetzung"** unter Einstellungen — eine Karte je installiertem
  Kanal (LIVE, PTU, EPTU …). Die Hauptinstallation bekommt Textdatei und
  Bauplan-Angaben, jeder weitere Kanal nur die Textdatei, auf Wunsch auch
  gar nichts. Neue Fassungen holt VerseKit für jeden Kanal selbst
- **StarStrings fürs PTU** — die Testfassung von MrKraken für PTU & Co.
- **Weitere Sprachen:** Français, Italiano, Español, Português und Türkçe
  von Dymerz, Español von Thord82 (auch fürs PTU) und Deutsch von Dymerz
  als zweite deutsche Quelle
- **Eigene Adresse** — Link auf eine Zip-Datei oder `global.ini` eintragen,
  VerseKit holt sie und hält sie aktuell. Eine GitHub-Dateiansicht wird
  selbst in den Download umgewandelt; nur `https://`, und was keine
  Textdatei des Spiels ist, wird abgelehnt

### Verbessert

- **„Spiel"** zeigt die gewählte Textquelle und führt mit einem Klick zur
  Übersetzung
- **„Danke & Lizenzen"** nennt Dymerz und Thord82

### Behoben

- **„Neu"-Marken ließen sich nicht mehr wegklicken** — an manchen Reitern
  blieb die Marke stehen, egal wie oft man den Reiter öffnete. Sie
  verschwindet jetzt zuverlässig, sobald man drin war; das gilt auch, wenn
  vorher der Ablage-Ordner gewechselt wurde
- **Startmenü unter Linux zeigt das aktuelle Programmsymbol** — wer den
  Eintrag schon hatte, behielt das alte Bild, weil es nur beim erstmaligen
  Anlegen geschrieben wurde. Ein selbst eingetragenes Symbol bleibt
  unangetastet
- **Zeilenumbruch unter Linux** — beim Aufbau mancher Seiten lief jedes Mal
  ein Fehler ins Protokoll, und der Text blieb breiter als das Fenster
- **Neustart nach dem Farbwechsel** — die alte Fassung beendet sich jetzt
  wirklich; vorher blieb ihr Overlay (und ihr Fenster) neben der neuen
  stehen
- Der Hintergrund frischte nach einem Quellenwechsel unter Umständen die
  zuerst eingerichtete statt der gewählten Übersetzung auf

## v3.58.0 - 2026-09-27

> **Deine Statistik, sechs Farbschemata und neu sortierte Einstellungen.**
> Ein eigener Bereich zeigt, wie du spielst — Schiffe, Aufträge,
> Quantenreisen, Stabilität. Unter „Darstellung" wählst du jetzt dein
> Farbschema mit kleiner Vorschau, darunter „KRT (Orange)", und stellst die
> Größe stufenlos ein. Dazu ist VerseKit spürbar schneller, und das Overlay
> nimmt dem Spiel nicht mehr den Fokus.

### Neu

- **Statistik** — eigene Gruppe mit Auswertung, Übersicht, Schiffe &
  Ausrüstung, Aufträge, Quantenreisen und Stabilität. Spielzeit, Sitzungen,
  eine Wärmekarte deiner Spielzeiten, meistgenutzte und verlorene Schiffe,
  Waffen, Ausgang deiner Aufträge, häufigste Ziele und Startpunkte,
  Abstürze und Verbindungsabbrüche. Alles aus deinen eigenen
  Spielprotokollen, nur dein Account, und die Zahlen bleiben, auch wenn die
  Protokolle gelöscht werden. Speichern als Datei ohne Spielernamen
- **Sechs Farbschemata** unter „Darstellung", mit Vorschau: Verse-Kit
  (Original), KRT (Orange), Eis (Cyan), Nebel (Violett), Glut (Rot) und
  Hoher Kontrast — jedes mit eigenen Symbolen. „KRT (Orange)" folgt dem
  Design-System des Profit Basetools von **greluc**: eckige Kästen mit orangen Eckwinkeln,
  Überschriften in Großbuchstaben
- **Größe der Oberfläche** — Schieberegler, dazu Voreinstellungen Auto,
  Full HD, WQHD, UHD (125 %) und UHD (150 %)
- **Module** — Schiffe, Werkstatt, Bergung, Handel und Statistik lassen sich
  aus der Seitenleiste ausblenden. Es wird nichts gelöscht
- **Startprogramme** — weitere Programme mit dem RSI Launcher, sobald Star
  Citizen läuft, oder statt des Launchers starten; auf Wunsch beim
  Spielende wieder beenden
- **user.cfg** — auf der Seite „Spiel": eigene Zeilen bearbeiten, die ganze
  Datei nachsehen, je Spielkanal. Vor der ersten Änderung wird die alte
  Datei gesichert. „Installation & Pfade" zeigt jede Installation und ob
  ihre user.cfg vollständig ist
- **Flaggen** an der Sprachwahl und an der Textquelle (Deutsch, StarStrings,
  Englisch aus dem Spiel)
- **Runde Ecken am Overlay** (Windows 11)
- **„Made by the Community"** unten in der Seitenleiste

### Verbessert

- **Einstellungen neu gegliedert** — Allgemein, Overlay, Darstellung,
  Installation & Pfade, Spiel, FOV, Steuerung, Achsen & Kurven, Module,
  Startprogramme, Sichern & Zurücksetzen. Alles zum Overlay steht
  beisammen, Sprache und Größe unter „Darstellung"
- **Deutlich schneller** — das Hauptfenster öffnet mit rund drei Viertel
  weniger Arbeit, jeder Seitenwechsel kostet nur noch einen Bruchteil, und
  Schließen geht sofort. Spielprotokolle und Sprachdateien werden nicht mehr
  bei jedem Besuch neu gelesen
- **Datenordner umziehen** — nimmt jetzt alles mit (auch Scan-Bilder),
  behält die Ordnerstruktur, prüft jede Datei und räumt danach den alten
  Ordner. Von Hand herübergezogene Dateien sortiert VerseKit beim Start ein
- **Schalter** — „Nach neuen Versionen sehen" und „Updates automatisch
  einspielen" sind Schiebeschalter wie überall sonst
- **„Info" lässt sich wieder zuklappen** — „Was ist neu", „Update & Über"
  und „Fehler melden" bleiben dabei sichtbar
- **Große Schrift** — auf keiner Seite ragt mehr etwas aus dem Fenster;
  lange Texte brechen um

### Behoben

- **Fokus im Spiel** — stand der unsichtbare Mauszeiger beim Schießen oder
  Klicken über dem Overlay, sprang die Tastatur aus Star Citizen. Klicks aufs
  Overlay funktionieren weiter, holen es aber nicht mehr nach vorn
- **Einrichtungsassistent** — trug bei einer frischen Installation keine
  Bauplan-Angaben ein („Katalog kennt keine Missionen"). Gefunden von
  **Parsul**
- **Neustart nach dem Farbwechsel** ließ das alte Overlay stehen
- **FOV** — Kalibrierung und Sitzabstand wurden nicht gespeichert
- **Lager** — Stückgut heißt in den Meldungen „Stück" statt „SCU"

## v3.57.4 - 2026-09-26

> **Die Zeiten stimmen jetzt auch beim Austausch mit dem Basetool.** Wann du
> einen Bauplan bekommen hast, landet dort und beim Einlesen wieder hier zur
> richtigen Uhrzeit, nicht mehr zwei Stunden verschoben.

### Verbessert

- **Discord-Knopf** — führt über xharig.com/discord und bleibt damit auch
  gültig, falls sich die Einladung einmal ändert

### Behoben

- **Bauplan-Zeiten im Basetool-Export** — sie lagen um die Zeitzone daneben
  (im Sommer zwei Stunden)
- **Zeiten beim Einlesen einer Basetool-Datei** — genauso verschoben, jetzt
  richtig umgerechnet

## v3.57.3 - 2026-09-26

> **Verse-Kit hat jetzt eine eigene Adresse: versekit.xharig.com.** Die
> Webseite ist dort zu finden, und Fehlerberichte laufen über
> bericht.xharig.com. Alte Links leiten von selbst weiter.

### Verbessert

- **Eigene Adresse für die Webseite** — „Danke & Lizenzen" verlinkt jetzt
  versekit.xharig.com. Die bisherige Adresse leitet weiter
- **Fehlerberichte über die eigene Adresse** — „Absenden" schickt an
  bericht.xharig.com; ältere Versionen senden weiter wie gewohnt

## v3.57.2 - 2026-09-26

> **Der Knopf „Absenden" funktioniert wieder.** Fehlerberichte gehen jetzt
> über eine eigene, abgesicherte Weiterleitung statt direkt an Discord. Wer
> eine ältere Version hat, bekommt das Update wie gewohnt von selbst.

### Behoben

- **Fehlerberichte laufen über eine eigene Weiterleitung** — „Absenden" schickt
  den Bericht nicht mehr direkt an Discord. Die bisherige Zieladresse steckte
  in der Programmdatei und ließ sich auslesen; sie ist abgeschaltet. Wer zweimal
  schnell hintereinander sendet, liest jetzt „bitte in einer Minute noch
  einmal" statt „keine Verbindung"

## v3.57.1 - 2026-09-26

> **Verse-Kit und das Profit Basetool rücken zusammen.** Der Bauplan-Export
> trägt jetzt die eindeutige Kennung jedes Bauplans mit, damit das Basetool
> ihn sicher zuordnet — auch wenn Namen abweichen. Und das Basetool bekommt
> seinen Platz auf der Danke-Seite.

### Verbessert

- **Bauplan-Export fürs Profit Basetool genauer** — jeder Bauplan trägt jetzt
  seine Kennung aus den Spieldaten mit, wo sie eindeutig ist. Das Basetool
  ordnet darüber sicher zu, auch wenn der Name abweicht. Vorschlag von greluc
  (KRT)
- **Das Profit Basetool steht auf der Danke-Seite** — bei den Werkzeugen, von
  denen Verse-Kit etwas übernommen hat

## v3.57.0 - 2026-09-26

> **Zweitaccount? Kein Problem mehr.** Wer mehrere Accounts auf einem
> Rechner spielt, bekam bisher deren Baupläne alle in einen Bestand. Jetzt
> zählt Verse-Kit nur die Protokolle des eigenen Accounts — und was schon
> hereingerutscht ist, lässt sich unter *Erkennung* mit einem Klick
> aufräumen.

### Neu

- **Mehrere Accounts auf einem Rechner** — Baupläne zählen nur noch aus den
  Protokollen des eigenen Accounts. Wer auch einen Zweitaccount spielt, bekommt
  dessen Baupläne nicht mehr in den Bestand. Festgelegt wird der Account mit
  den meisten Protokollen; umstellen lässt er sich unter *Erkennung*. Idee
  aus dem SC-Extractor von greluc (KRT)
- **Baupläne anderer Accounts aufräumen** — ebenfalls unter *Erkennung*: Was
  schon hereingerutscht ist und nur in Protokollen eines anderen Accounts
  steht, lässt sich nach Rückfrage aus dem Bestand nehmen. Von Hand abgehakte
  Baupläne bleiben

## v3.56.1 - 2026-09-26

> **Die Geräteliste auf der Seite Steuerung passt wieder in die Zeile.**
> Unter Windows schob die lange Gerätekennung den Zustand „bereit" aus dem
> Bild und lag über dem Gerätenamen. Jetzt steht dort kurz Hersteller- und
> Gerätenummer, und der Zustand bleibt immer sichtbar.

### Behoben

- **Steuerung: lange Gerätekennung schnitt „bereit" ab** und überlagerte den
  Gerätenamen (Windows)

## v3.56.0 - 2026-09-26

> **Verse-Kit ist jetzt dort, wo man es sucht.** Unter Windows holst du das
> Overlay mit Alt+Tab aus dem Spiel nach vorn, statt es mit der Maus zu
> suchen, und es hat ein Symbol in der Taskleiste. Im Task-Manager steht es
> oben bei den Apps und heißt auch dort Verse-Kit.

### Verbessert

- **Im Task-Manager heißt das Programm jetzt „Verse-Kit"** statt
  „SC-BP-Watcher" (Windows)
- **Das Overlay ist jetzt per Alt+Tab erreichbar** und hat ein Symbol in der
  Taskleiste; im Task-Manager steht es oben bei den Apps. Beim Aufblenden
  nimmt es dem Spiel weiterhin nicht den Fokus (Windows)

## v3.55.2 - 2026-09-26

> **Drei Schiffsteile stehen jetzt mit dem richtigen Gütegrad da.** Die
> Kühler Draug und Elsen und das Radar Pelerous wurden als Grade A geführt,
> im Spiel sind sie C, B und C. Den Gütegrad liest Verse-Kit jetzt direkt aus
> den Daten des Spiels, die Online-Datenbank springt nur noch ein, wo das
> Spiel nichts sagt.

### Behoben

- **Falscher Gütegrad bei Draug, Elsen und Pelerous** — in der Bauplan-Liste,
  im Overlay und in der Schiffsausstattung. Der Katalog wird beim nächsten
  Start einmal neu aufgebaut

## v3.55.1 - 2026-09-22

> **Zwei kleine Verbesserungen.** Die Webseite mit dem Rundgang durch alle
> Bereiche ist jetzt direkt aus dem Programm erreichbar, und der Fehlerbericht
> sagt bei einem Absturz dazu, aus welcher Version er stammt.

### Verbessert

- **Die Webseite ist auf „Danke & Lizenzen" verlinkt** — als erster Link unter
  dem Namen, GitHub mit dem Quellcode steht darunter. Auf der Webseite findet
  man sich schneller zurecht
- **Ein harter Abbruch im Fehlerbericht nennt seine Fassung** — wie die
  Fehlerliste darunter. Stammt er aus einer älteren Version, steht das dabei

## v3.55.0 - 2026-09-21

> **Der Signatur-Scanner kann jetzt ab Werk lesen.** Bisher brachte Verse-Kit
> Ziffernvorlagen mit, die kaum zur HUD-Schrift im Spiel passten — wer nichts
> von Hand anlernte, sah so gut wie nie eine Zahl. Die Vorlagen sind
> ausgetauscht: aus echten Aufnahmen aus dem Spiel statt aus einem alten
> Entwurf. Und falls doch nachgelernt werden muss, steht der Knopf dafür jetzt
> direkt in der Overlay-Leiste.

### Neu

- **Anlernen direkt aus der Overlay-Leiste** — ein Doktorhut neben dem Auge.
  Wer beim Minen merkt, dass eine Zahl nicht erkannt wird, muss dafür nicht
  mehr ins große Fenster. Der Scanner schaltet sich dabei mit ein, falls er
  aus war

### Verbessert

- **Die mitgelieferten Ziffernvorlagen kommen aus dem Spiel.** Vorher stammten
  sie aus einem frühen Entwurf und trafen die Schrift im Spiel kaum: Von 58
  echten Aufnahmen wurden **9** gelesen, wenn niemand etwas anlernte. Jetzt
  sind es **45** — bei gleicher Dateigröße und gleicher Geschwindigkeit

## v3.54.1 - 2026-09-21

> **Das Auge am Overlay sagt jetzt die Wahrheit.** Es leuchtete grün, sobald der
> Signatur-Scanner eingeschaltet war — auch dann, wenn in Wahrheit niemand mehr
> mitlas. Wer sich fragte, warum keine Zahl mehr erscheint, konnte beides nicht
> auseinanderhalten. Grün heißt ab jetzt: liest wirklich mit.

### Behoben

- **Das Auge in der Overlay-Leiste zeigte den Schalter statt des Betriebs.** Es
  blieb grün, auch wenn der Scanner gar nichts mehr las. Jetzt sagt es, was
  wirklich los ist: grün = liest mit · gelb = eingeschaltet, liest aber nicht
  (einmal neu starten) · grau = aus
- **Der Fehlerbericht konnte dieselbe Frage nicht beantworten** — dort stand nur
  „an", also die Einstellung. Er nennt jetzt, ob wirklich gelesen wird

## v3.54.0 - 2026-09-21

> **Der Signatur-Scanner zeigte auf manchen Rechnern nie eine Zahl** — und
> schuld daran war ein einzelner Bildpunkt. Er teilte die Öffnung einer Null in
> zwei Hälften, und damit galt eine tadellos erkannte Ziffer plötzlich als
> unsicher; übrig blieb eine leere Zeile im Overlay. Wer den Scanner deshalb
> aufgegeben hat, darf ihm eine zweite Chance geben.

### Verbessert

- **Die mitgeschickten Scan-Bilder tragen den Namen des Melders** — im
  Dateinamen des Archivs und im Ordner darin. Vorher hießen alle gleich, und im
  Download-Ordner war nicht mehr zu erkennen, wessen Bilder das sind

### Behoben

- **Der Signatur-Scanner zeigte auf manchen Rechnern nie eine Zahl.** Ein
  einzelner heller Bildpunkt konnte die Öffnung einer Ziffer abschnüren — sie
  zählte dann zwei Löcher statt einem und fiel als unsicher heraus. Damit blieb
  kein lesbarer Wert mehr übrig, und Anlernen half nicht weiter, weil dieselbe
  Prüfung die Ziffer auch dort ablehnte. Gemeldet von F_i_r_e (KRT)

## v3.53.5 - 2026-09-20

> **Schiffe heißen wieder, wie sie heißen.** Wer ein Schiff besitzt, das die
> eigene Sprachdatei noch nicht kennt, sah im Abrufterminal `@vehicle_Name…`
> statt „Aegis Sabre Raven EX". Verse-Kit ergänzte solche Namen bisher nur
> dann, wenn zufällig eine englische Sprachdatei danebenlag — und die hat fast
> niemand. Jetzt holt es sie aus dem Spiel selbst.

### Behoben

- **Im Abrufterminal standen Schiffe als `@vehicle_Name…`** statt mit ihrem
  Namen. Die Ergänzung fehlender Schiffsnamen brauchte bisher eine englische
  Sprachdatei im Spielordner; ohne sie tat sie **gar nichts**. Sie nimmt jetzt
  die Originaltexte aus dem Spiel, die jede Installation mitbringt.
  Gemeldet von Bushwick4712 (KRT)

## v3.53.4 - 2026-09-20

> **Baupläne heißen wieder, wie sie heißen.** Wer eine Sprache spielt, für die
> Star Citizen einen Namen noch nicht übersetzt hat, bekam statt „Marlin" den
> nackten Textschlüssel zu sehen — und weil im Bestand der Name der Schlüssel
> ist, blieb er dort für immer stehen. Das ist vorbei, und lesbare Namen gibt
> es jetzt auch ohne installierte Übersetzung: Die Originaltexte liegen im
> Spiel selbst.

### Behoben

- **Baupläne standen mit rohem Textschlüssel im Bestand** — als
  `@Nozzle_FuelGiver_GRIN_NozzleSecure_Name` statt „Marlin". Kann Star Citizen
  einen Namen nicht übersetzen, schreibt es den Schlüssel in die Meldung; im
  Bestand blieb er dann stehen. Er wird jetzt aufgelöst, bevor der Bauplan
  dort landet
- **Auch ohne Übersetzung gibt es lesbare Namen.** Die Originaltexte liegen in
  jeder Installation im Spiel selbst — von dort holt sich Verse-Kit einmalig
  die Namen, wenn es sie sonst nirgends findet. Am Spiel wird dabei **nichts**
  verändert

## v3.53.3 - 2026-09-20

> **Wer unter Windows eine Joystick-Taste neu belegt, riskiert dabei nichts
> mehr.** Beim Warten auf den Knopfdruck fragte Verse-Kit den Joystick-Treiber,
> welches Gerät da überhaupt hängt — und dieser eine Aufruf konnte das Programm
> ohne Vorwarnung beenden. Am ehesten traf es Aufbauten mit mehreren Sticks,
> also genau die Leute, die am meisten zu belegen haben. Die Angabe kommt jetzt
> von Windows selbst.

### Behoben

- **Tastenbelegung unter Windows:** Beim Warten auf einen Knopfdruck fragte das
  Programm den Joystick-Treiber nach der Geräte-Kennung. Dieser Aufruf konnte
  das Programm hart beenden — auf Rechnern mit mehreren Joysticks am ehesten.
  Die Kennung kommt jetzt aus Windows selbst, der Treiber wird dafür nicht mehr
  angesprochen

## v3.53.2 - 2026-09-19

> **AlyxOne steht wieder richtig auf der Danke-Seite.** Die Richtigstellung in
> v3.53.1 war selbst falsch: Konzept und ursprünglicher Entwurf des neuen
> Programmsymbols stammen von AlyxOne, die aktuelle grafische Umsetzung wurde
> hier erstellt. Dazu räumt das Update einen doppelten Startmenü-Eintrag weg.

### Behoben

- **Danke-Seite:** AlyxOne war seit v3.53.1 nur noch als Ideengeber des neuen
  Programmsymbols genannt. Konzept und ursprünglicher Entwurf stammen von ihm
- **Windows-Startmenü:** Nach dem Update auf Verse-Kit konnte ein zweiter,
  alter Eintrag „SC BP Watcher" im Ordner „VerseKit" stehen bleiben. Das
  Update räumt ihn jetzt weg.

## v3.53.1 - 2026-09-18

> **Eine Richtigstellung auf der Danke-Seite.** Dort stand, AlyxOne habe das
> neue Programmsymbol entworfen — richtig ist: Die Idee kam von ihm,
> gezeichnet und gebaut wurde es hier. Sonst ändert sich nichts.

### Behoben

- **Danke-Seite:** AlyxOne war als Gestalter des neuen Programmsymbols
  genannt. Von ihm stammen Anstoß und Idee, dem Werkzeug ein Gesicht zu geben

## v3.53.0 - 2026-09-18

> **Verse-Kit hat ein neues Gesicht.** Statt des Zielrings schaut jetzt eine
> kleine Figur aus dem Ring — in der Taskleiste, im Startmenü und überall
> sonst. Unter Linux findet das Fenster außerdem endlich zu seinem
> Menüeintrag zurück: Bisher stand es als namenloses zweites Symbol daneben,
> und Anheften half nicht.

### Verbessert

- **Neues Programmsymbol.** Es erscheint überall: Programmfenster, Taskleiste,
  Startmenü, Installer, Projektseite und READMEs. In kleinen Größen wird eine
  vereinfachte Fassung gezeigt, damit die Figur erkennbar bleibt

### Behoben

- **Linux:** Das laufende Fenster wird jetzt dem Menüeintrag zugeordnet. Vorher
  erschien Verse-Kit in der Leiste als zweites Symbol — ohne Namen und ohne
  Programmsymbol —, und Anheften half nicht
- **Linux (AppImage):** Im Anwendungsmenü stand noch der alte Name „VerseKit"

### Dank

- **AlyxOne** — für den Anstoß zum neuen Programmsymbol. Die Idee, dem
  Werkzeug ein Gesicht zu geben, kam von ihm

## v3.52.1 - 2026-09-17

> **Das Overlay bleibt beim Einklappen, wo es ist.** Wer die Leiste unten hat,
> sah sie nach dem Zuklappen plötzlich eine Fensterhöhe weiter oben. Jetzt
> klappt es nach unten zu und wieder auf.

### Behoben

- **Leiste unten: Beim Einklappen sprang das Overlay nach oben.** Steht die
  Leiste am unteren Rand und liegt das Fenster frei (ohne feste Ecke), bleibt
  jetzt die **untere** Kante stehen — das Overlay klappt nach unten zu und
  wieder auf, statt seine Leiste eine Fensterhöhe weiter oben abzusetzen

## v3.52.0 - 2026-09-17

> **Das Werkzeug heißt jetzt Verse-Kit.** Mehr ändert sich nicht — der
> Bindestrich kommt dazu, weil es die Adresse ohne ihn schon anderswo gibt.
> Deine Baupläne, Einstellungen und Sicherungen bleiben, wo sie sind, und das
> Update läuft wie jedes andere.

> [!important]
> **Das Werkzeug heißt ab dieser Fassung „Verse-Kit"** — mit Bindestrich. Beim
> Update unter Windows heißt der Eintrag im Startmenü und auf dem Desktop neu;
> die alte Verknüpfung wird dabei entfernt, es bleibt also keine doppelte
> zurück. Deine Daten, Einstellungen und Sicherungen bleiben unberührt, und die
> Download-Dateien heißen weiterhin `VerseKit-Setup.exe` und
> `VerseKit-x86_64.AppImage`.

### Verbessert

- **Neuer Name: aus „VerseKit" wird „Verse-Kit"** — im Programm, auf der
  Projektseite und in der Anleitung

## v3.51.0 - 2026-09-17

> **Die Herstellung zeigt jetzt alle Zutaten.** Was im Spiel als Stück
> gesammelt wird — Hadanite, Dolivine, Sadaryx und acht weitere — fehlte in den
> Zutatenlisten von 255 Bauplänen, samt Qualitätsregler. Dazu bringt der
> JSON-Export der Hangar Extension jetzt die Versicherung mit: Eine Datei reicht
> für Paket und Versicherung.

### Verbessert

- **Der JSON-Export der Hangar Extension bringt jetzt auch die Versicherung** —
  LTI oder Laufzeit in Monaten, genau wie der Webhangar sie zeigt. Eine Datei
  reicht damit für Paketzugehörigkeit und Versicherung. Ältere Exportdateien
  werden weiterhin gelesen

### Behoben

- **Fehlende Zutaten in der Herstellung** — was im Spiel als Stück gesammelt
  wird (Hadanite, Dolivine, Sadaryx, Aphorite, Beradom, Glacosite, Janalite,
  Feynmaline, Carinite, Saldynium, Yormandi Eye), stand in keiner Zutatenliste.
  Betroffen waren 255 Baupläne. Gemeldet von Bushwick4712 (KRT)
- **Der Qualitätsregler fehlte für diese Materialien mit** — damit fehlte auch
  ihr Anteil in der Tabelle „Grundwert → gebaut"
- **„Was kann ich aus Sadaryx herstellen?"** beantwortete das Werkzeug mit
  „nichts" — es sind 37 Baupläne
- **Lager:** Bei Stückware heißt das Mengenfeld jetzt „Menge (Stück)" und das
  cSCU-Kästchen verschwindet. Angehakt wurden aus 75 Hadanite sonst 0,75

## v3.50.4 - 2026-09-17

> **v3.50.3 startete nicht.** Wer sie geladen hat, bekam beim Start eine
> Fehlermeldung. Diese Fassung behebt das.

> [!important]
> Hängst du auf v3.50.3 fest (Fehlerfenster beim Start)? Das automatische
> Update kann dort nicht mehr laufen — lade v3.50.4 einmal von Hand herunter
> und installiere sie über die alte.

### Behoben

- **Absturz beim Start** von v3.50.3 („name 'scmdb_of' is not defined")

## v3.50.3 - 2026-09-17

> **Das Zusatzprogramm ist raus aus Anzeige und Katalog.** Oben im Overlay
> steht kein Hinweis mehr darauf, und welche Baupläne es gibt, kommt aus den
> aktuellen Craftdaten statt aus der alten Datei des Zusatzprogramms.

### Behoben

- **Overlay:** der Hinweis auf das Zusatzprogramm in der Kopfzeile ist weg — die Angabe stimmte
  seit Langem nicht mehr
- **Katalog:** Neue Baupläne eines Patches kommen aus den aktuellen
  Craftdaten, nicht mehr aus der stillstehenden Datei des Zusatzprogramms

## v3.50.2 - 2026-09-17

> **Eingabefelder bedienen sich jetzt überall gleich:** ein X zum Leeren in
> jedem Feld, der Aufklapp-Pfeil im Feld, und ein Klick auf den grauen
> Hinweis landet am Anfang statt mitten im Text.

### Verbessert

- **Suchfelder:** Ein Klick auf den grauen Hinweistext setzt die Schreibmarke
  an den Anfang, statt mitten in den Hinweis
- **Auswahllisten** (z. B. Schiff eintragen in „Mein Hangar"): Der Pfeil zum
  Aufklappen sitzt jetzt im Feld und sieht aus wie bei den übrigen
  Auswahlfeldern
- **Jedes Eingabefeld hat ein X zum Leeren** — im Feld, sobald etwas
  drinsteht, auch bei „Schiffe benennen", Routen und Shops
- „Sternchen" heißt jetzt „Stern"

### Behoben

- **Schiffe benennen:** In das Suchfeld ließ sich nur rechts hinter dem
  Hinweistext klicken

## v3.50.1 - 2026-09-17

> **Im Einrichtungsassistenten lassen sich Overlay-Verhalten und Schriftgröße
> wieder auswählen.**

### Behoben

- **Einrichtungsassistent, Karte „Anzeige":** Bei „Wann das Overlay zu sehen
  ist" und „Schriftgröße" fehlten die Knöpfe zum Auswählen

## v3.50.0 - 2026-09-17

> **Der Einrichtungsassistent fragt jetzt die wichtigsten Einstellungen ab** —
> wann das Overlay zu sehen ist, Schriftgröße, Durchsichtigkeit, Autostart und
> was ins Spiel geschrieben wird. Übersichtlich auf drei Karten, und jede Wahl
> wirkt sofort.

### Neu

- **Der Einrichtungsassistent fragt die wichtigsten Einstellungen ab** — auf
  drei Karten: *Anzeige* (wann das Overlay zu sehen ist, Schriftgröße,
  Durchsichtigkeit, Spielzeit), *Programmstart* (mit Windows starten, Symbol
  neben der Uhr) und *Angaben im Spiel* (Auftragstexte, selbst aktuell halten,
  Angaben am Gegenstand, Ruf-Stufen). Die Wahl wirkt sofort

### Behoben

- **Pressurized Ice** zeigt im Lager wieder, dass es mit dem Schiff abgebaut
  wird, und die Raffinerien nennen ihren Bonus dafür
- Die im ersten Assistenten gewählte Durchsichtigkeit gilt sofort, nicht erst
  ab dem zweiten Start
- Unter Windows konnte eine Einstellung verloren gehen, wenn die Datei im
  selben Moment kurz gesperrt war (etwa vom Virenscanner)

## v3.49.1 - 2026-09-17

> **Der Hover-Effekt funktioniert wieder bei der Schriftgröße „sehr groß".**

### Behoben

- **Bei „sehr groß" reagierten Symbole nicht auf die Maus** — im Overlay und
  im ganzen Einstellungsfenster wurden sie beim Überfahren weder größer noch
  grün

## v3.49.0 - 2026-09-17

> **VerseKit liest beim Minen die Scan-Signatur selbst ab.** Im Overlay steht
> sofort, welches Erz dahintersteckt und aus wie vielen Brocken das Vorkommen
> besteht — kein Abtippen mehr. Ein Auge in der Overlay-Leiste schaltet es
> ein und aus. Vorerst unter Windows; Linux folgt.

### Neu

- **Signatur automatisch erkennen** (Auge in der Overlay-Leiste oder
  Bergbau-Seite, ab Werk aus): Solange Star Citizen vorn ist, findet
  VerseKit die Scan-Zahl im Bild und zeigt im Overlay Signatur, Erz und
  Brockenzahl. Danke an ryze
- **Ziffern anlernen:** Wird eine Zahl nicht erkannt, zeigt das Fenster das
  zuletzt gefundene Bild stehend — Zahl eintippen, fertig. Die Rückmeldung
  sagt, ob VerseKit die Ziffern schon kannte und ob es das Bild jetzt liest
- **Ordner öffnen** zu den angelernten Bildern
- **Scan-Bilder im Fehlerbericht:** Mit einem Haken unter „Absenden" gehen
  Bericht und angelernte Bilder zusammen raus und helfen, die Erkennung für
  alle zu verbessern. Der Haken wird gemerkt

### Verbessert

- **Fehlerbericht** nennt den Stand des Signatur-Scanners
- **Bergbau-Seite:** „Signatur nachschlagen" mit kürzerer Erklärung

### Behoben

- **Nach dem Schließen des Hauptfensters** konnten Fehler „bad window path
  name" auftreten

## v3.49.0-rc9 - 2026-09-17

> **Keine erfundenen Signaturen mehr, und die angelernten Bilder sind mit
> einem Klick zu finden.**

### Neu

- **„Ordner öffnen"** im Fenster „Ziffern anlernen" und auf der
  Bergbau-Seite — dort liegen die angelernten Scan-Bilder

### Behoben

- **Eine Zahl, die keinem bekannten Vorkommen entspricht, wurde als
  ähnliche bekannte angezeigt** (1,700 als 7,200). Jetzt steht die
  gelesene Zahl da, ohne Erz
- **Ein Tippfehler beim Anlernen konnte eine falsche Ziffer speichern**
  (eine 6 als 0) — solche Ziffern werden jetzt als unklar abgelehnt

## v3.49.0-rc8 - 2026-09-17

> **Auge und Schalter zeigen denselben Stand.**

### Behoben

- **Auge in der Overlay-Leiste und „Signatur automatisch erkennen" liefen
  auseinander** — wurde das Auge grau, blieb der Schalter auf der
  Bergbau-Seite auf an (und umgekehrt). Beide folgen jetzt einander

## v3.49.0-rc7 - 2026-09-17

> **Der Signatur-Scanner findet die Zahl selbst — egal, wo sie gerade
> steht.** Kein Scan-Bereich mehr, ein Auge in der Overlay-Leiste zum
> Ein- und Ausschalten, und Anlernen ohne Hetze.

### Neu

- **Auge in der Overlay-Leiste:** Signatur-Scanner mit einem Klick an
  (grün) oder aus (grau)

### Verbessert

- **Die Scan-Zahl wird im Bild gesucht** — sie wandert mit dem gescannten
  Brocken, ein fester Bereich traf sie nur zufällig. Den Scan-Bereich
  festzulegen entfällt
- **Anlernen ohne Lotto:** Das Fenster „Ziffern anlernen" zeigt das zuletzt
  gefundene Bild stehend, bis „Nächstes Bild" ein neues holt
- **Fehlerbericht absenden:** ein Haken statt zweier Rückfragen — mit
  Haken gehen Bericht und angelernte Scan-Bilder zusammen raus
- **Verklebte Ziffern** werden an der dunkelsten Stelle getrennt statt
  stur in der Mitte

### Behoben

- **Eine 6 konnte als 0 gelesen werden** (16,960 als 10,800)
- **Eine offene 4 ließ sich nicht anlernen** („Stelle unklar")

## v3.49.0-rc6 - 2026-09-17

> **Ehrlichere Rückmeldung beim Anlernen, und der Fehlerbericht kennt den
> Signatur-Scanner.**

### Verbessert

- **Fehlerbericht:** eine Zeile zum Signatur-Scanner — an oder aus,
  Bereich, Angelerntes, zuletzt gelesene Zahl

### Behoben

- **Anlernen meldete jedes Mal „neu gespeichert"**, auch beim zehnten Mal
  dieselbe Zahl. Jetzt zählt als bekannt, was VerseKit schon vorher richtig
  las — sind alle Ziffern bekannt, sagt die Meldung das
- **Fehler nach dem Schließen des Hauptfensters** — die Bergbau-Seite
  bekam weiter gelesene Signaturen und meldete „bad window path name"

## v3.49.0-rc5 - 2026-09-17

> **Durchs Scan-Fenster lässt sich wieder zielen, und deine Scan-Bilder
> können beim Fehlerbericht mitgehen.**

### Verbessert

- **Scan-Fenster halbdurchsichtig** — das Cockpit bleibt sichtbar, der
  Scanner lässt sich weiter ausrichten
- **Scan-Bilder im Fehlerbericht:** Beim Absenden fragt VerseKit, ob die
  angelernten Scan-Bilder mitgehen sollen — sie helfen, die Erkennung für
  alle zu verbessern. Nur auf ausdrückliches Ja

## v3.49.0-rc4 - 2026-09-17

> **Beim Anlernen siehst du, was angekommen ist.**

### Verbessert

- **Anlernen im Scan-Fenster:** Die Rückmeldung nennt die angelernte Zahl,
  wie viele Ziffern im Bild waren, neu gespeichert wurden oder schon bekannt
  waren — und prüft gleich, ob VerseKit das Bild jetzt richtig liest
- **Angelernte Bilder bleiben erhalten:** der kleine Ausschnitt um die Zahl
  wird mit der richtigen Zahl gespeichert (höchstens 200), damit sich die
  Erkennung später daran verbessern lässt

## v3.49.0-rc3 - 2026-09-17

> **Der Signatur-Scanner kommt mit kleiner HUD-Schrift klar**, und die Texte
> dazu sind verständlicher.

### Verbessert

- **Erkennung bei kleiner Schrift:** schmale Ziffern und ein blasses Komma
  werden jetzt gefunden. Liest VerseKit bei deiner Auflösung noch unsicher,
  einmal die angezeigte Zahl anlernen — danach klappt es
- **Bergbau-Seite:** „Signatur automatisch erkennen" statt „selbst ablesen",
  dazu kürzere Erklärungen, was der Schalter tut und wie man ihn einrichtet

### Behoben

- **Anlernen scheiterte mit „Ziffern passen nicht"** — bei kleiner Schrift
  klappt es jetzt, und schlägt es fehl, sagt die Meldung, was zu tun ist
- **Meldungen im Scan-Fenster waren abgeschnitten**
- **Ein weißes Quadrat in der Vorschau** — der Griff zum Größeziehen sitzt
  jetzt unter dem Scan-Bereich statt darin
- **Eine Signatur konnte falsch gelesen werden** (16,000 als 10,000) — eine
  einzelne unsichere Ziffer verhindert jetzt die Anzeige

## v3.49.0-rc2 - 2026-09-17

> **Der Signatur-Scanner liest jetzt wirklich.** Die erste Testfassung erkannte
> kaum eine Zahl, und das Scan-Fenster sprang. Beides ist behoben.

### Behoben

- **Signaturen wurden kaum erkannt** — die Erkennung ist jetzt deutlich
  zuverlässiger und meldet lieber nichts als eine falsche Zahl
- **Das Scan-Fenster sprang beim Ziehen** und ging nach dem Übernehmen
  an anderer Stelle wieder auf
- **Das Scan-Fenster wurde ständig größer und kleiner**
- **Die Vorschau blieb leer**
- **Anklicken des Scan-Fensters ließ die Zahl verschwinden** — das letzte
  Bild mit Zahl bleibt jetzt stehen, zum Anlernen und Übernehmen

## v3.49.0-rc1 - 2026-09-17

> **VerseKit liest die Scan-Signatur selbst ab.** Einmal zeigen, wo beim
> Bergbau die Zahl steht — danach steht im Overlay, welches Erz dahintersteckt
> und aus wie vielen Brocken das Vorkommen besteht. Testfassung, vorerst nur
> unter Windows.

### Neu

- **Signatur selbst ablesen** (Bergbau-Seite, ab Werk aus): Solange Star
  Citizen vorn ist, liest VerseKit die Zahl des Bergbau-Scanners und zeigt im
  Overlay Signatur, Erz und Brockenzahl. Danke an ryze
- **Scan-Fenster:** über die Zahl ziehen und in der Größe anpassen, mit
  Vorschau und gelesenem Wert. Die Lage wird gemerkt
- **Anlernen:** Liest VerseKit eine Zahl nicht sicher, die richtige eintippen
  und anlernen — danach erkennt es deine Anzeige besser

## v3.48.5 - 2026-09-17

> **Updates kommen schneller, und du siehst, wie aktuell deine Übersetzung ist.**
> VerseKit sieht jetzt alle 10 Minuten nach einer neuen Fassung. Unter
> „Texte im Spiel" steht statt einer Kennung, von wann die Übersetzung ist und
> ob sie beim letzten Nachsehen aktuell war.

### Verbessert

- **Updates kommen schneller:** VerseKit sieht alle 10 Minuten statt alle
  30 nach, eine frische Fassung wird nach 2 statt 10 Minuten geholt
- **„Texte im Spiel" zeigt, ob die Übersetzung aktuell ist** — mit dem Datum
  der Fassung und wann zuletzt nachgesehen wurde, für die deutsche
  Übersetzung wie für StarStrings

### Behoben

- **Ein abgewiesener Abruf konnte die deutsche Übersetzung zurückstufen** —
  statt der aktuellen Datei wäre die ältere aus der letzten Veröffentlichung
  eingesetzt worden. Jetzt bleibt die vorhandene stehen

## v3.48.4 - 2026-09-17

> **Die deutsche Übersetzung ist wieder aktuell.** VerseKit holte sie aus
> einer Quelle, die seit Anfang September nicht mehr nachgezogen wird — neue
> Schiffe standen im Flottenmanager als `@vehicle_Name…`. Jetzt kommt sie vom
> aktuellen Stand, und was ihr trotzdem noch fehlt, wird englisch ergänzt.

### Behoben

- **Die deutsche Übersetzung blieb auf einem alten Stand stehen.** VerseKit
  sah nur nach fertigen Veröffentlichungen, die Übersetzung wird aber
  laufend im Projekt selbst gepflegt. Jetzt kommt jede neue Fassung beim
  nächsten Start an
- **Neue Schiffe erschienen als `@vehicle_Name…`**, solange die Übersetzung
  sie noch nicht kannte. Ihr englischer Name wird jetzt ergänzt — beim
  Zurücksetzen wieder entfernt
- **„Schiffe benennen" traf bei solchen Schiffen ein ähnliches anderes** —
  ein Stern für die Sabre Raven EX landete an der Sabre Raven. Jetzt findet
  jedes Schiff seinen eigenen Eintrag

## v3.48.3 - 2026-09-17

> **Carrack, Paladin und Starlancer bekommen eigene Namen.** Fünf Schiffe
> ließen sich unter „Schiffe benennen" nicht benennen — jetzt geht es.

### Behoben

- **Carrack, Carrack Expedition, Paladin, Starlancer MAX und TAC ließen
  sich nicht benennen** („In der Sprachdatei nicht gefunden"). Das Spiel
  schreibt ihre Namen dort etwas anders als bei allen übrigen Schiffen

## v3.48.2 - 2026-09-17

> **Das Overlay bleibt im Bild.** Es wird nie mehr größer als dein
> Bildschirm, die Ecken nehmen die Leiste mit, und „Fensterlage
> zurücksetzen" setzt wirklich alles zurück. Dazu kommen Updates nach
> Spielende wieder gleich, statt zehn Minuten zu warten.

### Verbessert

- **Die Ecke nimmt die Leiste mit:** Unten links und unten rechts hängen
  die Leiste nach unten, oben links und oben rechts nach oben. Wer es
  anders will, stellt die Leiste danach um
- **„Fensterlage zurücksetzen" setzt alles zurück** — frei verschiebbar,
  Leiste oben, Standardgröße mittig

### Behoben

- **Das Overlay konnte aus dem Bildschirm rutschen** — vor allem ein
  großes in einer unteren Ecke. Die Leiste lag dann unter dem Rand, und
  man bekam es nicht mehr zu fassen. Jetzt ist es nie größer als der
  Bildschirm, beim Start, beim Ziehen, in jeder Ecke und beim
  Zurücksetzen
- **Die Standardgröße passte auf keinen Laptop** — auf kleinen
  Bildschirmen wird sie jetzt passend kleiner
- **Ein Update nach Spielende wartete bis zu zehn Minuten**, wenn die
  Fassung kurz vorher erschienen war. Jetzt nur noch die Restzeit

## v3.48.1 - 2026-09-17

> **Neues kommt jetzt auch ohne neuen Bauplan im Spiel an.** Nach einem Update
> schrieb VerseKit die Texte im Spiel nicht neu — die Ruf-Stufen aus v3.48.0
> blieben deshalb unsichtbar. Jetzt passiert das beim ersten Start nach dem
> Update von selbst.

### Behoben

- **Die Ruf-Stufen aus v3.48.0 erschienen nicht im Spiel.** Neue Angaben kamen
  erst an, wenn ein Bauplan dazukam oder ein Patch die Textdatei ersetzte. Nach
  jedem Update werden die Texte jetzt einmal neu geschrieben — danach das Spiel
  einmal neu starten

## v3.48.0 - 2026-09-17

> **Wie weit ist es bis zum nächsten Rang?** Im Reputationsmenü steht jetzt
> hinter jedem Rang, ab wie viel Ruf er beginnt. Den Balken selbst füllt nur der
> Spielserver — aber du siehst, was als Nächstes kommt.

### Neu

- **Ruf-Stufen an den Rängen:** „Gildenmitglied [ab 10.000]", „Auftragnehmer
  Senior [ab 5.800]" — für Kopfgeldjäger, Auftragnehmer, Transport, Sicherheit,
  Techniker, Battaglia und Wikelo. Die Zahlen kommen aus den Spieldateien und
  werden je Patch neu geholt. Abschaltbar unter „Texte im Spiel". Angeregt von
  KynoTnis (ADI)

### Verbessert

- **Das Klemmbrett ist aus dem Overlay verschwunden.** Es tat fast dasselbe wie
  das Zahnrad daneben. Die Bauplan-Liste erreichst du über das Zahnrad, sie steht
  im großen Fenster links

## v3.47.0 - 2026-09-17

> **Dein Hangar bleibt beim Einlesen aktuell.** Wer ein Schiff per Upgrade
> umgebaut hat, sieht nach dem nächsten Export nur noch das neue. Dazu ein X
> in jedem Suchfeld, und die Warnung beim Zurücksetzen nennt wieder die
> richtigen Zahlen.

### Neu

- **Ein X im Suchfeld** leert die Eingabe — in „Mein Hangar" und in jedem
  anderen Auswahlfeld. Es erscheint, sobald etwas drinsteht

### Behoben

- **Nach einem Upgrade blieb das alte Schiff im Hangar.** Ein neuer Export
  trägt jetzt Schiffe aus, die darin nicht mehr vorkommen, und nennt sie.
  Im Spiel gekaufte Schiffe bleiben
- **Die Warnung beim Zurücksetzen des Bestands nannte zu wenig Baupläne, die
  wiederkommen.** Was auch ein anderes Werkzeug kannte, zählte als
  verloren, obwohl es in deinen Protokollen steht. Startbaupläne zählen jetzt
  ebenfalls mit

## v3.46.1 - 2026-09-17

> **Das automatische Update verpasst keine neue Version mehr.** Wer kurz vor
> einer Veröffentlichung von Hand nachgesehen hatte, bekam die neue Version
> bis zu eine halbe Stunde später als nötig. Jetzt fragt VerseKit bei jedem
> Durchgang wirklich nach.

### Behoben

- **Ein Blick auf „Update & Über" verschob das automatische Update um bis zu
  30 Minuten.** VerseKit merkte sich die Antwort und fragte beim nächsten
  Durchgang nicht erneut. Jetzt sieht jeder Durchgang wirklich nach

## v3.46.0 - 2026-09-17

> **Was du farmen musst — und wo.** Die Farmliste zeigt jetzt zu jedem
> fehlenden Rohstoff die besten Fundorte und die Orte, an denen du mehrere auf
> einmal bekommst. Und Updates kommen gut eine Minute nach dem Spiel statt
> erst nach fünf.

### Neu

- **„Was ich farmen muss" zeigt, wo es liegt.** Unter jedem fehlenden
  Rohstoff stehen die ergiebigsten Fundorte, darunter die Orte, an denen du
  mehrere davon auf einmal bekommst — für die Route. Ein Klick öffnet den
  Bergbau. Angeregt von Aeternitas26 (KRT)

### Verbessert

- **Updates kommen gut eine Minute nach Spielende** statt erst nach fünf
  Minuten. VerseKit sieht in der Prozessliste nach, ob Star Citizen noch
  läuft. Angeregt von Bushwick4712 (KRT)

## v3.45.0 - 2026-09-16

> **Wie weit bist du mit den Bauplänen, die du wirklich willst?** Der
> Bauplan-Fortschritt zeigt das jetzt auch nur für deine Merkliste. Dafür
> bleiben freigeschaltete Baupläne abgehakt auf der Merkliste stehen, statt
> zu verschwinden.

### Neu

- **Bauplan-Fortschritt nur für die Merkliste.** Oben auf der Seite wählst du
  „Alle Baupläne" oder „Nur Merkliste" — dann siehst du, wie weit du mit den
  Bauplänen bist, die du dir gemerkt hast. Die Wahl bleibt erhalten.
  Angeregt von Aeternitas26 (KRT)

### Verbessert

- **Freigeschaltete Baupläne bleiben auf der Merkliste** und werden dort
  abgehakt, statt zu verschwinden. Über den Stern lassen sie sich weiter von
  der Merkliste nehmen.

## v3.44.3 - 2026-09-16

> **Aufträge und Baupläne erscheinen wieder im Overlay.** Seit v3.39.0 konnte
> der erste angenommene Auftrag das Mitlesen der Game.log stillschweigend
> beenden — danach kam im Overlay nichts mehr an, bis VerseKit neu gestartet
> wurde. Das ist behoben.

### Behoben

- **Das Overlay hört nach einem Auftrag nicht mehr auf mitzulesen.** Ein
  interner Fehler beendete beim Anzeigen der Aufträge den Teil von VerseKit,
  der die Game.log liest. Neue Aufträge und freigeschaltete Baupläne kamen
  danach nicht mehr an.

## v3.44.2 - 2026-09-16

> **Die Suche in „Mein Hangar" findet jetzt auch in deinen eigenen Schiffen.**
> Tippst du oben etwas ein, bleibt darunter nur stehen, was passt — bei
> vierzig Schiffen der schnellste Weg zu dem einen, das du suchst.

### Verbessert

- **Die Suche in „Mein Hangar" filtert jetzt auch deine Schiffe.** Wer oben
  tippt oder ein Schiff auswählt, sieht darunter nur noch die passenden — etwa
  bei „Ikti" nur den ATLS IKTI statt aller Schiffe.

## v3.44.1 - 2026-09-16

> **Die deutsche Übersetzung bleibt jetzt eingeschaltet.** Fiel die
> Spracheinstellung aus der `user.cfg` heraus, blieb Star Citizen englisch,
> obwohl die deutsche Datei dalag — und VerseKit merkte davon nichts. Jetzt
> sieht es bei jedem Start nach und trägt die Sprache wieder ein. Dazu lassen
> sich Schiffe mit Lackierung im Paketnamen wieder benennen, und ein Update
> kommt jetzt gleich nach Spielende statt erst beim nächsten Nachsehen.

### Verbessert

- **Updates kommen gleich nach Spielende.** Sobald du Star Citizen schließt,
  sieht VerseKit sofort nach einer neuen Version, statt bis zu einer halben
  Stunde auf das nächste Nachsehen zu warten.

### Behoben

- **Die gewählte Übersetzung wird bei jedem Start geprüft.** Fehlt in der
  `user.cfg` die Spracheinstellung, trägt VerseKit sie wieder ein und sagt es
  in der Statuszeile — wirksam ab dem nächsten Spielstart. Bisher geschah das
  nur beim Laden einer neuen Übersetzungsfassung.
- **Schiffe mit Lackierung im Namen lassen sich benennen.** Kam ein Schiff aus
  dem Pledge-Import mit angehängtem Paketnamen herein — etwa „ATLS IKTI
  Akuma" —, stand unter „Schiffe benennen" nur „In der Sprachdatei nicht
  gefunden". Jetzt wird es seinem Fahrzeug zugeordnet, solange das eindeutig
  ist.

## v3.44.0 - 2026-09-16

> **VerseKit hält sich jetzt selbst aktuell.** Alle 30 Minuten sieht es nach
> einer neuen Version und spielt sie von selbst ein — nur nie, während du
> Star Citizen spielst. Dann wartet es, bis das Spiel zu ist. Wer lieber
> selbst entscheidet, schaltet es unter „Update & Über" ab.

### Neu

- **Updates kommen jetzt von selbst.** VerseKit sieht alle 30 Minuten nach
  einer neuen Version, holt sie und spielt sie ein — aber nie, während Star
  Citizen läuft: Dann wartet es, bis das Spiel zu ist. Abschaltbar unter
  „Update & Über". Testversionen kommen nur automatisch, wer dort
  „Testversion" gewählt hat.

## v3.43.1 - 2026-09-16

> **Mit Joysticks läuft VerseKit unter Windows jetzt stabil.** Die Geräteliste
> fragte den Treiber so oft ab, dass das Programm hart abstürzen konnte — sie
> kommt jetzt über einen Weg, der den Treiber nicht anspricht. Nebenbei stehen
> dort endlich die echten Namen deiner Sticks und Pedale.

### Verbessert

- **Die Geräte-Seite zeigt die echten Namen der Joysticks** — etwa „L-VPC
  Stick WarBRD-D" statt „Microsoft-PC-Joysticktreiber". Auch beim Belegen per
  Knopfdruck.
- **Der Fehlerbericht nennt, wann ein harter Absturz festgehalten wurde**,
  statt ihn immer als „beim vorigen Lauf" zu führen.

### Behoben

- **VerseKit konnte unter Windows mit angeschlossenen Joysticks hart
  abstürzen.** Die Geräteliste fragte alle drei Sekunden den Joystick-Treiber
  ab und konnte dabei den Speicher des Programms beschädigen. Sie kommt jetzt
  über einen Weg, der den Treiber nicht anspricht.

## v3.43.0 - 2026-09-16

> **Die Herstellung zeigt jetzt, was am Ende herauskommt.** Oben steht eine
> Tabelle mit Grundwert, gebautem Wert und Änderung — Schaden, DPS,
> Schildstärke, Kühlleistung, Rüstungswerte —, gerechnet genau wie auf
> scmdb.net. Was jedes Material dazu beiträgt, steht rechts neben seinem Regler.
> Und nach einem Update ist VerseKit wieder dort zu sehen, wo es vorher stand.

### Neu

- **Produktwerte in der Herstellung: Grundwert, gebaut, Änderung.** Für Waffen
  mit Feuerrate, Schaden je Schuss und DPS, für Schiffskomponenten mit
  Integrität, Schild, Kühlung, Leistung, Quantenantrieb, Radar und Traktorstrahl,
  für Rüstung mit Schadensminderung, Temperatur und Strahlung. Die Werte folgen
  den Qualitätsreglern. Angeregt von Bushwick4712 (KRT)

### Verbessert

- **Die Wirkung eines Materials steht rechts neben seinem Regler.** Beim Ziehen
  sieht man direkt, welche Eigenschaft sich wie stark ändert, statt in einer
  Liste darüber nachzusehen.

### Behoben

- **Zwei Materialien, die dieselbe Eigenschaft verbessern, wurden nicht
  zusammengerechnet.** Die Wirkung stand als zwei getrennte Zeilen da, das
  Ergebnis fehlte. Jetzt addieren sie sich wie im Spiel und auf scmdb.net.
  Gemeldet von Bushwick4712 (KRT)
- **„hast du" im Rezept beachtete die eingestellte Qualität nicht.** Wer den
  Regler über die Qualität seines Lagers schob, las trotzdem die volle Menge.
  Jetzt zählt nur, was die eingestellte Qualität erreicht — der Rest steht als
  „unter Q …" daneben, und auch „Hergestellt — vom Lager abziehen" nimmt nur
  solche Posten.
- **Nach einem Update war VerseKit nicht zu sehen.** Es lief wieder, aber das
  Overlay stand an einer alten Stelle — bei mehreren Monitoren auch mal
  außerhalb aller Bildschirme. Die Lage wird jetzt schon beim Verschieben
  gemerkt, eine Lage außerhalb der Monitore wird verworfen, und nach dem Update
  geht das Hauptfenster wieder auf.

## v3.42.4 - 2026-09-16

> **Einen Fehler zu melden braucht kein GitHub-Konto — und das steht jetzt auch
> da.** Auf der Seite „Fehler melden" war der Weg über GitHub der sichtbarste,
> dabei kommt der rote Knopf ganz ohne Konto aus. Ein Satz mehr sagt das, und
> nennt den Discord als zweiten Weg für alle, die lieber schreiben als klicken.

### Verbessert

- **Auf der Seite „Fehler melden" steht jetzt, dass beide Wege ohne
  GitHub-Konto funktionieren.** Wer dort auf „GitHub Issue" klickt und nicht
  angemeldet ist, sieht den Knopf ausgegraut — von außen sieht das aus wie eine
  Sperre. Aufgefallen durch KynoTnis (ADI)

### Behoben

- **Nach dem Verschieben des Overlays stand in den Einstellungen weiter die
  alte Ecke.** Wer das Overlay mit der Maus woandershin zieht, steht auf
  „frei" — die Auswahl darüber hat das nicht mitbekommen. Betraf auch das
  Zurücksetzen der Filter im Bauplan-Bestand und im Menü neben der Uhr

## v3.42.3 - 2026-09-16

> **Der englische Installer spricht jetzt Englisch.** Zwei Zeilen standen fest
> auf Deutsch darin — wer VerseKit auf Englisch installierte, bekam mitten in
> einer englischen Maske einen deutschen Satz zu lesen. Wer auf Deutsch
> installiert, merkt von dieser Fassung nichts.

### Behoben

- **Der englische Installer zeigte zwei deutsche Zeilen.** „Mit Windows
  starten" und die Überschrift darüber standen fest im Installer, statt der
  gewählten Sprache zu folgen. Gemeldet von KynoTnis (ADI)

## v3.42.2 - 2026-09-16

> **Wer VerseKit neu installiert, kommt jetzt auch hinein.** Der
> Einrichtungsassistent brach beim allerersten Start sofort ab — für eine
> frische Installation war das Werkzeug damit unbenutzbar. Wer schon
> eingerichtet war, hat davon nie etwas gemerkt.

### Behoben

- **Nach einer frischen Installation startete das Werkzeug nicht.** Der
  Einrichtungsassistent brach mit einer Fehlermeldung ab, noch bevor das
  Fenster erschien. Betroffen war ausschließlich der allererste Start — an
  dieser Stelle kommt nur vorbei, wer noch nicht eingerichtet ist.
  Gemeldet von KynoTnis (ADI)

## v3.42.1 - 2026-09-16

> **Razor, Fury, Guardian und Pulse stehen nur noch einmal im Hangar.** CIG hat
> die vier von MISC zu Mirai verschoben — wer beide Exporte einliest, bekam sie
> doppelt angezeigt. Beim nächsten Start räumt sich das von selbst auf.

### Behoben

- **Razor, Fury, Guardian und Pulse standen doppelt im Hangar**, wenn der
  eine Export sie noch unter MISC führte und der andere unter Mirai. Bei
  gleichem Namen gilt das jetzt als ein Schiff; vorhandene Doppelte
  verschwinden beim nächsten Start

## v3.42.0 - 2026-09-15

> **Jetzt siehst du, wie lange jedes Schiff versichert ist.** Der CSV-Export
> der Hangar Extension bringt LTI oder die Laufzeit mit — „10 Jahre", „6
> Monate" — und VerseKit schreibt es an jedes Schiff im Hangar.

### Neu

- **Der Hangar-Import liest auch den CSV-Export der Hangar Extension — und
  damit die Versicherung.** Bei jedem Schiff steht jetzt LTI oder die Laufzeit
  („10 Jahre Versicherung", „6 Monate Versicherung"). Am besten JSON und CSV
  nacheinander einlesen: Das eine bringt die Paketzugehörigkeit, das andere
  die Versicherung, doppelt wird nichts

## v3.41.0 - 2026-09-15

> **Der Hangar weiß jetzt, was zusammengehört.** Kam ein Schiff als Beilage
> zu einem anderen, steht es dabei — etwa die URSA im Paket der Carrack. Und
> das Menü am Symbol neben der Uhr trägt endlich die Farben des Werkzeugs.

### Neu

- **Der Hangar zeigt, welches Schiff als Beilage zu einem anderen kam** — etwa
  „im Paket der Carrack" bei der URSA. Die Angabe kommt aus dem Export der
  Hangar Extension. Vorschlag von AlyxOne

### Verbessert

- **Das Menü am Symbol neben der Uhr erscheint in den Farben des Werkzeugs**
  statt im weißen Windows-Standard

## v3.40.1 - 2026-09-15

> **Kein doppelter Hangar mehr.** Wer nach dem Hangar XPLORer die Hangar
> Extension importiert hat, sah manche Schiffe zweimal. Das ist behoben, und
> vorhandene Doppelte räumt VerseKit beim nächsten Start von selbst auf.

### Behoben

- **Ein zweiter Hangar-Import aus einer anderen Quelle stellt Schiffe nicht
  mehr doppelt hin.** Wer nach dem Hangar XPLORer die Hangar Extension
  importiert hat, sah Endeavor, Merchantman, Prospector und Idris-P zweimal —
  die beiden Quellen schreiben den Hersteller verschieden. Vorhandene Doppelte
  räumt VerseKit beim nächsten Start von selbst auf; LTI und Ausstattung des
  ersten Eintrags bleiben

## v3.40.0 - 2026-09-15

> **Dein Hangar kommt jetzt über die Star Citizen: Hangar Extension ins
> Werkzeug.** Die gepflegte Erweiterung von AlyxOne löst den alten Hangar
> XPLORer als empfohlenen Weg ab — ein Klick auf der Pledge-Seite, und die
> Flotte steht hier. Alte XPLORer-Dateien liest VerseKit weiterhin.

### Neu

- **Der Hangar-Import liest jetzt auch den JSON-Export der „Star Citizen:
  Hangar Extension"** von AlyxOne — die gepflegte Erweiterung, die den alten
  Hangar XPLORer ablöst (Chrome, Firefox, Edge). Sie ist ab jetzt der
  empfohlene Weg; Dateien des XPLORer werden weiterhin gelesen. Die
  Danke-Seite nennt beide

## v3.39.0 - 2026-09-15

> **Das Symbol neben der Uhr kann jetzt mehr.** Ein Rechtsklick öffnet
> VerseKit oder die Einstellungen, startet den RSI Launcher, trägt die
> Übersetzung neu ein und führt zum Discord. Der Startknopf sagt jetzt auch,
> was er tut: Er startet den Launcher, nicht das Spiel. Und wer von
> StarStrings zurück auf „Original" wechselt, bekommt wirklich das Original.

### Neu

- **Das Menü am Symbol neben der Uhr kann mehr** (Windows): VerseKit öffnen,
  Einstellungen öffnen, RSI Launcher starten, Übersetzung prüfen und neu
  eintragen, Hilfe im Discord, Kaffee spendieren, die laufende Version mit
  dem Weg zur Update-Prüfung — und Beenden. Vorher gab es dort nur „Fenster
  zeigen" und „Beenden"

### Verbessert

- **Das Projekt heißt auf GitHub jetzt `Xharig/VerseKit`.** Die alte Adresse
  `Xharig/SC-BP-Watcher` leitet dauerhaft um — Lesezeichen, Klone und
  vorhandene Installationen finden ihre Updates weiter
- **Der Startknopf heißt jetzt „RSI Launcher starten"** statt „Star Citizen
  starten" — im Overlay, im großen Fenster und in der Hilfe. Er öffnet den
  Launcher, nicht das Spiel; mehrere Nutzer hatten das zu Recht angemerkt

### Behoben

- **„Original" ersetzt jetzt StarStrings, wenn das Werkzeug es selbst
  eingesetzt hatte.** Vorher blieb die StarStrings-Datei samt MrKrakens
  Kennzeichnungen liegen, weil „Original" eine vorhandene Datei grundsätzlich
  nicht anfasste — das Original war damit gar nicht das Original. Dateien,
  die das Werkzeug nie geschrieben hat, bleiben weiter unangetastet.
  Gemeldet von zwaersch

## v3.38.0 - 2026-09-14

> **„Sehr groß" gibt es wieder** — für alle, die den Text sonst schlecht
> lesen. Damit dabei nichts verlorengeht, brechen lange Bezeichnungen jetzt
> um, statt abgeschnitten zu werden. Und zwei alte Ärgernisse sind weg: Beim
> Löschen im Rohstofflager und beim Aufklappen eines Erzes springt die Seite
> nicht mehr nach oben.

### Neu

- **Schriftgröße „Sehr groß" ist wieder wählbar.** Sie war entfernt worden,
  weil das Fenster damit größer wurde als mancher Bildschirm — das stimmt
  nicht mehr. Auf Wunsch von Bomb20 und Haldjas

### Verbessert

- **Lange Bezeichnungen werden umgebrochen statt abgeschnitten** — in der
  Belegungsliste, bei den Achsen und in der Standmeldung der Shops. Vorher
  fehlte bei großer Schrift bis zu einem Drittel des Namens
- **Auch Zeilen ohne Symbol heben sich beim Überfahren ab** — die Erze im
  Bergbau, „Löschen" im Rohstofflager, die Klappköpfe. Vorher wirkten diese
  Listen tot. Gemeldet von Blackd0g84 (KRT)
- **Das Listen-Symbol im Overlay bleibt nicht mehr grün**, während das große
  Fenster offen ist. Grün heißt jetzt „hier kannst du klicken" — zwei
  Bedeutungen auf einer Farbe wären eine zu viel

### Behoben

- **Seiten sprangen beim Neuzeichnen nach oben.** Wer im Rohstofflager etwas
  löschte oder im Bergbau ein Erz aufklappte, landete wieder ganz oben und
  musste zurückscrollen. Betroffen waren auch Handelslager, FOV und Achsen

## v3.37.0 - 2026-09-14

> **Man sieht jetzt, was man anklicken kann.** Fährt die Maus über ein Symbol,
> leuchtet es in der Markenfarbe auf und wird eine Spur größer — im Overlay,
> in der Leiste, überall. Was nicht anklickbar ist, bleibt ruhig. Dazu
> behoben: Die Hervorhebung riss ab, sobald man das Symbol tatsächlich
> erreichte.

### Verbessert

- **Anklickbares leuchtet beim Überfahren in der Markenfarbe auf und wird
  etwas größer.** Ein Farbwechsel fällt aus dem Augenwinkel auf, ein
  Helligkeitswechsel nicht — vorher war es nur ein helleres Grau. Dabei
  springt nichts: Der Platz für die größere Darstellung ist von vornherein
  da. Angeregt von Blackd0g84 (KRT)

### Behoben

- **Die Hervorhebung riss ab, sobald man das Ziel erreichte.** In der
  Reiterleiste leuchtete ein Eintrag kurz auf und ging sofort wieder aus, wenn
  die Maus vom Rand auf das Symbol oder die Beschriftung wanderte. Gemeldet
  von Blackd0g84 (KRT)

## v3.36.0 - 2026-09-14

> **Vier Knöpfe taten gar nichts.** „Neu ausmessen", die Kurve groß anzeigen,
> eine Belegung ändern, das Versionsfenster — angeklickt, und nichts
> passierte. Alle vier sind jetzt heil. Dazu etwas, das man sofort sieht:
> Symbole hellen sich auf, sobald die Maus darüberfährt, damit man erkennt,
> was überhaupt anklickbar ist. Und zwei Wörter heißen jetzt so, wie man sie
> im Spiel kennt.

### Verbessert

- **Symbole hellen sich auf, sobald die Maus darüberfährt** — so sieht man,
  was sich anklicken lässt und was nur dasteht. Gilt überall: Overlay,
  Einstellungen, Reiterleiste, Bauplan-Liste. Ein Symbol **ohne** Funktion
  bleibt bewusst unverändert. Vorgeschlagen von Blackd0g84 (KRT)
- **„Läden" heißt jetzt „Shops"**, auch auf Deutsch — der Begriff ist in
  Spielen üblich und im Deutschen längst gebräuchlich
- **„Blickwinkel" heißt jetzt „FOV"** — so kennt es jeder aus dem Spiel

### Behoben

- **Vier Knöpfe taten gar nichts.** „Neu ausmessen" auf der FOV-Seite, die
  Kurve groß anzeigen auf der Achsen-Seite, eine Belegung ändern und das
  Versionsfenster — alle vier riefen intern noch die alten Bezeichnungen auf
  und brachen wortlos ab. Gemeldet von Blackd0g84 (KRT), der es beim
  Ausmessen bemerkt hat; die drei anderen kamen bei der Suche danach zutage
- **Nach einem harten Absturz zeigte der Fehlerbericht die falschen Fäden.**
  Er nahm die ersten Zeilen des Absturzprotokolls — und das waren meist
  Programmteile, die nur warteten, während der tatsächlich abgestürzte weiter
  unten stand und abgeschnitten wurde. Jetzt steht er ganz oben

## v3.35.0 - 2026-09-14

> **Die Raffinerien-Seite sagt jetzt, wohin du fliegen sollst.** Bisher stand
> über einer Spalte ein Stationsname und daneben „Nyx, Pyro, Stanton" — das
> verstand niemand. Jetzt gehört jede Spalte zu genau einem System, mit einer
> Leiste darüber. Dabei kommt heraus, was vorher unterging: In Pyro liefern
> alle fünf Stationen dasselbe Ergebnis, da ist es egal, wohin du fliegst.
> Außerdem war die Tabelle bei größerer Schrift schlicht zu breit — es fehlten
> drei Spalten, ohne jeden Hinweis. Sie rollt jetzt seitwärts.

### Verbessert

- **Raffinerien nach System sortiert.** Jede Spalte gehört zu **einem** Ort,
  darüber steht das System. Die Legende darunter ist ebenfalls nach System
  gegliedert und nennt zu jeder Spalte alle Stationen, die dasselbe liefern
- **Spaltenüberschriften brechen um, statt abgeschnitten zu werden** — aus
  „Checkm" wird wieder „Check/mate"

### Behoben

- **Bei „groß" und „sehr groß" fehlten drei Spalten der Raffinerien-Tabelle.**
  Sie war breiter als die Seite, und das wurde wortlos abgeschnitten. Jetzt
  rollt die Tabelle seitwärts, sobald es eng wird — bei normaler Schrift
  braucht es das gar nicht erst
- **Auf der Danke-Seite war die letzte Zeile jeder Quellenbeschreibung
  abgeschnitten**, in beiden Sprachen
- **Knopfreihen forderten mehr Platz an, als sie brauchten**, wenn das Fenster
  vorher breiter war. Sichtbar war davon nichts, es machte die Seiten aber
  unnötig breit

## v3.34.1 - 2026-09-14

> **Pyro war aus der neuen Raffinerien-Seite verschwunden.** Fünf Stationen
> stehen dort, zu sehen war keine einzige — sie liefen alle unter Stanton, und
> in der Legende stand allen Ernstes „Checkmate — Stanton", obwohl Checkmate in
> Pyro liegt. Beides kam aus demselben Fehler. Jetzt nennt jede Spalte alle
> ihre Systeme, und man sieht auch, wie viele Stationen sie zusammenfasst.

### Behoben

- **In der Raffinerien-Übersicht fehlte Pyro komplett.** Stationen mit
  gleichem Ergebnis stehen in einer Spalte — die Spalte trug aber nur das
  System der ersten Station. Eine Spalte deckt acht Raffinerien in Stanton,
  Pyro und Nyx ab, angezeigt wurde davon allein Stanton, und die fünf
  Pyro-Raffinerien tauchten nirgends auf. Jetzt nennt jede Spalte alle ihre
  Systeme
- **In der Legende stand „Checkmate — Stanton".** Checkmate liegt in Pyro: Die
  Überschrift kam von der einen Station, das System von einer anderen. Dazu
  steht jetzt dabei, wie viele Stationen eine Spalte zusammenfasst — „Checkmate
  +7 weitere" statt eines Namens, der nach einer einzelnen aussieht

## v3.34.0 - 2026-09-13

> **Alle Raffinerien auf einen Blick.** Zwischen der besten und der
> schlechtesten Wahl liegen bei manchen Erzen 18 Prozentpunkte — und einige
> Stationen ziehen dir bei bestimmten Materialien sogar etwas ab. Bisher sah
> man das nur Erz für Erz. Jetzt steht alles nebeneinander, Aufschlag wie
> Abschlag, und man sucht sich die Station, die zur eigenen Ladung passt.

### Neu

- **Seite „Raffinerien":** alle Raffinerien nebeneinander, mit Aufschlag **und
  Abschlag** je Material. Eine Zeile ist ein Material, eine Spalte eine
  Raffinerie; grün ist der beste Wert der Zeile, rot kostet Ausbeute. Vom
  Raffinerie-Kasten am Erz führt ein Knopf direkt hin

## v3.33.3 - 2026-09-13

> **Im Auftrags-Protokoll ließen sich viele Aufträge nicht anklicken**, obwohl
> sie Baupläne bringen — „Zu diesem Auftrag steht kein Bauplan in der Liste",
> bei einem Auftrag mit 55 Stück. Betroffen war jeder Auftrag, dessen Name im
> Spiel einen Ort oder ein Ziel einsetzt. Jetzt sind es **alle 260 statt 199**.

### Behoben

- **Aufträge mit eingesetztem Ort oder Ziel sind jetzt anklickbar.** Der Name
  lautet in den Herkunftsdaten `Stop Rival Attack at [LOCATION]`, im Spiel
  `Stop Rival Attack at Asteroiden Bergbaubasis` — der Abgleich verglich beide
  wörtlich und fand nie etwas. **61 Aufträge** kommen dadurch dazu

### Verbessert

- **Die Textquelle heißt überall gleich: „Englisch (aus dem Spiel)".** Der
  Einrichtungsassistent sagte das längst, die Einstellungsseite sagte
  „Original" — und nicht jeder weiß, dass die Originalsprache Englisch ist

## v3.33.2 - 2026-09-13

> **„Ich sehe deine Angaben im Spiel nicht."** Dieser Fall hat zwei Ursachen,
> die sich bisher nicht unterscheiden ließen: Entweder steht nichts drin — oder
> es steht in der Sprachdatei, die das Spiel gar nicht lädt. Der Fehlerbericht
> nennt jetzt beides nebeneinander.

### Verbessert

- **Der Fehlerbericht nennt die gepflegte Sprachdatei UND die Sprache, die das
  Spiel lädt.** Weichen sie voneinander ab, sieht man es in einer Zeile statt
  nach einer halben Stunde Suche. Gemeldet von zwaersch

## v3.33.1 - 2026-09-13

> **Die Baupläne je Region kamen bei niemandem an.** Die Funktion aus v3.33.0
> war gebaut und geprüft — und blieb im Betrieb wirkungslos, weil der Watcher
> nach dem Neuaufbau des Katalogs weiter mit dem alten Stand rechnete. Dieses
> Update behebt das; die Zahl im Overlay stimmt jetzt mit dem Auftragsfenster
> überein.

### Behoben

- **Ein neu aufgebauter Katalog wirkt sofort statt erst beim nächsten
  Programmstart.** Betroffen war alles, was der Katalog über Aufträge weiß —
  am deutlichsten die Baupläne je Region aus v3.33.0, die dadurch gar nicht
  erst sichtbar wurden

## v3.33.0 - 2026-09-13

> **Die Auftragszeile zählt jetzt die Baupläne deiner Region.** Derselbe
> Auftragstyp schüttet in Nyx, Pyro und Stanton verschiedene Baupläne aus — bis
> jetzt wurden sie zusammengezählt, und die Zahl passte nicht zu dem, was im
> Auftragsfenster stand. Der Watcher liest jetzt aus dem Spielprotokoll, welchen
> Vertrag du angenommen hast, und zeigt genau dessen Liste.

### Verbessert

- **Baupläne je Region statt zusammengezählt.** Aus `Baupläne 27/54` wird
  `Baupläne 12/23` — die Zahl, die auch im Auftragsfenster steht. Über die
  vorhandenen Protokolle gemessen: bei 53 Aufträgen ändert sich die Angabe,
  einmal von 25 auf 5
- **Zehn Auftragsarten werden überhaupt erst erkannt**, weil sie über den
  Vertrag eindeutig sind, über den Titel aber nicht
- ⚠ Wo das Protokoll den Vertrag nicht nennt, bleibt alles wie bisher — die
  Angabe wird nie schlechter, nur genauer

## v3.32.4 - 2026-09-13

> **Der doppelte Auftrag, jetzt wirklich.** In v3.32.3 war die Korrektur nur an
> einer von zwei Stellen eingebaut — sie wirkte beim Start, aber nicht bei einem
> Auftrag, den man während des Spielens annimmt. Genau dort fällt es auf.

### Behoben

- **Ein geteilter Auftrag stand weiterhin doppelt in der Liste.** Der unfertige
  Name (`… at ~mission(Location)`) wird jetzt an der Quelle aussortiert und
  damit auf allen Wegen — beim Start wie im laufenden Spiel

## v3.32.3 - 2026-09-13

> **Zwei Nachzügler zu v3.32.2.** Ein geteilter Auftrag stand weiterhin doppelt
> in der Liste — der zweite Eintrag ging auch nicht von selbst wieder weg. Und
> wer die Leiste unten haben wollte, bekam sie nach jedem Neustart wieder oben,
> mitsamt dem Größen-Griff auf denselben Symbolen.

### Behoben

- **Ein geteilter Auftrag stand doppelt in der Liste.** Das Spiel meldet ihn
  zweimal: einmal beim Teilen mit einem unfertigen Namen (`Protect
  ~mission(Objects) …`), einmal beim Annehmen mit dem lesbaren. Der unfertige
  Name erscheint jetzt gar nicht mehr — und damit verschwindet der Auftrag beim
  Abschließen auch vollständig, statt einen Eintrag zum Wegklicken zu
  hinterlassen
- **Die gewählte Leistenseite gilt jetzt auch nach einem Neustart.** Wer
  „unten" eingestellt hatte und das Overlay frei stehen ließ, bekam die Leiste
  bei jedem Start wieder oben. Der Größen-Griff richtete sich dagegen nach der
  Einstellung und lag damit auf denselben Symbolen

## v3.32.2 - 2026-09-13

> **Die Auftragszeile zeigte die falschen Baupläne.** Bei manchen Aufträgen
> stand dort „du hast alle", obwohl die Hälfte fehlte — der Watcher hatte den
> Auftrag mit einem ähnlich benannten verwechselt. Das ist behoben, und die
> Zeile sagt jetzt in einem Blick, wie viele es sind: `Baupläne 23/54`.

### Behoben

- **Es wurden die Baupläne eines anderen Auftrags angezeigt.** Trifft alle
  Aufträge, deren Name im Spiel mit einem Platzhalter endet — darunter die
  Foxwell-Schutzaufträge, Kopfgelder und die Headhunter-Aufträge. Passt
  jetzt nur noch der ungenaue Anfang eines Namens, sagt der Watcher **nichts**,
  statt zu raten
- **16 Auftragsarten waren unsichtbar**, weil ihr Eintrag in den Spieldateien
  eine Variantenkennung trägt. Darunter waren die umfangreichsten überhaupt
- **Derselbe Auftrag stand zweimal in der Liste** — einmal mit dem rohen Namen
  aus den Spieldateien, einmal mit dem lesbaren. Und er ging nicht von selbst
  wieder weg: Der zweite Eintrag musste von Hand weggeklickt werden

### Verbessert

- **Die Auftragszeile zeigt jetzt einen Bruch:** `Baupläne 23/54` statt
  „54 Baupläne". Das beantwortet die Frage, die man beim Annehmen hat — lohnt
  sich der Auftrag noch? —, ohne dass man nachrechnen muss

## v3.32.1 - 2026-09-13

> **Nachschlag zur Leiste unten.** Seit v3.32.0 kannst du wählen, ob die Leiste
> oben oder unten am Overlay sitzt — nur ist der Griff zum Größenziehen nicht
> mitgewandert. Er blieb unten rechts und lag damit genau auf den Symbolen, wo
> er das ✕ zudeckte. Jetzt sitzt er immer auf der Seite, auf der die Leiste
> nicht ist.

### Behoben

- **Der Größen-Griff sitzt jetzt immer auf der leistenfreien Seite.** Wer
  „Leiste unten" wählt, bekam das Dreieck zum Ziehen weiter unten rechts — also
  mitten auf die Symbole der Leiste, wo es das ✕ zudeckte. Das Ziehen wächst
  dabei nach oben, weil die untere Kante dann als feste gilt

## v3.32.0 - 2026-09-13

> **Ein Klick bringt dich woanders hin — jetzt kommst du auch wieder zurück.**
> Wer in der Bauplan-Liste einen Eintrag anklickt, landet in der Herstellung,
> und der Weg zurück ging bisher nur über die Seitenleiste: Suchbegriff weg,
> Filter weg, von vorn. Oben auf der Zielseite steht jetzt ein Knopf zurück —
> und zwar bei jedem dieser Sprünge, nicht nur bei dem einen. Dazu hat das
> Overlay zwei alte Marotten abgelegt: Die Leiste springt beim Einklappen nicht
> mehr in der Breite, und das grüne Schloss bleibt dort, wo es hingehört.

### Neu

- **Du kannst wählen, ob die Leiste oben oder unten am Overlay sitzt.** Bisher
  entschied das die eingestellte Ecke mit; jetzt steht es als eigener Punkt auf
  der Seite „Anzeige". Wer nichts umstellt, behält genau das Verhalten von
  vorher
- **Ein Knopf zurück, wenn dich ein Klick auf eine andere Seite bringt.** Wer in
  der Bauplan-Liste einen Eintrag anklickt, landet in der Herstellung — und kam
  von dort bisher nur über die Seitenleiste zurück, also ohne den Suchbegriff und
  ohne den Filter, mit denen er losgelaufen war. Oben auf der Zielseite steht
  jetzt „← Zurück zu …". Gilt für alle sechs solcher Sprünge, nicht nur für
  diesen einen. Gemeldet von Bushwick

### Behoben

- **Ein verschobenes Overlay bleibt, wo du es hingezogen hast.** Wer eine Ecke
  eingestellt hatte, sah das Fenster bei jedem Anlass dorthin zurückspringen —
  beim Einklappen, beim Start und beim Schließen des großen Fensters. Ein Zug
  mit der Maus schaltet die Einstellung jetzt selbst auf „frei verschiebbar",
  und die Auswahl auf der Seite „Anzeige" zeigt das sofort an. Damit lässt sich
  das Overlay auch auf einen zweiten Bildschirm ziehen
- **Die Leiste springt beim Einklappen nicht mehr in die Breite.** Wer die
  Schriftgröße einmal hochgestellt hatte, sah beim Wechsel von ausgeklappt auf
  eingeklappt, wie das Overlay ein Stück breiter wurde — bei „groß" gemessene
  61 Pixel. Grund: Die Mindestbreite des offenen Fensters wuchs mit den größeren
  Symbolen nicht mit, die des eingeklappten Streifens schon
- **Das grüne Schloss folgt dem Overlay.** Wenn Klicks ins Spiel durchgereicht
  werden, liegt ein eigenes kleines Fenster mit dem Schloss über der Leiste.
  Beim Verschieben oder Einklappen des Overlays blieb es stehen, wo es vorher
  war, bis ein anderer Anlass es wieder einfing. Jetzt zieht es sofort mit
- **Das Overlay blendet nicht mehr ab, während das große Fenster davorsteht.**
  Die Abfrage, ob noch ein Fenster offen ist, sah seit Längerem an der falschen
  Stelle nach und fand deshalb nie eines

### Dank

- **Bushwick** — für den Zurück-Knopf. Ihm ist aufgefallen, dass ein Klick auf
  einen Bauplan zwar weiterführt, aber keinen Rückweg anbietet

## v3.31.2 - 2026-09-13

> **Achsen & Kurven geht wieder.** Auf der Seite standen zwar noch die Knöpfe
> für deine Geräte, darunter aber nichts mehr — keine Kurve, keine Totzone,
> keine Sättigung. Wer seine Sticks feiner einstellen wollte, kam nicht
> heran. Das ist behoben; deine gespeicherten Werte waren nie in Gefahr.

### Behoben

- **„Achsen & Kurven" baute sich nicht mehr auf.** Die Seite blieb unter den
  Geräte-Knöpfen leer, sodass sich Totzone, Sättigung und Kurve nicht mehr
  einstellen ließen. Betroffen war ausschließlich die Anzeige — alle bereits
  gespeicherten Werte sind unverändert erhalten und im Spiel weiter aktiv

## v3.31.1 - 2026-09-13

> **Zwei weitere Seiten kommen jetzt zügig.** Nach Zerlegen und Joysticks
> waren noch das Auftragsprotokoll und die Diagnose dran — beide bauten sich
> bei jedem Aufruf komplett neu auf, auch wenn sich nichts geändert hatte.
> Dazu ein Name, der gestern falsch dastand: Die Seite, auf der du deine
> Baupläne im Browser führst, heißt **Baupläne DB · Star Citizen Deutsch** —
> und genau so steht sie jetzt auch beim Ausgeben.

### Verbessert

- **Das Auftragsprotokoll öffnet sich sofort.** Es wurde bei jedem Aufruf neu
  zusammengesetzt, obwohl meist dieselben Aufträge darin stehen. Neue
  Einträge erscheinen weiterhin von allein — sie werden im Hintergrund
  nachgelesen, während die Liste schon dasteht
- **Die Diagnose-Seite kommt schneller.** Der Fehlerbericht wird weiterhin bei
  jedem Aufruf frisch erstellt — er soll ja den Stand von jetzt zeigen —, liest
  die Sprachdatei des Spiels dabei aber nicht mehr mehrfach

### Behoben

- **Der richtige Name für die Baupläne DB.** Beim Ausgeben trug die Zeile noch
  einen falschen Namen — gemeint war die Bauplan-Übersicht im Browser,
  **Baupläne DB · Star Citizen Deutsch**. Die Datei in der Ablage
  heißt jetzt `bauplaene-db-import-*.json`; die alte kannst du löschen

## v3.31.0 - 2026-09-13

> **Der SC BP Watcher heißt jetzt VerseKit — und er ist deutlich schneller
> geworden.** Angefangen hat er als Wächter für freigeschaltete Baupläne;
> inzwischen sind Hangar, Handelslager, Rufwerte, Zerlegen und Teilesuche
> dazugekommen, und der alte Name wurde dem nicht mehr gerecht. Beim Umbenennen
> ist dann aufgefallen, wie zäh sich manche Seiten anfühlten: „Zerlegen"
> brauchte über zwei Sekunden pro Klick, jetzt sind es zwei Zehntel. Der Name
> ist neu, das Tempo auch — alles andere bleibt genau dort, wo du es hast.

> [!important]
> **Du musst nichts neu einrichten.** Baupläne, Handelslager, Einstellungen,
> Beobachtungsliste und Autostart bleiben unangetastet — das Update tauscht
> nur das Programm. Im Startmenü und auf dem Desktop heißt die Verknüpfung
> danach VerseKit, die alte wird dabei entfernt, damit nicht zwei dastehen.
>
> Und das Update selbst läuft wie immer: aus der alten Fassung heraus über
> „Jetzt die neueste Version holen".

### Neu

- **Das Werkzeug heißt VerseKit.** Fenstertitel, Anleitung, Installer und
  Verknüpfungen tragen den neuen Namen. Heruntergeladen wird es weiter an
  derselben Stelle, und deine Daten liegen weiter im selben Ordner

- **Die Baupläne DB · Star Citizen Deutsch kommt als Ziel dazu.** Deine
  Baupläne lassen sich von dort einlesen und genauso wieder dorthin ausgeben —
  du entscheidest, wohin dein Bestand geht. Die Ausfuhr liegt ab sofort mit in
  der Ablage, so wie die anderen Formate auch

### Verbessert

- **Eine Datei, die nur Wunsch-Baupläne enthält, sagt das jetzt.** Sowohl die
  Baupläne DB als auch scmdb können die *vorgemerkten* statt der
  erspielten Baupläne ausgeben. Übernommen wird daraus nichts — vorher stand
  dort nur „0 kommen dazu", was nach einem Fehler aussah
- **„Zerlegen" öffnet jetzt in einem Augenblick** — vorher dauerte jeder
  Aufruf über zwei Sekunden, und das Tippen im Teile-Feld war zäh. Dieselbe
  Auswahlliste steckt im **Hangar**, beim **Verkauf** und in der
  **Teilesuche**; überall ist es jetzt flüssig
- **Die Joystick-Seite kommt doppelt so schnell** — auch bei vielen belegten
  Tasten. Beim Herunterrollen erscheint der Rest wie gewohnt
- **Seiten fühlen sich wieder flott an.** Wer zwischen den Seiten hin- und
  herwechselt, wartete bisher jedes Mal neu — die Seite baute sich auf, auch
  wenn sich gar nichts geändert hatte. Am deutlichsten bei **Joysticks** und
  bei **Achsen**. Geändert wird nur noch, was sich wirklich geändert hat; ein
  abgezogenes Gerät fällt weiterhin sofort auf
- **In jedem Suchfeld steht jetzt, was du dort eingeben kannst** — und du
  triffst das Feld überall, auch mitten im grauen Hinweistext. Vorher musste
  man *neben* den Text klicken. Drei Felder hatten bisher gar keinen Hinweis:
  „Wo stehst du gerade?" und das Schiff bei den Routen, dazu die Suche bei den
  Läden. Gemeldet von Zwaersch
- **Beim Update bleibt nur eine Verknüpfung übrig.** Der Eintrag im Startmenü
  und auf dem Desktop wird auf den neuen Namen gezogen, statt ein zweites Mal
  angelegt zu werden. Eigene Verknüpfungen und eigene Dateien im
  Startmenü-Ordner bleiben dabei unangetastet
- **Sicherungen aus älteren Fassungen lassen sich weiter einlesen.** Eine
  Datei, die du unter dem alten Namen exportiert hast, wird genauso erkannt
  wie eine neue
- **Eine vorhandene Installation wird aktualisiert, keine zweite angelegt.**
  Der Installer bleibt in dem Ordner, in dem das Programm bei dir schon liegt

## v3.30.1 - 2026-09-11

> **Lange Auswahllisten bleiben offen, wenn du die Rollleiste anfasst.**
> Bisher ging das nur mit dem Mausrad — wer die Leiste rechts zog, dem
> verschwand die Auswahl.

### Behoben

- **Die Schiffsauswahl bei „Was steckt drin?" klappte zu, sobald man die
  Rollleiste anfasste.** Mit dem Mausrad ließ sich die Liste rollen, mit der
  Leiste rechts nicht — die Auswahl verschwand. Das betraf jede lange
  Auswahlliste mit Rollleiste, etwa auch im Hangar. Gemeldet von rurudotorg
  (SC4M)

### Dank

- **rurudotorg** (SC4M) — die zuklappende Schiffsauswahl

## v3.30.0 - 2026-09-11

> **Ein Klick, und das Update läuft durch — samt Neustart.** Unter Windows
> kommt der Watcher nach dem Einspielen von selbst wieder, unter Linux fällt
> der zweite Klick weg. Und beim nächsten Start sagt er dir, was aus dem
> Update geworden ist: eingespielt, abgebrochen oder gescheitert.

> [!important]
> **Den Wechsel auf diese Version spielt noch der bisherige Weg ein** — unter
> Windows startest du den Watcher danach einmal selbst. Ab der nächsten
> Version geht das von allein.

### Neu

- **Ein Klick genügt fürs Update.** Unter Windows startet der Watcher nach dem
  Einspielen von selbst wieder — bisher musste man ihn danach von Hand öffnen.
  Unter Linux entfällt der zweite Klick auf „Jetzt neu starten"
- **Nach einem Update sagt der Watcher, was daraus wurde:** eingespielt,
  abgebrochen (dann läuft die bisherige Fassung weiter) oder gescheitert

### Verbessert

- **Kein Hinweisfenster mehr vor dem Einspielen** — die Ansage steht in der
  Fußzeile
- **Unter Linux wird die bisherige Fassung vor dem Tausch gesichert.** Kommt
  die neue nicht hoch, wird sie von selbst wiederhergestellt
- **Zwei Update-Klicks kurz hintereinander starten nur ein Update**

### Behoben

- **Der Schalter „Nach neuen Versionen sehen" hatte keine Wirkung** — auch
  ausgeschaltet wurde stündlich nachgesehen

## v3.29.0 - 2026-09-11

> **Ein Update installiert sich nur noch, wenn es nachweislich das richtige
> ist.** Bisher war sichergestellt, dass die Datei von GitHub kommt — ab jetzt
> auch, dass es *diese* Datei ist: Jedes Release bringt seine Prüfsumme mit,
> und was nicht passt, wird gar nicht erst eingespielt.
>
> Dazu drei Fehler, die im Stillen falsche Zahlen und falsche Namen erzeugt
> haben. Besonders einer lohnt den Blick: Mengen mit Tausendertrennzeichen
> *und* drei Nachkommastellen landeten um den Faktor tausend daneben im Lager.

### Neu

- **Ein Update wird gegen seine veröffentlichte Prüfsumme geprüft.** Jedes
  Release bringt ab sofort eine `SHA256SUMS.txt` mit; das Werkzeug holt sie,
  rechnet die geladene Datei nach und installiert **nur** bei Übereinstimmung.
  Stimmt etwas nicht oder fehlt die Datei, wird nichts installiert — stattdessen
  kommt ein Hinweis und der Weg von Hand über die Release-Seite

### Verbessert

- **Der Dateiname aus der GitHub-Antwort wird entschärft**, bevor er zu einem
  Pfad auf deiner Platte wird
- **Bricht ein Update mitten im Herunterladen ab**, bleibt kein halbes Stück
  neben dem Programm liegen

### Behoben

- **Mengen mit Tausendertrennzeichen und drei Nachkommastellen waren um den
  Faktor tausend falsch.** Aus `1,234.567` wurde `1234567`. Stehen beide
  Trennzeichen in einer Zahl, gilt jetzt das hintere als Dezimaltrennzeichen —
  wie überall sonst auch
- **Der eigene Schiffsname konnte am falschen Fahrzeug landen.** Haben zwei
  Schiffe denselben Werksnamen — im Spiel keine Seltenheit —, wurde stillschweigend
  das erstbeste genommen. Jetzt gilt überall dieselbe Regel: Passt mehr als
  eines, wird **keines** umbenannt und die Zeile sagt, dass es mehrdeutig ist
- **Ein Schiffsname ging verloren, wenn man das Fenster sofort danach schloss.**
  Die Seite sammelt Eingaben kurz, bevor sie schreibt; wer schneller war,
  hatte den Namen in der eigenen Datei stehen, aber nicht im Spiel. Beim
  Schließen wird ein offener Schreibauftrag jetzt nachgeholt
- **Beim Wechsel der Textquelle blieb die alte Sprachdatei liegen.** Die
  Quellen schreiben in verschiedene Ordner: „Deutsche Übersetzung" nach
  `german_(germany)`, „StarStrings" und „Original" nach `english`. Wer
  umstellte, ließ die Bauplan-Angaben in der alten Datei stehen — und niemand
  pflegte sie mehr. Lud das Spiel ausgerechnet die, sah man dauerhaft einen
  alten Stand, ohne dass irgendetwas darauf hindeutete. Der Wechsel setzt die
  alte Datei jetzt zuerst zurück und sagt, dass er es getan hat

## v3.28.2 - 2026-09-10

> **Jetzt kommt der Name wirklich im Spiel an.** Gestern schrieb die Seite
> zuverlässig — nur in die falsche Hälfte des Programms. Es gibt zwei Wege, die
> Texte ins Spiel zu bringen, und die Schiffsnamen hingen nur an dem, der bei
> den wenigsten überhaupt benutzt wird.

### Behoben

- **Der eigene Schiffsname wurde nie geschrieben, obwohl die Datei neu
  geschrieben wurde.** Das Werkzeug hat zwei Wege, Texte einzutragen; genommen
  wird fast immer der eine, verdrahtet war nur der andere. Jetzt kennen beide
  die eigenen Namen

## v3.28.1 - 2026-09-10

> **„Schiffe benennen" tat gestern nichts.** Man konnte einen Namen eintragen,
> er wurde gespeichert — und im Flottenmanager stand trotzdem der Werksname.
> Der Knopf, der ihn ins Spiel geschrieben hätte, lag unter einer Liste von
> vierzig Schiffen und war nie zu sehen. Jetzt schreibt die Seite von selbst,
> und Suchfeld wie Knopf bleiben stehen, egal wie weit du rollst.

### Behoben

- **Der eingetragene Name kam nie im Spiel an.** Die Seite schreibt ihn jetzt
  selbst, sobald du das Feld verlässt — und sagt darüber, ob er angekommen ist
- **Der Knopf „Namen ins Spiel schreiben" rollte aus dem Bild.** Er sitzt jetzt
  fest am unteren Rand, zusammen mit dem neuen Suchfeld oben. Nur die Liste
  rollt noch
- **Der Schalter für das Sternchen war winzig und sah fremd aus.** Er war ein
  Kästchen im Systemstil; jetzt ist es eine Schaltfläche im Programmstil, die
  grün steht, wenn sie an ist

### Neu

- **Suchfeld auf „Schiffe benennen"** — fest oben, sucht über den Werksnamen,
  den Namen aus deinem Hangar und den, den du selbst vergeben hast

## v3.28.0 - 2026-09-10

> **Deine Schiffe heißen ab jetzt, wie du sie nennst.** Im Abrufterminal steht
> nicht mehr „Anvil F7C-M Super Hornet Mk II", sondern das, was du eingetragen
> hast — und ein Sternchen davor markiert eines, ohne es umzutaufen. Die Liste
> kommt aus deinem Hangar, du musst nichts suchen und nichts einrichten. Der
> Werksname kommt jederzeit zeichengenau zurück.

### Neu

- **Schiffe benennen** — eigene Gruppe *Schiffe*. Gib deinen Schiffen eigene
  Namen, dann stehen sie so im Abrufterminal (ASOP) statt mit dem Werksnamen.
  Ein Sternchen davor markiert eines, ohne es umzutaufen. Die Liste kommt aus
  deinem Hangar; geschrieben wird über denselben Weg wie die Bauplan-Angaben,
  und „Wieder entfernen" holt die Werksnamen zeichengenau zurück.
  ⚠ Ein Name gehört zum Muster, nicht zum einzelnen Schiff: Zwei gleiche
  Hornets bekommen denselben Namen. Abwandlungen lassen sich unterscheiden.
  Angeregt von Zwaersch (KRT)

### Behoben

- **Auf der Seite „Danke & Lizenzen" standen Sternchen mitten im Text.** Bei
  der Quelle scmdb.net las man `**Krovax**` statt Krovax. Die Auszeichnung
  wird jetzt dort entfernt, wo jeder Absatz und jeder Dank-Block entsteht —
  nicht mehr Text für Text.

## v3.27.2 - 2026-09-09

> **Die Bauplan-Liste konnte immer schon mehr, als sie gezeigt hat.** Ihre Suche
> findet nicht nur Baupläne, sondern auch Aufträge — und filtert die Liste auf
> einen davon. Nur stand das nirgends, und so hat es kaum jemand gefunden. Jetzt
> sagt es das leere Suchfeld selbst, und der Reiter daneben heißt, was er ist.

### Verbessert

- **Das Suchfeld der Bauplan-Liste sagt jetzt, was es findet.** Im leeren Feld
  steht „Bauplan oder Auftrag suchen". Dass die Liste auch Aufträge findet und
  sich auf einen davon filtern lässt, war bisher an keiner Stelle zu sehen.
  Gemeldet von Zwaersch (KRT)
- **Der Reiter heißt jetzt „Aufträge & Protokoll".** Unter „Auftrags-Protokoll"
  hat niemand vermutet, dass sich dort auch nachschlagen lässt, welche Baupläne
  ein Auftrag hergibt. Gemeldet von Zwaersch (KRT)

## v3.27.1 - 2026-09-08

> **Die Bergbau-Seite wird aufgeräumt.** Der Methodenvergleich klappt zu, ein
> Klick weniger führt zum Ziel — und über der Erzsuche stand bis eben der Text
> der Bergungs-Seite.

### Verbessert

- **Der Methodenvergleich auf der Bergbau-Seite klappt zu** und startet
  zugeklappt. Die Empfehlung steht weiterhin oben; die neun Methoden im
  Einzelnen sieht, wer sie sehen will.
- **Wer im Bergbau einen Rohstoff oder Ort auswählt, sieht ihn sofort
  aufgeklappt** — der zweite Klick auf die Kopfzeile entfällt.

### Behoben

- **Über der Bergbau-Seite stand der Text der Bergungs-Seite** — „Vor dir
  treibt ein Wrack…" über der Erzsuche.
- **Der Verweis auf scmdb.net versprach Wahrscheinlichkeiten und einen
  Raffinerie-Vergleich**, die inzwischen auf der Seite selbst stehen.

## v3.27.0 - 2026-09-08

> **Der Bergbau sagt jetzt, wie viel von einem Erz an einem Ort liegt.** Bisher
> stand dort nur, dass es vorkommt — ob jeder zehnte Brocken Titanium ist oder
> jeder hundertste, musste man woanders nachschlagen. Die Angaben stecken in
> denselben Bergbaudaten wie bisher; es wird nichts zusätzlich geladen.

### Neu

- **Konzentration und Stufe an jedem Fundort.** Neben jedem Erz steht, welcher
  Anteil der Brocken dort dieses Erz ist — als Prozentzahl und als Wort von
  „kaum etwas" bis „fast nur das". Die Listen stehen damit nach Ergiebigkeit
  statt alphabetisch: Wer nach Titanium sucht, sieht den besten Ort zuerst.
- **Auswahlfeld „Womit?"** — Schiff, Fahrzeug oder Handabbau. Es filtert die
  ganze Seite auf das, was mit diesem Gerät wirklich abzubauen ist.

### Verbessert

- **Ein Ort zeigt seine Erze nach Gerät getrennt**, jede Abbauart für sich auf
  100 % gerechnet. Mit dem Prospector sieht man nie, was in den Höhlen liegt —
  also stehen die Zahlen auch nicht nebeneinander.
- **Findet ein Gerät an einem Ort nur ein einziges Erz**, steht dort „hier das
  einzige" statt „100 %".

## v3.26.2 - 2026-09-08

> **Die Bestenliste zeigt wieder Handelsware.** Zwei Event-Geschenke standen
> ganz oben und verdrängten alles, womit sich wirklich Geld verdienen lässt.

### Behoben

- **Event-Geschenke stehen nicht mehr in „Was gerade am besten zahlt".** Sie
  tragen zwar einen Preis, sind aber keine Ladung, die man je SCU verkauft.
  Wer den Namen sucht, bekommt seine Ortsliste weiterhin.
- **Ein einzelnes absurdes Ankaufgebot wird verworfen.** Liegt ein Terminal um
  mehr als das Dreifache über allen anderen, ist das ein Datenfehler und kein
  Angebot — gemessen an 114 Waren traf das auf genau zwei zu.

## v3.26.1 - 2026-09-08

> **Kürzere Wege, und sie führen jetzt auch wirklich hin.** Ein Klick auf einen
> Auftrag im Protokoll zeigt seine Baupläne, und der Sprung zu den Zutaten
> funktioniert ab dem ersten Blick.

### Neu

- **Ein Klick auf einen Auftrag im Protokoll zeigt seine Baupläne.** Die
  Bauplan-Liste stellt sich auf diesen Auftrag ein.

### Verbessert

- **Das Rezept öffnet sich beim Sprung gleich aufgeklappt** — vorher war ein
  zusätzlicher Klick nötig.

### Behoben

- **Bauplan-Namen waren direkt nach dem Start nicht anklickbar.** Es ging erst,
  nachdem die Liste ein zweites Mal gezeichnet wurde.
- **Ein zweiter Sprung landete in einer leeren Suche.** Die Herstellungs-Seite
  räumte beim Zeigen auf und warf den gerade gesetzten Namen mit weg.
- **Aufträge ohne Baupläne springen nicht mehr ins Leere.** Bisher wechselte
  die Ansicht trotzdem und meldete erst dort, dass es nichts gibt.


## v3.26.0 - 2026-09-07

> **Kürzere Wege, kürzere Listen.** Ein Klick auf einen Bauplan-Namen zeigt,
> was zum Bauen nötig ist. Und wo vorher hunderte Zeilen im Voraus standen,
> steht jetzt das, wonach gefragt wurde.

### Neu

- **Ein Klick auf den Bauplan-Namen zeigt die Zutaten.** Er führt zur
  Herstellung, den Namen schon eingetragen. Angeregt von Zwaersch.

### Verbessert

- **Das Auftrags-Protokoll zeigt 40 Einträge und lädt auf Klick nach.** Es baut
  sich dadurch dreimal so schnell auf. Vorgeschlagen von Zwaersch.
- **Bergbau: die Ortsliste erscheint erst, wenn gesucht oder ausgewählt wird.**
  Die Rohstoffe stehen weiterhin sofort da.
- **Herstellung: keine 1597 Zeilen mehr im Leerlauf.** Erst tippen oder oben
  auswählen, dann steht da, was gemeint war.
- **„Was bringt am meisten?" und die Kategorien stehen ruhiger da** — der Punkt
  vor Testversion und stabiler Version ist weg, der grüne Rahmen sagt dasselbe.

### Behoben

- **Das Auftrags-Protokoll verschwieg Einträge.** Es zeigte höchstens 200 und
  sagte nicht, dass weitere fehlen.

## v3.25.0 - 2026-09-07

> **Der Bauplan-Fortschritt beantwortet jetzt auch die Frage danach.** Ein Klick
> auf eine Kategorie führt in die Bauplan-Liste, gefiltert auf genau diese
> Kategorie. „Was bringt am meisten?" lässt sich zuklappen, und die Kategorien
> stehen wieder dort, wo sie hingehören.

### Neu

- **Klick auf eine Kategorie zeigt ihre Baupläne.** Aus „Helm 47 / 84" wird auf
  einen Klick die Liste der 84 — mit Haken an dem, was man schon hat.
  Vorgeschlagen von Zwaersch.
- **„Was bringt am meisten?" ist auf- und zuklappbar** und startet zugeklappt.

### Verbessert

- **Seiten, deren Inhalt ins Fenster passt, lassen sich nicht mehr verschieben.**
  Weder mit dem Mausrad noch über die Rollleiste, die dabei ganz verschwindet.

### Behoben

- **Aufgeklappte Kategorien standen am Seitenende** statt unter ihrem eigenen
  Balken — hinter der Auftragsliste, mehrere Bildschirmhöhen tiefer.

## v3.24.3 - 2026-09-07

> **Nur noch die Patches, bei denen es etwas zu sehen gibt.** Von zehn Patches
> ändern acht keinen einzigen Wert — das sind Hotfixes. Sie stehen nicht mehr
> in der Liste, sondern nur noch als Zeile darunter.

### Verbessert

- **Patches ohne Werteänderung werden nicht mehr aufgeführt.** Darunter steht,
  wie viele es waren — weggelassen heißt nicht verschwiegen.

## v3.24.2 - 2026-09-07

> **Die Patch-Liste bleibt handlich.** Sie zeigt fünf Patches und rollt in sich
> selbst — sonst hätte sie mit den Jahren den halben Reiter gefüllt.

### Verbessert

- **Die Patch-Liste ist auf fünf Zeilen begrenzt und rollt in sich.** Die eigene
  Sammlung wächst absichtlich über die zehn Patches hinaus, die die Quelle
  vorhält; bei 30 Patches wären für die Werte selbst nur noch 41 px geblieben.

## v3.24.1 - 2026-09-07

> **Nachschlag zu „Geänderte Spielwerte".** Die Bereichsauswahl bleibt jetzt
> stehen, während du durch die Werte scrollst, und zu jeder Änderung steht
> dabei, um wie viel Prozent es sich verschoben hat.

### Verbessert

- **Die Bereichsauswahl bleibt stehen.** Patch-Liste und Bereichsknöpfe rollen
  nicht mehr mit — wer durch die Werte scrollt, muss zum Wechseln nicht mehr
  nach oben zurück.
- **Beim Öffnen eines Patches ist gleich der größte Bereich gewählt** statt
  „Alle". Über alle Bereiche hinweg standen sonst die alphabetisch ersten
  vorn, und das Interessante war nie zu sehen.
- **Zu den Werten steht jetzt die prozentuale Änderung** — `110 → 120 (+9 %)`.
  Bei sehr kleinen Zahlen ist das die einzige Angabe, die man erfassen kann.
- **Keine Zehnerpotenzen mehr:** statt `1.25e-06` steht dort `0.00000125`.

### Behoben

- **Bereichsknöpfe wurden rechts abgeschnitten** — ab dem achten Knopf ragten
  sie wortlos aus dem Fenster. Betraf alle Knopfreihen im Programm, nicht nur
  diese eine.

## v3.24.0 - 2026-09-07

> **Du siehst jetzt, was ein Spiel-Patch an deinen Schiffen verändert hat.**
> Der neue Reiter „Geänderte Spielwerte" holt sich die Werte-Diffs und zeigt
> Feld für Feld, was vorher dastand und was jetzt gilt — gestiegen grün,
> gefallen rot. Und weil die Quelle nur die letzten zehn Patches aufhebt, bleibt
> alles bei dir liegen: Nach einem Jahr hast du eine Sammlung, die es sonst
> nirgends gibt.

### Neu

- **„Geänderte Spielwerte"** in der Gruppe *Update & Über*: welcher Patch welche
  Werte verändert hat — Schiffe, Waffen, Quantum-Antriebe, Komponenten. Ein
  Druck auf „Nach neuen Patches sehen" holt sie; danach bleiben sie dauerhaft
  bei dir, auch wenn die Quelle sie längst wieder wegwirft.
- Gestiegene Werte stehen **grün**, gefallene **rot**, unveränderte grau. Die
  Farbe zeigt die Richtung, nicht ob es besser wurde — weniger Verbrauch ist
  rot und trotzdem gut für dich.
- Die Werte heißen, wie sie heißen: **Wasserstoff-Tank** statt
  `precomputed.fuel.hydrogenCapacity`. Unbekannte Felder bleiben, wie sie sind.

### Behoben

- Sehr kleine Werte wurden als unverändert angezeigt, obwohl sie sich geändert
  hatten — beim Treibstoffverbrauch betraf das **557 Zeilen**, teils um den
  Faktor fünf.
- Ein Klick auf einen geholten Patch zeigte nichts an.
- Ein Patch, der nur noch nicht geholt war, wurde als „keine Änderungen"
  gemeldet — auch wenn 352 darin steckten.
- In einem eigenen Fenster nahm ein Klick ins Leere den Cursor nicht
  zuverlässig aus dem Eingabefeld.

## v3.23.0 - 2026-09-06

> **Die Seiten sind wieder sofort da.** Steckplätze und Preise werden jetzt
> beim Start im Hintergrund geholt, während du noch das Overlay ansiehst —
> statt erst dann, wenn du eine Seite öffnest.

### Verbessert

- **Vorgeladen wird beim Start, nicht beim ersten Klick.** Gemessen an einem
  eingerichteten Watcher: „Was noch fehlt" **2053 → 12 ms**, „Mein Hangar"
  **1053 → 13 ms**, Wunschliste **9 ms**. Gemeldet von Haldjas.
- „Was ich farmen muss" rechnete die Materialliste **zweimal** — einmal für
  die Anzeige, einmal für die Farben. Jetzt einmal.

### Behoben

- Ein vorgemerkter Bauplan ohne Ladenpreis löste bei jedem Seitenaufbau eine
  Abfrage aus, die nicht gelingen konnte.

## v3.22.2 - 2026-09-06

> **Seiten laden wieder sofort.** Ein vorgemerkter Bauplan löste bei jedem
> Seitenaufbau eine Preisabfrage aus, die gar nicht gelingen konnte — und weil
> nichts zurückkam, wurde sie immer wieder versucht.

### Behoben

- **„Was noch fehlt" blieb leer und lud endlos**, sobald etwas vorgemerkt war.
  Der Merkzettel legte den Bauplannamen als Kennung ab, daraus wurde eine
  ungültige Abfrage. Gemessen: Die Wunschliste brauchte **7,5 Sekunden**, jetzt
  sind es **11 Millisekunden**. Gemeldet von Haldjas.
- Vorhandene Merkzettel reparieren sich beim Öffnen von selbst — es muss nichts
  neu eingetragen werden.
- Eine Kennung mit Leerzeichen wird gar nicht mehr abgefragt, sondern
  protokolliert. Damit fällt so etwas künftig sofort auf, statt still zu
  bremsen.

## v3.22.1 - 2026-09-06

> **Nachbesserung an der Materialanzeige von v3.22.0.** Sie zeigte für denselben
> Rohstoff zwei verschiedene Lagerbestände auf einer Seite — und rechnete oben
> mit Punkt, unten mit Komma.

### Behoben

- **„hast 0,00" beim Bauteil, „hast 3,44" in der Summe darunter** — für
  dasselbe Erz. Beim vorgemerkten Bauplan steht jetzt nur noch, **was er
  braucht**; ob es reicht, sagt die Farbe und die Summe. Eine Seite, eine
  Zahl. Gemeldet von Haldjas.
- Mengen werden überall mit Komma geschrieben, nicht mal so, mal so.

## v3.22.0 - 2026-09-06

> **Beim Vorgemerkten steht jetzt, was du dafür farmen musst.** Bisher stand
> die Materialsumme nur unten auf der Seite — welche Waffe welches Erz braucht,
> war daraus nicht zu erkennen.

### Neu

- **Unter jedem vorgemerkten Bauplan stehen seine Rohstoffe** — mit der
  Stückzahl multipliziert und gegen dein Lager gehalten. Gold heißt „fehlt",
  Grün „reicht". Gemeldet von Haldjas.

### Behoben

- **Vorgemerktes wurde nicht als „selbst herstellen" gerechnet.** Die Seite
  meldete gleichzeitig „kein Bauplan vorliegt" und „Alles da — du kannst
  sofort loslegen", bei leerem Lager. Der Grund: Ein Merkzettel-Eintrag kennt
  nur den Bauplannamen, gesucht wurde aber eine Kennung.
- **Ein Merkposten blieb stehen, obwohl der Bauplan längst da war.** Ausgetragen
  wurde bisher nur beim Fund; jetzt räumt der Watcher bei jedem Start auf.

## v3.21.0 - 2026-09-06

> **Baupläne farmen, ohne den Umweg über ein Schiff.** Bisher führte jede
> Materialliste über die Wunschliste: erst ein Schiff eintragen, dann
> Steckplätze belegen. Für einen Helm, eine Rüstung oder eine FPS-Waffe gab es
> diesen Weg gar nicht — obwohl das genauso Baupläne mit Rohstoffbedarf sind.

### Neu

- **»Zum Farmen vormerken«** steht jetzt direkt beim Rezept in der Herstellung.
  Ein Klick, und der Bauplan landet mit seinem Material unter »Was ich farmen
  muss« — mit der Stückzahl, die daneben steht. Auch für Rüstung und
  FPS-Waffen. Vorgeschlagen von Haldjas.
- Das Vorgemerkte steht oben auf »Was ich farmen muss«, mit Stückzahl und einem
  Knopf zum Streichen. Ist nichts vorgemerkt, sagt die Seite, wo der Knopf
  sitzt.

### Behoben

- **Gelbe Warndreiecke standen an jeder Achse**, seit der Watcher denselben
  Stick unter altem und neuem Namen auseinanderhält: Der gültige Eintrag wurde
  gegen den wirkungslosen Alteintrag gehalten, und das ergab einen Widerspruch,
  der keiner war. Verglichen wird jetzt nur noch, was auch gilt.

## v3.20.0 - 2026-09-06

> **Dein Datenordner kann nicht mehr lautlos verlorengehen.** Er hing bisher an
> einer einzigen unscheinbaren Datei unter Dokumente. Wer die beim Aufräumen
> mit wegwarf, bekam beim nächsten Start einen leeren Bestand — ohne jeden
> Hinweis, dass die Daten noch da sind.

### Neu

- **Der Ordner wird an zwei Stellen gemerkt.** Die zweite liegt dort, wo
  niemand mit dem Dateimanager aufräumt. Fehlt eine, wird sie aus der anderen
  wiederhergestellt — beide heilen einander.
- **Weniger Baupläne als je zuvor? Dann steht das jetzt da**, ganz oben bei
  „Bauplan-Fortschritt", samt dem Ordner, in dem sie zuletzt lagen, und dem,
  der gerade gelesen wird. Baupläne verschwinden nicht von selbst — wenn die
  Zahl fällt, stimmt etwas mit dem Ort nicht, und man soll es sofort sehen.
  Ein bewusstes Zurücksetzen löst die Meldung nicht aus.

### Behoben

- **Ein Stick mit zwei Namen ergab zwei Reiter.** Nach dem Wechsel von Windows
  zu Linux nennt das Spiel dieselben Geräte anders (`L-VPC Stick` statt
  `LEFT VPC Stick`) — beide standen mit derselben Kennung nebeneinander, mit
  verschiedenen Werten darin. Wer etwas einstellte, traf womöglich den toten
  Eintrag. Jetzt zählt der Name, den das Spiel gerade führt; der andere landet
  bei den wirkungslosen Alteinträgen.

## v3.19.3 - 2026-09-06

> **Der Watcher las unter Linux die falsche Belegungsdatei.** Er zeigte
> Empfindlichkeiten und Totzonen, die im Spiel gar nicht eingestellt waren —
> und weil in der alten Datei die Sticks anders durchnummeriert sind, dazu die
> Werte des falschen Geräts.

### Behoben

- **Es kann mehrere `actionmaps.xml` geben, und der Watcher nahm die falsche.**
  Unter Windows sind die Ordner `USER` und `user` derselbe; unter Linux sind es
  zwei getrennte. Wer aus einer Windows-Installation herüberzieht, hat danach
  beide — mit verschiedenen Inhalten. Der Watcher nahm stur `USER` zuerst,
  unabhängig vom Alter. Jetzt gewinnt die **zuletzt geänderte**: die, mit der
  das Spiel wirklich arbeitet.
- Betroffen war alles, was aus dieser Datei kommt: Empfindlichkeit, Totzone,
  Sättigung, die Gerätenummern und was auf welcher Achse liegt.

### Neu

- **Liegen mehrere Belegungsdateien nebeneinander, steht das jetzt auf
  „Achsen & Kurven"** — mit vollem Pfad und Änderungsdatum, und welche davon
  gelesen wird. Vorher passierte das lautlos.

## v3.19.2 - 2026-09-06

> **Die Kurve zeigte eine Empfindlichkeit, die es auf dieser Achse gar nicht
> gab.** Auf einer Achse ohne Flugfunktion stand trotzdem eine deutlich
> gebogene Kurve — und direkt darunter der Satz, dass dort keine Funktion
> liegt. Beides auf einer Seite, über dieselbe Achse.

### Behoben

- **Die Kurve nahm die Empfindlichkeit des ganzen Geräts.** Standen die anderen
  Achsen deines Sticks auf 2, wurde die 2 auch dort gezeichnet, wo überhaupt
  nichts belegt ist. Jetzt zählt nur, was wirklich auf **dieser** Achse liegt:
  ohne Funktion eine gerade Linie, mit Funktion der echte Wert.
- Liegen mehrere Funktionen auf einer Achse und sind sich ihre Werte nicht
  einig, bleibt die Linie gerade — statt einen davon zu raten.

## v3.19.1 - 2026-09-06

> **Echtgeld-Schiffe lassen sich jetzt auch von Hand eintragen.** Wer die
> Browser-Erweiterung nicht nutzen will, bekam bisher für jedes Schiff „im
> Spiel gekauft" — ohne Wahl und ohne LTI, obwohl genau das beim Claimen
> zählt.

### Neu

- **Beim Eintragen von Hand wählst du die Herkunft**: im Spiel gekauft oder mit
  Echtgeld. Bei Echtgeld kommt die Frage nach **LTI** dazu — sie entscheidet,
  ob dein Schiff nach einem Claim mit der Ausstattung zurückkommt.

### Behoben

- **„geändert" wurde in der Steuerungsliste abgeschnitten** — der lange
  Aktionsname daneben schob es aus dem Fenster.
- Die Prüfung, die die Anleitungsbilder zählt, verlangte eine feste Zahl und
  wurde rot, sobald eine Seite dazukam. Sie prüft jetzt, ob zu jeder Seite ein
  Bild vorliegt.

## v3.19.0 - 2026-09-06

> **Dein Hangar kommt ins Werkzeug.** Trag deine Schiffe ein, und der Watcher
> beantwortet die Frage, die auf jeden neuen Bauplan folgt: Passt das Teil
> überhaupt in eines meiner Schiffe? Dazu planst du je Steckplatz, was
> hineinsoll, siehst was es kostet — gekauft oder selbst gebaut —, was du dafür
> noch farmen musst, und ob sich das Zerlegen eines Wracks überhaupt lohnt.

### Neu

- **Mein Hangar** — eigene Gruppe „Schiffe". Import aus dem Pledge-Store über
  die Erweiterung *Hangar XPLORer* oder von Hand; jedes Schiff trägt seine
  Herkunft (Echtgeld oder im Spiel gekauft).
- **Passt in dein Schiff** — zu jedem Bauplan steht in der Herstellung, in
  welche deiner Schiffe das Teil passt und in wie viele Steckplätze.
- **Ausstattung planen** — je Steckplatz festlegen, was dort sitzen soll, mit
  Güte und Klasse an jedem Teil („A · Militär · nur über Bauplan"). Auch
  militärische Teile stehen zur Wahl: nicht kaufbar, aber herstellbar.
- **Wunschliste** — Schiffe, die du dir vornimmst, mit Kaufpreis und Ort. Die
  Ausstattung lässt sich planen, bevor du das Schiff besitzt.
- **Was noch fehlt** — die Rechnung über alle Schiffe: jede Position mit Schiff
  und Steckplatz, kaufen oder selbst bauen je Posten, Summe und Einkaufsroute.
  Was du eingebaut hast, hakst du ab.
- **Was ich farmen muss** — dein Rohstofflager gegen alles gerechnet, was du
  selbst bauen willst. Erz mit zu geringer Güte wird genannt, nicht
  verschwiegen.
- **Was steckt drin?** — was ein Wrack ab Werk an Bord hat und was es im Laden
  wert ist.
- **Lohnt das Zerlegen?** — was der Fabricator zurückgibt. Sechs Rohstoffe
  kommen nie wieder; bei den meisten Teilen ist mindestens einer davon dabei.
- **Fertig gefittete Schiffe sind markiert** — mit dem Hinweis, dass ein neu
  geclaimtes Schiff in der Werksausstattung zurückkommt und ohne passende
  Versicherung alles Eingebaute weg ist.
- **Geräte-Hub** auf der Steuerungsseite: welches Gerät welche Nummer im Spiel
  hat, mit laufender Überwachung.
- **Blickwinkel** — Bildschirm ausmessen und den Sitzabstand bewerten.
- Ein Klick ins Leere nimmt den Cursor aus dem Eingabefeld.

### Verbessert

- **Der Ablage-Ordner nimmt beim Umstellen die Daten mit** — geprüft kopiert,
  der alte Ordner bleibt liegen.
- Die Achsen-Tabelle zeigt, welche Flugfunktion auf welcher Achse liegt — nur
  dort gibt es eine Empfindlichkeit einzustellen.
- Die Empfindlichkeit lässt sich einstellen, ohne dass die Regler zu zwei
  Balken zusammengequetscht werden.
- Gleiche Steckplätze stehen in einer Zeile: aus 46 Zeilen bei einer Cutlass
  Black werden 18.

### Behoben

- **Fenster öffneten sich irgendwo** — auf mehreren Bildschirmen auch außerhalb
  des sichtbaren Bereichs, was das Programm unbedienbar machte. Alle Fenster
  setzen sich jetzt mittig über das Hauptfenster.
- **Das Auftrags-Protokoll blockierte beim ersten Aufbau neun Sekunden** — es
  liest die Logs jetzt im Hintergrund.
- Die Wunschliste wurde beim Speichern gelöscht, sobald an einem Schiff etwas
  geändert wurde.
- Meldungen erscheinen im Programmstil statt als Systemfenster in der Sprache
  des Betriebssystems.
- Mengen unter zehn werden auf zwei Stellen genau angezeigt.
- Zwei gleichzeitige Schreibvorgänge auf dieselbe Ablage stören sich nicht mehr.

### Dank

Für Vorschläge und Rückmeldungen: **Zwaersch (KRT)** für die Bergungs-Idee, die
Wunschliste und die Korrektur an „unbrauchbar", **Bushwick4712** für den Hinweis
auf das nicht nachgeführte Auftrags-Protokoll.

## v3.19.0-rc24 - 2026-09-06

> **Kleine Mengen standen falsch da.** Aus 0,64 wurde „0,6", aus 0,32 ein
> „0,3" — bei Rohstoffmengen, die fast alle unter eins liegen, ist das keine
> Rundung mehr, sondern eine andere Zahl.

### Behoben

- **Mengen unter zehn werden auf zwei Stellen genau angezeigt.** Betrifft den
  Zerlege-Rechner und die Farmliste.
- „1 Rohstoffe bekommst du nicht zurück" heißt jetzt „Riccite bekommst du
  nicht zurück."

## v3.19.0-rc23 - 2026-09-06

> **Lohnt sich das Zerlegen?** Ein neuer Reiter unter Bergung sagt dir vor dem
> Ausbauen, welche Rohstoffe der Fabricator zurückgibt — und welche dabei
> ersatzlos verschwinden. Das ist der Unterschied zwischen einem lohnenden
> Wrack und einem umsonst geschleppten Bauteil.

### Neu

- **„Lohnt das Zerlegen?"** unter Bergung: Teil aussuchen, und es steht da,
  was drinsteckt und was du zurückbekommst.
- **⚠ Sechs Rohstoffe kommen nie zurück** — darunter Quantainium und Stileron.
  Bei den meisten Teilen ist mindestens einer davon dabei; wer nur wegen des
  Quantainiums zerlegt, hat umsonst geschleppt. Die Seite sagt es an jedem
  Rohstoff einzeln.
- Ausbeute und Dauer kommen aus den Spieldaten, nicht aus dem Programm —
  ändert CIG sie mit einem Patch, ändert sich die Auskunft mit.

## v3.19.0-rc22 - 2026-09-06

> **Ein Fehler hat die Wunschliste gelöscht.** Sobald du an irgendeinem Schiff
> eine Komponente eingetragen hast, war sie weg — die Datei wurde nur zur
> Hälfte geschrieben. Behoben, und eine Prüfung wacht darüber.

### Behoben

- **⚠ Die Wunschliste verschwand**, sobald an einem Schiff etwas geändert
  wurde. In der Datei stehen zwei Listen, geschrieben wurde nur eine — die
  andere war damit gelöscht. Änderungen an einem Wunschschiff gingen aus
  demselben Grund verloren.
- **Die Seite „Was noch fehlt" brach mit einem Fehler ab**, sobald ein
  Wunschschiff dabei war: Die Einkaufsroute erwartete einen Steckplatz, den
  ein ganzes Schiff nicht hat.
- **Drei Sicherheitsabfragen lösten einen Fehler aus** statt zu fragen.
- **Eingebautes steht nicht mehr in den Listen.** Weder im Warenkorb unter dem
  Schiff noch unter „Was noch fehlt" — beide zeigen, was noch zu tun ist. Die
  Zahl der erledigten Posten steht darunter, im Warenkorb holt ein Klick sie
  zurück.
- Aus „1 Positionen aus 1 Schiffen" wird „Eine Position an 1 Schiff".

## v3.19.0-rc21 - 2026-09-06

> **Fenster gehen jetzt dort auf, wo du hinsiehst.** Alle Fenster des Programms
> setzen sich mittig über das Hauptfenster — vorher entschied das der
> Fenstermanager, und auf mehreren Bildschirmen ging das schief. Dazu klappt
> der Warenkorb weg, was schon eingebaut ist.

### Neu

- **Ein Klick ins Leere nimmt den Cursor aus dem Eingabefeld** — wie überall
  sonst auch.

### Verbessert

- **Eingebautes verschwindet aus dem Warenkorb.** Eine Zeile nennt die Zahl,
  ein Klick holt es zurück. Ein Korb zeigt, was noch hineingehört.

### Behoben

- **Sechs Fenster hatten keine Position**, nur eine Größe: Belegung,
  Assistent, Bestand, Einstellungen, Blickwinkel und Versionen. Sie gehen
  jetzt mittig über dem Hauptfenster auf.

## v3.19.0-rc20 - 2026-09-06

> **Ein Dialog konnte das Programm unbedienbar machen.** Er erschien außerhalb
> der Bildschirme, hielt als modales Fenster alles fest — und weil man ihn
> nicht sah, wirkte es, als sei die Bedienung kaputt. Alle 46 solcher Fenster
> sind ersetzt.

### Behoben

- **Fenster außerhalb des Bildschirms.** Beim Speichern der Joystick-Belegung
  öffnete sich ein System-Fenster irgendwo am Rand, an das man nicht herankam.
  Das Programm ließ sich danach nicht einmal mehr beenden.
- **Die Gruppen der Seitenleiste ließen sich nicht auf- und zuklappen** — es
  war derselbe unsichtbare Dialog, der die Oberfläche festhielt.
- **Meldungen erscheinen jetzt im Programmstil**, mittig über dem Fenster und
  in der eingestellten Sprache statt der des Systems.
- **Abgehaktes fällt überall heraus**: aus der Zählung „noch zu besorgen", aus
  der Warenkorb-Überschrift, aus der Summe und aus der Farmliste. Was gebaut
  und eingebaut ist, braucht kein Material mehr.

## v3.19.0-rc19 - 2026-09-06

> **Ein Kristall für die Farmliste.** Der neue Werkstatt-Reiter hatte noch kein
> eigenes Bild und zeigte deshalb nur ein Ersatzzeichen.

### Verbessert

- **„Was ich farmen muss" hat jetzt ein Symbol** — ein Kristall, passend zum
  Erz, um das es dort geht.

## v3.19.0-rc18 - 2026-09-06

> **Abhaken, was erledigt ist — und sehen, was noch im Boden liegt.** Das
> Werkzeug kann nicht wissen, ob ein gekauftes Teil schon im Schiff steckt;
> jetzt hakst du es ab, und die Summe schrumpft mit. Dazu eine neue Seite in
> der Werkstatt, die dein Lager gegen alles rechnet, was du selbst bauen
> willst.

### Neu

- **Posten abhaken.** Was du gekauft oder gebaut und eingebaut hast, hakst du
  ab — es bleibt in der Liste stehen, zählt aber nicht mehr zur Summe. Ein
  Haken für beide Wege.
- **„Was ich farmen muss"** in der Werkstatt: alle Rohstoffe, die dir für deine
  geplanten Bauteile fehlen, über alle Posten zusammengerechnet. Erz mit zu
  geringer Güte wird genannt statt verschwiegen.
- **Fertig gefittete Schiffe sind markiert** — mit dem Hinweis, dass ein
  neu geclaimtes Schiff in der Werksausstattung zurückkommt und ohne die
  passende Versicherung alles Eingebaute weg ist.
- **In der Schiffszeile steht, wie viel noch offen ist** — ohne die
  Ausstattung aufzuklappen.
- **Militärische Teile stehen jetzt in der Auswahl.** Sie sind nicht kaufbar,
  nur herstellbar — bisher fehlten sie deshalb ganz. Bei einem Quantenantrieb
  der Größe 2 kommen zwei dazu.
- **Güte und Klasse an jedem Teil**, in der Auswahlliste und am Steckplatz:
  „A · Militär · nur über Bauplan". Wo die Klasse unbekannt ist, wird sie
  weggelassen und nicht geraten.

### Verbessert

- **Der Reiter heißt „Was noch fehlt"** statt „Einkaufsliste" — er führt beide
  Wege, kaufen und selbst herstellen.
- Die Teileauswahl lässt sich auch nach Güte und Klasse durchsuchen: „stealth"
  findet die Tarn-Komponenten.

### Behoben

- **Der Knopf „Kaufen" war unerreichbar**, sobald der Ladenname lang war — der
  Preistext hat ihn aus dem Fenster geschoben. Wer einmal auf „Selbst
  herstellen" gewechselt hatte, kam nicht zurück.
- Der Verkaufsort stand doppelt in der Preiszeile.
- **Die Güte stand bei zwei von drei Teilen als Zahl** statt als Buchstabe.
- Ein Wunschschiff bekam seine Steckplätze erst nach einem Neustart.

## v3.19.0-rc17 - 2026-09-06

> **Der Hub sagt jetzt, was zu tun ist.** Ein Stick mit neuer Kennung sieht
> aus wie zwei Probleme und ist eines — das Werkzeug erkennt das und bietet
> den einen Handgriff an, der es behebt. Und wenn es nicht eindeutig ist,
> rät es nicht, sondern sagt bei jedem Gerät einzeln, was ihm fehlt.

### Neu

- **Einkaufsliste als eigener Reiter.** Was für den ganzen Hangar zu besorgen
  ist, an einem Ort.
- **Zuordnungs-Assistent.** Der Geräte-Hub sagt jetzt nicht nur, was los ist,
  sondern was zu tun ist. Der häufigste Fall sieht nach zwei Problemen aus und
  ist eines: Ein Stick mit neuer Kennung steht zweimal da — einmal als
  fehlend, einmal als unbekannt. Ein Knopf hängt die Belegung um, ohne eine
  einzige Belegungszeile anzufassen.
- **Geraten wird dabei nicht.** Der Vorschlag zum Umhängen entsteht nur, wenn
  genau ein Gerät fehlt und genau eines neu dasteht. Bei mehreren wäre die
  Zuordnung Ratearbeit — und ein falsch geratener Ersatz vertauscht zwei
  Sticks, was man erst im Gefecht merkt. Dann steht bei jedem Gerät einzeln,
  was ihm fehlt.

### Behoben

- **Ein fehlendes Symbol riss das ganze Fenster mit.** Fehlt eine Bilddatei,
  fällt der betroffene Knopf jetzt auf Text zurück, statt den Aufbau
  abzubrechen.
- **Wunschschiffe bekommen ihre Steckplätze auch nach dem Eintragen** — bisher
  blieben sie leer, bis man das Fenster neu öffnete.

## v3.19.0-rc16 - 2026-09-06

> **Welcher Stick ist eigentlich js1?** Über einen Joystick gibt es im Rechner
> drei Aussagen — was das System sieht, was das Spiel zuletzt sah, und was in
> der Belegung steht. Ihre Nummern stimmen nicht überein: Derselbe Stick kann
> am System `js0` sein und im Spiel `js2`. Genau daran scheitern die meisten
> Anleitungen. Oben auf der Steuerungsseite steht jetzt beides nebeneinander,
> und wenn du einen Stick absteckst, merkt es das Werkzeug von selbst.

### Neu

- **Geräte-Hub.** Alle Eingabegeräte an einem Ort: die Nummer, die Star
  Citizen benutzt, der Name, unter dem das System das Gerät führt, und der
  Zustand. Vier Fälle, jeder mit einem Satz, der sagt was los ist — bereit,
  ohne Nummer in der Belegung, nicht angesteckt, oder dem Spiel noch nie
  begegnet.
- **Laufende Überwachung.** Wird ein Gerät ab- oder angesteckt, steht es
  binnen Sekunden da. Ohne Systemdienst und ohne Zusatzpaket: Die Geräteliste
  wird gelesen und mit der vorigen verglichen, auf Windows und Linux gleich.
- **Die Wunschliste ist ein eigener Reiter** unter „Schiffe". Sie stand vorher
  unten auf der Hangar-Seite und war hinter vierzig Schiffen nicht zu finden.
- **Güte und Klasse an der Teileauswahl.** Man baut ein Schiff auf einen Zweck
  hin — Tarnung, Kampf, Bergbau. Eine reine Namensliste sagt darüber nichts,
  und die Namen kennt kaum jemand auswendig. Jetzt steht an jedem Teil und an
  jedem Steckplatz, worum es sich handelt.
- **Einkaufsliste über alle Schiffe.** Was für den ganzen Hangar zusammen zu
  besorgen ist, statt Schiff für Schiff.

### Verbessert

- **Die Empfindlichkeit lässt sich jetzt wirklich einstellen.** Die Regler
  waren zwischen Beschriftung, eigenem Speichern-Knopf und Zahl so
  zusammengequetscht, dass zwei kurze Balken übrig blieben, die niemand als
  Regler erkennt. Sie laufen jetzt über dieselbe Breite und denselben
  Speichern-Knopf wie Totzone und Sättigung.

### Behoben

- **Der Kaufpreis im Warenkorb wurde nie nachgeschlagen** — „wird
  nachgeschlagen …" stand für immer da, und die Summe blieb bei 0 aUEC.
- **Zurück auf „Kaufen" ging nicht.** Der Knopf erschien nur bei bekanntem
  Preis; wer einmal auf „Selbst herstellen" gewechselt hatte, saß fest.
- **„Neu"-Marken nachgetragen** bei Hangar, Wunschliste und Bergung — bei
  allen dreien fehlten sie.

## v3.19.0-rc15 - 2026-09-06

> **Zwei Sticks, eine Einstellung.** „Achsen & Kurven" kann jetzt alles, was
> die Feinabstimmung braucht: Totzone, Sättigung und Empfindlichkeit an
> Reglern, mit der Kurve daneben, die sofort zeigt, was passiert. Ein Knopf
> überträgt alles auf den zweiten Stick, ein anderer tauscht die Belegungen
> über Kreuz, wenn sie nach einem Neustart auf der falschen Hand sitzen. Und
> ganze Einrichtungen lassen sich unter einem Namen sichern — „mit Pedalen"
> und „ohne Pedale" sind zwei Klicks auseinander.

### Neu

- **Belegungen zweier Sticks tauschen.** Sitzt nach einem Neustart die ganze
  Belegung auf der falschen Hand, tauscht ein Knopf, welcher Stick welche
  Nummer hat. Keine einzige Belegungszeile wird dabei angefasst, und Totzone
  und Sättigung bleiben beim jeweiligen Gerät.
- **Gerätesätze.** Eine ganze Einrichtung unter einem Namen — etwa „mit
  Pedalen" und „ohne Pedale". Gespeichert werden Totzone, Sättigung und
  Empfindlichkeit; fehlt beim Anwenden ein Gerät, wird es übersprungen und
  gesagt, welches.

- **Alte Geräte-Einträge entfernen.** Star Citizen legt bei jeder neuen
  Gerätekennung einen weiteren Eintrag an und räumt nie auf — für einen
  einzigen Stick standen so drei Stück in der Datei. Weil sie sich
  widersprechen, wurde man den Hinweis „alte Einstellungen, die nichts mehr
  tun" nie los: Übernahm man den einen, wich der nächste ab. Ein Knopf räumt
  jetzt alles weg, was zu keinem angeschlossenen Gerät mehr gehört.

- **Empfindlichkeit einstellen.** Die Mitte der Kurve — über 1 wird das Zielen
  feiner, unter 1 direkter. Auf einer Stickachse liegen oft mehrere Funktionen
  (auf der Y-Achse etwa Nicken **und** Schub hoch/runter), jede mit eigenem
  Wert; jede bekommt deshalb ihren eigenen Regler.

### Verbessert

- **„Achsen & Kurven" liegt unter „Für Fortgeschrittene".** Die Seite schreibt
  in die Datei, an der die komplette Steuerung hängt — wer nicht weiß, was
  Sättigung ist, macht sich damit den Stick unbrauchbar. „Blickwinkel" bleibt
  offen: Es schreibt nichts, es rechnet nur.
- **Der Hinweis auf alten Altbestand steht unten und ist zugeklappt.** Vorher
  stand er in Gold ganz oben und las sich wie ein Fehler, den man wegklicken
  muss — mit der Folge, dass man reihum draufdrückt und sich funktionierende
  Werte mit alten, widersprüchlichen überschreibt. Jetzt steht als Erstes da,
  dass nichts zu tun ist.
- **Die Sicherung nimmt auch die Spieleinstellungen mit.** In `attributes.xml`
  steht der Blickwinkel und die Grafik; bisher wäre nach einem Zurückholen
  zwar die Steuerung dagewesen, der eingestellte Blickwinkel aber weg.
- **Die Anleitung zeigt, was die drei Werte bewirken** — vier Kurven
  nebeneinander, in beiden Sprachen.
- **Der Hinweis auf alte Einstellungen erklärt sich selbst.** Vorher stand
  dort nur, die Einstellung hänge „an der alten Kennung des Geräts" — richtig,
  aber unverständlich. Jetzt steht da, was das für den Spieler bedeutet und
  was der Knopf daneben tut.

### Behoben

- **Eingestellte Werte kamen anders in der Datei an.** Der Regler zog jeden
  Wert auf sein Raster, schon beim Öffnen der Seite — dadurch stand dort
  sofort „Ungespeicherte Änderung", und beim Speichern landeten Werte in der
  Belegungsdatei, die niemand eingestellt hatte.
- **Die Dialoge auf „Achsen & Kurven" und „Blickwinkel" sahen aus wie vom
  Betriebssystem** — weißer Kasten mit grauen Knöpfen mitten im dunklen
  Fenster, und sie gingen unten statt in der Fenstermitte auf.
- **Knöpfe mit langen Gerätenamen wurden abgeschnitten.** Sie brechen jetzt
  um, statt aus dem Fenster zu laufen.
- **Die Seite sprang beim Anklicken einer Achse nach oben.** Die Rollstelle
  bleibt jetzt stehen.
- **„Totzone: war 0.1 → jetzt 0.1"** stand im Befund, wo es gar keinen
  Unterschied gab: Zwei Werte, die sich um weniger als ein Tausendstel
  unterscheiden, sehen in der Anzeige gleich aus und gelten jetzt auch als
  gleich.
- **Die Knöpfe zum Übertragen und Tauschen sagen jetzt, was sie tun.**

## v3.19.0-rc15 - 2026-09-06

> **Ausgewählte Teile landen jetzt wirklich im Steckplatz** — und auch ein
> Schiff auf der Wunschliste lässt sich schon ausstatten. Gerade da ist die
> Planung am meisten wert: vor dem Kauf, solange die Summe noch eine
> Entscheidung ist.

### Neu

- **Wunschschiffe lassen sich ausstatten.** Der Block „Ausstattung & Warenkorb"
  steht jetzt auch unter jedem Schiff auf der Wunschliste — wer sich ein Schiff
  vornimmt, kann gleich planen, was hineinsoll, und sieht Kaufpreis und
  Teilekosten zusammen. Was dort geplant wird, bleibt Planung: Ein Wunschschiff
  taucht nirgends bei „passt in dein Schiff" auf.

### Behoben

- **Ein angeklicktes Teil wurde nicht eingesetzt.** Die Auswahl klappte auf, der
  Klick tat aber nichts — ohne Meldung, ohne Fehler.

## v3.19.0-rc14 - 2026-09-06

> **Man sieht jetzt, dass die Steckplätze anklickbar sind.** Sie waren es
> vorher auch — nur sagte es niemand.

### Verbessert

- **Aufklapp-Pfeil an jedem Steckplatz.** Ein Klick auf die Zeile öffnet die
  Teileauswahl; erkennbar war das bisher nur am Mauszeiger, wenn man zufällig
  darüberfuhr. Überall sonst im Programm steht an solchen Zeilen ein Pfeil.

## v3.19.0-rc13 - 2026-09-06

> **Die Ausstattungsliste passt wieder auf einen Bildschirm.** Sechzehn
> identische Raketenplätze untereinander waren keine Liste, sondern eine Wand.

### Verbessert

- **Gleiche Steckplätze stehen in einer Zeile**, mit Anzahl davor: aus 46
  Zeilen bei einer Cutlass Black werden 18. Was du dort auswählst, gilt für
  alle Plätze der Zeile — bei „16 x Missile S2" meinst du alle sechzehn.
- ⚠ Belegst du einen einzelnen Platz anders, löst er sich aus der Gruppe und
  steht für sich. Sonst verschwände deine Änderung hinter einem „16 x".

## v3.19.0-rc12 - 2026-09-06

> **Eine Wunschliste für Schiffe, die du dir noch vornimmst.** Trag ein, was du
> dir erspielen oder kaufen willst — daneben steht, was es kostet und wo es das
> gibt.

### Neu

- **Wunschliste** unter „Mein Hangar". Schiffe und Fahrzeuge, die du haben
  möchtest, mit Kaufpreis und Ort, dazu der Mietpreis, falls es einen gibt. Was
  im Spiel gar nicht käuflich ist, sagt das auch. Vorschlag von Zwaersch (KRT).
- ⚠ Was schon in deinem Hangar steht, kommt nicht auf die Wunschliste — und die
  Wunschliste taucht nirgends bei „passt in dein Schiff" auf. Ein Wunsch ist
  kein Besitz.

### Verbessert

- **„Ausstattung" statt „Auslegung".** Das zweite war die wörtliche Übersetzung
  von „loadout" und klang nach etwas, das ein Ingenieur berechnet.

## v3.19.0-rc11 - 2026-09-06

> **Der Windows-Bau lief nicht mehr durch.** Ein einzelnes Sonderzeichen in
> einer Prüfmeldung hat gereicht — auf Linux fällt so etwas nie auf, weil dort
> jedes Zeichen ausgegeben werden kann.

### Behoben

- **Der Selbsttest zählt Reiter nicht mehr von Hand.** Eine notierte Zahl
  musste bei jedem neuen Bereich nachgepflegt werden und schlug an, obwohl
  nichts kaputt war. Jetzt wird verglichen, was der Sprachwechsel wirklich
  prüfen soll: dass danach kein Reiter fehlt.
- **Der Bau lief unter Windows nicht durch.** Ein Pfeilzeichen in einem
  Prüftext ließ den Selbsttest dort mit einer Ausnahme abbrechen — die
  Windows-Konsole kann es nicht ausgeben, unter Linux fällt das nie auf. Eine
  neue Prüfung fängt das künftig ab.

## v3.19.0-rc10 - 2026-09-06

> **Sag dem Werkzeug, wie dein Schiff aussehen soll — es sagt dir, was dir
> dafür fehlt.** Unter „Mein Hangar" lässt sich jetzt für jeden Steckplatz
> festlegen, was dort sitzen soll. Alles, was nicht ab Werk verbaut ist, landet
> in einem Warenkorb — und dort steht bei jedem Posten **beides**: was er im
> Laden kostet und was er dich an Material kostet, wenn du ihn selbst baust.
> Was davon du nimmst, entscheidest du.

### Verbessert

- **Der Rückfrage-Dialog sieht aus wie das Programm.** „Gemerkte Wracks
  verwerfen" öffnete den Dialog des Betriebssystems — weißer Kasten mit
  englischen Knöpfen mitten in einem deutschen, dunklen Fenster.
- **„Eingabe leeren" in der Bergung.** Ein Suchfeld, das man nur mit der
  Rücktaste leerbekommt, ist bei „Anvil F7C-M Super Hornet Mk II" eine
  Zumutung.
- **„Unbrauchbar" statt „Brikett".** Die erste Fassung übersetzte das
  englische Wort zu wörtlich. Gemeldet von Zwaersch (KRT).

### Neu

- **Achsen & Kurven.** Ein neuer Bereich zeigt, wie scharf jede Stick-Achse
  reagiert: Totzone und Sättigung als Kurve, umschaltbar zwischen Quadrant
  und Vollansicht, dazu eine große Ansicht in eigenem Fenster.
- **Einstellungen, die nichts mehr tun, werden gefunden.** Star Citizen hängt
  Totzone und Sättigung an die Kennung des Geräts. Bekommt ein Stick eine
  neue — anderer USB-Anschluss, neue Firmware —, legt das Spiel ihn als neues
  Gerät an, und die alten Werte bleiben wirkungslos in der Datei stehen. Im
  Spiel ist das nirgends zu sehen. Der Bereich zeigt sie und holt sie auf
  Knopfdruck zurück.
- **Zwei Sticks gleich einstellen.** Ein Knopf überträgt Totzone und
  Sättigung aller gemeinsamen Achsen auf das andere Gerät — wer HOSAS fliegt,
  tippt sonst ein Dutzend Mal dieselbe Zahl.
- **Blickwinkel.** Es gibt genau einen Blickwinkel, bei dem das Bild so groß
  erscheint wie das Gezeigte in Wirklichkeit wäre — dann stimmen Größen und
  Entfernungen. Der neue Bereich rechnet ihn aus und sagt dazu, wo du dafür
  sitzen müsstest.
- **Bildschirm mit einer Bankkarte ausmessen.** Ein Vollbildfenster zeigt ein
  Rechteck, das auf die Größe der Karte gezogen wird — jede Bankkarte misst
  85,60 × 53,98 mm. Genauer als jede Geräteabfrage, und bei mehreren
  Bildschirmen die einzige Angabe, die überhaupt stimmt.
- **Optimalpunkt und Ampel.** Neben dem eingestellten Wert aus dem Spiel steht,
  wie weit man dafür sitzen müsste — und ob der eigene Sitzabstand dazu passt.
- **Auslegung speichern.** Für jedes Schiff im Hangar lässt sich Platz für
  Platz festlegen, welches Teil dort sitzen soll. Daneben steht immer, was ab
  Werk drin ist.
- **Warenkorb.** Alles, was von der Werksausstattung abweicht, steht als Liste
  darunter — mit Summe.
- **Kaufen oder selbst herstellen, je Posten.** Beide Kosten stehen
  nebeneinander: Ladenpreis mit Ort, daneben Materialkosten und Bauzeit. Für
  Teile ohne Bauplan steht dort „nur kaufbar". Braucht ein Rezept einen
  Rohstoff, den kein Laden führt, wird das gesagt — die Materialkosten sind
  dann eine Untergrenze, keine Endsumme.
- **Einkaufsroute.** Für alles Gekaufte eine Route mit möglichst wenigen
  Stopps, nach Orten gruppiert. Zwei Läden an derselben Station sind ein Stopp.

## v3.19.0-rc9 - 2026-09-06

> **Alle 265 Schiffe einzeln durchgeprüft.** 225 finden ihre Bestückungsdaten,
> 35 sind Konzepte — übrig bleiben fünf, die es in der Quelle schlicht nicht
> gibt.

### Verbessert

- **Hammerhead, Idris-P und San tok.Yāi werden jetzt gefunden.** Ihre Namen
  weichen in der Quelle so weit ab, dass keine Regel sie erwischt — sie stehen
  deshalb in einer kurzen, sichtbaren Zuordnungsliste. Dasselbe Vorgehen wie
  bei den Bauplan-Korrekturen.
- **Namen mit Akzenten werden richtig gelesen.** Aus „San tok.Yāi" wurde beim
  Vergleich `santokyi` — das `ā` fiel heraus, und der Name passte zu nichts
  mehr.
- **„RSI Ursa" landet beim Rover.** Ohne Zusatz ist die Grundausführung
  gemeint; vorher standen drei gleichwertige Kandidaten da und es wurde
  keiner gewählt.

## v3.19.0-rc8 - 2026-09-06

> **Die Schiffserkennung ist durchgezählt.** Von 265 Schiffen finden jetzt
> **220** ihre Bestückungsdaten; 35 der übrigen sind Konzepte, die es im Spiel
> nicht gibt. Und die Bergung hat einen Knopf zum Verwerfen bekommen.

### Neu

- **„Gemerkte Wracks verwerfen"** in der Bergung. Nachgeschlagene Schiffe
  werden gemerkt, damit sie beim nächsten Mal sofort dastehen — jetzt lassen
  sie sich auch wieder loswerden, ohne eine Datei von Hand zu löschen.

### Verbessert

- **Zusammengezogene Herstellernamen werden erkannt.** „Aegis Gladius Valiant"
  fand seine Daten nicht, weil die Quelle den Hersteller als `aegs` führt — das
  ist kein Wortanfang von „Aegis", sondern eine Zusammenziehung. Dasselbe bei
  `anvl` für Anvil und `drak` für Drake.
- **Auch ganz andere Herstellernamen stören nicht mehr.** „C.O. Mustang Alpha"
  heißt in der Quelle `cnou_mustang_alpha`, „Greycat PTV" heißt `gama_ptv` —
  der Hersteller darf beim Zuordnen jetzt fehlen, solange der Rest passt.
- **Anbauteile stehen nicht mehr in der Schiffsliste.** „Retaliator Cargo
  Module" und die Endeavor-Pods sind keine Schiffe; bei der Bergung zeigten sie
  fälschlich die Ausstattung des ganzen Hauptschiffs.

### Behoben

- **„Fliegt im Spiel noch nicht" stand auch bei Schiffen, die fliegen** —
  Hammerhead und Idris-P zum Beispiel. Diese Aussage kommt jetzt nur noch, wenn
  UEX das Schiff wirklich als Konzept führt; sonst steht dort, dass keine Daten
  vorliegen.

## v3.19.0-rc7 - 2026-09-06

> **Vor dir treibt ein Wrack — lohnt das Aussteigen?** Der neue Bereich
> *Bergung* sagt, was ab Werk in einem Schiff steckt und was die Teile im Laden
> wert sind. Und er sagt dazu, wann die Zahl **nicht** gilt.

### Neu

- **Bergung: „Was steckt drin?"** Schiff aussuchen, und du siehst die
  Werksausstattung — Kühler, Schilde, Triebwerke, Waffen, jeweils mit Größe,
  Güte und Ladenwert, dazu die Summe. Einmal nachgeschlagene Schiffe stehen
  beim nächsten Mal sofort da.
- ⚠ **Der Hinweis steht ganz oben, nicht im Kleingedruckten:** Die Zahlen
  gelten für **NPC-Wracks**. Ein Spielerschiff wird unbrauchbar, sobald sein
  Besitzer die Versicherung beansprucht — ausgebaute Teile sind dann wertlos,
  und nur das Abkratzen der Hülle lohnt. Vorschlag von Zwaersch (KRT).

### Verbessert

- **Festverbautes wird nicht mitgerechnet.** Panzerung und Strukturteile lassen
  sich nicht ausbauen; sie würden einen Wert ausweisen, den niemand aus dem
  Wrack bekommt. Turmwaffen bleiben dabei erhalten — der Turm ist fest, die
  Waffen darin sind es nicht.

## v3.19.0-rc6 - 2026-09-06

> **Der Rat, der auf den Umzug gewartet hat.** Wer denselben Rechner mal unter
> Windows und mal unter Linux startet, führt sonst zwei getrennte Bestände —
> ohne es zu merken.

### Neu

- **Anleitung für Doppelstart-Nutzer**, in der Programmhilfe und in beiden
  READMEs: Ordner für die eigenen Daten auf eine Platte legen, die beide
  Systeme sehen, und in beiden Systemen gleich einstellen. Dann gibt es nur
  einen Bestand — nichts wird abgeglichen, also kann nichts auseinanderlaufen.

## v3.19.0-rc5 - 2026-09-06

> **Der Ablage-Ordner nimmt jetzt deine Daten mit.** Bisher setzte das
> Umstellen nur den Pfad — die Baupläne blieben liegen, und nach dem Neustart
> sah das Werkzeug leer aus. Dazu steht in der Herstellung endlich, welche
> Größe, Güte und Klasse ein Bauplan hat.

### Neu

- **Größe, Güte und Klasse in der Herstellung.** Beim aufgeklappten Bauplan
  steht jetzt neben dem Hersteller „Militär · Größe 4 · Güte A". Bei Rüstung
  und Handfeuerwaffen steht dort nichts — dort bedeuten diese Werte nichts.

### Verbessert

- **Der Ablage-Ordner zieht um.** Beim Umstellen fragt das Werkzeug, ob die
  vorhandenen Daten mitkommen sollen, prüft vorher, ob sich am neuen Ort
  überhaupt schreiben lässt, und vergleicht jede kopierte Datei mit dem
  Original. **Der alte Ordner bleibt vollständig liegen** — nichts wird
  gelöscht. Liegt am Ziel schon eine Ablage, wird sie nicht angerührt; du wirst
  gefragt, ob du sie benutzen willst.
- **„Passt in dein Schiff" ist nicht mehr zu übersehen** — die Zeile steht fett
  und farbig statt grau.

### Behoben

- **„Passt in keines deiner Schiffe" stand auch dann da, wenn schlicht die
  Daten fehlten.** Beides sah im Programm gleich aus und bedeutet das
  Gegenteil. Jetzt sagt es, dass die Daten noch geholt werden — und holt sie.
- Rüstungsteile und Handfeuerwaffen bekamen eine Größe und eine Güte
  angedichtet, die sie nicht haben.

## v3.19.0-rc4 - 2026-09-06

> **Von Hand eingetragene Schiffe finden ihre Steckplätze.** Und ein Knopf ist
> verschwunden, den niemand brauchte.

### Verbessert

- **Der Knopf „Steckplätze holen" ist weg.** Er holte nach, was nach Import und
  Handeintrag ohnehin geholt wird — und warf damit nur die Frage auf, wozu er
  gut sei. Fehlendes wird jetzt beim Öffnen der Seite nachgezogen, im
  Hintergrund und ohne Zutun.
- Die Anleitung hat ein Bild von **Mein Hangar**.

### Behoben

- **„Anvil Arrow" fand seine Daten nicht.** Wer ein Schiff von Hand einträgt,
  hat kein Herstellerkürzel dabei — und `anvl` ist kein Anfang von „Anvil",
  sondern eine Zusammenziehung. Die Zuordnung kennt jetzt alle 152
  Herstellernamen und ihre Kürzel.
- **Steckplätze aus einer älteren Testfassung werden neu geholt.** Ihnen fehlte
  eine Angabe, mit der die Zuordnung arbeitet; ohne sie sah ein Hangar aus, als
  hätte er keine Daten.

## v3.19.0-rc3 - 2026-09-06

> **Zwei Nachbesserungen an der Schiffserkennung.** Namen, die zusammen-
> geschrieben werden, wurden nicht gefunden — und wo eine Konzept-Angabe steht,
> steht jetzt auch, woher sie kommt.

### Behoben

- **Zusammengeschriebene Namen finden ihr Schiff.** „L-22 Alpha Wolf" wurde
  nicht erkannt, weil die Steckplatz-Daten `alphawolf` in einem Wort führen.
- **Bei „Konzept" steht jetzt die Quelle dabei.** Die Angabe kommt von UEX und
  ist nicht immer aktuell — das A.T.L.S. IKTI wird dort als Konzept geführt,
  obwohl es im Spiel geflogen wird. Statt einer Behauptung über das Spiel steht
  dort nun eine Fremdangabe mit Absender.

## v3.19.0-rc2 - 2026-09-06

> **Der Hangar findet jetzt seine Schiffe.** Jäger, Renner und Exo-Anzüge
> ließen sich gar nicht eintragen, und Schiffe, die längst fliegen, standen als
> „noch nicht im Spiel" da. Beides ist behoben; dazu ist der Hangar aus der
> Werkstatt in einen eigenen Bereich *Schiffe* umgezogen.

### Neu

- **Eigener Bereich *Schiffe*** in der Leiste, zwischen Bauplänen und
  Werkstatt. Der Hangar ist keine Zutat zum Bauen, und der Bereich wächst noch.

### Verbessert

- **Alle Schiffe stehen zur Auswahl, nicht nur die mit Laderaum.** Die Liste
  bot 134 von 280 an — Arrow, Gladius und A.T.L.S. IKTI fehlten darin komplett.
- **Die Auswahlliste rollt.** Statt zehn Namen und „und 124 weitere" siehst du
  alle Schiffe und kannst durchblättern; darüber steht, wie das Feld benutzt
  wird.
- **Punkte und Bindestriche zählen beim Suchen nicht mehr.** „ATLS" findet
  „A.T.L.S." und umgekehrt.

### Behoben

- **„noch nicht im Spiel" stand bei Schiffen, die längst fliegen** — die
  Ironclad Assault und die F7C-M Super Hornet Mk II wurden nur nicht erkannt.
  Die Zuordnung versteht jetzt ausgeschriebene Hersteller („Drake" ↔ `drak`)
  und römische Zahlen („Mk II" ↔ `mk2`). Wo wirklich nichts vorliegt, steht
  „keine Steckplatz-Daten"; „Konzept — noch nicht im Spiel" nur dann, wenn es
  auch belegt ist.
- **„im Spiel" heißt jetzt „im Spiel gekauft"** — es beschreibt die Herkunft,
  nicht den Aufenthaltsort.
- Die Meldung bei erfolgloser Suche sprach von Waren statt von Schiffen.

## v3.19.0-rc1 - 2026-09-06

> **Dein Hangar kommt dazu — und damit die Frage, die auf jeden neuen Bauplan
> folgt: Passt das Teil überhaupt in eines meiner Schiffe?** Trag deine Schiffe
> ein, und in der Herstellung steht künftig, wo der Bauplan hineingehört. Den
> Hangar holst du dir in einem Zug aus dem Pledge-Store; im Spiel gekaufte
> Schiffe trägst du daneben von Hand ein.

### Neu

- **Mein Hangar.** Ein neuer Bereich unter *Werkstatt*: welche Schiffe dir
  gehören, woher sie kommen und wie viele Steckplätze sie haben.
- **Import aus dem Pledge-Store.** Die Browser-Erweiterung *Star Citizen Hangar
  XPLORer* legt dir deinen Hangar als Datei hin — der Watcher liest sie und
  übernimmt Schiffe samt LTI und Paketnamen. Nimm die JSON-Datei; die CSV wird
  auch gelesen, war bei einem echten Export aber unvollständig.
- **Von Hand eintragen.** Im Spiel gekaufte Schiffe stehen in keinem Export.
  Jedes Schiff trägt, woher es kommt.
- **„Passt in dein Schiff".** In der Herstellung steht jetzt unter dem
  Ladenpreis, in welche deiner Schiffe das Teil passt — und in wie viele
  Steckplätze. Ohne eingetragene Schiffe steht dort der Hinweis, wo man sie
  einträgt, nicht „passt nirgends".
- Die Steckplatz-Daten kommen von **erkul.games** und werden auf deinem Rechner
  abgelegt. Geholt wird nur, was du wirklich im Hangar hast, und nur einmal je
  Spiel-Patch. Vorschlag von Zwaersch (KRT).

## v3.18.2 - 2026-09-06

> **Ein Knopf, der sagt, was er tut.** „Jetzt auffrischen" hieß er — dabei holt
> er die Daten und schreibt die Angaben komplett neu ins Spiel. Jetzt heißt er
> „Neu einsetzen".

### Verbessert

- **„Neu einsetzen" statt „Jetzt auffrischen".** Der Knopf unter *Texte im
  Spiel → Von Hand* holt die Vertragsdaten **und** trägt den ganzen Block neu
  ein. „Auffrischen" beschrieb nur die halbe Arbeit und klang nach
  Nachsehen. Die Erwähnung im Hinweis darunter zieht mit.

## v3.18.1 - 2026-09-06

> **Die Rufpunkte springen dir jetzt ins Auge.** Sie standen schon länger in
> den Auftragstexten — nur in derselben Farbe wie alles andere, und damit
> übersah man sie. Jetzt sind sie blau wie die übrigen Angaben. Und wo das
> Spiel keine Rufwerte kennt, steht das auch da, statt dass die Zeile einfach
> fehlt.

### Verbessert

- **Auch die Rufpunkte im Bauplan-Block sind blau.** Abklingzeit und
  Teilbarkeit waren es schon, die beiden Reputationszeilen darüber nicht —
  in einem echten Spielstand waren das rund tausend Zeilen, die zwischen den
  hervorgehobenen untergingen. Gemeldet von Bushwick4712 (KRT).
- **„Keine Angaben" statt einer fehlenden Zeile.** Für 109 Aufträge führt die
  Datenquelle keine Rufwerte. Bisher fehlte die Zeile dort ganz, und das sah
  aus wie ein Aussetzer des Werkzeugs. Jetzt steht da, dass es nichts zu
  holen gibt — nachgesehen wurde trotzdem.

## v3.18.0 - 2026-09-06

> **Dein Auftrags-Protokoll sagt endlich die Wahrheit.** Bisher galt jeder
> Auftrag, den du nicht ausdrücklich aufgegeben hast, als geschafft — auch die
> gescheiterten. Jetzt siehst du auf einen Blick, wie es ausgegangen ist: grün
> für geschafft, rot für aufgegeben und misslungen. Sechs Filterknöpfe zeigen
> dir jede Art einzeln. Und abgebrochene Aufträge verschwinden sofort aus dem
> Overlay, statt dort weiterzulaufen.

> [!important]
> **Ein Klick, der sich lohnt:** Unter *Für Fortgeschrittene → Bauplan-Bestand*
> gibt es „Protokolle erneut einlesen". Der Lauf bewertet jetzt auch dein
> Auftrags-Protokoll neu — nur so wirken die Verbesserungen auf das, was schon
> drinsteht. Bei einem gewachsenen Protokoll wurden dabei **102 Aufträge**
> berichtigt.

### Behoben

- **Ein abgebrochener Auftrag verschwindet jetzt aus dem Overlay.** Brichst du
  einen Auftrag ab, meldet das Spiel das ohne den Namen — nur mit einer
  Kennung. Genau diese Meldung hat der Watcher übersehen, und der Auftrag stand
  weiter als laufend da, obwohl das Auftrags-Protokoll ihn längst als
  abgebrochen führte.
- **Gescheiterte Aufträge galten als abgeschlossen.** Star Citizen
  unterscheidet zwischen aufgegeben, gescheitert und geschafft — der Watcher
  kannte nur „aufgegeben" und zählte alles andere als Erfolg. In einem
  gewachsenen Protokoll waren das **52** Aufträge, die grün dastanden, obwohl
  sie fehlgeschlagen sind.
- **Der Export für scmdb.net passt wieder.** scmdb hat sein Dateiformat
  gewechselt — der Watcher schrieb noch das alte, und beim Hochladen kam der
  Bestand dort nicht mehr an. Jede Zeile trägt jetzt die Kennung, mit der
  scmdb seine Baupläne führt. Aufgefallen an der Exportdatei von Zwaersch (KRT).

- **„Protokolle erneut einlesen" räumte nur die halbe Stube auf.** Der Lauf
  trug Baupläne nach, ließ das Auftrags-Protokoll aber unberührt. Damit wirkte
  jede Verbesserung an der Auswertung nur auf künftige Aufträge — was schon
  eingetragen war, blieb falsch. Jetzt werden beide erfasst, und die Meldung
  nennt für Aufträge, wie viele neu dazukamen und wie viele berichtigt wurden.

### Neu

- **Sechs Filterknöpfe im Auftrags-Protokoll.** Alle · läuft · abgeschlossen ·
  abgebrochen · fehlgeschlagen · nicht mehr offen. Jeder Knopf trägt die Farbe
  seiner Aufträge, so wie sie in der Liste stehen.

### Verbessert

- **Der Ausgang eines Auftrags ist an der Farbe zu sehen.** Grün für
  geschafft, blasses Rot für abgebrochen und fehlgeschlagen, Grau für „nicht
  mehr offen". Vorher standen abgebrochen und nicht mehr offen beide in Grau
  und waren nicht auseinanderzuhalten.

## v3.17.3 - 2026-09-05

> **Ein Kanalwechsel kostet dich nicht mehr deine Vorgeschichte.** Der Watcher
> liest jetzt auch die Protokolle der Nachbarkanäle — wer von HOTFIX auf LIVE
> wechselt, behält alles. Und Zurücksetzen sagt vorher, was es kostet.

### Behoben

- **Die Protokolle der Nachbarkanäle werden mitgelesen.** Wer von HOTFIX auf
  LIVE wechselt (oder von PTU zurück), ließ seine ganze Vorgeschichte im
  anderen Ordner liegen: Bei einem Melder kamen aus 221 Protokollen nur **drei**
  Baupläne heraus, weil der Rest im HOTFIX-Ordner lag.

  Es ist dieselbe Person mit demselben Spielstand — nur der Kanal ist ein
  anderer. **Nur LIVE und HOTFIX**: PTU, EPTU und Technical Preview laufen auf
  eigenen Spielständen, dort freigeschaltete Baupläne hat man auf LIVE nicht.
  Gesucht wird außerdem nur neben einem echten `StarCitizen`-Ordner; wer sein
  Spiel woanders liegen hat, bekommt weiterhin genau seinen Ordner.
  Gemeldet von **Zwaersch**.

### Verbessert

- **Die Warnung vor dem Zurücksetzen nennt Zahlen.** Ein Melder hat seinen
  Bestand damit von **232 auf 3** gesetzt — die Warnung war richtig, aber ohne
  Zahlen: Bei ihm gaben 221 Protokolle nur drei Baupläne her. Jetzt steht dort
  „Du hast 232 Baupläne. Aus deinen Protokollen kommen 3 zurück — 229 gehen
  verloren."
  Gemeldet von **Zwaersch**.

## v3.17.2 - 2026-09-05

> **Karteileichen im Auftrags-Protokoll räumen sich jetzt wirklich ab.** Die
> Regel dafür gab es seit v3.15.8 — ihr Ergebnis kam nur nie in der Datei an.
> Und die Bauplan-Liste sagt jetzt, was sie nicht wissen kann.

### Behoben

- **Ein Auftrag, den es längst nicht mehr gibt, blieb trotzdem auf „läuft".**
  Die Aufräumregel arbeitete richtig, wurde aber nur auf frisch gelesene
  Protokolle angewandt — wer alle längst gelesen hat (also jeder im Alltag),
  kam nie dorthin. Gemessen: gespeichert 3 offen, frisch eingelesen nur 2.

  Jetzt wird der gespeicherte Stand bei jedem Start noch einmal gegen die
  jüngsten Protokolle geprüft.

- **Der Bestands-Import kannte die neuere Ausfuhr von scmdb.net nicht** und
  wies sie mit „Diese Datei kenne ich nicht" ab. Die Seite hat ihr Format
  gewechselt; beide werden jetzt gelesen. Übernommen wird nur, was dort als
  erledigt markiert ist.
  Gemeldet von **Zwaersch**.

### Neu

- **Hinweis auf die Grenze der Aufzeichnung** in der Bauplan-Liste. Der Watcher
  kennt nur, was seit seiner Einrichtung im Protokoll stand; Star Citizen
  löscht ältere selbst. Wer vorher gespielt hat, hat Baupläne, von denen das
  Werkzeug nichts weiß.

  Das ist kein Fehler und lässt sich nicht beheben — an 194 Protokollen
  geprüft: **jede** Bauplan-Meldung, die darin stand, ist auch im Bestand
  gelandet. Deshalb steht dort jetzt, was hilft: einmal mit dem Fabricator im
  Spiel abgleichen und von Hand anhaken.

## v3.17.1 - 2026-09-05

> **Die Daten kommen jetzt von dem Weg, der dafür gedacht ist** — und der
> Mensch dahinter wird endlich genannt.

### Verbessert

- **Geholt wird vom GitHub-Spiegel**, den **Krovax** eigens für Programme
  angelegt hat, statt direkt von der Webseite. Ist dort etwas nicht zu finden,
  wird weiterhin die Webseite gefragt — beides ist ausdrücklich erlaubt.
- **Krovax steht jetzt auf der Danke-Seite.** Er hat die Nutzung erlaubt und
  die Daten dafür bereitgestellt; bisher stand dort nur die nackte Lizenz, als
  hätten wir uns bedient.

## v3.17.0 - 2026-09-05

> **Im Auftragstext steht jetzt, WEM der Ruf gutgeschrieben wird — und welcher
> Art.** Nicht mehr nur „150 XP", sondern
> `Headhunters +150 Standing`. Bei Aufträgen, die zwei Parteien bedienen,
> stehen beide da.

### Neu

- **Ruf nach Partei und Art.** Star Citizen kennt sechs Arten — **Standing**,
  Affinity, Bounty Hunting, Hauling, Security und Barter & Trade —, und ein
  Auftrag kann mehreren Organisationen gleichzeitig etwas gutschreiben. Genau
  das steht jetzt im Text:

  ```
  # Ruf: Citizens For Prosperity +100 Standing, Citizens For Prosperity +50 Affinity
  ```

  Gemessen an einer echten Installation: **661 Aufträge** bekommen die Zeile,
  102 davon mit mehr als einer Partei.
  Angeregt von **Bushwick4712**.

- **Die Angaben kommen aus einer zweiten Quelle**, weil die bisherige sie nicht
  hat: Sie kennt die Rufpunkte nur als Zahl, ohne Partei und ohne Art. Geholt
  wird einmal je Spielversion; beim Spieler bleiben davon 71 KB statt 12,5 MB
  liegen. Ohne Netz bleibt es einfach beim letzten Stand.

## v3.16.0 - 2026-09-05

> **Rufpunkte und Abklingzeit stehen jetzt in fast jedem Auftrag — und blau.**
> Bisher bekam sie nur, wer Baupläne im Auftrag hatte; alle anderen gingen leer
> aus, obwohl die Angaben längst vorlagen.

### Neu

- **Auftragsangaben in fast jedem Auftrag.** Rufpunkte, Abklingzeit und
  Teilbarkeit standen bisher nur dort, wo der Auftrag auch Baupläne mitbringt.
  Die Daten liegen aber für **816 von 818** Aufträgen vor — jetzt werden sie
  auch dort eingesetzt, wo es keinen Bauplan gibt. Gemessen an einer echten
  Installation: **von 339 auf 659** Aufträge.
  Gemeldet von **Bushwick4712**.

- **Die Angaben sind hervorgehoben**, in demselben Blau wie die
  `[BP!]`-Marke — sie standen vorher unauffällig mitten im Fließtext und wurden
  übersehen.

### Verbessert

- **Fremde Angaben bleiben stehen.** Wer MrKraken StarStrings zusätzlich
  installiert hat, bekommt seine Reputationszeile nicht doppelt: Wo schon eine
  steht, schreiben wir keine zweite — dieselbe Regel, die für die
  `[BP]`-Marke seit jeher gilt.

## v3.15.10 - 2026-09-05

> **Ein Klick neben ein Eingabefeld beendet die Eingabe** — überall im
> Programm, nicht nur dort, wo es gerade auffiel. Und die Spielzeit zeigt jetzt
> wirklich deine alten Protokolle statt „0 min".

### Behoben

- **Die Spielzeit stand auf „0 min", obwohl Protokolle da waren.** Sie bekam
  nur die Dateien zu sehen, die das Auftrags-Protokoll noch nicht kannte — und
  das kennt auf einem gewachsenen Rechner längst alle. Jetzt liest sie selbst
  nach und merkt sich, was sie hatte.
- **Ein Klick ins Leere beendet die Eingabe.** Bisher blinkte der Cursor
  weiter im Feld, und der eingetippte Text kam nicht im Fehlerbericht an —
  betroffen waren Name und Beschreibung. Das ist jetzt eine Regel des ganzen
  Fensters: Wer neben ein Eingabefeld klickt, ist mit der Eingabe fertig, egal
  welches Feld es war.

### Neu

- **Schalter für die Spielzeit** unter *Einstellungen → Allgemein*, ab Werk
  **aus**. Gezählt wird trotzdem von Anfang an — Star Citizen räumt seine alten
  Protokolle weg, und was weg ist, lässt sich nicht nachholen. Wer die Anzeige
  später einschaltet, hat die Zeit also trotzdem.

## v3.15.9 - 2026-09-05

> **Deine Spielzeit steht jetzt oben in der Leiste** — insgesamt, und während
> du spielst die laufende Sitzung daneben. Gezählt wird aus den Protokollen des
> Spiels und dauerhaft festgehalten: Star Citizen räumt seine alten Logs weg,
> das Gezählte bleibt.

### Neu

- **Spielzeit in der Kopfzeile.** Neben „Sicherung" steht, wie lange du
  gespielt hast, und beim Spielen dahinter in Klammern die laufende Sitzung.
  Frischt sich einmal pro Minute auf.

  Gezählt wird jede Sitzung, in der du wirklich im Spiel warst — ein Start, der
  nie so weit kam, ist keine Spielzeit. Kurze Sitzungen zählen mit; eine Grenze
  wäre eine Behauptung darüber, was „richtiges" Spielen ist.

  Die Zahl beginnt beim ersten Protokoll, das das Werkzeug findet — bei einer
  gewachsenen Installation sind das mehrere Wochen. Ab wann gezählt wird, sagt
  der Hinweis, wenn du mit der Maus darauf zeigst.

- **Eine eigene Datenbank dafür, und sie liegt in der Sicherung.** Star Citizen
  hebt nur eine begrenzte Zahl Protokolle auf; was daraus verschwindet, bleibt
  hier stehen. Beim Rechnerwechsel nimmt der Sicherungs-Knopf sie ohne Zutun
  mit.

### Verbessert

- **README aufgeräumt:** Der Hinweis unter den Bildern behauptete noch v3.0.0,
  Spielzeit und „Fehler melden" fehlten in der Funktionsliste, und zwei
  Einträge trugen ein Schriftzeichen statt eines Symbols.

## v3.15.8 - 2026-09-05

> **Karteileichen räumen sich jetzt auch ohne neuen Auftrag ab.** Wer sich
> ausloggt, ohne abzugeben, und danach eine Runde ohne Aufträge fliegt, hatte
> den alten Eintrag für immer im Protokoll stehen. Das ist vorbei.

### Behoben

- **Ein Auftrag, den es längst nicht mehr gibt, blieb offen stehen.** Bisher
  wurde so ein Eintrag nur abgeräumt, wenn eine spätere Sitzung *andere*
  Aufträge nannte. Wer danach lange spielt und dabei gar keinen Auftrag
  annimmt, kam nie an den Punkt — der Eintrag blieb.

  Jetzt zählt auch das Schweigen: Wer **eineinhalb Stunden im Spiel** ist und
  in der ganzen Zeit keinen einzigen Auftrag im Journal hat, hat keinen.

  Ein kurzer Fehlstart zählt dabei ausdrücklich **nicht** — der nennt oft keinen
  Auftrag, obwohl noch einer läuft. Die Grenze ist an allen vorhandenen
  Protokollen gemessen: Ab einer Stunde wird kein Auftrag mehr fälschlich
  geschlossen; genommen sind eineinhalb, mit Sicherheitsabstand.

## v3.15.7 - 2026-09-05

> **Kein „läuft" mehr bei geschlossenem Spiel.** Wer sich ausloggt, ohne
> abzugeben oder abzubrechen, sah seinen letzten Auftrag für immer als laufend.
> Jetzt heißt er „noch offen" — das stimmt auch am nächsten Morgen.

### Behoben

- **Der letzte Auftrag vor dem Ausloggen stand dauerhaft auf „läuft".** Das
  Spiel schreibt beim Ausloggen kein Ende ins Protokoll, und aufgeräumt wird so
  ein Fall erst, wenn eine spätere Sitzung den Auftrag nicht mehr nennt — die
  gibt es beim letzten aber nicht mehr. Solange das Spiel nicht läuft, steht
  dort jetzt **„noch offen"**.

  Beendet wird der Auftrag dabei ausdrücklich **nicht**: Er ist im Spiel weiter
  angenommen, und beim nächsten Einloggen meldet Star Citizen ihn erneut. Nur
  das Wort war falsch — „läuft" behauptet „jetzt gerade".

## v3.15.6 - 2026-09-05

> **Die Melde-Seite ist zum Schreiben da.** Das Feld für deine Beschreibung ist
> jetzt vier Zeilen hoch und geht über die ganze Breite — du kannst also
> nachlesen, was du meldest, bevor du es abschickst. Absätze bleiben erhalten.

### Verbessert

- **Ein richtiges Textfeld für „Was ist passiert?"** — vier Zeilen, volle
  Breite, unter der Beschreibung statt schmal daneben. Vorher sah man beim
  Tippen nur einen Ausschnitt.
- **Aufzählungen bleiben Aufzählungen.** Wer drei Schritte untereinander
  schreibt, findet sie im Bericht auch untereinander wieder — vorher wurde
  daraus ein Fließtext, und genau die Abfolge ist das Nützliche daran.
- **Der Hinweis „Du siehst vorher genau, was du verschickst" steht jetzt vor
  den Knöpfen**, nicht dahinter. Er beantwortet die Frage, die man sich stellt,
  bevor man klickt — und kann am unteren Rand nicht mehr wegfallen.
- **Die Gruppe „Info" lässt sich nicht mehr zuklappen.** Dort steht „Fehler
  melden" — wer sie wegklappt, blendet den Weg aus, auf dem er ein Problem
  loswird, und sucht ihn dann, wenn ohnehin etwas klemmt. Alle anderen Gruppen
  bleiben klappbar. Hattest du sie zugeklappt, ist sie ab jetzt wieder da.

## v3.15.5 - 2026-09-05

> **Der Fehlerbericht gibt nichts preis, was er nicht darf.** Und das Feld
> „Was ist passiert?" ist jetzt nach jedem Weg wieder leer, nicht nur nach dem
> Absenden.

### Behoben

- **Das Meldungsfeld wird auch von „Angaben kopieren" und „Melden" geleert.**
  Bisher nur beim Absenden — wer anders meldet, hätte seinen Satz von heute
  unbemerkt am nächsten Bericht hängen gehabt. Scheitert das Senden, bleibt er
  stehen.
- **Zugangsdaten verschwinden aus dem Fehlerbericht.** Schlug ein Sendeversuch
  fehl, konnte die Melde-Adresse über das Fehlerprotokoll im Bericht landen —
  und der Bericht wird öffentlich geteilt. Dasselbe gilt jetzt für
  Zugangsschlüssel und Token in Adressen. Die Adressen der Datenabrufe bleiben
  lesbar: Sie sagen, welcher Abruf schiefging, und genau das braucht man.

## v3.15.4 - 2026-09-05

> **Bauplan gefunden, Zahl stimmt.** Bisher meldete das Werkzeug den neuen
> Bauplan zwar — in der Liste stand aber weiter die alte Anzahl, ohne grünen
> Haken. Das ist behoben, und die Kästchen im Spiel ziehen jetzt auch beim
> Spielen mit statt erst Stunden später.

### Behoben

- **Ein neuer Bauplan steht sofort in der Liste** — mit der richtigen Anzahl
  und dem grünen Haken. Bisher zeigte die Liste den Stand von dem Moment, in
  dem du sie zum ersten Mal geöffnet hattest, und auch das Wechseln auf eine
  andere Seite und zurück half nicht.
  Gemeldet von **Bushwick4712**.
- **Vier weitere Seiten zogen ebenso wenig nach**: „Wie weit bin ich",
  „Herstellung", „Sichern & Übertragen" und „Über" zeigten Bauplan-Zahlen vom
  Programmstart. Auch der Fehlerbericht — dort stand der Bestand von damals.
- **Die Kästchen im Spiel hinken nicht mehr hinterher.** Sie wurden nur alle
  sechs Stunden nachgezogen, zusammen mit den Netzabfragen. Wer eine Runde
  spielte und aufhörte, sah einen frisch erhaltenen Bauplan im Auftragstext
  weiter als fehlend. Jetzt wird alle 30 Sekunden geschaut.

### Verbessert

- **Das Feld „Was ist passiert?" ist nach dem Absenden wieder leer.** Sonst
  hinge dein Satz von heute am nächsten Bericht in einer Woche. Scheitert das
  Senden, bleibt er stehen.

## v3.15.3 - 2026-09-05

> **Sag im Fehlerbericht, was passiert ist.** Neben deinem Namen gibt es jetzt
> ein Feld für einen Satz — er steht oben im Bericht, wo er hingehört.

### Neu

- **Feld „Was ist passiert?"** auf der Seite *Fehler melden*. Ein Satz genügt;
  er landet ganz oben im Bericht, noch vor allen technischen Angaben. Wird
  nicht gespeichert — er gehört zu diesem einen Bericht.
  Idee von **Bushwick4712**.

### Verbessert

- **Zwei Knöpfe weniger** auf der Melde-Seite: „Als Datei speichern" und
  „Eigenen Ordner öffnen". Beide hat in über einem Jahr niemand benutzt, und
  beide erzeugten Arbeit statt sie abzunehmen. „Angaben kopieren" tut dasselbe
  in einem Schritt weniger.

### Behoben

- **Das Auftrags-Protokoll frischte beim ersten Öffnen nicht auf.** Wer den
  Watcher morgens startet, mittags Aufträge abgibt und dann zum ersten Mal
  hierher wechselt, sah den Stand vom Programmstart.
  Gemeldet von **Bushwick4712**.

## v3.15.2 - 2026-09-05

> **Routen: Die Eingaben bleiben stehen, wenn du zu den Fahrten rollst.**
> Bisher verschwanden Startort, Frachtraum und Schiff nach oben aus dem Bild —
> auf kleineren Fenstern sofort.

### Behoben

- **Routen: Startort, Frachtraum und Schiff rollten mit weg.** Sie stehen
  jetzt fest, nur die Fahrten darunter rollen. Gemeldet von **Morkhan**.
- **Neben „Beste Routen überall suchen" stand nichts**, solange noch keine
  Handelsposten gesammelt waren. Jetzt steht dort „0 von 184 Handelsposten" —
  so ist überhaupt erkennbar, dass der Knopf etwas sammelt.
- **Routen: Start und Ziel stehen jetzt beide in der Zeile** — „Aluminum ·
  kaufen ab Nyx Gateway → verkaufen in Terra Gateway". Bisher stand dort nur
  das Ziel hinter einem Pfeil, der Einkaufsort ergab sich allein aus der
  Überschrift darüber.
- **Der Fehlerbericht zeigt mehr Seiten** (24 statt 12 Zeilen): Wer den Bericht
  holt, klickt sich vorher durch die Info-Seiten und schob damit genau die
  Seite hinaus, um die es ging.

## v3.15.1 - 2026-09-05

> Kleiner Nachschlag zu v3.15.0.

### Behoben

- **Verkauf: Der Schreibcursor blieb im Mengenfeld stehen**, auch wenn man
  danebengeklickt hat — als wäre man noch am Tippen.

## v3.15.0 - 2026-09-05

> **Läden zeigt jetzt alles, was jemand verkauft — nicht mehr nur, was du
> bauen kannst.** 1.528 Teile statt 893: Raketen, Bomben, Munition,
> Waffenaufsätze, dazu 174 Schiffe zum Kaufen und Mieten. An jeder Zeile
> stehen Klasse, Größe, Güte und Hersteller, und du filterst danach — so
> findest du den Quantenantrieb, der in dein Schiff passt, auch ohne die
> 44 Namen zu kennen.
>
> Bei den Routen funktioniert endlich die Rundreise, und die besten Ketten
> lassen sich über alle Handelsposten suchen. Dazu ein Dutzend Kleinigkeiten,
> die im Alltag mehr ausmachen als sie klingen: Listen, die sich wieder
> schließen, Menüs, die umbrechen statt abzuschneiden, und Daten, die nur noch
> nach einem Patch neu geladen werden statt jede Woche.

### Neu

- **Läden zeigt alles Kaufbare, nicht nur Craftbares.** 1.528 Teile aus 38
  Warengruppen — Raketen, Torpedorohre, Bomben, Waffenaufsätze, Munition. Der
  Boomtube Rocket steht mit seinen 19 Läden in Pyro da, wo man ihn sucht.
- **Schiffe zum Kaufen und Mieten.** 174 Schiffe mit Kaufpreis, Tagesmiete und
  Laderaum, nach Hersteller gruppiert, günstigster Anbieter oben.
- **Klasse, Größe und Güte je Teil.** Militär, Zivil, Industrie, Tarnung,
  Rennsport, Medizin, Bergbau, Bergung — und Güte A bis D. Als Auswahlmenü und
  an jeder Zeile, zusammen mit dem Hersteller.
- **Die Suche findet auch Warengruppen.** „Radar", „Raketen", „Kühler" — du
  musst nicht wissen, ob etwas unter Schiffskomponenten oder Schiffswaffen
  liegt. Deutsche und englische Bezeichnung funktionieren beide.
- **Beste Ketten im ganzen Verse.** Stationszahl, Rundreise und „kurze Strecke"
  wirken auch nach dem Rundumlauf über alle Handelsposten.
- **Hersteller-Auswahl beim Schiff (Routen).** 134 Schiffe mit Laderaum; wer
  den Namen nicht kennt, klickt sich hin, und der Frachtraum kommt von selbst.
- **Menge direkt im Verkauf eintragen.** Jede gewählte Ware hat ihr eigenes
  SCU-Feld — kein Umweg mehr über das Handelslager, wenn du gerade etwas im
  Laderaum hast.
- **„Zurücksetzen" in Läden und Routen.** Ein Klick, und alle Auswahlmenüs,
  Suchfelder und Eingaben stehen wieder auf Anfang.

### Verbessert

- **Die Liste ist nach Warengruppe gegliedert** — Kühler, Quantenantriebe,
  Kraftwerke und Schildgeneratoren mit Überschrift und Anzahl, statt 176 Namen
  am Stück. Eine gewählte Gruppe wird vollständig gezeigt.
- **„Mein Lager" heißt jetzt „Rohstofflager"** — passend zum Handelslager.
- **Läden und Schiffe laden nur nach einem Patch neu**, nicht mehr jede Woche.
  Der Katalog wird beim Programmstart im Hintergrund geholt, damit niemand vor
  einer leeren Liste wartet.
- **Auswahlfelder öffnen sich beim Hineinklicken** und schließen wieder, wenn
  du woanders hinklickst oder Escape drückst.
- **Suchfeld und Auswahlmenüs bleiben beim Rollen stehen.**
- **Ketten nennen Gewinn und Einsatz** — und was du am Anfang vorstrecken musst.
- **Verständlichere Bereichsnamen**: Bordelektronik statt Avionik,
  Schiffskomponenten statt Systeme, Zubehör statt Ausrüstung.
- **Der Änderungsverlauf fasst Patch-Versionen zusammen** — v3.13.0 bis .3
  stehen als eine Reihe „v3.13".

### Behoben

- **Rundreise fand nie eine Route.** Egal ob 2, 3 oder 4 Stationen: Es kam
  immer „keine Route". Jetzt steht da, was du auf dem Rückweg kaufst.
- **Auswahlmenüs werden nicht mehr abgeschnitten**, sondern brechen um.
- **HTML-Zeichen in Namen** — aus „Grey&apos;s Market" ist wieder „Grey's
  Market" geworden.
- **Steuerung: „Auf Werkseinstellung zurücksetzen" wurde abgeschnitten** und
  stand neben vier harmlosen Knöpfen. Jetzt allein in einer eigenen Zeile.
- **Steuerung: Maus, Tastatur und Gamepad verschwanden**, wenn man das Fenster
  kleiner zog.
- **Routen: großer leerer Bereich über den Eingaben**, und die Ortsliste stand
  ganz unten statt unter dem Suchfeld.
- **Läden: Nach dem Klick auf ein Teil blieb der Bildschirm leer.**

## v3.15.0-rc13 - 2026-09-05

> **Die Menge steht jetzt an der Ware selbst.** Jede gewählte Ware hat ihr
> eigenes SCU-Feld — damit gibt es nichts mehr zu verwechseln.

### Behoben

- **Mengen sprangen zwischen den Waren.** Ein einziges Mengenfeld musste
  raten, welche Ware gemeint ist, und riet falsch, sobald du die Zahl vor der
  Ware eingetippt hast. Jetzt hat jede Marke ihr eigenes Feld.
- **Ein Klick ins Leere schließt die Auswahlliste.** Bisher ging sie nur zu,
  wenn du in ein anderes Eingabefeld geklickt hast.
- **Eine Testfassung stand im Änderungsverlauf** (v3.11.1-rc2), obwohl es die
  Version nie gab. Ihr Inhalt steht in v3.12.0.

## v3.15.0-rc12 - 2026-09-05

> **Die Menge im Verkauf wirkt jetzt sofort** — auch wenn du sie nach der Ware
> eintippst. Und die Auswahlmenüs brechen um, statt rechts abgeschnitten zu
> werden.

### Behoben

- **Die eingetippte SCU-Menge wurde nicht übernommen**, wenn die Ware schon
  gewählt war — also im Normalfall. Jetzt zählt sie sofort: Die Marke zeigt
  „Gold · 100 SCU", und die Tabelle rechnet mit 100 statt mit 1.
- **Ware zu Ende tippen und Enter drücken übernimmt sie** — man muss sie nicht
  aus der Liste anklicken.
- **Auswahlmenüs werden nicht mehr abgeschnitten.** Bei fünf Menüs stand rechts
  „Alle Gü…"; jetzt rutscht das letzte in die zweite Zeile. Gilt überall, wo
  es Filtermenüs gibt.

### Verbessert

- Die Beschriftung am Mengenfeld nennt die Ware: „Wie viel SCU Gold hast du?"

## v3.15.0-rc11 - 2026-09-05

> **„Mein Lager" heißt jetzt „Rohstofflager"** — da liegen Rohstoffe drin, und
> es passt zum Handelslager daneben. Dazu: Im Verkauf kannst du die Menge
> direkt eingeben, ohne erst einzulagern.

### Neu

- **Menge direkt im Verkauf eintragen.** Neben dem Suchfeld ein SCU-Feld: Was
  dort steht, gilt für die Ware, die du als Nächstes wählst. Wer 120 SCU Gold
  im Laderaum hat, muss sie nicht erst ins Lager eintragen. Leer lassen geht
  weiter — dann zählt wie bisher das Handelslager.

### Verbessert

- **„Mein Lager" heißt jetzt „Rohstofflager".**
- **Aufgeklappte Auswahllisten schließen wieder**, wenn du woanders hinklickst
  oder Escape drückst.

## v3.15.0-rc10 - 2026-09-05

> **Zurücksetzen für Läden und Routen — und der Laden-Katalog lädt beim Start,
> nicht beim Hinschauen.** Wer den Reiter aufmacht, findet die Daten vor,
> statt auf sie zu warten.

### Neu

- **„Zurücksetzen" in Läden und Routen.** Ein Klick, und alle Auswahlmenüs,
  Suchfelder und Eingaben stehen wieder auf Anfang. Was schon geholt wurde
  (Katalog, gesammelte Handelsposten), bleibt — das wegzuwerfen hieße
  Wartezeit für nichts.

### Verbessert

- **Der Laden-Katalog wird beim Programmstart im Hintergrund geholt.** Bisher
  lief der Abruf erst, wenn man den Reiter öffnete — und dann stand man eine
  Minute vor einer leeren Liste. Dank der Patch-Bindung passiert das höchstens
  einmal je Spielversion.

## v3.15.0-rc9 - 2026-09-05

> **Bei den Ketten steht jetzt dran, was die Zahl bedeutet.** Gewinn, was du
> am Anfang vorstrecken musst, und je Schritt der Einsatz.

### Verbessert

- **Ketten nennen Gewinn und Einsatz.** Über einer Tour stand nur eine nackte
  Zahl. Jetzt: „Gewinn 544.620 aUEC" und darunter „Dafür brauchst du am Anfang
  495.900 aUEC" — nur die erste Fahrt zahlst du aus eigener Tasche, ab der
  zweiten kaufst du vom Erlös der vorigen.
- **Jeder Schritt nennt seinen Einsatz** — so siehst du, welcher Schritt das
  Geld bindet.

## v3.15.0-rc8 - 2026-09-05

> **Namen mit Apostroph stehen wieder richtig da.** Aus „Grey&apos;s Market"
> ist wieder „Grey's Market" geworden — überall, wo Namen aus der Preisquelle
> kommen.

### Behoben

- **HTML-Zeichen in Namen.** Apostrophe, Anführungszeichen und das
  kaufmännische Und kamen als `&apos;`, `&quot;` und `&amp;` an. Betroffen
  waren Hersteller, Teile, Terminals und Orte.

## v3.15.0-rc7 - 2026-09-05

> **Die Schalter gelten jetzt auch für „Beste Routen überall".** Rundreise über
> drei Stationen, kurze Strecke — das rechnet er jetzt über alle Handelsposten,
> statt weiter die Einzelfahrten von vorhin zu zeigen.

### Neu

- **Beste Ketten im ganzen Verse.** Stationszahl, Rundreise und „kurze
  Strecke" wirken auch nach dem Rundumlauf. Gerechnet wird mit dem, was schon
  gesammelt ist — in unter einer Sekunde.

### Behoben

- **Die Ortsliste stand ganz unten statt unter dem Suchfeld.** Wer „sera"
  tippte, fand den Vorschlag weit weg von der Eingabe.
- **Das Ortsfeld öffnet beim Hineinklicken die Handelsposten** — ohne dass man
  vorher rechts ein System wählen muss.

## v3.15.0-rc6 - 2026-09-05

> **Ein Klick ins Feld, und die Auswahl klappt auf.** Bisher musste man den
> kleinen Pfeil am rechten Rand finden — den sucht niemand.

### Verbessert

- **Auswahlfelder öffnen sich beim Hineinklicken.** Handelslager (Ware,
  Lagerort) und Verkauf: erst die ganze Liste, beim Tippen auf die Treffer
  eingedampft, und wenn du das Feld wieder leerst, steht sie wieder ganz da.

## v3.15.0-rc5 - 2026-09-05

> **Die Rundreise funktioniert.** Bisher kam bei jeder Stationszahl „keine
> Route" — jetzt bekommst du die Fahrt zurück zum Start samt Ware. Und die
> Listen laden nur noch neu, wenn wirklich ein Patch da war, statt jede Woche.

### Behoben

- **Rundreise fand nie eine Route.** Egal ob 2, 3 oder 4 Stationen: Es kam
  immer „Dafür findet sich gerade keine Route". Jetzt steht da, was du auf dem
  Rückweg kaufst.
- **Routen: Der Suchtext blieb beim Herstellerwechsel stehen** und blockierte
  die neue Auswahl.
- **Läden zeigte während des ersten Abrufs die falsche Liste** — die alten
  Bauplan-Arten statt der Warengruppen, ohne Schiffe. Jetzt steht dort nur der
  Hinweis, bis die Daten da sind.

### Verbessert

- **Läden und Schiffe laden nur nach einem Patch neu.** Ladenpreise,
  Schiffspreise und der Warengruppen-Katalog ändern sich mit einer neuen
  Spielversion, nicht mit dem Kalender — bisher wurde ein noch gültiger Stand
  jede Woche weggeworfen und die knappe Minute Wartezeit fiel umsonst an.
- Das Menü beim Schiff heißt jetzt „Hersteller", wie überall sonst.

## v3.15.0-rc4 - 2026-09-05

> **Klasse und Güte sind da — jetzt findet man das passende Teil.** Jede Zeile
> zeigt Klasse, Größe, Güte und Hersteller, und für die ersten drei gibt es
> Auswahlmenüs. Dazu bei Routen ein Werft-Menü fürs Schiff.

### Neu

- **Klasse und Güte je Teil.** Militär, Zivil, Industrie, Tarnung, Rennsport,
  Medizin, Bergbau, Bergung — und Güte A bis D. Beides als Auswahlmenü und an
  jeder Zeile, zusammen mit Größe und Hersteller.
- **Werft-Auswahl beim Schiff (Routen).** 134 Schiffe mit Laderaum, nach 15
  Werften sortiert. Wer den Namen nicht kennt, klickt sich hin; der Frachtraum
  steht an jeder Zeile und wird beim Auswählen übernommen.

### Behoben

- **Routen: großer leerer Bereich über den Eingaben.** Die Vorschlagslisten
  gaben ihren Platz nicht frei, wenn sie leer waren.
- **Routen: Der Hinweis nennt jetzt beide Wege** — Startort eintippen *oder*
  „Beste Routen überall suchen" drücken.

## v3.15.0-rc3 - 2026-09-05

> **Jetzt findet man auch, was man nicht beim Namen kennt.** An jeder Zeile
> stehen Größe und Hersteller, es gibt einen Größen-Filter, und eine gewählte
> Warengruppe wird vollständig gezeigt statt bei 40 Zeilen abzubrechen. Dazu
> zwei Ecken im Steuerungs-Reiter, an denen Knöpfe abgeschnitten wurden.

### Neu

- **Größe und Hersteller stehen an jeder Zeile.** Eine Liste aus 44
  Fantasienamen sagt niemandem etwas — „Größe 1 · Wen-Cassel" schon. So findet
  man den Quantenantrieb, der ins eigene Schiff passt.
- **Filter nach Größe.** Geschütze Größe 3, Kühler Größe 1 — was nicht
  hineinpasst, steht gar nicht erst da.

### Verbessert

- **Eine gewählte Warengruppe wird vollständig gezeigt.** Alle 87 Geschütze,
  alle 201 Helme — kein Abbruch bei 40 Zeilen mehr.
- **„… 38 weitere in dieser Gruppe" ist anklickbar** und öffnet die Gruppe.
- **Zwölf Zeilen je Gruppe** in der Übersicht statt sechs.
- Kein Hersteller-Menü mehr — der Hersteller steht an der Zeile, und die Suche
  findet ihn.

### Behoben

- **Steuerung: „Auf Werkseinstellung zurücksetzen" wurde abgeschnitten.** Der
  Knopf steht jetzt allein in einer eigenen Zeile — sichtbar, und nicht mehr
  direkt neben vier harmlosen Knöpfen.
- **Steuerung: Maus, Tastatur und Gamepad verschwanden, wenn man das Fenster
  kleiner zog.** Die Knopfreihen brechen jetzt um, statt rechts abgeschnitten
  zu werden.

## v3.15.0-rc2 - 2026-09-05

> **Läden ist jetzt zu gebrauchen.** Die Liste gliedert sich nach Warengruppe,
> die Suche findet auch Gruppennamen — tipp „Radar", und du bekommst die Radare,
> ohne zu wissen, wo sie einsortiert sind. Suchfeld und Auswahl bleiben beim
> Rollen stehen. Und **Schiffe** sind dazugekommen: Kaufpreis, Mietpreis pro Tag
> und Laderaum, nach Werft sortiert.

### Neu

- **Schiffe zum Kaufen und Mieten.** 174 Schiffe mit Kaufpreis, Tagesmiete und
  Laderaum — nach Werft gruppiert, günstigster Anbieter oben.
- **Die Suche findet auch Warengruppen.** „Radar", „Raketen", „Kühler" — du
  musst nicht wissen, ob etwas unter Schiffskomponenten oder Schiffswaffen
  liegt. Deutsche und englische Bezeichnung funktionieren beide.

### Verbessert

- **Die Liste ist nach Warengruppe gegliedert.** Statt 176 Namen am Stück
  stehen Kühler, Quantenantriebe, Kraftwerke und Schildgeneratoren mit
  Überschrift und Anzahl untereinander — von jeder Gruppe ein paar Zeilen,
  darunter wie viele noch folgen.
- **Suchfeld und Auswahlmenüs bleiben beim Rollen stehen.**
- **Die Auswahl passt zusammen.** Warengruppen, die es im gewählten Bereich
  nicht gibt, werden nicht mehr angeboten.
- **Verständlichere Bereichsnamen**: Bordelektronik statt Avionik,
  Schiffskomponenten statt Systeme, Zubehör statt Ausrüstung.

### Behoben

- **Beim Tippen verschwindet die vorige Antwort.** Vorher blieb sie stehen, und
  es sah aus, als reagiere das Suchfeld nicht.
- **Eine abgeschnittene Liste sagt es jetzt.** Vorher endete sie stumm bei 40
  Zeilen und wirkte, als gäbe es nicht mehr.

## v3.15.0-rc1 - 2026-09-04

> Der Reiter **Läden** zeigte bisher nur Teile, für die es einen Bauplan gibt.
> Wer wissen wollte, wo es Raketen, Bomben oder Railgun-Munition gibt, stand vor
> einer leeren Liste — obwohl die Läden längst bekannt waren. Jetzt steht dort,
> was tatsächlich verkauft wird: **1.528 Teile statt 893**, sortiert nach
> Bereich und Warengruppe.

### Neu

- **Läden zeigt alles Kaufbare, nicht nur Craftbares.** Raketen, Torpedorohre,
  Bomben, Waffenaufsätze, Munition — 1.528 Teile aus 38 Warengruppen. Der
  Boomtube Rocket steht jetzt mit seinen 19 Läden in Pyro da, wo man ihn sucht.
- **Zwei Auswahlmenüs statt einem**: erst der Bereich (Rüstung, Schiffswaffen,
  Systeme …), dann die Warengruppe darin. Beide auf Deutsch, größte Gruppe oben.
- Unter dem Filter steht, **wie viele Teile bereitstehen** — statt einer leeren
  Fläche, die nach einem Fehler aussieht.

### Behoben

- **Läden: Nach dem Klick auf ein Teil blieb der Bildschirm leer.** Die
  Vorschlagsliste gab ihren Platz nicht frei, die Läden wurden darunter
  gezeichnet — außerhalb des Fensters. Jetzt springt die Ansicht nach der
  Auswahl an den Anfang.
- **Teile ohne Entitäts-Kennung sind erreichbar.** Rund ein Drittel des
  Katalogs hat keine; für die gab es vorher grundsätzlich keine Ladenpreise.

## v3.14.0 - 2026-09-04

> Die größte Version bisher. Deine **Steuerung** gehört jetzt ins Werkzeug:
> Belegungen ansehen, ändern, als Profil speichern — und die Sicherung nimmt
> sie endlich mit. Dazu vier neue Antworten rund um Geld: was ein Teil im Laden
> kostet, ob Selberbauen sich lohnt, welche Handelsroute am meisten einbringt,
> und wo dein nächstes Schiff steht.
>
> Und über allem eine Regel, die vorher fehlte: Das Werkzeug sagt jetzt dazu,
> wenn es etwas nicht sicher weiß — nach einem Patch, bei alten Preisen, bei
> Lücken in den Daten.

### Neu

- **Steuerung im Werkzeug.** Welcher Stick welche Nummer hat, was darauf liegt,
  was noch frei ist — mit Klarnamen statt `v_eject`. Belegen per Knopfdruck,
  Konfliktwarnung, Zurücksetzen auf Werkseinstellung.
- **Belegung als Profil speichern.** Unter einem Namen, den du wählst, dort wo
  Star Citizen es sucht — im Spiel ladbar mit `pp_rebindkeys load <Name>`.
  Einspielen geht aus derselben Liste, ohne Dateisuche.
- **Die Sicherung nimmt deine Steuerung mit.** Aktive Belegung und alle
  Profile. Zurückgespielt wird nur, wenn du es verlangst.
- **Reiter „Läden".** Wo ein fertiges Teil im Regal steht und was es kostet,
  gezeigt wird nur, was irgendwo verkauft wird. In der Herstellung steht der
  Ladenpreis neben den Zutatenkosten — damit beantwortet sich „lohnt Bauen?"
  von selbst.
- **Reiter „Routen".** Standort, Frachtraum und Geld angeben und die
  lohnendsten Fahrten bekommen — einzeln, als Kette über bis zu vier Stationen
  oder als Rundreise. Wahlweise nach Gewinn oder kurzer Strecke. Vorgeschlagen
  von **YoshimitsuDE**.
- **Schiff statt Zahl.** Wähl dein Schiff und der Frachtraum trägt sich ein;
  dazu siehst du, wo es zu kaufen und zu mieten ist.
- **Rufpunkte, Abklingzeit, Teilbarkeit und Bauplan-Chance im Auftragstext.**
  Die Angaben lagen in den Daten, standen aber nirgends im Spiel.
  Vorgeschlagen von **Bushwick4712**.
- **Warnung nach einem Patch.** Stammen die Preise noch aus der Version davor,
  steht das dabei — mit beiden Versionsnummern.
- **Volle Lager werden angezeigt.** Ein Terminal ohne Bedarf nimmt deine
  Ladung nicht ab, auch wenn der Preis noch dransteht.

### Verbessert

- **Jede Zahl sagt, was sie ist.** Gewinn, Einsatz, verfügbare Menge — und
  woran die Menge hängt: mehr Geld, größeres Schiff oder schlicht der Vorrat
  vor Ort.
- **Auswahlmenüs überall gleich.** Suchfeld mit Vorschlägen ab zwei Buchstaben,
  Dropdowns nach Größe sortiert.

### Behoben

- **Text neben einem Symbol war schwarz auf dunklem Grund.**
- **Ausgegebene Belegungen ließen sich im Spiel nicht laden** — sie hatten
  nicht das Format, das Star Citizen für Profile erwartet.
- **Für viele Teile fehlten die Ladenpreise**, obwohl es sie im Spiel gibt.
- **Das Fehlerprotokoll meldete zwei Probleme, die es nicht gab.**

## v3.14.0-rc20 - 2026-09-04

> „Zeigt nur noch, was kaufbar ist" — und dann standen doch alle Teile da. Der
> Filter arbeitete richtig, brauchte aber eine Minute, und in der Zwischenzeit
> sagte nichts, dass er noch läuft.

### Behoben

- **In „Läden" standen weiter Teile, die nirgends verkauft werden.** Der
  Watcher sieht das beim ersten Öffnen einmal nach, und das dauert etwa eine
  Minute — bis dahin blieb die vollständige Liste stehen, ohne dass ein
  Hinweis darauf zu sehen war. Der Hinweis steht jetzt oben statt unter der
  Liste, und die Zahlen in den Auswahlmenüs werden danach berichtigt.

## v3.14.0-rc19 - 2026-09-04

> Zwei Fehler, die keine waren: Das Fehlerprotokoll meldete bei jedem Abruf
> der Preisdaten zwei erfundene Probleme. Ein Protokoll voller falscher Alarme
> liest bald niemand mehr — und der echte Fehler geht darin unter.

### Behoben

- **Das Fehlerprotokoll meldete zwei Probleme, die es nicht gab.** Bei jedem
  Abruf der Verkaufsdaten standen dort zwei Einträge über angeblich
  abgeschnittene Antworten — tatsächlich waren sie vollständig.

## v3.14.0-rc18 - 2026-09-04

> Der Auftragstext im Spiel verrät jetzt, was eine Mission einbringt und wann
> sie wieder verfügbar ist. Und der Reiter „Läden" zeigt nur noch, was es
> wirklich zu kaufen gibt — mit Schiffswaffen und FPS-Waffen als getrennte
> Gruppen.

### Neu

- **Rufpunkte, Abklingzeit, Teilbarkeit und Bauplan-Chance stehen jetzt im
  Auftragstext.** Die Angaben lagen längst in den Daten, standen aber nirgends
  im Spiel — du siehst jetzt vor dem Annehmen, was die Mission einbringt, wann
  sie wieder verfügbar ist, ob sie geteilt werden kann und wie
  wahrscheinlich ein Bauplan fällt. Vorgeschlagen von **Bushwick4712**.
- **Schiffswaffen und FPS-Waffen sind getrennte Gruppen.** Vorher standen 270
  Stück in einem Topf „Waffen" — wer ein Geschütz fürs Schiff sucht, sucht
  nicht dieselbe Liste wie jemand, der ein Gewehr braucht.

### Verbessert

- **„Läden" zeigt nur noch, was irgendwo verkauft wird.** Von 1.597 Teilen
  bleiben 893 — der Rest ist nirgends im Handel und hätte dich nur ins Leere
  klicken lassen. Beim ersten Öffnen sieht der Watcher dafür einmal nach; das
  dauert etwa eine Minute und zeigt seinen Fortschritt.
- **Die Auswahlmenüs sind nach Größe sortiert.** Die größten Gruppen standen
  alphabetisch ganz hinten und waren nur durch Rollen erreichbar — man hielt
  sie für nicht vorhanden.

## v3.14.0-rc17 - 2026-09-04

> Eine Route sagt jetzt nicht nur, was du verdienst, sondern auch was du dafür
> hinlegen musst — und woran die Menge hängt. Bei 69 von 120 SCU ist das der
> Unterschied zwischen „größeres Schiff kaufen" und „mehr Geld mitbringen".

### Neu

- **Der Einsatz steht bei jeder Fahrt.** Was du an Einkauf vorstrecken musst,
  und wie viel an dem Ort überhaupt liegt.
- **Woran die Menge hängt.** Statt nur „69 SCU" steht jetzt dabei, ob mehr
  Geld, ein größeres Schiff oder schlicht der Vorrat vor Ort die Grenze ist.

### Verbessert

- **Die Spalten sind beschriftet.** Die große Zahl ist der Gewinn — das stand
  nirgends und ließ sich leicht für den Einkaufspreis halten.
- **„Kaufen ab …" statt nur „ab …"**, damit klar ist, welcher der beiden Orte
  der Einkauf ist.

### Behoben

- **Es stand „187 von 184 Handelsposten" da** — mehr, als es gibt. Gezählt
  wurden auch Orte, die seit einer früheren Fassung im Zwischenspeicher lagen
  und gar keine Handelsposten sind.

## v3.14.0-rc16 - 2026-09-04

> Die Suche nach der besten Route zeigt ihr Ergebnis jetzt auch an — bisher
> lief sie durch und danach stand die Seite unverändert da. Dazu ein
> Systemauswahl-Menü bei den Routen, das Schiff als Suchfeld statt als
> Extrafenster, und eine Bestenliste im Verkauf, die nicht mehr leer bleibt.

### Neu

- **Systemauswahl bei „Wo stehst du gerade?".** Klapp Stanton, Pyro oder Nyx
  auf und du siehst die Handelsposten darin, ohne etwas tippen zu müssen.

### Verbessert

- **Das Schiff wählst du jetzt im Suchfeld**, nicht mehr in einem eigenen
  Fenster — mit Vorschlägen ab zwei Buchstaben, wie überall sonst im Werkzeug.
  Der Frachtraum steht in jeder Vorschlagszeile.
- **Die Umschalter für Gewinn, Stationen und Rundreise sind von Anfang an
  sichtbar.** Vorher erschienen sie erst, wenn schon ein Ort gewählt war — wer
  die Seite zum ersten Mal öffnete, sah nie, dass es sie gibt.

### Behoben

- **Die Suche nach der besten Route zeigte nichts an.** Sie sammelte alle
  Handelsposten ein und danach stand weiter „Tippe oben ein, wo du gerade
  bist" da.
- **Im Verkauf blieb die Liste „Was gerade am besten zahlt" leer.** Die
  Überschrift war da, die Zeilen fehlten.
- **Das Schiff-Fenster zeigte nur sieben von 134 Schiffen** und verschwieg den
  Rest.

## v3.14.0-rc15 - 2026-09-04

> Eine Route sagt jetzt, wo du was einkaufst — vorher stand nur das Ziel da
> und man musste sich den Rest denken. Dazu die Suche nach der besten Route
> überhaupt, und zwei Seiten, die nicht mehr leer beginnen.

### Neu

- **Die beste Route überhaupt, egal von wo nach wo.** Ein Knopf sammelt die
  Fahrten aller Handelsposten ein und zeigt die lohnendsten. Das dauert rund
  anderthalb Minuten und läuft nur, wenn du es anstößt — mit Fortschritt.
- **Der Reiter „Läden" hat jetzt Auswahlmenüs** für Art und Hersteller, wie du
  sie aus der Bauplan-Liste kennst. Ohne Suchbegriff füllen sie die Liste.
- **„Verkauf" zeigt ohne Auswahl, was gerade am besten zahlt** — die zwölf
  bestbezahlten Waren, anklickbar zum Übernehmen.

### Verbessert

- **Jeder Schritt einer Route nennt beide Orte.** „In Seraphim: 120 SCU Copper
  kaufen → verkaufen in Rat's Nest" statt nur „Copper → Rat's Nest". Über der
  Route steht zusätzlich der ganze Weg.

### Behoben

- **Nach der Ortswahl klaffte oben eine Lücke.** Die Vorschlagsliste
  verschwand, die Ansicht blieb aber stehen, wo sie war.

## v3.14.0-rc14 - 2026-09-04

> Die Ortsauswahl bei den Routen zeigt jetzt nur noch Stellen, an denen
> wirklich mit Ware gehandelt wird. Seraphim Station stand vorher mit sechzehn
> Zeilen da — fünfzehn davon waren Klamottenläden, Imbisse und Tankstellen.

### Behoben

- **In der Ortsauswahl standen Läden, Imbisse und Tankstellen.** Wer sie
  auswählte, bekam keine Route — dort gibt es nichts zu handeln. Angeboten
  werden jetzt nur noch die Stellen, die tatsächlich Ware kaufen und
  verkaufen: 184 statt 826.

## v3.14.0-rc13 - 2026-09-04

> Wähl einfach dein Schiff — der Frachtraum trägt sich dann von selbst ein.
> Und wenn du es noch nicht hast, siehst du gleich, wo es zu kaufen oder zu
> mieten ist.

### Neu

- **Schiff auswählen statt Frachtraum tippen.** 134 Schiffe mit Laderaum, die
  SCU-Zahl steht in der Liste gleich dabei. Nach der Wahl siehst du außerdem,
  wo dieses Schiff am günstigsten zu kaufen und zu mieten ist.

## v3.14.0-rc12 - 2026-09-04

> Routen können jetzt über drei oder vier Stationen gehen — und auf Wunsch
> dorthin zurückführen, wo du gestartet bist. Dazu vier Nachbesserungen an
> Stellen, die im ersten Anlauf zu wenig verrieten.

### Neu

- **Routen über mehrere Stationen, auch als Rundreise.** Wähle zwei, drei oder
  vier Stationen — und ob die Route dort enden soll, wo sie anfing. Eine
  Rundreise lässt sich wiederholen, statt dich mit leerem Laderaum irgendwo
  stehen zu lassen.

### Verbessert

- **Beträge stehen jetzt mit ihrer Einheit da.** Vorher war es eine nackte
  Zahl zwischen SCU-Mengen und Entfernungen — man konnte nur raten, was
  gemeint war.
- **Ankaufstellen sind unterscheidbar.** Eine Station hat viele Terminals, und
  die handeln mit Verschiedenem. Vorher stand achtmal derselbe Stationsname
  untereinander; jetzt steht das Terminal davor. Gesucht wird in beidem.
- **Der gewählte Ort bleibt stehen.** Er verschwand vorher aus dem Feld,
  sobald man ihn angeklickt hatte.

### Behoben

- **Für viele Teile fehlten die Ladenpreise, obwohl es sie im Spiel gibt.**
  Unsere Preisquelle führt manche Gegenstände unter einer anderen Kennung als
  das Spiel — für die wird jetzt zusätzlich über den vollständigen Namen
  gesucht. Bei den CF-Repeatern etwa haben statt zwei nun sechs von neun einen
  Preis.

## v3.14.0-rc11 - 2026-09-04

> Sag dem Watcher, wo du stehst und was in deinen Laderaum passt — und er
> sagt dir, womit sich die nächste Fahrt lohnt. Auf Wunsch gleich über zwei
> Stationen, wahlweise nach bestem Gewinn oder nach kurzer Strecke.

### Neu

- **Neuer Reiter „Routen".** Du gibst deinen Standort, deinen Frachtraum und
  dein Geld an und bekommst die lohnendsten Fahrten — einzeln oder als Kette
  über zwei Stationen. Umschaltbar zwischen bestem Gewinn und kurzer Strecke.
  Vorgeschlagen von **YoshimitsuDE**.
- **Gerechnet wird mit dem, was wirklich geht.** Nicht nur der Laderaum
  begrenzt die Menge, sondern auch der Vorrat am Kaufort und dein Geld — sonst
  stünde da ein Gewinn für eine Ladung, die es gar nicht zu kaufen gibt.

## v3.14.0-rc10 - 2026-09-04

> Bauen oder kaufen? Diese Frage beantwortet der Watcher jetzt selbst. Beim
> Aufklappen eines Bauplans steht dabei, was dasselbe Teil fertig im Laden
> kostet — und der neue Reiter **Läden** sagt dir, wo es im Regal liegt.

### Neu

- **„Fertig kaufen" in der Herstellung.** Über den Zutaten steht jetzt, was
  das Teil im Laden kostet und wo es am billigsten ist. Zusammen mit den
  Zutatenkosten darunter beantwortet sich damit von selbst, ob sich der
  Aufwand lohnt.
- **Neuer Reiter „Läden".** Namen eintippen, Teil anklicken — und du siehst
  alle Verkaufsstellen mit Preis, Ort und Zustand der Ware. Der günstigste
  steht oben.

### Verbessert

- **Zugeordnet wird über die Kennung des Gegenstands, nicht über den Namen.**
  Damit kann kein ähnlich heißendes Teil dazwischenrutschen.

## v3.14.0-rc9 - 2026-09-04

> Der Verkaufs-Reiter sagt jetzt dazu, was er nicht weiß. Nach einem Patch
> siehst du auf einen Blick, dass die Preise noch aus der Version davor
> stammen — und ein Terminal, dessen Lager volläuft, sagt es dir, bevor du
> hinfliegst.

### Neu

- **Warnung nach einem Spiel-Patch.** Star Citizen wirft mit jedem Patch
  Preise um. Stammen die Zahlen noch aus der Version davor, steht das jetzt
  dabei — mit beiden Versionsnummern, statt nur „veraltet".
- **Volle Lager werden angezeigt.** Ein Terminal, dessen Lager sich füllt oder
  schon voll ist, nimmt deine Ladung schlecht oder gar nicht mehr ab — obwohl
  der Preis noch dransteht. Das steht jetzt an der betroffenen Ware.

### Verbessert

- **Die Anzeige bleibt ruhig, wenn es nichts zu sagen gibt.** Über neun
  Zehntel aller Ankaufstellen haben Platz — dort erscheint bewusst kein
  Zeichen. Ein Hinweis, der immer da ist, wird nicht gelesen.

## v3.14.0-rc8 - 2026-09-04

> Der Weg zu deinen Profilen ist jetzt kurz: Beim Speichern siehst du, was
> schon da ist, und ein Klick übernimmt den Namen. Beim Einspielen wählst du
> dein Profil aus einer Liste, statt es im Dateisystem zu suchen.

### Neu

- **Profil einspielen ohne Suchen.** Beim Einspielen kannst du zwischen deinen
  gespeicherten Profilen wählen — anklicken genügt. Für eine Belegung, die dir
  jemand geschickt hat, bleibt der Dateiwähler daneben stehen.

### Verbessert

- **Die Namensabfrage passt jetzt zum Programm.** Sie kam vorher als grauer
  Systemdialog mit englischer Beschriftung. Jetzt hat sie dieselben Farben wie
  alles andere — und die vorhandenen Profile stehen untereinander statt in
  einer Zeile, die rechts aus dem Fenster lief. Ein Klick auf einen Namen
  übernimmt ihn.

## v3.14.0-rc7 - 2026-09-04

> Deine Belegung bleibt jetzt bei dir. Du kannst sie unter einem eigenen Namen
> als Profil speichern — dort, wo Star Citizen es sucht, und im Spiel mit einer
> Zeile wieder ladbar. Und die große Sicherung nimmt sie endlich mit: die
> aktive Belegung und jedes gespeicherte Profil.

### Neu

- **Belegung als Profil speichern, mit eigenem Namen.** Das Profil landet dort,
  wo Star Citizen es sucht — im Spiel zu laden mit `pp_rebindkeys load <Name>`.
  Bisher entstand nur eine Kopie, die man von Hand zurückschieben musste.

### Verbessert

- **Die Sicherung nimmt jetzt auch deine Steuerung mit** — die aktive Belegung
  und alle gespeicherten Profile. Zurückgespielt wird sie nur, wenn du es
  ausdrücklich verlangst; die aktive Belegung sogar nur auf gesonderte
  Nachfrage, und der alte Stand wird vorher zur Seite gelegt.

### Behoben

- **Eine ausgegebene Belegung ließ sich im Spiel nicht laden.** Die Datei hatte
  nicht das Format, das Star Citizen für Profile erwartet. Umgekehrt wird eine
  eingelesene Belegung jetzt ebenfalls richtig umgesetzt.
- **Belegungsprofile wurden übersehen, wenn der Ordner in zwei Schreibweisen
  vorlag.** Auf manchen Installationen gibt es `controls` und `Controls`
  nebeneinander; die Profile aus beiden werden jetzt zusammengeführt.

- **Text neben einem Symbol war schwarz auf dunklem Grund und dadurch kaum zu
  lesen.** Sichtbar im Herkunfts-Block eines Bauplans an der Zeile „n weitere
  Wege zu diesem Bauplan". Betroffen war jede Zeile, die ein Symbol mit einem
  Wort daneben zeigt.

## v3.14.0-rc6 - 2026-09-04

> Ein Fehler, der die halbe Werkseinstellung verschluckt hat: Wer eine Aktion
> auf den Stick legte, verlor in der Anzeige ihre Taste. Scheinwerfer,
> Respawn, Hocken und die linke Maustaste standen dadurch unter „noch nicht
> belegt", obwohl sie längst belegt sind.

### Behoben

- **Eine eigene Belegung verdrängte die Werkseinstellung auf allen Geräten
  statt nur auf dem eigenen.** Das Spiel macht es anders: Legst du „Respawn"
  auf einen Stick-Knopf, bleibt die Taste `F` trotzdem aktiv. Jetzt auch hier.
  Die Gesamtansicht zeigt dadurch **572 statt 326** Belegungen, und die Liste
  „noch nicht belegt" ist von 444 auf 310 geschrumpft — der Rest war nie frei.

## v3.14.0-rc5 - 2026-09-04

> Sichern, einspielen, zurücksetzen: Deine Belegung lässt sich jetzt als Datei
> wegschreiben und wieder einlesen — den Umweg über die Spielkonsole brauchst
> du dafür nicht mehr.

### Neu

- **Belegung sichern und einspielen.** Als `actionmaps.xml` zum Aufheben oder
  Weitergeben, oder als **CSV-Liste** zum Nachschlagen und Ausdrucken. Bisher
  ging das nur über `pp_rebindkeys export` in der Spielkonsole.
- **Auf Werkseinstellung zurücksetzen.** Ein Knopf, rot und mit ausdrücklicher
  Rückfrage, die auch sagt, wie viele eigene Belegungen betroffen sind.
  Totzonen, Kurven und Empfindlichkeit bleiben dabei unangetastet — das sind
  Geräteeinstellungen, keine Belegung. Vorher entsteht eine Sicherung.

### Verbessert

- **„X-Achse" statt „Achse X"** — im Deutschen herum, wie man es sagt.

## v3.14.0-rc4 - 2026-09-04

> Die Liste liest sich jetzt wie ein Satz statt wie ein Datenauszug: Statt
> `js2 · x · v_boost` steht dort der Name deines Sticks, „Achse X" und
> „Boost". Und die 444 Aktionen, für die es ab Werk keine Taste gibt, sind
> jetzt überhaupt erreichbar.

### Neu

- **Aktionen ohne jede Belegung** haben eine eigene Ansicht bekommen — *Noch
  nicht belegt*. Ohne sie kam man an sie nicht heran: Was nirgends belegt ist,
  stand in keiner Liste, und was in keiner Liste steht, kann man auch nicht
  anklicken, um es zu belegen. Betrifft **444 Aktionen** — Emotes, Bergbau-
  Feinheiten, Notfallbefehle.

### Verbessert

- **Der Gerätename steht in der Liste, nicht `js1`.** Die Nummer sagt nur dem
  Spiel etwas; wer davorsitzt, will wissen, ob das der linke oder der rechte
  Stick ist.
- **Eingaben im Klartext.** Aus `x` wird „Achse X", aus `button23` „Knopf 23",
  aus `hat1_up` „Hut 1 ↑", aus `lshift` „Umschalt links". Wichtig bei den
  Achsen: `x` allein las sich wie die Taste X.
- **Mehr Aktionen mit Namen.** Fehlt die deutsche Bezeichnung, wird jetzt die
  englische genommen statt gar keine. Für die 382 Aktionen, denen das Spiel
  selbst keinen Namen gibt, steht ein aufbereiteter Name da (`v_boost` →
  „Boost") — grau, damit der Unterschied zu einer echten Bezeichnung sichtbar
  bleibt.
- Dieselbe Belegung erscheint nicht mehr doppelt, wenn die Aktion in mehreren
  Gruppen des Spiels steht.

## v3.14.0-rc3 - 2026-09-04

> Jetzt kannst du auch belegen: Zeile anklicken, Knopf oder Taste drücken,
> übernehmen. Stick, Tastatur und Maus gleichermaßen — und wenn die Eingabe
> schon vergeben ist, steht das vorher da statt hinterher im Gefecht.

### Neu

- **Belegen per Knopfdruck.** Eine Zeile in der Liste anklicken, dann die
  Taste oder den Knopf drücken, den du haben willst — die Nummer musst du
  nicht kennen. Erkannt werden Joystick-Knöpfe und -Achsen, Tastatur, Maus
  und Mausrad.
- **Warnung bei doppelter Belegung.** Liegt auf der Eingabe schon etwas
  anderes, steht das im Fenster, **bevor** du übernimmst. Doppelt belegen
  darfst du trotzdem — es ist manchmal gewollt.
- **Belegung entfernen.** Auch das kennt das Spiel als eigenen Zustand: Eine
  entfernte Belegung bleibt entfernt und wird nicht durch die
  Werkseinstellung ersetzt.

### Verbessert

- Vor jeder Änderung an der Belegungsdatei entsteht eine Sicherung daneben.
  Der Rückweg ist ein Umbenennen, kein Neuaufbau der ganzen Steuerung.

## v3.14.0-rc2 - 2026-09-04

> Die Joystick-Seite spricht jetzt Klartext: Statt `v_eject` steht dort
> „Schleudersitz", und zwar in der Sprache, in der du das Werkzeug bedienst.
> Tastatur, Maus und Gamepad sind mit dabei, und du kannst zwischen deinen
> eigenen Änderungen, der Werkseinstellung und beidem zusammen umschalten.

### Neu

- **Aktionen im Klartext, deutsch und englisch.** Die Belegungsliste zeigt
  nicht mehr `v_eject`, sondern „Schleudersitz" bzw. „Eject" — je nachdem,
  welche Sprache im Werkzeug eingestellt ist (nicht im Spiel). Die
  Bezeichnungen kommen aus dem Spiel selbst, es wird nichts übersetzt und
  nichts geraten: Wo das Spiel keinen Namen vergibt, steht weiter der
  technische. Gesucht wird über beides.
- **Tastatur, Maus und Gamepad in derselben Liste.** Nachschlagen, welche
  Taste was tut, ohne ins Spiel zu wechseln. *Gewünscht von Morkhan.*
- **Drei Ansichten zum Umschalten** — *Von mir geändert* · *Alles* ·
  *Werkseinstellung*. Das beantwortet zwei verschiedene Fragen: „was habe ich
  umgestellt" und „was tut diese Taste eigentlich". Eigene Belegungen sind in
  der Gesamtansicht als solche gekennzeichnet.

### Behoben

- **Im Suchfeld ging nach jedem Buchstaben der Eingabezeiger verloren** — man
  musste für jeden weiteren Buchstaben neu hineinklicken. Die Seite baute sich
  bei jedem Tastendruck komplett neu auf, samt des Feldes, in das gerade
  getippt wurde.

## v3.14.0-rc1 - 2026-09-04

> Neu dabei: eine Seite für deine Joysticks. Sie zeigt, welcher Stick welche
> Nummer hat, ob deine Belegung noch auf ein Gerät zeigt, das wirklich da ist —
> und was eigentlich auf welchem Knopf liegt. Alles direkt aus den Dateien des
> Spiels, für jeden Stick, ohne dass irgendein Gerät vorher eingepflegt werden
> muss.

### Neu

- **Joysticks** — neuer Reiter unter „Einstellungen". Drei Dinge auf einer
  Seite:
  - **Welcher Stick ist welche Nummer.** Star Citizen merkt sich Belegungen an
    einer Nummer (`js1`, `js2`), nicht am Gerät. Die Seite stellt beides
    nebeneinander: was das Spiel zuletzt verbunden hat, und was in deiner
    `actionmaps.xml` steht.
  - **Ist noch alles da?** Fehlt ein belegtes Gerät, steht es rot in der Liste.
    Meldet sich eines unter neuer Kennung — anderer Anschluss, neue Firmware,
    Austauschgerät —, lässt sich seine alte Belegung auf Knopfdruck übernehmen.
    Vorher entsteht immer eine Sicherung neben der Originaldatei.
  - **Was liegt auf welchem Knopf.** Die komplette Belegung als durchsuchbare
    Liste, nach Gerät filterbar. Das geht für **jeden** Stick, jedes Pedal,
    jedes Gamepad — es muss kein Gerät vorher bekannt sein.

### Verbessert

- Die Geräteliste kommt aus dem Startprotokoll des Spiels statt aus einer
  Geräteabfrage des Systems. Damit stimmt sie unter Windows und Linux
  gleichermaßen und braucht kein einziges Zusatzpaket.

## v3.13.3 - 2026-09-04

> Zwei Dinge, die im Alltag stören: Aufträge, die als laufend stehen blieben
> obwohl sie längst weg waren, und ein Overlay, das bei jedem Start kleiner
> wurde.

### Behoben

- **Aufträge blieben als laufend stehen, obwohl sie weg waren.** Nimmt ein
  anderer Spieler einen Auftrag weg, den du gerade angenommen hast, meldet das
  Spiel dazu keinen Abschluss — es schreibt das Ende nur in eine technische
  Zeile. Der Watcher hat sie bisher nicht als Ende gewertet, und der Auftrag
  stand für den Rest der Sitzung im Overlay. Solche stillen Enden werden jetzt
  erkannt, über die Kennung des Auftrags.
- **Das Auftrags-Protokoll unterscheidet jetzt abgeschlossen und abgebrochen.**
  Weil die stillen Enden auch den Grund mitbringen, steht bei einem
  abgebrochenen Auftrag nicht mehr „läuft" oder „nicht mehr offen", sondern
  **abgebrochen**. An einem echten Protokoll mit 400 Durchläufen wurden dadurch
  60 Einträge richtiggestellt.
- **Das Overlay wurde bei jedem Start kleiner.** Wer eine feste Bildschirmecke
  eingestellt hat, bekam es beim Start auf die Mindestgröße gestaucht — aus
  620×316 wurden 564×150. Die gemerkte Größe gilt wieder.

## v3.13.2 - 2026-09-04

> Zwei Stellen, an denen das Werkzeug stillschweigend aufhörte, aktuell zu
> sein: Die Häkchen in den Auftragstexten folgen jetzt deinem Bestand, und das
> Auftrags-Protokoll wächst mit, statt nur beim Programmstart zu wachsen.

### Behoben

- **Die Häkchen in den Auftragstexten blieben stehen, wenn dein Bestand
  wuchs.** Neu geschrieben wurde bisher nur bei einer neuen Übersetzung, neuen
  Vertragsdaten oder wenn ein Spiel-Patch die Datei ersetzt hat — dein eigener
  Bestand stand nicht auf der Liste. Ab dem ersten Bauplan, den du danach
  freigeschaltet hast, zeigte das Spiel also zu wenige Häkchen, ohne dass etwas
  darauf hingewiesen hätte. Jetzt merkt sich das Werkzeug den Stand deines
  Bestands und schreibt neu, sobald er sich ändert.
  ⚠ Damit die neuen Häkchen im Spiel ankommen, musst du dich einmal neu
  einloggen — Star Citizen liest die Texte nur beim Anmelden.
- **Das Auftrags-Protokoll wuchs nur beim Programmstart.** Wer den Watcher
  morgens startet und mittags einen Auftrag abgibt, fand ihn dort nicht. Die
  Seite liest jetzt bei jedem Öffnen nach.

## v3.13.1 - 2026-09-04

> Das Werkzeug startet spürbar schneller — je mehr Baupläne du hast, desto
> deutlicher. Dazu findet es jetzt auch die Baupläne wieder, deren Namen von
> MrKrakens StarStrings umgeschrieben wurden.

### Verbessert

- **Der Start dauert nicht mehr Sekunden.** Beim Hochfahren wird der Bestand
  einmal gegen den Katalog geprüft — dabei wurde die Katalogdatei für **jeden
  einzelnen Bauplan** neu von der Platte gelesen. Bei 406 Bauplänen waren das
  3,6 Sekunden bei jedem Start, ohne dass sich etwas änderte. Jetzt sind es
  11 Millisekunden. Wer wenige Baupläne hat, merkt es kaum; wer viele hat,
  deutlich.

### Behoben

- **Baupläne galten als „nicht im Katalog", wenn StarStrings im Einsatz ist.**
  MrKrakens Übersetzung stellt Klasse, Größe und Gütegrad vor den Namen
  (`Ind/2/B Citadel`), während der Katalog `Citadel` kennt — der Bauplan fand
  sich dann nicht wieder. Betrifft 465 Gegenstände: Kühler, Schilde und
  Kraftwerke.
  Gemeldet von Haldjas

### Dank

- **Haldjas** — für den Bericht, aus dem beide Punkte kamen. Der zweite hätte
  ohne seinen Hinweis, dass er StarStrings benutzt, eine falsche Ursache
  bekommen.

## v3.13.0 - 2026-09-04

> Der meistgewünschte Knopf ist da: **Sicherung**. Alles, was nur du hast, in
> eine einzige Datei — und mit demselben Knopf wieder zurück. Gedacht für den
> Rechnerwechsel: Datei auf den Stick, am neuen Rechner einlesen,
> weiterspielen.

### Neu

- **Sicherung** (neuer Knopf oben, neben „Einrichtung starten"). Alles, was nur
  du hast, in **eine Datei**: Bauplan-Bestand, Werkstatt-Lager, Handelslager,
  Auftrags-Protokoll, Merkliste und Einstellungen. Derselbe Knopf spielt eine
  solche Datei auch wieder ein — gedacht für den Rechnerwechsel: Datei auf den
  Stick, am neuen Rechner einlesen, weiterspielen.
  Die heruntergeladenen Nachschlagewerke bleiben draußen, die holt sich das
  Programm von allein zurück; die Sicherung bleibt dadurch klein.
  Beim Einspielen wird der bisherige Stand vorher zur Seite gelegt, und Pfade
  des alten Rechners werden geleert, damit das Programm am neuen Ort selbst
  sucht statt ins Leere zu zeigen.

## v3.12.0 - 2026-09-04

> Neu ist das **Auftrags-Protokoll**: Es zeigt dir, welche Aufträge du wann
> gespielt hast, wie oft — und welcher Bauplan dabei herauskam. Damit ist die
> Frage beantwortet, die sich irgendwann jeder stellt: Welcher Auftrag war das
> nochmal, bei dem der Helm kam? Es ist beim ersten Start schon gefüllt, denn
> die aufgehobenen Protokolle des Spiels reichen Wochen zurück.
>
> Dazu geht die Bauplan-Liste jetzt deutlich schneller auf.

### Neu

- **Auftrags-Protokoll** (neuer Reiter unter „Baupläne"). Der neueste Auftrag
  steht oben, ein Suchfeld findet über den Namen. Kam bei einem Auftrag ein
  Bauplan heraus, steht er darunter. Am Ende siehst du, wie oft du denselben
  Auftrag schon gefahren bist.
- **Beim ersten Start schon gefüllt.** Die aufgehobenen Protokolle des Spiels
  werden einmal durchgesehen — du siehst also sofort die letzten Wochen. Danach
  wächst es mit und bleibt stehen, auch wenn das Spiel seine eigenen Protokolle
  längst gelöscht hat.
- **Das Protokoll wandert in die Ablage** — neben Bestand und den übrigen
  Listen. Wer seine Daten sichert, hat es dabei.

### Verbessert

- **Die Bauplan-Liste geht schneller auf** — spürbar bei großen Beständen.
  Gemeldet von Haldjas

### Behoben

- **Aufträge blieben für immer auf „läuft".** Sie gelten jetzt als **nicht mehr
  offen**, sobald eine spätere Spielsitzung sie nicht mehr kennt.
- **Baupläne hingen am falschen Auftrag.** Ein Auftrag gibt höchstens einen
  Bauplan her; scheinbar laufende alte Aufträge zogen trotzdem jeden neuen Fund
  an sich. Ein Bauplan geht jetzt nur noch an einen Auftrag, der in derselben
  Sitzung wirklich lief — und lieber an gar keinen als an den falschen.
- **Fremde Kennzeichen standen mitten im Auftragsnamen.** Sie stammen von
  anderen Übersetzungswerkzeugen und werden jetzt entfernt.
- **Lange Auftragsnamen wurden rechts abgeschnitten** — sie brechen jetzt um,
  ebenso die Bauplan-Zeile darunter.
- **Ein selbst gewählter Ablage-Ordner ging beim Neustart verloren.** Die
  Umstellung wurde gespeichert, aber an einer Stelle, die beim Start nicht
  gelesen wird.

### Dank

- **Haldjas** — für den Hinweis auf die hakende Bauplan-Liste, aus dem am Ende
  dieser ganze Bereich entstanden ist.

## v3.12.0-rc4 - 2026-09-04

> **Testfassung.** Das Auftrags-Protokoll zeigte Aufträge als laufend an, die
> längst vorbei waren — und weil sie scheinbar liefen, sammelten sie jeden
> später gefundenen Bauplan ein. Beides ist behoben, das Protokoll wird beim
> ersten Start einmal neu aufgebaut.

### Behoben

- **Aufträge blieben für immer auf „läuft".** Ein Auftrag ohne Ende im
  Protokoll stand dort dauerhaft als laufend, teils seit Monaten. Er gilt jetzt
  als **nicht mehr offen**, sobald eine spätere Spielsitzung ihn nicht mehr
  kennt — das Spiel meldet beim Einloggen jeden noch laufenden Auftrag erneut.
- **Baupläne hingen am falschen Auftrag.** Ein Auftrag gibt höchstens einen
  Bauplan her; die scheinbar laufenden alten Aufträge zogen trotzdem jeden
  neuen Fund an sich. Ein Bauplan geht jetzt nur noch an einen Auftrag, der in
  derselben Sitzung wirklich lief und noch keinen hat — und lieber an gar
  keinen als an den falschen.
- **Das Protokoll wird einmalig neu aufgebaut**, damit die alten
  Falschzuordnungen verschwinden. Das dauert beim ersten Start ein paar
  Sekunden länger.

## v3.12.0-rc3 - 2026-09-04

> **Testfassung.** Das Auftrags-Protokoll liest sich jetzt sauber: Fremde
> Kennzeichen verschwinden aus den Namen, und lange Auftragsnamen werden nicht
> mehr am rechten Rand abgeschnitten.

### Behoben

- **Im Auftrags-Protokoll standen Kennzeichen mitten im Auftragsnamen** — etwa
  `Blackbox Retrieval <EM4>[BP]?</EM4>`. Sie stammen von anderen
  Übersetzungswerkzeugen, die dieselben Aufträge markieren. Sie werden jetzt
  entfernt, auch rückwirkend in einem bereits geführten Protokoll.
- **Lange Auftragsnamen wurden rechts abgeschnitten.** Namen wie „Verified
  Bounty: … | HRT (Großes Mehrbesatzungsschiff, mittlere Unterstützung)" brechen
  jetzt um, ebenso die Bauplan-Zeile darunter, wenn bei einem Auftrag mehrere
  Baupläne herauskamen. Beides passt sich der Fensterbreite an.

## v3.12.0-rc2 - 2026-09-04

> **Testfassung.** Nachbesserung an rc1: Das Auftrags-Protokoll blieb leer,
> wenn man es gleich nach dem Start öffnete.

### Behoben

- **Das Auftrags-Protokoll blieb leer.** Beim Start werden die aufgehobenen
  Protokolle des Spiels erst eingelesen — wer die Seite in diesem Moment
  öffnete, sah „noch kein Auftrag" und danach nie wieder etwas anderes. Sie
  frischt sich jetzt bei jedem Öffnen auf.
  Betrifft alle, die rc1 ausprobiert haben.

## v3.12.0-rc1 - 2026-09-04

> **Testfassung.** Neu ist das Auftrags-Protokoll: Es zeigt dir, welche
> Aufträge du wann gespielt hast, wie oft — und welcher Bauplan dabei
> herauskam. Rückmeldung gern über den Fehlerbericht im Programm.

### Neu

- **Auftrags-Protokoll** (neuer Reiter unter „Baupläne"). Der neueste Auftrag
  steht oben, ein Suchfeld findet über den Namen. Laufende Aufträge zeigen
  ihren Stand („3 von 5 Zielen"), beendete stehen in einer Zeile. Kam bei einem
  Auftrag ein Bauplan heraus, steht er darunter — die Antwort auf „welcher
  Auftrag war das nochmal, bei dem der Helm kam?".
- **Es ist beim ersten Start schon gefüllt.** Die aufgehobenen Protokolle des
  Spiels werden einmal durchgesehen; du siehst also sofort die letzten Wochen.
  Danach wächst es mit und bleibt stehen, auch wenn das Spiel seine
  Protokolle längst gelöscht hat.
- **Das Protokoll wandert in die Ablage** — neben Bestand und den übrigen
  Listen. Wer seine Daten sichert, hat es dabei.

### Behoben

- **Die Bauplan-Liste geht schneller auf.** Betrifft alle, bei denen es beim
  Öffnen spürbar gehakt hat.
  Gemeldet von Haldjas

## v3.11.0 - 2026-09-03

> **Wer seinen LIVE-Ordner in HOTFIX umbenennt, wird nicht mehr im Stich
> gelassen.** Kommt eine ausgebesserte Fassung neben LIVE, lädt kaum jemand das
> Spiel neu — man benennt den vorhandenen Ordner um, damit der RSI Launcher nur
> die Unterschiede holt. Damit war der eingetragene Spielordner weg, und der Watcher
> meldete „Star Citizen nicht gefunden", obwohl in den Einstellungen ein Pfad
> steht. Jetzt fällt ihm das auf und er fragt kurz nach.

### Neu

- **Der Watcher merkt, wenn dein Spielordner umgezogen ist.** Ist der
  eingetragene Ordner weg und liegt ein anderer Spielkanal daneben, kommt kurz
  nach dem Start eine Frage: umstellen oder beim Alten lassen. Bei mehreren
  Kanälen siehst du sie alle mit dem Zeitpunkt, an dem dort zuletzt gespielt
  wurde — der zuletzt bespielte steht oben. Gefragt wird **einmal je
  Programmstart**; wer „Jetzt nicht" wählt, hat Ruhe.
  Gemeldet von Haldjas

### Behoben

- **Ein HOTFIX-Spielordner wurde nicht gefunden.** Wer seinen Ordner umbenannt
  hatte, um nur die Unterschiede zu laden, bei dem fand der Watcher das Spiel
  von allein nicht mehr — keine Baupläne, keine Protokolle. Von Hand ausgewählt
  hat der Ordner immer funktioniert.
  Betrifft alle, die auf einer ausgebesserten Fassung spielen.
  Gemeldet von Haldjas
- **Ein Spielordner direkt neben dem eingetragenen wurde übersehen.** Betrifft
  alle, die Star Citizen nicht am Standardort installiert haben.
- **Im Einrichtungsassistenten standen unlesbare Knopfbeschriftungen.** In
  Schritt 4 von 5 und in den Einstellungen unter „Angaben im Spiel" waren die
  drei Knöpfe zur Textquelle nicht beschriftet, sondern zeigten interne Namen.
  Betrifft alle seit dem 26. August.
  Gemeldet von Haldjas

### Dank

- **Haldjas** — für den Fund der falschen Beschriftungen im
  Einrichtungsassistenten und dafür, dass er den umbenannten Spielordner so
  genau geschildert hat, dass daraus zwei Fehler und eine neue Funktion wurden.

## v3.10.0 - 2026-09-03

> **Die Raffinerie verrät dir vorher, welche Methode sich lohnt.** Neun
> Verarbeitungsmethoden stehen im Terminal zur Auswahl, und zu jeder zeigt das
> Spiel eine einzige dürre Zeile — vergleichen kann man nur durch Durchklicken.
> Der Bergbau-Bereich fragt dich stattdessen, was dir wichtig ist, und nennt
> die Methode. Zwei der neun lohnen sich übrigens nie.

### Neu

- **Welche Verarbeitungsmethode?** Im Bereich Bergbau: Wähle, was dir am
  wichtigsten ist — Ertrag, Kosten oder Geschwindigkeit — und was danach
  kommt. Du bekommst eine der neun Methoden genannt, dazu alle neun im
  Vergleich.
- **Zwei Methoden werden ausdrücklich abgeraten.** `Dinyx Solventation` und
  `XCR Reaction` werden von einer anderen in jeder Hinsicht geschlagen. Das
  rechnet das Werkzeug selbst aus.
- Die Empfehlung braucht **kein Netz** und keine geladenen Bergbaudaten.

### Verbessert

- Der Raffinerie-Vergleich je Erz ist jetzt richtig beschrieben: Er vergleicht
  die **Stationen**, nicht die Methoden.

## v3.9.8 - 2026-09-03

> **Mein Lager zeigt wieder alles an.** Wer den Bereich „Raffinerie-Ausbeute
> eintragen" aufgeklappt hatte, bekam die Seite beim nächsten Öffnen nur noch
> halb zu sehen — die Liste der eingetragenen Posten fehlte. Die Daten waren
> nie betroffen, nur die Anzeige.

> [!important]
> Betrifft alle Fassungen seit v3.4.1. Wenn deine Lager-Liste leer aussah,
> obwohl Posten eingetragen sind: Sie waren immer da. Nach dem Update sind sie
> wieder sichtbar, ohne dass du etwas tun musst.

### Behoben

- **Die Lager-Seite brach beim Aufbau ab, wenn der Raffinerie-Bereich
  aufgeklappt war.** Ein Ja/Nein-Wert wurde als Dateipfad gelesen; das warf
  einen Fehler und riss den Rest der Seite mit. Zuklappen half nicht, weil eine
  Seite nur einmal gebaut wird — erst ein Neustart brachte sie zurück.

## v3.9.7 - 2026-09-03

> **Aufträge verraten ihre Baupläne zuverlässiger.** Mehrteilige Auftragsreihen
> zeigten die Bauplan-Angabe bisher nur am ersten Schritt — wer im Spiel einen
> späteren aufschlug, fand dort nichts, obwohl es etwas zu holen gab. Jetzt
> trägt jeder Schritt seine Liste. Dazu bleibt der grüne Streifen nach dem
> Start dort, wo das Overlay wirklich sitzt, und die Herstellung sagt endlich,
> warum ihre Kopfzahl manchmal kleiner ist als der eigene Bestand.

### Behoben

- **Der grüne Streifen blieb nach dem Start in der alten Ecke zurück.** Das
  Overlay wanderte an seinen Platz, der Streifen nicht — er stand dann an einer
  Stelle, an der nichts mehr war, und öffnete das Fenster anderswo. Trat nur
  beim ersten Start nach einem Eckenwechsel auf. Gemeldet von Haldjas (pr0)
- **Bei mehrteiligen Auftragsreihen stand die Bauplan-Angabe nur am ersten
  Schritt.** Wer im Spiel einen späteren Schritt aufschlug, sah dort nichts
  davon — obwohl das Overlay den Bauplan meldete. Betrifft die
  Battaglia-Reihen; die Angabe steht jetzt an jedem Schritt.

### Verbessert

- **Die Herstellung sagt jetzt, wenn Baupläne unklar sind.** Trägt ein Bauplan
  einen Namen, den mehrere Gegenstände führen, zählt er bewusst nicht als
  herstellbar — die Kopfzahl war dadurch kleiner als der eigene Bestand, ohne
  dass etwas darauf hinwies. Sie nennt die unklaren jetzt daneben.

## v3.9.6 - 2026-09-03

> **Das Fenster gehorcht wieder.** Wer es einmal in die Breite gezogen hatte,
> bekam es hinterher nicht mehr niedriger — die Höhe von gerade eben galt ab
> da als Untergrenze. Breite und Höhe lassen sich jetzt wieder unabhängig
> voneinander einstellen.

### Behoben

- **Das Fenster liess sich nicht mehr niedriger ziehen, nachdem es einmal
  breiter geworden war.** Öffnete man eine Seite, deren Knopfreihe mehr Platz
  brauchte, galt ab da die aktuelle Fensterhöhe als Mindesthöhe.

## v3.9.5 - 2026-09-02

> **Weniger Warten, und die Auswahlfelder sitzen wieder.** Das Fenster öffnet
> sich spürbar schneller — es baut nur noch die Seite, die du angefordert
> hast, und zeigt sich erst, wenn sie fertig ist. Dazu drei Fehler weniger:
> weisse Titelleisten, Auswahllisten am Bildschirmrand und eine Bauplan-Liste,
> die sich beim ersten Öffnen Zeit liess.

### Verbessert

- **Die Einstellungen gehen spürbar schneller auf.** Das Fenster baute bisher
  immer zuerst die Bauplan-Liste auf und blendete sie sofort wieder aus — auch
  wenn eine ganz andere Seite gewollt war. Jetzt entsteht nur noch die Seite,
  die man angefordert hat. Gemeldet von Haldjas (pr0)
- **Das Fenster erscheint fertig**, statt sich vor den Augen aufzubauen.
  Gemeldet von Haldjas (pr0)

### Behoben

- **Windows: Der Watcher schrieb die Textdatei des Spiels mit anderen Zeilenenden zurück.** Dadurch änderte sich jede Zeile der Datei, obwohl inhaltlich nichts anders war — auch Kennzeichnungen anderer Werkzeuge waren davon betroffen. Der Inhalt selbst blieb immer unangetastet.
- **Auswahllisten klappten am linken Bildschirmrand auf** statt unter dem Feld.
- **Die Bauplan-Liste liess sich beim ersten Öffnen Zeit.** Sie fragte für
  jeden Bauplan einzeln beim Dateisystem nach, statt einmal nachzusehen.
  Gemeldet von Haldjas (pr0)
- **Die Titelleiste des Hauptfensters blieb weiss**, waehrend andere Fenster
  eine dunkle bekamen. Betroffen war je nach Zeitpunkt mal das eine, mal ein
  anderes Fenster; einmal hell, blieb es hell, bis das Programm neu startete.

## v3.9.4 - 2026-09-02

> **Zwei Nachbesserungen an den Ecken.** Die gewählte Ecke wirkt jetzt auch beim
> Start, und das Overlay legt sich nicht mehr hinter die Taskleiste.

### Behoben

- **Die gewählte Ecke wurde beim Start übergangen.** Das Overlay stand nach
  jedem Start wieder dort, wo es zuletzt war; die Einstellung griff erst, wenn
  man einmal ein- und ausklappte. Gemeldet von Haldjas (pr0)
- **Das Overlay legte sich in einer unteren Ecke hinter die Taskleiste.** Damit
  war der schmale grüne Streifen kaum zu treffen, und das Aufblenden bei
  Mausberührung ging ins Leere. Gerechnet wird jetzt mit der nutzbaren
  Bildschirmfläche statt mit der gesamten. Gemeldet von Haldjas (pr0)

### Verbessert

- **Der Fehlerbericht zeigt, wie lange jede Seite zum Aufbauen braucht** — und
  nennt die genaue Tk-Fassung statt nur der Hauptversion. Wer einen trägen
  Fensteraufbau meldet, liefert damit gleich die Zahlen mit, an denen sich die
  Ursache festmachen lässt.

## v3.9.2 - 2026-09-02

> **Das Overlay bleibt da, wo du es hinlegst.** Wer es in eine Ecke legte und
> zuklappte, hatte je nach Ecke nichts mehr davon — es stand außerhalb des
> Bildschirms und meldete nichts. Dazu überlebt der Bauplan-Block jetzt die
> Läufe von Smart Citizen.

> [!important]
> **Kommst du in einer älteren Fassung nicht mehr an dein Overlay?** Standen
> „Mausklicks durchreichen" und eine der Ecken oben rechts, unten links oder
> unten rechts zusammen an, rutschte das eingeklappte Overlay aus dem Bild —
> mitsamt dem Schloss, dem einzigen Rückweg. Diese Fassung installieren und neu
> starten genügt.

### Neu

- **Ein eingeklapptes Overlay meldet neue Baupläne.** Es klappt bei einem Fund
  auf und nach der eingestellten Zeit wieder zu. Vorher gab es nur den Ton.

### Verbessert

- **Die Titelleiste hängt an der Seite, die zur Ecke passt.** Liegt das Overlay
  unten, sitzt sie unten. Gemeldet von Haldjas (pr0)
- **Der Ziehgriff zeigt mit einem Pfeil dorthin, wohin du ziehen kannst** — und
  verdeckt die Statuszeile nicht mehr.
- **Ein Eckenwechsel wirkt sofort**, auch im Aufblend-Betrieb.

### Behoben

- **Das eingeklappte Overlay stand in drei von vier Ecken außerhalb des
  Bildschirms.** Gemeldet von Haldjas (pr0)
- **Der Bauplan-Block überlebt Smart Citizen.** Wer beide Werkzeuge benutzt,
  verlor bei jedem dessen Läufe alle eingetragenen Baupläne.
- **Die Fenstergröße ließ sich in einer unteren oder rechten Ecke nicht mehr
  ändern** — gezogen wurde gegen den Bildschirmrand.
- **Zurücksetzen ohne Merkdatei funktioniert wieder.** Wer sie verlor, bekam den
  Bauplan-Block nie wieder aus der Übersetzungsdatei heraus.
- **Der Schalter „Mausklicks durchreichen" zeigte den alten Zustand**, wenn das
  Schloss am Overlay benutzt wurde.
- **Die gewählte Ecke wirkte erst beim Klappen**, nicht schon beim Start.
- **Im Suchfeld der Bauplan-Liste ließ sich nichts eintippen.**
- **Zwei Patches hießen im Filter beide „4.10.0".**
- **Der Hinweis auf eine Testfassung führte zur falschen Datei.**

## v3.9.2-rc12 - 2026-09-02

Der Griff zum Größerziehen zeigt jetzt dorthin, wo Platz ist, verdeckt keinen
Text mehr und ist ein richtiges Symbol statt eines Schriftzeichens. Und wer im
Aufblend-Betrieb die Ecke wechselt, sieht den grünen Streifen sofort umziehen.

### Behoben

- ⭐ **Ein Eckenwechsel wirkt sofort, auch im Aufblend-Betrieb.** Dort ist das
  Overlay versteckt und nur der grüne Streifen zu sehen — der blieb aber an der
  alten Stelle stehen, bis man einmal mit der Maus darüberfuhr. Er zieht jetzt
  im selben Moment mit, in allen vier Ecken.
- **Der Ziehgriff zeigt in die Richtung, in die man zieht.** Er stand fest auf
  einem Dreieck nach unten rechts und wies damit in drei von vier Ecken gegen
  den Bildschirmrand — also dorthin, wo es nichts zu ziehen gibt.
- **Der Ziehgriff verdeckt keinen Text mehr.** In einer unteren Ecke sitzt er
  oben und lag damit auf der Statuszeile: Aus „405 Baupläne" wurde „5
  Baupläne". Die Zeile rückt jetzt auf der Seite ein, an der er sitzt.

### Geändert

- **Der Ziehgriff ist ein Symbol aus dem Icon-Satz**, kein Schriftzeichen mehr.
  Getippte Zeichen sehen auf jedem System anders aus und ignorieren teils die
  eingestellte Farbe; im Programm gilt dafür längst dieselbe Regel wie für alle
  anderen Symbole. Es sind vier Pfeile, einer je Zugrichtung.

## v3.9.2-rc11 - 2026-09-02

Das Overlay lässt sich in jeder Ecke wieder größer ziehen, und der grüne Griff
im Aufblend-Betrieb sitzt endlich dort, wo das Overlay steht — auch senkrecht.
Beides waren Folgen davon, dass eine Ecke zwei Richtungen hat und bisher nur
eine davon beachtet wurde.

### Behoben

- ⭐ **Die Fenstergröße lässt sich in jeder Ecke wieder ändern.** Klebt das
  Overlay unten oder rechts am Bildschirm, wurde beim Ziehen gegen genau diesen
  Rand gearbeitet — es ließ sich nur in eine Richtung ziehen, in der kein Platz
  ist. Jetzt bleiben die Kanten, die am Bildschirmrand liegen, stehen, und das
  Fenster wächst dorthin, wo Platz ist: bei einer unteren Ecke nach oben, bei
  einer rechten nach links. Der Ziehgriff sitzt dazu passend an der freien Ecke
  des Fensters — dort verdeckt er auch die Symbole der Titelleiste nicht.
- ⭐ **Der grüne Griff im Aufblend-Betrieb sitzt auch senkrecht richtig.** Er
  wurde an die Oberkante des zuletzt gemerkten Fensters gesetzt. Weil ein
  Overlay in einer unteren Ecke nach oben wächst, lag diese Oberkante fast am
  oberen Bildrand — der Griff saß dann auf halber Höhe statt unten. Das Schloss
  daneben ging denselben falschen Weg und wird jetzt am Griff ausgerichtet.

## v3.9.2-rc10 - 2026-09-02

Liegt das Overlay unten am Bildschirm, sitzt die Titelleiste jetzt auch unten
an seinem Rand — dort, wo man sie erwartet, statt eine ganze Fensterhöhe
darüber. Damit ist der letzte Punkt aus Haldjas' Rückmeldung erledigt.

> [!important]
> **Wer in einer älteren Fassung nicht mehr an sein Overlay kommt, ist nicht
> ausgesperrt.** Standen „Mausklicks durchreichen" und eine der Ecken oben
> rechts, unten links oder unten rechts gemeinsam an, rutschte das eingeklappte
> Overlay aus dem Bild — **mitsamt dem Schloss, das der einzige Rückweg ist.**
> Klicks gingen ins Spiel, anzuklicken war nichts mehr.
>
> Ab dieser Fassung kann das nicht mehr passieren. Wer noch feststeckt: Das
> Werkzeug beenden (Symbol in der Taskleiste), diese Fassung installieren und
> neu starten — die Ecke wird dann richtig berechnet, und das Schloss ist
> wieder da.

### Geändert

- ⭐ **Die Titelleiste hängt an der Seite, die zur gewählten Ecke passt.** Bei
  einer unteren Ecke sitzt sie am unteren Fensterrand, bei einer oberen wie
  bisher oben. Vorher klebte sie immer oben: Wer das Overlay unten platzierte,
  fand Balken und Schloss eine Fensterhöhe über dem Bildschirmrand — sichtbar,
  aber an der falschen Stelle. Der Ziehgriff weicht dabei auf die Gegenseite
  aus, damit er nicht auf dem Schließen-Knopf liegt. Gemeldet von Haldjas (pr0)

### Behoben

- **Der Schalter „Mausklicks ins Spiel durchreichen" geht jetzt mit.** Das
  Durchreichen lässt sich an zwei Stellen umlegen: mit dem Schloss am Overlay
  und mit dem Schalter auf der Seite „Anzeige". Wer die Seite offen hatte und
  das Schloss benutzte, sah dort weiter den alten Zustand — richtig wurde er
  erst, wenn man die Seite schloss und neu aufrief. Zwei Anzeigen für denselben
  Zustand, die sich widersprechen, sind schlimmer als eine.
- **Der Umbau der Titelleiste galt vier Anläufe lang als unmöglich** — er war es
  nie. Beim Umhängen wuchs ein eingeklapptes Fenster „von 22 auf 120 Pixel" und
  ragte „86 Pixel unter den Bildschirmrand"; beide Zahlen stammten aus der
  Mindestgröße des Fensters, die beim Einklappen stehenblieb. Mit deren
  Behebung in der vorigen Fassung ließ sich der Umbau auf Anhieb durchführen.
  Sechs neue Prüfungen halten die Stellen fest, an denen es kippen kann.

## v3.9.2-rc9 - 2026-09-02

Wer das Overlay in eine Ecke legt, findet es dort jetzt auch wieder — und zwar
eingeklappt genauso wie ausgeklappt. Bisher rutschte der schmale Streifen in
drei von vier Ecken über den Bildschirmrand hinaus; sichtbar blieb ein grüner
Strich, mit dem sich nichts mehr anfangen ließ. Dazu wandern Griff und Schloss
mit an die Seite, zu der die gewählte Ecke gehört.

### Behoben

- ⭐ **Ein eingeklapptes Overlay meldet neue Baupläne wieder.** Wer „Immer
  sichtbar" gewählt und die Leiste zugeklappt hatte, bekam bei einem Fund nur
  den Signalton — das Fenster rührte sich nicht, der Bauplan stand ungesehen in
  der Liste. Mit durchgereichten Mausklicks war das doppelt ärgerlich: Erst das
  Schloss treffen, dann aufklappen, und das mitten im Kampf. Das Overlay klappt
  jetzt bei einem Fund von selbst auf und nach der eingestellten Zeit wieder zu.
  Wer zugeklappt arbeiten will, bleibt dabei — der Zustand wird nicht
  überschrieben, und solange der Mauszeiger darauf steht, bleibt es offen.
- ⭐ **Das eingeklappte Overlay bleibt in allen vier Ecken im Bild.** In den
  Ecken oben rechts, unten links und unten rechts stand es teilweise oder ganz
  außerhalb des Bildschirms — je nach Ecke fehlten 252 Pixel zur Seite oder 86
  nach unten. Die Ursache lag nicht bei der Ecken-Rechnung, sondern bei der
  Mindestgröße des Fensters: Sie hielt es auf voller Breite und Höhe fest,
  während die Position bereits für den schmalen Streifen berechnet war. Beide
  ziehen jetzt gemeinsam um. Gemeldet von Haldjas (pr0)
- **Der Griff im Aufblend-Betrieb sitzt an der gewählten Seite.** Der grüne
  Streifen, mit dem sich das versteckte Overlay wieder hervorholen lässt, klebte
  unabhängig von der Einstellung immer in der Mitte — bei einer Ecke unten links
  saß er also mitten im Bild. Er folgt jetzt der Ecke, und das Schloss geht
  denselben Weg: bei einer rechten Ecke liegt es links neben dem Streifen, damit
  es nicht seinerseits über den Rand rutscht. Gemeldet von Haldjas (pr0)
- **Auf der Danke-Seite fehlten Leerzeichen** — dort stand „Einrichtung
  undUpdate" statt „Einrichtung und Update".

### Geändert

- **Eine Prüfung für die Ecken** liegt bei: Sie baut das Overlay unsichtbar auf,
  klappt es in jeder Ecke zu und wieder auf und vergleicht die tatsächliche
  Lage mit dem Bildschirmrand. Genau dieser Fehler wäre damit beim ersten Anlauf
  aufgefallen, statt über mehrere Fassungen zu überleben.

## v3.9.2-rc8 - 2026-09-02

### Behoben

- ⭐ **Der Bauplan-Block überlebt jetzt andere Werkzeuge.** Wer neben dem
  Watcher noch **Smart Citizen** benutzt, verlor bei jedem dessen Läufe die
  eingetragenen Baupläne — nachgemessen an der echten Übersetzungsdatei:
  **398 von 398** betroffenen Auftragstexten. Der Grund liegt nicht bei jenem
  Werkzeug: Es räumt vor jedem Lauf seinen eigenen Textblock ab, indem es
  dessen Beginn sucht und ab dort alles verwirft — und unser Block stand
  dahinter. Er wird jetzt **davor** eingesetzt und bleibt damit stehen.
  Erkannt wird dabei die **Form** solcher Blöcke, nicht ihr Name, damit eine
  Umbenennung auf der anderen Seite nichts kaputtmacht.
- **Zurücksetzen ohne Merkdatei funktioniert wieder.** Wer die Injektion auf
  einem Rechner einspielte und die Merkdatei verlor (Neuinstallation,
  aufgeräumter Ordner), bekam den Bauplan-Block nie wieder aus der
  Übersetzungsdatei heraus — die Notfall-Erkennung griff an ihm gar nicht.
  Dieser Fehler steckte seit der ersten Fassung darin und ist erst durch die
  neue Prüfung aufgefallen.
- **Der Hinweis auf eine Testfassung führte zur falschen Datei.** Die
  Versionsmeldung verlinkte immer auf die *neueste fertige* Version — bei einer
  Vorabfassung landete man damit bei der stabilen davor und bekam die
  Testfassung gar nicht zu sehen.

## v3.9.2-rc7 - 2026-09-02

### Behoben

- **Die gewählte Ecke wird jetzt beim Start angewandt.** Bisher wirkte sie nur
  beim Ein- und Ausklappen — wer eine Ecke einstellte und das Werkzeug neu
  startete, fand das Overlay dort wieder, wo es zuletzt *stand*.

### Zurückgenommen

- **Der Versuch, die Titelleiste bei den unteren Ecken an den unteren
  Fensterrand zu hängen (rc3–rc6), ist rückgängig gemacht.** Er ist an Tk
  gescheitert: Das nötige Neupacken lässt die Fenstergröße neu rechnen, ein
  **eingeklapptes** Fenster wuchs dadurch von 22 auf 120 Pixel und ragte unter
  den Bildschirmrand — mitsamt der Leiste. Und die Leiste ist im eingeklappten
  Zustand der einzige Bedienweg: Ist sie weg, kommt man an gar nichts mehr,
  auch nicht an die Einstellung, mit der man es zurücknehmen würde.
  Vier Anläufe, alle gemessen, alle gescheitert. Der Wunsch bleibt berechtigt
  und wird an einem Rechner umgesetzt, an dem sich das Overlay im Einsatz
  beobachten lässt. Eine Prüfung im Selbsttest hält den Rückbau fest, damit der
  nächste Anlauf den eingeklappten Zustand mitmisst.

## v3.9.2-rc6 - 2026-09-02

### Behoben

- **Im Suchfeld der Bauplan-Liste ließ sich nichts mehr eintippen.** Klicken
  sah aus, als klappe es, aber es kam kein Text an und die Schreibmarke fehlte.
  Ursache war die Neuerung aus rc4: Beim Vorbauen der Seiten im Hintergrund
  ruft das Suchfeld — wie beim normalen Öffnen auch — `focus_set()` auf und
  zog den Eingabefokus auf eine **unsichtbare** Seite. Der Vorbau gibt ihn
  jetzt zurück.
  ⚠️ Ein selbst eingebauter Fehler, entstanden aus einer Verbesserung: Was
  beim Anzeigen richtig ist, ist beim Vorbauen falsch.

## v3.9.2-rc5 - 2026-09-02

### Behoben

- **Zwei Patches hießen im Filter beide „4.10.0".** `4.10.0-live.12519617`
  und `4.10.0-live.12545750` kürzen auf dieselbe Nummer — im Auswahlfeld
  standen dann zwei gleich beschriftete Einträge mit verschiedenen Zahlen,
  „4.10.0 (34)" und „4.10.0 (24)", ohne dass man sie unterscheiden konnte.
  Jetzt steht die volle Version da, sobald die Kurzform doppelt vorkommt.
  Derselbe Fehler war in v3.9.1 bereits **im Bericht** behoben worden, im
  Menü aber nicht — der Selbsttest prüft jetzt beide Stellen.
  ⚠️ Warum es zwei 4.10.0 gibt: Ein Hotfix wurde in den Live-Kanal
  übernommen. Dabei ändern sich Werte an bestehenden Bauplänen, die
  Datenquelle nimmt sie neu auf — sie tragen dann den Stempel des neuen
  Patches, obwohl es sie im Spiel längst gibt.

### Geändert

- **Der Filter „kann zugehen" heißt jetzt „weg beim Aufsteigen"** — und
  erklärt sich. Der alte Name verstand niemand, und ein Knopf mit drei
  Wörtern kann eine Spielmechanik auch nicht erklären, die kaum jemand kennt.
  Deshalb steht jetzt eine Warnzeile **über der Liste**, sobald der Filter an
  ist: „Diese Baupläne gibt es nur bei Aufträgen, die verschwinden, sobald
  dein Ruf zu hoch ist." Damit beantwortet sich das „wieso?" an Ort und
  Stelle, statt in einem Hilfetext, den niemand findet.

## v3.9.2-rc4 - 2026-09-02

### Geändert

- **Das Fenster nimmt Klicks sofort an, auch beim ersten Öffnen einer Seite.**
  Jede Seite entstand bisher erst, wenn man sie anklickte — und das dauert bis
  zu einer Sekunde, in der nichts reagiert. Im eigenen Startverlauf steht es
  schwarz auf weiß: `Seite wasistneu: bauen beginnt` um 00:51:48,
  `steht` um 00:51:49. Jetzt werden die übrigen Seiten im Leerlauf vorgebaut,
  sobald die erste steht — eine nach der anderen, damit die Bedienung
  zwischendurch frei bleibt.
  ⚠️ Das ist **keine Beschleunigung**: Dieselbe Arbeit fällt weiter an, nur
  bevor jemand darauf wartet.

## v3.9.2-rc3 - 2026-09-02

### Behoben

- **Die Titelleiste wandert jetzt wirklich in die gewählte Ecke.** Bisher
  sprang zwar das Fenster dorthin, die Leiste blieb aber an seinem oberen
  Rand — bei einer unteren Ecke saß sie damit eine ganze Fensterhöhe über
  dem Bildschirmrand. Jetzt hängt sie sich bei den unteren Ecken an den
  unteren Fensterrand, samt Titel, Schloss und Schließen-Knopf.
  Gemeldet von **Haldjas (pr0)** — und zwar zweimal, weil der erste Versuch
  am eigentlichen Punkt vorbeiging und nur das Schloss nachzog.

## v3.9.2-rc2 - 2026-09-02

Eine Testfassung: die wählbare Ecke nimmt das Schloss mit, dazu zwei
Kleinigkeiten an der Sprache.

### Behoben

- **Das Schloss blieb in der alten Ecke stehen.** Wird eine Ecke für das
  Overlay gewählt, wandert das Fenster dorthin — das Schloss blieb aber, wo es
  war. Im eingeklappten Zustand fiel es besonders auf: Der schmale Streifen saß
  in der Ecke, das Schloss irgendwo mitten auf dem Bildschirm.
  Der Grund: Das Schloss ist ein **eigenes Fenster**, das passgenau über dem
  Schloss der Leiste liegt (nötig, weil ein durchklickbares Overlay auch seine
  eigenen Knöpfe nicht mehr annimmt). Es wurde bisher nur beim Verschieben und
  bei Größenänderungen nachgezogen — nicht beim Klappen und nicht beim Wechsel
  der Ecke. Beides holt es jetzt nach.
  Gemeldet von **Haldjas (pr0)**, samt einem Bildschirmfoto, das zeigt, wohin
  es gehört.
- **Einzahl im Bericht.** Dort stand „1 Baupläne daraus" und „1 Protokolle".
  Der Bericht ist das, was Nutzer verschicken — ein falscher Plural darin
  sieht nach Nachlässigkeit aus.

### Geändert

- **Auf der Update-Seite heißt der Kasten jetzt „Testversion · zum Testen".**
  Vorher „Auch Testversionen" — als einziger Kasten ohne Zusatz las sich das
  wie ein Nachsatz statt wie eine Wahl. Jetzt dasselbe Muster wie „Stabile
  Version · empfohlen" daneben.

## v3.9.1 - 2026-09-01

Drei Dinge, die der Fehlerbericht selbst ans Licht gebracht hat. Zwei davon
betrafen den Bericht: Er zeigte Angaben, die sich nicht zuordnen ließen oder
eine falsche Herkunft behaupteten — und schickte damit ausgerechnet die
Fehlersuche in die Irre, für die es ihn gibt. Das dritte lag tiefer und konnte
echten Schaden anrichten.

### Behoben

- **Die Patch-Historie im Bericht ließ sich nicht zuordnen.** Zwei
  Spielversionen mit gleicher Nummer — `4.10.0-live.12519617` und
  `4.10.0-live.12545750` — erschienen beide als „4.10.0". Im Bericht stand
  dann `4.10.0 (24), 4.10.0 (34)`, ohne dass erkennbar war, welche Zahl zu
  welchem Patch gehört. Betroffen war ausgerechnet die Zeile, die genau dafür
  eingebaut worden war, nachdem sich dort ein Fehler drei Wochen lang versteckt
  hatte. Die Kurzform steht jetzt nur noch da, solange sie eindeutig ist —
  sonst die volle Version.

- **Der Bericht behauptete eine falsche Herkunft der Suchbegriffe.** Hinter der
  ganzen Liste stand eine einzige Quelle — „aus der global.ini des Spiels" —,
  obwohl die Liste gemischt ist: belegte Formulierungen aus den
  Sprachdateien und die eingebaute Rückfalltabelle. Wer eine der übrigen in der
  `global.ini` sucht, sucht umsonst; „Bauplan überchoo" etwa ist
  Schweizerdeutsch aus der Tabelle und kann dort gar nicht stehen. Jede Gruppe
  wird jetzt einzeln ausgewiesen.

- ⭐ **Ein einziges unlesbares Protokoll machte die ganze Nachlese zunichte.**
  Stolperte das Durchsehen an einer Datei — oder fiel beim letzten Schritt die
  laufende `Game.log` aus, etwa weil eine Platte weg ist —, dann wurde der
  Lesestand **nie gespeichert**. Alle in diesem Lauf gelesenen Protokolle
  galten damit wieder als ungelesen, und beim nächsten Start begann alles von
  vorn: still, ohne Fehlermeldung, jedes Mal aufs Neue. Am alten Stand
  nachgemessen: **0 von 23** Protokollen festgehalten. Jetzt wird die eine
  Datei übersprungen und gezählt, der Rest ganz normal festgehalten — und die
  übersprungene bleibt für den nächsten Lauf offen, statt als erledigt zu
  gelten.

## v3.9.0 - 2026-08-31

Die Auftragsleiste zeigt nur noch, was wirklich läuft — beim Ausloggen verliert
man seine Aufträge, und das Werkzeug weiß das jetzt. Und „Was bringt am
meisten?" hört nicht mehr bei einer Zahl auf: Ein Klick auf den Auftrag zeigt,
welche Baupläne dahinterstecken und wo man ihn annimmt.

### Behoben

- ⭐⭐ **Aufträge von vorgestern standen als „laufend" da.** Gemeldet am
  31.08.2026: Star Citizen war nicht einmal gestartet, und in der Leiste stand
  „Willkommen im System". Der Grund ist eine Lücke im Protokoll — **beim
  Verlassen der Spielwelt meldet das Spiel kein einziges Auftrags-Ende.** Wer
  sich ausloggt, verliert seine Aufträge lautlos; das Werkzeug hörte nur auf
  Enden und führte deshalb Buch über einen Stand, den es im Spiel längst nicht
  mehr gab. Wegklicken half nicht: Beim nächsten Start stand die Zeile wieder
  da, denn sie wurde aus demselben Protokoll neu errechnet.

  Ausgewertet wird jetzt zusätzlich der Marker, den das Spiel beim Verlassen
  schreibt — sprachneutral, und er deckt beides ab: zurück ins Hauptmenü und
  Spiel beenden.

  ⚠ Das ist **nicht** das pauschale Räumen aus v3.4.4. Dort räumte ein Ende,
  das sich keinem Auftrag zuordnen ließ — also ein geratenes. Hier sagt das
  Spiel selbst, dass der Spieler draußen ist. An 23 Protokollen gemessen: 39
  Marker, 19 Annahmen, 3 echte Enden, 87 Zwischenziele — **kein einziger
  Auftrag hat ein Ausloggen überlebt.** Aufträge, die nach dem letzten
  Ausloggen angenommen wurden, bleiben unverändert stehen.

- **„Unsinn" wurde unter Wayland als Systemfehler gemeldet.** Beim Anmelden
  einer Tastenkombination prüfte das Werkzeug erst das System und dann die
  Eingabe. Unter Wayland kam es deshalb nie zur Eingabeprüfung: Wer sich
  vertippte, las „geht unter Wayland nicht", obwohl schon das Eingetippte
  keine gültige Kombination war. Jetzt wird zuerst die Eingabe geprüft.

### Geändert

- ⭐⭐ **„Was bringt am meisten?" beantwortet jetzt beide Anschlussfragen.**
  Die Seite nannte einen Auftrag und eine Zahl — und ließ einen damit stehen.
  Wo nimmt man ihn an? Und **welche** Baupläne sind das überhaupt?

  Beides war längst da und nur nicht verbunden: Der Annahmeort kam von Anfang
  an mit den Daten und wurde weggeworfen, und die Bauplan-Liste kann seit jeher
  auf einen einzelnen Auftrag filtern — man musste den Namen nur von Hand ins
  Suchfeld tippen und dann die Auftragszeile treffen.

  Jetzt steht der Ort unter jeder Zeile („Annehmen in Stanton: Hurston, Arial,
  Aberdeen, Magda und 12 weiteren"), und **ein Klick auf die Zeile öffnet die
  Bauplan-Liste, gefiltert auf genau diesen Auftrag** — mit jedem einzelnen
  Bauplan, abgehakt, was man schon hat.

- ⭐ **Die Zahl heißt jetzt Belohnungstopf, nicht Ausbeute.** Oben stand „44"
  und daneben, der Auftrag bringe „auf einen Schlag am meisten". Das versprach
  mehr, als die Daten hergeben: Die 44 sind der Topf eines **Missionstyps** —
  so viele verschiedene Baupläne können daraus fallen, nicht so viele bekommt
  man für einen Abschluss. Im Bauplan-Fenster war genau diese Zusage nach einer
  Meldung von Morkhan schon entschärft worden; auf dieser Seite stand sie noch.
  Die Zahl bleibt, sie ist richtig — sie ist jetzt nur beschriftet, als das,
  was sie ist.

## v3.8.1 - 2026-08-31

Strg+Alt+B holt die Bauplan-Liste jetzt wirklich nach vorn. Die
Tastenkombination gibt es seit v3.7.0 — gewirkt hat sie unter Windows nie, auf
keinem Rechner. Wer mitten im Vollbild wissen will, ob er einen Bauplan schon
hat, drückt jetzt zwei Tasten, statt herauszutabben und das Fenster blind zu
suchen.

### Behoben

- ⭐⭐ **Strg+Alt+B holte die Bauplan-Liste nicht nach vorn.** Die Kombination
  war beim System sauber angemeldet — der Tastendruck kam nur nie im Programm
  an, auf jedem Windows-Rechner, von Anfang an.

  Windows liefert einen so angemeldeten Druck als **Faden-Nachricht** an genau
  den Programmteil, der ihn angemeldet hat. Das war bisher derselbe, der auch
  das Fenster zeichnet — und der räumt seine Nachrichten selbst ab, ehe die
  Abfrage 300 Millisekunden später nachsieht. Der Druck war zu diesem Zeitpunkt
  längst weg. Nachgemessen: ohne Fenster kamen 3 von 3 an, mit Fenster 0 von 3.

  Jetzt wartet ein eigener Programmteil auf den Druck, dem niemand dazwischen
  aufräumt. Am Wesentlichen ändert das nichts: Angemeldet wird weiterhin genau
  **eine** Kombination, mitgelesen wird nichts.

## v3.8.0 - 2026-08-31

Das Overlay lässt sich endlich dorthin legen, wo man es haben will — und
eingeklappt ist es wirklich klein. Gemeldet von **Haldjas (pr0)**.

### Neu

- ⭐⭐ **Eine Bildschirmecke ist wählbar** (Anzeige → „Wo das Overlay sitzt"):
  oben links, oben rechts, unten links, unten rechts — oder frei verschiebbar
  wie bisher.

  ⚠ **Im Pop-up-Betrieb ist das der einzige Weg.** Dort reicht das Overlay
  Mausklicks durch, damit es im Kampf nicht stört — und was Klicks durchreicht,
  lässt sich auch nicht ziehen. Diese Nutzer konnten das Overlay bisher
  **überhaupt nicht** positionieren.

  ⚠ Gerechnet wird auf dem Bildschirm, auf dem das Fenster **gerade steht** —
  bei drei Monitoren nebeneinander wäre „oben rechts" sonst immer der linke.

### Behoben

- ⭐ **Eingeklappt war das Overlay so breit wie offen.** Nur die Höhe schrumpfte;
  bei 1160 Pixeln blieb ein Balken quer über den halben Bildschirm stehen, den
  man in keine Ecke bekommt. Gemeldet: „der Balken sitzt ja aber mittig vom
  Watcher-Fenster."

  Jetzt schrumpft auch die Breite — auf das, was die Titelleiste wirklich
  braucht. ⚠ Gemessen, nicht geraten: Ein fester Wert säße bei anderer
  Schriftgröße und in der anderen Sprache daneben. Beim Aufklappen kommt die
  alte Breite zurück.

## v3.7.0 - 2026-08-31

Eine Tastenkombination, die auch im Spiel greift. Dazu die weiße Titelleiste —
die war in v3.6.0 nicht wirklich weg.

### Neu

- ⭐⭐ **Strg+Alt+B holt die Bauplan-Liste nach vorn — mitten aus dem Spiel.**

  Star Citizen läuft im Vollbild und blendet den Mauszeiger aus: Wer nachsehen
  will, ob er einen Bauplan schon hat, musste heraustabben und das Fenster dann
  **blind** suchen und anklicken. Nutzerwunsch vom 31.08.2026.

  Einstellbar unter **Anzeige**. Strg, Alt und Umschalt lassen sich mit einem
  Buchstaben, einer Ziffer oder F1 bis F12 verbinden.

  ⚠ **Es wird nichts mitgehört.** Angemeldet wird genau **eine** Kombination,
  und das System weckt das Werkzeug nur bei genau dieser. Alles andere sieht es
  nie — kein Mitschreiben, kein Zugriff auf das, was du im Spiel tippst. Das
  ist der Unterschied zu einem Tastatur-Haken, und der Grund, warum nur dieser
  Weg in Frage kam.

  ⚠ **Ohne Modifikator geht es nicht.** Eine nackte Taste systemweit zu
  belegen hieße, sie im Spiel unbrauchbar zu machen.

  ⚠ **Unter Wayland kann das kein Programm** — das lässt das System aus gutem
  Grund nicht zu. Statt eines toten Eingabefeldes steht dort die Erklärung und
  der Weg über die Tastenkombinationen des Schreibtischs.

- ⭐ **Die Eigenschaften der Rezepte stehen auf Deutsch da.** „Damage
  Mitigation" heißt jetzt Schadensminderung, „Integrity" Integrität, „Max.
  Shield Strength" Schildstärke — alle 24. Gemeldet: „einige können kein
  Englisch und verstehen das nun nicht, und melden, es würde ihnen nicht
  helfen."

  ⚠ Übersetzt wird über den **sprachneutralen Schlüssel**, nicht über den
  englischen Text — sonst fällt beim nächsten Patch die Hälfte still auf
  Englisch zurück. Was noch fehlt, bleibt so stehen, wie das Spiel es nennt.

### Behoben

- ⭐ **Die Titelleiste war weiter weiß.** In v3.6.0 meldete Windows „Einstellung
  gesetzt" — und zeichnete den Rahmen trotzdem nicht neu. Dazu kam: Der Versuch
  **vor** dem ersten Anzeigen ging ins Leere, weil es das Fenster-Handle da noch
  gar nicht gibt. Beides gemessen und behoben.

- ⭐ **Man sieht jetzt, welcher Bauplan in der Herstellung aufgeklappt ist.**
  Gemeldet: „nicht klar genug, welcher Bauplan ausgewählt ist, steht auch
  nirgends." Die Zeile hebt sich ab, **und** der Name steht noch einmal über dem
  Rezept — der Kasten ist lang, und wer bis zu den Zutaten gerollt hat, sieht
  die Zeile nicht mehr.

### Geändert

- **Der Ordner unter „Pfade" heißt jetzt „Ordner für deine Daten"** und sagt,
  was drinliegt: Bauplan-Bestand, Merkliste, **Werkstatt-Lager, Handelslager**,
  Einstellungen und die ausgegebenen Dateien. Dazu der Satz, der bisher fehlte:
  Auf zwei Rechnern denselben Ordner einstellen — und beide arbeiten mit
  demselben Stand. ⚠ Umgestellt wird dabei nur, nicht kopiert.

## v3.6.0 - 2026-08-31

Von der Herstellung direkt zum Bauplan — und der Weg dorthin ist endlich zu
finden. Beides gewünscht von **Bushwick4712 (KRT)**. Dazu die dunkle
Titelleiste.

### Neu

- ⭐⭐ **„Woher gibt es den Bauplan?" — ein Knopf in der Herstellung.**

  Du klappst ein Rezept auf, dir fehlt der Bauplan dafür, und die nächste Frage
  ist immer dieselbe: *Welchen Auftrag muss ich machen?* Die Antwort stand
  schon im Werkzeug — aber auf einer anderen Seite. Man musste wissen, dass es
  sie gibt, und den Namen von Hand hinübertippen.

  Jetzt ein Klick: Die Bauplan-Liste springt auf genau diesen Bauplan, die
  Herkunft ist aufgeschlagen — Fraktion, Auftrag, nötiger Ruf, Belohnung.

  ⚠ **Nur wo er hinführt.** Der Knopf erscheint nur, wenn der Bauplan dir
  fehlt **und** der Katalog weiß, woher es ihn gibt. Der Katalog kennt 738
  Baupläne, die Rezepte sind 1.607 — ein Knopf auf eine leere Liste wäre
  schlimmer als keiner. Findet sich der Bauplan wider Erwarten nicht, bleibt
  die Liste stehen, wie sie war, statt leer zu springen.

### Geändert

- ⭐ **Der Herkunfts-Knopf in der Bauplan-Liste heißt jetzt „Woher?".**
  Vorher war es ein Symbol am rechten Rand der Zeile, ohne Wort — Bushwick hat
  es schlicht nicht gefunden. Ein Symbol erklärt sich nur dem, der es gebaut
  hat.

- ⭐ **Die Titelleiste ist dunkel** (Windows). Das Fenster war von innen
  komplett dunkel, und obendrauf saß eine **weiße** Leiste mit Titel und den
  drei Knöpfen. Sie gehört nicht zum Programm, sondern zu Windows — wer dort
  das helle Design fährt, bekam sie hell, egal wie dunkel der Inhalt ist.

  ⚠ Unter Linux macht das der Fenstermanager; dort ändert sich nichts. Und
  wenn Windows es nicht hergibt, bleibt es bei der hellen Leiste — häßlich,
  aber kein Grund für einen Absturz beim Fensterbau.

## v3.5.3 - 2026-08-31

Das Ergebnis von „Protokolle erneut einlesen" ging in der Fußzeile unter.

### Geändert

- ⭐ **Das Ergebnis kommt jetzt als Fenster, nicht als Zeile.**

  ```
  Protokolle erneut einlesen
  152 Protokolle noch einmal gelesen, 2 Baupläne dazugekommen.
                                                    [ Alles klar ]
  ```

  ⚠ **Die Fußzeile war der falsche Ort.** Sie zeigt vier Sekunden lang eine
  Zeile und ist dann wieder leer — und genau in diesen vier Sekunden sieht
  niemand dorthin, der gerade einen Lauf über hunderte Protokolle angestoßen
  hat. Man hat den Knopf gedrückt und wartet. Gemeldet am 31.08.2026: „in der
  Leiste steht es zu kurz oder gar nicht."

  ⚠ **Die Leiste bekommt es trotzdem.** Den Knopf gibt es auch am Overlay; ist
  das Hauptfenster zu, gibt es kein Fenster, über dem ein Dialog stehen könnte.
  Dann bleibt die Zeile der Weg. Verschluckt wird das Ergebnis nie.

  ⚠ **Ein Fenster nur für ein Ergebnis**, nicht für jede Meldung. Ein Werkzeug,
  das ständig Fenster aufreißt, wird weggeklickt, ohne gelesen zu werden.
  Bauplan-Funde bleiben deshalb, wo sie sind.

## v3.5.2 - 2026-08-31

Zwei Knöpfe für dieselbe Sache — einer davon konnte weniger und war obendrein
rot, obwohl er nichts kaputt machen kann. Gemeldet von **Haldjas**.

### Geändert

- ⭐ **„Protokolle erneut einlesen" ist nicht mehr rot.** Der Knopf kann
  nichts kaputt machen: Er **legt an**, mehr nicht. Es wird nichts entfernt,
  nichts überschrieben, und doppelt kann nichts werden. Der schlimmste Fall
  ist „dauert kurz".

  ⚠ **Und genau darum ging es.** Direkt darunter steht „Bestand
  zurücksetzen" — das löscht wirklich. Waren beide rot, sagte Rot nur noch
  „irgendwas Wichtiges" statt „das ist dann weg". Am 31.08.2026 genau so
  passiert: Haldjas drückte den harmlosen, und es brauchte hinterher einen
  Zuruf. **Rot bleibt jetzt dem vorbehalten, was wirklich etwas wegnimmt.**

- ⭐ **Der zweite „Protokolle neu lesen"-Knopf unter „Erkennung" ist weg.**
  Es gab ihn doppelt, und die beiden waren nicht gleichwertig:

  | Wo | Was er tat |
  |---|---|
  | Erkennung → „Von vorn lesen" | wirkte erst **beim nächsten Start** |
  | Bestand → „Protokolle erneut einlesen" | wirkt **sofort** und sagt, was dabei herauskam |

  Der zweite kann alles, was der erste konnte: Er ignoriert den Lesestand
  ebenso, geht jede aufgehobene Sitzung **und** die laufende `Game.log` durch —
  nur eben ohne Neustart und mit Rückmeldung. Haldjas dazu: „ersteres ist
  wahrscheinlich dann nicht mehr so sinnvoll?" Er hatte recht.

  ⚠ Zwei Knöpfe für eine Sache sind schlimmer als einer: Wer den schwächeren
  erwischt, glaubt, das Werkzeug könne es nicht.

## v3.5.1 - 2026-08-31

„Bestand zurücksetzen" tat bei manchen Leuten gar nichts — und sagte auch nicht,
warum. Und der Fehlerbericht beantwortet ab jetzt selbst die Frage, die man
sonst zurückfragen müsste: greift die Log-Erkennung überhaupt?

### Neu

- ⭐ **Der Bericht sagt jetzt selbst, ob die Log-Erkennung greift.** Die Zeile
  „Sicherungen" nennt drei Zahlen statt einer:

  ```
  Sicherungen   462 Protokolle · 462 durchgesehen · 0 Baupläne daraus
  ```

  ⚠ **Weil Rückfragen oft nicht gehen.** Der Bericht, der zu dieser Fassung
  geführt hat, kam ohne Absender und ohne Nachricht — nur „462 Protokolle" und
  „0 Baupläne". Ob die Erkennung bei diesem Menschen versagt oder ob er
  einfach neu im Spiel ist, war daraus **nicht** zu erkennen. Genau das ist
  aber der Unterschied zwischen „alles in Ordnung" und „das Werkzeug ist für
  ihn wertlos".

  | Was dasteht | Was es heißt |
  |---|---|
  | 462 · 462 durchgesehen · **0** daraus | die Erkennung findet nichts |
  | 462 · **0** durchgesehen · 0 daraus | die Nachlese lief nie |
  | 462 · 462 durchgesehen · 380 daraus | alles in Ordnung |

  Gezählt werden nur Funde **aus Protokollen**. Was vom Zusatzprogramm, von Hand oder
  aus den Startbauplänen kam, sagt über die Log-Erkennung nichts aus.


### Behoben

- ⭐ **Der Knopf „Bestand zurücksetzen" schwieg.** Roter Knopf, Warnfrage
  bestätigt — und danach passierte nichts. Kein Haken, keine Meldung, kein
  Fehler. Von einem kaputten Knopf war das nicht zu unterscheiden.

  Ursache: Das Werkzeug löschte die Bestandsdatei, ohne den Fall zu bedenken,
  dass **gar keine da ist**. Der Fehler ging still in die Diagnose.

  ⚠ Das trifft nicht die Ausnahme, sondern den Anfang: **Wer noch keinen
  einzigen Bauplan hat, hat auch keine Bestandsdatei.** Genauso im Bericht —
  „Inventory 0 blueprints". Und jeden, der zweimal drückt.

  Jetzt gilt „war schon weg" als das, was es ist: das gewünschte Ergebnis. Der
  Knopf meldet in beiden Fällen dasselbe.

- ⚠ **Und wenn es wirklich schiefgeht, steht es auf dem Bildschirm.** Keine
  Rechte, Datei gesperrt — das stand bisher nur in der Diagnose, wo es nur
  findet, wer weiß, dass es sie gibt. Jetzt sagt es die Fußzeile.

## v3.5.0 - 2026-08-31

Unter jedem laufenden Auftrag steht jetzt, **was gerade zu tun ist**. Und der
Auftrag selbst verschwindet nicht mehr, während er im Spiel noch läuft — das war
eine Nebenwirkung von v3.4.4 und ist behoben, samt der falschen Annahme
dahinter.

### Neu

- ⭐⭐ **Die offenen Zwischenziele stehen unter ihrem Auftrag.**

  ```
  Laufende Aufträge (laut Log)
  Auftrag angenommen: Retake Platforms From Nine Tails  →  3 Baupläne
     ◆ Hartmoore-Inverter deaktivieren
     ◆ Knoten lokalisieren und zurücksetzen
  ```

  Der Auftrag sagt, ob Baupläne drin sind. Das Ziel sagt, wofür du gerade
  fliegst. Beides steht im Protokoll — bisher wurde nur die eine Hälfte
  genutzt. Schaffst du ein Ziel, fällt es raus und das nächste rückt nach.

  Woher die Angaben kommen, mit Absicht getrennt gehalten:

  | | Quelle | sprachneutral? |
  |---|---|---|
  | Zustand (läuft / erledigt / weg) | `<ObjectiveUpserted> … state …` | ja |
  | Wortlaut | die Meldung im Spiel, zugeordnet über die `ObjectiveId` | nein |

  ⚠ **Der Zustand kommt nie aus dem Wortlaut.** Auf Deutsch heißt die
  Ziel-Annahme „Neuer Auftrag" — wortgleich mit einer Auftragsmeldung. Wer
  darauf hört, zählt Ziele als Aufträge.

  ⚠ **Nur was das Spiel selbst ins Auftragsbuch schreibt.** Ein Auftrag führt
  daneben eine Menge interner Ziele mit: Zähler, Auslöser, Zonenwächter. Über
  alle 153 Protokolle gemessen: Von 2832 Zielen tragen 456 zwar das
  Kennzeichen `ShowInLog`, aber keinen Wortlaut — **kein einziges** hat einen
  Wortlaut ohne dieses Kennzeichen. Ohne Wortlaut wird geschwiegen statt
  geraten.

  ⚠ **Höchstens sechs Zeilen**, der Rest wird gezählt. Gemessen hat ein Auftrag
  fast immer genau **ein** offenes Ziel (182 von 226); der Ausreißer hatte
  sechs. Die Grenze fängt nur den unbekannten Fall ab — das Overlay darf die
  Bauplan-Liste nicht vom Bildschirm schieben. Eine abgeschnittene Liste, die
  sich für vollständig ausgibt, wäre schlimmer als gar keine.

### Behoben

- ⭐⭐ **Der laufende Auftrag war weg.** Seit v3.4.4 räumte jedes Ende, das
  sich keinem Auftrag zuordnen ließ, die ganze Liste leer. Gemeldet am
  31.08.2026 mit Bildschirmfoto: „Retake Platforms From Nine Tails" stand im
  Spiel sichtbar links am Rand, die Auftragsleiste war leer.

  Die Annahme hinter v3.4.4 war falsch. Es hieß dort, Star Citizen melde beim
  Zurückziehen das aktive Ziel statt des Auftrags. Richtig ist: **das Spiel
  meldet beides — auf zwei getrennten Ebenen.** Jede Meldung trägt am Zeilenende
  eine `MissionId` und eine `ObjectiveId`:

  ```
  "Auftrag angenommen: Retake Platforms From Nine Tails: "
      MissionId: [916223dd…]  ObjectiveId: []
  "Auftrag zurückgezogen: Obere Plattform erreichen: "
      MissionId: [916223dd…]  ObjectiveId: [40418b42…]
  ```

  Die zweite Zeile nimmt **ein Zwischenziel** weg, nicht den Auftrag — direkt
  danach steht im Protokoll schon das nächste Ziel. v3.4.4 hat solche Zeilen
  für Auftragsenden gehalten und deshalb geräumt.

  Jetzt zählt ein Ende nur noch als Auftragsende, wenn keine `ObjectiveId`
  dabeisteht. Über alle 153 Protokolle nachgemessen: von 473 Enden sind **111**
  bloße Zwischenziele, und in allen 111 Fällen lief die Mission danach
  nachweislich weiter.

- ⚠ **Ein wirklich abgebrochener Auftrag verschwindet trotzdem** — der Fall, für
  den v3.4.4 gedacht war (gemeldet von Morkhan, KRT). Passt der Endtitel nicht
  zum Annahmetitel, entscheidet jetzt die `MissionId`. Sie steht bei **allen**
  1102 gemessenen Annahmen und bei **allen** 362 echten Auftragsenden.

  ⚠ Die Messung in v3.4.4 („bei der Annahme in 26 von 28 Fällen keine
  Missions-Kennung") war ein Messfehler — gesucht wurde nur im Meldungstext,
  nicht am Zeilenende, wo die Kennung tatsächlich steht.

  Ergebnis: **Kein einziges** der 362 Auftragsenden bleibt unzuordenbar. Damit
  muss weder geraten noch pauschal geräumt werden — beides ist raus.

## v3.4.5 - 2026-08-31

Ein angenommener Auftrag stand zweimal im Overlay — einmal in der Auftragsleiste
und wortgleich noch einmal darunter. Jetzt steht er einmal da.

### Behoben

- ⚠ **Derselbe Auftrag wurde doppelt angezeigt.** Die Auftragsleiste („Laufende
  Aufträge") und die Hinweiszeile darunter zeigten denselben Satz. Beide
  Meldungen für sich waren richtig — erst zusammen ergaben sie die Dopplung,
  und im Quelltext war das nicht zu sehen.

  Steht ein Auftrag schon in der Leiste, entfällt die Hinweiszeile. Ohne Leiste
  — oder nachdem der Auftrag dort weggeklickt wurde — erscheint sie weiterhin.

## v3.4.4 - 2026-08-31

Ein zurückgezogener Auftrag verschwindet endlich — bisher stand er nach jedem
Start wieder als laufend da. Und der Wechsel auf die Bauplan-Liste ist wieder
sofort da statt nach einer halben Sekunde.

### Behoben

- ⭐⭐ **Ein zurückgezogener Auftrag stand nach jedem Start wieder da.** Wer
  einen Auftrag abbricht, bekam ihn beim nächsten Start des Werkzeugs erneut
  als laufend angezeigt — und beim übernächsten wieder.

  Der Grund liegt im Spiel: **Beim Zurückziehen meldet Star Citizen nicht den
  Auftrag, sondern das gerade aktive Ziel.** Angenommen wird „Secure Our
  Airspace", zurückgezogen wird „der Außenbereich eines Asteroidenstützpunkts
  aufsuchen und Target finden". Über 152 Protokolle nachgemessen: von 112
  Rücknahmen tragen **genau zwei** einen Titel, der auch als Annahme vorkommt.
  Der Watcher fand also nichts zum Streichen.

  Ein Ende, das sich keinem offenen Auftrag zuordnen lässt, räumt die Liste
  jetzt leer. Der nächste angenommene Auftrag steht sofort wieder da.

  ⚠ **Bewusst nicht geraten.** Naheliegend wäre, einfach den zuletzt
  angenommenen Auftrag zu streichen — das geht aber nicht auf: Bei einem nicht
  zuzuordnenden Ende war nur in 36 von 172 Fällen überhaupt genau ein Auftrag
  offen, meist waren es drei bis acht. Dann verschwände ein Auftrag, den du
  noch hast, und der abgebrochene bliebe stehen. Auch die Missions-Kennung
  hilft nicht: Beim Ende steht sie im Protokoll, bei der Annahme in 26 von 28
  Fällen nicht. Lieber eine Zeile zu wenig als eine falsche.

  Gemeldet von **Morkhan (KRT)**.

- **Zwei fehlende Leerzeichen auf der Danke-Seite.** Dort stand „Star Citizen
  aus demWerkzeug starten" und „797 Baupläne, die niemand zusehen bekam".

### Geändert

- ⭐ **Der Wechsel auf die Bauplan-Liste ist wieder sofort da.** Gemessen kostete
  er **642 ms**, obwohl die Seite längst gebaut war — jetzt sind es **0,4 ms**.

  Schuld war die Routine, die beim erneuten Anzeigen die Filter zurücksetzt:
  Sie zeichnete jedes Mal alle 738 Zeilen neu, auch wenn gar kein Filter gesetzt
  war. Dasselbe auf der Herstellungs-Seite mit ihren 1597 Zeilen. Jetzt wird nur
  noch zurückgesetzt, wenn wirklich etwas gesetzt war — mit Filter passiert
  weiterhin genau dasselbe wie vorher.

  ⚠ Was bleibt: Beim ersten Öffnen einer großen Seite braucht das Zeichnen
  weiterhin seine Zeit, und beim Einblenden rendert das Fenstersystem die vielen
  Zeilen erneut. Das ist die schiere Menge, kein Fehler.

### Dank

- **Morkhan (KRT)** — für den zurückgezogenen Auftrag, der nicht verschwinden
  wollte.

## v3.4.3 - 2026-08-31

Das Handelslager zeigt seine Tabelle wieder. In v3.4.2 baute die Seite nur das
Formular auf — die Liste deiner Ware, die Gesamtsumme und das Löschen einzelner
Posten fehlten. Wer v3.4.2 hat, holt sich am besten gleich diese Fassung.

### Behoben

- ⚠ **Das Handelslager blieb ohne seine Tabelle.** Seit v3.4.2 baute die Seite
  nur das Formular auf; die Liste der eingetragenen Ware, die Gesamtsumme und
  das Löschen einzelner Posten fehlten. Ursache war ein Namenskonflikt, den
  Python still auflöst: Zwei Funktionen hiessen `_leeren` — eine räumt einen
  Rahmen aus, die andere (neu dazugekommen) leert das ganze Lager. Die spätere
  gewinnt, und der Aufbau der Liste starb mit einem Typfehler.

## v3.4.2 - 2026-08-31

Zieh das Fenster einmal auf die Größe, die du brauchst — beim nächsten Start
ist sie wieder da. Und die Anleitung zeigt endlich, was das Werkzeug heute
kann: alle Bilder sind neu, mit Werkstatt und Handel statt der Oberfläche von
vorletzter Woche.

### Geändert

- ⭐ **Das Fenster behält die Größe, die du eingestellt hast.** Wer es größer
  zieht — weil lange Listen sonst nicht hineinpassen —, fand es beim nächsten
  Start wieder auf der Mindestgröße vor und zog es jedes Mal von Neuem auf.
  Jetzt wird die Größe gemerkt.

  Die **Mindestgröße bleibt unverändert**, und gemerkt wird nur die *Größe*,
  nicht die Lage: Eine gespeicherte Position zeigt auf einem anderen Rechner
  ins Nichts — das Fenster geht deshalb weiter mittig auf. Eine Größe vom
  großen Bildschirm wird am kleineren auf dessen Maß gedeckelt.

## v3.4.1 - 2026-08-31

Dein Laderaum lässt sich jetzt sichern — und nach einem Patch, der alle Ware
zurücksetzt, mit einem Klick leeren statt Posten für Posten. Dazu spricht das
Projekt ab sofort zuerst Deutsch: Anleitung, Änderungsprotokoll und diese
Ankündigung stehen oben auf Deutsch, Englisch klappt darunter auf.

> [!important]
> **Die Doku-Dateien heißen anders.** `README.md`, `CHANGELOG.md` und
> `ROADMAP.md` sind jetzt die **deutschen** Fassungen; die englischen liegen
> daneben als `README.en.md`, `CHANGELOG.en.md` und `ROADMAP.en.md`. Alte Links
> auf `README.de.md` laufen ins Leere — wer aus einem Lesezeichen kommt, geht
> einmal über die Projektseite.

### Neu

- ⭐ **Das Handelslager lässt sich sichern, zurückholen und in einem Zug
  leeren** — dieselben vier Griffe, die das Werkstatt-Lager schon hatte, an
  derselben Stelle und mit denselben Worten: *Als Sicherung (.json)*, *Als
  Tabelle (.csv)*, *Sicherung einlesen* und *Lager löschen* in Rot.

  Der Grund ist derselbe wie drüben: Das Handelslager ist Handarbeit, die es
  nirgends sonst zu holen gibt. Und nach einem Patch, der alle Ware
  zurücksetzt, ist der Laderaum im Spiel leer — im Werkzeug aber noch voll.
  Posten für Posten von Hand zu löschen macht niemand, also blieb ein falsches
  Lager stehen und die Verkaufsrechnung log. Ein Klick räumt jetzt alles weg,
  nach einer Rückfrage mit der Zahl der Posten.

  Die Tabelle führt Ware, Menge, das Kennzeichen *gestohlen* und den Lagerort —
  Semikolon und Komma, wie ein deutsches Tabellenprogramm es erwartet.

  ⚠ **Die Sicherung des anderen Lagers wird abgelehnt.** Beide Dateien sehen
  von aussen gleich aus; ohne diese Weiche hätte das Handelslager eine
  Rohstoff-Sicherung klaglos angenommen, alles darin verworfen und ein
  **leeres** Lager gespeichert — mit der Meldung „0 Posten eingelesen". Jetzt
  steht stattdessen da, welche Sicherung wohin gehört.

### Geändert

- **Die Raffinerie-Ausbeute ist eingeklappt, bis man sie braucht.** Der Block
  war der längste auf der Lager-Seite — Einheit, Lagerort, ein sieben Zeilen
  hohes Tippfeld, Vorschau und Knopf. Wer nur schnell einen Posten von Hand
  einträgt, rollte an alldem vorbei, und die eigene Lagerliste lag darunter
  ausser Sicht. Ein Klick auf die Überschrift klappt ihn auf; die Lage wird
  gemerkt, wer also nach jedem Raffinerie-Lauf abtippt, findet ihn offen vor.

- ⭐ **Deutsch ist die Hauptsprache des Projekts.** Das betrifft alles, was man
  auf GitHub zu sehen bekommt: die Anleitung, das Änderungsprotokoll, den
  Ausblick, die Release-Texte (Deutsch oben, Englisch aufklappbar) und die
  Infobox der Projektseite. **Englisch bleibt vollständig gepflegt** — es steht
  nur nicht mehr zuerst.

- **Sicherheitsseite und Verhaltensregeln gibt es endlich auf Deutsch.** Beide
  lagen bisher **nur** auf Englisch. In einem Projekt, dessen Hauptsprache
  Deutsch ist, ist ausgerechnet die Sicherheitsseite die falsche Stelle zum
  Sparen.

- **Der Fußbereich der Anleitung sieht aus wie in den anderen Projekten.**
  Der Autor-Block stand mitten im Text; er steht jetzt unten, mittig, mit Bild
  — und der Ko-fi-Verweis dort, wo jemand ankommt, der bis zum Ende gelesen hat.

- Das sichere Schreiben steht jetzt **einmal** in `pfade.json_sichern()` statt in
  jedem Modul neu. Zwei Fassungen derselben Regel gehen irgendwann auseinander —
  genau das war hier passiert.

### Behoben

- **Beide Lager legen jetzt eine Vorgängerfassung an.** Werkstatt-Lager und
  Handelslager schrieben zwar atomar — erst in eine Nebendatei, dann umbenennen —,
  aber **ohne Rückfall**: Ein versehentlich geleertes oder beschädigtes Lager war
  endgültig weg. Der Bauplan-Bestand hatte diese Sicherung von Anfang an, die
  beiden Lager nie. Jetzt entstehen `rohstoffe.bak.json` und
  `handelslager.bak.json` genau wie `bestand.bak.json`.

  Dort wiegt es sogar schwerer als beim Bestand: Freigeschaltete Baupläne
  liessen sich aus der `Game.log` neu aufbauen, eingelagerte Ware nicht — das
  sind reine Handeingaben, die es nirgends sonst zu holen gibt.

- **Die Oberflächenprüfung hat die halbe Anwendung nie aufgebaut.** In ihrer
  Seitenliste fehlten sechs Seiten — die ganze Werkstatt (Herstellung, Bergbau,
  Mein Lager) und der ganze Handel (Verkauf, Handelslager). Sie meldete
  trotzdem zuverlässig „kein deutscher Text in der englischen Oberfläche".
  Jetzt besucht sie alle achtzehn und schlägt selbst an, wenn eine neue Seite
  dazukommt, ohne eingetragen zu werden.

## v3.4.0 - 2026-08-30

Der Laderaum ist voll — und jetzt? Der neue Bereich **Handel** sagt dir, wo du
deine Ware los wirst und was sie je SCU bringt. Für mehrere Waren auf einmal,
sortiert danach, wie viele davon ein Ort überhaupt abnimmt: Ein Stopp bringt
meist mehr als drei.

Dazu: ein eigenes Lager für Handelsware, der Filter **„Kann zugehen"** für
Baupläne, die du dir unbemerkt verbaust, und die Raffinerie-Ausbeute tippst du
jetzt in einem Rutsch ab statt in 24 Feldern.

### Neu
- ⭐⭐ **„Kann zugehen" — der Filter für das, was du dir unbemerkt verbaust.**
  280 der 353 Aufträge haben eine **Ruf-Obergrenze**: Steigst du bei der
  Fraktion darüber, werden sie dir nicht mehr angeboten — und ihre Baupläne sind
  für diesen Spielstand weg. Im Spiel steht das nirgends.

  Der neue Filter in der Bauplan-Liste zeigt genau die Baupläne, die dir fehlen
  und **nur** über solche Aufträge zu bekommen sind. In einem echten Bestand
  waren das **199 von 738**.

  Bei jedem betroffenen Bauplan steht die Grenze jetzt auch in der Herkunft:
  *„⚠ Zu ab Elite Contractor (95.250 Ruf)"*.

  ⚠ **Ein offener Weg genügt.** Führen fünf Aufträge zu einem Bauplan und einer
  davon hat keine Obergrenze, wird nicht gewarnt — sonst stünde die Warnung
  überall und niemand nähme sie noch ernst.

  ⚠ **Was das Werkzeug NICHT sagt: wie weit du noch weg bist.** Der eigene
  Ruf-Stand steht nicht in der `Game.log` — nachgemessen über 22 Protokolle,
  dort taucht der Ruf ausschließlich als Verbindungszeile zu CIGs Dienst auf.
  Deshalb heißt es „ab wann zu" und nicht „dir bleiben noch 4.200".

- ⭐ **Raffinerie-Ausbeute in einem Rutsch eintragen.** Unter „Mein Lager" gibt
  es jetzt ein Feld, in das du die Zeilen so abtippst, wie sie im Spiel stehen:

  ```
  Titanium 295 188
  Aslarite 287 8
  Heart of the Woods 500 12
  ```

  Beim Tippen rechnet das Werkzeug mit und zeigt, was hineinginge; kaputte
  Zeilen stehen einzeln mit Grund daneben. Ein Knopf, alle Posten drin — der
  Lagerort gilt für alle. Sechs Posten waren über das Formular darüber **24
  Eingaben**, jetzt sind es sechs Zeilen.

  **Einheit umschaltbar: cSCU oder SCU.** Das Raffinerie-Terminal rechnet in
  cSCU („GEWONNENE MATERIALIEN (cSCU)"), die Gegenstands-Anzeige im Lager in
  SCU (`0.889 SCU`). Beide Bildschirme lassen sich so abtippen. Gegengerechnet:
  272 cSCU aus dem Terminal sind dieselben 2,728 SCU wie die sieben Stapel im
  Inventar.

  **Und das Mengenfeld selbst kann jetzt cSCU.** Rechts daneben sitzt ein
  Kästchen: Haken rein, und die Zeile heißt „Menge (cSCU)" — dann tippst du die
  Zahl vom Raffinerie-Bildschirm ab, ohne durch 100 zu teilen. Ohne Haken bleibt
  es bei SCU, wie es die Gegenstands-Anzeige im Lager zeigt.

  Das ist der bequemere Weg: Am Raffinerie-Terminal stehen alle Zeilen
  untereinander, im Inventar musst du jeden Stapel einzeln mit der Maus
  anfahren. Die Einstellung bleibt gemerkt, und die Beschriftung sagt immer,
  welche Einheit gerade gilt — sonst wäre jede Eingabe stillschweigend
  hundertfach daneben.

  **Der Lagerort bleibt stehen** — auch nach dem Eintragen und über den
  Programmstart hinweg. Wer eine Ausbeute einträgt, trägt sechs Posten am
  selben Ort ein; ihn jedes Mal neu zu wählen war reine Tipparbeit.

  **Bei einem vertippten Namen steht der wahrscheinlichste Treffer daneben** —
  „Aslerite" gibt es nicht als Rohstoff. Meintest du: Aslarite? Zugeordnet wird
  trotzdem nichts von allein; die Entscheidung bleibt beim Menschen.

  ⚠ **Automatisch geht es nicht, und das ist gemessen, nicht vermutet.** Der
  Raffinerie-Auftrag steht **nicht** in der `Game.log` — über 22 Protokolle
  nachgesehen: `Refinery` kommt 58-mal vor, ausschließlich als Ladezeile für
  die 3D-Modelle des Decks; `Aslarite`, `Agricium` und `cSCU` **kein einziges
  Mal**. Bilderkennung bräuchte Zusatzpakete und fällt damit aus.

- ⭐ **„Was bringt am meisten?" — der nächste sinnvolle Schritt, unter dem
  Fortschritt.** Die Prozentzahl sagt, wo du stehst, aber nicht, was dich
  weiterbringt. Jetzt stehen darunter die zehn Aufträge, aus denen dir noch die
  meisten Baupläne fehlen — mit Fraktion, Belohnung und nötigem Rang.

  Der oberste bringt in einem echten Bestand **44 fehlende Baupläne auf einen
  Schlag**. Gerechnet wird auf Daten, die ohnehin geladen sind.

- **Zwei Angaben an jedem Bauplan, die es sonst nirgends gibt:**

  | | |
  |---|---|
  | 👥 **Im Team teilbar** | „den könnt ihr zu fünft laufen, jeder bekommt die Baupläne". ⚠ Steht nur da, wenn **alle** Wege teilbar sind — sonst stünde die Staffel am falschen Auftrag |
  | ⏱ **Wiederholsperre** | „Wieder verfügbar nach 2 Std 30 Min". Werte von einer Minute bis zu einer Woche; genannt wird die kürzeste |

  Beides kommt aus CIGs eigenen Vertragsdaten (`canBeShared`,
  `personalCooldownTime`) und war bisher nur in den Rohdaten zu sehen.


- ⭐⭐ **Handel — zwei neue Reiter: „Handelslager" und „Verkauf".**
  Die Frage, die bisher fehlte: *wo werde ich meine Ladung los, und was bringt
  sie je SCU?*

  **Der Verkaufs-Reiter** beantwortet sie für **mehrere Waren auf einmal**.
  Sortiert wird nicht nach dem höchsten Preis, sondern danach, **wie viele
  deiner Waren ein Ort überhaupt abnimmt** — denn das ist der Unterschied, der
  zählt. Gemessen am 30.08.2026 für 100 SCU Gold, 40 Copper und 25 Iron:

  | Weg | Erlös |
  |---|---|
  | alles an **einem** Ort | 3.533.000 aUEC |
  | jede Ware am je besten Ort | 3.566.000 aUEC |

  **Ein Prozent mehr für zwei zusätzliche Anflüge.** Genau diese Antwort geben
  die bekannten Handelsseiten nicht, weil sie immer nur eine Ware betrachten.

  **Das Handelslager** ist bewusst vom Werkstatt-Lager getrennt: Das eine ist
  Baumaterial, das man behält, das andere Ladung, die man loswerden will. Ein
  Knopf im Verkaufs-Reiter übernimmt den ganzen Bestand in die Auswahl.

  Beide Listen sind echte Tabellen — Ware · Ort · SCU · Preis 1 SCU ·
  Gesamtpreis, Zahlen rechtsbündig untereinander.

- **Gestohlene Ware.** Statt einer Güte (die beim Verkauf nichts ändert, und
  erbeutete Ladung hat ohnehin immer Q 0) gibt es im Handelslager den Haken
  *„als gestohlen markiert"*. Der Verkaufs-Reiter blendet dann auf die
  **15 Terminals**, die keine Fragen stellen (`is_nqa` bei UEX) — sieben davon
  mit Ankaufgeboten.

- **Preise selbst auffrischen.** Ein Knopf holt die Preise sofort, statt auf den
  täglichen Abruf zu warten — **einmal pro Stunde**. Solange die Sperre läuft,
  zählt der Knopf die Restzeit selbst herunter und wechselt dabei die Farbe
  (grau → gold → grün). Kein Rot: Der Knopf ist gesperrt, *weil* der Abruf
  geklappt hat.

- **Im Mengenfeld darf gerechnet werden** — `100+5` ergibt 105. Klickt man eine
  Zeile an, steht ihre Menge im Feld und lässt sich mit `+5` oder `−12`
  nachjustieren. Dasselbe Verhalten wie im Werkstatt-Lager.

### Geändert
- **Ware und Lagerort kommen aus geschlossenen Listen** — wie im Werkstatt-Lager.
  Eingetragen werden kann nur, was UEX auch kennt; zu Vertippern werden
  ähnliche Namen vorgeschlagen.

- `preise.py` schloss „Preise je Terminal" bisher ausdrücklich aus („weitere
  2,1 MB Daten und ein anderes Werkzeug"). Der Satz stimmte nicht mehr: Der
  volle Abzug ist 1,04 MB und aufgeräumt abgelegt 293 KB. Der Kopf der Datei
  sagt jetzt, wo die Grenze wirklich verläuft.

- ⭐ **Die Gruppen der Seitenleiste lassen sich zuklappen** — Baupläne,
  Werkstatt, Handel, Einstellungen, Info. Ein Klick auf die Überschrift, der
  Zustand bleibt bis zum nächsten Start erhalten.

  Das ist der dritte Hebel gegen die Fensterhöhe: Wer Werkstatt, Handel und
  Einstellungen zuklappt, drückt den Platzbedarf der Leiste von **1020 auf
  696 Pixel**, und die Mindesthöhe des Fensters geht mit. Vorschlag von
  **Morkhan (KRT)**.

  ⚠ Öffnet man einen Reiter aus einer zugeklappten Gruppe, klappt sie von
  selbst auf — sonst stünde man auf einer Seite, deren Eintrag in der Leiste
  gar nicht zu sehen ist.

- **Die Seitenleiste sieht überall gleich aus.** „Für Fortgeschrittene" hat
  jetzt denselben Klapp-Pfeil wie die Gruppen und sitzt in der Gruppe
  „Einstellungen", statt einzeln unten zu kleben — dahinter liegen Pfade,
  Erkennung und der Bauplan-Bestand, also Dinge, die man einstellt. Alle Klapp-Pfeile benutzen dasselbe Symbol
  wie der Rest des Programms — vorher waren es Textzeichen, die je nach
  Systemschrift anders aussahen.

- **„Star Citizen starten", Kaffee und Discord stehen fest am Fuß der Leiste**
  und rollen nicht mehr mit. Dazu hat die Leiste einen sichtbaren Rollbalken:
  Ohne ihn wirkte eine aufgeklappte Gruppe leer, wenn ihre Einträge unterhalb
  des Fensterrands lagen.

- ⭐ **„Bauplan-Bestand" liegt jetzt hinter „Für Fortgeschrittene."** Die Seite
  schreibt am eigenen Bestand — einlesen, überschreiben, zurücksetzen —, stand
  aber zwischen lauter harmlosen Einstellungen und wurde im Vorbeigehen
  angeklickt. Erreichbar bleibt sie, nur nicht mehr nebenbei.

- **Der Knopf „Protokolle erneut einlesen" ist rot.** Er stößt einen Lauf über
  hunderte Protokolle an und schreibt dabei am Bauplan-Stand. Rot **dauerhaft**,
  nicht erst beim Überfahren — ein Knopf, der erst warnt, wenn die Maus schon
  darauf steht, warnt niemanden. Beides gefunden von **Morkhan (KRT)**, nachdem
  er ihn versehentlich gedrückt hatte.

- **„Mein Lager" bedient sich jetzt wie das Handelslager.** Rohstoff und
  Lagerort sind Auswahlfelder: tippen **oder** den Pfeil anklicken und
  aussuchen. Die Beschriftungen stehen über den Feldern statt daneben, damit
  die aufgeklappte Liste nichts verschiebt. Dieselbe Bedienung an beiden
  Stellen — wer die eine kann, kann die andere blind.

- ⭐⭐ **Die Raffinerie-Ausbeute verlor ihren Lagerort.** Wer „Levski" gewählt
  hatte, bekam die ganze Ausbeute **ohne Ort** eingebucht — und damit als eigene
  Stapel neben dem bereits vorhandenen Bestand. Ursache: Der Ortsname lief durch
  eine Funktion, die eine Eingabe auf einen bekannten **Rohstoff** zieht; ein
  Ortsname steht dort nie drin, also kam nichts zurück.

  Dazu hat der Block jetzt ein **eigenes Feld „Lagerort für diese Ausbeute"**.
  Vorher galt stillschweigend der Ort aus dem Formular weiter oben — das war
  weder sichtbar noch zu ändern, ohne hochzurollen.

- **„Bitte hol die neue Version selbst" kam zur falschen Zeit.** Wer auf
  „holen" klickt, während GitHub die Dateien noch baut, wurde auf die
  Releases-Seite geschickt — wo sie in dem Moment auch nicht liegen. Jetzt steht
  dort, was wirklich los ist: *„Diese Fassung wird gerade noch gebaut."*

- ⭐ **Das Fenster ließ sich nicht mehr kleiner ziehen.** Die Mindesthöhe wurde
  aus dem Platzbedarf der Seitenleiste gerechnet — mit jedem neuen Reiter wuchs
  sie mit und lag zuletzt bei **1028 Pixeln**. Jetzt sind es **380**: Seit die
  Leiste rollt und ihre Gruppen klappbar sind, geht bei einem kürzeren Fenster
  nichts verloren.

- **Beim Löschen sprang die Liste nach ganz oben.** Wer einen Posten weit unten
  entfernte, musste sich neu zurechtfinden — die Liste wird beim Löschen neu
  gezeichnet, und die Rollfläche stand danach wieder am Anfang. Die Stelle
  bleibt jetzt erhalten, im Werkstatt- wie im Handelslager.

### Behoben
- ⚠⚠ **Bei der Textquelle „Original" wurde in die falsche Datei geschrieben.**
  Wer sein Spiel auf Deutsch stellt, bekam die Angaben in die **englische**
  `global.ini` — die das Spiel nie liest. Eingetragen wurde korrekt, angekommen
  ist nichts, und die Statuszeile meldete trotzdem Erfolg.

  Der Grund: Das Werkzeug ging eine feste Reihenfolge durch — erst `english`,
  dann `german_(germany)` — und nahm die erste Datei, die es gab. Beide gibt es
  fast immer, also gewann **immer Englisch**. Welche Sprache das Spiel wirklich
  liest, steht in der `user.cfg` (`g_language`) — die Zeile hat das Werkzeug
  seit jeher selbst **geschrieben**, aber nie gelesen.

  Jetzt entscheidet `g_language`. Steht dort nichts, bleibt es bei Englisch —
  ohne den Eintrag startet Star Citizen ohnehin so.

  Das erklärt vermutlich, warum Änderungen an den Auftragstexten monatelang
  nicht ankamen. Betroffen war nur „Original"; die Quellen **Deutsch** und
  **StarStrings** bringen ihre Sprache selbst mit.


- Ein Knopf, der zur Laufzeit umbeschriftet wird, holte nach dem Überfahren mit
  der Maus die alte Farbe zurück.


- ⭐ **Das Fenster passte auf 1920×1080 nicht mehr auf den Bildschirm.** Mit der
  Gruppe „Handel" brauchte die Seitenleiste 1020 Pixel, und daraus wurde eine
  **Mindesthöhe größer als der Monitor** — die hält Tk dann gegen jedes
  Verkleinern, das Fenster stand über der Taskleiste hinaus und man kam an
  alles darunter nicht mehr heran. Gefunden von **Morkhan (KRT)** am ersten Testtag.

  Zwei Änderungen: Die Mindesthöhe wird jetzt auf den Bildschirm gedeckelt, und
  die **Seitenleiste rollt**, wenn sie nicht ganz hineinpasst — sonst wären die
  unteren Reiter einfach abgeschnitten gewesen.

- Der **Diagnosebericht** nennt jetzt Fenstergröße und Mindestmaß. Beim Fund
  oben stand dazu keine einzige Zahl darin, obwohl genau sie den Fehler
  ausmachte.

### Danke
- **Morkhan (KRT)** für die Idee zu diesem Reiter, für den Fund, dass das
  Fenster nicht mehr auf den Bildschirm passte, und für den Gedanken, dass
  ein Ort, der die ganze Ladung nimmt, mehr wert ist als der beste Einzelpreis.

## v3.3.5 - 2026-08-30

### Behoben

- ⚠ **Drei Baupläne konnten nie zueinander finden.** Beim Vergleichen werden
  Anführungszeichen angeglichen — gerade, typografische, französische. In der
  Tabelle fehlte ausgerechnet das **öffnende** typografische:
  `SW16BR1 “Buzzsaw” Repeater` wurde zu `sw16br1 “buzzsaw' repeater`, das
  schließende angeglichen, das öffnende nicht.

  Betroffen sind die drei `SW16BR…`-Repeater. Wer sie aus einer anderen Quelle
  hatte — Log, Zusatzprogramm, Import —, bei dem galten sie dauerhaft als **fehlend**,
  obwohl sie im Bestand standen.

  Aufgefallen beim Abgleich einer von Hand geführten Liste gegen den Katalog,
  nicht durch eine Meldung: Niemand vermutet ein Anführungszeichen dahinter.
  Der Selbsttest zieht jetzt alle gängigen Anführungszeichen durch die
  Vergleichsform und verlangt dasselbe Ergebnis.

## v3.3.4 - 2026-08-30

### Behoben

- **Baupläne, die im Spiel einmal anders hießen, werden wiedererkannt.** Die
  Übersetzung benennt Gegenstände gelegentlich um. Wer den Bauplan vorher bekam,
  trug den alten Namen für immer im Bestand — und der Katalog kannte ihn nicht.

  | Im Bestand | Heute im Katalog |
  |---|---|
  | `BlackFire Racing Flight Suit` | `Neutrino Racing Flight Suit BlackFire` |
  | `BlueFlame Racing Helmet` | `Neutrino Racing Helmet BlueFlame` |

  Dieselben Wörter, andere Reihenfolge, ein Reihenname mehr — ein
  Zeichenketten-Vergleich fängt das nie.

  ⚠ **Zugeordnet wird nur, wenn es eindeutig ist:** wenn **genau ein**
  Katalogeintrag sämtliche Wörter des alten Namens enthält, und der Name
  mindestens zwei Wörter hat. `Parallax` allein steckt in fünf Einträgen und
  bleibt deshalb stehen. Ein falsch zugeordneter Bauplan wäre schlimmer als
  einer, der offen als unbekannt ausgewiesen ist.

  Der vorhandene Stand wird beim nächsten Start mit angeglichen.

  Gefunden an den Daten von **Morkhan (KRT)** 🙏

## v3.3.3 - 2026-08-30

### Behoben

- ⚠⚠ **Das Werkzeug hat sich die eigene Erkennung verdorben.** Wer die Angaben
  am Gegenstand eingeschaltet hat — Klasse, Größe, Gütegrad im Spielnamen —,
  bekam ab dann jeden neu freigeschalteten Bauplan **falsch gespeichert**.

  Der Grund: Das Spiel meldet den Bauplan mit dem Namen, der gerade in seiner
  Textdatei steht. Und dort steht seit der Einfügung nicht mehr „Balandin",
  sondern **„Balandin (S3 B Military)"**. Genau das wurde abgelegt. Der Katalog
  kennt den Namen nicht — der Bauplan galt als **nicht vorhanden**, in der
  Liste fehlte das Häkchen, der Fortschritt blieb zu niedrig, und mit jedem
  weiteren Fund wurde es schlimmer.

  Bei einem Melder waren es **zwölf** Baupläne. Aufgefallen ist es erst, weil
  seit v3.3.2 im Bericht steht, welche Namen der Katalog nicht kennt — die
  Liste las sich wie ein Auszug aus dem Spiel, nur mit Anhang.

  **Behoben in beide Richtungen:** Neue Funde werden unter ihrem Katalognamen
  abgelegt, und der vorhandene Stand wird beim nächsten Start einmal
  angeglichen. Es geht nichts verloren und niemand muss etwas tun.

  ⚠ Die Klammer wird dabei **nur** abgeschnitten, wenn sie die Ursache ist:
  39 Baupläne heißen selbst so („A03 Sniper Rifle Magazine (15 cap)",
  „Artimex Arms (Modified)"). Die Regel greift nur, wenn der volle Name
  unbekannt und der gekürzte bekannt ist — damit auch bei einem Anhang, den es
  heute noch gar nicht gibt.

  Gemeldet von **Morkhan (KRT)** 🙏

### Dank

**Morkhan (KRT)** ist an diesem Tag dreimal fündig geworden, und der letzte
Fund war der schwerste: ein Fehler, der jeden Nutzer mit eingeschalteten
Angaben betrifft und mit der Zeit immer weiter auseinanderläuft. Danke 🙏

## v3.3.2 - 2026-08-30

### Neu

- **Der Bericht sagt jetzt auch, *welche* Baupläne der Katalog nicht kennt** —
  nicht nur, wie viele. Bis zu zwölf Namen, danach „… und N weitere".

  Die Zahl allein sagt nur, dass etwas nicht zusammenpasst. Die Namen sagen
  meistens auch gleich, warum: ein ganzes Rüstungsset, das der Katalog noch
  nicht führt, oder eine abweichende Schreibweise. Ohne sie müsste jemand die
  Datei von Hand mit dem Katalog vergleichen — dann ist die Angabe im Bericht
  wertlos.

## v3.3.1 - 2026-08-30

### Behoben

- ⚠⚠ **Der eingetippte Name kam nicht mit.** Wer im Fehlerbericht seinen Namen
  einträgt, sieht ihn sofort im Kasten — abgeschickt, kopiert und gespeichert
  wurde trotzdem die Fassung von vorhin, also „Von: nicht angegeben".

  Der Grund: Die vier Knöpfe arbeiteten mit dem Bericht, der beim **Öffnen der
  Seite** gebaut wurde; das Nachzeichnen änderte nur die Anzeige. Über dem
  Kasten steht „Du siehst vorher genau, was du verschickst" — dann muss auch
  genau das rausgehen. Jetzt kommt der Text aus dem Kasten.

  Gemeldet von **Morkhan (KRT)** 🙏 — *„bei mir stehts drin, aber wenn ichs
  verschicke wohl nicht."*

- ⚠ **Zwei Zahlen für denselben Bestand.** Der Fehlerbericht meldete 315
  Baupläne, die Bauplan-Liste zeigte 292 — und beide hatten recht: Der Bericht
  zählt die gespeicherten Einträge, die Liste geht den Katalog durch und hakt
  ab, was man davon hat. Ein Bauplan, den der Katalog nicht kennt, fehlt in der
  zweiten Zahl.

  Der Bericht nennt die Differenz jetzt selbst: „315 Baupläne · 292 davon im
  Katalog, 23 unbekannt". Damit ist es kein Widerspruch mehr, sondern eine
  Auskunft — und zwar die interessantere.

  Gemeldet von **Morkhan (KRT)** 🙏

### Dank

**Morkhan (KRT)** hat beide Fehler am Tag der Veröffentlichung gefunden, mit
Bildschirmfotos und einer Beschreibung, die den Fehler auf Anhieb erklärte.
Danke dafür 🙏

## v3.3.0 - 2026-08-30


### Neu

- ⭐⭐ **Die Werkstatt — drei neue Seiten.** Der Bauplan war bisher das Ende der
  Auskunft: „du hast ihn" oder „dir fehlt er". Jetzt beantwortet das Werkzeug
  auch, was danach kommt.

  | Seite | Die Frage, die sie beantwortet |
  |---|---|
  | **Herstellung** | Was braucht dieser Bauplan — und was wird daraus? Zutaten, Herstellzeit und die Werte des fertigen Gegenstands, für **1.597** herstellbare Dinge |
  | **Mein Lager** | Was habe ich? Material, Menge, Qualität und Lagerort, von Hand gepflegt. Im Rezept steht dann, was fehlt |
  | **Bergbau** | Wo bekomme ich das? Rohstoff eintippen → seine Fundorte. Ort eintippen → was es dort gibt. **48 Orte, 38 Erze** |

  **Und die Qualität zählt mit.** Ein Regler je Zutat zeigt, was *dein* Material
  aus den Werten macht — bei **1.524 der 1.597** Baupläne tragen die Daten das
  mit. Wer 900er Iron hat und 500er Riccite, sieht genau, was dabei herauskommt.

- ⭐⭐ **Ins Lager kommt nur noch, was es im Spiel wirklich gibt** — Rohstoff
  **und** Lagerort. Der Knopf „Trotzdem eintragen" ist weg.

  Der Grund ist kein Ordnungssinn: Ein freies Textfeld heißt, dass jemand
  Schimpfwörter, Religiöses oder Politisches einträgt, ein Bildschirmfoto macht
  und es verbreitet. Am Ende fragt niemand, wer getippt hat — es steht in diesem
  Werkzeug.

  | Feld | Auswahl | Quelle |
  |---|---|---|
  | Rohstoff | **52 Namen** — 39 Mineralien, 13 Pflanzen | Spieldaten |
  | Lagerort | **158 Stationen, Städte und Außenposten** | UEX Corp |
  | Qualität | 0–1000, alles andere wird abgelehnt | |

  Der Lagerort bleibt **freiwillig** — leer ist weiterhin erlaubt. Und liegt
  noch keine Ortsliste vor (erster Start ohne Netz), blockiert das Feld nicht.

- ⭐ **Die 13 Pflanzen sind neu dabei** — Flareweed, Heart of the Woods, Sunset
  Berry, Golden Medmon und die übrigen. Der Watcher kannte sie nicht: Sie stehen
  nicht bei den Mineralien, sondern als Vorkommen an den Fundorten. Sie werden
  von Hand geerntet und lassen sich jetzt mit Qualität einlagern.

- ⭐ **Die Suche in der Herstellung findet auch die Zutat.** „ric" brachte
  „Lo**ric**a" und „Fab**ric**ation" — Zufallstreffer — und nie die 83 Baupläne
  mit Riccite. Und wo nichts herauskommt, steht das jetzt da: **26 der 52**
  Rohstoffe kommen in keinem Rezept vor, alle Pflanzen darunter. Das Suchfeld
  heißt deshalb jetzt „Bauplan oder Rohstoff …" statt „Suchen …".

- ⭐ **„Kaufen oder abbauen?" — die Frage, die nach „dir fehlt" kommt.** Neben
  jeder fehlenden Zutat steht jetzt, was das Zukaufen kosten würde — oder dass
  es **gar nicht geht**.

  Der Befund dahinter ist der eigentliche Gewinn: Von den 26 Rohstoffen, die in
  Rezepten vorkommen, sind **sieben nirgends käuflich** — Aslarite, Lindinium,
  Ouratite, Quantainium, Riccite, Savrilium, Torite. Und **fünf davon stehen
  gleichzeitig auf der Zerlege-Sperrliste**: weder zu kaufen noch aus einem
  zerlegten Stück zurückzuholen. Das sind die echten Engpässe beim Herstellen,
  und bisher stand das nirgends.

  > ⚠ „Nicht kaufbar" wird auch so geschrieben — nie als „0 aUEC". Sonst sucht
  > jemand am Terminal nach einem Schnäppchen, das es nie gab.

  > ⭐ **Am Terminal gekaufte Ware hat immer Qualität 500** — den Nullpunkt.
  > Ein daraus gebauter Gegenstand bekommt auf **jede** Eigenschaft genau
  > ×1,000. Besser wird er ausschließlich mit selbst abgebautem Erz darüber.
  > Deshalb steht die Qualität jetzt am Preis: Ohne sie liest sich „kaufen"
  > wie ein gleichwertiger Weg, der bloß Geld statt Zeit kostet — und das ist
  > er nicht.
  >
  > Gemessen über alle Rezepte des Spielstands 4.10.0: Bei **5.025 von 5.219**
  > Qualitätswirkungen liegt der Nullpunkt exakt bei Q 500.


  Die Preise kommen von der [UEX Corp](https://uexcorp.space)-Schnittstelle,
  **höchstens einmal am Tag** und im Hintergrund. ⚠ Sie werden **nicht
  mitgeliefert** — dieselbe Regel wie bei scmdb. Ohne Netz bleibt der letzte
  Stand; ist gar keiner da, entfällt die Angabe still, und die Seite sieht aus
  wie vorher.

  Keine Handelsrouten, keine Preise je Terminal, keine Frachtplanung: Der
  Watcher beantwortet „kaufen oder abbauen?", nicht „wo am teuersten
  verkaufen?".

- ⭐⭐ **Scan-Signatur — aus der Zahl des Scanners wird ein Name.** Der
  Bergbau-Scanner im Spiel zeigt einen Wert und verrät nicht, was dahintersteckt.
  Tipp ihn im Bergbau ein, und der Watcher sagt dir, **welches Erz** es ist und
  aus **wie vielen Brocken** das Vorkommen besteht.

  | Eingabe | Bedeutung |
  |---|---|
  | `8600` | genau dieser Wert |
  | `~8600` | ±10 % Spielraum |
  | `12000-13000` | alles dazwischen |

  > ⚠ Ohne die Tilde wird **nichts** gerundet. Wer daneben liegt, bekommt „Kein
  > Erz hat diese Signatur" statt eines Treffers, der ihn zum falschen Brocken
  > schickt.

  Die Seltenheit begrenzt dabei, wie viele Brocken es überhaupt sein können —
  Quantainium ist legendär, also höchstens zwei. Ein Vorkommen mit drei kann es
  nicht geben, und der Rechner behauptet es auch nicht.

- ⭐ **Welche Raffinerie am meisten herausholt** — unter jedem Erz stehen jetzt
  alle zwanzig Raffinerien mit ihrem Bonus, beste zuerst, dazu die Spannweite.
  Und die ist kein Rundungsfehler: Bei **Bexalite liegen 18 Prozentpunkte**
  zwischen der besten und der schlechtesten Wahl, bei Quartz 16, bei Titanium 15.

  Stationen mit gleichem Profil stehen in einer Zeile (`CRU-L1 +1 weitere`).
  Erze, bei denen es keinen Unterschied macht, sagen das ausdrücklich, statt
  zehn Nullzeilen zu zeigen.

- **Was beim Zerlegen NICHT zurückkommt.** Sechs Rohstoffe stehen auf CIGs
  Sperrliste — Lindinium, Quantainium, Riccite, Ouratite, Stileron, Savrilium.
  Beim Rest bekommt man die Hälfte wieder. Enthält ein Rezept einen davon, steht
  es jetzt darunter: Ein Bauteil daraus ist eine Einbahnstraße.

- **Prozent und Spanne bei jeder Qualitätswirkung.** `× 0.867` muss man im Kopf
  umrechnen — daneben steht jetzt `−13,28 %`. Und darunter, was überhaupt
  erreichbar wäre: `Q 0–1000 · ×1.2–0.8 · Nullpunkt 500`. Ohne das sagt ein
  Faktor nicht, ob noch viel geht oder fast nichts mehr.

- **Star Citizen Fan Content** — die offizielle „Made by the Community"-Grafik
  aus dem Fankit steht jetzt in der Anleitung, und der vollständige Hinweis nach
  dem Fankit Agreement auch **im Programm** unter „Danke & Lizenzen". Wer ein
  Werkzeug benutzt, liest die Anleitung meist nie.

- **Ein Qualitäts-Regler je Material statt einem für alle.** Bisher gab es
  einen einzigen Regler, der allen Zutaten dieselbe Qualität gab — eine Lage,
  die man praktisch nie hat. Jetzt hat jedes Material seinen eigenen, und jeder
  startet bei deinem tatsächlichen Lagerwert.

  Damit lässt sich die Frage stellen, um die es wirklich geht: „Ich habe 500er
  Iron — was kommt raus, wenn ich 900er nähme, und was ändert sich dadurch am
  Riccite-Wert?" Ein Material, das drei Eigenschaften anhebt, hat trotzdem nur
  **einen** Regler; die drei Zeilen bewegen sich gemeinsam.

- **Das Lager zeigt, womit man den Rohstoff holt** — Hand, Fahrzeug oder
  Schiff, als eigene Spalte. Die Angabe steckt in den Bergbaudaten und
  beantwortet die Frage, die nach „habe ich genug?" kommt: „und wie komme ich
  an mehr?"

- **Das Lager ist durchsuchbar** — das Suchfeld ist jetzt immer da, nicht erst
  ab fünf Posten. Wer viel eingetragen hat, findet sonst nichts mehr; wer wenig
  hat, sieht am leeren Feld, dass es Suchen gibt.

- **Einen einzelnen Posten löschen**, während man ihn bearbeitet — roter Knopf
  neben „Änderung speichern", mit Rückfrage samt Name und Menge.

- **Die Herstellung filtert nach dem Material:** „Material reicht" oder
  „Material fehlt", gerechnet gegen dein Lager. Bei 1597 Bauplänen und dem
  aktuellen Lagerstand sind das 19 gegen 1573 — die Liste wird damit erst
  benutzbar.

  > ⚠ Gerechnet wird mit **deiner Liste**, nicht mit deinem Frachtraum. Den
  > kennt der Watcher nicht, und das steht auch oben auf der Seite.

  Dazu weiterhin der Filter „Bauplan vorhanden / fehlt" — beides zusammen
  beantwortet „was kann ich jetzt sofort bauen?".

- **Ein roter Knopf „Lager löschen"** — mit Rückfrage, damit niemand
  versehentlich seinen Bestand verliert. In der Frage steht, **wie viele
  Posten** verschwinden; „4 Posten werden entfernt" wiegt anders als „wirklich
  löschen?". Das Lager ist Handarbeit, die sonst nirgends liegt: kein Log,
  keine Datenquelle, nur deine Eingaben. Sichern lässt es sich mit dem Knopf
  daneben.

- ⭐ **Suche nach dem Auftrag.** „Retake" fand bisher nichts, obwohl sechs
  Baupläne aus Aufträgen mit diesem Wort stammen. Gesucht wird jetzt auch in
  **Auftragsname, Fraktion und Auftragsart** — „nine tails" findet drei
  Baupläne, „headhunters" 141, „bounty" 77.

  Darüber steht eine Übersicht, die die eigentliche Frage beantwortet: **Was
  gibt es in dieser Quest?** Bei „retake" etwa `Retake Platforms From Nine
  Tails — 3 Baupläne` und `Need multiple CFP outposts retaken — 3 Baupläne`.

  > **Und die Aufträge sind anklickbar.** Ein Klick zeigt nur noch die
  > Baupläne dieses einen Auftrags — bei „Retake Platforms From Nine Tails"
  > also `BUL-H4 Armor`, `BUL-H4 Helmet` und `H4-PBF Ammo Carrier`. Derselbe
  > Auftrag noch einmal angeklickt löst den Filter wieder; ein Filter, aus dem
  > man nicht herauskommt, wäre schlimmer als keiner.

  Darunter stehen die Baupläne selbst, mit Info-Zeichen, Abgabeort und Ruf.

- ⭐⭐ **Zwei Ebenen statt einer langen Liste — Oberkategorie und Unterart.**
  Die Art-Auswahl hatte dreissig Einträge: „Rüstung (Arme)", „Rüstung (Beine)",
  „Rüstung (Torso)", „Helm", „Rucksack", „Kleidung (Jacke)" … Wer eine ganze
  Rüstung zusammenstellt, sucht sich darin einen Wolf.

  Jetzt gibt es **sieben Gruppen** — Schiffswaffen, Schiffsmodule,
  Schiffswerkzeuge, FPS-Waffen, Ausrüstung, Rüstung, Kleidung — und darunter
  die feinen Arten:

  | Gruppe | Unterarten |
  |---|---|
  | Schiffswaffen (87) | Laserkanone 22 · Laser-Repeater 15 · Ballistische Kanone 13 · Ballistische Gatling 9 · Scattergun 6 · Mass Driver 4 · je 3 Distortion, Neutron, Tachyon |
  | Rüstung (303) | Helm 84 · Torso 70 · Arme 69 · Beine 69 · Unteranzug 11 |
  | FPS-Waffen (89) | Pistole 20 · Gewehr 18 · Schrotflinte 15 · MP 12 · Scharfschütze 11 · LMG 8 |
  | Schiffsmodule (157) | Kühler 45 · Generator 44 · Schild 37 · Radar 18 · Quantenantrieb 13 |
  | Ausrüstung (52) | Magazin 34 · Rucksack 15 · Behälter 3 |

  > **Was sich nicht bündeln lässt, bleibt allein stehen** — Andockkragen,
  > Frachtmodul und die übrigen Einzelgänger verschwinden nicht in einem
  > Sammeltopf, sie stehen unter den Gruppen.

  **Bauplan-Liste und Herstellung teilen sich dieselbe Einteilung.** Es sind
  dieselben Baupläne, also muss man auf dieselbe Art suchen können; beide
  Seiten fragen dasselbe Modul, damit es keine zwei Wahrheiten gibt.

  Die feinen Waffenarten stehen in keinem Datenfeld — sie stecken im Tag der
  Rezeptdaten (`BP_CRAFT_APAR_BallisticGatling_S4`).

- **Das Unterart-Feld sagt jetzt, dass es eines ist.** Statt „Alle Unterarten"
  steht dort „12 Unterarten — hier verfeinern", sobald es etwas zu holen gibt:
  *„niemand hat es auf Anhieb gefunden, erst nach Erklärung."*

- **Eigene Beobachtungen lassen sich abwählen** — jede Zeile hat ein ×.
  Wechselt die Staffel ein Rüstungsteil, wirft man die Beobachtung wieder raus.

- ⚠ **Wird ein beobachtetes Teil im Spiel verfügbar, siehst du es jetzt auch.**
  Der Filter „beobachtet" prüfte nur angeklickte Namen — ein Treffer auf ein
  Suchmuster blieb unsichtbar. Man beobachtete etwas und erfuhr nicht, dass es
  da ist. Jetzt erscheint es als ganz normale Zeile, mit Info-Zeichen,
  Abgabeort und Ruf. Im vorliegenden Bestand trifft das bereits auf zwei zu:
  `FBL-8u Undersuit SecondWind` und `Warden Backpack Purgatory Camo`.

- **Der Watcher zeigt jetzt, welche Aufträge gerade laufen** — und behält das
  über einen Neustart hinweg. Bisher war ein angenommener Auftrag nur eine
  Zeile im Verlauf; nach einem Neustart des Watchers war sie weg.

  Möglich wird das, weil Star Citizen nicht nur die Annahme ins Log schreibt,
  sondern auch jedes Ende. In den Protokollen eines einzigen Rechners: 701
  Annahmen, 303 Abschlüsse, 112 Rücknahmen, 57 Fehlschläge — jeweils mit
  derselben Missions-Kennung. Der Watcher geht das laufende Log einmal durch
  und führt Buch: angenommen und danach kein Ende gesehen heisst offen.

  > **Abgeschlossene verschwinden.** Wer an einem Abend zehn Aufträge macht,
  > soll nicht zehn tote Zeilen ansehen. Abschluss, Abbruch und Fehlschlag
  > nehmen den Auftrag aus der Anzeige — sofort, auch im laufenden Betrieb.

  Auch **geteilte** Aufträge zählen: Wer in der Gruppe einen Auftrag
  weitergereicht bekommt, sieht genauso, ob darin Baupläne für ihn stecken.

  Zwei Dinge kann das Log nicht wissen, deshalb stehen sie auch nicht da:
  Nach einem Neustart des **Spiels** beginnt ein frisches Protokoll — was
  davor lief, wird nicht behauptet. Und geht ein Auftrag durch einen Fehler im
  Spiel verloren, meldet das Spiel nichts. Für genau den Fall lässt sich jede
  Zeile mit einem Klick auf das × selbst ausblenden.

### Geändert

- **Die Daten kommen jetzt vom offiziellen SCMDB-Spiegel.** Krovax hat dafür
  eigens ein öffentliches Repo eingerichtet
  ([KrovaxCode/SCMDB_DATA](https://github.com/KrovaxCode/SCMDB_DATA)) — „for
  programmatic consumers". Das ist stabiler als der Weg über die Webseite, vor
  der ein Bot-Schutz steht. **scmdb.net bleibt als Rückfall**, falls der Spiegel
  einmal ausfällt. Danke an Krovax 🙏
- **„Fortschritt" heißt jetzt „Bauplan-Fortschritt".** Mit den neuen Seiten wäre
  der alte Name mehrdeutig gewesen.

### Behoben

- ⚠⚠ **Ein Klick auf „alte Protokolle neu einlesen" holte beim nächsten Start
  den kompletten Einrichtungsassistenten zurück** — bei einem Werkzeug, das
  längst eingerichtet war. Und wer ihn dann zumachte, hatte gar nichts mehr:
  Das Programm beendete sich **wortlos**, kein Overlay, keine Meldung, nichts
  im Fehlerbericht.

  Zwei Fehler in einer Kette:

  | | |
  |---|---|
  | Woran „erster Start" erkannt wurde | am Fehlen des **Lesestands** (`logstand.json`) — genau der Datei, die der Knopf mit Absicht löscht |
  | Was Abbrechen tat | das Programm beenden, **immer** — auch bei fertiger Einrichtung |

  Jetzt merkt sich das Werkzeug die abgeschlossene Einrichtung selbst, und
  Abbrechen beendet nur beim **echten** ersten Start. Wer den Assistenten
  wegklickt, will weiterarbeiten — nicht aufhören.

- ⚠⚠ **„Kaffee spendieren" und „Discord" taten gar nichts.** Beide Knöpfe unten
  links meldeten „wird geöffnet", und dann passierte nie etwas — auch im
  Fehlerbericht stand dazu keine Zeile.

  Der Grund steckt in der Linux-Fassung: Im AppImage zeigen die
  Bibliothekspfade in unser eigenes entpacktes Paket. Jedes daraus gestartete
  Systemprogramm lädt unsere Bibliotheken statt seiner eigenen und stirbt
  sofort. Pythons `webbrowser` meldet trotzdem Erfolg — es prüft nur, ob es
  etwas **gestartet** hat, nicht ob es überlebt.

  Die Hälfte der Verweise im Programm hatte die Gegenmaßnahme schon, die andere
  nicht. Jetzt gehen **alle** durch dieselbe Stelle: saubere Umgebung, `xdg-open`
  zuerst, `webbrowser` nur als Rückfall — und wenn es wirklich nicht klappt,
  steht die Adresse in der Statuszeile, statt dass der Knopf schweigt. Der
  Selbsttest lässt keinen direkten `webbrowser`-Aufruf mehr durch.

- ⚠⚠ **`SC_BP_NO_NET=1` hat nicht alles abgeschaltet, was es versprochen hat.**
  Katalog, Preise, Lagerorte, Serverstatus und die Update-Frage hielten sich
  daran — die **Übersetzungsquellen** und die **Auftragsdaten** nicht. Wer den
  Schalter setzt, will keine halbe Zusicherung. Jetzt hält sich jeder Abruf
  daran; einzige Ausnahme bleibt der Fehlerbericht, der ohnehin nur auf
  Knopfdruck rausgeht. Der Selbsttest lässt kein Modul mit Netzabruf mehr
  durch, das den Schalter nicht kennt.

  Die Anleitung nennt jetzt außerdem **jede** Verbindung einzeln samt Häufigkeit
  — vorher standen dort „zwei Dinge", inzwischen sind es fünf.

- ⚠ **Die Zahlen in der Anleitung waren einen Patch alt** — „655 von 722
  Bauplänen" statt der tatsächlichen **670 von 738**. Solche Zahlen veralten
  mit jedem Spiel-Patch, ohne dass etwas anschlägt; der Selbsttest vergleicht
  sie jetzt gegen die echten Daten.

- ⚠ **„Bestand zurücksetzen" stand unter „Fehler melden" — dort sucht es
  niemand.** Es steht jetzt am Ende der Seite **Bauplan-Bestand**, direkt unter
  „Protokolle erneut einlesen". Nebeneinander wird auch der Unterschied
  sichtbar, auf den es ankommt: Einlesen **ergänzt**, was fehlt.
  Zurücksetzen **wirft weg** und baut aus den Protokollen neu auf.

- ⚠ **Im Rezept war nicht mehr zu erkennen, welche Spanne zu welchem Wert
  gehört.** Die Zeilen „Q 0–1000 · ×0,9–1,1" sammelten sich unter dem letzten
  Wert, statt jeweils unter ihrem eigenen zu stehen — bei drei Materialien
  standen dort drei fast gleich aussehende Zeilen ohne erkennbare Zuordnung.

- ⚠ **Im Fenster standen Rückstriche mitten im Text** — „`8600` für genau
  diesen Wert" statt „8600". Sie stammen aus der Auszeichnung der Textdatei;
  Tk zeigt sie einfach mit. Betroffen waren der Hilfetext zum Scan-Wert und
  Absätze unter „Was ist neu". Die Oberflächenprüfung schlägt jetzt auch bei
  Rückstrichen an, nicht nur bei Sternchen.

- ⚠⚠ **Der Startverlauf im Diagnose-Bericht war unbrauchbar geworden.** Statt
  der Startschritte stand dort zwölfmal dieselbe Zeile „Liste: zeichnen
  beginnt" — und genau dieser Abschnitt ist bei einem harten Absturz das
  Einzige, was übrig bleibt: Seine letzte Zeile sagt, wie weit das Programm kam.

  Zwei Ursachen, beide behoben:

  | Was | Vorher | Jetzt |
  |---|---|---|
  | Trennung Start ↔ Bedienung | alles, was nicht mit „Seite " anfing, galt als Startschritt | getrennt wird an der Zeile, mit der der Start endet |
  | Wiederholungen | jede Zeile einzeln | zusammengefasst als „(12×)" |

  Der alte Weg war eine Liste von Vorsilben — er brach in dem Moment, als
  irgendwo im Programm ein neuer Eintrag dazukam. Der neue kann das nicht mehr:
  Was nach dem Start passiert, steht zwangsläufig hinter der Grenzzeile.

- ⚠ **Auf Schweizerdeutsch wurde kein einziger Auftrag erkannt.** Die
  `live-CH`-Fassung schreibt „**Uftrag** angenommen", „Uftrag abgschlosse",
  „Uftrag fehlgschlage" — ohne „A". Direkt in der Quelle nachgesehen, nicht
  geraten. Ohne diese Einträge blieb der Watcher dort still: keine Meldung,
  keine übersprungene Datei, einfach keine Aufträge.

- ⚠⚠ **Die Prozentangaben waren abgeschnitten** — „× 1.047  +4.(" statt
  „+4,70 %". Das Etikett hatte eine feste Breite von neun Zeichen; als die
  Prozentzahl dazukam, schnitt Tk sie stumm ab. Prozent hat jetzt eine eigene
  Spalte, und der Selbsttest misst **jedes** Etikett im Rezept gegen die Breite,
  die es bekommt.

- ⚠ **Gleiches Material, gleiche Qualität, gleicher Ort wird zusammengezählt**
  statt ein zweites Mal in die Liste gestellt. Wer nach jedem Abbauflug nachträgt,
  hatte sonst nach einer Woche zehn Zeilen desselben Stapels.

- ⚠ **„Löschen" in der Lagertabelle war abgeschnitten** („chen"). Es wurde nach
  den Spalten gepackt und bekam nur den Rest.

- ⚠ **Ein aufgeklapptes Auswahlmenü blieb beim Seitenwechsel stehen** — offen in
  der Herstellung, dann auf „Mein Lager" geklickt, und die Liste schwebte weiter
  über der neuen Seite. Sie hört jetzt darauf, dass ihr Feld ausgeblendet wird.

- ⚠ **Der Rollbalken war praktisch unsichtbar** — Kontrast **1,6 : 1** auf einer
  aufgeklappten Liste. Jetzt 2,9 : 1 dort, 3,6 : 1 auf einer Seite, dazu eine
  sichtbare Bahn und 10 statt 8 Pixel. Gilt für jede Rollfläche.

- ⚠ **Die Auswahlfelder waren so breit wie ihr längster Eintrag.** Unter den 64
  Herstellern steht „Musashi Industrial & Starflight Concern" — das Feld wurde
  314 Pixel breit, und die vierte Auswahl passte nicht mehr in die Zeile. Jetzt
  gedeckelt; die aufgeklappte Liste bleibt voll breit.

- ⚠ **Das Fenster verließ bei großer Schrift den Bildschirm.** Bei zwei
  übereinander stehenden Monitoren lief es in den zweiten hinein. Es bleibt jetzt
  auf seinem Monitor, solange man es nicht selbst zieht. **„Sehr groß" ist als
  Schriftgröße entfallen** — die Stufe machte das Fenster größer, als ein
  Bildschirm hoch ist.

- ⚠ **Im Lager ließ sich die Menge nicht so ändern, wie man es tut.** Beim
  Bearbeiten steht die Menge schon im Feld; wer drei dazulegen will, hängt `+3`
  an und hat `1.04+3` dastehen — genau das wurde abgelehnt. Jetzt geht beides,
  und beides ergibt dasselbe. Daneben steht beim Tippen, was herauskommt:
  „ergibt 4,04 SCU".

- ⚠ **Der Namensvorschlag stand 557 Pixel unter dem Eingabefeld**, unten bei den
  Knöpfen. Jetzt 15 Pixel daneben — beides gemessen.

- ⚠⚠ **Im Lager ließ sich die Menge nicht so ändern, wie man es tut.** Beim
  Bearbeiten steht die aktuelle Menge schon im Feld — wer drei dazulegen will,
  hängt hinten `+3` an und hat `1.04+3` dastehen. Genau das wurde abgelehnt
  („Trag eine Menge ein, zum Beispiel 12,5"), weil nur ein **führendes**
  Vorzeichen zählte.

  Jetzt geht **beides**, und beides ergibt dasselbe: `+3` und `1.04+3` machen
  aus 1,04 gleichermaßen 4,04. Niemand muss wissen, welche Form gemeint ist.

- ⚠ **Der Hinweis dazu war eine Zumutung.** „Menge überschreiben — oder +5 bzw.
  -2 tippen, dann wird auf- oder abgebucht" beschrieb eine Mechanik in
  Buchhaltersprache, ohne zu sagen, wohin die Zeichen gehören.

  Die eigentliche Erklärung ist jetzt keine: **Neben dem Feld steht beim Tippen,
  was herauskommt** — „ergibt 4,04 SCU", „ergibt 0 — der Posten wird gelöscht",
  „mehr als vorhanden (1,04 SCU)". Der Hinweistext ist auf eine Zeile mit
  Beispiel geschrumpft.

- ⚠ **Der Namensvorschlag stand 557 Pixel unter dem Eingabefeld** — unten bei
  den Knöpfen, während man oben tippt. Ein Vorschlag, den man suchen muss, ist
  keiner. Er steht jetzt direkt neben dem Feld (15 Pixel), beides gemessen.

- ⚠⚠ **Der ganze Qualitäts-Block war verschwunden** — Regler, Wirkungen und
  sogar der Wert hinter „Herstellzeit". Betraf rc37 und rc38.

  Ursache: Beim Einbau der Zerlege-Sperrliste bekam eine Variable den Namen
  `_dauer` — und überschrieb damit die gleichnamige **Funktion** in derselben
  Datei. Ein paar Zeilen später warf `_dauer(stufe['zeit'])` dann
  `TypeError: 'int' object is not callable`, was den Aufbau mitten im Rezept
  abbrach: Alles ab der Herstellzeit fehlte ersatzlos.

  > ⚠ Der Selbsttest hat es nicht gesehen, weil er die Seite zwar **baute**,
  > aber nie eine Rezeptzeile **aufklappte** — genau dort läuft der Code. Das
  > tut er jetzt, und zusätzlich prüft er, dass kein lokaler Name eine Funktion
  > derselben Datei verdeckt. Gegen die ausgelieferte rc38 gemessen: Beide
  > Prüfungen schlagen dort an, an genau der richtigen Zeile.

- ⚠ **Schweizerdeutsch wurde nicht erkannt.** Es gibt eine eigene Fassung der
  deutschen Übersetzung (`live-CH`), die „**Bauplan überchoo**" schreibt statt
  „Bauplan erhalten". Ohne den Eintrag fand der Watcher dort **still null
  Baupläne** — keine Fehlermeldung, keine übersprungene Datei, einfach nichts.

  Betrifft nur den Rückfall: Eine lesbare `global.ini` gewinnt immer. Für eine
  englische Werksinstallation, deren Textdatei in der `Data.p4k` steckt, ist
  diese Liste aber das Einzige, was bleibt.

- ⚠ **Eine umgestellte Übersetzung hätte den Watcher lautlos blind gemacht.**
  Aus der Textdatei des Spiels wurde bisher nur der Teil **vor** dem Platzhalter
  genommen. Bei „Bauplan erhalten: %s" stimmt das. Würde CIG je umstellen —
  „%s ist eingetroffen" —, stünde davor nichts, und die Erkennung fiele auf die
  mitgelieferte Liste zurück, die dann nicht mehr passt. Wieder ohne jeden
  Hinweis.

  Heute formuliert keine Sprache so; der Zweig kostet nichts und deckt den Tag
  ab, an dem es passiert.

  > ⚠ Das ist der Weg, auf dem **jeder** Bauplanfund läuft. Der Selbsttest
  > sichert deshalb zuerst ab, dass der Suchausdruck ohne umgestellte
  > Formulierung **zeichengleich** mit dem alten ist — gemessen, nicht behauptet.

  Beide Funde stammen aus dem Bauplan-Ausleser des **KRT-Basetools** (GPL-3.0),
  der dieselbe `Game.log` liest. Danke dafür!

- ⚠⚠ **Bei mehr als einem Stück log die Zutatenliste.** Wer 10 in das
  Stückzahl-Feld tippte, sah weiter den Bedarf für ein einziges Stück — „1.16
  SCU" und „dir fehlt 1.16", obwohl 11,6 gebraucht wurden. Der Abzug rechnete
  richtig, nur die Anzeige nicht. Sie rechnet jetzt beim Tippen mit und zeigt
  zusätzlich, woraus sich die Menge ergibt: `11.6 SCU (1.16 × 10)`.

- ⚠⚠ **Reicht das Material nicht, wird jetzt GAR NICHTS abgezogen.** Bisher
  wurde genommen, so weit es reichte, und der Rest gemeldet. Wer mit „Anzahl
  10" klickte und Material für drei hatte, stand danach mit einem leergeräumten
  Lager und ohne die zehn Stück da.

  Fehlt eine Zutat, war der Gegenstand überhaupt nicht herstellbar — der Klick
  war ein Versehen oder ein Vertipper. Gemeldet wird jetzt die **Fehlmenge**,
  nicht nur der Name, und die eingegebene Stückzahl bleibt stehen, damit man
  sie berichtigen kann. (Ins Minus konnte der Bestand nie geraten, aber „auf
  null geräumt" ist fast so schlimm.)

- ⚠⚠ **Gute Werte standen in der Warnfarbe.** Die Anzeige färbte stur nach der
  Zahl: alles ab `× 1.000` grün, alles darunter gold. Bei **852 der 6524**
  Qualitätswirkungen im Spielstand 4.10.0 ist das genau verkehrt — dort senkt
  bessere Qualität den Wert, und das ist die Verbesserung:

  | Eigenschaft | Fälle |
  |---|---|
  | Recoil Smoothness / Handling / Kick | je 245 |
  | Quantum Fuel Burn | 114 |
  | Damage Mitigation | 3 |

  Beim FS-9 LMG stand der bestmögliche Rückstoß (`× 0.800`) in Warnfarbe und
  der schlechteste (`× 1.200`) in Grün. Die Richtung wird jetzt **aus den
  Spieldaten selbst** gelesen, nicht nach Eigenschaftsnamen geraten — damit
  stimmt sie auch dort, wo dieselbe Eigenschaft mal so und mal anders läuft.
  Zeilen, bei denen weniger besser ist, sagen das jetzt auch.

  Gegenprobe: Bei Qualität 0 ist nun **jeder** Wert gold, bei Qualität 1000
  **jeder** grün.

- ⚠ **„Power Pips" sind keine Multiplikatoren.** Sie standen als `× -1.000`
  da — ein Faktor, den es nicht geben kann. In Wirklichkeit sind es
  Stückzahlen von **−3 bis +3** in festen Qualitätsstufen; das betrifft
  sämtliche Kraftwerke (598 der 6524 Wirkungen). Jetzt steht dort `-1` bzw.
  `+3`, mit Vorzeichen. Erkannt wird das an der Zahl, nicht am Namen: Ein
  Multiplikator liegt immer über null.

- ⚠⚠ **Die aufgeklappten Auswahllisten liessen sich nicht rollen** — man drehte
  am Rad, die Liste blieb stehen und stattdessen wanderte die **Seite dahinter**.
  Weil das Auswahlfeld dabei wegrutschte, klappte die Liste zu. Die unteren
  Einträge waren dadurch **überhaupt nicht erreichbar**: im Bergbau ab „microTech"
  bei den 48 Orten, in der Herstellung ab „Greycat Industrial" bei den Herstellern.

  Ursache: Das Mausrad hängt an einer einzigen Stelle für das ganze Programm und
  sucht sich die Rollfläche, indem es vom Element unter dem Zeiger die Elternkette
  hinaufgeht. Die aufgeklappte Liste ist zwar ein eigenes Fenster — ihr Elternteil
  ist aber das Auswahlfeld, und das steht mitten in der rollbaren Seite. Die Kette
  lief also aus der Liste heraus in die Seite dahinter.

  Das Rad wird jetzt am Listenfenster selbst abgefangen und dort beendet; die Seite
  dahinter bekommt es gar nicht mehr zu sehen. Gemessen: gegen den alten Stand
  wandert die Seite um 10,3 %, gegen den neuen um 0,0 %, und die Liste rollt bis
  zum letzten Eintrag durch. Rollt man **neben** der Liste, klappt sie weiterhin zu.

- ⚠ **Die aufgeklappte Liste war zu lang.** Sie reichte vom Auswahlfeld bis weit
  unter den Fensterrand; stand das Fenster tief im Bild, wurde sie am Bildrand
  abgeschnitten. Begrenzt war sie bis dahin nur nach dem verfügbaren *Platz* — und
  der ist auf einem grossen Bildschirm riesig.

  Jetzt zeigt sie höchstens **15 Zeilen**, alles darüber wird gerollt. Damit ist
  auch die Rollleiste sichtbar und sagt, dass noch mehr kommt. Bei den 48 Orten
  im Bergbau sind das 497 statt 1090 Pixel.

  Und eine harte Obergrenze dazu: Eine Auswahlliste wird nie höher als das
  **kleinstmögliche** Fenster (760 Pixel). Wer sein Fenster gross zieht, bekäme
  sonst eine Liste, die nach dem Verkleinern nicht mehr hineinpasst.

- ⚠ **Ein abgeschlossener Auftrag stand weiter als „angenommen" da.** Gemeldet
  am 30.08.2026 an „Retake Platforms From Nine Tails": im Spiel um 01:18
  angenommen, um 01:59 abgeschlossen — und als der Watcher um 02:22 startete,
  meldete er ihn als frisch angenommen.

  Zwei Fehler, die sich gegenseitig getragen haben:

  1. Beim Start liest der Watcher die `Game.log` einmal, nur um zu wissen, wo er
     stehengeblieben ist. Dabei sammelt er nebenbei alle Auftragsereignisse ein.
     Stand beim nächsten Durchlauf nichts Neues im Log, wurde diese Sammlung
     **nicht geleert** — er hat sie ein zweites Mal ausgewertet.
  2. Die Auswertung nahm erst *alle* Abschlüsse und dann *alle* Annahmen. In
     einem Abschnitt, der beides enthält, traf der Abschluss deshalb ins Leere,
     und die Annahme stellte den Auftrag danach wieder hin.

  Punkt 2 trifft jeden, der den Watcher startet, während das Spiel schon läuft —
  dann liest der erste Abschnitt alles nach, was seit dem letzten Lauf geschah.

  Die Listen werden jetzt vor jedem Lesen geleert, und die Ereignisse werden **in
  der Reihenfolge des Logs** durchgegangen. Was am Ende offen ist, wird gezeigt.
  Wer einen Auftrag abbricht und sofort neu annimmt, sieht ihn weiterhin.

- ⚠ **Die Auftragszeile in der Liste liess sich nicht wegklicken.** Das rote
  Zeichen gab es nur in der Auftragsleiste, nicht an der Zeile darunter — wer
  eine Meldung loswerden wollte, kam nicht an sie heran.

  Die Zeile gehört jetzt zum Auftrag: Sie trägt dasselbe rote Zeichen, verschwindet
  von allein, sobald das Spiel das Ende meldet, und lässt sich von Hand wegnehmen.

- ⚠ **Das Overlay startete immer in der kleinsten Grösse**, egal wie gross man
  es gezogen hatte. Gespeichert war die Grösse durchaus — sie wurde nur sofort
  wieder überschrieben.

  Ursache war die Mindestbreite aus rc10: Sie prüft kurz nach dem Start, ob das
  Fenster schmaler ist als seine Symbolleiste. Zu dem Zeitpunkt meldet Tk für
  ein noch nicht angezeigtes Fenster aber die Breite **1** — der Vergleich traf
  also immer zu, und das Overlay wurde auf die Mindestbreite gestellt.
  Ausgerechnet die Änderung, die die Symbole retten sollte.

  Sie greift jetzt nur, wenn das Fenster wirklich schon steht. Geprüft: 900×400
  bleibt 900×400, und ein zu schmal gemerktes Fenster wird weiterhin angehoben.

- ⚠ **Im Lager verlor das Suchfeld nach jedem Buchstaben den Cursor.** Man
  musste für jeden weiteren Buchstaben neu hineinklicken.

  Ursache: Das Feld wurde **in** der Zeichenfunktion gebaut, und die räumt bei
  jeder Änderung den ganzen Listenbereich leer — mit jedem getippten Buchstaben
  zerstörte sich das Feld also selbst. Es entsteht jetzt einmal, ausserhalb.
  Prüfung 52p hält fest, dass dort kein Eingabefeld mehr gebaut wird: Alles,
  woran ein Cursor stehen kann, gehört ausserhalb der Zeichenroutine.

- ⚠⚠ **Ohne Internet liess sich „Fehler melden" nicht mehr öffnen** — das
  Fenster blieb starr, bis ein Netz-Timeout ablief. Ausgerechnet die Seite, die
  man bei Störungen braucht.

  Ursache: Der Diagnosebericht fragte beim Bauen die aktuelle Spielversion bei
  scmdb.net ab — im Hauptfaden, mehrfach. Er zeigt jetzt den **gespeicherten**
  Katalogstand; das ist ohnehin die interessantere Angabe, weil sie sagt, womit
  dieser Rechner arbeitet. Gemessen: von **6,1 Sekunden auf 0,1**.

- ⚠⚠ **Der Serverstatus konnte das Fenster zum Absturz bringen**, wenn kein
  Internet da war. Der Abruf läuft im Hintergrund und meldet sich danach im
  Fenster zurück — wer währenddessen die Seite wechselte oder das Fenster
  schloss, bekam einen Absturz, der in keinem Fehlerhaken landete, weil er in
  einem eigenen Faden passierte. Ohne Netz dauert der Abruf am längsten, also
  traf es genau dann. Jeder Rückweg ins Fenster ist jetzt abgesichert.

- **Ohne Verbindung sagt der Serverstatus das auch.** Vorher stand dort „Noch
  nichts abgerufen. Klick auf „Jetzt nachsehen"" — ein Rat, der ohne Internet zu
  nichts führt und einen den Fehler bei sich suchen lässt. Jetzt: „Keine
  Internetverbindung". Gibt es einen älteren Stand, wird der gezeigt, mit dem
  Hinweis, dass er alt ist.

- **Die Auswahlliste ragt nicht mehr aus dem Bild.** Sie begrenzte sich am
  Bildschirm, nicht am Fenster: Bei 38 Rohstoffen im Bergbau und einem Fenster
  weit unten im Bild lief sie unten heraus und wurde abgeschnitten. Sie ist
  jetzt höchstens so hoch wie das Fenster und rollt, wenn ihr Inhalt länger ist.

- ⚠ **Der Ziehgriff des Overlays fehlte ganz.** Er hing an der Bauplan-Liste —
  eine gute Idee, solange die Liste den Rest des Fensters bekam. Seit die
  Leiste mit den laufenden Aufträgen darüber Platz nimmt, kann die Liste
  **niedriger werden als der Griff selbst**: Bei einem schmalen Overlay mit
  einem laufenden Auftrag blieben ihr rund 20 Pixel, der Griff braucht 26.

  Er hängt jetzt am Fenster und ist in jeder Höhe da — geprüft bei 190, 130 und
  110 Pixeln. Beim Einklappen verschwindet er weiterhin, sonst läge er über dem
  Schliessen-Kreuz. Dazu grösser und in der Akzentfarbe: Er ist der einzige Weg,
  das Overlay in der Grösse zu ändern, und wer ihn nicht sieht, hält die Grösse
  für fest.

- **Das Kreuz zum Ausblenden eines Auftrags ist ein durchgestrichener Kreis
  geworden**, rot und deutlich grösser. Das Kreuz steht im Programm für
  „Fenster schliessen"; hier wird eine einzelne Zeile weggenommen, und das
  sagt der durchgestrichene Kreis besser.

- ⚠⚠ **Das Overlay meldete 405 Baupläne, der Fortschritt 382 von 738.** Zwei
  Zahlen für dasselbe, und keine erklärte die andere.

  Die Ursache lag im Katalog auf der Platte: Er wurde vor Monaten geschrieben,
  als Magazine dort noch `FS-9 Magazine (75 cap)` hießen. Der Bestand führt sie
  längst als `FS-9 Magazine (75)` — die Angleichung der Mengenangabe kam später
  dazu. **23 Magazine und Batterien** galten dadurch überall als fehlend,
  obwohl sie im Bestand standen: im Fortschritt, an den Häkchen der Liste und
  bei „404 von 1597 herstellbar".

  Der Katalog wird beim Laden jetzt neu verschlüsselt — es zählt der Name, nicht
  die Schreibweise von damals. Passt schon alles, wird nichts angefasst.

- ⚠ **Die aufgeklappte Auswahlliste blieb beim Scrollen stehen.** Sie schwebt
  als eigenes Fenster über der Seite; rollt man die Liste darunter weg, lag sie
  quer über fremden Zeilen. Ein Fokuswechsel findet dabei nicht statt, und nur
  darauf hatte sie bisher geachtet.

  Sie schliesst jetzt auch beim **Scrollen**, beim **Verschieben oder
  Vergrössern des Fensters** und auf **Esc**. Innerhalb der Liste selbst darf
  weiter gescrollt werden — die gehört ihr.

- ⚠⚠ **„Nichts gefunden", sobald eine Kategorie gewählt war** — jetzt wirklich.
  Der Filter rechnete richtig, aber **eine zweite Stelle** sortierte ganze
  Gruppen vorab aus und verglich dabei Katalog-Art gegen Oberkategorie. Das
  trifft nie zu, also fiel jede Gruppe heraus. Diese Abkürzung ist weg —
  geprüft wird an genau **einer** Stelle. Gemessen: „Schiffsmodule" zeigt
  wieder 157 von 738, „Generator" 44.

- ⭐ **Der Watcher merkt solche Fälle jetzt selbst.** Steht im Auswahlfeld
  „Schiffsmodule (157)" und die Liste bleibt leer, ist das ein Widerspruch:
  Die eine Zahl kommt aus dem Katalog, die andere aus dem Filter. Der Watcher
  schreibt das in sein Fehlerprotokoll, und es steht im Diagnosebericht — statt
  dass jemand ein Bildschirmfoto schicken muss.

  > Der Fehler war zweimal nur am leeren Bildschirm zu sehen; abgestürzt ist
  > nichts, also stand auch nichts im Bericht. Ein Werkzeug, das solche
  > Widersprüche anzeigt, aber nicht meldet, liegt in der Ecke.

- **Der Bergbau zeigt die Rohstoffe zuerst.** Im Grundzustand standen dort die
  48 Orte — man kommt aber mit „wo finde ich Titanium?" herein, nicht mit „wo
  bin ich?". Die Orte stehen jetzt darunter und beantworten die zweite Frage.

- ⚠⚠ **„Nichts gefunden", sobald eine Kategorie gewählt war.** Die Liste zeigte
  `0 von 738`, obwohl „Schiffsmodule (157)" und „Generator (44)" ausgewählt
  waren. Der Filter selbst rechnete richtig — das **Zeichnen** brach ab.

  > Ursache: Beim Wechsel der Oberkategorie werden die Auswahlfelder neu
  > gebaut. Die alte Anordnungs-Funktion hing aber weiter am Rahmen und griff
  > auf die zerstörten Felder zu (`TclError: bad window path name … !canvas14`,
  > acht Stück im Fehlerprotokoll). Sie brach mittendrin ab, die Felder blieben
  > ungesetzt und die Liste zeichnete nichts mehr.

  Die Anordnung übersteht den Neubau jetzt: Tote Elemente werden übersprungen,
  der Merker für „unverändert" wird beim Neubau geleert.
  — **gefunden über das Fehlerprotokoll**, das den Absturz mitgeschrieben hat,
  obwohl am Bildschirm nur eine leere Liste zu sehen war.

- ⚠ **Die Unterart liess sich auf der Herstellung nicht auswählen.** Man klickte
  sie an, und nichts war gewählt. Die Prüfung „gehört diese Unterart zur
  gewählten Kategorie?" verglich gegen eine Liste aus **Paaren** statt aus
  Werten — sie traf deshalb nie zu, und die Auswahl wurde sofort wieder
  geleert.

- **Die Knopfreihe auf „Fehler melden" verschafft sich jetzt selbst Platz.**
  Reicht die Breite nicht, fordert sie die fehlenden Pixel vom Fenster an,
  statt umzubrechen — bis zur Bildschirmbreite.

  > Zwei feste Mindestbreiten (1100, dann 1160) hatten nicht gereicht: Wie
  > breit ein Knopf wirklich wird, steht erst fest, wenn er gezeichnet ist, und
  > das fällt je nach System anders aus. Eine geratene Zahl kann das nicht
  > treffen — die Reihe muss selbst messen.

- ⚠⚠ **Beobachtungs-Muster trafen mitten im Wort — und meldeten das Falsche.**
  Das Muster `arden backpack` traf auf *W**arden** Backpack Purgatory Camo*:
  Der Watcher meldete ein Rüstungsteil als verfügbar, das mit dem gesuchten
  nichts zu tun hat. Wer sich darauf verlässt, fliegt umsonst los.

  Muster greifen jetzt nur an **Wortgrenzen** — vor und hinter dem Muster darf
  kein Buchstabe und keine Ziffer stehen. Bindestriche und Leerzeichen zählen
  als Grenze, `abc-mk4 legs grey` passt also weiterhin.

  > **Warum das zählt:** Wer ein bestimmtes Ausrüstungsteil beobachtet, meint
  > genau dieses eine. Ein „fast passendes" ist wertlos.

- ⚠ **Auf „Fehler melden" standen die fünf Knöpfe untereinander.** Die
  Mindestbreite des Fensters war 1100 px, die Knopfreihe braucht auf Deutsch
  aber 869 px zuzüglich Seitenleiste und Rändern. Jetzt sind es 1160 px, und
  die Reihe steht nebeneinander.

- **Die Rüstungsrolle ist wieder raus** (Kampf, Technik, Tarnung). Sie war als
  Filter angeboten, aber: *„danach sucht laut Rückmeldung niemand."* Bei
  Rüstung zählen die Körperteile.

- ⭐ **Filter nach Unterart — endlich sieht man, welche Waffe was ist.** In der
  Bauplan-Liste stand unter „Schiffswaffen" alles zusammen: *„ich weiß grad
  nicht, welche Ballistik sind, welche Laser, welche Repeater oder Cannon."*
  Jetzt gibt es ein zusätzliches Auswahlfeld — bei Schiffswaffen mit
  **Ballistisch (32) · Laser (40) · Distortion (6) · Neutron (6) · Tachyon (3)**,
  bei Rüstung mit den **Rollen** (Kampf, Technik, Jagd, Tarnung, Bergbau …).

  > **Es erscheint nur, wenn es etwas zu wählen gibt.** Bei Kühlern gäbe es
  > bloß Größen, und die haben ihr eigenes Feld — ein Auswahlfeld, das nur
  > „alle" anbietet, lässt einen suchen, was es filtern soll.

  Möglich wird das, weil zwei Quellen zusammengeführt werden: Der Katalog kennt
  die Körperteile der Rüstung (Helm, Torso, Arme, Beine), die Rezeptdaten die
  Waffenart. Verbunden über den Namen — **738 von 738** Bauplänen passen.
 

- ⭐ **Die Herstellung hat jetzt dieselben Filter**: Art, Unterart bzw.
  Rüstungsrolle, Hersteller und „Bauplan vorhanden / fehlt". Vorher gab es dort
  nur ein Suchfeld, und wer nicht wusste, wonach er sucht, blätterte 1597
  Zeilen durch.

- **Der Bergbau bekommt Auswahlfelder** für Rohstoff und Ort — 38 und 48
  Einträge, die man vorher auswendig kennen musste, um sie eintippen zu können.

  > Alle drei Seiten benutzen dieselben Bedienelemente wie die Bauplan-Liste.
  > *„egal wo, sollte das Bedienkonzept nicht jedes Mal ändern —
  > die Leute wollen es nutzen und nicht erst lernen, wie sie es nutzen."*

- ⚠ **„Du beobachtest noch nichts", obwohl neun Beobachtungen hinterlegt
  waren.** Die Merkliste führt zwei Sorten: angeklickte Baupläne aus dem
  Katalog — und eigene Beobachtungen mit Suchmustern. Die Ansicht
  zeigte nur die erste Sorte, der Diagnosebericht zählte beide. Jetzt stehen
  die eigenen Beobachtungen mit ihren Suchmustern oben in der Ansicht.
 

- **Beim Herstellen lässt sich eine Anzahl angeben.** Wer zehn Stück am Stück
  baut, klickte bisher zehnmal — und beim elften Klick stimmte der Bestand nicht
  mehr, ohne dass es auffiel. Jetzt steht neben dem Knopf ein Feld: Anzahl
  eintragen, einmal klicken, fertig. Danach springt es von selbst auf 1 zurück,
  damit der nächste Klick nicht unbemerkt wieder zehn abzieht.

- **Das Lager lässt sich ausgeben und wieder einlesen.** Als Sicherung (`.json`)
  — die kommt hier auch wieder herein — oder als Tabelle (`.csv`) zum Ansehen
  und Weitergeben. Die Tabelle nutzt Semikolon und Komma, damit ein deutsches
  Tabellenprogramm sie richtig aufteilt.

  > Der Lagerbestand ist Handarbeit, die sonst nirgends liegt: kein Log, keine
  > Datenquelle, nur deine Eingaben. Ohne Ausgabe wäre sie beim nächsten
  > Rechnerwechsel weg.

- **Der Reiter „Bestand" heißt jetzt „Bauplan-Bestand".** Seit es „Mein Lager"
  gibt, waren zwei Reiter mit dem Wort Bestand einer zu viel — der eine führt
  Baupläne, der andere Rohstoffe.

- **Zwei neue Seiten: „Herstellung" und „Bergbau".** Sie beantworten die Frage,
  die nach dem Bauplan kommt — *was brauche ich dafür, und wo hole ich das?*

  **Herstellung** listet alle **1.597** herstellbaren Gegenstände. Ein Klick
  zeigt die Zutaten mit Menge und die Herstellzeit. Und weil der Watcher deinen
  Bestand kennt, steht an jeder Zeile, ob du den Bauplan hast — bei 404
  Bauplänen sind das 403 Häkchen.

  > Bei **zwei** Zeilen steht ein `?` statt eines Häkchens. Drei Namen meinen
  > mehrere verschiedene Gegenstände („BroadSpec" gibt es in S02 und S03, „Main
  > Powerplant" für Idris und Reclaimer). Der Bestand kennt nur den Namen, nicht
  > die Variante — dann behaupten wir nichts.

  **Bergbau** beantwortet beide Richtungen in einer Suche: Tipp einen Rohstoff
  ein, und du bekommst seine Fundorte (Iron: 27 Orte). Tipp einen Ort ein, und
  du bekommst alles, was es dort gibt (Daymar: 14 Erze). Dazu steht jeweils, ob
  per FPS, Fahrzeug oder Schiff abgebaut wird.

  **Beides hängt zusammen:** Im Rezept ist jeder Rohstoff anklickbar und springt
  direkt zu seinen Fundorten.

  ⚠ **Was der Watcher nicht sagt: ob du es herstellen kannst.** Er kennt deine
  Baupläne, nicht deinen Frachtraum. „Braucht 0,3 SCU Iron" — ja. „Du kannst das
  jetzt bauen" — nie.

  Für Wahrscheinlichkeiten und den Refinery-Vergleich ist **scmdb.net** weiter
  die bessere Adresse; die Seite verweist auch dorthin.

- **Mein Lager — und was deine Materialqualität aus dem Produkt macht.**
  Vorgeschlagen von **Horthy (KRT)** 🙏

  Du trägst ein, was du an Rohstoffen hast: **Material, Menge, Qualität,
  Lagerort**. Im Rezept steht dann an jeder Zutat, ob sie da ist oder wie viel
  fehlt — und ein Knopf **„Das stelle ich jetzt her"** zieht die Zutaten ab,
  ohne dass du rechnen musst.

  **Und die Qualität zählt wirklich.** Die Rezepte tragen mit, wie stark sie die
  Werte des fertigen Stücks verändert — bei **1.524 der 1.597 Baupläne**.
  Deshalb steht im Rezept, was mit *deinem* Material herauskäme:

  ```
  Mit deinem Material
     Damage Mitigation    × 1,044     Ouratite · Q 720
     Min Temp             × 1,088     Aslarite · Q 800
  ```

  Liegt Material da, das die geforderte Qualität nicht erreicht, steht das
  ausdrücklich dabei — sonst hieße es „dir fehlt 0,3", während 12 SCU im Lager
  liegen.

  **Beim Eintragen schlägt der Watcher die Materialien vor**, die es wirklich
  gibt — 26 Stück aus den Rezepten. Wer „Aslerite" tippt, bekommt „Aslarite"
  angeboten, statt stillschweigend nie einen Treffer zu haben.

  **Das Lager ist eine sortierbare Tabelle**: Spaltenköpfe für Material, Menge,
  Qualität und Lagerort sortieren auf Klick, ab sechs Posten kommt ein Filter
  dazu. Zwei Posten desselben Materials an verschiedenen Orten stehen sauber
  getrennt.

  **Am Rezept steht, was du schon hast** — nicht nur was fehlt: „hast 0,02 von
  0,09 · fehlt 0,07". Sonst fliegt man los, um 0,09 zu holen, obwohl 0,07
  reichen.

  **Und du kannst eine Qualität durchspielen.** Ein Regler von 0 bis 1000 zeigt,
  was mit besserem oder schlechterem Erz herauskäme — dieselbe Frage, die man
  sonst auf scmdb.net von Hand stellt, nur mit deinem Lager als Ausgangspunkt.

  ⚠ **Das Lager wird von Hand geführt**, weil das Spiel nichts darüber verrät:
  In 17 MB Protokollen steht kein Wort zu Rohstoffen oder Herstellung. Deshalb
  sagt der Watcher auch nie „du kannst das nicht bauen", sondern nur „dir fehlt
  Iron". Ein Lager, das zwei Einträge hinterherhinkt, darf nicht zum Lügner
  werden.

- **Dein Name im Fehlerbericht.** Auf der Seite „Fehler melden" lässt sich ein
  Name eintragen, der oben im Bericht steht. Damit lassen sich Rückfragen
  zuordnen. **Freiwillig** — leer bleibt leer, und vorausgefüllt wird nie etwas.

- ⚠ **Bei vielen Wegen zu einem Bauplan ließ sich nicht bis nach unten
  rollen.** Wer die Herkunft aufklappte — beim „Hart Scraper Module" sind es
  zwölf Wege —, sah die unteren Einträge nicht und kam auch nicht an sie heran.

  > Ursache: Die Länge der Rollfläche entsteht aus **geschätzten** Zeilenhöhen.
  > Das stimmt, solange jede Zeile gleich hoch ist; ein aufgeklappter Bauplan
  > ist aber ein Vielfaches höher, und die Schätzung wusste nichts davon.

  Die Liste misst jetzt nach, sobald ein gebauter Abschnitt von der Schätzung
  abweicht, rückt die folgenden nach und verlängert die Rollfläche. Das läuft
  von selbst — es hängt nicht daran, dass jemand an jeder Klickstelle daran
  denkt.

- ⚠ **Der Zurücksetzen-Knopf der Bauplan-Liste war nicht zu finden.** Es gab
  ihn — als kleinen grauen Unterstrich-Text unten rechts neben dem
  Trefferzähler. Er wurde vergeblich gesucht und die Filter von Hand zurückgestellt:
  „nervt auf Dauer". Was man nicht findet, ist nicht da.

  Er steht jetzt **oben in der Zustandszeile** neben „alle / habe ich / neu im
  Spiel", ganz rechts und mit Abstand, als Knopf mit Rahmen und ×. Er erscheint
  weiterhin nur, wenn wirklich etwas eingegrenzt ist — und nimmt jetzt **alles**
  zurück: Auswahlfelder, Suchfeld und Zustandswahl. Vorher hätte er nur die
  Auswahlfelder geleert, und die Liste wäre trotzdem gefiltert geblieben.

- **Die Bauplan-Liste startet ohne Filter.** Wer „Andockkragen, Größe 2, Grad A"
  eingestellt und den Reiter später wieder aufgerufen hatte, sah „Nichts
  gefunden" — und konnte das leicht für einen leeren Bestand halten. Auswahl und
  Suchfeld sind beim erneuten Aufrufen leer.

- ⚠ **„Mit deinem Material" stand auch dann da, wenn nichts davon im Lager
  lag.** Rechts meldete die Zeile „dir fehlt: 1.2", darunter wurde trotzdem
  gerechnet — mit dem Standardwert des Reglers, nicht mit deinem Material. Wer
  das liest, hält den Faktor für sein Ergebnis. Die Überschrift sagt jetzt, was
  sie zeigt: „Was Qualität 500 bringen würde", sobald durchgespielt wird oder
  nichts im Lager liegt.

- **Die Suchfelder bei Herstellung und Bergbau merkten sich ihren Inhalt.** Wer
  „titan" gesucht und den Reiter später wieder aufgerufen hatte, sah weiter nur
  Titan — und hielt das leicht für den ganzen Bestand. Sie sind jetzt beim
  erneuten Aufrufen leer.

  > Ursache: Eine Seite wird **einmal** gebaut und danach nur ein- und
  > ausgeblendet. Alles, was frisch sein soll, muss sich dafür eigens anmelden.

- **Beide Suchfelder haben ein × zum Leeren**, sichtbar nur, wenn etwas drinsteht.

- ⚠ **Knöpfe schnitten ihre Beschriftung ab** — auf einem Knopf stand „erung
  speichern" statt „Änderung speichern", und im Overlay endete die Auftragszeile
  mitten im Wort. Das ist kein Schönheitsfehler: Wer ein halbes Wort liest,
  sucht einen Fehler, den es nicht gibt. *„sonst suchen die User
  Symbole, die sie selber abgeschnitten haben."*

  Ursache: Die Fläche wurde mit `measure()` bemessen, gezeichnet wird aber mit
  der Schrift, die das System liefert — und unter **Wayland** steht die erst
  fest, wenn das Fenster angezeigt wird. Jeder Knopf misst jetzt dreimal nach:
  beim Bauen, beim ersten Anzeigen und einmal im Leerlauf. Wächst er, wächst
  der Rahmen mit. Gilt für alle Knöpfe samt Filterreihen.

- ⚠ **Das Overlay ließ sich schmaler ziehen als seine eigene Symbolleiste.**
  Glocke und die Symbole rechts verschwanden einfach — bei 290 px Breite war
  kein einziges mehr zu sehen. Es hat jetzt eine Mindestbreite, die sich an der
  Leiste bemisst (gemessen: 520 px für Titel und zehn Symbole), und eine zu
  klein gespeicherte Größe von früher wird beim Start angehoben.

  > Der erste Anlauf half nichts, weil er die Leiste nach ihrer Wunschbreite
  > fragte — die läuft aber mit `pack_propagate(False)`, gibt die Größe ihrer
  > Kinder also bewusst nicht weiter und meldete **1 Pixel**. Jetzt werden die
  > Elemente einzeln zusammengezählt.

 

- **Die Auftragszeile im Overlay bricht um, statt abgeschnitten zu werden.**

- ⚠ **Ein offenes Fenster kam unter Wayland nicht nach vorn.** Der Klick aufs
  Overlay schien wirkungslos, und es half nur, das Programm neu zu starten —
  *„nen User findet das nervig, und wer's nicht nervig findet, rafft
  es nicht."* Unter Wayland darf sich ein Fenster nicht selbst vordrängen; was
  der Compositor annimmt, ist ein Fenster, das sich **neu anmeldet**. Genau das
  passiert jetzt — aber nur unter Wayland und nur, wenn das Fenster wirklich
  verdeckt ist. Der Tastaturfokus bleibt dabei beim Spiel.

- ⚠ **Knöpfe schnitten ihre Beschriftung ab.** Auf einem Knopf stand „erung
  speichern" statt „Änderung speichern". Ursache: Die Fläche wurde mit
  `measure()` bemessen, gezeichnet wurde aber mit der Schrift, die das System
  wirklich hergibt — weichen die ab, steht der Text über den Rand und wird
  beidseitig gekappt. Jeder Knopf misst jetzt nach dem Setzen seines Textes
  selbst nach. Betraf alle Knöpfe, nicht nur den einen.

- ⚠ **Der Lagerbestand liess sich nicht berichtigen.** Wer sich vertippt oder
  Material weitergegeben hatte, konnte den Posten nur löschen und neu tippen —
  und beim Neutippen entstand leicht ein zweiter Name für dasselbe Material.
  Jetzt **öffnet ein Klick auf eine Zeile** sie oben in den Feldern: Menge,
  Qualität und Lagerort ändern, speichern, fertig.

  > **Auf- und Abbuchen statt Kopfrechnen.** Bei einem offenen Posten kannst du
  > `+5` oder `-2` tippen, dann wird dazugelegt oder abgezogen. Wer alles
  > abgegeben hat, tippt die volle Menge mit Minus — der Posten verschwindet.
  > Mehr, als da ist, lässt sich nicht abbuchen; dann steht der Bestand da.

- ⚠ **Ein Vertipper im Materialnamen machte den Bestand still unbrauchbar.**
  Die Vorschläge liessen sich übergehen: Wer `Aslerite` eintrug, sah eine Liste,
  die richtig aussah — nur fand kein Rezept den Bestand, und niemand erfuhr,
  warum. Der Name wird jetzt **abgeglichen**: Gross- und Kleinschreibung, die
  Bergbau-Schreibweise mit Klammer (`Aslarite (Raw)`), `Aluminium` gegen
  `Aluminum` und ein knapper Vertipper werden auf den richtigen Namen gezogen,
  sichtbar gemeldet. Ist ein Name gänzlich unbekannt, wird **nachgefragt**
  statt eingetragen — mit einem Knopf „Trotzdem eintragen" für den Fall, dass
  du wirklich etwas hast, das in keinem Rezept steht.

- **Das Ortsfeld hiess „Fundort".** Das gehört zum Bergbau. Hier steht, wo dein
  Material **liegt**, also heisst es jetzt „Lagerort" — und bleibt freiwillig,
  weil nicht jeder mehrere Lager hat. **Menge und Qualität sind dagegen Pflicht:**
  Ohne Qualität kann der Watcher nicht rechnen, was dein Material aus dem
  fertigen Teil macht, und genau dafür ist das Lager da.

- **Komma und Punkt gelten beim Eintragen gleich.** Die einen tippen `12,5`,
  die anderen `12.5`. Bisher warf das Komma eine Fehlermeldung.

- **Ein Klick auf das Overlay holt ein offenes Fenster jetzt wirklich nach
  vorn.** Bisher blieb es hinter dem Spiel, und der Klick schien nichts zu tun.
  Ursache: `lift()` allein wird unter **Wayland** ignoriert — dort darf sich ein
  Fenster nicht selbst in den Vordergrund setzen. Jetzt wird kurz „immer oben"
  gesetzt und gleich wieder abgeschaltet; das nimmt der Compositor an. Ein
  **minimiertes** Fenster wird dabei ebenfalls wiederhergestellt, vorher blieb
  es eingeklappt. Betrifft Bauplan-Liste, Einstellungen und „Was ist neu".

  > **Dein Spiel behält die Tastatur.** Das Fenster kommt nach vorn, reißt aber
  > nicht den Eingabefokus an sich — wer gerade fliegt, fliegt weiter. Wer im
  > Fenster tippen will, klickt hinein. Nur beim Programmstart bekommt es den
  > Fokus, denn den hast du ja selbst ausgelöst.

- ⚠ **Der Qualitäts-Regler ruckelte, weil bei jeder Mausbewegung 4 MB von der
  Platte gelesen wurden.** Die Rezeptdatei wurde bei **jedem** Zugriff neu
  eingelesen — 22 ms pro Aufruf, und der Regler ruft bei jedem Pixel. Das waren
  über 600 ms Rechenzeit pro Sekunde. Jetzt bleiben die Daten im Speicher und
  werden nur neu gelesen, wenn sich die Datei wirklich ändert: **0,33 ms statt
  21,9 ms**. Nebenbei werden die Werte beim Ziehen nur noch neu beschriftet
  statt neu aufgebaut — das nahm den Rest des Flackerns.

- ⚠ **Die neuen Daten kamen bei niemandem an, der schon einen Katalog hatte.**
  Der Abruf brach ab, sobald der Bauplan-Katalog aktuell war — und das ist er
  bei jedem bisherigen Nutzer. Herstellung, Bergbau und Lager wären dauerhaft
  leer geblieben, bis Star Citizen das nächste Mal patcht. Die beiden Abrufe
  werden jetzt **immer** geprüft; sie bringen ihre eigene „schon aktuell?"-Frage
  mit und laden nichts doppelt.
- **Die Qualitätsskala stand falsch da.** Im Lager hieß das Feld „Güte %" und
  zeigte Werte als „720 %" an. Die Rezepte rechnen aber mit **0 bis 1000**. Wer
  im Spiel „72" abliest und einträgt, hätte danach lauter falsche Ergebnisse
  bekommen — sein Erz gälte als unbrauchbar, obwohl es gut ist.

- **„Netzfehler", wo die Seite den Abruf nur abgelehnt hatte.** Ein 403 ist eine
  Absage, kein Wackelkontakt: Das Werkzeug sagt das jetzt klar, arbeitet mit dem
  zuletzt geladenen Stand weiter — und wiederholt den Versuch nicht mehr dreimal
  (das kostete sechs Sekunden für nichts).

### Dank

Die Idee zum Rohstoff-Lager kam von **Horthy (KRT)** — und aus ihr ist die Qualitätsrechnung geworden, die jetzt zeigt, was das eigene Material aus einem Bauplan macht. Danke dafür 🙏

Dazu **Krovax** (SCMDB), der auf Anfrage eigens einen öffentlichen Datenspiegel eingerichtet hat, damit Werkzeuge wie dieses eine verlässliche Quelle haben.

## v3.2.1 - 2026-08-29

### Behoben

- **Andere Werkzeuge werden nicht mehr überschrieben.** Mehrere Programme
  kennzeichnen Bauplan-Aufträge im Spiel und benutzen dieselbe Marke
  `[BP]`: dieses hier, **MrKrakens StarStrings** und andere. Bisher hat der
  Watcher nicht unterschieden, was von ihm stammt und was nicht. Alles an der echten Fassung vom 29.08.2026
  nachgezählt:

  - **17** von MrKrakens Kennzeichnungen wurden beim Eintragen **gelöscht** —
    und weil sich der Watcher danach den bereits gekürzten Wortlaut als
    Urfassung merkte, kamen sie auch beim Zurücksetzen nie wieder.
  - **297** weitere standen danach **doppelt**.
  - **136** Gegenstandsnamen bekamen ihr Kürzel zweimal:
    `[CS1] Spark-G Missile (CS1)`.

  **Die neue Regel ist einfach: Wo schon eine Marke steht, kommt keine zweite
  dazu.** Und was vor der ersten eigenen Einfügung dastand, gehört dem Spieler —
  es wird beim Zurücksetzen wiederhergestellt, auch wenn es von einem anderen
  Werkzeug stammt.

  Steht schon die Bauplan-Liste eines anderen Werkzeugs im Auftrag, **ersetzt**
  der Watcher sie durch die eigene, statt eine zweite danebenzusetzen — mit
  **Kästchen**, also mit dem Abgleich gegen deine eigenen Baupläne. Nimmst du
  die Angaben zurück, steht die andere Liste wieder da, Zeichen für Zeichen.

  Trägt ein Gegenstandsname schon ein Kürzel in eckigen Klammern, bleibt er, wie
  er ist.

  **Danke an MrKraken** für [StarStrings](https://github.com/MrKraken/StarStrings)
  — und Entschuldigung für das Hineinschreiben. 🙏

- **Der Watcher meldete „Angaben stehen im Spiel", wo nichts von ihm stand.**
  Erkannt wurde die Injektion an der Marke `[BP]` und an der Überschrift der
  Bauplan-Liste — beides schreiben die anderen beiden Werkzeuge genauso. Jetzt
  zählt nur, was es ausschließlich beim Watcher gibt: das **Kästchen**.

- **Kästchen standen vor Regionen und Abgabeorten.** Im Spiel las man
  `[  ] Stanton-System - Gefahr 4-6/10`, als könnte man eine Region besitzen.
  Ursache: Die Bauplan-Blöcke gliedern mit Überschriften, und unter dreien davon
  stehen Listen — `# Baupläne` (4.379 Zeilen), `# Abgabe` (323) und `# Region`
  (239). Angekreuzt wurde jede. Jetzt bekommt nur ein Kästchen, was unter
  **Baupläne** steht; in einer fertigen Datei fallen damit **838** falsche
  Kästchen weg. Auf Englisch (`# Blueprints`, `# Delivery`) genauso.

- **Nach dem Einsetzen einer neuen Grundlage wird die Urfassungs-Merkdatei
  geleert.** Sie gehörte zur alten Datei und hätte auf einen überholten Stand
  zurückgeschrieben. Zugleich schützt der Vermerk die frische Datei: In etwas,
  das eben erst eingesetzt wurde, hat der Watcher noch nie geschrieben — also
  gibt es dort auch nichts von ihm zu entfernen.

### Geändert

- **MrKraken steht jetzt in der Danksagung der Anleitung.** Auf der Seite
  „Danke & Lizenzen" im Programm stand er längst, in der Anleitung fehlte er.
- **Die Lizenzangabe zu StarStrings ist berichtigt.** Dort stand
  „CC BY-NC-SA 4.0". Das Projekt gibt gar keine Lizenz an — weder im Repo noch
  in seiner Anleitung. Eine Lizenz zuzuschreiben, die der Autor nie vergeben
  hat, ist falsch; jetzt steht dort „keine Lizenzangabe".

## v3.2.0 - 2026-08-29

### Neu

- **Der Watcher sagt dir beim Annehmen eines Auftrags, ob Baupläne dabei sind —
  und welche dir davon noch fehlen.** Bisher erfuhrst du es erst, wenn der
  Bauplan kam. Jetzt steht es in der Liste, sobald du den Auftrag annimmst:

  ```
  Auftrag angenommen: Retake Platforms From Nine Tails
    →  3 Baupläne · dir fehlt: H4-PBF Ammo Carrier
  ```

  Es ist bewusst **keine Auftragsverwaltung**: keine Liste, kein Reiter, kein
  zweites Fenster. Eine Zeile wie bei einem Bauplanfund auch. Das Werkzeug
  bekommt keine zweite Aufgabe — es beantwortet seine eigene früher.

  **Kennt der Katalog den Auftrag nicht, wird geschwiegen.** Eine falsche
  Bauplan-Zusage wäre schlimmer als gar keine Meldung.

  Erkannt wird die Annahme über den Schlüssel `mobiGlas_ui_MissionEvent_Activated`
  aus der Spieldatei, nicht über den Wortlaut — auf Deutsch heißen sonst auch die
  **Zwischenziele** „Neuer Auftrag", und die Meldung käme bei jedem Etappenziel.
  Läuft dein Spiel auf Englisch, funktioniert es genauso.

### Geändert

- **Der Dank an die Tester steht nicht mehr in der Anleitung.** Er gehört in das
  Änderungsprotokoll und auf die Seite „Danke & Lizenzen" im Programm — dort ist
  er weiterhin vollständig.

## v3.1.0 - 2026-08-29

### Neu

- **Nachgelesene Baupläne werden gemeldet, nicht nur still eingetragen.** Findet
  der Watcher beim Start oder auf Knopfdruck etwas in den Protokollen, steht es
  jetzt in der Liste — gekennzeichnet mit *nachgelesen*, damit es nicht wie ein
  Fund von eben aussieht.

  Bis zu zehn Stück einzeln; darüber bleibt es bei der Summe in der Statuszeile.
  Der Grund für diese Grenze: Beim allerersten Start geht die Nachlese über
  **alle** aufgehobenen Sitzungen — auf einem gewachsenen Rechner sind das über
  hundert, und die will niemand einzeln wegklicken. Im Alltag sind es null bis
  drei, und genau die will man sehen.

### Behoben

- **Derselbe Bauplan zählte zweimal, wenn das Spiel auf Deutsch läuft.** Eine
  Quelle liest den **englischen** Katalog und schreibt
  `Ravager-212 Twin Shotgun Magazine (16 cap)`. Die Nachlese aus den Protokollen
  liest dieselbe Kiste in der Sprache, in der Star Citizen läuft — auf Deutsch
  also `… (16 Schuss)`. Für den Watcher waren das zwei verschiedene Baupläne.

  Gemessen an einem echten Bestand: **405 angezeigt, 403 vorhanden.** Der Fehler
  ist still — es geht nichts kaputt, es steht nur eine zu große Zahl da.

  Die Mengenangabe in Klammern wird jetzt entsprachlicht: `(16 Schuss)` und
  `(16 cap)` sind derselbe Bauplan. **Die Zahl bleibt stehen** — ein 40er- und
  ein 60er-Magazin sind verschiedene Baupläne und müssen es bleiben. Klammern
  ohne führende Ziffer bleiben unangetastet, `Singe Cannon (S2)` heißt weiter so.

  Ein bereits gespeicherter Bestand zieht beim nächsten Start automatisch mit —
  die Dubletten werden zu einem Eintrag zusammengeführt, wobei der **ältere**
  Fund gewinnt.

- **„Mit System starten" funktionierte unter Linux nie.** In die Autostart-Datei
  schrieb der Watcher den **temporären Einhängepunkt** des AppImage
  (`/tmp/.mount_SC-BP-ji95vH/…`). Der bekommt bei jedem Start einen neuen
  Zufallsnamen — nach einem Neustart des Rechners zeigte der Eintrag ins Leere
  und der Watcher kam nicht hoch. Ohne Fehlermeldung: Die Datei sah richtig aus.

  Ursache war die Reihenfolge im Code. Ein AppImage gilt ebenfalls als
  „eingefroren", deshalb gewann diese Abfrage, und der Pfad zur echten
  AppImage-Datei kam nie an die Reihe. Jetzt andersherum.

  Gefunden am 29.08.2026 auf einem Rechner, auf dem der Eintrag seit dem Umstieg
  auf Linux tot dalag.


- **Das schwebende Schloss saß sieben Pixel zu weit rechts.** Der Ausgleich
  dafür stammte aus einer Messung auf einem **anderen Bildschirm** (5120×1440
  statt 4096×1152) — dort sind die Symbole 24 px breit statt 22, und ein in
  Pixeln gemessener Ausgleich gilt genau für den einen Bildschirm.

  Am laufenden Programm nachgemessen: Ohne Ausgleich sitzt es deckungsgleich.
  Er steht wieder auf null.

## v3.0.3 - 2026-08-28

### Behoben

- **An drei Stellen stand der Schlüsselname statt des Textes.** Am auffälligsten
  am Raketen-Symbol: Der Hinweis dort lautete wörtlich `s_sp_start`. Jetzt steht
  da, was gemeint war — „Star Citizen starten".

  Die beiden anderen wären beim nächsten fehlgeschlagenen Herunterladen und im
  Versionsfenster aufgetaucht.

  Der Grund ist ein Notnagel, der zu gut versteckt: Kennt die Sprachtabelle
  einen Schlüssel nicht, gibt sie **den Schlüssel zurück**. Das ist besser als
  ein Absturz — aber der Fehler bleibt unsichtbar, bis ihn jemand im laufenden
  Programm sieht.

  Der Selbsttest prüft das jetzt: Er sammelt **jeden** Aufruf mit festem
  Schlüssel aus dem ganzen Programm und gleicht ihn gegen die Tabelle ab. Bei
  über 600 Einträgen ist das von Hand nicht zu halten — gefunden hat die drei
  auch kein Mensch, sondern diese Prüfung.

  Gemeldet von **der Autor** am 28.08.2026.

### Geändert

- **„Täglich nach neuen Versionen sehen" hieß es, stündlich war es.** Der
  Abstand steht seit jeher bei einer Stunde; der Text daneben sagte etwas
  anderes. Aufgefallen ist es erst, seit die Prüfung tatsächlich wiederholt
  läuft.

## v3.0.2 - 2026-08-28

### Behoben

- **Ein laufender Watcher erfuhr nie von einer neuen Fassung.** Die Meldung kam
  erst nach einem Neustart — wer das Programm tagelang durchlaufen lässt, sah
  nie etwas.

  Nachgesehen wurde **genau einmal**, zwei Sekunden nach dem Start. Der
  Stundenabstand in der Abfrage begrenzt nur, wie oft gefragt werden *darf*;
  fragen muss trotzdem jemand. Das passiert jetzt stündlich.

  Gemeldet von **der Autor** am 28.08.2026: v3.0.1 war draußen, der laufende
  Watcher schwieg — obwohl er sie längst abgerufen hatte und sie in seinem
  Zwischenspeicher stand.

- **Ein erwarteter Fehler machte das Fehlerprotokoll unbrauchbar.** Beim
  Herunterladen kommt der Fortschritt im Sekundentakt; geht dabei das Fenster
  zu, scheitert jede einzelne Meldung — abgefangen, aber jedes Mal
  protokolliert.

  In einem Bericht waren dadurch **50 von 50** Plätzen mit derselben Zeile
  belegt, alle innerhalb von acht Sekunden. Jeder echte Fehler war daraus
  verdrängt. Diese Meldung wird jetzt nur beim ersten Mal festgehalten.

## v3.0.1 - 2026-08-28

### Behoben

> [!important]
> **War der Watcher zu, während Star Citizen weiterlief, gingen die Baupläne
> dieser Sitzung verloren** — und zwar dauerhaft. Wer das kennt: einmal auf den
> neuen Knopf **Protokolle erneut einlesen** drücken, dann sind sie da.

- **Die laufende `Game.log` wurde beim Start nur beim allerersten Mal gelesen.**
  Danach galt sie als erledigt: Das Mitlesen setzte beim gemerkten Stand an, und
  alles davor war unerreichbar. In den Sicherungsordner wandert die Datei erst
  beim nächsten Spielstart — bis dahin fehlte der Bauplan, ohne dass irgendwo
  etwas darauf hindeutete.

  Nachgemessen: Der Bauplan stand bei Byte 11.987.664, der Lesestand bei
  12.759.872. Er wäre nie gefunden worden.

  Die laufende Datei wird jetzt bei jedem Start ganz gelesen. Das kostet den
  Bruchteil einer Sekunde — die Nachlese geht ohnehin über alle Sicherungen —
  und doppelte Einträge kann es nicht geben, der Bestand prüft jeden Namen.

  Gemeldet von **der Autor**, wenige Stunden nach v3.0.0.

- **Nach einem Spielneustart sprang der Lesestand ans Dateiende statt an den
  Anfang.** Legt Star Citizen eine frische `Game.log` an, ist sie kürzer als der
  gemerkte Stand. Der Kommentar an der Stelle sagt richtig „dann lief eine neue
  Spielsitzung" — der Code setzte aber auf das **Ende** der neuen Datei, statt
  von vorn zu lesen. Alles, was die frische Sitzung schon gemeldet hatte, war
  damit übersprungen.

### Neu

- **Ein Knopf „Protokolle erneut einlesen"** — in der Titelleiste des Overlays
  und in den Einstellungen unter *Bestand*. Er sieht jede aufgehobene Sitzung
  noch einmal durch, auch die schon gelesenen, und trägt nach was fehlt.

  Hilft nicht nur im Fall oben, sondern auch dann, wenn beim ersten Lauf die
  Spielsprache noch nicht erkannt war: Dann wurden die Protokolle mit der
  falschen Formulierung durchsucht und trotzdem als gelesen abgehakt.

### Geändert

- **Zwei Texte, die nicht mehr stimmten.** Der Hinweis am Schloss beschrieb es
  „oben rechts am Overlay" — dort steht es seit v3.0.0 nicht mehr. Und die
  Erklärung in den Einstellungen schickte zum Zurückholen noch zu einem zweiten
  Programmstart, obwohl das Schloss genau dafür da ist.

## v3.0.0 - 2026-08-28

> [!important]
> **Unter Windows gibt es jetzt einen Installer statt einer einzelnen `.exe`.**
> Beim Update öffnet sich deshalb einmal ein Installationsfenster — das ist
> richtig so und keine fremde Software. Danach startet der Watcher von selbst
> wieder. Unter Linux bleibt es bei einer Datei: dem AppImage.

Ein Jahr nach der ersten Fassung ist aus der schmalen Melde-Leiste ein Werkzeug
geworden, das die Frage „welchen Bauplan habe ich, und wo bekomme ich den Rest?"
vollständig beantwortet — ohne aus dem Spiel zu gehen.

### Das Wichtigste

- **Ein eigenes Fenster mit allem drin.** Bauplan-Liste zum Durchsuchen und
  Abhaken, Fortschritt nach Bereichen, Einstellungen, Serverstatus, „Was ist
  neu" — statt verstreuter kleiner Fenster.
- **Herkunft je Bauplan.** Ein Klick zeigt Fraktion, Auftrag, nötigen Rang und
  Belohnung — für **655 von 722** Bauplänen, sortiert nach dem leichtesten Weg.
  „Mir fehlt X" ist die halbe Auskunft; „X gibt es bei Foxwell ab Veteran" ist
  die ganze.
- **Neu im Spiel.** Ein Filter zeigt, was der aktuelle Patch gebracht hat, ein
  Auswahlfeld dazu jeden früheren Patch. Jeder Bauplan trägt die Spielversion,
  in der es ihn zuerst gab.
- **Angaben im Spiel.** Der Watcher schreibt in die Auftragstexte, **welche**
  Baupläne ein Auftrag ausschüttet — mit `[x]` für die, die du schon hast. Und
  auf Wunsch Klasse, Größe und Gütegrad an den Gegenstandsnamen, sodass am
  Traktorstrahl „Glacier (Mil/1/A)" steht statt nur „Glacier".
- **Das Overlay macht Platz, wenn du es brauchst.** Auf Wunsch blendet es nur
  noch bei einem Neuzugang kurz auf; Mausklicks lassen sich ins Spiel
  durchreichen, und ein Schloss in der Leiste holt es zurück. Einklappen geht
  auch, dann bleibt nur die Titelzeile stehen.
- **Fehler melden ohne Rätselraten.** Ein roter Knopf sammelt System, Fassung,
  Spielstand und die letzten Fehler in einen Bericht — ohne Namen und ohne
  Pfade. Das ist der Grund, warum die Fehler in diesem Änderungsprotokoll so
  genau beschrieben sind.
- **Deutsch und Englisch, vollständig.** Umschaltbar im Programm. Die
  Bauplan-Meldung im Log erkennt der Watcher in **jeder** Spielsprache — er
  findet die Formulierung selbst heraus.
- **Windows und Linux aus einer Codebasis**, mit Autostart, Selbst-Update und
  Ablagesymbol auf beiden.

### Dank

Ohne die drei hier wäre v3.0.0 deutlich schlechter — sie haben auf ihren eigenen
Rechnern getestet und Fehler so beschrieben, dass sie zu finden waren:

- **Bomb20** (pr0) — dass das Werkzeug unter Linux nicht aktuell zu halten war,
  dazu der Absturz beim allerersten Start und ein Vormittag mit vier Funden, die
  sonst jeden Nutzer getroffen hätten.
- **Haldjas** (pr0) — der Aufblend-Betrieb und die durchgereichten Mausklicks
  gehen auf ihn zurück; ebenso der Weg **hin und zurück** zum Durchreichen, das
  Setup, das an der laufenden Datei abbrach, und die Konsolenfenster beim
  Update.
- **Morkhan** — die Angaben am Gegenstand im Spiel, und der Fund,
  dass sich mehrere Preisstufen eines Auftrags im Katalog gegenseitig
  überschrieben: **797 Baupläne** hatte davor nie jemand gesehen.

Die vollständige Liste jeder einzelnen Änderung steht in den Abschnitten
`v3.0.0-rc1` bis `v3.0.0-rc99` darunter.

## v3.0.0-rc99 - 2026-08-28

### Behoben

- **Das grüne Schloss lag nicht genau auf dem Schloss in der Leiste.** Rechts
  schaute dadurch ein schmaler Rand des Symbols darunter hervor — es sah aus wie
  zwei Schlösser statt wie eines, das die Farbe wechselt.

  Der Versatz wurde aus einem Bildschirmfoto **ausgemessen**, nicht geschätzt:
  Das obere Schloss stand bei x=1068–1091, vom unteren war nur x=1094–1098 zu
  sehen. Bei 24 px Breite beginnt das untere damit bei 1075 — **7 px weiter
  rechts**. Genau um diesen Wert rückt das obere jetzt nach.

  ⚠ Der Wert ist gemessen, seine **Ursache nicht gefunden**: In einem Nachbau
  mit gleicher Tk-Fassung und gleichen Symbolen sitzt das Schloss ohne Ausgleich
  exakt. Er steht deshalb als benannte Konstante an einer Stelle und gilt nur
  für den sichtbaren Zustand — der Aufblend-Betrieb rechnet anders und bleibt
  unangetastet.

## v3.0.0-rc98 - 2026-08-28

### Behoben

- **Das Schloss war deckender als das Overlay darunter.** Wer die
  Durchsichtigkeit heruntergestellt hat, sah beim Durchreichen zwei Schlösser
  mit verschiedener Sättigung übereinander — das in der Leiste schien durch, das
  darüber nicht.

  Ein eigenes Fenster erbt die Durchsichtigkeit des Hauptfensters **nicht**; sie
  muss ihm eigens gegeben werden. Jetzt tragen beide denselben Wert, und es
  sieht aus wie ein Schloss, das die Farbe wechselt — so wie es gedacht ist.

## v3.0.0-rc97 - 2026-08-28

### Behoben

- **Auf einem zweiten Bildschirm sprangen Streifen und Schloss auf den falschen
  Monitor.** Betroffen war der Aufblend-Betrieb: Wer das Overlay auf einem
  Monitor **oberhalb** des Hauptbildschirms liegen hat, fand den grünen Streifen
  samt Schloss an der Oberkante des Hauptmonitors wieder.

  Ein Monitor über dem Hauptbildschirm arbeitet mit **negativen** Y-Werten —
  das ist keine kaputte Angabe, sondern eine gültige. Beim Merken der Position
  wurde das ausdrücklich berücksichtigt, beim Anzeigen dann wieder verworfen:
  Ein `max(0, …)` klemmte jede Höhe unterhalb von null auf die Oberkante des
  Hauptmonitors.

  Der Streifen hatte diese Zeile von Anfang an; das Schloss hat sie beim Umzug
  an den Streifen (rc94) geerbt. Beide sind sie los.

## v3.0.0-rc96 - 2026-08-28

### Behoben

- **Beim Zublenden brauchte das Schloss drei Sekunden zurück an seinen Platz.**
  Blendet sich das Overlay im Aufblend-Betrieb weg, gehört das Schloss wieder an
  den Anfasser-Streifen — es blieb aber erst noch dort stehen, wo eben die Leiste
  war.

  Es waren **genau** die zehn Nachfass-Versuche à 300 ms aus rc92. Die sind für
  den Start gedacht, wo die Leiste gleich kommt: Solange sie noch gezeichnet
  wird, wartet das Schloss, statt an eine geratene Stelle zu springen. Nur lief
  dieses Warten auch dann, wenn das Overlay gerade **absichtlich** verschwunden
  ist — Warten auf etwas, das nicht kommt.

  Beide Fälle sehen am Knopf gleich aus, am Fenster aber nicht. Nachgemessen:

  | Fall | Fenster | Knopf |
  |---|---|---|
  | Start, wird noch gezeichnet | 1 | 0 |
  | absichtlich weggeblendet | 0 | 0 |

  Gefragt wird jetzt das Fenster. Ist es weg, springt das Schloss sofort.

  Gemeldet von **Haldjas (pr0)** am 28.08.2026 — samt der genauen Trennung von
  den sechs Sekunden, die das Overlay selbst noch stehen bleibt: „wenn der
  watcher minimiert wurde, dauert es nochmal 3 sekunden".

## v3.0.0-rc95 - 2026-08-28

### Geändert

> [!important]
> **Ein gefundener Bauplan ist ab sofort grün — kein gelbes „vorläufig" mehr.**
> Mit einem zusätzlichen Werkzeug war jeder Fund aus der `Game.log` zuerst
> gelb, bis dieses Werkzeug ihn bestätigte. Diese Bestätigung gibt es nicht
> mehr, und das gelbe Warten damit auch nicht.

- **Der Wartezustand ist raus, nicht nur die Farbe.** Der gelbe Punkt hieß „aus
  der Game.log gelesen, wartet auf Bestätigung". Seit die `Game.log` die
  Quelle ist, kann diese Bestätigung gar nicht mehr kommen.

  Übrig geblieben war ein Zustand, aus dem nichts mehr herausführt: Mit dem
  Zusatzwerkzeug sah man dauerhaft Gelb, ohne es dauerhaft Grün, bei
  **genau derselben Sicherheit**. Zwei Farben für dieselbe Aussage sind keine
  Auskunft, sondern eine Sackgasse.

  Entfernt wurde die ganze Mechanik, nicht nur die Anzeige: der Merker für
  unbestätigte Zeilen, die Zuordnung von Log-Namen zu fremden Schlüsseln, das
  Nachträgliche-Bestätigen einer Zeile, der Text „vorläufig" — und der gelbe
  Punkt aus der Anleitung, damit niemand nach einem Symbol sucht, das es nicht
  gibt.

## v3.0.0-rc94 - 2026-08-28

### Verbessert

- **Im Aufblend-Betrieb sitzt das Schloss jetzt am Anfasser-Streifen.** Es stand
  an der rechten oberen Ecke der gemerkten Overlay-Lage — richtig gerechnet,
  aber einsam: Der Streifen, der zeigt wo das Overlay wartet, sitzt mittig, das
  Schloss gut zweihundert Pixel weiter rechts, wo nichts zu sehen ist.

  Zwei Marken für dieselbe Sache gehören zusammen. Jetzt liest es sich als
  eines: hier wartet das Overlay, und hier ist das Schloss.

  Gemeldet von **Haldjas (pr0)** am 28.08.2026: „das schloss sitzt jetzt neben
  dem watcher".

## v3.0.0-rc93 - 2026-08-28

### Behoben

- **Im Aufblend-Betrieb schwebte das Schloss neben dem Overlay.** Der Fix aus
  rc92 griff für alle, die das Overlay dauerhaft sehen — im Betrieb „nur bei
  einem Neuzugang" blieb es beim alten Verhalten.

  Der Grund: Dort wird das Overlay beim Start **versteckt**, bevor es je
  gezeichnet wurde. Damit gibt es keine Leiste, an der sich das Schloss
  ausrichten könnte, und die Ersatzrechnung nahm die Lage eines unsichtbaren
  Fensters — nachgemessen meldet ein nie gezeichnetes Fenster Breite 1 und
  Position 0. Das Schloss landete irgendwo neben dem Overlay.

  Es hängt jetzt an derselben gemerkten Position wie der Anfasser-Streifen, der
  im Aufblend-Betrieb ohnehin zeigt, wo das Overlay wartet — und rückt auf die
  Leiste, sobald das Overlay aufblendet.

  Gemeldet von **Haldjas (pr0)** am 28.08.2026. Sein Fehlerbericht hat es
  entschieden: Ohne die Zeile `overlay_modus=popup` darin wäre weiter geraten
  worden, warum es bei ihm auftritt und bei anderen nicht.

## v3.0.0-rc92 - 2026-08-28

### Behoben

- **Nach dem Start stand das Schloss neben dem Overlay statt darauf.** Wer das
  Durchreichen eingeschaltet gespeichert hatte, sah nach jedem Start **zwei**
  Schlösser: eines an der falschen Stelle neben dem Fenster, eines in der
  Leiste. Erst das erste Umschalten rückte es an seinen Platz — und beim
  nächsten Start ging es wieder von vorn los.

  Die Ursache ist eine alte `tkinter`-Falle: Der Zustand wird unmittelbar vor
  dem Start der Fensterschleife angewendet. Die Leiste steht da zwar schon im
  Baum, aber Tk hat noch nichts gezeichnet — weder „ist sichtbar" noch die Maße
  stimmen zu diesem Zeitpunkt. Das Schloss wurde also an einen geratenen Platz
  gesetzt.

  Jetzt wird **gewartet statt geraten**: Solange die Leiste noch nicht steht,
  wird gar kein Schloss gebaut, sondern nachgefasst, bis sie da ist. Ein kurz
  aufblitzendes falsches Schloss wäre nur die halbe Reparatur gewesen.

  Gemeldet von **Haldjas (pr0)** am 28.08.2026, mit dem vollständigen Ablauf zum
  Nachstellen: „Starte Watcher — Schloss ist an 2 Positionen … position bleibt so
  bis man den watcher neu startet".

## v3.0.0-rc91 - 2026-08-28

### Verbessert

- **Ein Schloss statt zwei.** Bisher saß das grüne Schloss in der Ecke des
  Overlays, während in der Leiste weiter ein offenes stand — zwei Schlösser,
  von denen eines das Gegenteil des wahren Zustands zeigte.

  Jetzt liegt das grüne Schloss **passgenau über** dem in der Leiste: gleiche
  Stelle, gleiche Größe, gleiches Bauteil. Für den Spieler ist es ein Schloss,
  das die Farbe wechselt — zu und grün heißt „Klicks gehen ins Spiel", offen
  und grau heißt „das Overlay fängt sie ab". Entsperrt wird an derselben Stelle,
  an der man zugesperrt hat.

  Ein **eigenes Fenster** bleibt es trotzdem, und das lässt sich nicht ändern:
  Wer Klicks durchreicht, reicht sie für das ganze Fenster durch — ein Knopf in
  der Leiste wäre in dem Moment genauso wenig zu treffen wie der Rest. Ist die
  Leiste eingeklappt oder das Overlay im Pop-up-Betrieb versteckt, fällt das
  Schloss auf seinen alten Platz in der Ecke zurück.

## v3.0.0-rc90 - 2026-08-28

### Verbessert

- **Das Schloss steht jetzt fest in der Leiste des Overlays.** Klicks ins Spiel
  durchreichen ging bisher nur über Einstellungen → Overlay; zurück kam man
  bequem über das Schloss, das dabei erscheint.

  Ein Weg hin und her gehört an dieselbe Stelle. In der Titelleiste steht
  deshalb ein **offenes** Schloss — es heißt „das Overlay fängt Klicks ab". Ein
  Klick sperrt zu, und ab dann übernimmt das schwebende Schloss oben rechts, wie
  bisher. Kein Umweg über die Einstellungen mehr.

  Der Knopf erscheint nur dort, wo das System Klicks überhaupt durchreichen kann
  — unter nativem Wayland wäre er wirkungslos. Klappt es wider Erwarten nicht,
  wird die Einstellung zurückgenommen, statt ein „an" zu speichern, das nichts
  bewirkt.

  Vorgeschlagen von **Haldjas (pr0)** am 28.08.2026: „man kann das durckclicken
  entfernen, aber eventuell kann der button zum locken stehen bleiben? sonst
  muss man ja erst wieder in die einstellungen".

## v3.0.0-rc89 - 2026-08-28

### Behoben

- **Das Auswahlfeld versprach mehr, als die Liste zeigte.** Nach dem Fix an
  der Patch-Historie stand im Feld „4.10.0 (24)" — darunter drei Zeilen.

  Zwei Ursachen, beide dieselbe Art Fehler:

  **Zwei Quellen für dieselbe Frage.** Das Feld zählte die Historie, der Filter
  prüft den Stempel `seit` im Katalog. Die Zahl in Klammern ist aber eine
  Zusage, wie viele Zeilen kommen. Gezählt wird jetzt der Katalog — was nicht
  gestempelt ist, kann die Liste ohnehin nicht zeigen.

  **Und der Stempel kam zu spät.** Nachgezogen wurde er nur im Netz-Takt, der
  irgendwann nach dem Start in einem eigenen Faden läuft. Gemessen am
  28.08.2026: Fenster um 10:44:02 gebaut, Katalog um 10:44:03 fertig gestempelt
  — eine Sekunde zu spät, und die Liste blieb bis zum nächsten Öffnen falsch.
  Das Fenster stempelt jetzt selbst nach, **bevor** es den Katalog liest. Das
  trifft jeden Nutzer beim ersten Start nach einer Fassung mit neuer Historie.

## v3.0.0-rc88 - 2026-08-28

### Behoben

- **Der Patch-Filter verlor fast den ganzen Patch.** Im Auswahlfeld stand
  „4.10.0 (3)", und die Liste zeigte drei Schiffswaffen. In Wahrheit hat 4.10.0
  **24** Baupläne gebracht — die 21 mitgelieferten waren aus der Anzeige
  verschwunden.

  Ursache: Das Programm legte die selbst beobachtete Historie über die
  mitgelieferte. Bei gleicher Spielversion gewann die eigene komplett. Nur:
  Was das Programm selbst einträgt, ist immer bloß der **Zuwachs seit dem
  letzten Lauf** — hier drei Waffen, die die Quelle zwei Tage später
  nachreichte. Als vollständige Patch-Liste gelesen ist das zwangsläufig falsch.

  Beide Listen werden jetzt **vereinigt** statt ersetzt, und beim Datum gilt
  das frühere. Das gleiche galt für zwei eigene Funde nacheinander: Der zweite
  löschte den ersten. Auch das ist behoben.

### Verbessert

- **Der Diagnosebericht nennt jetzt die Patch-Historie.** Eine neue Zeile
  unter dem Katalogstand: welche Spielversionen die Historie führt und mit
  wie vielen Bauplänen — zum Beispiel `4.10.0 (24)`.

  Der Fehler oben konnte sich verstecken, weil der Bericht nur den Katalogstand
  zeigte. Der war völlig in Ordnung, die Historie darunter nicht. Wer jetzt
  „der Patch-Filter zeigt fast nichts" meldet, hat die Zahlen im Bericht
  stehen, ohne dass jemand erst eine Datei aufmachen muss.

## v3.0.0-rc87 - 2026-08-28

### Verbessert

- **Die Sicherheitsabfragen sehen jetzt aus wie der Rest des Programms.**
  Bisher kam an drei Stellen der graue System-Kasten von Tk: heller Hintergrund
  im dunklen Fenster, fremde Schrift — und schmal und hoch, sodass ein längerer
  Satz zu einer Säule wurde.

  Jetzt ist es ein eigener Dialog in denselben Farben und mit denselben Knöpfen
  wie überall sonst, **breit statt hoch** (620 px), mittig über dem Fenster.
  Eingabetaste heißt ja, Escape heißt nein.

  Betrifft: Textquelle wechseln · Fehlerbericht absenden · Bestand zurücksetzen.

  Die Vorgabe dahinter: Die Abfrage soll das Design des Programms tragen — und
  eher breit als hoch sein.


- **„Texte im Spiel" steht jetzt in der Reihenfolge, in der man es liest.**
  Zuerst die Textquelle — woher die Grundlage kommt —, dann was hineingeschrieben
  wird: erst die Bauplan-Angaben, dann die Angaben am Gegenstand. Vorher stand
  der Schreib-Schalter über der Quelle, auf die er sich bezieht.

### Behoben

- **Abfragen hatten deutschen Text, aber englische Knöpfe.** Beim Umstellen
  der Textquelle stand „Einsetzen?" über den Knöpfen **Yes** und **No**.

  Diese Knöpfe kommen nicht aus der Sprachdatei des Programms, sondern aus
  Tks eigener Tabelle — und die ist auf vielen Linux-Systemen unvollständig.
  Nachgemessen am 28.08.2026: Die Tk-Sprache stand bereits richtig auf
  `de_de`, die deutschen Wörter fehlten der Installation trotzdem. Unter
  Windows bringt Tk sie mit, deshalb ist es dort nie aufgefallen.

  Das Programm trägt die Wörter jetzt selbst ein — und zieht sie beim
  Sprachwechsel mit, statt sie beim Start einmal zu setzen.

## v3.0.0-rc86 - 2026-08-28

### Behoben

- **Auf „Texte im Spiel" standen Sternchen im Klartext.** In der Erklärung
  zur Textquelle war »danach ist das `**ganze Spiel**` in dieser Sprache« zu
  lesen — mit den Sternchen.

  Die Auszeichnung `**fett**` in der Sprachdatei ist für den gedacht, der die
  Datei liest; ein Tk-Label kann kein Mischformat und zeigt sie deshalb
  einfach mit an. Die Danke-Seite nahm sie schon heraus, die
  Einstellungszeilen nicht — dieselbe Aufgabe an zwei Stellen, eine davon
  vergessen. Beide gehen jetzt durch dieselbe Funktion.

  Aufgefallen auf einem Bildschirmfoto von rc85. Der Selbsttest hatte es nicht
  gesehen: Er suchte nach deutschem Text in der
  englischen Oberfläche, nicht nach Auszeichnung. **Er prüft es jetzt mit** —
  und die Prüfung wurde gegengeprobt, indem der Fehler noch einmal eingebaut
  wurde.

## v3.0.0-rc85 - 2026-08-28

### Behoben

- **Unter Linux wurden Beschreibungstexte abgeschnitten statt umgebrochen — und
  drückten die Schalter aus dem Fenster.** Betroffen war jede Seite mit
  Fließtext neben einem Bedienelement: „Texte im Spiel“, „Bestand“, „Fehler
  melden“. Bei kleiner Fenstergröße endeten die Sätze mitten im Wort, und die
  Schalter rechts waren gar nicht erreichbar.

  Der Grund lag eine Ebene tiefer, als es aussieht. Die Funktion, die den
  Zeilenumbruch an die Fensterbreite hängt, fragt beim Label nach seinem
  eigenen Rand. Tk gibt so eine Maßangabe je nach Aufbau als Zahl, als Text
  **oder als Tcl-Objekt** zurück — und auf Letzteres wirft `int()` einen
  `TypeError`. Aufgefangen wurden aber nur `TclError` und `ValueError`, und ein
  `TypeError` ist keins von beiden. Der Fehler flog also durch und beendete die
  Funktion, **bevor** sie den Umbruch setzen konnte. Der Text blieb einzeilig
  und breit — genau der Zustand, den diese Funktion verhindern soll.

  Warum es erst jetzt auffiel: Das Tk im Windows-Bau liefert diese Angaben als
  Zahl, das Tk im Linux-AppImage als Tcl-Objekt. Unter Windows konnte der
  Fehler nicht auftreten.

  Aufgefallen in der ersten Linux-Testrunde nach dem Update auf rc84 — zuerst am
  abgeschnittenen Text, dann bestätigt im Fehlerbericht: **50 von 50** aufgehobenen Fehlern kamen aus dieser
  einen Zeile.

  Maßangaben werden jetzt mit Tks eigenem Umwandler gelesen, der alle drei
  Formen versteht. Dieselbe Falle steckte an zwei weiteren Stellen im
  Zeilenumbruch und wurde dort gleich mit beseitigt.

- **Deinstallieren ließ den Autostart-Eintrag liegen.** Danach stand in der
  Registry weiter ein Verweis auf eine Datei, die es nicht mehr gab — Windows
  versuchte sie bei jeder Anmeldung zu starten und scheiterte still.

  Der Grund: Der Eintrag wird an **zwei** Stellen gesetzt. Der Installer legt ihn
  an, wenn man beim Installieren „Mit Windows starten“ wählt, und räumt genau
  diesen Fall auch wieder weg. Schaltet man den Autostart aber **im Programm**
  ein, schreibt das Programm denselben Wert — und davon wusste der Deinstaller
  nichts.

  Aufgefallen beim Aufräumen nach einem Testlauf. Es ist derselbe Autostart, der am selben Morgen das Update scheitern ließ
  (Code 5) — er war an beiden Enden nur halb geregelt.

  Der Deinstaller entfernt den Wert jetzt immer, unabhängig davon, wer ihn
  gesetzt hat. Nur diesen einen Wert — die Autostart-Einträge anderer Programme
  bleiben unangetastet.

## v3.0.0-rc84 - 2026-08-28

### Behoben

- **Das Update scheiterte, wenn der Autostart mitten hineinfuhr.**
  Gemessen beim Update rc75 → rc83: Der Installer lief bis zur Hälfte und brach dann ab mit

      Fehler beim Ersetzen einer vorhandenen Datei:
      DeleteFile schlug fehl; Code 5. Zugriff verweigert.

  Der Windows-Restart-Manager war **nicht** schuld — er hatte sauber gearbeitet.
  Das Setup-Protokoll zeigt die ganze Kette:

      05:43:47  Shutting down applications using our files. (forced)
      05:43:55  << der Watcher läuft wieder — Elternprozess explorer.exe >>
      05:44:17  DeleteFile: The existing file appears to be in use (5).

  Acht Sekunden nach dem Schließen hat der **Autostart** das Programm wieder
  hochgefahren. Windows arbeitet die Autostart-Einträge verzögert nach dem Start
  von `explorer.exe` ab; war die Bedienoberfläche kurz vorher neu gestartet
  (Absturz, frische Anmeldung), fällt diese Verzögerung genau in die laufende
  Installation. Bewiesen ist es über den **Elternprozess**: `explorer.exe` —
  hätte sich der Watcher selbst neu gestartet, stünde dort etwas anderes.

  Das Löschen des laufenden Programms ist damit chancenlos: Der Installer
  schließt **einmal**, und was danach hochkommt, sieht er nicht mehr. Von sich
  aus wiederholt er nur viermal im Sekundenabstand.

  Der Installer fasst jetzt direkt vor dem Kopieren nach und beendet ein wieder
  hochgefahrenes Programm — dreimal mit kurzem Abstand, damit auch ein Autostart
  erwischt wird, der genau in diesem Moment feuert. Nur beim **Update**; wer neu
  installiert, wartet keine Sekunde länger.

### Geändert

- **Ein Schalter, der „aus“ sagt, macht jetzt auch aus.** Beide Schalter auf
  der Seite „Texte im Spiel“ setzten bisher nur die Einstellung — die Textdatei
  blieb unangetastet, bis jemand unten unter „Von Hand“ auf „Jetzt eintragen“
  drückte. Wer die Angaben abschaltete, das Spiel neu startete und alles
  unverändert vorfand, hielt das Werkzeug für kaputt.

  Verschlimmert wurde es durch den Kasten darüber: Der versprach „Änderungen
  wirken beim nächsten Spielstart“ — also genau das, was nicht stimmte.

  Gemessen im Test: Schalter aus, Statuszeile meldete „aus“ — und in der
  Textdatei standen unverändert **1.217** Angaben. Beim zweiten Schalter
  passierte dasselbe, obwohl der Hinweis danebenstand: Gelesen wird das Fette,
  nicht das Kleingedruckte. Damit war die Frage entschieden — ein Hinweis im
  Kleingedruckten ist keine Lösung.

  Jetzt wirkt das Umlegen sofort — aus heißt weg, an heißt da. Das ist
  verlustfrei: Der ursprüngliche Wortlaut des Spiels ist gemerkt und wird beim
  Entfernen buchstabengenau wiederhergestellt. Bleibt doch etwas stehen, sagt
  der Kasten das jetzt auch, statt „es wird nichts geschrieben“ zu melden.


- **„Star Citizen starten" steht nicht mehr doppelt.** Auf der Seite „Texte im
  Spiel" gab es einen eigenen Abschnitt dafür — obwohl der Knopf ohnehin
  dauerhaft unten links in der Leiste steht, auf jeder Seite erreichbar.
  Der Abschnitt ist weg, der Knopf in der Leiste bleibt unverändert.

## v3.0.0-rc83 - 2026-08-28

### Behoben

- **Der Bericht sagt jetzt, ob die Bauplan-Angaben im Spiel stehen.**
  Der häufigste Support-Fall lautet „ich sehe deine Angaben im Spiel nicht
  mehr". Dahinter steckt fast immer dasselbe: Ein Übersetzungs-Update oder ein
  Spiel-Patch hat die Textdatei des Spiels neu geschrieben und die Angaben
  dabei stillschweigend hinausgeworfen. Das Werkzeug merkt davon nichts.

  Im Bericht stand bisher nur, welche Textquelle eingestellt ist — ob
  tatsächlich etwas eingetragen war, ließ sich daraus nicht ablesen, sondern
  nur erraten. Genau so am 28.08.2026 bei **Morkhan** geschehen.

  Neu sind zwei Zeilen: ob die Angaben eingetragen sind, ob das Einspielen
  überhaupt eingeschaltet ist, ob automatisch aufgefrischt wird — und welche
  Textdatei gemeint ist. Wer unter Linux ohne Übersetzung spielt, bekommt
  dabei **keine** Warnung: Dort gibt es keine solche Datei, und das ist der
  Normalzustand, kein Fehler.

- **Abgeschnittener Text statt Umbruch — überall dort, wo es knapp wurde.**
  Aufgefallen ist es an einer einzigen Stelle: Die englische Warnzeile auf der
  Spiel-Seite („Every translation update and every game patch wipes the
  details.") ragte um 5 Pixel heraus und wurde stillschweigend abgeschnitten.

  Die Ursache lag nicht am Text, sondern an einer Rechnung, der ein Posten
  fehlte. Die Umbruchgrenze begrenzt nur den **Text**; was eine Beschriftung am
  Ende belegt, ist Text plus Rand plus Innenabstand. Stand die Grenze auf der
  vollen verfügbaren Breite, brauchte die Beschriftung ein paar Pixel mehr, als
  sie bekam — und Tk schneidet ein zu breites Element stumm am Rahmen ab, ohne
  Fehler, ohne Hinweis.

  Der Rand wird jetzt beim Element selbst erfragt statt geschätzt und
  abgezogen. Das wirkt an **jeder** Stelle mit selbsttätigem Umbruch, auch an
  denen, die heute knapp durchgingen und beim nächsten längeren Text gekippt
  wären. Nachgemessen: nichts wird mehr abgeschnitten, über 11 Seiten × 2
  Sprachen × 2 Fenstergrößen.

## v3.0.0-rc82 - 2026-08-28

### Behoben

- **Ein Auftrag mit mehreren Preisstufen verlor fast alle seine Baupläne.**
  Verträge, die sich einen Textschlüssel teilen, haben sich beim Aufbauen des
  Katalogs gegenseitig überschrieben — der zuletzt eingelesene gewann, alle
  anderen fielen weg. Gemessen am Spielstand 4.10.0: **123 von 353**
  Auftrags-Schlüsseln sind mehrfach belegt, **319** Verträge fielen weg, und
  **797 Bauplan-Einträge** hat dadurch nie jemand zu Gesicht bekommen. Beim
  Kopfgeld-Auftrag standen 8 Baupläne statt 25.

  Gefunden von **Morkhan**, der nicht lockergelassen hat: „ich bekomme nicht
  angezeigt, welche Baupläne ich beim Neulingsauftrag bekommen kann, sondern
  NUR die auf der höchsten Stufe." Es war nicht die höchste Stufe — es war die
  zuletzt gelesene. Jetzt werden alle Stufen zusammengeführt.

- **Ein Katalog, der schon auf der Platte lag, hätte den Umbau nie
  mitbekommen.** Er wurde bisher nur erneuert, wenn Star Citizen eine neue
  Version bringt. Er trägt jetzt eine eigene Aufbau-Nummer — ändert sich sein
  Inneres, wird er neu gebaut, auch ohne Patch.

### Geändert

- **Die Überschrift heißt jetzt „MÖGLICHE BAUPLÄNE FÜR DIESEN MISSIONSTYP".**
  Vorher stand dort „BAUPLÄNE AUS DIESEM AUFTRAG" — und das versprach mehr, als
  die Daten hergeben. Wer das wörtlich liest, nimmt den Auftrag an und bekommt
  nichts. Morkhan am 28.08.2026: „is trotzdem verwirrend, egal wie man's dreht."
  Er hatte recht, und die Verwirrung saß in der Überschrift, nicht in der Liste.


- **Die Zählung `[BP 3/12]` im Titel ist weg, es steht nur noch `[BP]`.** Die
  Zahl sah nützlich aus, war aber nicht wahr: Die Liste eines Auftrags führt
  alle Preisstufen zusammen, und welche davon die eigene Stufe hergibt, lässt
  sich nicht auflösen — 123 von 353 Aufträgen teilen sich den Textschlüssel
  über ihre Stufen hinweg. „3 von 12" hieß in Wahrheit „3 von 12, die
  irgendjemand irgendwo bekommen kann". Dieselbe Zahl ist auch aus der
  Listen-Überschrift verschwunden.

  Was bleibt, ist das Ehrliche: **Angehakt heißt „hab ich"** — unabhängig
  davon, ob diese Stufe den Bauplan hergibt oder woher er kam.

- **Wo sich die Stufen unterscheiden, steht der nötige Rang hinter dem
  Bauplan.** Zum Beispiel „erst ab Head Contractor (38.000 XP)" neben Plänen,
  die es erst weit oben gibt, während andere desselben Auftrags schon ab 800
  XP fallen. Steht nur dort, wo es die Baupläne wirklich unterscheidet —
  brauchen alle denselben Rang, steht er ohnehin oben unter „Min. Reputation".

- **Aufträge, bei denen einzelne Stufen leer ausgehen, sagen das jetzt.**
  „Achtung: 1 der 3 Stufen dieses Auftrags geben gar keine Baupläne."


### Geändert

- **Der Reiter „Diagnose" heißt jetzt „Fehler melden" und trägt Rot.** Niemand
  sucht unter „Diagnose", wenn etwas klemmt — und schon gar nicht in einem
  zugeklappten Menü, wo er vorher steckte.

  Das Rot arbeitet in zwei Stufen, damit es etwas bedeutet: **Das Wort ist
  immer rot**, damit man den Reiter findet. **Das Symbol wird nur rot, wenn
  wirklich Fehler mitgeschrieben wurden** — sonst stünde der Watcher dauerhaft
  auf Alarm, obwohl alles läuft, und niemand nähme die Farbe noch ernst.

### Behoben

- **Beim zweiten Besuch einer Seite fehlte die Spur im Bericht.** Sie wurde nur
  beim ersten Aufbauen geschrieben; ging beim erneuten Einblenden etwas schief,
  fehlte die Zeile ganz statt zur Hälfte — und der Bericht verspricht, dass die
  letzte Zeile ohne „steht" die ist, an der es hing. Jetzt steht dort „zeigen",
  und man sieht den Unterschied zwischen „beim Aufbauen gestorben" und „beim
  Einblenden gestorben".
- **Im Fehlerbericht ließ sich erst rollen, wenn die Seite ganz unten war.**
  Das Mausrad ging an die Seite dahinter statt an das Textfeld unter dem
  Zeiger — man musste also erst die ganze Diagnose-Seite nach unten schieben,
  bevor sich im Bericht etwas bewegte. Jetzt rollt, was unter dem Zeiger liegt,
  wie man es aus dem Browser kennt. Gemeldet von **Morkhan**.
- **Der Knopf zum Absenden ist dauerhaft rot**, nicht erst beim Überfahren —
  ein Warnknopf, den man erst sieht, wenn die Maus darauf steht, warnt
  niemanden.
- **Der zweite Meldeweg heißt jetzt „GitHub Issue"** statt „Fehler melden".
  Zwei Knöpfe, die dasselbe versprachen, während der eine den Browser öffnet
  und ein GitHub-Konto verlangt.

## v3.0.0-rc81 - 2026-08-28

> **Ein Knopf statt neun Schritten: Fehlerbericht absenden.**

### Hinzugefügt

- **Die Diagnose-Seite steht jetzt in der Hauptleiste**, direkt unter
  „Serverstatus“ — nicht mehr im zugeklappten Menü „Für Fortgeschrittene“.
  Wer sie braucht, hat ein Problem und sucht sie nicht dort, wo „nichts für
  mich“ draufsteht.
- **Ein roter Knopf „Fehlerbericht absenden".** Klemmt etwas, drückst du ihn —
  und der Bericht ist beim Entwickler. Kein Kopieren, kein Suchen nach dem
  richtigen Kanal, kein „die Nachricht ist zu lang".

  Vorher waren es neun Schritte: aufklappen, kopieren, Discord finden,
  einfügen, feststellen dass es zu lang ist, als Datei speichern, die Datei
  wiederfinden, hochladen, abschicken. Jetzt einer.

  **Du siehst vorher genau, was rausgeht** — derselbe Text, der auf der Seite
  steht, in einem Fenster zum Nachlesen, und erst dann wird gefragt. Namen,
  Pfade und Zugangsdaten sind ohnehin schon herausgenommen. Ohne dein Ja
  passiert nichts.

## v3.0.0-rc80 - 2026-08-28

> **Eingelesene Baupläne werden wieder abgehakt — vorhandene Bestände ziehen selbst um.**

### Behoben

- **Eingelesene Baupläne oder die einer Sicherung wurden nicht abgehakt.** Wer
  seinen Stand aus anderen Werkzeugen, dem KRT Profit Basetool, von
  scmdb.net oder aus einer eigenen Sicherung mitbrachte, sah in der Liste leere
  Kästchen — obwohl die Baupläne im Bestand standen.

  Der Grund: Namen dieser Quellen tragen oft den Klassen-Zusatz
  (`XL-1 (Mil/2/A)`), abgeschnitten wurde er aber nur beim Lesen der
  Spielprotokolle. Damit standen `xl-1 (mil/2/a)` und `xl-1` als zwei
  verschiedene Einträge da und fanden nie zueinander. Das passiert jetzt an der
  zentralen Stelle — gleich, woher ein Name kommt.

  Betroffen war ausgerechnet, wer schon länger spielt und seinen Stand
  mitbringt. Gefunden beim Nachgehen einer Meldung von **Morkhan**.

  **Vorhandene Bestände ziehen beim ersten Start selbst um.** Die Schlüssel
  werden einmalig neu gebildet, doppelte Einträge zusammengeführt — dabei
  gewinnt der ältere Fund, denn wann ein Bauplan zum ersten Mal auftauchte, ist
  die Angabe, die zählt. Nichts geht verloren, nichts muss von Hand gemacht
  werden.

- **Das Werkzeug sagte nicht, dass die Änderungen erst beim nächsten
  Spielstart wirken.** Star Citizen liest die Textdatei **einmal beim
  Hochfahren**. Wer das Spiel offen hatte, spielte die Angaben ein, las
  „eingetragen (1608 Stellen)" — und sah im Spiel nichts. Naheliegender
  Schluss: kaputt. Der Hinweis steht jetzt direkt in der Erfolgsmeldung und im
  Zustandskasten unter *Texte im Spiel*.

## v3.0.0-rc79 - 2026-08-28

> **Drei Funde aus Morkhans Fragen — einer davon hätte still Baupläne verschluckt.**

### Behoben

- **Baupläne, deren Name ein Kürzel trägt, wurden nicht mehr abgehakt.** Seit
  die Angaben am Gegenstand eingetragen werden, schreibt das Spiel den Namen
  **mitsamt Kürzel** in seine Logdatei — `Bauplan erhalten: Spectre (Sth/1/A)`.
  Abgeschnitten wurden bisher nur die fünf Fraktions-Kürzel; alles Neue blieb
  am Namen kleben, und der Bauplan landete unter falschem Namen im Bestand.
  Betroffen wären **344 Waffen und 62 Raketen** gewesen — und niemand hätte es
  bemerkt, weil ja etwas angezeigt wurde. Gefunden beim Nachgehen einer Frage
  von **Morkhan**.

- **Eine Mission versprach „12 Baupläne" im Titel und zeigte darunter
  keine.** Eine Mission hat im Spiel **mehr Beschreibungen**, als der Katalog
  kennt — verschiedene Zielorte und Waren derselben Mission. Gemessen:
  `Covalex_HaulCargo_SingleToMulti` führt drei Beschreibungen im Katalog, in
  der Textdatei des Spiels stehen **acht**. Wer eine der übrigen fünf erwischte,
  sah den Zähler und darunter nichts. Der Weg über fremde Vertragsdaten löste
  das längst, der eigene Weg über den Bauplan-Katalog nicht.
  Gemeldet von **Morkhan**.

### Hinzugefügt

- **Ein Rufzeichen im Auftragstitel, wenn die Baupläne an Bedingungen hängen.**
  `[BP 0/19!]` statt `[BP 0/19]`. Bei **332 von 818 Aufträgen** (41 %) fallen
  Baupläne nur in bestimmten Preisstufen oder ab einem Rang — „nur für
  256.500 / 264.000 aUEC", „nur ab Meister-Rang". Das stand zwar im
  Beschreibungstext, aber in der Auftragsliste sah man nur den Zähler, und
  genau danach entscheidet man, ob man annimmt. Gemeldet von **Morkhan**, der
  eine Transportmission mehrfach flog, in der nie einer fallen konnte.

  ⚠️ Warum es nicht sauberer geht: Alle Preisstufen einer Mission teilen sich
  **einen** Beschreibungstext im Spiel. Für die kleine Variante zeigt Star
  Citizen denselben Text wie für die große — unterscheiden lässt sich das nicht.

## v3.0.0-rc78 - 2026-08-28

> **Klicks ins Spiel durchreichen ist keine Einbahnstraße mehr.**

### Hinzugefügt

- **Ein Schloss am Overlay holt dich zurück, wenn Klicks ins Spiel
  durchgereicht werden.** Bisher war das eine Einbahnstraße: Wer die
  Einstellung einschaltete, kam an das Overlay nicht mehr heran — kein Knopf,
  keine Leiste, und die Einstellungen selbst schon gar nicht. Der einzige
  Rückweg war, das Programm ein zweites Mal zu starten. Dafür muss man aus dem
  Spiel heraus — also genau das tun, was die Einstellung vermeiden soll.

  Jetzt liegt oben rechts am Overlay ein kleines Schloss, das als Einziges
  klickbar bleibt. Ein Klick, und das Overlay fängt wieder Klicks ab. Es
  erscheint nur, wenn wirklich durchgereicht wird, und verschwindet von selbst
  — auch wenn du drüben in den Einstellungen umschaltest.

## v3.0.0-rc77 - 2026-08-27

> **„Originaltexte aus dem Spiel" funktioniert jetzt ohne Zusatzprogramm.**

### Behoben

- **Wer die Textquelle „Original" wählte, lief oft gegen eine Wand.** Diese
  Quelle holt die englische `global.ini` aus deiner eigenen `Data.p4k` — ohne
  Download, ohne fremde Übersetzung. CIG komprimiert diese Datei allerdings mit
  **zstd**, und das gebündelte Python konnte das nicht. Übrig blieb die
  Meldung, man möge sich 7-Zip installieren — für ein Werkzeug, das man
  herunterlädt und startet, eine Zumutung.

  Das Programm bringt den Entpacker jetzt selbst mit. Betroffen war vor allem,
  wer **englisch spielt und nur die Angaben am Gegenstand** möchte, ohne
  Übersetzung: Für den war dieser Weg der einzige.

  Falls du bisher 7-Zip nur deswegen installiert hast — du brauchst es nicht
  mehr.

## v3.0.0-rc76 - 2026-08-27

> **Am Traktorstrahl steht jetzt, womit man es zu tun hat — und unter Windows
> gibt es nur noch einen Weg.**

> [!important]
> **Windows: Es gibt nur noch den Installer.** Die einzelne
> `SC-BP-Watcher.exe` hängt ab dieser Fassung nicht mehr am Release.
>
> Der Grund betrifft dich, nicht uns: Ein Update legte die neue Fassung
> **neben** die alte Datei, statt sie zu ersetzen. Wer danach seine gewohnte
> Verknüpfung anklickte, benutzte monatelang unbemerkt die alte Version. Mit
> dem Installer kann das nicht passieren.
>
> **Wenn du bisher die einzelne Datei benutzt hast:** Lade einmal
> `SC-BP-Watcher-Setup.exe`, installiere darüber — dein Bauplan-Bestand bleibt,
> er liegt ohnehin woanders. Die alte Datei kannst du danach löschen.
> Unter Linux ändert sich nichts.

### Behoben

- **Unter Windows gibt es nur noch einen Download: den Installer.** Die
  einzelne `SC-BP-Watcher.exe` entfällt.

  **Was du davon hast:** Du musst nicht mehr überlegen, welche der beiden
  Dateien die richtige ist. Der Watcher steht danach im Startmenü, statt
  irgendwo im Download-Ordner zu liegen. Updates ersetzen wirklich das
  Programm, statt eine zweite Fassung danebenzulegen — der häufigste Grund
  dafür, dass jemand monatelang unbemerkt eine alte Version benutzt. Autostart
  ist ein Häkchen bei der Installation, und über *Apps & Features* wird alles
  wieder sauber los.

  Die einzelne Datei stammte aus der Anfangszeit: Ein unsigniertes Programm
  ohne Installer wirkt harmloser, und es ging darum, überhaupt erst Vertrauen
  zu gewinnen. Das ist erreicht — und zwei Wege nebeneinander heißen doppelt so
  viele Stellen, an denen etwas klemmen kann. Lieber ein Weg, der zuverlässig
  funktioniert.

  Unter Linux ändert sich nichts: dort bleibt es beim AppImage.
- **Wer noch v2.0.0 hat, kommt trotzdem mit.** Deren Update-Weg greift die
  erste Datei auf `.exe` — das ist jetzt der Installer — und startet sie
  anschließend. Er läuft damit von selbst und richtet alles ordentlich ein.
  Der eigene Bauplan-Bestand zieht beim ersten Start automatisch mit um.
- **Ein Update installiert dorthin, wo das Programm liegt** — statt eine zweite
  Fassung daneben anzulegen. v2.0.0 gab es nur als nackte `.exe`, alle ihre
  Nutzer laufen also „portabel", ohne es gewollt zu haben. Ohne diesen Zusatz
  hätte der Installer beim übernächsten Update unter
  `%LOCALAPPDATA%\Programs` installiert und die alte Datei liegen lassen — wer
  sie per Verknüpfung startet, benutzte für immer die alte Fassung.

### Hinzugefügt

- **Angaben am Gegenstand — Klasse, Größe und Gütegrad stehen jetzt am Namen.**
  Wer im Spiel etwas mit dem Traktorstrahl anvisiert, sah bisher nur
  „Glacier". Jetzt steht dort **„Glacier (Mil/1/A)"** — militärisch, Größe 1,
  Gütegrad A. Bei Raketen zählt etwas anderes, deshalb steht dort der Suchkopf:
  **„'Arrow' I Missile (IR1)"** für Infrarot, `EM` für elektromagnetisch, `CS`
  für Querschnitt. Im Gefecht klappt niemand eine Beschreibung auf.

  **856 Gegenstände** bekommen so eine Angabe: 450 mit Klasse, Größe und Güte,
  344 Waffen mit ihrer Klasse (ballistisch, Laser, Plasma …) und 62 Raketen.

  Die Angaben stammen aus der Textdatei des Spiels **selbst** — sie stehen dort
  längst, nur in der Beschreibung, die man erst aufklappen muss. Das Werkzeug
  schreibt sie dorthin um, wo man sie im Gefecht auch sieht.

  Vorgeschlagen von **Morkhan**.

  Abschaltbar unter *Texte im Spiel → Angaben am Gegenstand*. Wer sie wieder
  loswerden will, nimmt „Wieder entfernen" — die ursprünglichen Namen kommen
  auf das Zeichen genau zurück.

## v3.0.0-rc75 - 2026-08-27

> **Der Startverlauf steht wieder im Bericht.**

### Behoben

- **Der Startverlauf wurde von der Bedienung aus dem Bericht gedrängt.** rc74
  schrieb Startschritte und Seitenwechsel in einen Topf, und der Bericht zeigt
  nur die letzten zwölf Zeilen — fünf Klicks genügten, und der komplette Start
  war nicht mehr zu sehen. Ausgerechnet der Teil, für den die Spur gebaut wurde.
  Beides steht jetzt in **zwei getrennten Abschnitten**, jeder für sich
  gedeckelt; auch beim Kürzen der Datei bleibt der Startverlauf stehen.
  Gefunden im ersten rc74-Bericht, eine Viertelstunde nach der Veröffentlichung.
- **Die Diagnose-Seite stand als letzte Zeile in ihrem eigenen Bericht.** Der
  Bericht entsteht, während die Seite gebaut wird — dadurch endete jede Spur mit
  „Seite diagnose: bauen beginnt" und sah aus, als wäre genau dort Schluss
  gewesen. Diese Zeilen bleiben jetzt draußen.

## v3.0.0-rc74 - 2026-08-27

> **Ein Absturz hinterlässt jetzt eine Spur.**

### Hinzugefügt

- **Harte Abbrüche werden festgehalten.** Bisher fing das Programm nur
  Python-Fehler ab. Ein Absturz, der den Prozess mitten im Befehl beendet
  (etwa aus der Tk-Bibliothek heraus), hinterließ **nichts**: keinen Eintrag,
  keine Meldung, nichts zum Mitschicken. Ab jetzt schreibt ein Fänger den
  Aufrufweg aller Fäden in eine Datei, und der nächste Diagnose-Bericht zeigt
  ihn unter „Harter Abbruch beim vorigen Lauf".
- **Die Spur führt jetzt auch über die Bedienung.** Sie hörte nach dem letzten
  Startschritt auf — welche Seite jemand geöffnet hat, stand nirgends. Jetzt
  schreibt jeder Seitenwechsel zwei Zeilen mit. Fehlt die zweite, hat es beim
  Bauen genau dieser Seite geknallt. Damit die Datei nicht wächst, wird sie
  gedeckelt.

### Hinweise

- **Der von Bomb20 gemeldete Absturz beim Öffnen von „Was ist neu" ist damit
  nicht behoben, sondern messbar.** Er ließ sich hier nicht nachstellen, und
  sein Bericht konnte ihn gar nicht zeigen — genau diese Lücke schließt rc74.
  Tritt er erneut auf, steht er im nächsten Bericht.

### Dank

- **Bomb20** (pr0) — für die Meldung, die sich am Ende als etwas
  Größeres entpuppte als ein einzelner Absturz: Das Werkzeug war an dieser
  Stelle blind. Und dafür, dass er sie geschickt hat, obwohl sie nach einem
  Fehlalarm aussah.
- **Haldjas** (pr0) — für den Gegentest unter Windows: Update
  von rc71 auf rc73 und die Oberfläche seit rc61, beides ohne Befund.

## v3.0.0-rc73 - 2026-08-27

> **Die Danke-Seite sagt jetzt, was heute wirklich passiert ist.**

### Geändert

- **Die Seite „Danke & Lizenzen" im Programm nennt Bomb20s heutige Funde.** Sie
  stand noch auf seinem Beitrag vom 25.08., während er an diesem Vormittag drei
  Fehler freigelegt hat, die am Ausliefertag **jeden** Nutzer getroffen hätten:
  der Startknopf für Star Citizen, der abgebrochene Download und der Neustart,
  der nie kam.
  - Der Dank stand ordentlich in beiden CHANGELOGs — nur sieht die im Programm
    niemand. **Wer im Programm nicht auftaucht, dem wurde nicht gedankt.** Die
    Release-Checkliste führt diese dritte Stelle jetzt ausdrücklich auf.

### Bestätigt

- **Der Neustart nach dem Update funktioniert** — nachgewiesen auf einem zweiten
  Rechner (CachyOS), von rc71 auf rc72, ohne einen einzigen Eintrag im
  Fehlerprotokoll. Damit hängt es an keiner Eigenheit einer einzelnen
  Installation.

### Dank

- **Bomb20** (pr0) — für einen Vormittag, an dem er dreimal einen Bericht
  geschickt hat, obwohl er eigentlich arbeiten musste, und für die Geduld, als
  seine Meldungen zunächst nach Bedienfehler aussahen. Sie waren es nie.


## v3.0.0-rc72 - 2026-08-27

> **Die Update-Seite sagt jetzt die Wahrheit** — sie sieht von allein nach, und
> der Weg zur stabilen Version ist keine Sackgasse mehr.

### Behoben

- **Die Seite zeigte eine veraltete Versionsnummer, solange sie offen blieb.**
  Nachgefragt wurde **einmal je Seitenaufbau**. Wer die Seite offen hatte,
  während draußen eine neue Version erschien, sah weiter die alte Nummer auf dem
  Knopf — und hielt sich für aktuell. Gemeldet von **Bomb20** (pr0): „ich
  krieg noch 67 angezeigt", während rc68 seit Minuten veröffentlicht war.
  Nachgesehen wird jetzt alle fünf Minuten, solange die Seite offen ist.
  - Fünf Minuten sind der Kompromiss: oft genug, dass niemand eine Version
    verpasst, und selten genug für GitHubs Grenze von 60 Abfragen pro Stunde.
- **Der Kasten „Stabile Version" war eine Sackgasse.** Statt eines Knopfes stand
  dort „Erst oben auf ‚Jetzt nachsehen' drücken" — wer die stabile Version
  wollte, sah keinen Weg, sondern eine Hausaufgabe.
  - **Der Grund war eine zu kleine Abfrage:** Geholt wurden die letzten **20**
    Freigaben, und darunter war bei inzwischen 83 Veröffentlichungen **keine
    einzige stabile** mehr — nur Testversionen. Jetzt werden 100 geholt (das
    Höchste, was GitHub in einer Abfrage hergibt), und es bleibt bei **einer**
    Anfrage: Die Stundengrenze zählt Anfragen, nicht Einträge.
  - Gemessen: 20 Freigaben → 0 stabile, 100 Freigaben → 3.

### Dank

- **Bomb20** (pr0) — für „ich krieg noch 67 angezeigt". Das klang nach
  einer Kleinigkeit und war der Hinweis auf zwei Fehler auf einmal.


## v3.0.0-rc71 - 2026-08-27

> **Der Neustart nach dem Update funktioniert** — die Ursache war eine ganz
> andere, als alle dachten.

### Behoben

- **Nach dem Update ging der Watcher aus und kam nicht wieder.** Gemeldet von
  **Bomb20** (pr0) am Morgen, hier den ganzen Vormittag über
  reproduziert. Drei Anläufe (rc67, rc68, rc70) haben es nicht gelöst, weil sie
  von einem Absturz der neuen Version ausgingen.
  - **Es war kein Absturz.** Die neue Version startet, sieht den
    Einzelinstanz-Wächter noch belegt, hält sich für die **zweite** Instanz und
    beendet sich planmäßig — mit Rückgabewert 0. Ein sauber beendeter Prozess
    sieht im Nachhinein genauso aus wie ein abgestürzter, bis jemand den
    Rückgabewert liest.
  - **Warum der Port belegt blieb:** Vor dem Neustart wird der Wächter mit
    `close()` geschlossen. Das weckt aber den Faden nicht, der in `accept()`
    wartet — der bleibt hängen, der Deskriptor bleibt gültig, der Port belegt.
    `shutdown()` bricht das wartende `accept()` ab; erst danach gibt `close()`
    den Port wirklich frei.
  - Belegt statt vermutet: Die Probe scheiterte vorher mit `Address already in
    use` und läuft jetzt durch. Selbsttest-Abschnitt 24 hält das fest.

### Dank

- **Bomb20** (pr0) — für die erste Meldung und dafür, nicht lockergelassen
  zu haben, als es nach einem Bedienfehler aussah. Er lag richtig, wir nicht.


## v3.0.0-rc70 - 2026-08-27

> **Wenn der Neustart scheitert, steht künftig im Bericht, warum.**

### Behoben

- **`'Overlay' object has no attribute '_dx'` beim Ziehen des Overlays.** Tk
  liefert eine Mausbewegung nicht immer nach einem Klick auf dasselbe Fenster:
  Wer den Knopf außerhalb drückt und ins Overlay zieht, löst nur die Bewegung
  aus — und den Startpunkt gab es dann nicht. Das Ziehen tat einmal nichts, der
  Fehler landete lautlos im Protokoll. Gemeldet von **Bomb20** (pr0, am
  25.08.2026 auf rc18) und erneut am 27.08.2026 auf rc69 — dazwischen nie
  behoben, weil er nichts kaputt macht, was man sieht.

### Geändert

- **Ein gescheiterter Neustart hinterlässt jetzt eine Spur.** Die
  Fehlerausgabe der frisch gestarteten Version lief bisher nach `/dev/null` —
  deshalb war „geht aus, kommt nicht wieder" nicht aufzuklären: Im
  Diagnosebericht stand dazu **gar nichts**. Sie wird jetzt aufgefangen, und
  kommt die neue Version nicht hoch, hängt ihr letztes Wort im Fehlerprotokoll
  und damit im Bericht.
  - Das ist keine Reparatur, sondern eine Messung. Nach zwei Anläufen, die den
    Neustart nicht gelöst haben, wird nicht ein drittes Mal
    geraten.

### Dank

- **Bomb20** (pr0) — für den Ziehen-Fehler, der zwei Tage lang in
  Berichten stand, ohne dass ihn jemand ernst genommen hat.


## v3.0.0-rc69 - 2026-08-27

> **Das Update wurde bei manchen gar nicht erst heruntergeladen** — schuld war
> die Fortschrittsanzeige.

### Behoben

- **Klick auf „Version holen", und es passierte nichts.** Kein Fortschritt, kein
  Neustart, keine Meldung — nach einem Neustart lief weiter die alte Version.
  Gemeldet von **Bomb20** (pr0): „ich habe auf get 68 geklickt, aber da
  kam nix mit restart oder install."
  - **Die Ursache war die Anzeige, nicht der Download.** Heruntergeladen wird in
    einem eigenen Faden, der den Fortschritt ans Fenster meldet. Dieser Aufruf
    kann werfen (`RuntimeError: main thread is not in main loop`) — und die
    Ausnahme riss den **ganzen Faden** mit, gleich beim ersten Prozentschritt. In
    Bomb20s Bericht stand der Fehler dreimal, einmal pro Klick.
  - Zeichnen ist Beiwerk, das Herunterladen ist der Zweck. Jede Anzeige im
    Update-Faden läuft jetzt gekapselt: Geht sie schief, wird das vermerkt und
    der Vorgang läuft weiter.
- **„Auf Aktualität prüfen" gab fälschlich Entwarnung.** Bomb20 bekam „du hast
  die neueste rc67" gemeldet, während rc68 seit zwei Minuten veröffentlicht war.
  GitHub erlaubt anonym **60 Abfragen pro Stunde und Adresse**; wer an einem
  Vormittag viel klickt, läuft dagegen. Der Abruf scheiterte — und wurde still
  verschluckt, sodass mit dem alten Stand weitergerechnet wurde.
  - „Nichts Neues" und „konnte nicht nachsehen" sind das Gegenteil voneinander
    und werden jetzt auseinandergehalten. Bei erreichter Stundengrenze steht da,
    was los ist und dass es in einer Stunde wieder geht.
  - **Ein Prüfknopf, der fälschlich Entwarnung gibt, ist schlimmer als keiner.**

### Dank

- **Bomb20** (pr0) — für den dritten Diagnosebericht an einem Vormittag,
  genau im richtigen Moment abgeschickt. Ohne ihn wäre „da kam nix" nicht von
  „Download klemmt" zu unterscheiden gewesen; mit ihm stand die Ursache in einer
  Zeile da.


## v3.0.0-rc68 - 2026-08-27

> **Der Update-Knopf steht da, wo man ihn sucht** — und „Fassung" heißt jetzt
> überall „Version".

### Geändert

- **Der Knopf „Jetzt die neueste Version holen" steht ganz oben**, direkt unter
  der Versionskarte. Vorher kam er erst nach der Knopfreihe und dem
  Tagesschalter und lag bei der Mindestgröße des Fensters **unterhalb der
  Kante** — wer ihn nicht findet, updatet nicht.
  - Das Fenster größer zu machen wäre die falsche Antwort gewesen: Auf einem
    1366×768-Laptop passt es dann gar nicht mehr. Der wichtigste Knopf gehört
    nach oben, nicht das Fenster in die Höhe.
- **Auch die beiden Kanal-Kästen sind bei der Mindestgröße vollständig
  sichtbar** — in ihnen sitzt der Knopf, mit dem man gezielt die stabile Version
  holt. Der Tagesschalter steht dafür jetzt darunter; er ist eine
  Nebeneinstellung, die Kästen sind der Zweck der Seite.
- **„Nur fertige Fassungen" heißt jetzt „Stabile Version".** „Fertig" klingt nach
  abgeschlossen — das Werkzeug wird laufend weiterentwickelt.
- **„Fassung" heißt überall „Version".** Ein sperriges Wort, das sonst niemand
  benutzt; in der Oberfläche, in der Anleitung und in den Kommentaren steht jetzt
  durchgehend „Version". Einzige Ausnahme ist die **Sprachfassung** — damit ist
  die Übersetzung gemeint, nicht die Programmversion.
- **„rcXX ist schon da" heißt jetzt „rcXX ist schon installiert"** — klarer, und
  im Englischen stand es längst so.

### Dank



## v3.0.0-rc67 - 2026-08-27

> **Der Neustart nach dem Update funktioniert unter Linux** — und kann nicht mehr
> stumm scheitern.

### Behoben

- **Nach dem Update ging der Watcher aus und kam nicht wieder.** Er lud die neue
  Version, spielte sie ein, schloss sich — und blieb zu. Gemeldet von **Bomb20**
  (pr0) mit dem entscheidenden Satz „es geht dann aus aber startet nicht",
  am selben Tag auf einem zweiten Rechner reproduziert.
  - **Die Ursache:** Beim Start der neuen Version wurden nur `APPIMAGE`, `APPDIR`,
    `OWD` und `ARGV0` aus der Umgebung entfernt — `LD_LIBRARY_PATH`, `PYTHONHOME`
    und `PYTHONPATH` blieben stehen. Die zeigen im AppImage in den **entpackten
    Mount der alten Version**. Zwei Sekunden später beendet sich die alte, ihr
    Mount verschwindet, und die neue sucht ihre Bibliotheken in einem Verzeichnis,
    das es nicht mehr gibt. Sie stirbt, bevor ein Fenster erscheint.
  - Die passende Wäsche gab es längst (`saubere_umgebung`), nur führte der
    Neustart eine eigene, unvollständige Version davon mit. Beide liegen jetzt in
    `scbp/pfade.py` — **eine** Wäsche, benutzt von allen.
- **Und er kann nicht mehr stumm scheitern.** Die alte Version tritt erst ab,
  wenn die neue die ersten Sekunden überlebt hat. Stirbt sie, bleibt der Watcher
  offen und sagt es: „Die neue Version ist nicht hochgekommen." Vorher schloss
  sich die alte pflichtschuldig, während die neue schon tot war — und der Rechner
  stand ohne Watcher da, ohne ein Wort dazu.
  - Dahinter derselbe Merksatz wie beim Startknopf in rc65: **Ein Programm zu
    starten heißt nicht, dass es läuft.** `Popen` meldet Erfolg, sobald der
    Prozess angelegt ist.

### Dank

- **Bomb20** (pr0) — fürs Dranbleiben. Seine nüchterne Beschreibung „es
  geht dann aus aber startet nicht" hat den Fehler festgenagelt, nachdem er
  zunächst für einen Bedienfehler gehalten wurde. Er lag richtig, wir nicht.

## v3.0.0-rc66 - 2026-08-27

> **Die Ausgabe-Dateien halten sich von allein aktuell** — und die Dateiauswahl
> sieht endlich nach dem System aus, auf dem sie läuft.

### Hinzugefügt

- **Die Ablage wird bei jedem neuen Bauplan mitgeschrieben.** Bisher entstanden
  die drei Ausgabe-Dateien (KRT Profit Basetool, scmdb.net, Vollsicherung) nur
  auf Knopfdruck — wer einmal geklickt hatte, hielt sie für aktuell, dabei
  standen sie für immer auf dem Stand jenes Klicks. Jetzt hängt das Schreiben am
  Bestand selbst: Jeder Fund im Spiel, jede Nachlese beim Start, jede Bestätigung
  durch das Zusatzprogramm und jeder Import ziehen die Dateien mit.
  - **Feste Dateinamen in der Ablage.** Mit Datum im Namen wären dort täglich
    drei neue Dateien entstanden, und niemand wüsste, welche die aktuelle ist.
    Der Speichern-Dialog schlägt weiterhin einen Namen mit Datum vor — wer von
    Hand speichert, hält bewusst einen Stand fest.
  - **Früher abgelegte Dateien mit Datum wandern nach `Ältere/`** — verschoben,
    nicht gelöscht. Was sonst noch im Ordner liegt, bleibt unangetastet.
- **Ein Speichern-Knopf je Version**, direkt an der Version, statt eines
  gemeinsamen Knopfes weiter unten.

### Behoben

- **„Einzeln speichern …" speicherte immer die Basetool-Version.** Die Version
  war im Code fest verdrahtet; scmdb und die Vollsicherung waren über den Dialog
  überhaupt nicht erreichbar.
- **Die Dateiauswahl unter Linux war der alte Tk-Kasten** — eine Spaltenliste mit
  jedem versteckten Ordner, kein Sortieren, keine Vorschau. Jetzt öffnet sich der
  Dialog des Schreibtischs (`kdialog` unter KDE, sonst `zenity`), überall dort,
  wo eine Datei oder ein Ordner gewählt wird: Bestand einlesen, Bestand
  speichern, Spielordner, Ordner des Zusatzprogramms, eigener Ordner und der
  Einrichtungs-Assistent. Fehlt beides, bleibt der Tk-Dialog als Rückfall —
  **nichts hängt davon ab.** Unter Windows und macOS ändert sich nichts, dort
  reicht Tk schon den echten Systemdialog durch.
  - Für Ordner gab es diesen Weg längst; für Dateien nicht. Beides steht jetzt
    an einer Stelle (`scbp/dateiwahl.py`) statt an dreien.


### Dank


## v3.0.0-rc65 - 2026-08-27

> **Der Startknopf rief unter Linux das falsche Programm auf.**

### Behoben

- **Der Knopf „Star Citizen starten" startete unter Linux nichts.** Er meldete
  „Star Citizen wird gestartet …" und danach geschah nichts — ohne jede
  Fehlermeldung. Aufgerufen wurde der `lug-helper`, und der **kann das Spiel gar
  nicht starten**: Er verwaltet Wine-Präfix, Runner und DXVK; eine Startoption
  hat er nicht. Der Watcher nimmt jetzt das Startskript `sc-launch.sh`, das der
  Helper beim Einrichten im Präfix anlegt, und findet es über den Spielordner
  (eine Ebene über `drive_c`) — unabhängig davon, wohin jemand installiert hat.
  Gemeldet von **Bomb20** (pr0).
  - Kein Rückfall mehr auf den `lug-helper`: Er würde gefunden, der Knopf
    erschiene, und er täte wieder nichts. Wer über Lutris oder Heroic spielt,
    trägt seinen Startbefehl weiterhin in der Einstellung `spielstarter` ein.


### Dank

- **Bomb20** (pr0) — für die Meldung, dass Star Citizen sich nicht aus dem
  Werkzeug starten lässt, und für die Geduld mit zwei Diagnoseberichten an einem
  Vormittag. Ohne den zweiten wäre nicht herausgekommen, dass der `lug-helper`
  das Spiel überhaupt nicht starten kann.

## v3.0.0-rc64 - 2026-08-27

> **Der Neuaufbau frisst die Meldung** — dreimal dieselbe Falle, an drei
> verschiedenen Stellen.

### Behoben

- **„Auf Aktualität prüfen" meldete weiterhin kein Ergebnis.** Der Fehler aus
  rc63 war weg, die Antwort kam trotzdem nicht: Der Knopf blieb bei „Suche nach
  einer neuen Version …" stehen. `neu_aufbauen()` zerstört **alle** Kinder des
  Fensters — auch die Fußzeile, in der die Meldung steht. Sie wurde gesetzt und
  Millisekunden später mitzerstört. Jetzt wird erst aufgebaut, dann gemeldet.

- **Dieselbe Falle nach dem Update unter Linux.** „Fertig — jetzt neu starten"
  wurde bei `after(0)` gesagt und bei `after(50)` weggeräumt. Reihenfolge
  getauscht.

- **Bei „sehr groß" fehlte die halbe linke Leiste.** „Star Citizen starten",
  „Kaffee spendieren" und „Discord" fielen unten aus dem Fenster — sie werden
  von unten gepackt, und was zwischen Reitern und Fußzeile nicht hineinpasst,
  fällt heraus. Die Mindestgröße des Fensters hängt an der Höhe der
  Seitenleiste, und die hängt an der Schrift. Gerechnet hat das Programm das
  immer richtig, nur lief die Rechnung nie nach einem Schrift- oder
  Sprachwechsel — jetzt gehört sie zum Neuaufbau. Der Gedanke dahinter: Wer
  schlecht sieht und die Schrift größer stellt, braucht auch ein Fenster, das
  im Verhältnis mitwächst.

- **Die beiden Kästen unter „Wovon willst du Bescheid bekommen?" waren
  ungleich groß.** `pack(expand=True)` verteilt nur den **Überschuss**
  gleichmäßig — wer mehr Text hat, bleibt breiter. Sie liegen jetzt in einem
  `grid` mit `uniform`, der einzigen Zusage in Tk, die zwei Spalten wirklich
  gleich breit macht; gemessen 545 px zu 545 px, gleiche Höhe.

- **Bei „sehr groß" waren die Knöpfe abgeschnitten.** Ein benanntes Tk-Font
  wirkt sofort auf jeden Text — aber die gezeichneten Rundknöpfe legen ihre
  Leinwand beim Bauen **einmal** auf die gemessene Textbreite fest. Nachgemessen
  an der Overlay-Wahl: Kasten 177 px, Text 206 px, **29 px fehlten**. Das
  Umstellen der Schriftgröße baut die Oberfläche jetzt neu auf — wie der
  Sprachwechsel es längst tut —, damit jede Leinwand neu misst.

### Hinweise

- **Selbsttest-Abschnitt 21.** Prüft beides zusammen: dass ein fertiger
  Rundknopf tatsächlich nicht von allein wächst (sonst liefe die zweite Prüfung
  ins Leere), und dass der Schriftwechsel neu aufbaut **und danach** meldet.

## v3.0.0-rc63 - 2026-08-27

> **„Auf Aktualität prüfen" prüft wieder** — und der Hinweis vor dem Update
> kommt endlich an.

### Behoben

- **„Auf Aktualität prüfen" antwortete mit `name 'datei' is not defined`.**
  Im Knopf stand nicht das Nachsehen, sondern der **Holen**-Ablauf: herunter-
  laden, einspielen, abtreten — mit zwei Variablen, die es in dieser Funktion
  nie gab. Egal ob eine neue Version da war oder nicht, unten stand „Das hat
  nicht geklappt". Jetzt meldet der Knopf wieder, was er findet: die gefundene
  Version — oder **„Du hast die neueste Version."** Diesen Satz gab es die
  ganze Zeit, ihn zeigte nur niemand.

- **Der Hinweis vor dem Update kam bei keinem einzigen Update.** Seit rc52 soll
  der Watcher ansagen, dass er sich gleich schließt, das Setup läuft und danach
  ein Doppelklick nötig ist — ein Programm, das wortlos verschwindet, sieht aus
  wie ein Absturz. Der Dialog saß aber in **derselben toten Funktion** und ist
  deshalb nie erschienen. Er steht jetzt im echten Update, vor dem Einspielen,
  und das Setup wartet, bis er gelesen ist. Bestätigt beim Update
  auf rc62: Es kam kein Fenster.

- **Der Ablage-Ordner ging nach dem Export nie auf.** `os.startfile()` im
  Bestandsfenster griff auf ein `os`, das dort nie importiert war; der Fehler
  fiel still in ein `except Exception`. Beim Ordner-Umzug stand `t(...)` statt
  `sprache.t(...)` — dort blieb die Erfolgsmeldung weg. Beide gefunden von der
  neuen Prüfung unten, nicht von Hand.

### Hinweise

- **Der Selbsttest sucht jetzt Namen, die es nicht gibt** (Abschnitt 20, über
  `pyflakes`). Genau diese Fehlerklasse fliegt sonst erst beim **Klicken** auf:
  Python prüft Namen erst beim Ausführen, und wenn der Rückruf in einem
  `except` endet, sieht es niemand. Die Prüfung fand auf Anhieb drei Fälle. Sie
  läuft im Bau-Ablauf vor jedem Release mit; fehlt `pyflakes` auf einem
  Entwicklungsrechner, wird sie übersprungen statt zu scheitern.

### Geändert

- **Das ⓘ am rechten Rand der Bauplan-Liste ist größer** — es öffnet den
  Herkunftskasten und war in reiner Zeilengröße kaum als Schaltfläche zu
  erkennen. Neuer Größensatz `ANTIPPBAR`, eine Stufe über den übrigen
  Zeilenzeichen: 16 px statt 14 bei „normal", 22 statt 18 bei „sehr groß". Die
  Statuspunkte im Overlay bleiben unverändert — die will niemand anklicken.

## v3.0.0-rc62 - 2026-08-27

> **Der Patch-Filter zeigt wieder, was der Patch gebracht hat.**

### Behoben

- **Der Patch-Filter fand nichts, „neu im Spiel" blieb leer.** Wer den Watcher
  schon vor rc55 benutzt hat, sitzt auf einem Katalog ohne Herkunftsstempel —
  gestempelt wurde bisher nur beim Neubau, und neu gebaut wird nur bei einer
  neuen Spielversion. Das Auswahlfeld zeigte deshalb „4.10.0 (21)" (es liest die
  Historie direkt), die Liste darunter aber „Nichts gefunden". Die Stempel werden
  jetzt beim Start nachgetragen, ohne Neubau und ohne Netz.
- **Der nächste Patch wäre stumm geblieben.** Die Vergleichsgrundlage
  (`bauplaene-gesehen.json`) kam ebenfalls erst mit rc55. Fehlte sie, griff die
  Regel „erster Katalogbau überhaupt — nichts ist neu", und der nächste Patch
  hätte **keinen einzigen** Zugang gemeldet. Fehlt die Datei, gilt jetzt der
  vorhandene Katalog als Grundlage: Was darin steht, war vorher im Spiel.

### Hinweise

- **Der Selbsttest prüft diesen Fall jetzt selbst** (Abschnitt 19, elf neue
  Prüfungen). Er hat sich sofort gelohnt: Das Nachziehen stand zuerst *hinter*
  der Netzsperre `SC_BP_NO_NET` — wer ohne Netz startet, hätte nie einen Stempel
  bekommen, obwohl Historie und Katalog beide auf der Platte liegen.

## v3.0.0-rc61 - 2026-08-27

> **Die Meldung im Discord sagt jetzt, worum es geht.**

### Hinzugefügt

- **Die Release-Meldung im Discord ist jetzt eine lesbare Karte.** Statt
  `[Repo] New release published: v3.0.0-rc60` steht dort der Changelog-Abschnitt
  **dieser** Version — derselbe Text wie im Werkzeug unter „Was ist neu".
  Testfassungen in Gold mit dem Hinweis „weniger lange erprobt", fertige in
  Xharig-Grün, dazu das Programmsymbol — nach dem Vergleich mit dem
  StarStrings-Kanal. Ohne hinterlegten Schlüssel passiert nichts und der
  Bau bleibt grün — eine Chat-Meldung darf keine fertige Veröffentlichung rot
  färben.

## v3.0.0-rc60 - 2026-08-27

> **Was der Diagnosebericht verriet.** Ein unsichtbares Kreuz, acht Fehler je
> Seitenwechsel — und eine neue Prüfung, die beides künftig vorher findet.

### Behoben

- **Acht Fehler im Protokoll bei jedem Seitenwechsel.** `invalid command name
  …!label` — Rückrufe, die den Zeilenumbruch nachziehen, kamen dran, wenn ihr
  Label längst zerstört war. Sichtbar war davon nichts: Der Haken in `fehler.py`
  fing sie ab, sie füllten nur den Bericht und verdeckten damit, was wirklich
  wichtig gewesen wäre. Dieselbe Falle steckte in der Knopfreihe und im
  Eingabefeld mit gezeichnetem Rahmen; alle drei prüfen jetzt vorher, ob es ihr
  Widget noch gibt. Nachgemessen: 39 Seitenwechsel, **0** Fehler.

- **Das Kreuz zum Schließen des Herkunftskastens war unsichtbar.** In der
  Bauplan-Liste blieb dort eine leere Lücke: Das Symbol `schliessen` gab es nur
  in Knopfgröße, gebraucht wurde es in Zeilengröße. `zeichen.bild()` gibt bei
  einer fehlenden Datei still `None` zurück — mit Absicht, damit ein fehlendes
  Symbol das Programm nicht anhält, wodurch der Fehler aber unsichtbar blieb.
  `tools/oberflaeche_pruefen.py` prüft das ab sofort mit.

## v3.0.0-rc59 - 2026-08-27

> **Die Anleitung stimmt wieder.** Alle Bildschirmfotos neu, je Sprache ein
> eigener Satz, und alle Symbole darin stammen aus dem Satz des Programms.

### Hinzugefügt

- **Die farbigen Punkte standen im Fließtext noch als Emoji.** Die
  Zeichen-Erklärung zeigte längst die echten Bilder, die Beschreibung darunter
  aber weiter `🟢 🟡 🔵 ⭐` — zwei verschiedene Darstellungen desselben Zeichens
  auf einer Seite.

- **Auch die englische Anleitung zeigt jetzt die englische Oberfläche.** Sie
  führte bis hierher deutsche Bildschirmfotos vor — bei elf Bildern und einem
  Werkzeug, dessen Nutzer unter Linux überwiegend den englischen Client fahren,
  keine Kleinigkeit. `tools/sprachen_pruefen.py` achtet ab sofort darauf: Er
  zählte nur Abschnitte und hat Bilder nie angesehen.

- **Alle Bilder in der Anleitung sind neu.** Die alten stammten aus
  v3.0.0-rc11 und zeigten nicht nur die abgelösten Symbole, sondern auch einen
  Stand ohne Serverstatus und ohne Patch-Filter. Dazu zwei Seiten, die noch nie
  eins hatten: **Serverstatus** und **Danke & Lizenzen**.

- **Die Merkmalstabelle in der Anleitung zeigte Emoji statt der echten Symbole.**
  `⚡ 📋 🧭 ⭐ 🔔 …` haben mit dem Symbolsatz des Programms nichts zu tun und sehen
  auf jedem System anders aus. Alle sechzehn stammen jetzt aus demselben Satz wie
  die Oberfläche.

- **Ein Bildschirmfoto zeigte den Heimatpfad des Autors.** `screenshot-pfade.png`
  lag seit v3.0.0-rc11 im Repo und führte dreimal `/home/<benutzer>/` vor —
  genau das, was der Fehlerbericht mit `pfade.kuerzen()` sonst herausnimmt.
  Entfernt; die Ordner-Seite bekommt kein Bild mehr, weil dort zwangsläufig
  Pfade stehen. An ihrer Stelle steht jetzt der Serverstatus, der nie eins
  hatte.

### Behoben

- **Die Filterknöpfe auf „Was ist neu" blieben auf Englisch deutsch.** „Alles /
  Neu / Verbessert / Behoben" standen fest im Code statt in `sprache.py` — direkt
  neben einem sauber übersetzten Änderungstext. Aufgefallen auf einem
  Bildschirmfoto der englischen Oberfläche.

## v3.0.0-rc58 - 2026-08-27

> **Wem was gehört — an einer Stelle.** Neuer Reiter „Danke & Lizenzen", der
> die Lizenzen und die Beteiligten zusammenführt. Dazu Namen und Symbole, die
> endlich zu dem passen, was sie tun.

### Hinzugefügt

- **Der Reiter „Auftragstexte" heißt jetzt „Texte im Spiel".** Der alte Name
  sagte nicht, **wo** diese Texte auftauchen. „Ingame-Texte" stand kurz zur Wahl
  und ist unter Spielern gängig — dagegen sprach, dass jeder andere Reiter der
  Leiste deutsch ist und ein einzelner Anglizismus dazwischen auffällt.
- **Auf „Update & Über" steht das Programmsymbol neben der Version.** Die Seite
  hatte gar kein Bild mehr, seit der Autor-Block auf „Danke & Lizenzen" gewandert
  ist.

- **Die Anleitung zeigte Zeichen, die es im Werkzeug nicht mehr gibt.** Die
  Knopf-Legende in beiden READMEs führte `☰`, `ⓘ`, `⟳`, `⏻` und `🗑` auf — zwei
  davon sind längst entfernt, die anderen sehen anders aus. Sie zeigt jetzt die
  **echten Bilddateien** aus `assets/symbole/`; damit kann sie nicht mehr
  veralten, weil sich mit einem getauschten Symbol das Bild in der Anleitung von
  selbst mitändert. Dasselbe für die Zeichen-Erklärung der Meldungen.
- **„Wer das gebaut hat" stand plötzlich zweimal.** Der Block mit Autor,
  scmdb und StarStrings lag auf „Update & Über" — und die
  neue Seite „Danke & Lizenzen" nannte dieselben Projekte noch einmal. Er liegt
  jetzt nur noch auf „Danke & Lizenzen", und zwar mit dem Autor **ganz oben**:
  Eine Seite, die fremde Arbeit aufzählt, muss die eigene zuerst nennen.

- **Der Spenden-Link war auf GitHub nirgends zu sehen.** Der Knopf „Kaffee
  spendieren" gibt es im Werkzeug seit Langem — auf der Projektseite selbst
  fehlte er aber komplett: kein Sponsor-Knopf, keine Erwähnung in der Anleitung.
  Wer das Werkzeug noch nicht installiert hatte, konnte ihn also gar nicht
  finden. Jetzt gibt es beides.

- **Neuer Reiter „Danke & Lizenzen"** unter *Info*. Bis hierher stand im ganzen
  Programm **keine einzige Lizenzangabe** — weder die eigene (GPL-3.0) noch die
  der mitgelieferten Symbole, und fremde Projekte wurden nur nebenbei genannt,
  dort wo sie gerade gebraucht wurden. Jetzt steht an einer Stelle, wem was
  gehört: das Programm selbst, die Symbole von Lucide, die Daten von scmdb,
  StarStrings — jeweils mit Lizenz und anklickbarem
  Verweis. Dazu der Dank an die, aus deren Rückmeldung etwas geworden ist.

## v3.0.0-rc57 - 2026-08-27

> **Ein Symbolsatz statt vierzehn Schriftzeichen.** Die Zeichen der Melde-Leiste
> waren unterschiedlich groß, im Stil gemischt und sahen auf jedem Betriebssystem
> anders aus. Ersetzt durch fertige Bilder aus einem einzigen, einheitlich
> gezeichneten Satz.

### Geändert

- **Alle Symbole sind jetzt gleich groß — und stammen aus einem Satz.** Die
  Zeichen in der Melde-Leiste waren unterschiedlich groß, die Glocke war die
  größte. Dahinter steckten drei Ursachen mit demselben Kern: *Die Schrift
  entschied, nicht das Programm.* Ein Schriftzeichen füllt seine Box nur zu
  50–70 % aus, und jedes anders; `🗑` und `▶` sind gefüllte Flächen, `⚙ ⟳ ✕`
  dünne Striche; und jedes Betriebssystem greift zu einer anderen Ersatzschrift.
  Ersetzt durch fertige Bilder aus dem **Lucide**-Satz — alle auf einem
  24×24-Raster mit gleicher Strichstärke gezeichnet.
- **Auf Windows, Linux und Mac sieht die Oberfläche jetzt gleich aus.** Das war
  vorher nicht so: Windows nahm `Segoe UI Symbol`, die anderen Systeme etwas
  anderes. Wer auf einem Mac entwickelt, sah damit andere Zeichen als die
  Nutzer unter Windows.
- **Die farbigen Punkte vor den Bauplänen sind keine Emoji mehr.** `🟢 🟡 🔵 ⭐`
  liegen außerhalb der Grundebene; Windows malte sie über die Farb-Emoji-Schrift
  als bunte Klötzchen, die die eingestellte Farbe **ignorierten** — ausgerechnet
  an der Stelle, die man am häufigsten sieht.
- **Star Citizen starten heißt jetzt Rakete statt Abspielpfeil.** Ein `▶` heißt
  überall „Video ab", nicht „Programm starten".
- **Meldungen wegräumen heißt jetzt Radiergummi statt Mülleimer.** Der Knopf
  löscht nichts — er räumt nur die Anzeige auf, die Baupläne bleiben. Ein
  Mülleimer verspricht Vernichtung und schreckt vom Klicken ab.
- **„Einrichtung" heißt jetzt „Einrichtung starten".** Ein Verb sagt, dass etwas
  losgeht; das Wort allein klang nach einem Ort zum Nachschlagen.
- Die Höhe der Melde-Leiste wächst jetzt mit der eingestellten Schriftgröße mit.
  Sie stand fest auf 26 Pixel, wodurch die Symbole bei „groß" oben und unten
  herausragten.

### Entfernt

- **Der Autostart-Schalter ist aus der Melde-Leiste verschwunden.** Ein
  Ein/Aus-Zeichen heißt überall „Gerät ausschalten", und es saß direkt neben dem
  Kreuz, das das Programm wirklich schließt — zwei Knöpfe, die beide nach „aus"
  aussahen. Die Einstellung steht unverändert unter „Allgemein".
- **Der Knopf für den Einrichtungs-Assistenten ist aus der Melde-Leiste
  verschwunden.** Er bleibt im großen Fenster oben rechts erreichbar — in den
  Einstellungen reicht er, dorthin geht ohnehin jeder, der merkt, dass etwas
  klemmt.

### Behoben

- **Ein Hilfetext zeigte auf ein Zeichen, das es nicht mehr gab.** „Mit ☰
  öffnest du jederzeit die Bauplan-Liste" stand noch im Einrichtungs-Assistenten,
  obwohl das `☰` seit v3.0.0-rc55 durch das Klemmbrett ersetzt war. Alle
  Texte benennen die Symbole jetzt in Worten statt sie abzubilden.

### Dank


## v3.0.0 - 2026-08-29

> **Ein Fenster für alles.** Bauplan-Liste und Einstellungen lagen bisher in zwei
> getrennten Fenstern, und man musste wissen, in welchem etwas steckt. Jetzt liegen sie
> zusammen — mit Reitern links, einer sichtbaren Ablage für deine Dateien und einem
> Installer, statt eine Datei von Hand irgendwohin zu ziehen.

### Das Wichtigste in Kürze

- **Die Liste zeigt, was mit dem Patch neu ins Spiel kam.** Neben „beobachtet"
  steht jetzt **🔵 neu im Spiel**. Der Katalog stempelt jedem Bauplan die
  Spielversion auf, in der es ihn zum ersten Mal gab; der Filter zeigt die des
  aktuellen Patches. Kommt der nächste, rücken die neuen nach und die alten
  fallen heraus — der Stempel bleibt aber stehen, du siehst später noch, mit
  welchem Patch ein Bauplan kam. Mit 4.10.0 sind es 21.
- **Eine eigene Patch-Historie**, damit die Angabe auch stimmt. Verglichen wird
  nicht mehr gegen den Katalog von letzter Woche, sondern gegen **alle je
  gesehenen** Baupläne. Der erste Versuch meldete 74 Zugänge, von denen 53
  längst im Spiel waren — die Datenquelle hatte sie zwischendurch schlicht nicht
  geführt. Nachsehen ließ es sich nicht mehr: scmdb hält nur die aktuelle
  Spielversion vor, die Daten zu 4.9.0 waren am selben Tag schon gelöscht.
  Deshalb schreibt das Werkzeug jetzt selbst mit, was ein Patch gebracht hat
  (`daten/patch-historie.json`, im Repo nachlesbar) — nur die Zugänge, nie der
  ganze Katalog.
- **Ein Auswahlfeld „Patch"** neben den übrigen Filtern: dort lässt sich jeder
  frühere Patch nachschlagen — „was kam mit 4.10.0?". Das Feld **erweitert sich
  von allein**; jeder Patch, der Baupläne bringt, steht beim nächsten Öffnen
  darin, mit der Anzahl dahinter.
- **Ein Installer für Windows** — herunterladen, starten, fertig. Kein Herumschieben
  von Dateien mehr.
- **Ein Fenster statt zwei**, mit Reitern links. Dazu ein Symbol neben der Uhr,
  über das du es jederzeit zurückholst.
- **Das Overlay kann sich zurückhalten** und blendet sich nur bei einem Fund ein —
  ein schmaler grüner Streifen bleibt am Rand, die Maus holt es zurück.
- **Das Selbst-Update funktioniert jetzt auch unter Linux.** Dort scheiterte es
  bisher **immer**; wer ein AppImage nutzt, musste jede Version von Hand holen.
- **Star Citizen lässt sich aus dem Werkzeug heraus starten**, und ein
  Diagnose-Bericht sammelt auf Knopfdruck alles, was eine Fehlermeldung braucht —
  ohne Namen und ohne Pfade.

### Beim Umstieg von v2.0.0

- **Dein Bauplan-Bestand zieht von allein mit.** Er lag versteckt in
  `%APPDATA%`, jetzt liegt er sichtbar unter `Dokumente\SC BP Watcher`. Beim
  ersten Start wird er **kopiert**, nicht verschoben — der alte Ordner bleibt
  unangetastet stehen, falls doch etwas fehlt.
- **Nimm für dieses eine Update das Setup, nicht den Knopf im Programm.** Der
  Knopf tut es auch, benutzt aber noch den Update-Weg von v2.0.0 — und der
  lässt unter Windows ein Konsolenfenster stehen, bis du das Programm beendest.
  Ein Fehler im Update-Weg kann sich nicht selbst reparieren; ab v3.0.0 ist das
  erledigt, ab dann genügt der Knopf.
- **Hast du die `.exe` bisher von Hand irgendwohin gelegt, lösch sie nach der
  Installation.** Das Setup legt das Programm unter
  `%LOCALAPPDATA%\Programs\SC BP Watcher` ab. Die alte Datei bleibt sonst
  liegen, und irgendwann startest du versehentlich wieder die alte Version.
- **Unter Linux ist nichts zu tun** — das AppImage tauscht sich selbst aus.

### Hinzugefügt

- **Ein eigener Reiter „Serverstatus".** Läuft Star Citizen gerade? Wer nicht
  ins Spiel kommt, sucht den Fehler zuerst bei sich — ein Blick ins Werkzeug
  beantwortet das vorher. Gezeigt wird, was CIG auf seiner Statusseite meldet:
  die Lage der drei Systeme, dazu die Meldungen der letzten zwei Monate im
  Volltext samt Update-Zeilen. Der Aufbau folgt der Statusseite, die Zustände
  bleiben im **Wortlaut von CIG** (`operational`, `maintenance`) — eine
  Übersetzung wäre eine Aussage, die RSI nie gemacht hat. Die Seite fragt
  jede Minute nach, solange der Reiter offen ist; das kostet fast nichts, weil
  mit `ETag` gefragt wird und der unveränderte Fall ohne Inhalt beantwortet
  wird. Die Quelle steht als anklickbarer Verweis darunter.
  ⚠️ Die Angaben sind **von Hand gepflegt, keine Messung** — das steht auch in
  der Anzeige, damit niemand sie für eine Messung hält.
- **Ein Knopf für „gib mir einfach die neueste".** Bisher musste man erst
  verstehen, was ein Kanal ist, und den richtigen der beiden Kästen anklicken —
  wer den falschen wählte, bekam gar nichts angeboten. Jetzt steht darüber ein
  Knopf über die volle Breite, der sofort holt, was es gerade gibt, auch eine
  Testfassung. An der Einstellung darunter ändert er nichts.

- **Star Citizen lässt sich aus dem Werkzeug heraus starten.** Auf der Seite
  „Angaben im Spiel" steht ein Knopf, der das Spiel über den Weg startet, den
  man ohnehin benutzt: den RSI Launcher unter Windows, den `lug-helper` unter
  Linux. Wird keiner der beiden gefunden, erscheint der Knopf gar nicht erst —
  wer einen eigenen Weg hat (Lutris, Heroic), trägt ihn als `spielstarter` in
  die Einstellungsdatei ein. Vorgeschlagen von Morkhan.

- **Die Maus holt das Overlay zurück.** Im Aufblend-Betrieb genügt es, dorthin zu fahren, wo
  es steht — es kommt von selbst und bleibt, solange der Zeiger darauf ist. Vorher musste
  man das Programm dafür neu starten, und das verlangt kein anderes Overlay.

- **Neustart direkt nach dem Update.** Bisher hieß es „beim nächsten Start läuft die neue
  Version" — man musste selbst beenden und wieder starten. Jetzt wird der Holen-Knopf nach
  dem Laden zu **„⟳ Jetzt neu starten"**. Der Einzelinstanz-Wächter wird dabei zuerst
  geschlossen, sonst hielte sich die neue Version für die zweite und beendete sich sofort.

- **Startverlauf im Diagnose-Bericht.** Ein Absturz beendet das Programm sofort — kein
  Fehlerbericht wird mehr geschrieben, und es bleibt nur „es stürzt ab". Jeder Startschritt
  wird jetzt sofort auf die Platte geschrieben; die letzte Zeile im Bericht sagt, wie weit
  es kam.

- **Version holen, direkt aus dem Fenster.** Unter jeder der beiden Karten („Nur fertige
  Versionen" / „Auch Testfassungen") steht ein Knopf über die volle Breite, der die letzte
  Version dieses Kanals lädt und einspielt — auch zurück von einer Testfassung auf die
  letzte fertige.

- **Eintrag im Startmenü (Linux).** Der Assistent bietet ihn am Ende an, die Einstellungen
  jederzeit. Unter Windows macht das der Installer — unter Linux lag das AppImage bisher
  im Download-Ordner und stand in keinem Menü. Auf den Eintrag lässt sich außerdem eine
  Tastenkombination legen, mit der das Overlay zurückkommt.
- **Symbol im Infobereich (Windows).** Linksklick holt das Fenster, Rechtsklick zeigt ein
  kleines Menü. Der Schalter dafür stand schon in den Einstellungen; das Symbol selbst
  gab es nie.

- **Das Overlay kann sich zurückhalten.** Neu wählbar: dauerhaft sichtbar wie bisher,
  oder nur kurz aufblenden, wenn wirklich ein Bauplan dazukommt. Zurück holt man es,
  indem man das Programm noch einmal startet — auf die Verknüpfung lässt sich eine
  Tastenkombination des Systems legen. Angeregt von Haldjas (pr0): „Wenn ich im
  Kampf mit der Maus ins Overlay komme, wird das unangenehm."
- **Mausklicks lassen sich ins Spiel durchreichen.** Das Overlay bleibt sichtbar, fängt
  aber keine Klicks mehr ab. Unter Windows über `WS_EX_TRANSPARENT`, unter Linux über die
  XShape-Erweiterung; unter nativem Wayland geht es nicht, und das sagt die Einstellung
  dann auch statt einen wirkungslosen Schalter zu zeigen.
- **Ein zweiter Programmstart öffnet keine zweite Version mehr,** sondern holt die
  laufende hervor.

- **Ein Fenster mit Reitern.** Oben die Baupläne, darunter die Einstellungen, ganz unten
  eingeklappt, was nur Fortgeschrittene brauchen. Das Overlay bleibt klein wie bisher;
  dieses Fenster ist das, was sich dahinter öffnet.
- **Ein Installer für Windows.** Startmenü-Eintrag, optionales Desktop-Symbol, optionaler
  Autostart — und eine ordentliche Deinstallation. Wer lieber nichts installiert, findet
  die blanke `.exe` weiterhin im Release.
- **Deine Dateien liegen jetzt sichtbar** unter `Dokumente\SC BP Watcher`, getrennt nach
  Bauplänen, Exporten, Einstellungen und Diagnose. Vorher lagen sie versteckt im
  System — dort sucht niemand seinen Bauplan-Bestand. Beim ersten Start werden sie
  **kopiert**, der alte Ordner bleibt als Rückweg liegen.
- **Vorhandenen Bestand einlesen** — aus dem KRT Profit Basetool, von scmdb.net, aus der
  Datei des Zusatzprogramms oder einer eigenen Sicherung. Das Format wird am Inhalt erkannt, du
  wählst nur eine Datei. Zusammengeführt, nie ersetzt.
- **Fehler melden mit einem Klick.** „Fehler melden" öffnet ein fertig ausgefülltes
  Formular; du schreibst nur noch dazu, was passiert ist. Der Bericht enthält keine Namen
  und keine Pfade mit deinem Benutzernamen.
- **Testfassungen auf Wunsch.** Wer beim Prüfen helfen will, schaltet sie unter *Über*
  ein und bekommt neue Versionen vor allen anderen — über dieselbe Update-Meldung.
- **Schriftgröße in vier Stufen**, wirkt auf Schrift, Symbole und Knöpfe zugleich.
- **Woher Baupläne ohne Auftrag kommen.** 55 Baupläne schüttet kein regulärer Auftrag
  aus — sie stammen aus benannten Töpfen wie XenoThreat, RDC-Boss oder RedWind. Statt
  eines Fragezeichens steht dort jetzt die Quelle, und man kann danach filtern.
- **Was ist neu** als eigener Reiter, getrennt nach Neu, Verbessert und Behoben.
- **Startbaupläne** werden erkannt und eingetragen — die acht, die jeder von Anfang an
  hat, mit ◆ gekennzeichnet.
- **Bestand ausgeben** in drei Formaten: KRT Profit Basetool, scmdb.net und eine
  vollständige Sicherung.

### Geändert

- **„Pfade" ist zu den Fortgeschrittenen gewandert.** Spielordner und Zusatzprogramm
  werden gesucht und gefunden; wer doch nachhelfen muss, wird vom
  Einrichtungsassistenten geführt, der erklärt, was die Seite nur als Felder
  zeigt. Ein Reiter, den fast niemand braucht, stand oben nur im Weg.

- **Star Citizen starten sitzt jetzt links unten**, im markanten Grün über
  „Für Fortgeschrittene". Vorher stand der Knopf auf der Seite „Auftragstexte" —
  dort, wo es um Bauplan-Angaben geht — und war danach nur im Overlay zu sehen,
  also nur solange das eingeblendet ist. Jetzt ist er auf **jeder** Seite da.

- **Ein Discord-Knopf** darunter, bewusst ruhiger gehalten: Das Spiel zu starten
  ist die Handlung, für die man das Fenster offen hat, der Weg zum Discord ist
  ein Angebot. Zwei gleich laute Knöpfe nehmen sich gegenseitig die Wirkung.

- **„Jetzt nachsehen" heißt jetzt „Auf Aktualität prüfen".** Der alte Text sagte
  nicht, wonach nachgesehen wird. „Aktualisieren" wäre falsch gewesen — der Knopf
  prüft nur, geholt wird nichts.

- **„Noch keine Version bekannt" klang nach einem Fehler.** Der Knopf sagte
  nicht, was zu tun ist — jetzt steht dort „Erst oben auf ‚Jetzt nachsehen'
  drücken". Und der Kasten „Nur fertige Versionen" trägt den Zusatz
  „empfohlen", damit niemand raten muss, was er wählen soll. Beides fiel bei
  Morkhans Test auf.

- **Der Reiter heißt „Update & Über".** „Über" allein findet niemand, der ein
  Update sucht — der Autor selbst hat dort nicht danach gesucht.

- **Der Startknopf für Star Citizen saß an einer Stelle, an der ihn niemand
  sucht.** Er stand unter „Angaben im Spiel", also dort, wo es um Auftragstexte
  geht — selbst der Autor fand ihn nicht wieder. Jetzt sitzt er als grünes „▶"
  oben im Overlay bei den übrigen Zeichen: Wer das Spiel starten will, hat das
  große Fenster ohnehin nicht offen. Beim Überfahren sagt die Statuszeile, was
  der Klick tut.

- **Vor dem Einsetzen einer Übersetzung wird gefragt.** „Deutsch" und
  „StarStrings" ersetzen die Textdatei des Spiels vollständig — danach ist das
  ganze Spiel in dieser Sprache, nicht nur die Bauplan-Angaben. Das stand
  nirgends; jetzt sagt es der Erklärtext, und vor dem ersten Einsetzen kommt
  eine Rückfrage. Einmal bestätigt, wird nicht wieder gefragt. „Original"
  fragt nicht, weil es die Sprache nicht ändert.

- **Das Overlay hinterlässt im Aufblend-Betrieb einen schmalen grünen Streifen.** Maus
  darauf, und es ist wieder da. Der erste Versuch fragte dafür die Mausposition ab — das
  kann unter Wayland nicht funktionieren: Gemessen meldete Tk zwölfmal denselben Wert,
  während die Maus quer über den Schirm fuhr. Eine Anwendung erfährt die Zeigerposition
  dort nur, solange er über einem **ihrer eigenen** Fenster steht. Der Streifen ist so ein
  Fenster — und nebenbei ehrlicher als eine unsichtbare Zauberzone: Man sieht, wo das
  Overlay wartet.

- **Der Fehlerbericht sagt, aus welcher Version ein Fehler stammt** — und markiert die, die
  aus einer älteren kommen. Der Speicher hebt die letzten zehn über Programmstarts hinweg
  auf; nach einem Update standen dort Fehler, die längst behoben waren, und der Bericht sah
  aus, als sei alles noch kaputt.

- **Bis zu zwölf Bezugswege je Bauplan** statt drei. Gemessen: Über die Hälfte aller
  Baupläne hatte vorher abgeschnittene Wege. Angezeigt wird weiterhin der leichteste, der
  Rest klappt auf.
- **Die Herkunft erscheint erst auf Klick** und lässt sich wieder schließen — bei kleinem
  Fenster fraß sie sonst ein Drittel der Liste.
- **Filtern nach Art, Klasse, Größe, Gütegrad und Quelle**, zusätzlich zu Suche und den
  Listen „beobachtet / vorhanden / fehlt noch".
- **Overlay einklappen** (▾): schiebt sich auf die Titelleiste zusammen.
- **Kein Speichern-Knopf mehr** — Änderungen greifen sofort.

### Behoben

- **Das eingeklappte Overlay ließ sich nicht wieder aufklappen.** Der Knopf
  schaltete um, sichtbar passierte nichts — das Werkzeug war zu und blieb es.
  Ursache: Beim Einklappen wurde die aktuelle Fensterhöhe als „offene" Höhe
  gemerkt. Liefen der gemerkte Zustand und die tatsächliche Geometrie einmal
  auseinander, schrieb der nächste Einklapp-Vorgang die **Leistenhöhe** als
  offene Höhe fest; ab da klappte das Fenster auf seine eigene Größe „auf".
  Jetzt wird die Höhe nur gemerkt, wenn das Fenster wirklich offen ist, und
  beim Aufklappen gilt eine Mindesthöhe.
- **Der Ziehgriff für die Fenstergröße deckte im eingeklappten Zustand das ✕
  zu.** Er sitzt unten rechts — bei einem auf Leistenhöhe geschrumpften Fenster
  ist das dieselbe Stelle wie oben rechts, und man musste zielen, um das
  Werkzeug überhaupt schließen zu können. Er hängt jetzt an der **Liste** statt
  am Fenster — ist die eingeklappt, hat sie keine Höhe, und der Griff ist
  zwangsläufig mit weg. Ihn stattdessen rechtzeitig auszublenden hat dreimal
  nicht verlässlich geklappt: Ein Zustand, der sich aus dem Aufbau ergibt, ist
  verlässlicher als einer, den man nachträglich herstellt.
- **Bauplan-Namen waren ohne Zusatzprogramm unlesbar** — „Golemmc4Orepod" statt
  „GOLEM MC-4 Ore Pod". Der Rückfall war `.title()` auf den Vergleichsschlüssel,
  in dem es keine Wortgrenzen mehr gibt; der lesbare Name lag die ganze Zeit
  daneben im Zwischenspeicher. Betraf **jeden Linux-Nutzer**, weil es dort nie
  das Zusatzprogramm gibt.
- **Das Selbst-Update unter Windows kam nie an.** Wer auf „holen" klickte, bekam
  eine Warnung und danach passierte nichts — außer 14 MB verwaister Datei im
  Programmordner, bei jedem Versuch aufs Neue. Dahinter steckten **zwei**
  Fehler, von denen jeder allein schon gereicht hätte:

  Geholt wurde die **falsche Datei**. An jeder Freigabe hängen drei Anhänge,
  gesucht wurde die erste auf `.exe` — und weil GitHub alphabetisch sortiert und
  ein `-` vor einem `.` steht, kam `SC-BP-Watcher-Setup.exe` zuerst. Der
  Installer wurde also über die Programmdatei geschoben, ohne je ausgeführt zu
  werden: Wer den Watcher danach öffnete, bekam ein Setup-Fenster.

  Und der Tausch konnte ohnehin nicht stattfinden. Nach dem Beenden lebt der
  Bootloader weiter und räumt seinen Ordner unter `%TEMP%` auf; blieb dabei eine
  Datei gesperrt, stand er im Fenster „Failed to remove temporary directory"
  still — und hielt damit die `.exe`, auf deren Freigabe das Hilfsskript wartete.
  Nach zwei Minuten gab es auf. Der Nutzer hätte eine Warnung wegklicken müssen,
  von der niemand wusste, dass sie zum Update gehört.

  **Unter Windows startet jetzt der Installer**, statt dass das Programm seine
  eigene Datei tauscht. Er beendet den laufenden Watcher selbst, ersetzt ihn,
  pflegt den Eintrag in „Apps & Features" und fährt ihn wieder hoch. Unter Linux
  bleibt es beim bewährten Tausch des AppImage.

- **Das Symbol neben der Uhr erschien unter Windows nie.** Es wurde bei jedem
  Start angelegt und scheiterte jedes Mal an derselben Stelle, sichtbar nur im
  Fehlerbericht: `argument 11: OverflowError: int too long to convert`. Der
  Aufruf zum Anlegen des Fensters hatte keine Typangaben, und ohne die reicht
  Python jeden Wert als 32-Bit-Zahl weiter — die Kennung, um die es ging, ist
  unter 64-Bit-Windows breiter. Derselbe Fehler steckte im Rückgabetyp der
  Fensterfunktion. Beim Beenden räumt das Symbol sich jetzt auch wirklich auf:
  Der bisherige Weg durfte von außen gar nicht greifen und lief still ins Leere.

- **Die angezeigte Version in „Apps & Features" blieb stehen.** Nachgesehen
  wurde nur im Benutzerzweig der Registry. Wer beim Installieren „für alle
  Nutzer" gewählt hatte, dessen Eintrag liegt aber im Maschinenzweig — dort
  wurde nie nachgezogen, und Windows zeigte weiter eine Nummer, die es nicht
  mehr gab. Jetzt werden beide Zweige durchsucht. Zusätzlich fragt der Installer
  nicht mehr nach „für mich" oder „für alle": Das Programm landet ohnehin im
  eigenen Benutzerordner, damit entfällt die Rückfrage und jede
  Administrator-Abfrage beim Aktualisieren.

- **Die Symbole in der Leiste sahen unter Windows entstellt aus.** In
  `Segoe UI` steckt **kein einziges** der vierzehn Zeichen — Windows suchte
  sich je Zeichen selbst eine Ersatzschrift und griff dabei zu **Segoe UI
  Emoji**: bunte, quadratische Emoji-Bildchen in einer schlanken dunklen
  Leiste, dazu in ungleichen Breiten (10 bis 21 Pixel bei gleicher Größe).
  Deshalb ließen sich die Symbole auch nie über die Schriftgröße angleichen —
  sie kamen aus verschiedenen Schriftdateien. Jetzt wird unter Windows
  ausdrücklich **Segoe UI Symbol** verlangt: alle vierzehn Zeichen einfarbig,
  in der eingestellten Textfarbe, halb so breit gestreut. Unter Linux war es
  nie ein Problem und bleibt unverändert.

- **Das Overlay blieb beim Umschalten auf Englisch deutsch.** Wer die Sprache
  wechselte, bekam ein englisches Fenster und eine deutsche Melde-Leiste:
  „8 Baupläne · Log ✓ · ohne Zusatzprogramm · geprüft", dazu „Warte auf neue
  Baupläne …" und der Autostart-Text. Die englischen Versionen dieser Sätze
  gab es längst — benutzt hat sie niemand, der Code setzte die deutschen
  weiter fest zusammen. Zusätzlich erfuhr das Overlay vom Sprachwechsel
  überhaupt nichts; nur das Einstellungsfenster beschriftete sich neu.
  Dasselbe betraf die Meldung „neu im Spiel craftbar" der Katalog-Wache.
  Und Meldungen, die beim Umschalten **schon in der Leiste standen**, blieben
  ebenfalls deutsch — etwa „Keine Log-Sicherungen gefunden". Sie wurden fertig
  zusammengesetzt in die Zeile geschrieben und waren damit in der Sprache von
  vorhin eingefroren; erst ein Neustart räumte das auf. Meldungen tragen jetzt
  ihren Textschlüssel mit und werden beim Sprachwechsel neu gesetzt — samt
  Datum, das im Englischen anders geschrieben wird (2026-08-22 statt
  22.08.2026).

- **Der Hinweis am Startknopf ▶ überschrieb die Statuszeile.** Als einziges der
  zehn Zeichen hatte er keine Erklärblase, sondern schrieb in die Statuszeile
  und stellte danach einen Merker wieder her, der nie fortgeschrieben wurde —
  eine Fundmeldung war nach einem Mausschlenker über das Zeichen weg.

- **Das Logo fehlte in der fertigen Version.** Auf „Update & Über" lud das
  Programm `assets/xharig.png`, der Bau packte diese Datei aber nie ein — beim
  Start aus dem Quellcode fiel das nie auf, weil sie dort liegt.

- **Das „ⓘ" am Overlay öffnete ein eigenes Fenster mit eigener Update-Logik** —
  und in dem fehlte der Neustart-Knopf. Wer darüber ging, lud die neue Version
  herunter und stand dann vor einem Satz statt vor einem Knopf. Jetzt führt es
  ins Hauptfenster auf „Was ist neu"; der Reiter „Update & Über" liegt daneben.
  **Ein Weg statt zwei.** Gemeldet von Morkhan.
- **Gestreckte Knöpfe füllten nur die halbe Breite.** Betraf vor allem die
  Knöpfe unter den beiden Update-Kästen. Gemeldet von Morkhan.

- **Das Update über das Infofenster kam nie an.** Wer über das grüne „ⓘ" am
  Overlay ging statt über die Einstellungen, bekam nach dem Laden nur den Satz
  „Beim nächsten Start läuft die neue Version" — **und keinen Knopf dafür**.
  Unter Windows stimmt der Satz zudem nicht: Dort tauscht ein Hilfsskript die
  Datei erst, wenn das Programm beendet ist, und gibt nach zwei Minuten auf. Wer
  weiterspielte, hatte am Ende gar kein Update. Jetzt steht dort derselbe
  „⟳ Jetzt neu starten"-Knopf wie in den Einstellungen. Gemeldet von Morkhan.
- **Beim Update blitzte kurz ein Konsolenfenster auf.** Das Hilfsskript läuft
  seit v3.0.0 unsichtbar — der `taskkill` davor, der ein schon laufendes Skript
  wegräumt, wurde dabei übersehen. Gemeldet von Morkhan.

- **Fünf Fehler scheiterten bisher lautlos.** Ließen sich Einstellungen, die
  Merkliste, der „Neu"-Stand, der Autostart oder ein gespeicherter Bericht nicht
  schreiben, passierte einfach nichts — die Einstellung war nach dem Neustart
  wieder alt, und im Fehlerbericht stand nichts. Diese Stellen melden jetzt.

- **Der Fehlerbericht ließ die Spielsprache leer.** Dort stand nur ein Strich,
  obwohl die Erkennung einwandfrei lief — die Abfrage lieferte zwei Werte, der
  Bericht erwartete einen, und der Fehler wurde stillschweigend verschluckt.
  Jetzt steht dort, wonach im Log gesucht wird **und woher die Formulierung
  stammt**: aus der `global.ini` des Spiels oder aus der eingebauten Tabelle.
  Das ist die erste Frage bei „er erkennt meine Baupläne nicht".
- **Abgeschnittene Beschreibungen an drei Stellen.** Bei schmalem Fenster fehlten
  wenige Pixel, und die letzten Zeichen fielen weg. Betroffen waren die
  Update-Kanäle, „Angaben in die Auftragstexte schreiben" und „Wie oft
  nachgesehen wird".

- **Der Assistent merkte sich die gewählte Textquelle nicht.** Er holte die
  Texte und setzte sie ein, schrieb die Wahl aber nirgends hin — unter „Angaben
  im Spiel" stand danach keine der drei Quellen angewählt. Gemeldet von Haldjas.
- **Update unter Windows spuckte Konsolenfenster aus.** Das Hilfsskript, das die
  laufende `.exe` austauscht, lief in einer Endlosschleife weiter, solange die
  Datei gesperrt war — und sie bleibt gesperrt, bis das Programm beendet wird.
  Jeder weitere Klick auf „holen" startete noch ein Fenster. Jetzt ist nach zwei
  Minuten Schluss, das Fenster bleibt unsichtbar, und ein schon laufendes
  Hilfsskript wird vorher beendet.
- **„Jetzt nachsehen" hat nicht nachgesehen.** Der Knopf zeigte die Meldung „Suche nach
  einer neuen Version …" und suchte nicht. Wessen Zwischenspeicher veraltet war, kam damit
  nicht heraus — ein Tester bekam auf rc18 weiterhin rc12 angeboten. Jetzt wird wirklich
  gefragt, das Ergebnis gesagt und die Anzeige nachgezogen.
- **Das Selbst-Update ging unter Linux in den Windows-Zweig** und meldete „[Errno 2] No such
  file or directory: 'cmd'". Der Riegel gegen fremde Programme verglich den eigenen Code mit
  `APPDIR` — nur entpackt sich PyInstaller in ein **eigenes** Verzeichnis, der Vergleich
  schlug also immer fehl. Maßgeblich ist jetzt der Dateiname.
- **Das Selbst-Update hätte fremde Programme überschreiben können.** Es hielt jede Datei
  für sich selbst, auf die die Umgebungsvariable `APPIMAGE` zeigte — und die steht in
  **jedem** Programm, das aus einem AppImage heraus gestartet wurde. Jetzt muss auch der
  eigene Code aus dem zugehörigen `APPDIR` kommen, und ein zweiter Riegel lehnt jede
  Zieldatei ab, deren Name nicht zum Programm gehört.
- **Das Selbst-Update scheiterte unter Linux immer.** Geladen wurde nach `/tmp`,
  eingespielt mit `os.replace()` — und `/tmp` ist auf so gut wie jedem Linux ein eigenes
  Dateisystem. Über Dateisystemgrenzen kann `os.replace` nicht verschieben, das endet mit
  „[Errno 18] Invalid cross-device link". Der Kommentar im Code versprach schon immer
  „neben das laufende Programm" — jetzt tut es der Code auch, und das Einspielen ist
  nebenbei atomar geworden.
- **Absturz beim allerersten Start** (`SIGSEGV`), gemeldet von Bomb20. Der Assistent legte
  eine **eigene** Tk-Instanz an und zerstörte sie am Ende; das Overlay legte danach eine
  zweite an. Nach dem `destroy()` der ersten leben Schriften, Bilder und offene Aufträge
  weiter und zeigen auf einen toten Interpreter — ob das gutgeht, hängt am Zeitpunkt. Sein
  Satz „mit Debugging an lief es durch" ist der Fingerabdruck dafür. Es gibt jetzt nur noch
  **eine** Tk-Instanz im ganzen Programm.
- **Die Marken `[SCBPW]` waren im Spiel sichtbar.** Im Auftragstitel stand „Security
  Patrol**[SCBPW]** [BP 3/6]**[/SCBPW]**". Sie sorgten dafür, dass sich Eingefügtes exakt
  wieder entfernen lässt — nur will das niemand in seinem Spiel lesen. Jetzt steht gar
  keine Marke mehr im Text: Der **Wortlaut vor der Einfügung** wird gemerkt, und das
  Zurücksetzen stellt ihn wieder her. Das ist genauer als vorher. Geprüft mit
  `tools/injektion_pruefen.py` an der echten Datei: einspielen und entfernen lässt 743
  Textstellen auf das Zeichen genau so, wie sie waren.
- **Im Spiel stand nur die Zahl, nicht welche Baupläne.** Ein Auftrag hat einen Titel, aber
  oft ein Dutzend Beschreibungen — je eine für „zur Ruinenstation", „zum Verteilzentrum"
  und so weiter. Die Vertragsdaten nennen dazu nur **eine**; die übrigen blieben leer. Im
  Titel stand „[BP 0/12]", und wer die Beschreibung öffnete, um zu sehen *welche* zwölf,
  fand nichts. Gemessen: allein bei Covalex 51 Beschreibungen im Spiel, davon 7 mit
  Angaben. Sie werden jetzt über den gemeinsamen Namensanfang mitversorgt.
- **„Handfeuerwaffe" und „FPS-Waffe" waren zwei Gruppen für dieselbe Sache** — 87 unter
  der einen Kennung, zwei unter der anderen.
- **„Zeilen im Overlay" hatte keine Wirkung.** Die Einstellung wurde gespeichert und nie
  gelesen; im Overlay galt fest die Zahl 200. Jetzt gilt der eingestellte Wert, mit 20 als
  Vorgabe — 200 Baupläne sammelt in einer Sitzung ohnehin niemand.
- **„Durchsuchen" öffnete keinen Dialog** — weder beim Star-Citizen-Ordner noch bei den
  eigenen Dateien. Beide tun es jetzt, und unter Linux mit dem Dialog des Systems statt
  dem grauen von Tk.
- **Die letzten Baupläne der Liste lagen übereinander.** X11 rechnet Fensterkoordinaten in
  16 Bit; alle 722 in einem Rahmen ergeben rund 33000 Pixel und damit 16 Zeilen jenseits
  der Grenze. Die Liste wird jetzt bei Bedarf in Blöcken gezeigt — sichtbar bleibt alles.
- **Die Rollleiste ließ sich nicht anfassen.** Gezeichnet wurde der Griff mit einer
  Mindesthöhe, geprüft wurde mit der rechnerischen — wer die untere Hälfte traf, galt als
  „daneben".
- **Das Fenster startete außerhalb des Bildschirms.** Ohne gemerkte Lage stellte Tk es
  nach `+0+0`; bei einem hochkant stehenden Monitor links außen liegt dort kein Bild.
  Start und „Fensterlage zurücksetzen" setzen es jetzt mittig auf den Hauptbildschirm.
- **Der Autostart war zwischen Overlay und Einstellungen nicht synchron.** Beide lasen
  ihren Zustand nur beim Zeichnen.
- **Das Fenster-Icon fehlte in jeder fertigen Version** — auf beiden Systemen. Die Datei
  lag zur Laufzeit gar nicht bei.

### Dank

Diese Version ist zu einem großen Teil das Verdienst von zwei Testern, die sich
die Mühe gemacht haben, Fehler nicht nur zu bemerken, sondern sie so genau zu
beschreiben, dass sie zu finden waren:

- **Haldjas** (pr0) — der Vorschlag mit dem Aufblend-Betrieb; dazu das
  Setup, das an der laufenden Datei abbrach, die Konsolenfenster beim Update,
  das verschwundene Symbol neben der Uhr, der Absturz nach dem Neustart, die
  Schriftgröße, die das Overlay nicht erreichte, die vergessene Textquelle im
  Assistenten — und der Fund, der alles erklärte: „da bleibt er bei rc25".
- **Bomb20** (pr0) — der Absturz beim allerersten Start (der Fehler, den nur
  neue Nutzer je gesehen hätten), der wirkungslose Knopf „Jetzt nachsehen" und
  der Hinweis, dass die Textquelle „Deutsch" das ganze Spiel übersetzt.
- **Morkhan** (KRT) — der Vorschlag, Star Citizen gleich aus dem Werkzeug
  heraus starten zu können.

Die Bauplan-Angaben beruhen auf offen veröffentlichten Vertragsdaten und auf
**scmdb.net**.

## v2.0.0 - 2026-08-24

**Aus dem Windows-Overlay ist ein eigenständiges Werkzeug für Windows und Linux
geworden — und es schreibt die Bauplan-Angaben auf Wunsch direkt ins Spiel.**

Geprüft an einer echten Star-Citizen-Installation, mit deutschem **und**
englischem Client.

### Eigene Quelle

- **Die `Game.log` ist die Quelle.** Der Bauplan-Bestand wird selbst geführt; beim ersten
  Start werden die aufgehobenen Spielprotokolle nachgelesen. Bleibt eine Lücke, sagt das
  Werkzeug das, statt eine unvollständige Liste als vollständig auszugeben.
- **Die Spielsprache erschließt sich von selbst.** Die Bauplan-Meldung im Log ist
  übersetzt; das Werkzeug leitet den Wortlaut aus den eigenen Logs ab — es kennt über 700
  Bauplan-Namen, und steht einer davon in einer Logzeile, ist der Text davor die gesuchte
  Formulierung. Deutsch und Englisch sind gemessen, andere Sprachen findet es selbst.

### Bauplan-Liste

- **Alle Baupläne zum Nachschlagen**, mit Suche, Filtern und Fortschritt. Gesucht wird
  über Name, Kategorie, Klasse (`military`, `stealth`, `civilian`, …), Hersteller und
  Gütegrad.
- **Woher jeder Bauplan kommt** — Fraktion, Auftrag, nötiger Ruf, Belohnung **und wo sich
  der Auftrag annehmen lässt**.
- **Vier Bereiche** zum Ein- und Ausblenden: Schiffsteile, FPS-Waffen, Rüstung & Kleidung,
  Sonstiges. Sortiert nach Bereichen statt nach Alphabet.
- **Merkliste per Klick.** Taucht ein beobachteter Bauplan auf, meldet das Werkzeug ihn
  auffällig — und trägt den erfüllten Wunsch selbst wieder aus.

### Bauplan-Angaben im Spiel

- **An jede Mission, die Baupläne ausschüttet**, kommt die Liste in den Missionstext —
  mit Kästchen: angehakt, was man hat, leer, was fehlt. Dazu ein Kürzel im Titel
  (`[BP 2/3]`), sichtbar schon in der Auftragsliste. **681 Textstellen**, deutsch und
  englisch.
- **Mehrere Wege zur Grundlage:** eine deutsche Übersetzung,
  [StarStrings](https://github.com/MrKraken/StarStrings) von MrKraken — oder die
  englischen Originaltexte aus dem eigenen `Data.p4k`, ganz ohne Download.
- **Rückgängig auf den Buchstaben genau.** Wer StarStrings nutzt, behält es: Dessen
  Auszeichnungen bleiben stehen, die eigenen kommen dazu.
- Es wird **gefragt**, nie stillschweigend gemacht. Voreingestellt ist nichts.
- **Es bleibt von selbst aktuell.** Beim Start und danach alle sechs Stunden wird
  nachgesehen: neue Übersetzung, neue Bauplan-Daten — oder eine `global.ini`, die ein
  Spiel-Patch ersetzt hat. Alles drei trägt sich dann selbst wieder ein.
  - **Warum das kein Beiwerk ist:** Jedes Übersetzungs-Update und jeder Patch schreibt
    die Datei neu, die Angaben sind dann **weg** — und nach einem Patch geben Missionen
    andere Baupläne aus. Beides fällt niemandem auf, weil das Spiel normal weiterläuft.
    Ohne diesen Abgleich spielt man irgendwann mit falschen Daten.
  - Angefasst wird nur, was der Spieler selbst eingerichtet hat.

### Bedienung

- **Einrichtungsassistent** in fünf Schritten, jederzeit wiederholbar — und ein
  **Einstellungsfenster** für alle Angaben auf einmal.
- **Deutsch und Englisch**, umschaltbar, wirkt sofort.
- Erklärtexte beim Überfahren jedes Zeichens, einstellbare Durchsichtigkeit (wichtig für
  alle mit nur einem Bildschirm), Signalton, Autostart.
- **Update-Meldung mit Änderungsprotokoll** — auch für übersprungene Versionen.

### Verteilung

- **Fertige Dateien für beide Systeme**, von GitHub bei jedem Versions-Tag gebaut. Das
  AppImage entsteht in einem Ubuntu-22.04-Container, damit es auf verbreiteten Systemen
  startet.
- ⚠️ **Wichtig für Arch, Fedora und openSUSE:** Genau dieser Container war auch eine
  Falle. Das gebündelte Python suchte seinen Zertifikatsspeicher unter dem Ubuntu-Pfad
  `/usr/lib/ssl`, den es dort nicht gibt — **jede** HTTPS-Verbindung scheiterte still.
  Kein Bauplan-Katalog, keine Übersetzung, keine Update-Meldung; das Programm startete,
  konnte aber nichts laden. Der Starter sucht den Speicher jetzt an allen üblichen
  Stellen. Auf Ubuntu und Debian fiel das nie auf.
- **Nichts Fremdes wird mitgeliefert.** Bauplan-Katalog (scmdb), Übersetzung und
  StarStrings werden zur Laufzeit beim Nutzer von ihrer eigenen Adresse geholt.

### Dank

Die Bauplan-Angaben beruhen auf offen veröffentlichten Vertragsdaten (813 Verträge,
deutsch und englisch) und auf **scmdb.net**.
Ohne beide gäbe es diese Version nicht.

## v2.0.0-rc1 - 2026-08-24

> **Vorabversion zum Ausprobieren.** Der Umbau ist inhaltlich fertig und gründlich
> geprüft — aber noch nie an einer echten Star-Citizen-Installation gelaufen, nur
> an nachgebauten Logs. Wer sie testet, hilft genau dabei. Rückmeldungen gern als
> [Issue](../../issues).

**Aus dem Windows-Overlay ist ein eigenständiges Werkzeug für Windows und Linux
geworden.** Der Bauplan-Bestand wird selbst geführt, und zu den meisten Bauplänen steht dabei, woher man sie bekommt.

### Hinzugefügt


- **Der Watcher findet die Spielsprache selbst heraus.** Die Bauplan-Meldung im Log ist übersetzt; bisher war nur die deutsche Formulierung gemessen, die englischen waren geraten und andere Sprachen gar nicht vorgesehen. Jetzt erschließt er sie aus den eigenen Logs: Er kennt über 700 Bauplan-Namen — steht in einer Logzeile einer davon, ist der Text davor die gesuchte Formulierung. An einer erfundenen französischen Version geprüft.
  - Verlangt werden **zwei** verschiedene Treffer für dieselbe Formulierung. Bei einem könnte es Zufall sein (ein Bauplan-Name taucht auch in anderen Meldungen auf).
  - Gefundenes landet in `phrasen.json` — derselben Datei, die man auch von Hand pflegen kann. Keine zweite, versteckte Wahrheit.
  - Damit ist das Werkzeug nicht mehr auf die Sprachen angewiesen, die jemand vorher eingetragen hat.
- **Projektseite auf Englisch und Deutsch**, mit Umschalter oben in beiden Versionen. **Englisch ist die Hauptseite** (`README.en.md`), Deutsch liegt daneben (`README.md`) — auf GitHub ist das Publikum international, und wer über die Star-Citizen-Foren kommt, sollte nicht erst einen Umschalter suchen müssen. Deutschsprachige Spieler kommen mit Englisch zurecht; umgekehrt gilt das seltener.
- **Merkliste per Klick** (`scbp/merkliste.py`). In der Bauplan-Liste macht ein Klick auf den Stern aus jedem Eintrag einen Wunsch — taucht er auf, meldet ihn der Watcher auffällig in Gold. Dafür muss niemand mehr eine `watchlist.json` von Hand anlegen.
  - Eigener Filter **⭐ beobachtet** zeigt, worauf man gerade wartet.
  - **Erfüllte Wünsche verschwinden von selbst.** Landet ein beobachteter Bauplan im Bestand, sagt der Watcher einmal Bescheid und trägt ihn aus — eine Liste voller längst erledigter Wünsche wäre keine Merkliste, sondern ein Archiv.
  - Von außen eingetragene **Muster** funktionieren weiter (ein eigenes Werkzeug des Autors schreibt dort Teile einer Rüstung hinein, deren endgültige Namen noch niemand kennt).
- **Fertige Dateien für beide Systeme, gebaut von GitHub.** Ein Versions-Tag löst den Bau aus: ein Windows-Rechner baut die `.exe`, ein Linux-Rechner das AppImage, beide werden ans Release gehängt — samt Beschreibung aus dem CHANGELOG, damit im Werkzeug unter „Was ist neu" dasselbe steht wie auf GitHub.
  - Das AppImage wird **in einem Ubuntu-22.04-Container** gebaut (glibc 2.35). Auf neuerem glibc gebaut, würde es auf verbreiteten Systemen gar nicht erst starten.
  - Der Bau bricht ab, wenn Tag und `__version__` nicht zusammenpassen. Wer „v2.0.0" lädt, soll im Fenster nicht etwas anderes lesen.
  - Niemand baut mehr selbst — weder die Nutzer noch der Entwickler.
- **Neue Versionen werden gemeldet und lassen sich nachlesen** (`scbp/aktualisierung.py`, `scbp/versionsfenster.py`). Das Werkzeug sieht höchstens einmal am Tag nach; gibt es etwas Neues, färbt sich ⓘ in der Titelleiste. Dahinter liegt die Versionsgeschichte — **auch für ältere Versionen**, damit man nachlesen kann, was man übersprungen hat.
  - Geladen wird ausschließlich von `github.com`; eine Datei von woanders wird abgelehnt.
  - Unter Linux ersetzt sich das AppImage selbst, unter Windows übernimmt ein Hilfsskript nach dem Beenden (eine laufende `.exe` kann sich nicht selbst überschreiben). Wer aus dem Quellcode startet, bekommt keinen Selbstersatz angeboten — dort ist `git pull` der richtige Weg.
- **Prüfintervall und Signalton sind einstellbar** (`pruefintervall_sekunden`, `signalton` in `einstellungen.json`). Grenzen 1–60; eine vertippte `0` wird auf 1 gezogen statt zur Dauerschleife.
- **Einrichtungsassistent** (`scbp/assistent.py`) — vier Schritte, **jederzeit wiederholbar** über ⟳ in der Titelleiste. Läuft beim ersten Start von allein und immer dann, wenn Star Citizen nicht gefunden wird.
  1. **Sprache** — zuerst, damit der Rest lesbar ist
  2. **Star Citizen finden** — mit Auswahlknopf und Prüfung *beim Tippen*, nicht erst beim Speichern. Der Spieler darf jede Ebene treffen: den LIVE-Ordner, den darüber, den Programme-Ordner oder gleich das Wine-Präfix — sogar die `Game.log` selbst. Es wird daraus der richtige Ordner gemacht und angezeigt, welcher genommen wird.
  3. **Bisherige Baupläne holen** — läuft von selbst, hier bekommt der Spieler seinen ganzen Bestand aus den aufgehobenen Logs geschenkt
  4. **Fertig** — was jetzt passiert und wo die Liste steckt
  - Wiederholbar ist Absicht: Wer sich mit Rechnern nicht auskennt, soll etwas nachstellen können, ohne zu wissen, in welchem Menü es steckt. Ein Assistent führt; ein Einstellungsfenster setzt voraus, dass man weiß, wonach man sucht.
- **Verwaltungsfenster aus der Melde-Leiste** — ☰ in der Titelleiste öffnet die Bauplan-Liste, ein zweiter Klick holt sie nach vorn statt ein zweites Fenster aufzumachen.

**Was sich am Verhalten ändert:** Wird Star Citizen nicht gefunden, zeigte das Programm bisher eine Meldung und **beendete sich** — der Spieler hätte eine JSON-Datei von Hand bearbeiten und neu starten müssen. Das macht niemand. Jetzt wird gefragt, und die Angabe wirkt sofort.

- **Bauplan-Katalog mit Herkunft** (`scbp/katalog.py`). 714 Baupläne, für 655 davon (92 %) steht dabei, **woher man sie bekommt**: Fraktion, Auftrag, nötiger Rang samt Rufpunkten, Belohnung in aUEC und Rufgewinn. „Mir fehlt X" ist die halbe Information, „X droppt bei Fraktion Y ab Rang Z" die ganze.
  - Die Kette durch die scmdb-Daten: `contracts[].blueprintRewards[].blueprintPool` → `blueprintPools[…].blueprints[].name`, dazu `factions`, `minStanding` und `factionRewardsPools`.
  - Bezugsquellen sind nach **leichtestem Weg** sortiert (niedrigste Ruf-Anforderung zuerst), höchstens drei je Bauplan.
  - Der Sammel-Dump ist rund 12 MB und wird **nicht** aufgehoben, sondern sofort zu 347 KB eingedampft. Geholt wird einmal je Spielversion, mit Wiederholversuchen — bei der Größe reißt die Leitung gern mitten drin ab (beim Bauen zweimal passiert).
- **Verwaltungsfenster** (`scbp/bestandsfenster.py`): durchsuchbare Liste, nach Art gruppiert, Filter *alle / habe ich / fehlt mir*, Fortschrittsanzeige, Häkchen per Klick, Herkunft per Klick ausklappbar.
- **Deutsch und Englisch, umschaltbar** (`scbp/sprache.py`). Standard ist die Systemsprache, aber das Feld `sprache` in `einstellungen.json` (`de`/`en`/`auto`) sticht sie — wer ein englisches System fährt und trotzdem Deutsch lesen will, soll das dürfen. Umschalten wirkt sofort, ohne Neustart.
  - Auch die **Bauplan-Arten** hängen daran: `Char_Armor_Helmet` ist nichts für Menschen, „Helm" nichts für eine englische Liste.
  - Der Selbsttest prüft, dass jeder Text beide Sprachen hat und **jede Art aus dem Katalog übersetzt ist** — nach einem SC-Patch können neue dazukommen.

### Entfernt

- **`EXE bauen.bat`.** Seit GitHub die Dateien baut, braucht sie niemand mehr — und sie war bereits falsch: Sie baute ohne `--add-data`, die daraus entstandene `.exe` hätte weder Änderungsprotokoll noch Katalogdaten gehabt. Zum Ausprobieren lässt sich der Bau-Workflow ohne Tag von Hand starten.

### Wissenswert

- **714 Baupläne, nicht 1573.** Die Datei `crafting_items` zählt alle craftbaren Gegenstände; ein Bauplan droppt nur für einen Teil davon. Für eine Liste zum Abhaken wäre die große Zahl irreführend — maßgeblich sind die `blueprintPools`.
- **Die scmdb-Daten werden weiterhin nicht mitgeliefert** (CC BY-NC-ND), sondern beim Nutzer geholt. `SC_BP_NO_NET=1` schaltet es ab; ohne Katalog fehlt nur die Liste, die Erkennung läuft weiter.


- **Läuft unter Linux.** Eine Codebasis für beide Systeme, keine zweite Version. Wo die Dateien liegen, entscheidet der neue Baustein `scbp/pfade.py`: unter Windows `%APPDATA%` und `C:\Program Files`, unter Linux `~/.config` und das Wine-Präfix (gesucht wird an den Stellen, an denen lug-helper, Lutris, Bottles und Heroic ihre Installationen ablegen). Eigene Wege gehen über `SC_BP_HOME`, `SC_INSTALL_DIR` und `SC_BP_LAUNCHER`.
- **Eigener Bauplan-Bestand** (`bestand.json` im eigenen Ordner). Jeder Fund wird dauerhaft festgehalten, mit Herkunft (Log, Nachlese, Zusatzprogramm, von Hand). Geschrieben wird über eine Nebendatei und Umbenennen, damit ein Absturz mitten im Speichern nichts zerreißt; die Vorgängerfassung bleibt als `bestand.bak.json` liegen.
- **Nachlese beim Start.** Die aufgehobenen Logs vergangener Sitzungen (`logbackups/`) werden durchgesehen und still in den Bestand übernommen — wer ohne laufenden Watcher gespielt hat, verliert nichts mehr. Beim allerersten Start wird auch die **laufende** Game.log von vorn gelesen, sonst wäre ausgerechnet die gerade laufende Sitzung ein Loch.
- **Ehrlicher Lückenhinweis.** Reichen die vorhandenen Sicherungen nicht bis zum letzten bekannten Stand zurück, sagt der Watcher das als eigene Zeile (ℹ) — statt eine unvollständige Liste als Bestand auszugeben. Dafür gibt es die Liste zum Abhaken.
- **Lesestand übersteht Neustarts** (`logstand.json`). Wer den Watcher neu startet, während Star Citizen läuft, verliert die Baupläne dieser Sitzung nicht mehr.
- **Spracherkennung statt fester deutscher Phrase** (`scbp/phrasen.py`). Gesucht wird nach einer Tabelle deutscher und englischer Formulierungen; liegt eine entpackte `global.ini` vor, wird der Wortlaut daraus exakt übernommen (Schlüssel `crafting_hud_notification_received_blueprint`). Eigene Ergänzungen gehen in `phrasen.json`. Bis v1.5.0 griff die Sofort-Meldung bei englischem Client gar nicht — unter Linux spielen die meisten auf Englisch.
- **Autostart auf beiden Systemen** (`scbp/autostart.py`): unter Windows wie bisher der Registry-Wert, unter Linux eine `.desktop`-Datei in `~/.config/autostart/`.
- **Startskript für Linux** (`SC-BP-Watcher starten.sh`) als Gegenstück zur `.bat` — prüft vorher, ob `tkinter` da ist, und nennt sonst den passenden Paketbefehl je Distribution.
- **Eigene Pfade eintragbar** (`einstellungen.json` im eigenen Ordner). Wer Star Citizen oder das Zusatzprogramm woanders liegen hat, trägt den Ordner dort ein, statt auf die Suche angewiesen zu sein. Findet der Watcher das Spiel nicht, legt er die Datei beim Start selbst an und nennt sie in der Fehlermeldung. Rangfolge: Umgebungsvariable → Einstellungsdatei → Suche an den üblichen Stellen.
  - **Die durchsuchten Orte werden genannt** — ausgegraut im Fenster und als Zeile direkt unter dem jeweiligen Feld in der Datei. Ohne dieses Vorbild müsste man den einzutragenden Pfad raten; gerade wenn nichts gefunden wurde, hat man ja keinen zum Abschauen. Findet der Rechner keinen einzigen Wine-Präfix, werden trotzdem die typischen Orte gezeigt statt einer leeren Liste.
- **Selbsttest** (`tools/selbsttest.py`). Baut eine Spielinstallation im Wegwerf-Ordner nach und prüft die Erkennung samt ihrer bekannten Fallstricke.

### Behoben

- **Der Watcher wäre unter Linux beim Start abgestürzt.** Der Mauszeiger `size_nw_se` am Größengriff gibt es nur unter Windows; auf anderen Systemen wirft Tk dafür einen Fehler, bevor das Fenster überhaupt erscheint.
- **Fensterlage vom fremden Rechner.** Die gemerkte Position wurde ungeprüft übernommen. Auf einem Rechner mit anderem Monitoraufbau stand das Fenster damit außerhalb jedes Bildschirms — unsichtbar, unter macOS mit Absturz. Sie wird jetzt auf Plausibilität geprüft; die Vorgabe im Code enthält **gar keine Position** mehr, sondern nur noch eine Größe. Wo das Fenster stehen soll, zieht sich jeder selbst hin.
- **Endlosschleife ohne Zusatzprogramm.** Beim Start wartete der Watcher, bis dessen Datei lesbar war — ohne Zusatzprogramm also ewig. Unter Linux wäre er nie hochgekommen.
- **Katalog-Wache lief ohne Zusatzprogramm ins Leere.** „Was ist im Spiel neu craftbar" hing an einer Datei des Zusatzprogramms. Fehlt sie, treten jetzt die scmdb-Craftdaten an ihre Stelle, die ohnehin schon vorliegen.
- **Signalton ohne `winsound`.** Unter Linux gibt es das Modul nicht; dort klingelt jetzt tkinter selbst.

### Geändert

- **Markenfarbe auf `#9ce430` gezogen.** Das Overlay lief noch mit `#47aa42` — der Xharig-Farbe von vor dem Logo-Wechsel. Betrifft `ACCENT` im Overlay und `GREEN` im Icon-Werkzeug. Für helle Flächen (README-Badges) bleibt es beim Text-Grün `#5fa522`.
- **Die Statuszeile zeigt den eigenen Bestand**, nicht mehr die Zahl des Zusatzprogramms, und dazu, ob mit oder ohne Zusatzprogramm gearbeitet wird. Grund: Das Zusatzprogramm zählt nachweislich zu niedrig — ihm fehlt die P4-AR Rifle, obwohl sie im Fabricator als „im Besitz" steht (gemessen 11.08.2026). Startbaupläne wurden nie „erhalten" und stehen in keinem Log.
- **Startbedingung.** Der Watcher verlangt beim Start nicht mehr die Datei des Zusatzprogramms, sondern nur noch, dass Star Citizen selbst gefunden wird.

## v1.5.0 - 2026-08-11

### Hinzugefügt

- **Werte-Rückfall über scmdb.net.** Kennt der Katalog des Zusatzprogramms einen Gegenstand nicht, holt der Watcher Art, Größe, Gütegrad, Klasse und Hersteller jetzt aus den Craftdaten von scmdb (`versions.json` → `crafting_items-<version>.json`). Damit bekommen auch Baupläne ein Kürzel, die im Katalog fehlen — z. B. **QuadraCell**, **FR-66** und die Skin-Varianten. Reines `urllib` aus der Standardbibliothek, kein Zusatzpaket.
  - Zwischenspeicher: `%APPDATA%\sc-bp-watcher\scmdb-items.json`; neu geholt wird nur bei einer **neuen Spielversion** (Prüfung alle 6 Stunden).
  - Ohne Netz gilt der letzte Stand, ohne Zwischenspeicher läuft alles wie vor v1.5.0 — der Watcher bricht nie deswegen ab.
  - Abschaltbar über die Umgebungsvariable `SC_BP_NO_NET=1`.
- **Mit Windows starten — freiwillig.** Neuer Schalter `⏻` in der Titelleiste (grün = an, grau = aus). Er trägt den Watcher unter `HKCU\…\CurrentVersion\Run` ein bzw. wieder aus. Nichts wird ungefragt aktiviert, und der Zustand steht ausschließlich in der Registry — es gibt keine zweite Wahrheit, die damit auseinanderlaufen könnte.
  - Aus dem Quellcode heraus wird `pythonw.exe` eingetragen, nicht `python.exe`: Sonst stünde bei jedem Anmelden ein Konsolenfenster offen, das im Spiel den Fokus klaut.

- **Neues App-Icon.** Dunkles Rundemblem im Xharig-Grün: segmentierter Scanner-Ring, Blaupausen-Blatt mit Würfel, waagerechter Scanstrahl. Gebaut von `tools/make_icon_from_art.py` aus zwei Vorlagen — einer detaillierten ab 40 Pixel und einer **vereinfachten für 16–32 Pixel** (massiver Würfel statt Drahtgitter, keine Eckklammern). Ein einziges Motiv über alle Größen wäre klein zu Matsch zerfallen.

### Wissenswert

- **Rangfolge der Quellen:** `bp-overrides.json` → Katalog des Zusatzprogramms/Spieldaten → scmdb. scmdb füllt nur Lücken und überschreibt nie. Grund: Ein Abgleich am 11.08.2026 gegen 56 Meldungen aus der Spiel-Log ergab **55 exakte Treffer** bei Größe, Gütegrad und Klasse — beim Kühler **Elsen** nennt scmdb aber Grad A, während die Spiel-Log *und* `components.ini` übereinstimmend B sagen (auch der Hersteller stimmt dort nicht). Sehr gute Quelle, aber keine unfehlbare.
- **Die scmdb-Daten werden bewusst NICHT mitgeliefert**, sondern auf dem Rechner des Nutzers direkt bei scmdb.net geholt — so wie es ein Browser täte. scmdb steht unter CC BY-NC-ND 4.0; eine mitgelieferte Kopie wäre eine Weitergabe und würde sowohl dieser Lizenz als auch der GPL dieses Projekts widersprechen. Der Abruf trägt eine ehrliche Kennung (`SC-BP-Watcher/<Version>` mit Projektadresse), damit der Betreiber sieht, wer abruft. Dank an scmdb steht in der `README.en.md`.
- **Rüstung und FPS-Waffen bekommen weiterhin kein Kürzel.** scmdb vergibt `size` und `grade` an jeden Gegenstand, auch an Helme — ungefiltert übernommen stünde hinter jedem Rüstungsteil ein erfundenes „Grade A, Size 1". Klasse und Gütegrad werden deshalb nur übernommen, wenn scmdb eine `componentClass` führt (echte Schiffskomponenten); Schiffswaffen bekommen nur die Größe.

## v1.4.0 - 2026-08-02

### Geändert

- **Lizenzwechsel von MIT auf GNU GPL v3.0** (nur Version 3, `SPDX-License-Identifier: GPL-3.0-only`). Der Quellcode wird offengelegt: ein einziges öffentliches Repo statt der geplanten Trennung in privates Quell- und öffentliches Auslieferungs-Repo. Die GPL erlaubt Nutzung und Änderung durch jeden, verlangt bei Weitergabe aber die Offenlegung des Quellcodes unter derselben Lizenz.
- `README.en.md`: neuer Abschnitt **„Star Citizen Fan Content"** mit dem von RSI vorgeschriebenen Wortlaut und dem Link zur offiziellen Seite — Voraussetzung für eine öffentliche Weitergabe.

### Behoben

- **Fest verdrahteter lokaler Pfad entfernt.** `OVERRIDES_FILE` zeigte auf ein Verzeichnis, das es nur auf dem Rechner des Entwicklers gibt — bei allen anderen lief die Datei ins Leere, und mit der Offenlegung wäre der Pfad öffentlich geworden. Die optionale Overrides-Datei wird jetzt unter `%APPDATA%\sc-bp-watcher\bp-overrides.json` gesucht; ein abweichender Ort lässt sich über die Umgebungsvariable `SC_BP_OVERRIDES` angeben. Fehlt beides, gilt der Katalog des Zusatzprogramms unverändert.

## v1.3.0 - 2026-07-31

### Hinzugefügt

- **Katalog-Wache — meldet, was im Spiel NEU craftbar geworden ist.** Bisher meldete der Watcher nur, was *du* freischaltest. Jetzt behält er zusätzlich `bp_item_types.json` im Auge — die Liste dessen, was überhaupt einen Bauplan hat. Sie wird mit den Patches aufgefrischt; kommt etwas dazu, erscheint es als 🔵 **neu im Spiel craftbar**. So bekommt man mit, wenn CIG einen Gegenstand nachreicht, den es vorher schlicht nicht als Bauplan gab.
- **Beobachtungsliste für Wunsch-Gegenstände:** Liegt `%APPDATA%\sc-bp-watcher\watchlist.json`, werden Treffer daraus auffällig in Gold mit ⭐ und eigenem Signalton gemeldet (`<Titel> — jetzt craftbar!`). Format: `{"eintraege": [{"titel": "…", "muster": ["teilstring", …]}]}`, Muster kleingeschrieben, Treffer per Teilstring. Ohne die Datei meldet der Watcher einfach jeden Zuwachs.
- Der Vergleichsstand liegt in `%APPDATA%\sc-bp-watcher\catalog-seen.json` und **überlebt Neustarts** — sonst käme nach jedem Programmstart der halbe Katalog als „neu". Beim allerersten Start wird nur die Basis gesetzt, es wird nichts gemeldet.

### Behoben

- **Breiterziehen brachte nichts:** Die Breite der Liste war mit `312` Pixeln fest verdrahtet (`create_window(..., width=312)`). Wer das Fenster breiter zog, bekam trotzdem denselben schmalen Inhalt — lange Bauplan-Namen blieben abgeschnitten. Die Liste zieht jetzt bei jeder Größenänderung mit; lange Untertitel brechen um, statt am Rand zu verschwinden.
- **Standardgröße** von `341x1098` auf `440x1098` erhöht (rechte Fensterkante bleibt gleich), damit die längeren Meldungen der Katalog-Wache ohne Umbruch passen.

### Hinweise

- Die Katalogdatei wird nur **einmal pro Minute** und auch dann nur bei geändertem Zeitstempel gelesen (`CAT_POLL`) — sie ändert sich ohnehin nur bei Patches.
- Katalog-Zeilen sind reine Meldungen: Sie werden nie auf 🟢 „bestätigt", weil sie nichts mit dem eigenen Freischalt-Stand zu tun haben.
- Der Watcher führt seinen Katalogstand in einer **eigenen** Datei — so nimmt ein zweites Werkzeug auf denselben Daten ihm nicht die Meldung weg.

## v1.2.0 - 2026-07-30

### Hinzugefügt

- **Sofort-Meldung aus der `Game.log`:** Der Watcher liest die Star-Citizen-Log jetzt zusätzlich selbst mit und zeigt einen neuen Bauplan **in Sekunden** an, statt auf den Export des Zusatzprogramms zu warten. Hintergrund: Die Exportdatei wird nur alle paar Minuten neu geschrieben — gemessen am 30.07.2026 lagen zwischen Freischaltung im Spiel (21:23:49) und Export (21:26:24) **2,5 Minuten**. Genau diese Lücke schließt die Log-Mitlesung.
- **Zwei-Stufen-Anzeige:** Frisch aus der Log gemeldete Baupläne stehen als 🟡 **vorläufig** in der Liste; sobald das Zusatzprogramm nachzieht, wird die Zeile auf 🟢 bestätigt und mit dessen Daten aufgefrischt. Die Datei des Zusatzprogramms bleibt die verbindliche Quelle — Art, Size/Grade/Klasse kommen weiterhin aus dem Katalog des Zusatzprogramms.
- **Namens-Abgleich Log ↔ Zusatzprogramm:** Schiffskomponenten stehen im Log mit Zusatz (`7CA 'Nargun' (Civ/3/A)`), beim Zusatzprogramm ohne — der Zusatz wird abgeschnitten (und dient als Rückfall fürs `M/A/1`-Kürzel, falls ein Item nach einem SC-Patch noch nicht im Katalog steht). Echte Namens-Klammern wie `(30 cap)` oder `Singe Cannon (S2)` bleiben unangetastet. Weichen die Übersetzungen ab (gesehen: `(12 Schuss)` im Log vs. `(12 cap)` beim Zusatzprogramm), greift ein Notfall-Abgleich ohne Klammer-Zusatz — aber nur, wenn er eindeutig ist. Geprüft gegen alle 127 vorhandenen Log-Backups: 148 Bauplan-Meldungen, 147 exakte Treffer, der eine Rest über den Notfall-Abgleich.
- **Automatische Log-Findung** über den eingetragenen Installationsordner, ersatzweise über den Lesestand des Zusatzprogramms (`scan-state.json`) oder den Standard-Installationspfad. Spiel-Neustart (rotierte Log) wird erkannt.
- **Statuszeile** zeigt jetzt auch, ob die Log mitgelesen wird: `Überwache 377 BPs · Log ✓ · geprüft 21:26:27`.

### Behoben

- **„Neueste oben" hat nie funktioniert:** Neue Zeilen wurden per `winfo_children()` einsortiert — das ist die Reihenfolge der *Erzeugung*, nicht die im Fenster. Dadurch landete jeder Neuzugang ab dem dritten **unter** den älteren. Jetzt wird `pack_slaves()` genutzt.
- **`MAX_ROWS` war wirkungslos:** Die Einstellung stand in der README, wurde im Code aber nie angewendet — die Liste wuchs unbegrenzt. Jetzt fliegen die ältesten Zeilen über `MAX_ROWS` (Standard 200) raus.
- **Art-Nachschlag frischt sich auf:** Ist ein gerade freigeschaltetes Item noch nicht in `bp_item_types.json`, wird die Datei einmal neu geladen, statt sofort `—` anzuzeigen.

### Hinweise

- Die Log-Mitlesung erkennt die **deutsche** Spielmeldung (`Bauplan erhalten: <Name>: `). Bei anderer Spielsprache greift sie nicht — dann verhält sich das Tool wie bisher (Meldung, sobald das Zusatzprogramm exportiert hat). Weitere Sprachen lassen sich in `LOG_PHRASES` ergänzen.
- Weiterhin nur lesend: die `Game.log` wird ausschließlich gelesen, nie verändert.

## v1.1.0 - 2026-07-19

### Hinzugefügt

- **Size / Grade / Klasse je Bauplan** als Kompakt-Kürzel `Klasse/Grade/Size`, z. B. `M/A/1` (Military · Grade A · Size 1). Kürzel: **M** Military, **S** Stealth, **I** Industrial, **C** Civilian, **K** Competition. Schiffswaffen haben nur Size → `–/–/2`; FPS-Waffen und Rüstung haben nichts davon → kein Kürzel. Datenbasis: Katalog des Zusatzprogramms `catalog\components.ini` + `items_raw.ini`, plus manuelle Korrekturen aus `bp-overrides.json` (Vorrang).
- **Fenster merkt sich Position & Größe:** beim Verschieben, Skalieren und Beenden wird die Lage in `%APPDATA%\sc-bp-watcher\watcher.json` gespeichert und beim nächsten Start wiederhergestellt.

### Geändert

- **Standard-Startposition** ist jetzt der obere Monitor (nicht der Spiel-Monitor) → man tabbt nicht mehr versehentlich aus Star Citizen. Wird über `DEFAULT_GEOM` gesetzt (nur beim allerersten Start relevant, danach greift die gemerkte Position).

## v1.0.3 - 2026-06-29

### Hinzugefügt

- **GitHub-Release** mit der fertigen `SC-BP-Watcher.exe` als Anhang — herunterladen, Doppelklick, läuft (kein Python, kein Selbst-Bauen nötig)

### Geändert

- README: „Fertige `.exe` herunterladen" ist jetzt die **empfohlene** Start-Variante (A); Python (B) und Selbst-Bauen (C) dahinter

## v1.0.2 - 2026-06-29

### Hinzugefügt

- **App-Icon** im Xharig-Stil (dunkler Grund, Xharig-Grün, Scope-Ring mit „neu"-Punkt) — `icon.ico` für die EXE, `assets/icon.png` als Vorschau
- EXE wird jetzt mit dem Icon gebaut (`EXE bauen.bat` → `--icon`)
- Fenster-/Taskleisten-Icon wird auch beim Start als Skript gesetzt (falls `icon.ico` daneben liegt)
- Icon-Generator `make_icon.py` (reproduzierbar; braucht nur Pillow, nicht fürs Tool selbst)

## v1.0.1 - 2026-06-29

### Hinzugefügt

- **Hinweis**, dass SC BP Watcher ein eigenständiges, inoffizielles Zusatz-Tool ist

### Geändert

- Voraussetzungen prominent ganz oben in der README hervorgehoben

## v1.0.0 - 2026-06-29

Erstveröffentlichung.

### Hinzugefügt

- Live-Overlay (randlos, immer im Vordergrund, durchscheinend), das neue Star-Citizen-Baupläne in Echtzeit anzeigt
- Hintergrund-Überwachung von `sc_bp_erledigt.json` (Prüf-Intervall 3 s, eigener Thread)
- Anzeige je Neuzugang: 🟢 Name · Art · Uhrzeit, neueste oben
- Signalton bei jedem neuen Bauplan
- Fenster verschiebbar (Titelleiste) und skalierbar (Griff ◢), Liste leeren (🗑), schließen (✕)
- Art-Anzeige zweisprachig — übernimmt den Wert direkt aus `bp_item_types.json` (deutsch oder englisch)
- Automatische Pfad-Findung über `%APPDATA%`
- Start per `SC-BP-Watcher starten.bat` (ohne Konsolenfenster) oder als eigenständige `.exe` via `EXE bauen.bat`

### Hinweise

- Reines Python-Standardbibliothek-Tool (`tkinter`) — keine Zusatzpakete nötig
- Nur lesend: verändert oder sendet keine Daten
