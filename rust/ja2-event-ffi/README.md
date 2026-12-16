# Strategische Ereignisse

`P710_RUST_EVENTS` ist in CMake standardmäßig aus. Der
[Zeitplan](../ja2-core/src/events.rs) bekommt Werte und gibt Ereignisart,
Zeitpunkt und Versatz zurück. Die [C-Schnittstelle](src/lib.rs) übernimmt
keine Zeiger. Die Engine behält Verkettung, Freigabe und Rückrufe. Rust
verarbeitet die [Ereignisdaten](#ereignisdaten-im-spielstand).

## Zeitplanung

Die 18 Einstiege in `Strategic/Game Events.cpp` verwenden Minuten oder
Sekunden. Je nach Variante gilt ein absoluter Zeitpunkt, der heutige
Tagesbeginn oder ein künftiger Tag. Rust behält die Reihenfolge der
32-Bit-Rechenoperationen bei. Für künftige Tage führt auch der
Sekundeneinstieg über die ganzen Minuten des Tagesbeginns. Das macht
nach dem Überlauf einen Unterschied.

Während eines Rückrufs lässt die Engine nur neue Zeitpunkte strikt
nach dem gerade verarbeiteten zu. Sonst bleiben Einträge mit gleichem
Zeitpunkt in Einfügereihenfolge. Rust entscheidet über die Fälligkeit
und berechnet das Ende eines Intervalls sowie tägliche und periodische
Folgetermine. Die Verarbeitung des Zielzeitpunkts zuerst ist gesondert
geprüft.

`python3 -B rust/parity.py events --milestone --save-tests` vergleicht
4.952 Prüfungen und 14.972 Ergebnisbytes mit dem C++-Pfad. Dieselben
Bytes stammen auch aus dem separaten Lauf vor der Umschaltung mit
allen Rust-Schaltern aus. SHA-256
`9a3e81f4569bb51d484bb6336169df068defb580f84298694f2ef3f2861c7aaa`.
42 zusätzliche Prüfungen verändern gezielt Rückgaben an der
Schnittstelle. Der Test der Warteschlange verwendet eine Rückrufnummer
ohne Spielaktion. Der [Spieltest](../playtest/README.md#strategische-ereignisse)
prüft die Terminvergabe beim Kampagnenstart.

## Tageslicht und Temperatur

Der [Kern](../ja2-core/src/events/environment.rs) erstellt den Tagesplan
als 30 Einträge in Einfügereihenfolge. Je neun Lichtwechsel umrahmen
acht Temperaturwechsel. Die vier Schaltzeiten folgen zuletzt. Nur
Stunde 24 wird zu null. Bei gleicher Uhrzeit bleibt die Reihenfolge
erhalten. `TileEngine/environment.cpp` übergibt jeden Eintrag an
`AddEveryDayStrategicEvent`, auch nach einer Ablehnung.
Die [Zeitkonstanten](../ja2-core/src/daylight.rs) gelten auch für die
[Umgebungsklänge](../ja2-audio-ffi/README.md#umgebungsklänge).

Die [Wertschnittstelle](src/environment.rs) liefert für jeden
Temperaturcode das Ziel und den neuen Wert. C++ schreibt nur ins
gewählte Feld und setzt anschließend auch bei unbekanntem Code
`gfDoLighting`. Unterirdisch entfallen Gelände- und Wetterabfragen.
An der Oberfläche bestimmt der angefragte Sektor, ob Wüste vorliegt.
Nur dann wird das 32-Bit-Wetter des gerade aktiven Weltsektors gelesen.
Bei Regen oder Gewitter gilt die globale Temperatur. Die Rückgabe
behält auch bei Werten ab 128 das vorzeichenbehaftete Byte des Originals.

Die unabhängige Referenz auf `e544e864` und die Varianten auf `ed34f96b`
ergeben je 822 Fälle mit 33.584 bytegleichen Ausgabebytes, SHA-256
`d88fecd47532155eb1787c76c55136472d2a1170e7d5aa1f54c33c92f6fbf5bc`.
392 ABI- und acht Weiterleitungsprüfungen kontrollieren auch manipulierte
Ergebnisse. Ein vor dem Rust-Aufruf gesetztes Lichtflag fällt in der
privaten Gegenprobe bei der ersten Temperaturänderung auf.
Der Fokuslauf `20261216T175721.964488Z` bestand mit 13 und 27 Tests,
der Meilenstein `20261216T175157.690614Z` mit 472 und 486 inklusive je
27 Spielstandtests, acht Formattests und 29 C++-Sanitizer-Tests.
Der [Spielvergleich](../playtest/README.md#tageslicht-und-temperatur)
erfasst auch die in der Warteschlange tatsächlich gespeicherten Einträge.

## Lichtgruppen und Wetterhelligkeit

Der [Kern](../ja2-core/src/events/environment.rs) entscheidet für jede
Lichtquelle, ob die Nacht- oder Abendgruppe sie schaltet. C++ liest
die Flags unmittelbar vor der Entscheidung und führt `LightSpritePower`
bei Bedarf aus. So kann der Aufruf noch spätere Plätze verändern.
Lichter von Söldnern bleiben ausgenommen. Ein gesetztes Gruppenbit allein
genügt bei inaktiven oder schon richtig geschalteten Quellen nicht.

Außerhalb des Netzwerkspiels ersetzt Hitze den Helligkeitswert durch 2.
Nach der erneuten Keller- und Höhlenprüfung berechnen Regen und Schnee
einen Zuschlag von 1, Gewitter von 2 und Sandsturm von 5 auf den
ursprünglichen Umgebungswert. Die Addition erfolgt vor der Begrenzung auf
12. Bei normalem oder unbekanntem Wetter bleibt der vorher ermittelte
Wert erhalten. C++ steuert weiterhin die Wettergeräusche, die Lichtquellen
und den Bildaufbau.

Die unveränderte Referenz `ed34f96b` und beide Varianten auf `281b86cb`
liefern in 187 Fällen 95.313 identische Bytes mit SHA-256
`944760fc5cc56562282ebce6de6d86202c1bc95fe494869a4f25433035ee8e5b`.
75.008 ABI-Prüfungen und 41 Prüfungen der Weiterleitung ergänzen die
Matrix. Eine private Kopie berechnete die Hitzeregel erneut in C++.
Die Matrix blieb gleich, die geänderte Rust-Rückgabe fiel in Prüfung 5 auf.
Fokus `20261216T181548.529405Z` bestand mit 14 und 30 Tests,
Meilenstein `20261216T180905.080451Z` mit 473 und 489 einschließlich je
27 Spielstandtests, acht Formattests und 32 C++-Sanitizer-Tests.
Der [Spielvergleich](../playtest/README.md#lichtgruppen-und-wetterhelligkeit)
belegt die tatsächlichen Lichtentscheidungen und ihre Anwendung.

## Lokale Wetterverteilung

Der [Wetterkern](../ja2-core/src/events/weather.rs) wählt einen Sektor
gewichtet aus, breitet Wetter in mehreren Durchläufen aus und füllt
anschließend Lücken. Die 256 Einträge folgen der festen strategischen
Sektorkodierung. Nur die Indizes 0 bis 254 sind Ziele. Durch die
historische Kürzung auf ein Byte kann Index 255 links von 0 oder oberhalb
von 15 als Quelle gelesen werden. Index 0 zählt nie als Nachbar.
Bei mehreren passenden Nachbarn überschreibt jeder Wurf den vorherigen.
Jeder Erfolg löst einen weiteren Durchlauf aus. Lücken mit vier
Wetter-Nachbarn werden immer gefüllt, bei drei entscheidet ein Wurf
mit Schwelle 66. Alle Änderungen wirken sofort auf spätere Sektoren.

Die [Wertschnittstelle](src/weather.rs) übernimmt und liefert je 768
Bytes. C++ behält die Ausgangstabelle und übernimmt nur die beiden
Statusfelder der Zielsektoren. Der synchrone Rückruf benutzt die
unveränderte Zufallsquelle. Er muss bis zur Rückkehr gültig bleiben und
darf keine Ausnahme über die Grenze tragen. Bei fehlendem Rückruf bleibt
das Feld unverändert. Der Spielprüfer setzt eine frisch initialisierte
Tabelle voraus. Die direkte Matrix prüft auch vorbelegte Felder.
Das ungenutzte Makro `USE_AGGRESSIVE_ASSERTIONS` würde die alte Prüfung
der Koordinaten aktivieren. Dieser Sonderbau behält den C++-Pfad und
gehört nicht zur Linux-Abnahme.

Die unveränderte Referenz `281b86cb` und beide Varianten auf `89e5c7bf`
lieferten in 22.634 Prüfungen je 506.304 identische Bytes, SHA-256
`afcd9b9a4a7596faf98463532f2edac200e8b7ea3f85192d39c0f489238b1763`.
66.564 ABI- und 354 Weiterleitungsprüfungen decken unter anderem die
Übernahme einer künstlich veränderten Karte in die Warteschlange ab.
Fokus `20261216T182946.236263Z` bestand mit 15 und 33 Tests,
Meilenstein `20261216T182421.068510Z` mit 474 und 492 einschließlich je
27 Spielstandtests, acht Formattests und 35 C++-Sanitizer-Tests.
Der [zweite Spieltag](../playtest/README.md#wetter-am-zweiten-spieltag)
prüft die Terminfolge im Spiel. Auf diesem Stand steuert C++ noch
die Tagesprognose und die Einreihung.

## Tagesprognose

Der [Rust-Kern](../ja2-core/src/events/forecast.rs) steuert mit
`P710_RUST_EVENTS` den Tageswechsel in `ForecastDayEvents`. Bleibt der Tag
gleich, endet die Prüfung sofort. Sonst setzt die Engine den Umgebungstag
und bereitet die Geräusche vor. Der danach gelesene Tag entscheidet,
ob Wetterversuche folgen. Regen und Sand haben je einen Wurf pro Versuch.
Schnee hat zusätzlich eine Vorprüfung, auch bei null Versuchen.
Die Gewitterwahl folgt erst nach der Verteilung. Jeder nasse Sektor erhält
Beginn und Ende direkt nacheinander. Auch bei abgelehntem Beginn wird
das Ende angefordert. Zeiten und Bereiche rechnen wie in der Referenz
modulo 2³². Der Zufallsgenerator bleibt im Spiel.

Die [Schnittstelle](src/forecast.rs) übernimmt acht synchrone Rückrufe
per Wert. Fehlt einer, meldet sie vor dem ersten Zugriff Status 1.
Sie hält keine Funktionszeiger über das Aufrufende hinaus. Zwischen
Rückrufen können sich Optionen ändern. Die Wetterkarte enthält nur
die 255 Zielwerte. Die Variante mit `USE_AGGRESSIVE_ASSERTIONS` bleibt
beim bisherigen C++-Pfad.

Die unveränderte Referenz `89e5c7bf` und beide Varianten auf `783a23fe`
lieferten in 123 Prüfungen jeweils 4.272 identische Bytes, SHA-256
`8654f230b3643e74cda346b9e4b16a8ed08c8a937147780f02389c13386f780f`.
42 ABI- und 27 Weiterleitungsprüfungen decken fehlende Rückrufe und
eine vom Test geänderte Minute ab. Der Meilenstein
`20261216T184217.469354Z` bestand mit 475 und 495 CTests,
je 27 Spielstandtests darin, acht Formattests und 38 C++-Sanitizer-Tests.
Der [Spielvergleich](../playtest/README.md#tagesprognose-und-terminfolge)
trennt die Prognose von den Lesezugriffen des Zeitplaners.

## Sektorwetter

Der [Rust-Kern](../ja2-core/src/events/atmosphere.rs) entscheidet im
P710-Pfad über den aktuellen Oberflächensektor, den Wetterwechsel und
den Ton. Die [Werteschnittstelle](src/atmosphere.rs) unterscheidet den
Oberflächensektor 255 vom Untergrundwert 256. Die Sektorrechnung kürzt
wie der ursprüngliche Code erst nach der Rechnung mit 32 Bit. Der
Wettervergleich berücksichtigt den gesamten alten 32-Bit-Wert. Die
öffentliche Abfrage liefert weiterhin ein Byte. Unter Tage greift sie
gar nicht auf die Sektortabelle zu.

Nur ein tatsächlicher Wechsel im aktuellen Oberflächensektor erzeugt
eine Meldung. Keller und Höhlen unterdrücken hier die Lichtanforderung.
Der Dialog erfolgt auch für entfernte Sektoren, vor dem Schreiben des
Wetterwerts. Nach der Sektornamensabfrage kann bereits ein anderer
Altwert vorliegen. Ab Index 5 wäre der Zugriff auf die fünf Wettertexte
ungültig. Nach der Freigabe für vergleichbare ungültige Speicherzugriffe
lassen beide Varianten dann nur diese Meldung aus. Ein ungültiger
Wunschwert behält den bisherigen Fehlerpfad vor jedem Tabellenzugriff.

Die aktuelle Tonoption muss genau 1 sein. Regen, Gewitter und Sand
starten eine freie Schleife mit Lautstärke 70, 140 oder 105. Ein
belegter Kanal bleibt beim Wechsel zwischen diesen Wetterarten erhalten.
Das Wetter für den Blitz wird nach dem Klangstart neu gelesen. Ein
Stopp öffnet diesen Pfad auch dann nicht, wenn sein Rückruf das Wetter
ändert. Sampleverwaltung, Wiedergabe, Meldung, Dialog und Lichtausgabe
bleiben in C++. Die Variante mit zusätzlichen Koordinaten-Assertions
verwendet den C++-Pfad.

Das unveränderte Original `783a23fe` und beide Varianten auf `98c906de`
lieferten in 550 Prüfungen je 13.344 identische Bytes mit SHA-256
`2c6723184039c24ce0455baef611d2b0abe24d55577f3ff970c18832751673ec`.
229 Prüfungen für den ungültigen Textindex laufen ausschließlich mit dem
Schutz in beiden Varianten. Dazu kommen 1.159 ABI- und 123 Weiterleitungsprüfungen.
Meilenstein `20261216T185921.631498Z` bestand mit 477 und 499 CTests,
darin je 27 Spielstandtests, acht Formattests und 42 C++-Sanitizer-Tests.
Der [Spielvergleich in A9](../playtest/README.md#zugestellte-wettertermine)
verfolgt die Effekte der tatsächlichen Zustellung.

## Gewitterfolge

Der [Rust-Kern](../ja2-core/src/events/lightning.rs) steuert mit
`P710_RUST_EVENTS` den Blitz, zehn verzögerte Donnerplätze und die
Anforderung zwischen zwei Zügen. Die [Schnittstelle](src/lightning.rs)
übergibt nur Werte und vier synchrone Rückrufe. C++ hält den Zustand
zwischen den Aufrufen, liest die globalen Felder und die drei Blitzmuster
und führt die Effekte aus. Der Kern veröffentlicht den aktuellen Zustand
vor jedem Effekt. Danach liest er Uhr, Einstellungen und Zustand erneut.
So bleiben Änderungen durch verschachtelte Aufrufe sichtbar. Bei
zusätzlichen Koordinaten-Assertions bleibt der Originalpfad aktiv.

Der Taktfilter verwendet 16 Millisekunden. Erst nach Überschreiten des
jeweiligen Termins ertönt Donner oder endet die zusätzliche Sicht.
Der Pausentest folgt danach.
Beim ersten Rücksprung der Uhr werden die zehn zunächst mit null belegten
Plätze frei. Die Uhr und die Zeitberechnung laufen wie bisher in 32 Bit.
Bei Umgebungsstufe null ergibt das vorzeichenbehaftete Minimum −1 und
nach der Umwandlung in ein Byte 255. Ein ungültiger Musterindex oder das
Ende eines unpassenden Musters beendet die Auswertung vor dem Zugriff.
Solche Indizes liefern im Original keinen definierten Vergleichswert.

Original `98c906de` und beide Varianten auf `2ac1dfd2` lieferten bei
216 Prüfungen 47.616 identische Bytes mit SHA-256
`39785fb151fa1963fc19a1cf316c4d0db25e412ad6111407073a7e50c7cf24bc`.
73 ABI- und 28 Weiterleitungsprüfungen decken unter anderem fehlende
Rückrufe und einen geänderten Startzustand ab. Ein Uhrwechsel beim
ersten Donner ergab statt zehn Klängen genau einen. Der zusätzliche
Mitschnitt stimmt in allen 40.704 Bytes überein.

Meilenstein `20261216T191800.386922Z` bestand mit 478 und 502 CTests,
darin je 27 Spielstandtests. Hinzu kamen acht Formattests und 45 Tests
mit C++-Sanitizern. Die [Probe in A9](../playtest/README.md#gewitter-in-a9)
belegt den Takt im Spiel. Der Übergang zwischen Zügen ist nativ geprüft.

## Weltuhr

[Kalender und Geschwindigkeit](../ja2-core/src/events/world.rs) verwenden
nur Werte. Beim Start, beim Fortschalten, bei einem Ereignis und beim
Laden werden Tag, Stunde und Minute aus den Sekunden berechnet. Abfragen
der Tageszeit verwenden wie bisher die zwischengespeicherten Felder.
Die Startminute eines Tages berücksichtigt den 32-Bit-Überlauf der
Sekunden vor der Division. Tageslicht gilt von 7 Uhr bis vor 21 Uhr.

Die Geschwindigkeit in Spielsekunden und die Anzahl der Aktualisierungen
pro Sekunde sind getrennte Größen. Bei Minuten bestimmt das untere Byte
vor der Begrenzung auf 60 die Auflösung. Beim Sekundenmodus beträgt
die Auflösung für jeden positiven Wert mindestens eins. Eine Stunde
pro Sekunde ergibt 60, alle anderen Stundenangaben ergeben 59.
Bildschirm, Pausen und die Ausführung der Ereignisse steuert C++.

Der native Vergleich `events.world` umfasst 19.988 Prüfungen. Darunter
sind 21 geladene Zeitstände, absichtlich abweichende Kalenderfelder,
alle 256 direkten Auflösungen und die sechs Einträge der
Geschwindigkeitstabelle. Die 79.852 Ergebnisbytes stimmen mit dem
vorab gebauten C++-Programm überein. SHA-256
`03ee3e991ca2f03c93c60cb8e55de02f1665f0b4d587a43495d70ff7e6d3889f`.
`events.world_dispatch` prüft mit 18 Kontrollen, dass die Engine
gezielt geänderte Rückgaben übernimmt. Die [Spielprobe](../playtest/README.md#weltuhr)
prüft die Rückgaben mit eigenen C++-Rechnungen.

## Taktsteuerung

[Der Taktplan](../ja2-core/src/events/tick.rs) bestimmt, ob
`UpdateClock` wartet, einen ganzen Schritt ausführt oder mit
`WarpGameTime` einen Teil der Spielzeit verarbeitet. Den Zeitpunkt des
letzten Schritts und die verarbeiteten Anteile schreibt die Engine vor
dem Aufruf zurück. Danach verwendet der zweite Rust-Aufruf die aktuelle
Auflösung und den aktuellen Zähler. Auch eine Zeitdifferenz von null
kann einen Aufruf der Ereignisverarbeitung auslösen.

Die Rechnungen behalten die vorzeichenlosen 32-Bit-Zwischenwerte des
Originals bei. Das gilt auch für das Abziehen von 1.000 Millisekunden
in der ersten Sekunde. Eine Auflösung von eins ändert die zuletzt
gespeicherte Teilung nicht. Bildschirm, Pause, Überblendungen, das
Ablesen der Uhr und die Ausführung der Ereignisse bleiben in C++.

`events.tick` vergleicht 2.630 Aufrufe von `UpdateClock` mit kontrollierter
Echtzeit. Die statischen Taktwerte bleiben zwischen den Schritten erhalten.
Die Spielsekunden beginnen pro Schritt bei 1.000, um den einzelnen
Fortschritt sichtbar zu machen. Die 5.283 Prüfungen decken alle
Auflösungen eines Bytes, Umschaltungen, Unterbrechungen und den
Zeitstempelüberlauf ab. Die 63.120 Ergebnisbytes stimmen mit der
separaten C++-Referenz überein. SHA-256
`30bad07f8f26d21ab922c6696d591188eabe03b3a4a3848bbca0d680a0899f77`.
`events.tick_dispatch` belegt mit 37 Prüfungen die drei Aktionen, die
Übernahme der Zustände und das Ausbleiben von Aufrufen bei gesperrtem
Takt. Die Ereignisliste ist in dieser Probe leer. Die
[zusätzliche Kartenprobe](../playtest/README.md#laufende-weltuhr)
erreicht die Taktsteuerung, Fälligkeit und Folgeentscheidungen mit
den beim Kampagnenstart tatsächlich eingereihten Ereignissen.

## Weltuhr im Spielstand

Das [Uhrformat](../ja2-core/src/events/wire.rs) enthält 62 Bytes.
Der Modus ist vorzeichenbehaftet. Sieben weitere 32-Bit-Werte liegen
ebenfalls in Little Endian vor. Zehn einzelne Bytes bleiben auch bei
Werten über eins unverändert. Die letzten 20 Bytes sind reserviert und
gehören zum Spielstand. Die beiden Reservebytes der 64-Byte-Schnittstelle
gibt es nur für die Übergabe zwischen C++ und Rust.

Beim Speichern kommen Pause und Sperre aus den Argumenten des Aufrufs.
Bei einem zu kurzen Schreibzugriff bricht die Engine am selben der 19
Felder ab wie bisher. Beim Laden bildet der aktuelle Zustand den
Ausgangspunkt. Der vorhandene Pufferleser ersetzt die Felder einzeln.
Passt eines nicht mehr, behält es seinen alten Wert. Der Leser kann
anschließend noch ein kleineres Feld ab derselben Position lesen.
Bei einem Fehler bleiben die abgeleiteten Kalenderfelder unverändert.

`events.wire` prüft 4.293 Bedingungen und 310.784 Ergebnisbytes gegenüber
dem C++-Programm vor dem Umbau. SHA-256
`2a4bae6d9366c5a5f8714f8ad7aae87280887261b153f7593dc5508eec1be6fd`.
Die Fälle umfassen 0 bis 66 verfügbare Bytes an einem ungeraden
Startversatz, einen bereits gesetzten Lesefehler, alle 496 einzelnen
Bits und verkürzte Schreibzugriffe an allen Feldgrenzen. Der Test
fängt `FileWrite` am Testhandle ab. Zwölf weitere Kontrollen in
`events.wire_dispatch` belegen die Übernahme geänderter Rückgaben.
Den vollständigen Dateipfad deckt die [Spielprobe](../playtest/README.md#uhrformat) ab.

## Pause und Zeitstufen

Die [Steuerung](../ja2-core/src/events/control.rs) unterscheidet
explizite Wahl und schrittweisen Wechsel. Auf der Karte wird beim
Wechsel die einfache Geschwindigkeit übersprungen. Bei der direkten
Wahl wird sie auf der Karte zu null, im Spielbildschirm wird die
einfache Geschwindigkeit erzwungen. Eine Anforderung der Stufe null
löscht den geplanten Halt zur nächsten Stunde vor der Zuordnung.
Die Spielregeln für die Freigabe und das Anzeigen von Meldungen
bleiben bei der Engine.

Pausensperren erhalten ihren Grund beim Entsperren. Eine blockierte
Fortsetzung fordert eine Meldung an. Bei wiederholten oder blockierten
Aktionen bleiben auch aus Spielständen gelesene Statusbytes über eins
erhalten. `events.control` umfasst 384 Stufenentscheidungen, 160
Pausenfälle und 128 Abfragen der aktiven Beschleunigung. Erlaubnis,
Rückmeldung, Start einer beschleunigten Zeitstufe und der Warnaufruf
werden dazu im Test gezählt und kontrolliert beantwortet.

Vier zusätzliche Ablehnungen betreffen geladene Moduswerte außerhalb
der Tabelle. Die 4.788 Prüfungen ergeben wie beim ursprünglichen C++-Programm
19.152 Bytes mit SHA-256
`ab51be3bf931c3e860dac788ec15385a7e3b8ac5e4a98d93b6de2f22f4fd5a00`.
`events.control_dispatch` enthält weitere 17 Prüfungen. Die Rückkehr
von einer geladenen Stufe 6 zur letzten Tabellenstufe 5 ist abgedeckt.
Bei Schrittbefehlen, die außerhalb der Tabelle lesen würden, liefert
Rust nach der Freigabeprüfung keine Stufenänderung. Bei Ablehnung
bleibt der Aufruf der Meldung erhalten. Für solche ungültigen Tabellenzugriffe gibt es
keinen definierten C++-Vergleich.

## Ereignisfolge und Löschung

`P710_RUST_EVENTS` nutzt für die strategische Warteschlange
[route.rs](../ja2-core/src/events/route.rs). Bei normalem Zeitfortschritt
führt P710 auch überfällige Einträge aus. Steht ein bestimmter Zielzeitpunkt
an erster Stelle, läuft nur der letzte Eintrag zu genau dieser Sekunde.
Rust entscheidet über Ausführung, Uhr und Restzeit sowie den Abschluss
nach einer Unterbrechung. Die Rechnung ist vorzeichenlos mit 32 Bit.

Rust unterscheidet beim Entfernen zwischen Behalten, sofortigem Lösen
und Vormerken. Die Einzelsuche berücksichtigt Parameter und Kennung,
die Gruppensuche nur die Kennung. Beide überspringen vorgemerkte
Einträge. Beim Aufräumen zählt das Vormerkbit selbst. Die übrigen Bits
bleiben beim Vormerken erhalten. C++ führt die Rückrufe aus, verwaltet
die Verkettung und gibt die Einträge frei.

`events.route` vergleicht Reihenfolge, Zeitpunkte und verbleibende
Einträge. Eine kontrollierte Ereignisfunktion hält einzelne Einträge
zurück oder unterbricht einen Zeitschritt. Die Matrix prüft auch
Zeitgleichheit, Zeitsprünge über die 32-Bit-Grenze und das spätere
Löschen von Duplikaten. 318 Prüfungen und 1.272 Bytes stimmten vor
und nach der Integration überein. SHA-256
`8032c02d1cafeb587ca6d216136f32a2ccb742ad6b47d2576b3f2e9a57312ff8`.
Weitere 22 Prüfungen in `events.route_dispatch` verfolgen die Übernahme
veränderter Rückgaben aller drei Funktionen.

Der vollständige Vergleich dauerte 125,4 s mit 203 C++- und 209 Rust-CTests,
8 Formatprüfungen, 14 Prüfungen mit C++-Sanitizern, 615 Cargo-Tests,
zwei separaten Fixture-Tests und 118 Python-Tests.
Der Spielstandvergleich dauerte 70,0 s und der Release-Menütest 12,9 s.

## Uhrfortschritt

Unter `P710_RUST_EVENTS` berechnet [advance.rs](../ja2-core/src/events/advance.rs)
den direkten Zeitschritt, die Abfragezeit, die Untergrenze nach einem
Rückruf und den Sprung zum nächsten Morgen um 08:15 Uhr. P710 rechnet
mit der globalen Schrittweite. Die lokal berechnete Ersatzrate kommt
bei den Zeitabfragen und beim Vorrücken nicht zum Einsatz. Rust erhält
auch diese Unterscheidung.

Der direkte Zeitschritt verwendet 32-Bit-Arithmetik. Wird ein Ereignis
ausgeführt, entscheidet anschließend die vom Rückruf hinterlassene Uhr.
Rust vergleicht den aktuellen Zeitpunkt mit der dann gültigen Untergrenze.
Eine Rückwärtsbewegung löst weiterhin die C++-Assertion aus. Die Korrektur
auf die Untergrenze ist bei deaktivierter Assertion vorgesehen und im
Rust-Kern separat geprüft. C++ führt die Rückrufe aus, aktualisiert den
Bildschirm und stellt nach einem Zeitsprung die ursprüngliche Rate wieder her.

`events.advance` prüft die tatsächliche Abfragereihenfolge, ausgelassene
Abfragen, geänderte Zustände nach Rückrufen und den Tageswechsel.
Bei 587 Fällen stimmen 12.999 Prüfungen und 57.588 Bytes vor und nach
der Integration überein. SHA-256
`ffb8349c81eb21f20786ee99124eebaa613ad9d911f0d512395f03736f34ea13`.
Die 63 Prüfungen in `events.advance_dispatch` belegen, dass Änderungen an
allen drei Rückgaben wirksam werden. Der Sprung zum nächsten Morgen
wurde im nativen Test ausgelöst.

Der vollständige Vergleich dauerte 113,7 s mit 204 C++- und 211 Rust-CTests,
8 Formatprüfungen, 16 Prüfungen mit C++-Sanitizern, 619 Cargo-Tests,
zwei separaten Fixture-Tests und 119 Python-Tests.
Der Spielstandvergleich dauerte 67,8 s und der Release-Menütest 21,9 s.

## Ereignisdaten im Spielstand

Der [Kern](../ja2-core/src/events/record.rs) kodiert und dekodiert pro
Knoten Zeitstempel, Parameter und Zeitversatz als Little-Endian-Wörter,
danach Ereignisart, Rückrufnummer und Flags. Alle 120 einzelnen Bits
und alle Werte der drei Bytefelder sind getestet. Der [Adapter](src/record.rs)
übergibt nur Werte. Das zusätzliche reservierte ABI-Byte gehört nicht zum
Spielstand.

Der Linux-x86-64-Datensatz behält 32 Bytes. C++ schreibt die ersten
acht Bytes wie die Referenz und behandelt die letzten neun Bytes als
unveränderten Bereich. Dazu gehören die drei abschließenden Füllbytes.
Beim Laden entsteht die Verkettung neu. Kein gespeicherter Zeigerwert
wird ausgewertet. Schon in P710 hängen die ersten acht Bytes von der
Adresse des Nachfolgers im jeweiligen Lauf ab.

Die [native Prüfung](../../patches/rust-event-record-b465.patch) vergleicht
beim Schreiben alle 32 Bytes im selben Prozess. Der direkte Vergleich
zwischen den Programmen spart die Adressen aus. Er umfasst 356 Prüfungen
und 2.064 deterministische Bytes mit SHA-256
`c7d9398e009b4b9666faec3c373876ce22275082956aa3685336cfee746801d2`.
Kurze Schreibvorgänge, alle Kürzungen einer Liste aus zwei Einträgen, ein
unmöglicher Zähler, das leere Ergebnis und die Wiederherstellung der
Verkettung sind abgedeckt. 512 weitere Prüfungen verfolgen veränderte
Rückgaben und kontrollieren, dass zu kurze Listen vor dem ersten
Dekodieren abgewiesen werden.

Der vollständige Vergleich dauerte 92,8 s mit 207 C++- und 215 Rust-CTests,
8 Formatprüfungen, 18 Prüfungen mit C++-Sanitizern, 646 Cargo-Tests,
zwei separaten Fixture-Tests und 120 Python-Tests.
Der Spielstandvergleich dauerte 67,1 s und der Release-Menütest 15,4 s.

## Spielerpause

Der [Rust-Kern](../ja2-core/src/events/overlay.rs) entscheidet über
Spielerpause, Bildschirmmaske, Uhrenbereich und Position des Pausenfensters.
Ein Gespräch unterbindet das Umschalten. Beim Fortsetzen im taktischen
Bildschirm wechselt Stufe null auf eins. Die Weltuhr kann gesperrt bleiben,
während die Timer und das Scrollen schon wieder freigegeben sind.

Die Taste wertet jedes gesetzte Statusbyte als wahr. Die Sichtprüfung
des Dialogs verlangt dagegen zweimal genau eins. Die Maske kann schon
vor der Uhrregion entstehen. Bildschirm und Fenstermaße werden vor der
Division auf vorzeichenbehaftete Werte erweitert. Das bewahrt die
Rundung bei übergroßen Fenstern.

Der [Vergleich](../../patches/rust-clock-overlay-b465.patch) prüft
auch doppelte Anmeldungen, das Entfernen der Maske, Hilfetexte und
Zeichenkoordinaten. Auf 4.367 Prüfungen entfallen 16.948 gleiche Bytes.
SHA-256 `de5bb9ee84a8bf18e6ad62fd702cb41949dc1b5fd4570ca748e196c1da3c7cd5`.
32 weitere Prüfungen verfolgen die Wirkung veränderter Rückgaben.
Die echte Karte erreicht die Spielerpause, die Uhrregion und die
Maskenentscheidung. Die Zeichenroutine ist durch den nativen Test belegt.

Der vollständige Vergleich dauerte 136,7 s mit 208 C++- und 217 Rust-CTests,
8 Formatprüfungen, 20 Prüfungen mit C++-Sanitizern, 652 Cargo-Tests,
zwei separaten Fixture-Tests und 121 Python-Tests.
Der Spielstandvergleich dauerte 73,4 s und der Release-Menütest 15,4 s.

## Zeitbeschleunigung

Die [Rust-Regeln](../ja2-core/src/events/compression.rs) ordnen den
Tasten der strategischen Karte den passenden Zeitbefehl zu. Beim
Start entscheidet die Uhr nach dem Fortsetzen, nach der Freigabe und
nach einem Stufenwechsel jeweils neu. Die zweite Freigabe beim Erhöhen
darf abweichen. Auch bei einer zweiten Ablehnung wendet der aufrufende
Start die aktuelle Stufe an. Beim Stopp wird die Rate null gesetzt,
während sich die Engine die Stufe merkt.

Die [native Matrix](../../patches/rust-clock-compression-b465.patch)
vergleicht fünf Befehle auf drei Bildschirmen mit den Stufen null bis
fünf, Statusbytes einschließlich 255, Sperren, erster Anwendung und
drei Freigabeverläufen. Sie erfasst auch die Zahl der Anfragen,
Erklärungen, Aufrufe beim Beschleunigen und Warnungen.
189.540 Prüfungen und 758.160 Ergebnisbytes stimmten überein.
SHA-256 `b021811c891f11ad6abbb002521263131c0b10442099f36e24363cdb042c6a14`.
Zehn zusätzliche Prüfungen verfolgen die Wirkung veränderter Rückgaben.

Der [Sektorübergang](../playtest/README.md#erster-sektor) erreicht
die Umschaltung und den Start. Erhöhen, Senken und expliziter Stopp
sind in der nativen Matrix geprüft.

Der vollständige Vergleich dauerte 116,4 s mit 209 C++- und 219 Rust-CTests,
8 Formatprüfungen, 22 Prüfungen mit C++-Sanitizern, 657 Cargo-Tests,
zwei separaten Fixture-Tests und 122 Python-Tests.
Der Spielstandvergleich dauerte 75,6 s und der Release-Menütest 13,1 s.

## Ansehen und Aktivität

`ja2_core::events::standing` berechnet die Verlustquote, die Änderung
des Ansehens, die Reaktion auf Grenzwerte sowie die Bedingungen für
zu niedrige Motivation, ausstehende Zahlungen und fehlende Aktivität.
Hinzu kommen der letzte Aktivitätstag, die Geduld bei ausbleibendem
Fortschritt und der Übertrag neuer Sektorbesuche zum nächsten Tag.
Profile, Einstellungen und Änderungen des Spielzustands bleiben in C++.

Die Quote wird mit einfacher Gleitkommagenauigkeit berechnet, zuerst
auf eine Ganzzahl und danach auf das untere Byte gekürzt. Toleranz 101
unterdrückt den jeweiligen Vergleich. Die Motivationsgrenze verwendet
ganzzahlige Division in Richtung null, auch bei negativen Werten.
Beim Inaktivitätslimit zählt das Grundbyte als vorzeichenlos. Erst
nach dem vorzeichenbehafteten Zuschlag und der Begrenzung auf
mindestens null wird erneut auf ein Byte gekürzt.

`events.standing` vergleicht unter anderem alle 65.536 Paare von
Ansehen und Änderungswert sowie alle Kombinationen der beiden
Motivationsbytes. Die native Referenz prüft den Übertrag durch die
echte Tagesroutine mit fest vorgegebenen Fortschrittsabfragen.
1.077.504 Prüfungen ergeben 4.310.016 gleiche Vergleichsbytes mit
SHA-256 `198315b16328b469dd2372923ebbd33068896cbe6610356d6f16a4d9cec977ee`.
`events.standing_dispatch` belegt durch 224 Prüfungen die Übernahme
der neun Ergebnisse einschließlich der gemeinsamen Grenzwertprüfung.

Der vollständige Vergleich dauerte 141,0 s mit 244 C++- und 255 Rust-CTests,
8 Formatprüfungen, 24 Prüfungen mit C++-Sanitizern, 754 Cargo-Tests,
zwei separaten Fixture-Tests und 131 Python-Tests.
Der Spielstandvergleich dauerte 74,1 s und der Release-Menütest 12,6 s.

## Fortschrittsmeldungen

`ja2_core::events::notice` bestimmt die Priorität der täglichen
Meldungen anhand des Fortschritts und der bisherigen Benachrichtigungen.
Eine frühe Meldung beendet die Verarbeitung vor dem Übertrag der neuen
Sektorbesuche. Rückschlag, Erholung oder ein Tag ohne Aktivität
durchlaufen dagegen das Ende der Routine. Bei Inaktivität bestimmt
Rust den neuen Tageszähler und die nächste noch ausstehende Beschwerde.
Der Tageszähler läuft nach 255 auf null über. Der Vergleich mit den
Vielfachen der Toleranz rechnet in voller Breite.

C++ liest die Eingaben, sendet die E-Mail, setzt die Markierungen und
führt die Aufrufe für Logbuch und Loyalität aus. Der native Vergleich
ersetzt diese externen Aufrufe durch Beobachter. Er prüft ihre Argumente
und Reihenfolge einschließlich des Loyalitätsaufrufs mit Wert null.
`events.notice` deckt 102.405 Fälle ab, darunter alle 1.024 Kombinationen
der zehn relevanten Markierungen und alle 256 Werte des Tageszählers.
890.041 Prüfungen ergeben 819.240 identische Vergleichsbytes mit SHA-256
`03e8013414d8158b38051429326b1faeb561b67aa4bd132d0a5a9b46cbb85edb`.
`events.notice_dispatch` belegt mit 67 Prüfungen die Übernahme beider
Entscheidungen. Die gesonderte JA2UB-Variante ist nicht geprüft.

Der vollständige Vergleich dauerte 162,1 s mit 245 C++- und 257 Rust-CTests,
8 Formatprüfungen, 26 Prüfungen mit C++-Sanitizern, 761 Cargo-Tests,
zwei separaten Fixture-Tests und 131 Python-Tests.
Der Spielstandvergleich dauerte 73,9 s und der Release-Menütest 12,9 s.
