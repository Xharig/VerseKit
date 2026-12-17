# Prüfliste: alle 84 Bausteine der alten Übersicht und ihr Platz

Quelle: Bestandsaufnahme vom 10.12.2026 (Stand `rust` 1140302a9). Je Nummer gibt es in
`seite.test.mjs` den Test „Punkt N“; „✔“ heißt, er läuft grün (`node --test`).

| Nr | alt | neu (Seite › Karte) | Test | ok |
|---|---|---|---|---|
| 1 | Link „Zum Inhalt springen“ | Kopf | Link in der Hülle | ✔ |
| 2 | Marke „VerseKit Statistik“ | Kopf | Marke in der Hülle | ✔ |
| 3 | Zeitraum-Knöpfe 7 / 30 / 90 Tage | Kopf | drei Knöpfe vorhanden | ✔ |
| 4 | Zeitraum „eigener“ (von, bis, „Zeigen“; max. 400 Tage) | Kopf | Felder erscheinen, Grenzen 400 Tage und gestern | ✔ |
| 5 | Knopf „Aktualisieren“ | Kopf | Klick lädt die Seite neu | ✔ |
| 6 | Filter Plattform | Kopf | Auswahl wirkt | ✔ |
| 7 | Filter Version | Kopf | Auswahl wirkt | ✔ |
| 8 | Hinweis „Sprache lässt sich nicht filtern“ | Kopf + Nutzung › Sprache und Übersetzung | Hinweis an beiden Stellen | ✔ |
| 9 | Zeile Zeitraum und Vergleichszeitraum | Kopf | Wortlaut der Zeile | ✔ |
| 10 | Stand-Zeile mit Fehlertexten | Kopf | Stand, „Anmeldung abgelaufen“, „Laden fehlgeschlagen“ | ✔ |
| 11 | Neuladen alle 10 Minuten | unverändert | Intervall 600000 ms | ✔ |
| 12 | Neuzeichnen bei Größenänderung und Aufklappen | alle Kurven (Aufklappen zeichnet die Seite neu) | resize-Handler und Breitenvergleich | ✔ |
| 13 | Fußnote „Gezählt wird ohne Kennung“ | Fuß | Text in der Hülle | ✔ |
| 14 | Zugriffsprüfung (Cloudflare Access) | unverändert (Worker) | verifyAccess im Worker, eigene Tests in worker.test.mjs | ✔ |
| 15 | Kachel mit Pfeil und „Was heißt das?“ | Auf einen Blick + Kennzahlen | Pfeil und Satz | ✔ |
| 16 | Aufklapper „So wird gezählt“ | jede Karte, Knopf oben rechts | Text erst nach Klick, aria-expanded | ✔ |
| 17 | Hinweis „Filter greift hier nicht“ | jede Karte ohne Filterwirkung | alle übrigen Seiten mit gewähltem Filter | ✔ |
| 18 | Liniendiagramm mit Tipp und Hilfslinie | Kurven-Karten | Überfahren und Verlassen | ✔ |
| 19 | Versionsmarken in Kurven | Kurven-Karten | Marken und Legende | ✔ |
| 20 | Balkenliste mit „Alle zeigen (N)“ | alle Listen | Knopf mit Zahl (eigener Test: auf und zu, Fokus) | ✔ |
| 21 | Kachel „Nutzen es Leute?“ | Wachstum › Nutzer und Neue | Kachel und Zeitraumsatz | ✔ |
| 22 | Kachel „Kommen neue dazu?“ | Wachstum › Nutzer und Neue | Kachel | ✔ |
| 23 | Kachel „Bleiben sie?“ | Wachstum › Nutzer und Neue | Hauptzahl „kam in Woche 2 wieder“, ohne Tageszahl | ✔ |
| 24 | Kachel „Reichweite“ | Wachstum › Nutzer und Neue | Kachel und Satz | ✔ |
| 25 | Zeile „Verschiedene Nutzer“ | Wachstum › Nutzer und Neue | Zeile mit Zahlen und Wartezustand | ✔ |
| 26 | Kurve aktive Installationen je Tag mit Vorzeitraum | Wachstum › Aktive je Tag und Woche | beide Reihen | ✔ |
| 27 | Hinweis „Gefiltert: …“ | Wachstum › Aktive + Nutzer und Neue | Hinweis bei Filter | ✔ |
| 28 | Aufklapper „Mehr dazu“ | entfällt als Aufklapper, Inhalt sichtbar | Inhalt da, kein <details> | ✔ |
| 29 | Kurve aktive Nutzer je Woche | Wachstum › Aktive, Umschalter „je Woche“ | Wochenkurve | ✔ |
| 30 | aktiv heute bisher | Wachstum › Aktive je Tag und Woche | Zahl vorhanden | ✔ |
| 31 | aktiv gestern | Wachstum › Aktive je Tag und Woche | Zahl vorhanden | ✔ |
| 32 | bester Tag im Zeitraum | Wachstum › Aktive je Tag und Woche | mit Datum | ✔ |
| 33 | Downloads gesamt | Wachstum › Aktive je Tag und Woche | mit Zusatz | ✔ |
| 34 | So wird gezählt (Läuft) | Wachstum › Nutzer und Neue | voller Text | ✔ |
| 35 | Funktionen: Leerzustand | Nutzung › Funktionen | Leertext | ✔ |
| 36 | Satz zur größten Funktion | Nutzung › Funktionen | Satz (Startkachel entfällt) | ✔ |
| 37 | Hinweis „Gezählt wird erst seit …“ | Nutzung › Funktionen | bei Teilabdeckung | ✔ |
| 38 | Hinweis Vorzeitraum unvollständig | Nutzung › Funktionen | bei halbem Vorzeitraum | ✔ |
| 39 | Liste der 14 Funktionen mit Trend | Nutzung › Funktionen (alle 14 sichtbar) | 14 Zeilen mit Hover und Pfeil | ✔ |
| 40 | Wochenverlauf je Funktion (Klick) | Nutzung › Funktionen, Klick auf Zeile | Kurve, aria-expanded | ✔ |
| 41 | Tabelle Neue gegen Treue | Nutzung › Funktionen, Klick auf Zeile | beide Anteile mit Gruppengröße, Grenze 5 | ✔ |
| 42 | Satz zur Tabelle | Nutzung › Funktionen | Satz | ✔ |
| 43 | So wird gezählt (Funktionen) | Nutzung › Funktionen | Text | ✔ |
| 44 | Bleiben: Leerzustand | Wachstum › Bleiben sie? | Leertext | ✔ |
| 45 | Satz zur besten Woche | Wachstum › Bleiben sie? | Satz | ✔ |
| 46 | Tabelle Startwochen (8 Spalten, offen/unklar/*, ab 5.10.0) | Wachstum › Bleiben sie?, Klick auf Startwoche | acht Spalten, offen, ab 5.10.0, Hover-Texte | ✔ |
| 47 | Hinweis offen/unklar/Sternchen | Wachstum › Bleiben sie? (sichtbar unter der Liste) | alle drei Erklärungen | ✔ |
| 48 | So wird gezählt (Bleiben) | Wachstum › Bleiben sie? | Text | ✔ |
| 49 | Stolpern: Leerzustand | Probleme › Größte Hürden | Leertext | ✔ |
| 50 | Satz „Die fünf größten Hürden“ | Probleme › Größte Hürden | Satz | ✔ |
| 51 | Liste der 5 Hürden | Probleme › Größte Hürden | fünf Einträge (Startkachel entfällt) | ✔ |
| 52 | So wird gezählt (Stolpern) | Probleme › Größte Hürden | Text | ✔ |
| 53 | Kachel „Wie schnell?“ | Updates › Update-Annahme | Kachel | ✔ |
| 54 | Kachel „Neueste Fassung“ (auch „seit heute“) | Updates › Update-Annahme + Auf einen Blick | normal und „seit heute“ | ✔ |
| 55 | Kurve Update-Annahme | Updates › Update-Annahme | Kurve | ✔ |
| 56 | Downloads je Tag mit Versionen | Updates › Update-Annahme, Umschalter | Kurve und Wartezustand | ✔ |
| 57 | Hinweis Filter Version | Updates › Update-Annahme | Hinweis bei Filter | ✔ |
| 58 | So wird gezählt (Updates) | Updates › Update-Annahme | Text | ✔ |
| 59 | Kachel Linux-Anteil | Nutzung › Sprache und Übersetzung | Kachel | ✔ |
| 60 | Kachel Sprache der Oberfläche | Nutzung › Sprache und Übersetzung | Kachel und Satz | ✔ |
| 61 | Kachel Übersetzung | Nutzung › Sprache und Übersetzung | Kachel und Satz | ✔ |
| 62 | Hinweis Sprache nicht filterbar | Nutzung › Sprache und Übersetzung | Hinweis | ✔ |
| 63 | Aufklapper „Mehr: …“ | entfällt als Aufklapper, eigene Karten und Umschalter | kein <details>, Umschalter da | ✔ |
| 64 | Sprache der Oberfläche | Nutzung › Sprache, Umschalter | Liste | ✔ |
| 65 | Sprache des Spiels | Nutzung › Sprache, Umschalter | Zeilen | ✔ |
| 66 | Übersetzung (ab 5.5.0) | Nutzung › Sprache, Umschalter | Namen „Sprache · Quelle“ | ✔ |
| 67 | Module an | Nutzung › Module und Einstellungen | Module | ✔ |
| 68 | Einstellungen | Nutzung › Module, Umschalter | sechs Arten von Zeilen | ✔ |
| 69 | Ausgeblendete Kacheln der Startseite | Nutzung › Module, Umschalter | 17 Zeilen | ✔ |
| 70 | Woher kommen Neue (Kanäle) | Wachstum › Woher kommen Neue? | Kanäle mit Downloads und Besuchen | ✔ |
| 71 | So wird gezählt (Herkunft) | Wachstum › Woher kommen Neue? | Text | ✔ |
| 72 | Länder (Tabelle) | Wachstum › Woher kommen Neue? › Länder (sortierbar) | Spalten, Anzahl, Namen, Sortieren | ✔ |
| 73 | Hinweis Land und Downloads | Wachstum › Woher kommen Neue? › Länder | Hinweis | ✔ |
| 74 | Knopf „Rohdaten“ (gemerkt) | Seitenleiste › Rohdaten (gewählte Seite gemerkt) | Merken in localStorage | ✔ |
| 75 | Downloads je Version (Reihen, Windows/Linux, gelöscht) | Updates › Downloads je Version (+ Rohdaten) | Reihen, Aufklappen, gelöscht | ✔ |
| 76 | Hinweis GitHub-Stand | Updates › Downloads je Version | Stand, veraltet, ohne Zahlen | ✔ |
| 77 | Meldungen je Version | Updates › Meldungen je Version (+ Rohdaten) | Zeilen (eigener Test: Sortierung) | ✔ |
| 78 | Suche | Probleme › Suche (+ Rohdaten) | drei Zeilen | ✔ |
| 79 | Handlungen (12) | Nutzung › Handlungen und Ereignisse (+ Rohdaten) | 12 Zeilen | ✔ |
| 80 | Seiten nach Aufrufen (Wege, alle Seiten) | Nutzung › Seiten und Wege (+ Rohdaten) | Wege, alle Seiten, blasse Zeilen | ✔ |
| 81 | Klicks bis zum Ziel | Probleme › Klicks bis zum Ziel (+ Rohdaten) | Spalten, Verteilung, Leerzustand | ✔ |
| 82 | Fehlgriffe (15) | Probleme › Fehlgriffe (+ Rohdaten, dort alle) | höchstens 15 Paare | ✔ |
| 83 | Ereignisse (7) | Nutzung › Handlungen, Umschalter (+ Rohdaten) | 7 Zeilen | ✔ |
| 84 | Fensterdauer (5) | Nutzung › Handlungen, Umschalter (+ Rohdaten) | 5 Zeilen mit „mal“ | ✔ |
