# VerseKit für Stream Deck: Profile

English: README.md

### Was du wissen musst
Profile für VerseKit 5.14.0 (Profil-Ausgabe 11). Das Plugin bringt sie selbst mit; du musst nichts herunterladen und nichts von Hand importieren.

- **Die Spieltasten gehen über das Spiel.** Was Star Citizen 5.0 als Aktion annimmt, löst das Plugin direkt aus, ohne Tastendruck und auch wenn das Spielfenster nicht vorne ist. Du trägst dafür keine Tasten im Spiel ein.
- **Sie gehen auch ohne VerseKit.** Spielaktionen, Anzeigen aus der Spieltelemetrie und die Sprechtasten gehen direkt aus dem Plugin, auch wenn VerseKit geschlossen ist. Nur die Tasten von VerseKit selbst (Seiten öffnen, Overlay, Hauptfenster und Ähnliches) brauchen VerseKit.
- **Nur die Sprechtasten sind ein echter Tastendruck**, damit das Mikrofon beim Drücken aufgeht und nicht erst beim Loslassen.
- **Profil über VerseKit.** „Stream Deck einrichten“ in VerseKit installiert das Plugin, und das Plugin bietet jedem angeschlossenen Stream Deck sein eigenes Profil an: Die Stream-Deck-Software fragt „Profil installieren?“, bei mehreren Geräten eins nach dem anderen. Jedes mitgelieferte Profil trägt die VerseKit-Version im Namen.
- **Die Freigabe fürs Spiel** fragt „Einrichten“ ab: VerseKit schreibt die zwei Zeilen für die Spieltelemetrie und das Auslösen von Aktionen nach deinem Ja selbst in die `user.cfg`. Du musst die Datei nicht anfassen.
- **Sieben Farben.** Die Taste „Farbe“ schaltet die Hauptfarben durch (mit Bernstein); Warnungen bleiben orange, bei Bernstein werden sie gelb, Rot bleibt Rot.
- **Zurück zu deinem eigenen Profil:** mit der Taste „Zurück“ im VerseKit-Profil. Du musst nichts einstellen. Beim Stream Deck + XL, XL und Mobile liegt sie auf der Seite „VerseKit“ (Übersicht) in der oberen Reihe. Beim MK.2, Neo, Plus und Mini liegt sie rechts auf der Seite mit „Karte“ und „mobiGlas“, die es in jedem Bereich gibt.
- **Vom eigenen Profil ins VerseKit-Profil:** Zieh die Taste „VerseKit-Profil öffnen“ aus der Kategorie VerseKit auf dein eigenes Profil, auch als Schritt einer Multi-Aktion. Mit „Zurück“ kommst du wieder auf dein Profil.
- Auf der Unterseite „Mehr“ der Seite VerseKit öffnen „Webseite“ und „GitHub“ die Webseite und das GitHub-Projekt im Browser, „Anleitung“ die Stream-Deck-Seite der VerseKit-Webseite mit dieser Anleitung und „Fragen“ deren Abschnitt mit den häufigen Fragen.

### Welches Profil für welches Gerät?
Das Plugin bietet jedem Gerät sein eigenes Profil an, in der Sprache von VerseKit (Deutsch oder Englisch). Wähle dein Gerät, dann siehst du, was es trägt.

| Gerät | Das trägt das Profil |
|---|---|
| Stream Deck XL (8 × 4 Tasten) | Seiten nach Aufgabe mit Wertetasten, Warnlampen und Schaltern. |
| Stream Deck Mobile auf iPad oder iPhone (8 × 4 Tasten) | Dieselben Seiten wie beim XL. |
| Stream Deck MK.2 und Standard (15 Tasten) | Die Seiten nach Aufgabe; was auf eine Seite nicht passt, steht auf Folgeseiten. |
| Stream Deck Neo (8 Tasten) | Die Seiten nach Aufgabe; die Taste oben links blättert durch die Seiten einer Aufgabe. |
| Stream Deck Mini (6 Tasten, nur die wichtigsten Tasten) | Die wichtigsten Tasten; die Taste oben links blättert durch die Seiten einer Aufgabe. |
| Stream Deck + (8 Tasten und 4 Drehregler) | Die Seiten des Neo und vier Drehregler auf jeder Seite. |
| Stream Deck + XL (9 × 4 Tasten und 6 Drehregler) | Die Tasten des XL in den Spalten 1 bis 8, dazu eine neunte Spalte und die sechs Drehregler (Abschnitt „Stream Deck + XL“ unten). |

Das Stream Deck + XL ist ein anderes Gerät als das Stream Deck XL. Noch nicht an jedem Gerät erprobt; melde Probleme mit Gerät und Sprache bitte im Discord.

### Einrichten
1. **„Stream Deck einrichten“ in VerseKit anklicken** (Seite „Tasten & Stream Deck“). VerseKit installiert das Plugin.
2. **Profil installieren:** Die Stream-Deck-Software fragt für jedes angeschlossene Gerät „Profil installieren?“. Sag ja. Ein Gerät, das du später ansteckst, bekommt sein Profil mit „Profil installieren“ in seiner Zeile.
3. **Freigabe geben:** „Einrichten“ fragt, ob VerseKit die Zeilen für die Spieltelemetrie und das Auslösen von Aktionen in die `user.cfg` schreiben darf. Klick auf „Jetzt einschalten“. Läuft das Spiel gerade, trägt VerseKit sie nach dem Beenden ein. Sie gelten ab dem nächsten Start des Spiels. Fehlen sie, steht ein Hinweis mit demselben Knopf auf „Tasten & Stream Deck“ › „Stream Deck“.
4. **Mit dem Spiel öffnen:** Das Profil ist mit `StarCitizen.exe` verknüpft und öffnet sich mit dem Spiel. Springt das Deck beim Fensterwechsel außerhalb des Spiels zu einem anderen Profil, ist eines deiner eigenen Profile für alle Programme als „Standard“ gesetzt; nimm „Standard“ dort heraus oder wähle VerseKit von Hand.

**Mehrere Stream Decks:** „Einrichten“ bietet jedem angeschlossenen Gerät sein Profil nacheinander an; ein später angestecktes Gerät bekommt es mit „Profil installieren“ in seiner Zeile.

![Der Hinweis in VerseKit mit dem Knopf „Jetzt einschalten“ (zu Schritt 3)](https://versekit.xharig.com/assets/streamdeck/freigabe.png)

### Tasten und Regler selbst ändern
Du kannst jede Taste und jeden Regler ändern. Das machst du im Stream-Deck-Programm auf deinem Rechner, nicht in VerseKit. Du brauchst dafür keine Vorkenntnisse: Jeder Schritt unten ist eine Handlung.

#### 1. Das neue Profil nach einem Update finden
1. Öffne das Stream-Deck-Programm auf deinem Rechner.
2. Oben links steht groß dein Gerät, direkt darunter das Profil, beide mit einem Pfeil zum Aufklappen. Hast du mehrere Geräte, wähle zuerst dein Gerät. Klicke dann auf den Pfeil beim Profil.
3. Suche das Profil, das mit „VerseKit“ beginnt und die neue Version trägt, zum Beispiel „VerseKit Plus XL 5.14“. Das Programm lässt dein altes Profil stehen und legt das neue daneben. Gibt es den Namen schon, trägt das neue einen Zusatz wie „Kopie“.
4. Probiere das neue Profil aus. Deine eigenen Änderungen stehen nur im alten.
5. Lösche das alte erst, wenn dir das neue gefällt: Klicke auf den Pfeil beim Profil, wähle „Profile bearbeiten …“ und lösche dort das alte Profil. Das Programm fragt nach („Möchtest du dieses Profil wirklich löschen?“), bestätige es.

![Oben links im Stream-Deck-Programm: Gerätename, darunter die aufgeklappte Liste der Profile, darin zwei von VerseKit](https://versekit.xharig.com/assets/streamdeck/anleitung-profil.png)

Die Bilder zeigen das Stream-Deck-Programm auf Deutsch.

#### 2. Eine Taste hinzufügen
1. Wähle rechts oben im Stream-Deck-Programm den Reiter „Aktionen“. Darunter steht ein Suchfeld mit der Liste der Aktionen.
2. Wähle unter dem Suchfeld den Umschalter „Tasten“. Als Beispiel tippst du „crime“ ins Suchfeld: Die Taste „CrimeStat“ erscheint. Steht dort „Dials“, bleibt die Liste leer, weil „CrimeStat“ nur eine Taste ist. Findest du eine Aktion nicht, schau, ob „Tasten“ oder „Dials“ gewählt ist.
3. Ohne Suche klappst du die Gruppe „VerseKit“ auf. Dort stehen alle Tasten von VerseKit, zum Beispiel „Seite wechseln“, „Spielaktion“, „Emote“ und „Telemetriewert“.
4. Ziehe die Aktion (im Beispiel „CrimeStat“) mit der Maus auf ein leeres Feld deines Geräts.
5. Klicke die Taste an, wenn du etwas einstellen willst. Die Einstellungen stehen dann unten, oben das Feld „Titel“. Solange keine Taste angeklickt ist, steht dort „Wähle eine Taste zum Konfigurieren der Action.“

#### 3. Eine Taste tauschen, verschieben, löschen
1. Zum Löschen: Klicke die Taste an und dann unten rechts neben dem Namen der Aktion auf den Papierkorb. Das Programm kann nachfragen („Möchtest du diese Aktion wirklich löschen?“), bestätige es. Das Feld ist danach leer.
2. Ein zweiter Weg zum Löschen: Klicke die Taste mit der rechten Maustaste an und wähle „Löschen“. Dort stehen auch „Ausschneiden“, „Kopieren“ und „Duplizieren“.
3. Zum Tauschen: Ziehe danach die neue Aktion auf das leere Feld.
4. Zum Verschieben: Ziehe die Taste auf ein anderes Feld.
5. Zum Zurückholen: Dein altes Profil behält deine alte Belegung. Die Werksbelegung holst du in VerseKit auf der Seite „Tasten & Stream Deck“ mit „Profil installieren“ in der Zeile deines Geräts zurück. Die Stream-Deck-Software fragt dann, ob das Profil installiert werden soll.

#### 4. Einen Regler belegen (Stream Deck + und + XL)
1. Wähle rechts oben im Stream-Deck-Programm den Reiter „Aktionen“ und unter dem Suchfeld den Umschalter „Dials“ (die Regler).
2. Auf „Dials“ erscheinen nur Aktionen für Regler. Findest du eine Aktion nicht, schau, ob „Tasten“ oder „Dials“ gewählt ist: Eine reine Taste wie „CrimeStat“ steht dort nicht.
3. Ziehe eine Aktion aus der Gruppe „VerseKit“ auf einen Regler. Es erscheinen nur die Aktionen, die ein Regler kann: „Pilot“, „Auftragskarte“, „Navigation“, „Instrumente“, „Spielaktion“, „Emote“, „Telemetriewert“ und weitere.
4. Klicke den Regler an. Die Einstellungen stehen unten.
5. Bei „Pilot“, „Auftragskarte“, „Navigation“ und „Instrumente“ wähle bei „Reiter beim Start“, welcher Reiter zuerst erscheint.
6. Im Betrieb wechseln Drehen und Tippen auf das Feld den Reiter, Drücken ändert die Darstellung.

![Die Liste der Aktionen auf „Dials“ mit der aufgeklappten Gruppe „VerseKit“](https://versekit.xharig.com/assets/streamdeck/anleitung-regler-liste.png)

![Die Einstellungen des Reglers „Pilot“ mit „Reiter beim Start“](https://versekit.xharig.com/assets/streamdeck/anleitung-regler-einstellungen.png)

Die Bilder zeigen das Stream-Deck-Programm auf Deutsch.

#### 5. Die Seite wechseln und eine Spielaktion wählen
1. Eine neue Seite legst du mit dem Pluszeichen unter dem Gerät an.
2. Ziehe für einen Seitenwechsel die Aktion „Seite wechseln“ auf eine Taste und klicke die Taste an.
3. Wähle bei „Seite“ die Seite, auf die die Taste springen soll.
4. Ziehe für eine Taste des Spiels die Aktion „Spielaktion“ auf eine Taste und klicke sie an.
5. Tippe bei „Spielaktion“ in das Feld „Suchen …“ und wähle dann unter „Aktion wählen“ die Aktion des Spiels.
6. Du brauchst für die Aktion keine Taste im Spiel: Das Plugin löst sie direkt über das Spiel aus. Steht auf der Taste „FREIGABE FEHLT“, folge Abschnitt 7.

#### 6. Dein eigenes Bild behalten
1. Gib der Taste im Stream-Deck-Programm dein eigenes Bild.
2. Klicke die Taste an.
3. Schalte unten „Eigenes Bild behalten“ ein.
4. VerseKit malt diese Taste nun nicht mehr: Dein Bild bleibt, Symbol, Name und Zustand zeigt VerseKit dort nicht mehr.

#### 7. Die Aktionen im Spiel erlauben
Die Tasten für Spielaktionen gehen über die Spieltelemetrie. Steht auf einer Taste „FREIGABE FEHLT“ oder tut sie nichts, gehst du so vor:

1. Klicke in VerseKit auf „Tasten & Stream Deck“ › „Stream Deck“ auf „Jetzt einschalten“.
2. Beende das Spiel und starte es neu.
3. Tut sich weiter nichts: Drücke im Spiel Esc und wähle „Optionen“.
4. Öffne den Reiter „Komms, FOIP, VR & Head-Tracking“ (englisch „Comms, FOIP, VR & Head Tracking“).
5. Stelle ganz unten „Spieltelemetrie-Aktionen“ („Game Telemetry Actions“) auf „Ja“.

#### 8. Farben ändern
Es gibt zwei Wege: die Taste „Farbe“ am Gerät für die schnelle Wahl und die Einstellungen im Stream-Deck-Programm für alles Genaue.

Schnell am Gerät:

1. Drücke „VerseKit“ (beim Stream Deck + XL unten links). Ein zweiter Druck führt auf die Seite „Mehr“. Auf den anderen Geräten liegt die Taste ebenfalls auf der Seite „Mehr“ im Bereich VerseKit.
2. Drücke „Farbe“ (beim Stream Deck + XL oberste Reihe, vierte Taste von links). Jeder Druck schaltet alle VerseKit-Tasten und Regler eine Farbe weiter: Grün, Blau, Türkis, Violett, Pink, Weiß, Bernstein.
3. Hast du die Taste gelöscht, ziehst du „Farbe wählen“ aus der Gruppe „VerseKit“ auf ein leeres Feld.

Genau im Stream-Deck-Programm:

1. Klicke eine VerseKit-Taste oder einen Regler an und scrolle in den Einstellungen unten nach unten bis zu den Farben.
2. „Farbe dieser Taste“: „Eigene Farbe“ färbt nur diese eine, „Wie alle Tasten“ nimmt es zurück.
3. „Farben aller Tasten“: Wähle „Bunt (je Art, wie die Profile)“, „Eine Farbe für alle“ oder „Je Art selbst wählen“. Darunter klickst du ein Farbfeld an, das letzte Feld öffnet die freie Farbwahl.
4. Solange du noch nie etwas gewählt hast, zeigt die Auswahl „Bunt“, obwohl alle Tasten grün sind. Willst du wirklich bunt, wähle erst „Eine Farbe für alle“ und dann „Bunt“.

Was gilt:

- Die eigene Farbe einer Taste geht immer vor.
- Die Taste „Farbe“ und „Farben aller Tasten“ ändern dieselbe Einstellung, die letzte Wahl gilt. Die Taste stellt dabei auf „Eine Farbe für alle“.
- Bei „Eine Farbe für alle“ bekommen auch die sonst roten Waffentasten diese Farbe. Gelb für Warnungen und Rot für Fehler bleiben immer.
- Tasten des Stream-Deck-Programms selbst (Seitenwechsel, Tastenkürzel, Webseiten) behalten ihr Bild.

![Die Einstellungen „Farbe dieser Taste“ und „Farben aller Tasten“ mit den Farbfeldern](https://versekit.xharig.com/assets/streamdeck/anleitung-farben.png)

Das Bild zeigt das Stream-Deck-Programm auf Deutsch.

### Sprechtasten
Die Sprechtasten drücken die Taste, die in deiner Tastenbelegung des Spiels für die Aktion steht. Sonst trägst du nichts ein: Alle anderen Aktionen, auch die Gesten, nimmt das Spiel über seine Telemetrie an, dafür musst du im Spiel keine Tasten eintragen.

### Stream Deck + XL
In den Spalten 1 bis 8 liegen die Tasten des XL, neu sind die neunte Spalte und die sechs Drehregler (links drehen, rechts drehen, drücken; der Streifen jedes Reglers sagt, was er tut).

Die Regler: Pilot, Ort, Auftrag, Instrumente, Schiff, Leistung, VerseKit und auf der Seite Körper die Vitalwerte. Regler, die nur etwas anzeigen, lösen nie eine Spielaktion aus. Noch nicht an jedem Gerät erprobt: ob die Regler links und rechts richtig herum schicken und ob das Drücken des Reglers ankommt. Melde es bitte, wenn etwas vertauscht ist.

### Wo bin ich?
Auf dem Stream Deck + XL wechseln die Bereiche links (Flug, Arbeit, Zu Fuß, VerseKit) zwischen den Seitengruppen. Auf den kleineren Geräten blättert die Taste oben links durch die Seiten einer Aufgabe. Die Version des Profils steht im Namen des Profils in der Stream-Deck-Software.

### Häufige Fragen

#### Wo sind die neuen Tasten und Regler nach dem Update?
Das Stream-Deck-Programm ändert dein altes Profil nicht. Die neuen Tasten und Regler stehen im neuen Profil, das mit „VerseKit“ beginnt und neben dem alten liegt. Wähle es oben links im Stream-Deck-Programm. Deine eigenen Änderungen bleiben im alten Profil, bis du es löschst.

[Das neue Profil finden, Schritt für Schritt](https://versekit.xharig.com/streamdeck/#selbst-aendern)

#### Wie tausche ich eine Taste?
Öffne das Stream-Deck-Programm, klicke die Taste an und dann unten rechts auf den Papierkorb (oder Rechtsklick › „Löschen“). Ziehe danach die neue Aktion aus der Gruppe „VerseKit“ auf das leere Feld. Findest du eine Aktion nicht, schau unter dem Suchfeld, ob „Tasten“ oder „Dials“ gewählt ist: Eine Taste wie „CrimeStat“ erscheint auf „Dials“ nicht.

[Tasten und Regler selbst ändern](https://versekit.xharig.com/streamdeck/#selbst-aendern)

#### Eine Taste tut im Spiel nichts
Prüfe der Reihe nach: Läuft die Stream-Deck-Software? Ist das Plugin installiert („Stream Deck einrichten“ in VerseKit)? Ist die Freigabe fürs Spiel gegeben (Hinweis „Jetzt einschalten“ in VerseKit, danach das Spiel neu starten)? Steht auf der Taste „FREIGABE FEHLT“ oder ein Stecker-Symbol (siehe unten)?

#### Wie komme ich zu meinem eigenen Profil zurück?
Drück die Taste „Zurück“. Sie ist die Aktion „Profil wechseln“ der Stream-Deck-Software ohne Ziel und liegt fertig im VerseKit-Profil. Willst du immer auf ein bestimmtes Profil, klick die Taste in der Stream-Deck-Software an und wähle es bei „Profil“ aus.

#### Was passiert, wenn ich Star Citizen beende?
Zurück zu deinem Profil kommst du mit der Taste „Zurück“. Beim Betreten des Profils öffnet sich die Seite „Zu Fuß“, im laufenden Spiel die Seite deines Sitzes, wenn VerseKit ihn kennt und die automatischen Seiten an sind.

#### Ich habe mehrere VerseKit-Profile
Die Stream-Deck-Software legt ein neues Profil neben das alte, und ein Plugin darf weder Profile löschen noch vom Spiel lösen. Lösche alte VerseKit-Profile selbst in der Stream-Deck-Software, sonst kann beim Spielstart das alte erscheinen. Der Name des neuen Profils trägt die VerseKit-Version, die es installiert hat.

#### Auf einer Taste steht „FREIGABE FEHLT“
Star Citizen nimmt die Aktion von VerseKit vielleicht noch nicht an. In VerseKit auf „Tasten & Stream Deck“ › „Stream Deck“ auf „Jetzt einschalten“ klicken und das Spiel neu starten.

![Der Hinweis in VerseKit mit dem Knopf „Jetzt einschalten“](https://versekit.xharig.com/assets/streamdeck/freigabe.png)

#### Auf einer Taste ist ein Stecker-Symbol
Die Taste braucht VerseKit im Betrieb (die Tasten von VerseKit selbst: Seiten, Overlay, Hauptfenster, Mining Scanner). Starte VerseKit. Bleibt der Stecker, klicke in VerseKit auf „Tasten & Stream Deck“ noch einmal auf „Stream Deck einrichten“.

#### Das iPad zeigt alte Tastenbilder
Wechsle das Profil einmal und zurück. Hilft das nicht, schließe die Stream-Deck-App auf dem iPad und öffne sie neu, und prüfe, ob der Computer im selben Netz ist.

#### Warum feuern keine Waffen über das Deck?
Das Deck löst Aktionen des Spiels aus, keine Mausklicks. Das Feuern liegt im Spiel auf der Maus und ist deshalb nicht auf dem Deck.

#### Kann ich Tasten selbst ändern?
Ja, in der Stream-Deck-Software am Computer. Deine Änderungen wandern nicht in ein neues Profil: Das alte Profil bleibt in der Liste. Exportiere dein geändertes Profil (Zahnrad › Profile › Rechtsklick › Exportieren), dann hast du es jederzeit wieder.

#### Geht das auch auf Mac oder Linux?
Die Profile und das Plugin sind für Windows gebaut und dort erprobt.

#### Wie bekomme ich das Profil auf weitere Stream Decks?
In VerseKit hat Einstellungen › Tasten & Stream Deck › Stream Deck für jedes Gerät, für das es ein fertiges Profil gibt, den Knopf „Profil installieren“, auch wenn es gerade nicht angeschlossen ist. Die Stream-Deck-App fragt dann, ob das Profil installiert werden soll.

### Das neue Layout (seit Profil-Ausgabe 8)
Das Plugin bietet jedem Stream Deck ein neu aufgebautes Profil an (Stream-Deck-Software: „Profil installieren?“). Dein altes Profil bleibt in der Liste, bis du es löschst; nichts wird überschrieben.
- **Seiten nach Aufgabe:** Flug, Kampf, Bergbau, Bergung, Scannen, Schiff, Geschütz, Fahrzeug und Körper. Das Deck wechselt mit, wenn du den Sitz wechselst, und, wenn du es in VerseKit (Tasten & Stream Deck) einschaltest, auch mit der Arbeitsart (Flug, Kampf, Scannen, Bergbau, Bergung).
- **Werte, Lampen und Schalter:** Wertetasten zeigen eine Zahl, einen Balken, einen Ring oder eine Skala; fehlt ein Wert, steht ein Strich, nie eine Null. Warnlampen wechseln bei Warnung und Gefahr die Farbe. Schalter folgen dem Stand im Spiel; wo das Spiel keinen Stand liefert, ist die Taste eine reine Aktionstaste.
- **Regler (Stream Deck + und + XL):** Pilot, Ort, Auftrag, Instrumente, Schiff, Leistung, VerseKit und auf der Seite Körper die Vitalwerte (Alle, Sauerstoff, Hunger/Durst, Temperatur). Regler, die nur etwas anzeigen, lösen nie eine Spielaktion aus.
- **Kleinere Geräte:** Was nicht auf eine Seite passt, steht auf Folgeseiten („Name 2“); alles, was dein altes Profil hatte, steht auf den Seiten „Weitere Aktionen“. Auf Neo, Plus und Mini blättert die Taste oben links durch die Seiten einer Aufgabe.
- **Regler Leistung:** Ein kurzer Druck dreht zum nächsten Reiter, ein langer Druck führt die Aktion des Reiters aus, Drehen stellt die Leistung des Reiters ein.
- Noch nicht an jedem Gerät erprobt. Melde Probleme mit Gerät und Sprache bitte im Discord.

### Update-Verlauf

#### 5.14.0 (Profil-Ausgabe 11)
- Startet Star Citizen, wechselt das Deck von selbst auf das VerseKit-Profil. Die neue Taste „Zurück“ bringt dich wieder auf dein eigenes Profil. Das Profil wird dir noch einmal angeboten; das alte bleibt erhalten.
- Neue Taste „VerseKit-Profil öffnen“ für dein eigenes Profil: Von dort geht es ins VerseKit-Profil und mit „Zurück“ wieder zurück.
- Mini, Neo, MK.2 und XL haben jetzt auch die Tasten, die dort fehlten, zum Beispiel Scan-Winkel, Salvage-Modifier, Haltung und Rolle.
- Die CrimeStat-Taste und der Regler Pilot zeigen die Stufe („CS 1“ bis „CS 5“), das Schiff-Feld Hersteller und Waffen, das Auftragsfeld die Belohnung.
- Die Abfragen beim Einrichten kommen nicht mehr doppelt und nennen das Gerät; die Profile tragen den Gerätenamen.
- Die Finanz-Tasten heißen „Ergebnis heute“ und „Ergebnis Woche“ und zeigen dieselbe Zahl wie VerseKit.

#### 5.13.0 (Profil-Ausgabe 8)
- Neues Layout für alle Stream Decks (Seiten nach Aufgabe, Wertetasten, Warnlampen, Schalter, Regler für Pilot, Ort, Schiff, Leistung, VerseKit und Vitalwerte). Das Profil wird dir noch einmal angeboten; das alte bleibt erhalten.
- Die Tasten gehen direkt über das Spiel (193 Spielaktionen zur Auswahl) und laufen auch ohne VerseKit; nur die Sprechtasten bleiben ein Tastendruck.
- Die Spieltelemetrie kann von einem anderen PC kommen; „Einrichten“ schreibt die Freigabe nach deinem Ja in die `user.cfg`.
- Bernstein als siebte Hauptfarbe; Namen und der Kontostand auf den Reglern lesen sich besser.
- Türschloss, Boost und Schalterstände zeigen den Stand im Spiel.
- Der Regler Leistung blättert mit einem kurzen Druck durch seine Reiter, Radar und Lebenserhaltung eingeschlossen.
- Das Deck kann auch deiner Arbeitsart folgen.

#### 5.12.0 (Profil-Ausgabe 5)
- Vier Regler mit Reitern (Pilot, Auftragskarte, Navigation, Instrumente): Das Stream Deck + XL bekommt die Seite „Regler“, das Stream Deck + ein eigenes Profil mit den Seiten des Neo und den vier Reglern auf jeder Seite. Beide Profile werden dir noch einmal angeboten.
- Licht, Türen, die Landeanfrage und das Fahrwerk gehen auf Wunsch über die Spieltelemetrie, nur wenn du die Taste selbst drückst. Dafür muss im Spiel „Spieltelemetrie-Aktionen“ auf Ja stehen.
- Neue Taste „CrimeStat“ und Spielsymbole für die Telemetrie.

#### 5.7.0 (bis Profil-Ausgabe 4)
- Freie Farben (bunt, eine Farbe, je Art oder je Taste), größere Schrift, eine Seite „Telemetrie“ und Tasten, die mit dem Stand die Farbe wechseln.
- Erste Fassung: Profile für Stream Deck Mini, Neo, MK.2, XL, + XL und Mobile, je auf Deutsch und Englisch; das VerseKit-Plugin öffnet Seiten in VerseKit und zeigt den Zustand von Overlay, Hauptfenster und Mining Scanner.

### Rückmeldung
Melde Fehler, fehlende Tasten oder Wünsche im VerseKit-Discord, am besten mit Gerät, Profilsprache und einem Bild.
