# VerseKit für Stream Deck: Profile

English: README.md

### Was du wissen musst
Profile für VerseKit 5.13.0 (Profil-Ausgabe 8). Das Plugin bringt sie selbst mit; du musst nichts herunterladen und nichts von Hand importieren.

- **Die Spieltasten gehen über das Spiel.** Was Star Citizen 5.0 als Aktion annimmt, löst das Plugin direkt aus, ohne Tastendruck und auch wenn das Spielfenster nicht vorne ist. Du trägst dafür keine Tasten im Spiel ein.
- **Sie gehen auch ohne VerseKit.** Spielaktionen, Anzeigen aus der Spieltelemetrie und die Sprechtasten gehen direkt aus dem Plugin, auch wenn VerseKit geschlossen ist. Nur die Tasten von VerseKit selbst (Seiten öffnen, Overlay, Hauptfenster und Ähnliches) brauchen VerseKit.
- **Nur die Sprechtasten sind ein echter Tastendruck**, damit das Mikrofon beim Drücken aufgeht und nicht erst beim Loslassen.
- **Profil über VerseKit.** „Stream Deck einrichten“ in VerseKit installiert das Plugin, und das Plugin bietet jedem angeschlossenen Stream Deck sein eigenes Profil an: Die Stream-Deck-Software fragt „Profil installieren?“, bei mehreren Geräten eins nach dem anderen. Jedes mitgelieferte Profil trägt die VerseKit-Version im Namen.
- **Die Freigabe fürs Spiel** fragt „Einrichten“ ab: VerseKit schreibt die zwei Zeilen für die Spieltelemetrie und das Auslösen von Aktionen nach deinem Ja selbst in die `user.cfg`. Du musst die Datei nicht anfassen.
- **Sieben Farben.** Die Taste „Farbe“ schaltet die Hauptfarben durch (mit Bernstein); Warnungen bleiben orange, bei Bernstein werden sie gelb, Rot bleibt Rot.
- **Zurück zu deinem eigenen Profil:** mit der Taste, die du in deinem Profil dafür belegt hast, zum Beispiel deine Main-Taste. Ein langer Druck auf die Taste „VerseKit“ ist kein Rückweg (siehe die Fragen unten).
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

### Sprechtasten
Die Sprechtasten drücken die Taste, die in deiner Tastenbelegung des Spiels für die Aktion steht. Sonst trägst du nichts ein: Alle anderen Aktionen, auch die Gesten, nimmt das Spiel über seine Telemetrie an, dafür musst du im Spiel keine Tasten eintragen.

### Stream Deck + XL
In den Spalten 1 bis 8 liegen die Tasten des XL, neu sind die neunte Spalte und die sechs Drehregler (links drehen, rechts drehen, drücken; der Streifen jedes Reglers sagt, was er tut).

Die Regler: Pilot, Ort, Auftrag, Instrumente, Schiff, Leistung, VerseKit und auf der Seite Körper die Vitalwerte. Regler, die nur etwas anzeigen, lösen nie eine Spielaktion aus. Noch nicht an jedem Gerät erprobt: ob die Regler links und rechts richtig herum schicken und ob das Drücken des Reglers ankommt. Melde es bitte, wenn etwas vertauscht ist.

### Wo bin ich?
Auf dem Stream Deck + XL wechseln die Bereiche links (Flug, Arbeit, Zu Fuß, VerseKit) zwischen den Seitengruppen. Auf den kleineren Geräten blättert die Taste oben links durch die Seiten einer Aufgabe. Die Version des Profils steht im Namen des Profils in der Stream-Deck-Software.

### Häufige Fragen

#### Eine Taste tut im Spiel nichts
Prüfe der Reihe nach: Läuft die Stream-Deck-Software? Ist das Plugin installiert („Stream Deck einrichten“ in VerseKit)? Ist die Freigabe fürs Spiel gegeben (Hinweis „Jetzt einschalten“ in VerseKit, danach das Spiel neu starten)? Steht auf der Taste „FREIGABE FEHLT“ oder ein Stecker-Symbol (siehe unten)?

#### Wie komme ich zu meinem eigenen Profil zurück?
Mit einer Taste deines eigenen Profils, die dorthin wechselt, zum Beispiel deine Main-Taste mit der Aktion „Profil wechseln“ der Stream-Deck-Software. Ein Plugin darf deine eigenen Profile weder sehen noch nennen. Es kann nur nach „dem vorigen“ fragen, und das kennt die Stream-Deck-Software nur, wenn das Plugin selbst zum VerseKit-Profil gewechselt hat. Hast du von Hand gewechselt, gibt es keins. Ein langer Druck auf die Taste „VerseKit“ ist deshalb kein verlässlicher Rückweg.

#### Was passiert, wenn ich Star Citizen beende?
Das Plugin fragt beim Spielende nach dem vorigen Profil. Bist du von Hand ins VerseKit-Profil gekommen, kennt die Stream-Deck-Software kein voriges Profil, und das VerseKit-Profil bleibt stehen; wechsle mit deiner eigenen Main-Taste zurück. Beim Betreten des Profils öffnet sich die Seite „Zu Fuß“, im laufenden Spiel die Seite deines Sitzes, wenn VerseKit ihn kennt und die automatischen Seiten an sind.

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
In VerseKit hat Einstellungen › Tasten & Stream Deck › Stream Deck je angeschlossenem Gerät eine Zeile mit dem Knopf „Profil installieren“, auch für ein später angestecktes. Die Stream-Deck-App fragt dann, ob das Profil installiert werden soll.

### Das neue Layout (Profil-Ausgabe 8)
Das Plugin bietet jedem Stream Deck ein neu aufgebautes Profil an (Stream-Deck-Software: „Profil installieren?“). Dein altes Profil bleibt in der Liste, bis du es löschst; nichts wird überschrieben.
- **Seiten nach Aufgabe:** Flug, Kampf, Bergbau, Bergung, Scannen, Schiff, Geschütz, Fahrzeug und Körper. Das Deck wechselt mit, wenn du den Sitz wechselst, und, wenn du es in VerseKit (Tasten & Stream Deck) einschaltest, auch mit der Arbeitsart (Flug, Kampf, Scannen, Bergbau, Bergung).
- **Werte, Lampen und Schalter:** Wertetasten zeigen eine Zahl, einen Balken, einen Ring oder eine Skala; fehlt ein Wert, steht ein Strich, nie eine Null. Warnlampen wechseln bei Warnung und Gefahr die Farbe. Schalter folgen dem Stand im Spiel; wo das Spiel keinen Stand liefert, ist die Taste eine reine Aktionstaste.
- **Regler (Stream Deck + und + XL):** Pilot, Ort, Auftrag, Instrumente, Schiff, Leistung, VerseKit und auf der Seite Körper die Vitalwerte (Alle, Sauerstoff, Hunger/Durst, Temperatur). Regler, die nur etwas anzeigen, lösen nie eine Spielaktion aus.
- **Kleinere Geräte:** Was nicht auf eine Seite passt, steht auf Folgeseiten („Name 2“); alles, was dein altes Profil hatte, steht auf den Seiten „Weitere Aktionen“. Auf Neo, Plus und Mini blättert die Taste oben links durch die Seiten einer Aufgabe.
- **Regler Leistung:** Ein kurzer Druck dreht zum nächsten Reiter, ein langer Druck führt die Aktion des Reiters aus, Drehen stellt die Leistung des Reiters ein.
- Noch nicht an jedem Gerät erprobt. Melde Probleme mit Gerät und Sprache bitte im Discord.

### Update-Verlauf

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
