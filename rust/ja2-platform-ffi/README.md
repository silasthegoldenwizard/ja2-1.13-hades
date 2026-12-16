# Plattformdienste

Der Schalter `P710_RUST_PLATFORM` aktiviert die [Rust-Steuerung](../ja2-core/src/platform.rs)
für die Dienste und das [Hauptprogramm](#hauptprogramm-und-spielschleife).
Die [Dienstfunktion](src/lib.rs) bestimmt den jeweils nächsten
Schritt in `InitializeStandardGamingPlatform`, `ShutdownStandardGamingPlatform`
und `CreateStandardGamingPlatform`. Der [C++-Adapter](../../patches/rust-platform-b465.patch)
führt die einzelnen Aufrufe aus. Er hält die Dienstzustände und die
erste abgefangene Ausnahme während des Beendens. Der CMake-Schalter
ist standardmäßig aus. Der [Rust-Spielbuild](../README.md#das-spiel-mit-rust-bauen)
schaltet ihn ein.

## Vertrag

`ja2_platform_step(previous, answer)` erhält zwei Bytes. Die Aufrufe
beginnen mit `Boot`, `Stop` oder `Create`. Nach einer Zustandsabfrage
steht 0 für falsch und 1 für wahr. Am Anfang und nach einem
Ressourcenaufruf gilt 2. Die Rückgabe ist eine ein Byte breite
`PlatformAction`. Ein ungültiges Paar liefert `Invalid`. Der Adapter
verwirft einen Wechsel in einen anderen Ablauf, einen Rücksprung
oder einen Abschluss an einer unzulässigen Stelle.

Jeder Aufruf hat seine eigene Fortsetzung. Ein Rückruf kann die Flags
verändern, die der nächste Schritt abfragt. Beim Start gilt das unter
anderem für die Sprachdaten und die Tonausgabe. Beim Beenden wird
der Tonstatus nach der Streamwartung erneut gelesen. Der Spiellauf,
der erste Versuch einer Spielinitialisierung und die Spieluhr haben
getrennte Zustände. Die Abmeldung des Bildrückrufs darf den Ablauf
sofort mit einer Ausnahme beenden. Unter den übrigen abgefangenen
Fehlern bleibt der erste maßgeblich.

## Vergleich

```sh
python3 -B rust/parity.py platform
python3 -B rust/parity.py platform --milestone --save-tests
```

Der [Engine-Patch](../../patches/rust-platform-b465.patch) stellt die drei
ursprünglichen Funktionskörper im ausgeschalteten Zweig bereit. Das
Spiel und der Komponententest übersetzen denselben Kontrollfluss.
Der Test stellt die Dienste durch kontrollierte Funktionen dar. Er
vergleicht Aufrufe, Argumente, Flags vor jedem Aufruf, Endzustände,
Rückgaben und Fehler. Enthalten sind 16 Startkonfigurationen,
16.384 Teilzustände beim Beenden, erneute und verschachtelte Aufrufe,
Fehler bei der Schriftinitialisierung und mehrere gleichzeitige Fehler.

Auf Baum `9140a74b` stimmen 1.895.597 Prüfbytes bei 323.534 gemeinsamen
Prüfungen mit dem Original aus `40950be5` überein. Alle 65.536 ABI-Paare
und 38 Prüfungen der Rückgabeübernahme bestanden. Zwölf veränderte
Fassungen wurden erkannt. Der lokale Originalvergleich liegt unter
`.local-build/astra-platform-40950be5/reference.py` mit `ref.log`.

Die Abnahme `20261216T045754.086657Z` dauerte 118,9 s. Bestanden
sind 404 C++-, 406 Rust-, acht Format- und fünf Sanitizer-Tests,
1.128 Cargo-Tests, zwei separate Fixturetests und 185 Helfertests.
Der [Spielvergleich](../playtest/README.md#plattformdienste) belegt
Start und Abschaltung mit und ohne Ton. Die Ausführung der Dienste und
ihr Speicherbesitz liegen weiterhin in C++.


## Hauptprogramm und Spielschleife

`ja2_platform_main(phase, value, failed)` entscheidet in sieben Phasen
über Hilfe, Profilprüfung, Startbild, den nächsten Bilddurchlauf und
das Beenden. Der [Rust-Kern](../ja2-core/src/platform/runtime.rs)
unterscheidet vier erreichte Startabschnitte. Vor dem Verzeichniswechsel
kann ein Fehler direkt zum Ende führen. Nach dem Wechsel ist das
Arbeitsverzeichnis wiederherzustellen. Ein installierter Fehlerberichter
bekommt die Diagnose. Ab dem ersten Versuch, die Plattform zu starten,
geht das Abschalten der Wiederherstellung voraus.

Der [Adapter](src/runtime.rs) prüft die Bytekombinationen. Die Rückgabe
enthält Aktion und Fehlerbit. Bei ungültigen Werten meldet er `Invalid`.
Das [Hauptprogramm](../../patches/rust-platform-main-b465.patch) hält
Verzeichnisse, Ausnahmen und Dienste in C++. Es prüft, dass auch eine
unzulässige Folge beim Beenden die fälligen Arbeiten ausführt und als
Fehler endet. Ein früherer Fehler bleibt beim Abschalten und beim
Wiederherstellen des Verzeichnisses erhalten. Das Fenstermodul prüft
weiterhin nach dem Abholen der Ereignisse, ob der Durchlauf fortgesetzt
werden kann. Der Aufruf von `GameLoop` und die Pause zwischen zwei
Durchläufen bleiben im Adapter.

Der native Vergleich auf `899ca1ee` prüft 1.943 gemeinsame Bedingungen,
alle 16.777.216 Kombinationen der drei Eingabebytes und 372 Bedingungen
bei der Rückgabeübernahme. Die 19.101 Protokollbytes stimmen mit der
unveränderten Hauptfunktion aus `9140a74b` überein. Das lokale Skript
`.local-build/astra-runtime-9140a74b/reference.py` fand alle 14 Änderungen
an Ablauf, Diagnose, Kommandozeile und Rückgabewert.

Bei der Abnahme prüft [main_probe.py](../playtest/main_probe.py)
die echten Spielobjekte mit einem privaten Profil. Hilfe hat Vorrang
vor der Profilprüfung. Ein fehlendes Argument wird schon beim Einlesen
erkannt. Das Programm akzeptiert vollständige Wurzelverzeichnisse und
meldet fehlende. Ungültige Skalierung und Anzeige lösen nach dem
Verzeichniswechsel und dem begonnenen Plattformstart jeweils eine
Fehlermeldung samt privatem Bericht aus. Der [Beobachter](../playtest/main_probe.cpp)
prüft das ursprüngliche Arbeitsverzeichnis nach jedem Aufruf und
erfasst im Rust-Spiel den erreichten Abschaltpfad. Weitere Fehler
wie eine gescheiterte Verzeichniswiederherstellung werden mit
kontrollierten Dienstaufrufen im Komponententest erzeugt.

Auftrag `20261216T051716.538982Z` bestand in 105,3 s mit 405 C++-,
409 Rust-, acht Format- und acht Sanitizer-Tests. Dazu kommen
1.134 Cargo-Tests, zwei separate Fixturetests und 187 Helfertests.
Der [Spielvergleich](../playtest/README.md#hauptprogramm) prüft
die äußere Schleife bis zum regulären Ende.


## Bildschirmwechsel

`ja2_platform_screen` entscheidet über den Bildschirm vor und nach
dem Aufruf des Bildschirmhandlers in `GameLoop`. Die [Rust-Funktionen](../ja2-core/src/platform/screen.rs)
erhalten Nummern und Flags als Werte. Der [Adapter](src/screen.rs)
ordnet die sechs Abfragen den Entscheidungen zu. Die Kennungen und die
vier Byte der Rückgabe prüft auch der [native Aufrufer](../../patches/rust-platform-screen-b465.patch).

Der erste Schritt berücksichtigt einen globalen Fehler, eine Meldung
und zuletzt den Chat. Beide Dialoge unterdrücken beim Wechsel das
Zurücksetzen der Hilfe. Nur die Meldung behält den Umgebungston.
Beim Sprung aus der Karte zu einem dieser Dialoge bleibt die Karte
offen. Beim Verlassen des Laptops wird auch vor einem Dialog der
Laptop geschlossen.

Die Entscheidung über das Verlassen verwendet den aktuellen Bildschirm.
Die erste Benachrichtigung vergleicht dagegen den Bildschirm vom
Bildbeginn mit dem Ziel nach dem Rückruf. Für die zweite Benachrichtigung
zählt die Rückgabe des Handlers im Verhältnis zum dann aktiven Bildschirm.
Erst danach wird der Vorgänger gespeichert. Beim Wechsel zur Karte
stoppt ein laufender Regenklang. Der Aufrufer liest die Tonkennungen
nach dem Zurücksetzen der Hilfe und nach dem möglichen Regenstopp
erneut. Die Aufrufe, Ausnahmen und globalen Zustände bleiben in C++.

Auf `29427c5a` umfassen 14.130 gemeinsame Prüfungen unter anderem
3.520 Kombinationen mit und ohne anschließenden Wechsel, sechs direkte
Wechsel und Rückrufe, die Ziele oder Töne verändern oder abbrechen.
Hinzu kommen 68.084 ABI-Prüfungen und 294 Prüfungen der Rückgabeübernahme.
Das lokale Skript `.local-build/astra-loop-899ca1ee/reference.py`
verglich auch die ursprünglichen Abschnitte aus `899ca1ee`. Alle
315.210 Protokollbytes stimmen überein. Alle 16 Gegenproben fielen auf,
zwei davon erst beim Vergleich der Protokollbytes.

Abnahme `20261216T052834.083024Z` in 144,3 s mit 406 C++-, 412 Rust-,
acht Format- und elf Sanitizer-Tests. Dazu 1.144 Cargo-Tests, zwei
separate Fixturetests und 188 Helfertests. Der [Spielvergleich](../playtest/README.md#bildschirmwechsel)
erfasst die Entscheidungen im Postfach und in A9.


## Ein- und Ausblenden

In `Fade Screen.cpp` entscheidet der [Rust-Kern](../ja2-core/src/platform/fade.rs)
über die beiden realen Überblendungen beim Spielstart und beim Laden.
Die [sechs Wertfunktionen](src/fade.rs) übernehmen Auftrag, Rückruf,
Anfangswerte, Wartezeit, Fortschritt und die Zahl der Schattierungen.
Der [Aufrufer](../../patches/rust-platform-fade-b465.patch) verwaltet die
globalen Felder, die Uhr, die Bildflächen und alle Funktionszeiger.
Die übrigen alten Varianten von `BeginFade` behalten ihren C++-Startcode.

Der erste Bildaufruf setzt die Zeitbasis. Bei genau fünf vergangenen
Einheiten wird noch gewartet. Die Differenz ist vorzeichenlos mit
32 Bit und übersteht einen Uhrumlauf. Die Zeitbasis bleibt bei den
folgenden Schritten stehen. Beim Fortschritt wird zuerst der
16-Bit-Zähler erhöht, dann mit der Grenze verglichen. Die Einblendung
restauriert neunmal das gesicherte Bild und schattiert es achtmal,
siebenmal, bis hin zu keinem Durchlauf. Die Ausblendung schattiert
elfmal und füllt das letzte Bild schwarz.

Das Ende der Anforderung wird erst nach Rückkehr aus `BeginFade`
markiert. Bei der späteren Benachrichtigung wird die Markierung vor
dem Aufruf gelöscht, der Funktionszeiger aber erst danach. Das gilt
auch, wenn der Rückruf einen neuen Zeiger installiert hat. Ohne
Funktionszeiger meldet eine fällige Einblendung Erfolg, eine fällige
Ausblendung meldet keinen ausgeführten Rückruf.

Der native Vergleich übersetzt die echte Datei mit kontrollierten
externen Diensten. Die 8 × 6 Pixel der Testflächen haben zwei weitere
Wörter pro Zeile. Die simulierte Schattierung halbiert die Wortwerte.
Geprüft sind auch veränderte Daten während der Übergabe, verschachtelte
oder abbrechende Rückrufe, der Überlauf des Zählers, unterdrückte
Doppelbilder und die Grenzen der Schattenschleife nach jedem Aufruf.
Auf `9ffc9644` stimmen bei 3.556 gemeinsamen Prüfungen 58.580 Bytes mit
dem vorherigen C++-Baum `29427c5a` überein. 473.600 ABI-Prüfungen
und 199 Prüfungen mit elf gezielten Änderungen an Rust-Rückgaben
bestanden. Das lokale Skript `.local-build/astra-fade-29427c5a/reference.py`
erkannte alle 18 Veränderungen der Referenz.

Abnahme `20261216T054330.777802Z` in 115,2 s mit 407 C++-, 415 Rust-,
acht Format- und 14 Sanitizer-Tests, 1.151 Cargo-Tests, zwei separaten
Fixturetests und 190 Helfertests. Der [Spielvergleich](../playtest/README.md#ein--und-ausblenden)
prüft echte Abschlussbilder.

## Auswahl der Ladebilder

Der [Rust-Kern](../ja2-core/src/platform/loading.rs) trifft für
`GetLoadScreenID` und `DisplayLoadScreenWithID` die Entscheidungen
über Bildkennung, Quelle, XML-Feld und nächste Datei. Die
[vier Exporte](src/loading.rs) tauschen Zahlen und maximal zehn
Suffixbytes aus. Der [Adapter](../../patches/rust-platform-loading-b465.patch)
besitzt die Zeichenketten, liest das Gelände, fragt den Spielstart
ab und bedient Zufallsgenerator, Lua, XML-Tabelle und Dateisystem.
Die Weltkoordinaten entscheiden über den XML-Eintrag. Der
Lua-Aufruf verwendet die zuvor angeforderten Koordinaten.

Bei externen Bildern folgt auf einen positiven Starttest ein zweiter
Aufruf. Die alternative Nachtkennung liest wie bisher `szNight`.
Bei 640 × 480 beginnt die Suche ohne Auflösungssuffix. Sie prüft
später erneut das PNG ohne Suffix. Die letzte STI-Datei wird erst
bei der Ausgabe auf Existenz geprüft. JA2UB behält den C++-Pfad.

Auf Baum `878c7c18` stimmen bei 79.913 gemeinsamen Prüfungen
697.887 Bytes mit dem unveränderten C++-Baum `9ffc9644` überein.
Die Matrix umfasst alle 256 Sektoren, vier Ebenen, weitere Tiefen,
alle Gelände- und Kennungsbytes sowie jede Trefferposition bei
26 Auflösungskennungen. 16.918.813 ABI-Prüfungen und 150 Prüfungen
mit vier gezielt geänderten Rückgaben belegen die Schnittstelle.
`.local-build/astra-loading-9ffc9644/reference.py` erkannte alle
21 Änderungen am Original. Die Reihenfolge der beiden Operanden
bei der Division von Breite und Höhe ist im Prüfprotokoll normiert.

Abnahme `20261216T061233.243214Z` in 132,7 s mit 408 C++-, 418 Rust-,
acht Format- und 17 Sanitizer-Tests. Dazu 1.161 bestandene Cargo-Tests,
zwei separate Fixturetests und 195 Helfertests. Der
[Spielvergleich](../playtest/README.md#auswahl-der-ladebilder)
prüft sowohl externe als auch feste Bilder.

## Ausgabe der Ladebilder

Der [Rust-Kern](../ja2-core/src/platform/loading.rs) legt die Reihenfolge
von Dateiprüfung, Anlegen, Zeichnen, Freigabe und Bildaktualisierung
fest. Bei einem beschädigten Spielstand wählt er unmittelbar die
Reparaturmeldung, bei fehlender Datei oder fehlgeschlagener
Flächenerstellung die bisherige Fehlermeldung. Nach einem gescheiterten
Kopierversuch wird die Freigabe weiterhin aufgerufen. Ihr Ergebnis
ändert den Abschluss nicht. Die [C++-Brücke](../../patches/rust-platform-render-b465.patch)
verwaltet die Ressourcen, die eigentlichen Aufrufe und die globalen
Felder. Die [drei Exporte](src/loading.rs) nehmen ausschließlich Werte an.

Das Seitenverhältnis und die Breitenberechnung verwenden `f32`.
Die Zentrierung teilt auch negative ungerade Differenzen gegen null.
Die rechte Kante ergibt sich aus der Bildschirmbreite abzüglich der
linken Kante. Die Simulation prüft alle drei Modi, identische
Seitenverhältnisse und den Fall eines breiteren Bildes in Modus 2.
Die Herkunft der Werte begrenzt die Bildschirmmaße auf 32.768 und
die positiven Bildmaße auf 65.535. Die direkt aufrufbare ABI liefert
bei Höhe null das Verhältnis null und bei ungültiger Geometrie ein
leeres Zielrechteck. Für andere Rundungsarten als `FE_TONEAREST`
und für JA2UB bleibt der alte C++-Ausgabepfad erhalten.

Die erweiterte Prüfung auf `366e2af7` vergleicht 972.236 Bytes mit
dem C++-Baum `878c7c18`. Die bisherigen 697.887 Bytes blieben als
Präfix erhalten. 109.466 gemeinsame Prüfungen, 17.463.388 ABI-Prüfungen
und 442 Prüfungen der aufrufenden Funktionen bestanden. Der Test
ändert auch die Rückgaben der drei neuen Exporte und prüft den
C++-Rückfall bei drei anderen Rundungsarten. Alle 16 Änderungen
an der Referenz wurden in
`.local-build/astra-render-878c7c18/reference.py` erkannt.

Die Abnahme `20261216T062355.603619Z` dauerte 154,6 s mit 408 C++-,
418 Rust-, acht Format- und 17 Sanitizer-Tests. Dazu 1.170 bestandene
Cargo-Tests, zwei separate Fixturetests und 198 Helfertests. Der
[Spielvergleich](../playtest/README.md#ausgabe-der-ladebilder)
prüft die Ausgabe jedes Bildes vor weiteren Überlagerungen.


## Fortschrittsbalken

Der [Rust-Kern](../ja2-core/src/platform/progress.rs) berechnet die
Rechtecke beim Laden, die Prozentbereiche, Textabstände und Titellage,
die letzte Prozentangabe und die rechte Füllkante. Die
[sieben Exporte](src/progress.rs) nehmen ausschließlich Werte an.
Die [C++-Brücke](../../patches/rust-platform-progress-b465.patch)
verwaltet die Balken und Texte, liest die Uhr und zeichnet.
Die Prozentgrenzen verwenden den auf `f64` erweiterten Wert von
`0.01f`. Die Füllung rechnet anschließend mit `0.01` in doppelter
Genauigkeit. Auch bei umgekehrten Grenzen gilt die ursprüngliche
Reihenfolge der Abfragen. Rust prüft die Darstellbarkeit vor den
Ganzzahlumwandlungen. Bei nicht unterstützter Geometrie oder
abweichendem Rundungsmodus bleibt dafür der alte C++-Weg erhalten.

Die Musikabfrage vergleicht die aktuelle Uhr strikt mit der um
200 erhöhten letzten Zeit einschließlich des 32-Bit-Überlaufs.
Die Wartezeit beim Entfernen hängt von Option, Dauer und aktiver
Hinweisnummer ab. Die Auswahl eines Hinweises bleibt unverändert.
Für eine leere Kandidatenliste liefert das Original keinen verlässlichen
Vergleichswert. Die Prüfung verwendet einen zulässigen Eintrag.

Auf `14f795f7` liefern die echten Funktionen mit kontrollierten Diensten
dieselben 37.178 Bytes wie auf `366e2af7`. 221 gemeinsame Prüfungen,
753.908 ABI-Prüfungen und 210 Prüfungen der aufrufenden Funktionen
bestanden. Der Test verändert jede der sieben Rückgaben und prüft
den Rückfall bei `FE_DOWNWARD`. Alle 21 Änderungen an der Referenz
in `.local-build/astra-progress-366e2af7/reference.py` wurden erkannt.
Eine davon ersetzt den Zeitvergleich durch eine Differenz. Der Fall
direkt vor dem Überlauf unterscheidet beide Rechnungen.

Die Abnahme `20261216T064502.139783Z` dauerte 123,7 s mit 409 C++-,
421 Rust-, acht Format- und 20 Sanitizer-Tests. Dazu 1.178 bestandene
Cargo-Tests, zwei separate Fixturetests und 204 Helfertests. Der
[Spielvergleich](../playtest/README.md#fortschrittsbalken)
erfasst die gefüllten Pixel vor dem nächsten Bild.


## Darstellung der Fortschrittsbalken

Der [Rust-Kern](../ja2-core/src/platform/panel.rs) bestimmt die drei
Farben des Hintergrunds, die Zeichenreihenfolge und die Koordinaten
der Flächen. Nach jedem ausgeführten Schritt erhält er über die
[Wertschnittstelle](src/panel.rs) die aktuellen Parameter. Die
[C++-Seite](../../patches/rust-platform-panel-b465.patch) besitzt
Balken, Titel und Bildspeicher, liest die Schriftmaße und führt
Zeichenaufrufe, Freigaben und die Bildaktualisierung aus. Für die
Farbaufhellung um den Faktor 1,33 und Abdunklung mit 0,75 bleibt
bei anderen Rundungsarten als `FE_TONEAREST` die bisherige Rechnung.
Die Auswahl eines Hinweises und seine Übernahme ins Logbuch bleiben
in C++. Die neue Entscheidung betrifft den Zeitpunkt der Textausgabe
und ihre Lage unter Berücksichtigung der 16-Bit-Konvertierung.

Die Prüfung auf `e1106621` erweitert die bisherigen 37.178 Bytes auf
318.458 Bytes. Beide C++-Stände `366e2af7` und `14f795f7` stimmen
mit dem Ergebnis überein. Drei Geometrien mit je 128 Kombinationen
prüfen Hintergrund, Titel, Meldung, Wiederherstellung, Hinweis und
Rahmen. Alle 20 Gegenproben in
`.local-build/astra-panel-14f795f7/reference.py` wurden erkannt.
4.456 gemeinsame Prüfungen, 952.820 ABI-Prüfungen und 272 Prüfungen
der aufrufenden Funktionen bestanden. Geänderte Farbwerte, versetzte
Flächen, eine vertauschte Reihenfolge und der vorzeitige Abbruch
wirkten sich wie erwartet auf die echten Aufrufer aus.

Die Komponentenabnahme `20261216T070134.824874Z` dauerte 157,3 s.
409 C++-, 421 Rust-, acht Format- und 20 Sanitizer-Tests bestanden.
Cargo meldete 1.182 Erfolge und zwei separate Fixturetests. Die
214 Helfertests umfassen die Prüfung des [privaten XML-Profils](../playtest/README.md#ladehinweise-aus-einem-privaten-profil).

## Hauptmenü

Der [Rust-Kern](../ja2-core/src/platform/menu.rs) steuert mit
[fünf Wertaufrufen](src/menu.rs) die Bildfolge, die Tasten, die
Mausereignisse, die Auswahl und die Reihenfolge der Dienste beim
Spielstart. Die [Aufrufer](../../patches/rust-platform-menu-b465.patch)
behalten Uhr, Grafik, Ton, Eingabewarteschlange und Dienstaufrufe.
Die Zeitgrenze ist die um vier Sekunden erhöhte Startzeit mit
32-Bit-Umlauf. Nach jedem Dienst liest der Adapter die benötigten
Flags neu. Er prüft beispielsweise Alt zum Laden erst nach einer
gegebenenfalls nötigen Rückkehr zum lokalen Spielverzeichnis.

Das Menü behandelt nur losgelassene Tasten. Die Null bezeichnet bei
der unmittelbaren Verarbeitung den Spielstart und danach den Leerlauf.
Bei kombinierten Mausereignissen wird das Loslassen vor dem Drücken
ausgeführt. Die Demo und der Einzelspieler sperren weiterhin die
Mehrspieler-Schaltfläche. Die vorher im Buildverzeichnis erzeugte
Kopie von `MainMenuScreen.cpp` entfällt. CMake setzt das Makro direkt
an der Originaldatei. `guard.py` vergleicht den Initialisierungsblock
nach der Vorverarbeitung für die drei Varianten.

Die Prüfung auf `160a3329` ergab 32.787 gemeinsame Prüfungen, 139.225
ABI-Prüfungen und 43 Prüfungen der Rust-Rückgaben am Aufrufer.
`reference.py` verwendet dazu die bisherigen Funktionskörper aus
`e1106621` und erkennt 28 gezielte Änderungen. Alle drei Varianten
liefern 592.412 Bytes mit SHA-256
`d1b1812eaa203ab823fb486f3eac64c308c19681f395b47e04ba215cf186ebed`.
Die echten [Spieleingaben](../playtest/README.md#eingaben-im-hauptmenü)
decken den Start und das Laden ab. Mehrspieler und die Erweiterung
sind keine geprüften Spielwege.

Die Komponentenabnahme `20261216T072549.284073Z` dauerte 138,1 s.
410 C++-, 424 Rust-, acht Format- und 23 Sanitizer-Tests bestanden.
Hinzu kommen 1.192 bestandene Cargo-Tests, zwei separate Fixturetests
und 219 Helfertests. Der Release-Bau mit Menüprobe dauerte 14,9 s.
Die Skripte und der Berichtsindex stehen lokal in
`.local-build/astra-menu-e1106621/`.

## Menüschaltflächen

Der [Rust-Kern](../ja2-core/src/platform/widgets.rs) bestimmt mit
[vier Wertaufrufen](src/widgets.rs), wann Mausmaske und Schaltflächen
angelegt oder entfernt werden, welche Bildnummern sie verwenden und
wo die sechs Schaltflächen und Hintergrundrechtecke liegen. Bei der
Skalierung läuft das Produkt vor der Division wie bisher in 32 Bit um.
Der vertikale Abstand bleibt unskaliert. Die [Aufrufer](../../patches/rust-platform-widgets-b465.patch)
behalten Bilder, Mausbereiche, Zustandsflags und Dienstaufrufe.
Die Fehlerfolge bei teilweise fehlgeschlagenem Aufbau bleibt erhalten.

Auf `bc9161b2` bestanden 2.241 gemeinsame Prüfungen, 288.644 ABI-Prüfungen
und 855 Prüfungen am Aufrufer mit gezielten Änderungen an Rust-Rückgaben.
Die bisherigen C++-Funktionskörper aus `160a3329` und beide neuen Varianten
erzeugen 167.196 identische Bytes mit SHA-256
`2d0195fc0256ba393641a40bc63c8e1f242e2a3add60d68cd5ed34b50b792751`.
Die Gegenprobe erkannte 26 Änderungen. Die isolierten Fälle enthalten
auch die Demo und die abweichenden Y-Koordinaten bei `TESTFOREIGNFONTS`.
Die vollständige Übersetzungseinheit bestand den Syntaxlauf im Standard
und mit `JA113DEMO`. Mit `TESTFOREIGNFONTS` meldete Clang 23 schon
im bisherigen Zeichencode 21 Fehler bei Zeichenketten. Für diesen
Sonderbau liegt daher kein vollständiger Nachweis vor.

Die Komponentenabnahme `20261216T074459.629307Z` dauerte 125,4 s.
411 C++-, 427 Rust-, acht Format- und 26 Sanitizer-Tests bestanden.
Cargo meldete 1.198 Erfolge und zwei separat geprüfte Fixtures.
Hinzu kommen 224 Helfertests. Der Release-Bau mit Menüprobe dauerte
15,4 s. Die [Layoutprobe](../playtest/README.md#verschobene-menüschaltflächen)
ergänzt die Standardläufe. `.local-build/astra-widget-160a3329/`
enthält den Berichtsindex `auftraege.json`, `reference.py` und `syntax.py`.

## Startphasen und Intro

Der [Rust-Kern](../ja2-core/src/platform/intro.rs) bestimmt mit
[vier Wertaufrufen](src/intro.rs) den nächsten Initialisierungsschritt,
die Aktionen eines Intro-Bildes, die Übergänge des Videoplayers und
die Verarbeitung von Eingaben. Die [Aufrufer](../../patches/rust-platform-intro-b465.patch)
behalten die Dienste, das Zeichnen des Starttexts, die Lua-Auswahl
und die Videowiedergabe. Die Phase wechselt vor dem Aufruf der
Initialisierung und nach dem Aufruf des Hauptmenüs. Nach dem Eintritt
löscht der Aufrufer beide Statusflags, auch wenn Lua gerade den Ausstieg
angefordert hat. Ein fehlgeschlagener Videostart löst keine zusätzliche
Gültigkeitsprüfung aus.

Die bisherigen Funktionskörper aus `bc9161b2` und beide neuen Varianten
auf `963fe28a` lieferten bei 6.999 Prüfungen dieselben 30.041 Bytes mit
SHA-256 `a6c2a84f89befe9746bb3362c4ce0d6f86ab5a3e1090dd5c0f7c9354241e026d`.
Der Vergleich beobachtet auch die Phase während der Dienste, Änderungen
durch Musik und Bildabschluss, die Eingabereihenfolge und die erst nach
der Warteschlange abgefragten Maustasten. 31 gezielte Änderungen fielen
auf. Die isolierte Variante mit `JA2TESTVERSION` ergab 7.019 Prüfungen
und 30.096 identische Bytes. Dazu kommen 853.249 ABI-Prüfungen und 205
Prüfungen mit gezielt geänderten Rückgaben aller vier Exporte.

Die Komponentenabnahme `20261216T080828.811080Z` dauerte 114,8 s.
412 C++-, 430 Rust-, acht Format- und 29 Sanitizer-Tests bestanden.
Cargo meldete 1.206 bestandene Tests und zwei separat geprüfte Fixtures.
227 Helfertests bestanden. Der Release-Bau mit Menüprobe dauerte 14,6 s.
[Spielprüfung und Grenzen](../playtest/README.md#start-mit-und-ohne-intro)
ergänzen den Vergleich. Die lokalen Nachweise und `reference.py` liegen
unter `.local-build/astra-intro-bc9161b2/`.

## Startbilder

Der [Rust-Kern](../ja2-core/src/platform/splash.rs) entscheidet über
[die beiden Startbildfolgen](src/splash.rs). Im englischen Profil wird
die Fläche gelöscht. Die anderen Sprachen laden das lokalisierte Bild.
Die Testvariante zeigt davor eine Benachrichtigung mit 900 zusätzlichen
Aktualisierungen. Beim Logo bestimmt Rust die Reihenfolge der beiden
Dateiversuche und berechnet die Koordinaten aus der nach dem Laden
gültigen Bildschirmgröße. Auch kleine Fenster mit ungerader Differenz
runden zur Null. Die [Aufrufer](../../patches/rust-platform-splash-b465.patch)
behalten Dateinamen, Grafikspeicher, Besitz, Fehlermeldungen und Uhr.

Auf `849a345b` stimmen 33.035 Prüfbytes einschließlich der Dienstfolge
mit dem bisherigen C++-Stand `963fe28a` überein. SHA-256 ist
`f6af7cf9a3129801589eb74619f58afe09fafdc0c3f402a28e3ab0732c3d3dfb`.
3.098 gemeinsame Prüfungen, 1.067.153 ABI-Prüfungen und 1.004 Prüfungen
am Aufrufer bestanden. Änderungen der Wartefolge und der Position im
echten Rust-Ergebnis änderten die protokollierten Dienste. Die direkte
Gegenprobe erkannte 23 Änderungen. Sie enthält simulierte Ladefehler,
Ausnahmen, die Ersatzgrafik und Debug-Meldungen. Die Tests vergleichen
die Meldungstexte. Quelldatei und Zeile in Diagnosen können sich durch
das Verschieben der Funktionskörper ändern.

Die Abnahme `20261216T081842.853638Z` dauerte 99,6 s. 413 C++-,
433 Rust-, acht Format- und 32 Sanitizer-Tests bestanden. Hinzu kommen
1.209 Cargo-Tests, zwei separat geprüfte Fixtures und 233 Helfertests.
Der Release-Bau mit Menüprobe dauerte 16,0 s. Die [Spielprobe](../playtest/README.md#startbilder-im-bildspeicher)
prüft das englische Profil. Der lokale Index liegt in
`.local-build/astra-splash-963fe28a/auftraege.json`.


## Videoplayer

Der [Rust-Kern](../ja2-core/src/platform/player.rs) legt die Reihenfolge
der Dienste fest, wertet Format und Belegung aus und entscheidet über
den nächsten Öffnungsversuch. [Drei Exporte](src/player.rs) übernehmen
nur Statuswerte. Der [Adapter](../../patches/rust-platform-player-b465.patch)
behält die Zeichenketten, den VFS-Vergleich, die Handles der Decoder und
die Ausnahmen. Ohne Endung versucht der Player zuerst Bink und danach
bei Bedarf SMK. Eine ausdrücklich angegebene Endung schließt den Versuch
mit dem jeweils anderen Decoder aus.

Auf `a3bce644` ergaben die bisherige Klasse aus `849a345b` und beide neuen
Varianten 24.643 identische Bytes mit SHA-256
`4b86c38ec8edfb6f595f24e4888e6201e7e6a2780cd7a41bb89010544210f20d`.
Die 453 gemeinsamen Prüfungen verwenden simulierte Dienste und einen
ASCII-Vergleich. Sie enthalten unter anderem leere und lange Namen,
eingebettete Nullbytes, unbekannte Endungen und Fehler der Dienste.
24 Änderungen am bisherigen Ablauf wurden erkannt. 939.009 ABI-Prüfungen
und 193 Prüfungen mit gezielt veränderten Rückgaben bestanden. Datei
und Zeile in Diagnosen können sich durch die Auslagerung ändern.

Die Abnahme `20261216T083225.341673Z` dauerte 106,6 s. 414 C++-,
436 Rust-, acht Format- und 35 Sanitizer-Tests bestanden. Cargo meldete
1.217 bestandene Tests und zwei separat geprüfte Fixtures. Dazu kommen
235 Helfertests. Der Release-Bau mit Menüprobe dauerte 15,4 s.
[Spielprüfung und Grenzen](../playtest/README.md#videodienste) ergänzen
den Vergleich. Der lokale Index liegt in
`.local-build/astra-player-849a345b/auftraege.json`.


## SMK-Tonspuren

Der [Rust-Kern](../ja2-core/src/platform/smkaudio.rs) steuert Abfrage,
Aktivierung, Sammlung und Wiedergabe der sieben möglichen Tonspuren.
Die [Wertübergabe](src/smkaudio.rs) besteht aus einem Schritt und dem
44-Byte-WAV-Kopf. Der [Adapter](../../patches/rust-platform-smkaudio-b465.patch)
behält libsmacker, die PCM-Zeiger, die Vektoren und den Sounddienst.
Der Decoder erhält die vollständige Maske. Nur ihre sieben unteren
Bits wählen Spuren aus. Nach einem Decoderfehler endet die Schleife
mit einer Warnung und bereits gesammelte Daten bleiben verwendbar.

Die Größenabfrage überträgt die vollen 64 Bit. Die PCM-Länge im Kopf
und die Größe beim Abspielen werden wie bisher auf 32 Bit gekürzt.
Bei der Blockgröße wird vor der Multiplikation durch acht geteilt.
Die ABI-Grenzfälle mit mehr als vier GiB sind reine Zahlenproben.
Die Tests legen dafür keine übergroßen Tonpuffer an.

Auf `37639e5e` lieferten die bisherige Implementierung aus `a3bce644`
und beide neuen Varianten 483.634 identische Bytes mit SHA-256
`eeec321009208ff70c46467a49a4f7b1f98cf7f7880534c3e07bace260d592eb`.
Die 1.584 Prüfungen vergleichen alle 256 Masken, simulierte Decoder-
und Soundfehler, Zustände und Aufrufargumente. 25 gezielte Änderungen
fielen auf. 1.884.160 ABI-Prüfungen und 27 Prüfungen am Aufrufer
bestanden. Die Gegenproben unterdrücken die Infoabfrage oder einen
Abspielversuch und verändern ein vom Rust-Kern geliefertes Kopfbyte.

Die Abnahme `20261216T084455.025812Z` dauerte 122,4 s. 415 C++-,
439 Rust-, acht Format- und 38 Sanitizer-Tests bestanden. Hinzu kommen
1.224 Cargo-Tests, zwei separat geprüfte Fixtures und 238 Helfertests.
Der Release-Bau mit Menüprobe dauerte 15,0 s. Die [Spielprobe](../playtest/README.md#tonspuren-im-intro)
vergleicht die beiden Originalspuren bis zur Übergabe an den Sounddienst.
Lokaler Index unter `.local-build/astra-smkaudio-a3bce644/auftraege.json`.

## SMK-Wiedergabe

Der [Rust-Kern](../ja2-core/src/platform/smkplay.rs) entscheidet,
welcher der vier Plätze frei ist, in welcher Reihenfolge Datei, Decoder
und Ton geöffnet werden und wann ein Film endet. Er prüft bei jedem
Durchlauf alle vier Plätze. Beim Schließen hält er jede gestartete
Tonspur vor der Decoderfreigabe an. Weitere Schließversuche auf
demselben leeren Platz bleiben ohne Wirkung. Die [vier Exporte](src/smkplay.rs)
übertragen nur Werte. Die [C++-Anbindung](../../patches/rust-platform-smkplay-b465.patch)
besitzt die Datei- und Tonpuffer, den Decoder und die Zeiger auf die
Videoplätze. Sie ruft Uhr, Bibliothek, Bildausgabe und Sounddienst auf.

Die Uhrdifferenz und der Bildzähler laufen wie in C++ über 32 Bit um.
Auch bei einem kleineren Zielbild geht die Schleife bis zur Gleichheit,
zum Ende oder zum Decoderfehler weiter. Die Umrechnung der Zeit über
die Gleitkommadauer in eine Bildnummer bleibt in C++. Ein außerhalb
von `UINT32` liegendes Ergebnis der Umrechnung ist kein gültiger
Vergleichsfall. Die bisherigen Fehlerdiagnosen können durch das
Auslagern des Funktionskörpers andere Datei- und Zeilenangaben haben.

Auf `2d06ba42` liefern die ursprünglichen Funktionen aus `37639e5e`
und beide Varianten 126.333 identische Bytes mit SHA-256
`9f2d47c9353f55810bb7a95778693dd26d19342dd0b66a661caeee39f070e63b`.
407 Prüfungen decken den Zustandsablauf mit simulierten Diensten ab.
Alle 27 gezielten Änderungen fielen auf. 963.072 ABI-Prüfungen und
276 Prüfungen der Rückgaben am Aufrufer bestanden.

Die Abnahme `20261216T091431.332186Z` dauerte 127,2 s. 416 C++-,
442 Rust-, acht Format- und 41 Sanitizer-Tests bestanden. Hinzu kommen
1.233 Cargo-Tests, zwei separat geprüfte Fixtures und 242 Helfertests.
Der Release-Bau mit Menüprobe dauerte 15,6 s. Die [Spielprobe](../playtest/README.md#beide-startvideos-bis-zum-ende)
umfasst das reguläre Ende und den Abbruch mit Escape.
Lokaler Index unter `.local-build/astra-smkplay-37639e5e/auftraege.json`.


## Bink-Dienst

Der [Rust-Kern](../ja2-core/src/platform/bink.rs) wählt einen der
vier Plätze aus, bewertet das Lesen, legt Startposition und Flags fest
und steuert die Wiedergabe. Er führt den Abstand der 32-Bit-Uhr mit
Umlauf auf einer 64-Bit-Zeitachse fort. Auch das Ende der Anzeigezeit,
mehrere fällige Bilder, Wiederholung, automatisches Schließen und die
Folgen eines späten Tonfehlers sind Teil des Ablaufs.

Die [vier Schnittstellen](src/bink.rs) übertragen nur Werte. Die
[C++-Seite](../../patches/rust-platform-bink-b465.patch) behält die
Videoplätze, Dateinamen, Fehlertexte und den Decoder. Sie bedient
FFmpeg, Tondienst, Uhr und Bildausgabe. Zur Wahl eines freien Platzes
liest sie für Rust die Flags aller vier statisch angelegten Plätze.
Die Referenz beendet die Suche beim ersten freien Platz. Für die
vertikale Zentrierung fragt sie die konstante Decoderhöhe einmal ab.
Die Referenz liest sie bei passender Höhe ein zweites Mal. Beides
ändert bei diesen Diensten weder den Zustand noch die Ausgabe.

Der Originalcode aus `162db972` und beide Varianten von `49fc1780`
ergeben 101.598 gleiche Bytes mit SHA-256
`5599dd8f4b9e131fb90b3de985e5b4df668eefe35a275c2c664086aefebfd071`.
723 Prüfungen mit kontrollierten Diensten, 1.206.590 ABI-Prüfungen
und 26 Prüfungen der Rückgaben im Aufrufer bestanden. Die Matrix
erkannte alle 27 gezielten Änderungen. Hinzu kommen 117 Prüfungen mit
VFS, FFmpeg, SDL und synthetischen AVI-Dateien je Variante im
[Plattformvergleich](../PARITAET.md). Ein Bink-Datenstrom bleibt
ungeprüft.

Die Abnahme `20261216T095224.286363Z` dauerte 137,3 s. 422 C++-,
450 Rust-, acht Format- und 44 Sanitizer-Tests bestanden. Hinzu kommen
1.247 Cargo-Tests, zwei separat geprüfte Fixtures und 246 Helfertests.
Der Release-Bau mit Menüprobe dauerte 16,2 s. Die [Spielprobe](../playtest/README.md#bink-dienst-mit-avi-testfilmen)
prüft den Dienst vom Öffnen bis zur Freigabe.
Lokaler Index unter `.local-build/astra-bink-162db972/auftraege.json`.
