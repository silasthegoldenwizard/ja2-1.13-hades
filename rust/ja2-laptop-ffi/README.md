# Lesezeichen und Programmwechsel

`P710_RUST_LAPTOP` ist in CMake standardmäßig aus. Der Spielbuild
aktiviert den [Rust-Kern](../ja2-core/src/laptop.rs). Die
[C-Schnittstelle](src/lib.rs) übernimmt feste Werte für 20
Lesezeichen und sechs Programme. `Laptop/laptop.cpp` hält weiterhin
den Spielzustand und verwaltet Schaltflächen, Bilder und Fenster.

## Lesezeichen

Die erste −1 beendet den sichtbaren Teil der Liste. Einfügen ignoriert
−2 und sichtbare Duplikate. Die beiden ähnlich benannten Löschfunktionen
verhalten sich unterschiedlich.

- `RemoveBookMark` sucht die erste Übereinstimmung in allen 20 Feldern,
  auch hinter der ersten Lücke. Sie setzt nur dieses Feld auf −1.
- `RemoveBookmark` sucht im sichtbaren Teil, ignoriert −2 und verschiebt
  ab dem Treffer auch die unsichtbaren Restfelder. Das letzte Feld
  behält seinen bisherigen Wert.

Rust begrenzt die Suche bei fehlender Endmarke oder bei fehlendem
physischem Treffer auf die vorhandenen Felder. Für die unbeschränkte
Suche im Original existiert in diesen Fällen kein definiertes Ergebnis.
Die übrigen C++-Verbraucher der Liste setzen weiterhin eine Endmarke
voraus.

## Offene Programme

Ein neu geöffnetes Programm erhält Rang 1. Die übrigen Ränge steigen
um eins. Die Suche wählt den ersten offenen Eintrag mit dem niedrigsten
Rang unter 6. Ohne geeigneten Eintrag liefert sie 6. Beim Zurückkehren
zum Browser zeigt das Original schließlich den WWW-Modus und aktiviert
den Lesezeichenhinweis. Während des Maximierens sperrt genau der
Flagwert 1 den Tabwechsel. Für ungültige Programmindizes lässt Rust
die Ränge unverändert. Bei einem in C++ undefinierten signierten Überlauf
zählt Rust mit 32 Bit weiter.

## Nachweise

`python3 -B rust/parity.py laptop --milestone --save-tests` vergleicht
alle elf Einstiege mit einem Wechsel ausschließlich des Laptop-Schalters.
`laptop.state` prüft unter anderem Lücken, doppelte Kennungen, alle
64 Kombinationen offener Programme bei vier Rangfolgen sowie Tab und
Strg+Tab. Die 5.293 Prüfungen ergeben 64.412 identische Bytes, auch im
Vergleich zu den vor der Integration gebauten C++-Objekten. SHA-256
`06f0d8efb86150917a6f4271218489b5085b8d2ad9ff821a4a049495d15e5516`.
`laptop.state_dispatch` belegt mit 18 Prüfungen die Übernahme
gezielt geänderter Rückgaben der ersten sechs Rust-Einstiege.

Auf Baum `c9be2952` bestand der vollständige Vergleich in 112,5 s
mit 180 C++- und 181 Rust-CTests, acht Formatprüfungen und vier
Prüfungen mit C++-Sanitizern. Cargo bestand 539 Tests und zwei
separate Fixture-Tests. Der Release-Start bis zum Menü dauerte
12,8 s einschließlich Buildprüfung. Die
[Spielprobe](../playtest/README.md#programmwechsel) erreicht alle
sechs Rust-Funktionen. Die zusätzliche Prüfung der Spielstände und
des Postfachs dauerte nach der Erweiterung der Probe 64,1 s.

## Browsersteuerung

`ja2_core::laptop::web` bestimmt Ziel und Besuchsstatus eines
Lesezeichens, Verzögerungen beim Wechsel von Unterseiten,
Sichtbarkeit der Liste, Hinweisdauer und Fortschritt der Ladeanzeige.
Die fünf Wertfunktionen bekommen den aktuellen Zustand aus C++.
Bildschirmmodi, Speicher, Uhr und Zeichnung bleiben dort. Der Abbruch
mit Kennung 7 löst keinen Besuch aus. Der Direktwechsel zwischen
Mitgliederliste und Porträtindex merkt sich beide Seiten ohne Wartezeit.
Der Hinweis endet erst nach mehr als 2.000 ms.

`laptop.web` auf Baum `0f1665d5` prüft unter anderem gesperrte Seiten,
Erst- und Folgebesuche, 25 Moduspaare mit je 81
Ausgangszuständen und 864 Zeitfolgen.
19.279 Prüfungen ergeben 356.144 gleiche Vergleichsbytes mit SHA-256
`247be6283612321bd98b1d2d21dc77bc52d659b55ed9875d953bf25089bc568f`
gegen die bisherigen C++-Objekte. `laptop.web_dispatch` belegt bei
allen fünf Funktionen die Übernahme veränderter Rückgaben.

Der vollständige Vergleich dauerte 107,6 s mit 181 C++- und 183 Rust-CTests,
acht Formatprüfungen, sechs Prüfungen mit C++-Sanitizern, 547 Cargo-Tests,
zwei separaten Fixture-Tests und 113 Python-Tests. Der Spielstandvergleich
mit Ton und Postfach dauerte 73,9 s, der Release-Menütest 12,5 s.

## Titelleiste und Leuchten

`ja2_core::laptop::device` berechnet die neun Schritte der Titelleiste
in beiden Richtungen. Die Zwischenschritte rechnen wie das Original
mit `f32`. Der Endpunkt beim Öffnen folgt direkt aus dem Bildschirmversatz.
Bei laufender Bewegung bewirkt eine zweite Initialisierung keine Ausgabe.
C++ hält das letzte Rechteck und führt Kopien und Zeichnen aus.

Die Laufwerksanzeige summiert nach mehr als 50 ms die seit Beginn
verstrichene Zeit. Ihre Basis bleibt dabei stehen. Erst ein Folgeaufruf
bei einem Gesamtwert über 3.000 und ohne laufende Ladung schaltet sie ab.
Die Zufallsentscheidung bleibt in C++. Beim Verlassen vergehen mehr als
100 ms bis zum Abschluss. Die Uhrdifferenzen sind vorzeichenbehaftet.
Rust definiert auch das Umbrechen der Summe außerhalb des gültigen
C++-Bereichs. Geprüft sind definierte Summen und der Überlauf der Uhr.

`laptop.device` auf Baum `150e2f96` vergleicht 22 Geometrien in beiden
Richtungen einschließlich erneuter Initialisierung. Im Test ersetzen
Link-Wrapper die Zeichenaufrufe und liefern abwechselnd beide Zufallswerte.
Die Ausgabe hält Reihenfolge, Koordinaten und Zeitgrenzen fest.
6.927 Prüfungen ergeben 79.776 gleiche Bytes gegen die früheren C++-Objekte.
SHA-256 `c53fbbc7ac2abbf20ab3f644b6ec644274cd6fee100c314e30a997b070d5b73a`.
`laptop.device_dispatch` prüft mit 21 Aussagen drei absichtlich
veränderte Ergebnisse.

Der vollständige Vergleich dauerte 137,5 s mit 182 C++- und 185 Rust-CTests,
acht Formatprüfungen, acht Prüfungen mit C++-Sanitizern, 554 Cargo-Tests,
zwei separaten Fixture-Tests und 113 Python-Tests.
Der Spielstandvergleich dauerte 72,3 s und der Release-Menütest 31,8 s.

## Sortierung

`ja2_core::laptop::roster` initialisiert die A.I.M.-Sortierseite,
entscheidet bei allen 15 Auswahlfeldern über die beiden Anzeigen
und sortiert beim Verlassen der Seite. Das C++-Programm liefert
pro belegter Position den gewählten Schlüssel. Die 12 Zahlenspalten
werden vorzeichenbehaftet verglichen, einschließlich des ursprünglich
vorzeichenlosen Wochengehalts. Die Namensspalte vergleicht bis zu zehn
Linux-`wchar_t`-Werte bis zur ersten Null ohne Sprachumwandlung.
Bei Gleichstand entscheidet die vorherige Position auch für die
absteigende Reihenfolge. Das entspricht dem beobachteten Ergebnis von
`qsort` mit Ein-Byte-Einträgen auf dem geprüften Linux-System.

Die Wertübergabe hat 255 Plätze. Keine Profilzeiger verlassen C++.
Das Spiel belegt die Liste nur für Profilnummern ungleich 255.
Ein dennoch aktiver Index 255 in einer mehrzeiligen Liste wird im
Rust-Adapter vor dem Zugriff auf die 255 Profile abgewiesen.
Für diesen ungültigen Zugriff gibt es keinen definierten C++-Vergleich.

`laptop.roster` auf Baum `3f391350` umfasst 2.340 Mausereignisse und
273 Sortierläufe mit bis zu 255 Einträgen, doppelten Nummern, Präfixen,
Zeichen jenseits der BMP und Daten hinter Abschlussnullen. Alle Listen
einschließlich unbenutzter Positionen fließen in die Ausgabe ein.
78.422 Prüfungen ergeben 413.144 gleiche Bytes gegen die früheren C++-Objekte.
SHA-256 `c853e441363c978c3f1d9c5310cb55e48399c0f7bc47e7de178b8dc3df711829`.
Die neun Prüfungen von `laptop.roster_dispatch` belegen die Verwendung
aller drei veränderten Rückgaben und den Schutz vor dem ungültigen Index.

Der Gesamtvergleich dauerte 113,4 s mit 183 C++- und 187 Rust-CTests,
acht Formatprüfungen, zehn Prüfungen mit C++-Sanitizern, 559 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 74,4 s und der Release-Menütest 13,2 s.

## Navigation

`ja2_core::laptop::navigation` verarbeitet einzelne Tastendrücke auf
Startseite, Sortierseite und Porträtübersicht. Die Warteschlange und
allgemeine Tastenkürzel bleiben in C++. Die Porträtübersicht zeigt
40 Mitglieder je Seite. Bei mehr als 80 Einträgen führt die dritte
Seite wieder zur ersten. Die Taste blättert nur oberhalb von 40.
Der Aufruf der Schaltfläche selbst hat diese Prüfung im Original
nicht. Bei den Mausregionen zählt das Initialisierungsbit zuerst.
Die linke Taste auf einem Porträt hat Vorrang vor der rechten.

Auf Baum `e735adab` vergleicht `laptop.nav` die drei ursprünglichen
Eingabehandler mit dem Rust-Pfad. Erfasst sind 14.514 Tastenereignisse,
420 Schaltflächenfälle, 25.840 Beschriftungen und 5.120 Mausereignisse.
Die Probe kontrolliert bei jedem Seitenwechsel alle 255 Markierungen.
Der native Test hält am ersten Aufruf zum Abbau der Seite sowie bei der
Übergabe des Beschriftungstexts an. Der vollständige Neuaufbau läuft
in der [Spielprobe](../playtest/README.md#porträtseiten).

3.972.150 Prüfungen ergeben 386.484 gleiche Vergleichsbytes gegen die
vorherigen C++-Objekte. SHA-256
`34ce44bb7d527deba972ff2505d645ba5e421ff0b3f231cf2a19ca929d5e48cc`.
`laptop.nav_dispatch` belegt bei 1.043 Prüfungen die Verwendung
veränderter Rückgaben aller vier Funktionen.

Der vollständige Vergleich dauerte 118,8 s mit 184 C++- und 189 Rust-CTests,
8 Formatprüfungen, 12 Prüfungen mit C++-Sanitizern, 565 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 75,0 s und der Release-Menütest 12,6 s.

## Dossiersteuerung

`ja2_core::laptop::member` berechnet die Listenposition bei Einzelschritten,
Zehnersprüngen und Sprüngen zum Rand. Am Rand selbst geht es immer zum
anderen Ende. Eine Tastenwiederholung ignoriert die Strg-Taste.
Die Auswahl der Farbklasse erfolgt bei den Schwellen 20 und 80.
Dialogaktionen unterscheiden Klicks auf das Porträt, die Kontaktfläche,
Bestätigung und Rückkehr. C++ behält die Profiltabellen, die konkrete
Farbe, den Lebensstatus und das Anzeigen oder Schließen des Fensters.

`laptop.member` auf Baum `b30c271e` vergleicht 28.840 Positionswechsel,
1.152 Dialogzustände und alle 256 vorzeichenbehafteten Farbwerte mit
den vorherigen C++-Objekten. Ein Fehler im ersten Entwurf hätte beim
Vorwärtsblättern am letzten Eintrag die Position beibehalten.
Feste Randfälle und die Matrix prüfen das Zurückspringen auf null.
Der Adapter verhindert einen Zugriff über den ungültigen Index 255
bei einer leeren oder fehlerhaft belegten Liste. Die native
Paritätsaussage betrifft belegte Listen von 1 bis 255 Mitgliedern.

207.896 Prüfungen ergeben 834.656 gleiche Vergleichsbytes. SHA-256
`ba07ee89ad27f43243b8664153a5065c4dafda450d5da9115471bda6fb5285a8`.
`laptop.member_dispatch` belegt bei 102 Prüfungen die Verwendung
veränderter Rückgaben aller drei Funktionen.

Der vollständige Vergleich dauerte 140,8 s mit 185 C++- und 191 Rust-CTests,
8 Formatprüfungen, 14 Prüfungen mit C++-Sanitizern, 569 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 75,5 s und der Release-Menütest 22,4 s.

## Kontaktfenster

`ja2_core::laptop::conference` berechnet die Rechtecke der Titelleiste
beim Öffnen und Schließen, Bildfolge und Übergang der Verbindung sowie
die Fälligkeit verzögerter Sprachausgabe. Die Leiste öffnet in 16 und
schließt in 17 Schritten. Die Zwischenrechnung verwendet wie bisher
`float`. Der Bildwechsel erfolgt erst nach Überschreiten der Wartezeit.
C++ liest die Uhr, zeichnet, ruft die Dialogfunktion auf und übernimmt
gegebenenfalls das zurückgestellte Auflegen.

`laptop.conf` auf Baum `4060fac1` prüft 328 Titelschritte einschließlich
verschiedener Bildschirmpositionen, 1.936 Bildzustände und 25 Fälle
für die Sprachausgabe einschließlich Ersetzung, Rücksetzung und
Uhrüberlauf. Ein Testersatz zeichnet die Dialogaufrufe auf und gibt
`FALSE` zurück. Die Matrix prüft die Anforderung der Ausgabe.
Bei 15.175 Prüfungen stimmen 188.324 Bytes überein. SHA-256
`45e938f8eb9924cf48f3c8e0247d15b3ae03d41111e64528b3442c29685ee29b`.
`laptop.conf_dispatch` prüft in 26 Schritten veränderte Rückgaben
aller drei Rust-Funktionen.

Der vollständige Vergleich dauerte 143,8 s mit 186 C++- und 193 Rust-CTests,
8 Formatprüfungen, 16 Prüfungen mit C++-Sanitizern, 575 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 77,1 s und der Release-Menütest 13,2 s.

## Bildstörungen

`ja2_core::laptop::noise` entscheidet nach mehr als 2.500 ms über
eine neue Störung. C++ zieht erst dann eine Zufallszahl unter 200 und
liest danach die Uhr erneut. Rust bestimmt aus dem Wert den Effekt.
Nach mehr als 100 ms kann ein neues Bild folgen. Für transparentes
Rauschen gilt ein vorzeichenbehafteter Zähler. Die Linien und das
Abdunkeln beginnen dagegen mit 255. Der Adapter trennt die Bildnummer
für die Ausgabe vom gespeicherten Zähler nach dem letzten Bild.
Die Zeichenoperationen, Audioausgabe und Ressourcen bleiben in C++.

`laptop.noise` auf Baum `348da6fe` vergleicht alle 200 Zufallswerte,
die Zeitgrenzen, Überläufe und 2.100 Bildaufrufe. Darunter sind
Grenzen von 0 bis 255 sowie Vorwärts- und Rückwärtsfolgen. Testersatz
für die Zeichner erfasst die Argumente einschließlich des Bildindex
vor dem Zurücksetzen. Die Prüfung umfasst keine Bilddateien.
Die 6.656 Prüfungen ergeben 112.948 gleiche Bytes. SHA-256
`7740a0b08e0d8c5d7883124de25684f0fcc9f33a3c15217dccd1587815891e4e`.
`laptop.noise_dispatch` belegt bei 38 Prüfungen die Verwendung von
Zeitentscheidung, Modus, Bildnummer, Folgezeit und Folgezähler.

Der vollständige Vergleich dauerte 129,8 s mit 187 C++- und 195 Rust-CTests,
8 Formatprüfungen, 18 Prüfungen mit C++-Sanitizern, 581 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 68,8 s und der Release-Menütest 13,5 s.

## Verfügbarkeit und Wartezeiten

`ja2_core::laptop::availability` berechnet aus dem vorzeichenbehafteten
Profilstatus und dem Tag der Verfügbarkeit die Antworten für
`IsMercDead`, `IsMercHireable` und `WillMercAcceptCall`. Die Prüfung des
Tauschpartners bleibt vor dem Zugriff auf die Verfügbarkeit. Bei Status
−3 wird ein Gespräch sofort abgewiesen, obwohl die allgemeine
Verfügbarkeitsprüfung allein den Status zulassen würde.

Für `HandleMercAttitude` gelten mehr als 3.000 ms für die Stufen 0 und 1,
sonst mehr als 10.000 ms. Auf Stufe 4 löst das Auflegen stets einen Termin
für die Rücksetzung aus, auch bei unverändertem Status. Rust berechnet
den Folgezeitpunkt aus Spielminute, 360 Minuten und dem Zufallswert.
C++ behält Teamanfragen, Dialoge, Bedienelemente, Zufallsquelle,
Ereigniswarteschlange und Auswahl der aktiven Profilvariante.

`laptop.avail` auf Baum `8c835474` vergleicht 2.304 Kombinationen
von Profilstatus, Tag und Partner, vier Rücksetzungen für beide Varianten
und 3.073 Wartefälle mit allen 256 Stufen. Die Matrix zeichnet Reihenfolge
und Argumente der Dialoge und Termine mit Testersatz auf. Der Test
umfasst bei 104.103 Prüfungen 310.780 gleiche Bytes. SHA-256
`b804f87e64a022cd02f69af90da7c4fca8564df1df1996a012b340b2f4298a09`.
`laptop.avail_dispatch` belegt bei 37 Prüfungen die Verwendung
veränderter Ergebnisse aller vier Rust-Funktionen.

Der vollständige Vergleich dauerte 156,3 s mit 188 C++- und 197 Rust-CTests,
8 Formatprüfungen, 20 Prüfungen mit C++-Sanitizern, 587 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 74,5 s und der Release-Menütest 14,1 s.

## Vertragsentscheidung

`ja2_core::laptop::consent` steuert `CanMercBeHired` und die gemeinsame
Freundessuche in `DoesMercHaveABuddyOnTheTeam`. Der Rust-Kern fordert
immer nur die nächste benötigte Antwort an. Bei Abneigung prüft er
den Lebensstatus vor der Teamzugehörigkeit, bei Freunden umgekehrt.
Die sechs Einträge je Liste bleiben geordnet. 255 bedeutet einen leeren
Platz. Die letzte Beziehung zählt nur bei einem Lernzähler ≤ 0.
Für die ersten fünf Abneigungen gilt die vorzeichenbehaftete Schwelle 24.

`ja2_laptop_consent` erhält die Beziehungen als 20 Bytes und den
aktuellen Zustand als vier Bytes. Die erste Aktion 0 beginnt die
Vertragsentscheidung, 10 die reine Freundessuche. Die Aktionen 1 bis 4
fordern einzelne Profilprüfungen an, 5 bis 7 die allgemeine Freundessuche
sowie die Beurteilung von Verlusten und Ruf. 8 und 9 schließen mit Zu-
oder Absage ab. C++ behält Profile, Abfragen, Dialogausgabe und
Bedienung. Die Listen bleiben während einer Entscheidung unverändert.

`laptop.consent` auf Baum `c282cd12` vergleicht 1.485 Abläufe mit
beiden Originalfunktionen. Enthalten sind 36 Platzkombinationen,
alle 256 Toleranzwerte pro festem Platz, Lücken, doppelte IDs und
eine Folge mit 24 Profilabfragen. Der Vergleich erfasst Abfragereihenfolge,
Rückgaben, Dialognummern und Wartezustand. Die 22.821 Prüfungen ergeben
231.084 gleiche Bytes. SHA-256
`4e20c287faa0d577019f69d81c393638375447bfbf3f16ebc48e087c5d18d53e`.
`laptop.consent_dispatch` belegt bei 25 Prüfungen geänderte
Zwischenabfragen, Profilnummern und Dialogentscheidungen.

Der vollständige Vergleich dauerte 157,6 s mit 189 C++- und 199 Rust-CTests,
8 Formatprüfungen, 22 Prüfungen mit C++-Sanitizern, 593 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 73,2 s und der Release-Menütest 13,3 s.

## Vertragskosten und Auswahl

`ja2_core::laptop::terms` wählt aus Tages-, Wochen- und Zweiwochenlohn.
Unbekannte Laufzeiten beginnen bei null. Kaution und optionale Kosten
werden danach geprüft. Die Kaution entfällt für Netzwerkclients.
Der Adapter behält den letzten Betrag, wenn die Person bereits zum
Team gehört. Die Formatierung bleibt in C++. Beim Textzusatz steht
nur das Leerzeichen unter der Bedingung für die Kaution. Eine
Kontrolle mit synthetischen Zeichenketten bewahrt diese Eigenheit.

Die fünf Leuchten erhalten Koordinaten und Farbauswahl aus Rust.
Der Zeilenanfang läuft bei 16 Bit um, der Abstand zum gefüllten
Rechteck wird in 32 Bit addiert. Beide Schaltflächen verarbeiten
gleichzeitiges Drücken, Loslassen und Verlassen in dieser Reihenfolge.
Beim Loslassen wird die Uhr für die Vertragsdauer vor der Preisberechnung
gelesen, für die Zusatzoption danach.

`laptop.terms` auf Baum `23fd8c09` vergleicht 705 Preisfälle,
400 Gruppen zu fünf Leuchten und 672 Tastenereignisse. 24.156
gemeinsame Prüfungen ergeben 304.128 gleiche Bytes. SHA-256
`fdd72f434e16e9507c041771a4c7b106eee77e20096b8fe48372a61d84c31f2f`.
`laptop.terms_dispatch` belegt bei 77 Prüfungen die Verwendung
veränderter Preise, Leuchten und Ereignisfolgen. Für Summen jenseits
des vorzeichenbehafteten C++-Wertebereichs prüft nur Rust den
definierten Umlauf. Die native Referenz vermeidet solchen Überlauf.

Der vollständige Vergleich dauerte 118,7 s mit 190 C++- und 201 Rust-CTests,
8 Formatprüfungen, 24 Prüfungen mit C++-Sanitizern, 598 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 69,6 s und der Release-Menütest 13,5 s.

## Ankunft und Buchung

`ja2_core::laptop::hiring` prüft Deckung und Vertragsdauer. Es genügen
genau die vorhandenen Mittel. Rückgabecode −1 meldet die Teamgrenze,
0 den Fehlschlag. Alle anderen Werte führen zur Suche nach der Person.
Für Anrufe vor 2 Uhr ist die Ankunft um 7:30 Uhr vorgesehen,
vor 8 Uhr um 13:30 Uhr und vor 14 Uhr um 19:30 Uhr. Spätere Anrufe
führen zur Ankunft um 7:30 Uhr am Folgetag. C++ liest nur die gewählte Mitternacht.
Beim Kampagnenstart kann die Spielroutine den Ankunftstermin ersetzen.

Für die erste Buchung wird die Kaution unabhängig vom Kautionsmerkmal
vom Gesamtpreis abgezogen. Nach dieser Buchung liest der Adapter das
Profil erneut für die mögliche zweite Buchung. Die Zuordnung zum Team,
Sektorwahl, Uhrabfragen, Finanz- und Logbuchaufrufe bleiben in C++.

`laptop.hire` auf Baum `efdc071c` vergleicht 125 Zeitfälle und 1.472
Vertragsfälle einschließlich aller Laufzeit- und Rückgabebytes, exakter
Deckung, fehlender Mittel und geänderter Kaution nach der ersten Buchung.
Testersatz erfasst die Übergaben und simuliert bei fehlender Deckung
den Ausfall der Dialoggrafik. 31.785 Prüfungen ergeben 187.280 gleiche
Bytes. SHA-256
`40d60a31d4afc3819d333c62fbecd0f438361b1d9e59177e60ba9c3a890dead8`.
`laptop.hire_dispatch` belegt bei 30 Prüfungen veränderte Rückgaben
aller vier Funktionen. Überläufe vorzeichenbehafteter Beträge prüft
nur der Rust-Test mit festgelegtem Umlauf.

Der vollständige Vergleich dauerte 94,7 s mit 191 C++- und 203 Rust-CTests,
8 Formatprüfungen, 26 Prüfungen mit C++-Sanitizern, 602 Cargo-Tests,
zwei separaten Fixture-Tests und 114 Python-Tests.
Der Spielstandvergleich dauerte 69,2 s und der Release-Menütest 13,7 s.

## Vertragsfristen

`P710_RUST_LAPTOP` schaltet in `Strategic/Merc Contract.cpp` die
Stundenberechnung und die Prüfungen für Vertragsende und Vorwarnung
auf Rust um. Lokal entscheidet die Ankunftsminute im Tagesverlauf.
Im Netzwerkzweig addiert P710 Start und Verzögerung in Sekunden,
zieht 86.400 ab und dividiert erst danach durch 3.600. Die Rechnung
erfolgt modulo 2³² und begrenzt das Ergebnis nicht auf 23.

Der Vergleich des Endtags dividiert mit Vorzeichen und rundet zu null.
Die Engine liest die aktuelle Stunde nur bei erreichtem Endtag.
Der Ablauf erfordert die genaue Stunde, die Vorwarnung beginnt zwei
Stunden früher, frühestens bei null. Die native Matrix prüft alle
1.440 Tagesminuten, Datumsgrenzen, ungültige und überlaufende Zeitwerte
sowie Reihenfolge und Anzahl der Uhrabfragen. Vor und nach Integration
stimmen 141.240 Prüfungen mit 635.580 Bytes überein. SHA-256
`89342a2145080ec2d544155abbe2b4bd467b3f425747d3c3118727e6e91f5914`.
Weitere 40 Prüfungen belegen die Übernahme veränderter Rückgaben.

Der echte Wochenvertrag erreichte die Stundenberechnung in Rust einmal.
Vorwarnung und Vertragsende liefen in der nativen Matrix. Der
Netzwerkzweig wurde mit gesetztem Modus ohne Netzverbindung geprüft.

Der vollständige Vergleich dauerte 115,2 s mit 194 C++- und 207 Rust-CTests,
8 Formatprüfungen, 28 Prüfungen mit C++-Sanitizern, 610 Cargo-Tests,
zwei separaten Fixture-Tests und 118 Python-Tests.
Der Spielstandvergleich dauerte 78,3 s und der Release-Menütest 17,1 s.

## Anreise und Bindung

Der [Rust-Kern](../ja2-core/src/laptop/employment.rs) bestimmt die erste
Ankunftsminute, den Tag für die Mitternachtsabfrage, die Endminute und
die A.I.M.-Bindung. Bei einem oder sieben Tagen liest die Engine die Uhr
nach der Zuweisung der Vertragsart. Bei vierzehn Tagen gilt die Endminute.
Andere Laufzeiten lassen beide Felder unverändert. Spätere lokale
Anwerbungen erhalten beim Einstellen einen zusätzlichen Tag. Beim
Eintreffen wird die Frist ohne diesen Tag neu bestimmt.

Der C++-Adapter behält die Uhren, Personen und den Ereignisversand.
Die [native Matrix](../../patches/rust-laptop-employment-b465.patch)
vergleicht alle 65.536 vorzeichenbehafteten 16-Bit-Laufzeiten bei der
Bindung. Hinzu kommen Zeitgrenzen, Überläufe und die Reihenfolge der
Uhrabfragen. 265.522 Prüfungen und 1.851.988 Bytes stimmten überein.
SHA-256 `eba182ac15195a19b85d89d1b63e3c165bc2a3b2e1b9e87709c81f15d837e94d`.
17 weitere Prüfungen verfolgen die Wirkung veränderter Rückgaben.
Der Spielbeleg betrifft die erste lokale Anwerbung für sieben Tage.
Der [Sektortest](../playtest/README.md#erster-sektor) ergänzt die tatsächliche
Ankunft. Ein Netzwerkspiel bleibt offen.

Der vollständige Vergleich dauerte 148,4 s mit 199 C++- und 213 Rust-CTests,
8 Formatprüfungen, 30 Prüfungen mit C++-Sanitizern, 641 Cargo-Tests,
zwei separaten Fixture-Tests und 120 Python-Tests.
Der Spielstandvergleich dauerte 77,2 s und der Release-Menütest 13,6 s.

## Postfachseiten

`P710_RUST_LAPTOP` verlagert die Seitenliste aus `Laptop/email.cpp`
in einen Rust-eigenen Speicher. Jede Seite enthält 18 Kennungen.
Ein Mutex schützt den Zugriff. Pro Abfrage geht eine Kopie an C++.
Es bleiben keine geliehenen Seiten nach einem Neuaufbau im Spiel.
C++ hält weiter die tatsächlichen Nachrichten und zeichnet die Liste.

Der Test `laptop.inbox` erfasst leere und volle Seiten, den ersten
Überlauf, mehrere Folgeseiten, doppelte Kennungen und die freie Marke
−1. Beim Klick außerhalb der Seitenliste zählt die letzte Seite. Zum
Zeichnen einer zu hohen Seitennummer zählt die erste. Die Kontrolle
umfasst den Neuaufbau aus 37 Nachrichten, die echten Mausrückrufe und
die Freigabe. Die Rust-Tests prüfen zusätzlich die Blättergrenzen.
2.763 Prüfungen und 8.336 Bytes stimmen überein. 58 weitere Prüfungen
testen die Wirkung geänderter Rückgaben.
SHA-256 `bcfdbfb993160d94fa0a46c147218f6f2999b0734d83d0f7c49780a81ab38ff1`.

Der [Spielvergleich](../playtest/README.md#postfachseiten) erreicht
die erste Seite. Ein Seitenwechsel mit mehr als 18 Nachrichten im
laufenden Spiel bleibt offen.

Der vollständige Vergleich dauerte 103,8 s mit 244 C++- und 259 Rust-CTests,
8 Formatprüfungen, 32 Prüfungen mit C++-Sanitizern, 765 Cargo-Tests,
zwei separaten Fixture-Tests und 131 Python-Tests.
Der Spielstandvergleich dauerte 73,5 s und der Release-Menütest 16,0 s.

## Postfachsortierung und Lesestatus

Fünf Funktionen unter `P710_RUST_LAPTOP` entscheiden über den Tausch
zweier Nachrichten, den Lesestatus, seine Anzeige und die Auswahl beim
Öffnen. `OpenMostRecentUnreadEmail` wählt das erste ungelesene Element
mit dem kleinsten Datum unter 9.999.999. Bei gleichem Datum bleibt die
frühere Listenposition maßgeblich. Eine Kennung −1 verschiebt die Grenze
ebenfalls, öffnet aber kein Fenster.

Die Textsortierung verwendet das Vorzeichen von `wcscmp` mit der
ursprünglichen Zeichenfolge. Ihre Richtung ist zur Datumssortierung
umgekehrt. C++ traversiert die Liste, tauscht die Inhalte sofort und
behält die Textpuffer. Der Vergleich `laptop.mail` betätigt alle vier
Schalter mit 0, 1, 5 und 19 Nachrichten. Er kontrolliert Reihenfolge,
Richtung, Zeiger auf den Nachrichtentext, Betreffspeicher und
Verknüpfungen nach jedem Klick. Weitere Fälle prüfen die Auswahl
bei Gleichstand, den Datumsgrenzwert und die Hilfe beim Statuswechsel.

4.716 Prüfungen und 10.992 Vergleichsbytes stimmen überein.
SHA-256 `6fa81b55c1e6026a87c61a47e7d65ec0ba32b3b1263de8858f79060bdaa71e87`.
14 Prüfungen verfolgen die Wirkung veränderter Rückgaben.
Die [Spielprobe](../playtest/README.md#betreffsortierung) erreicht alle
fünf Exporte. Absender, Datum und Lesestatus als Sortierschlüssel sind
im nativen Test abgedeckt.

Der vollständige Vergleich dauerte 102,9 s mit 245 C++- und 261 Rust-CTests,
8 Formatprüfungen, 34 Prüfungen mit C++-Sanitizern, 773 Cargo-Tests,
zwei separaten Fixture-Tests und 132 Python-Tests.
Der Spielstandvergleich dauerte 70,4 s und der Release-Menütest 13,2 s.

## Nachrichtentext

Unter `P710_RUST_LAPTOP` hält Rust die Textabschnitte der gerade
geöffneten Nachricht. Eine lokale Nummer ab 1 verweist auf einen
Abschnitt. 0 steht für das Ende. Das Lesen liefert eine Kopie mit
640 vorzeichenbehafteten 32-Bit-Werten und die folgende Nummer.
Der Rückgabewert bleibt auch nach einer Vergrößerung oder Freigabe
gültig. Beim Nachrichtenwechsel werden Speicher und Seiteneinträge
geleert. Nummern gelten nur bis zur Leerung.

Rust prüft, ob die nächste Zeile noch vollständig passt, und bestimmt
Fensterhöhe, Position und die beiden Blätterschalter. C++ führt die
Schriftmessung aus, verwaltet die Seitenanfänge und zeichnet.
Die Seitenzählung bezieht den Betreff mit ein und zählt einen
abschließenden Eintrag mit. Die sichtbare Fläche lässt den Betreff
bei gewöhnlichen EDT-Nachrichten aus.

`laptop.letter` prüft 87 Varianten mit drei Schrifthöhen, bis zu
81 Abschnitten und den echten Umbruchfunktionen mit fest vorgegebenen
Schriftmaßen. Die 1.876 Prüfungen und 6.868 Bytes stimmen überein.
SHA-256 `914eb78f136b6b8111935216948b638f3f0fda310f8f6e5b98e47f5c8ab5cff7`.
658 weitere Prüfungen decken unter anderem 639 Nutzwerte mit NUL,
die Freigabe und veränderte Rust-Rückgaben ab.

Offen bleiben abweichende Schriften und Mods im Spiel. Die Rust-Variante
weist nicht terminierte Abschnitte, eine Zeile ohne möglichen
Seitenfortschritt und mehr als 99 belegte Seiten durch Ausnahmen ab. Der letzte der 100
Plätze ist für die Endmarke reserviert.
Die Referenz hat für diese Grenzen keinen verlässlich abschließenden
Vergleich. Die [Spielprobe](../playtest/README.md#nachrichtentext)
prüft eine englische Nachricht.

Der vollständige Vergleich dauerte 133,9 s mit 246 C++- und 263 Rust-CTests,
8 Formatprüfungen, 36 Prüfungen mit C++-Sanitizern, 779 Cargo-Tests,
zwei separaten Fixture-Tests und 132 Python-Tests.
Der Spielstandvergleich dauerte 74,9 s und der Release-Menütest 13,4 s.

## Dokumentennavigation

`P710_RUST_LAPTOP` steuert in `Laptop/files.cpp` die Zeilenauswahl
und beide Blätterschalter. Die Speicherung unter `P710_RUST_SAVE`
bleibt separat wählbar. Der Symboltest unterscheidet alle vier
Schalterkombinationen. Die UI löst weiterhin die Mausregion auf,
hält die Schaltflächen und zeichnet die neue Seite.

Die Auswahl verwirft zunächst die Markierung. Eine gültige Zeile
setzt die Seite auf 0, auch beim erneuten Klick auf dieselbe Zeile.
Zeile −1 unterdrückt die Aufforderung zum Neuzeichnen. Beim Blättern
hat Drücken Vorrang vor Loslassen. Für die Wartezeit und die
Schalteranzeige zählt exakt der Wert 1. Vorblättern verlangt den
Endstatus 0. Die Matrix prüft daher auch die Werte 2 und 255.

`laptop.reader` vergleicht 33.962 Prüfungen und 144.728 Bytes.
SHA-256 `1c07048abbdf8f80d7e488f47c535815351037170c1430ece49e1f6c70a27c56`.
46 weitere Prüfungen verfolgen die Wirkung veränderter Rückgaben.
Beim für das Spiel unerreichbaren Weiterzählen über `INT32_MAX`
bleibt die Rust-Seite stehen. Die C++-Addition hat dafür kein
definiertes Ergebnis. Der [Spieltest](../playtest/README.md#dokumentennavigation)
erreicht die ersten beiden Seiten des englischen Startdokuments.

Der vollständige Vergleich dauerte 153,7 s mit 247 C++- und 265 Rust-CTests,
8 Formatprüfungen, 38 Prüfungen mit C++-Sanitizern, 784 Cargo-Tests,
zwei separaten Fixture-Tests und 133 Python-Tests.
Der Spielstandvergleich dauerte 82,6 s und der Release-Menütest 13,5 s.

## Seitenumbruch

Fünf Funktionen in `Utils/WordWrap.cpp` verwenden unter
`P710_RUST_LAPTOP` die Rust-Regeln für Seiten, Zeilen und Höhen.
C++ hält die Listen und misst die Schrift. Der erste Messwert
entscheidet, ob die Zeile auf die Seite passt. Erst dann erfolgt
eine zweite Messung, deren Wert zur Position addiert wird.
Nachrichten akzeptieren eine genaue Passung. Dokumente verlangen
Restplatz. Mehrere Breitenregeln derselben Zeile wirken der Reihe
nach, die letzte Breite gilt. Der Höhenwert einer ganzen Seite
erzwingt nur außerhalb des Seitenanfangs einen Wechsel.

`laptop.paper` prüft die tatsächlichen Rückgabezeilen und die Anzahl
der Schriftmessungen mit fest vorgegebenen Schriftmaßen. Die 58.251
Prüfungen ergeben 232.524 Vergleichsbytes.
SHA-256 `59bf82d74eb541ade8d906ca743b6c87c16f88e7c5ebfc3b37d090148fff5f47`.
88 weitere Prüfungen verfolgen die Wirkung veränderter Rückgaben.
Die Rust-Tests prüfen abweichende zweite Messwerte und Grenzarithmetik.
Bei nicht definierten Überläufen rechnet Rust breiter und begrenzt
gespeicherte Werte auf den Bereich von `i32`. Am Ende einer
aufgebrauchten Dokumentenliste erhält der Aufrufer einen Nullzeiger.
Die C++-Referenz kann dort einen fehlenden Eintrag dereferenzieren.
Der [Spielnachweis](../playtest/README.md#seitenumbruch)
betrifft das erste Dokument.

Der vollständige Vergleich dauerte 175,7 s mit 248 C++- und 267 Rust-CTests,
8 Formatprüfungen, 40 Prüfungen mit C++-Sanitizern, 790 Cargo-Tests,
zwei separaten Fixture-Tests und 133 Python-Tests.
Der Spielstandvergleich dauerte 75,4 s und der Release-Menütest 13,2 s.

## Dokumentenspeicher

Unter `P710_RUST_LAPTOP` hält Rust die Zeilen der geöffneten
Dokumente in `Laptop/files.cpp`. C++ liest die Dateien, misst die
Schrift und zeichnet die Texte. Die fünf Funktionen übernehmen
256 Zeichen je Block, liefern ganze Zeilen über fortlaufende
Nummern und geben den Speicher beim Leeren frei. Eine Zeile wird
erst mit dem abschließenden Block sichtbar. Null bezeichnet das
Listenende. Die feste Puffergröße der EDT-Anzeige gilt nur für deren
Kopien. Zusatzdokumente behalten variable Zeilenlängen.

`laptop.document` vergleicht 11.810 Prüfungen über 47.076 Bytes.
SHA-256 `994209b2e6be0f2fc62de630d79440367bb2e0cf2d724734a7a3c468bf40decd`.
Leere Zeilen, eingebettete Nullzeichen, Blockgrenzen bis hin zu einer
Zeile mit 6.501 Zeichen, Seitenwechsel und wiederholtes Leeren sind
abgedeckt. 14 Rust-spezifische Prüfungen ergänzen den Vergleich.
Der C++-Test gibt nach dem Originalaufruf den letzten verbliebenen
Textpuffer selbst frei. In Rust entfällt dieses Speicherleck.

Der vollständige Vergleich dauerte 103,0 s mit 249 C++- und 269 Rust-CTests,
8 Formatprüfungen, 42 Prüfungen mit C++-Sanitizern, 796 Cargo-Tests,
zwei separaten Fixture-Tests und 133 Python-Tests.
Der Spielstandvergleich dauerte 73,3 s und der Release-Menütest 14,0 s.

## Zusatzdateien

Unter `P710_RUST_LAPTOP` steuert Rust die XML-Ereignisse für
`TableData/Laptop/AdditionalFiles.xml` in `Laptop/files.cpp`. Die
beiden Exporte `ja2_laptop_catalog_event` und `ja2_laptop_catalog_valid`
erhalten nur Werte. Expat, der Vergleich der Tag-Namen, Dateizugriff
und Feldkonvertierung einschließlich `atol` bleiben in C++.

Ein unbekanntes Element auf lesbarer Tiefe leert den bisherigen
Text. Bis zum passenden Ende werden seine Inhalte übersprungen.
Die Obergrenze von 500 Bytes gilt über mehrere Textereignisse.
Jedes abgeschlossene `File` verbraucht eine Nummer ab 100, auch
bei Ablehnung. Der Zähler läuft bei 256 auf null. Die Datei muss
vorhanden sein, der Name gefüllt, die Schrift höchstens 25 und
die Nummer zwischen 100 und 199 einschließlich.

`laptop.catalog` führt beide Varianten über dieselben Expat-Aufrufe
mit simulierten Dateitreffern. 441 Prüfungen vergleichen 65.232
Bytes einschließlich der ungenutzten Feldenden. SHA-256
`ad04b23373e7b632918c37088495365d032f68c537f38e3e6c5f49c0c93b21bd`.
Abgedeckt sind unter anderem 258 Einträge, unbekannte Teilbäume,
CDATA, Zeichenreferenzen, Kürzung und XML-Abbruch nach einem
gültigen Eintrag. 26 weitere Prüfungen verfolgen die Wirkung
geänderter Nummern, Textlängen und Gültigkeitsentscheidungen.
Der [Spieltest](../playtest/README.md#zusatzdokument) liest echte Dateien.

Der vollständige Vergleich dauerte 136,2 s mit 250 C++- und 271 Rust-CTests,
8 Formatprüfungen, 44 Prüfungen mit C++-Sanitizern, 801 Cargo-Tests,
zwei separaten Fixture-Tests und 134 Python-Tests.
Der Spielstandvergleich dauerte 73,6 s und der Release-Menütest 15,8 s.

## Dokumentenliste

Die drei Exporte `ja2_laptop_archive_insert`, `ja2_laptop_archive_row`
und `ja2_laptop_archive_region` übernehmen in `Laptop/files.cpp` das
Einfügen, die Anzeigeparameter sowie die Grenzen der 28 Mausbereiche.
C++ behält die verketteten Knoten, kopiert Bildpfade und zeichnet.
Die Suche arbeitet mit Blöcken aus bis zu 32 Dokumentcodes und
Nummern. Beim ersten Treffer bleibt der vorhandene Eintrag unverändert.
Sonst folgt auf die letzte Nummer ihr Nachfolger mit 32-Bit-Überlauf.
Die leere Liste beginnt bei null.

`laptop.archive` deckt alle 256 Codes, den erneuten Eintrag in
umgekehrter Reihenfolge, leere und kopierte Bildpfade, die Vergabe
nach Nummer 4.294.967.295 und die Bildschirmversätze ab. Die
Mausbereiche entstehen im echten Maussystem. Der Test beobachtet
die Zeichenaufrufe und Hervorhebungen. 1.301 Prüfungen ergeben
9.948 Vergleichsbytes. SHA-256
`88c47f981ccf82ebe125c5bf20f9fd6768f19384573d13db612a389358a2ea78`.
65 weitere Prüfungen verfolgen die Wirkung veränderter Rückgaben.
Die [Spielprobe](../playtest/README.md#dokumentenliste) umfasst einen
regulären und einen zusätzlichen Eintrag.

Der vollständige Vergleich dauerte 189,6 s mit 251 C++- und 273 Rust-CTests,
8 Formatprüfungen, 46 Prüfungen mit C++-Sanitizern, 807 Cargo-Tests,
zwei separaten Fixture-Tests und 134 Python-Tests.
Der Spielstandvergleich dauerte 74,6 s und der Release-Menütest 15,8 s.

## Katalogspeicher

Unter `P710_RUST_LAPTOP` hält der Rust-Kern `shelf` die zusätzlichen
Dokumentbeschreibungen. Vier Funktionen übernehmen die Einträge bei
der XML-Verarbeitung, suchen den ersten Treffer, wählen die beim Start
sichtbaren Einträge aus und leeren den Katalog. Auch nach dem Überlauf
des Nummernzählers bleibt jeder Eintrag in Einfügereihenfolge erhalten.
Die Startauswahl berücksichtigt jeden von null verschiedenen Wert von
`AtInit` einschließlich mehrfach vergebener Nummern.

Die Wertübergabe kopiert 17 Namenszeichen, 129 Pfadbytes und fünf
Einzelfelder. Kein Zugriff auf den Katalog hält die Sperre während
eines C++-Rückrufs. Die Aufrufer erhalten eigene Kopien. Die
C++-Referenz nutzt weiterhin die ursprüngliche Liste.
`laptop.shelf` prüft 301 Einträge, ungenutzte Feldenden, Kopien,
erneutes Befüllen und ein vorzeitig abgebrochenes XML-Dokument.
771 Prüfungen ergeben 54.064 Vergleichsbytes. SHA-256
`80e63200b45f2fc30682258c77ca1a2c160c64f658e7efbda732201683a9ac74`.
14 weitere Prüfungen verfolgen die Wirkung veränderter Rückgaben
und zählen die Übergaben. Die [Spielprobe](../playtest/README.md#konkurrierende-dokumentquellen)
vergleicht den sichtbaren Inhalt bei zwei konkurrierenden Quellen.

Der vollständige Vergleich dauerte 164,8 s mit 252 C++- und 275 Rust-CTests,
8 Formatprüfungen, 48 Prüfungen mit C++-Sanitizern, 811 Cargo-Tests,
zwei separaten Fixture-Tests und 134 Python-Tests.
Der Spielstandvergleich dauerte 89,1 s und der Release-Menütest 24,0 s.

## Nachrichtenköpfe

Unter `P710_RUST_LAPTOP` liest `ja2_laptop_post_scan` Blöcke von
bis zu 32 Nachrichten-IDs. Bei der Suche zählt der erste Treffer.
Beim Einfügen folgt die Nummer auf das Maximum der vorhandenen
Nummern und null. Eine leere Liste beginnt bei null.
`ja2_laptop_post_header` setzt Kennung, Betreff, Länge, Versatz,
Datum und Lesefelder. `ja2_laptop_post_remove` entscheidet über
das Zurücksetzen des Tabelleneintrags und das Ausketten. Eine
gültige fehlende Nummer verliert bei gefüllter Liste ebenfalls den
Typ. Ihre Versionsnummer bleibt unverändert. C++ verwaltet die
Knoten, Bildschirmausgabe und Speicherfreigabe in `Laptop/email.cpp`.

`laptop.post` enthält 1.391 Prüfungen an 40.600 Vergleichsbytes.
SHA-256 `3aec49ed68fa1948f5ad36a34d4d64a65ed21d7814bcc62201451b849f2773d8`.
Die Fälle vergleichen unter anderem alle 128 Betreffwörter,
vorwärts und rückwärts verkettete Einträge, doppelte Kennungen,
ein erneut belegtes Listenende und die Entfernung eines Eintrags mit
zusätzlichem Textpuffer. Die 51 Rust-spezifischen Prüfungen enthalten
auch veränderte Rückgaben. Der [Spieltest](../playtest/README.md#nachricht-entfernen)
verfolgt das Entfernen bis zum erneuten Laden.

Der gemeinsame Betreffvergleich reicht bis 126 Zeichen. Bei 127
Zeichen schreibt das Original eine zusätzliche Null außerhalb des
Puffers. Rust nutzt den letzten freien Platz für die Abschlussnull.
Ohne Abschluss innerhalb der 128 Wörter oder bei einer neuen Kennung
ab 4.000 unterbleibt das Einfügen. Entfernen mit einer Kennung
außerhalb von 0 bis 3.999 bleibt in Rust wirkungslos. Diese Grenzen
sind eigenständig geprüft.

Der vollständige Vergleich dauerte 155,7 s mit 253 C++- und 277 Rust-CTests,
8 Formatprüfungen, 50 Prüfungen mit C++-Sanitizern, 815 Cargo-Tests,
zwei separaten Fixture-Tests und 134 Python-Tests.
Der Spielstandvergleich dauerte 91,3 s und der Release-Menütest 21,5 s.

## Postfachbedienung

Unter `P710_RUST_LAPTOP` steuert Rust in 16 Rückrufen die
Sortierrichtung, die Reaktion auf Mausereignisse und den Wechsel
von Postfach- und Nachrichtenseiten. Die vier Einstiege `ja2_laptop_controls_sort`,
`_pointer`, `_button` und `_page` geben die Entscheidungen als Werte
zurück. C++ führt in `Laptop/email.cpp` das Neusortieren, den
Seitenaufbau, die Dialoge und das Neuzeichnen in der vorgegebenen
Reihenfolge aus. Im Lesefenster reagiert die Vorwärtstaste auch auf ein Loslassen
ohne vorheriges Drücken. Die Rückwärtstaste fordert selbst auf
Seite null das Neuzeichnen an.

`laptop.controls` enthält 46.461 Prüfungen an 185.840 Vergleichsbytes.
SHA-256 `5eb1723f416765fdbc19024c3896051d4d50795cf68e2baf3c8af61bda130413`.
Die Matrix erfasst auch kombinierte Maussignale, ungültige Zeilen
und Seitengrenzen. 15 weitere Prüfungen kontrollieren die
Aufrufwege mit veränderten Rückgaben. Der [Spieltest](../playtest/README.md#postfachaktionen)
erfasst die Bedienung auf einer Seite.

Der vollständige Vergleich dauerte 176,6 s mit 254 C++- und 279 Rust-CTests,
8 Formatprüfungen, 52 Prüfungen mit C++-Sanitizern, 819 Cargo-Tests,
zwei separaten Fixture-Tests und 134 Python-Tests.
Der Spielstandvergleich dauerte 78,4 s und der Release-Menütest 14,2 s.

## Postfachzeilen

Unter `P710_RUST_LAPTOP` berechnet `ja2_laptop_envelope_row`
das Briefsymbol, die Textpositionen, die Farbe, den Schrifttyp,
die Quelle des Absenders und den Tag. Der Tag entsteht durch
vorzeichenbehaftete Division der 32-Bit-Minuten durch 1.440.
`ja2_laptop_envelope_reduce` löst die Kürzung ab 244 Pixeln aus.
C++ misst und zeichnet die Texte, wählt die Ressourcen und
begrenzt die Kopie auf 319 Zeichen plus Abschlussnull. Längere
Betreffe übersteigen den ursprünglichen Puffer und liegen außerhalb
des Vergleichs.

`laptop.envelope` enthält 104.207 Prüfungen an 722.752 Vergleichsbytes.
SHA-256 `279f57e6a09f809d7964e4a5b5c4fa809b0747f5b804d081127f7b061d78c1ff`.
Die Matrix umfasst alle 256 Typwerte, gelesene und ungelesene
Nachrichten, negative Offsets, Hervorhebung und Datumsgrenzen.
50 weitere Prüfungen erfassen auch veränderte Rückgaben für Symbol,
Absender und Kürzung. Der [Spieltest](../playtest/README.md#sichtbare-postfachzeilen)
vergleicht die Ausgabe nach dem Sortieren.

Der vollständige Vergleich dauerte 164,8 s mit 255 C++- und 281 Rust-CTests,
8 Formatprüfungen, 54 Prüfungen mit C++-Sanitizern, 822 Cargo-Tests,
zwei separaten Fixture-Tests und 134 Python-Tests.
Der Spielstandvergleich dauerte 77,7 s und der Release-Menütest 14,0 s.

## Nachrichtenseiten

Unter `P710_RUST_LAPTOP` besitzt `Letters` auch die Seitengrenzen
der offenen Nachricht. `ja2_laptop_folio_append` prüft die Zeilen
und die Reihenfolge. `ja2_laptop_folio_get` liefert Anfang, Ende
und das Vorhandensein einer Folgeseite. Die kurze Seite bezeichnet
die letzte Zeile, längere Texte die erste Zeile der Folgeseite.
Ein Ende von null bleibt zulässig. Beim Freigeben der Texte werden
auch alle Seiteneinträge verworfen. C++ misst die Zeilen und geht
bei der Suche von der gerade erreichten Seite aus.

`laptop.folio` vergleicht alle 100 Plätze einschließlich Endmarke,
die erneute Nutzung und das Leeren. 23.780 Prüfungen ergeben 94.800
gleiche Bytes mit SHA-256 `de9e966bb449c066395bb7e0f2d18261fdd33695fafb321645d8d976ebac5bbe`.
Die Fälle reichen bis 1.980 Zeilen und enthalten einen erzwungenen
Zeilenumbruch an der Seitengrenze sowie einen leeren Absatz.
16 weitere Prüfungen erfassen geänderte Rückgaben, die Freigabe
nach Ablehnung und das Öffnen der nächsten Nachricht. Bei 1.981
einzeiligen Einträgen würde die Endmarke den C++-Puffer verlassen.
Dieser Fall ist nur in Rust mit dem Adapter geprüft.
Der [Spieltest](../playtest/README.md#nachrichtenseiten) nutzt echte Nachrichtentexte.

Der vollständige Vergleich dauerte 147,5 s mit 256 C++- und 283 Rust-CTests,
8 Formatprüfungen, 56 Prüfungen mit C++-Sanitizern, 825 Cargo-Tests,
zwei separaten Fixture-Tests und 134 Python-Tests.
Der Spielstandvergleich dauerte 85,5 s und der Release-Menütest 15,3 s.

## Textquellen

In `Laptop/email.cpp` wählen `ja2_laptop_origin_plan` und
`ja2_laptop_origin_row` die Zeilen der Versionen 0, 1 und 18 aus.
C++ liest die EDT-Daten auch vor einer Ersetzung und übernimmt die Texte
aus dem XML- oder Sprachtabelleneintrag. Version 0 behandelt die Werte
165 bis 168 sowie 170 bis 254 als Sonderfälle mit zwei Zeilen. Bei
170 bis 177 bleibt die erste Zeile leer. War die Liste schon gefüllt,
bleibt die verkürzte Länge bestehen. Beim regulären Laden kehrt sie
zum Ausgangswert zurück. Weitere Versionen und JA2UB behalten ihre
bisherige Auswahl.

`laptop.origin` prüft die tatsächlichen Zugriffe mit synthetischen
EDT- und XML-Texten. 26.438 Prüfungen ergeben 330.352 gleiche Bytes.
SHA-256 `3236146dea073d09b61466b7b0b18058cbcdf2e98dd60f61e5266f3e387ed466`.
27 Zusatzprüfungen umfassen geänderte Längen und Dateipositionen
sowie die Rücknahme unvollständiger XML-Listen. Fehlende Zeilen und
Zeilen mit 640 Nutzzeichen werden nur auf der Rust-Seite geprüft.

Beim Test mit einem ungetrennten Wort von 639 Zeichen fehlte der
Höhenmessung ein Platz für die Abschlussnull nach dem Leerzeichen.
Unter `P710_RUST_LAPTOP` erhalten Messung und beide Zeichenfunktionen
in `Utils/WordWrap.cpp` für diese Nachrichten je 641 Plätze.
Die Zusatzprobe vergleicht auch die übergebenen Ausgabetexte.
Ein allgemeiner Nachweis für längere Texte steht aus.

Der vollständige Vergleich dauerte 162,3 s mit 257 C++- und 285 Rust-CTests,
8 Formatprüfungen, 58 Prüfungen mit C++-Sanitizern, 829 Cargo-Tests,
zwei separaten Fixture-Tests und 134 Python-Tests.
Der Spielstandvergleich dauerte 86,5 s und der Release-Menütest 18,4 s.

## Textumbruch

`ja2_laptop_wrap_run` übernimmt unter `P710_RUST_LAPTOP` die drei
P710-Funktionen `IanDisplayWrappedString`, `IanDisplayWrappedStringToPages`
und `IanWrappedStringHeight`. Der Rust-Kern führt Wörter und Zeilen,
Farbwechsel, Zentrierung, Fettdruck und Höhenberechnung. Bei exakter
Breite akzeptiert die Höhenmessung das Wort. Die beiden Zeichenpfade
beginnen eine neue Zeile. Der Farbcode setzt den Wert 184. Auch die
abweichenden Regeln für chinesische Zeichen sind getrennt abgebildet.

C++ übergibt eine private Kopie der 32-Bit-Zeichen. Die Schriftmessung
und das Zeichnen erhalten jeweils eigene, nullterminierte Kopien über
einen synchronen Rückruf. Kein Zeiger bleibt über den Aufruf hinaus
gespeichert. C++ fängt Ausnahmen vor der Sprachgrenze ab. Der Kern
reserviert vor der ersten Ausgabe Platz für Wort und Zeile einschließlich
Leerzeichen und Abschlussnull. Damit entfällt im Rust-Pfad die bisherige
Begrenzung auf 641 Plätze für die Nachrichtentexte.

`laptop.wrap` vergleicht 1.197.572 Bytes in 9.987 Prüfungen.
SHA-256 `b7b4335e0be31f686c3f70327daa65151ec8779d8651f3e33081d49c8e1359e5`.
Die Matrix erfasst alle Aufrufe der verwendeten Schriftmessung,
Schatten, Farben, Positionen, Zeichen und Rückgaben mit kontrollierten
Schriftmaßen für Englisch und Chinesisch. 54 Zusatzprüfungen decken
veränderte Rückgaben, ein 800 Zeichen langes Wort und Fehler beim
Messen und Zeichnen ab. Ein Rust-Test prüft 65.537 Zeichen. Diese
langen Eingaben überschreiten die ursprünglichen Puffergrenzen und
gehören daher nicht zum gemeinsamen Vergleich.

Der vollständige Vergleich dauerte 153,5 s mit 258 C++- und 287 Rust-CTests,
8 Formatprüfungen, 60 Prüfungen mit C++-Sanitizern, 835 Cargo-Tests,
zwei separaten Fixture-Tests und 135 Python-Tests.
Der Spielstandvergleich dauerte 81,5 s und der Release-Menütest 14,9 s.

## Textkürzung

`ja2_laptop_trim_strip` verarbeitet bis zu 64 Einheiten mit einer weiteren
zum Vorausschauen. Der letzte Buchstabe einer normalen Zeichenfolge entfällt
genau wie in P710. Nach Code 177 bleibt das folgende Leerzeichen stehen,
bei 178 bis 181 wird es mit entfernt. Bei vorwärts überlappender Ausgabe
verkürzt der Adapter den Block auf einen Schritt und liest danach neu ein.

`ja2_laptop_trim_prefix` liefert die Präfixlänge oder entscheidet, den Text
beizubehalten oder abzulehnen. Die Gesamtbreite kommt aus `WFStringPixLength`,
die drei Punkte und die einzelnen Zeichen aus `StringPixLength`. Die
vorzeichenbehaftete Messung und ihre Umwandlung bleiben erhalten. C++
prüft die Textgrenze und formatiert in den ursprünglichen Speicher.

`laptop.trim` vergleicht 1.167 Prüfungen mit 136.228 Bytes einschließlich
überlappender Puffer, Messreihenfolge und 1.023 bzw. 1.024 Zeichen.
SHA-256 `6d7d641cd959e6c18dca2cd410088ed2c8f90a856ce1e75c1ea0aaa789734529`.
Vier zusätzliche Prüfungen verfolgen die Verwendung der Rust-Rückgaben.

Der vollständige Vergleich dauerte 200,4 s mit 259 C++- und 289 Rust-CTests,
8 Formatprüfungen, 62 Prüfungen mit C++-Sanitizern, 838 Cargo-Tests,
zwei separaten Fixture-Tests und 135 Python-Tests.
Der Spielstandvergleich dauerte 82,1 s und der Release-Menütest 15,0 s.

## Zeilenlisten

`ja2_laptop_flow_lines` verarbeitet den von C++ formatierten Text mit
höchstens 1.023 Einheiten. Rust steuert den wortweisen und den zeichenweisen
Umbruch, den Rücksprung zum letzten Leerzeichen, die chinesische
Zeichensetzung und die Breitenkorrektur nach 301 Schleifendurchläufen.
Beim Einzelzeichenmodus beendet Code 177 den Text. Im Wortmodus kann nach
dem verbleibenden Text eine Zeile mit einem Leerzeichen folgen. Die
Breitenmessung des Rests vergleicht den vorzeichenbehafteten Wert strikt.

C++ hält den Formatierer, den Fontzugriff, die Diagnose und die Liste
mit einzeln freizugebenden Kopien. Die synchronen Ereignisse 6 und 7
kopieren eine Zeile bzw. übergeben den Diagnosetext. Ein Abbruch verwirft
vorhandene Knoten. Ausnahmen bleiben bis zur Rückkehr aus Rust im Adapter.
Bei einem negativen Quellindex, etwa bei Breite null im Wortmodus mit
positiver erster Zeichenbreite, bricht Rust ab. Der ungültige Lesezugriff
der Vorlage dient nicht als Referenz.

`laptop.flow` vergleicht 552 Prüfungen und 211.668 Bytes mit SHA-256
`77d13b5e1b6e2e07add5b50d5056732cd67abb2f62b2122f9a562c906297eef3`.
Enthalten sind die Messfolge, alle Zeileneinheiten, gemeldete Breite,
Anzahl freigegebener Knoten und Ausgabe über `DisplayWrappedString`.
16 getrennte Prüfungen erfassen unter anderem manipulierte Rückgaben,
einen Abbruch nach der ersten Zeile, ungültige Aufrufparameter und die
Übernahme einer C++-Ausnahme.

Der vollständige Vergleich dauerte 44,7 s mit 260 C++- und 291 Rust-CTests,
8 Formatprüfungen, 64 Prüfungen mit C++-Sanitizern, 843 Cargo-Tests,
zwei separaten Fixture-Tests und 136 Python-Tests.
Der Spielstandvergleich dauerte 73,3 s und der Release-Menütest 14,2 s.

## Textdarstellung

Der [Rust-Kern](../ja2-core/src/laptop/paint.rs) steuert die Aufrufe von
`DrawTextToScreen`, `DisplayWrappedString` und `ShadowText`. Bei gesetztem Bit
32 endet der erste Aufruf noch vor der Schriftauswahl. Links hat Vorrang vor
zentriert und rechts. Bei Flags null gilt links, bei reinen Effektflags
beginnt die Ausgabe an (0, 0). Die Breite des Schattenrechtecks hat ein
Vorzeichen, die Breite für die Bildschirmaktualisierung ist vorzeichenlos.
Die erste Höhenmessung bestimmt die Abstände, die zweite die Gesamthöhe.

C++ hält den Kontext während des synchronen [Rückrufs](src/paint.rs).
Er umfasst die Zeilenliste, Schrift und Zeichenpuffer. Nur Koordinaten und
Messwerte gehen über die Schnittstelle. Für die Ausrichtung ruft der Adapter
die vorhandenen variadischen Fontdienste auf. Bei einer Ausnahme bricht die
Folge ab. C++ gibt verbleibende Zeilen frei und reicht die Ausnahme weiter.
Es gibt keinen Rückfall auf die C++-Berechnung.

`laptop.paint` vergleicht alle 64 Kombinationen der unteren sechs Bits
mit weiteren hohen Bits, drei Dirty-Werten und den 16-Bit-Grenzen.
983.162 Prüfungen ergaben 12.099.692 identische Bytes mit SHA-256
`be3b094b22b3fab377018fc5ee47f3df4a00828738962f1ba64e15fa682fbcdf`.
41 Gegenproben prüfen unter anderem veränderte Koordinaten, die Übernahme
der Höhe und den verschachtelten Abbruch beim Zeichnen einer Zeile.

Auf Baum `13389ef7` dauerte die Abnahme 135,9 s mit 261 C++- und 293
Rust-CTests einschließlich je 27 Spielstandtests, 8 Formatprüfungen,
66 Tests mit C++-Sanitizern, 849 Cargo-Tests, zwei separaten Fixture-Tests
und 136 Python-Tests. Der Bericht liegt unter
`.local-build/current-dev/reports/20261215T194749.773693Z/`.
Der [Spielvergleich](../playtest/README.md#textdarstellung) zeigt die
tatsächlich erreichten Zeichenwege.
