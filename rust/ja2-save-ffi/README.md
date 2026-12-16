# Spielstände

`P710_RUST_SAVE` schaltet die Regeln für den Ladebildschirm, Dateinamen,
Ladepuffer, gespeicherte E-Mails und Kartenmeldungen um. [Der Kern](../ja2-core/src/save.rs)
kennt weder die Dateidienste noch die lokalisierten Zeichenketten.
[Die ABI](src/lib.rs) übergibt Zahlen und feste, vollständig gelesene
Wertefelder. Die vollständige C++-Struktur bleibt im Spiel.
Das gespeicherte Format ist unverändert.

## Speicherplätze und Kopfprüfung

Der relative Index darf die sichtbare Seite überschreiten. Entscheidend
ist die absolute Nummer von 0 bis 254. Die Namenswahl behandelt die
Schnellspeicherung, die fünf Zeitplätze, die beiden Rundenenden, die
Nummer 248 für das zuletzt gewählte Rundenende und die übrigen
Spielstände getrennt. C++ formatiert mit den vorhandenen Sprachdaten.

Die Beschreibung benötigt innerhalb von 128 nativen Breitzeichen eine
Null, die Versionskennung innerhalb von 16 Bytes. Der Vergleich ignoriert
die Bytes nach der ersten Null und unterscheidet Abweichungen von
Spielstandversion, Programmkennung oder beiden. Fehler beim Öffnen, Lesen
und Validieren behandelt weiterhin der bestehende Bildschirmcode.
Diese Vorprüfung betrifft die Liste gespeicherter Spiele. Der eigentliche
Ladevorgang liest den Kopf separat.

Auf Baum `e2e483ab` bestätigt `python3 -B rust/parity.py save` 8.994
Prüfungen mit synthetischen Spielständen. Die 70.364 Vergleichsbytes
stimmen mit dem ursprünglichen C++ überein. SHA-256
`2d603e9e2df1f0ce7a296caa10e4ad050c8df02cf993e87ac68b62c86a1363f2`.
Für jede von drei zuletzt gewählten Nummern durchläuft der Namensvergleich
alle 256 Eingabewerte. Beim Lesen prüft die Matrix auch die 255 Einträge
der Belegungsliste, den Zustand nach einem verkürzten Kopf und die
Auswertung beider Versionsfelder. 15 zusätzliche Prüfungen umfassen
gezielt geänderte Rückgaben aller vier Rust-Funktionen. Die nummerierte
Schnellspeicherung der Betaversion ist nur über den Kern und die ABI belegt.

`20261215T075622.379445Z` mit `--milestone --save-tests` bestand in
110,6 s mit 154 C++-, 155 Rust-, acht Format- und vier Sanitizer-CTests.
Die 27 unabhängigen Spielstandtests sind darin auf beiden regulären
Seiten enthalten. Cargo meldete 462 bestandene und zwei separate
Fixture-Tests. 108 Prüfungen der Helfer bestanden.
Der [Spielvergleich](../playtest/README.md#spielstandköpfe) dauerte 71,3 s,
die Release-Menüprüfung 13,4 s.

## Ladepuffer und Feldausrichtung

[Der Kern](../ja2-core/src/save/buffer.rs) prüft den Adressbereich, die
Elementzahl einschließlich Nachlauf und das nächste ausgerichtete Feld.
[Die ABI](src/buffer.rs) nutzt nur Zahlen. Die Engine besitzt die Puffer
und verschiebt den Lesezeiger nach den tatsächlich gelesenen Bytes.
Der logische Zähler kann davon abweichen. Fehlen Füllbytes, erreicht
er die berechnete Feldposition. Fehlt das Feld selbst, erreicht er dessen
logisches Ende. Nach einem Fehler bleibt das Fehlerflag gesetzt, auch
wenn eine weitere, kleinere Übertragung erfolgreich ist. Beim Dateileser
zählen dagegen die tatsächlich übertragenen Daten einschließlich
Teilübertragungen.

Die Berechnung erhält den 32-Bit-Umlauf des Zählers auch für nicht
binäre Ausrichtungen. Eine Elementbreite von null und mehr als zehn
Füllbytes für den festen Zwischenpuffer haben im Original bei vollständigen
Daten kein definiertes Ergebnis. Der Rust-Pfad lehnt beide im Speicher
ab. Beim Dateileser bleibt der Zähler bei Breite null unverändert und
größere Abstände werden in begrenzten Blöcken überlesen.

Auf Baum `4bb489fd` stimmen bei 33.463 Prüfungen 138.600 Vergleichsbytes
mit dem C++-Original überein. SHA-256
`3344e3e9cef9aa0073f7cfd81a8642c041c58ecf64d903b79366469429363926`.
Die 18 zusätzlichen Prüfungen umfassen veränderte Rust-Rückgaben und
die gesonderten Grenzfälle ohne definierten C++-Vergleich.
`20261215T080425.013222Z` bestand in 82,0 s mit 155 C++-, 157 Rust-, acht
Format- und sechs Sanitizer-CTests sowie 468 Cargo- und 108 Helferprüfungen.
Zwei gesonderte Fixture-Tests waren im Cargo-Lauf ausgenommen.
Der [Spielvergleich](../playtest/README.md#spielstandköpfe) dauerte 68,5 s,
die Release-Menüprüfung 15,9 s.

## Gespeicherte E-Mails

[Der Leser](../ja2-core/src/save/mail.rs) prüft die Anzahl anhand der
ursprünglichen Gesamtpuffergröße und verlangt eine gerade Betrefflänge
von zwei bis 256 Bytes. Für vollständige Datensätze ab Version 118
dekodiert er alle 15 Nutzfelder des 52-Byte-Blocks einschließlich der
unveränderten Flagbytes. Die sieben Füllbytes gehen in kein Feld ein.
[Die ABI](src/mail.rs) übernimmt nur den eingelesenen Wert.
Bei Bestellbestätigungen ab Version 187 berechnet Rust die Lesegröße und
den Platz für ein weiteres Abschlusszeichen. Das gespeicherte Textfeld
verwendet hier vier Bytes je Zeichen, der Betreff dagegen UTF-16LE.

Für unvollständige Blöcke bleibt die feldweise Verarbeitung erhalten.
Damit stimmen die Leseposition und der Fehlerstatus auch bei allen 52
Abbruchstellen. Ältere Stände vor Version 118 verwenden weiterhin den
bisherigen Feldpfad und wurden hier nicht mit vollständigen Spielständen
geprüft. Speicherbesitz, Listen, Textumwandlung und Schreibformat bleiben
außerhalb dieses Schritts.

Auf Baum `2263ab5e` bestätigen 364 Prüfungen 2.220 gleiche Vergleichsbytes
mit der ursprünglichen C++-Implementierung. SHA-256
`42cc0a85b0922b2e74831a6f4138423060b062fde21b36860a6f962714deae48`.
Für die 74 synthetischen Eingaben waren 72 Betreffprüfungen, 17 vollständige
Datensätze und sieben Prüfungen von Bestelltexten erforderlich.
21 zusätzliche Prüfungen umfassen gezielt veränderte ABI-Rückgaben.

`20261215T081258.068631Z` bestand nach Korrektur der erwarteten direkten
Verweise auf die Pufferprüfung in 28,1 s mit 156 C++-, 159 Rust-, acht
Format- und acht Sanitizer-CTests, 472 Cargo- und 108 Helferprüfungen.
Zwei gesonderte Fixture-Tests waren im Cargo-Lauf ausgenommen.
Der [Spielvergleich](../playtest/README.md#spielstandköpfe) dauerte 67,9 s,
die Release-Menüprüfung 13,4 s.

## Kartenmeldungen

[Der Kern](../ja2-core/src/save/messages.rs) unterscheidet leere Plätze
und gerade Textlängen bis 1.024 Bytes. Nach dem Text liest er aus dem
28-Byte-Block Schrift, Zeitpunkt, Flags, Farbe und Zeilenbeginn.
Beim Speichern erzeugt er aus denselben fünf Feldern den vollständigen
Block. Die [Wertschnittstelle](src/messages.rs) übergibt die Daten ohne
Zeiger. C++ behält die Zeichenketten, den Kopf, die Längenfelder und
die Dateioperationen.

Die Liste hat 256 Speicherplätze. Wenn das Ende den Anfang einholt,
rückt auch der Anfang weiter. Damit bleiben höchstens 255 Einträge
sichtbar. Beim Laden wird die letzte Bildschirmseite neu bestimmt.
Beim Scrollen bleibt eine Bewegung um null Zeilen ohne Wirkung, während
der Sprung ans Ende die Anzeige auch auf der letzten Seite aktualisiert.

Auf Baum `93abc75a` stimmen bei 203.602 Prüfungen alle 410.960
Vergleichsbytes mit dem ursprünglichen C++ überein. SHA-256
`b869f834fe34d8da4cbe3033df42289f077e97b7980cbf208d281bee2cac35f3`.
Die Matrix deckt alle 65.536 Indexpaare, 770 Einfügungen, sechs und neun
sichtbare Zeilen, mehrere Umläufe, unterschiedliche Füllbytes und alle
28 Abbruchstellen im Metadatenblock ab. 30 weitere Prüfungen bestätigen
unter anderem die Übernahme veränderter ABI-Antworten. Die variierte
Zeilenzahl prüft nur die Listennavigation. Andere Spielsprachen sind offen.

`20261215T081901.252161Z` bestand in 72,0 s mit 157 C++-, 161 Rust-, acht
Format- und zehn Sanitizer-CTests, 479 Cargo- und 108 Helferprüfungen.
Zwei gesonderte Fixture-Tests waren im Cargo-Lauf ausgenommen.
Der [Spielvergleich](../playtest/README.md#spielstandköpfe) dauerte 72,3 s,
die Release-Menüprüfung 15,0 s.

## Gespeicherte Meldungsbytes

Mit Freigabe vom 15. Dezember 2026 initialisiert C++ den Zeitstempel
einer neu angelegten Kartenmeldung mit null. Beim Schreiben sind die
zwölf Füllbytes an Position 12 bis 23 und das letzte Byte an Position
27 null. Das letzte Byte ist jetzt ein benanntes Feld. Die Größe von
28 Bytes und alle Feldpositionen werden beim Übersetzen geprüft.
Ein geladener Zeitstempel bleibt erhalten. Der Leser akzeptiert weiterhin
beliebige Füllbytes. Die taktische Uhr bleibt unverändert.

Der gemeinsame Schreiber auf Baum `dacc774c` besteht in beiden Varianten
57.640 Prüfungen. `save.message_written` liest drei alte Füllmuster mit
hohen Zeitstempeln, fügt eine neue Meldung ein, lädt die gemischte Liste
erneut und belegt nach dem Umlauf zwei alte Plätze neu. Der vollständige
Strom aus neun Speichervorgängen hat 57.575 Bytes mit SHA-256
`ff0d0442e09982692d3c9adebbdf8c0dc7739213ac535d96cd7060e81a62136a`.
Vier isolierte Gegenproben verändern den neuen oder den geladenen
Zeitstempel, ein mittleres Füllwort oder das Abschlussbyte. Alle vier
scheitern am erwarteten Bytevergleich. Die früher unbestimmten Werte
dienen nicht als Referenz.

Ein zweiter Leser zählte in jeder Ausgabe 24 erhaltene und 1.008 neue
Zeitstempel. Die Abnahme `20261215T220147.371376Z` dauerte 102,1 s.
Bestanden sind 289 C++-, 309 Rust-, acht Format- und 43 Sanitizer-CTests,
916 Cargo- und 143 Helferprüfungen. Zwei Cargo-Fixtures blieben separat.
Der [Postfachlauf](../playtest/README.md#spielstandköpfe) dauerte 89,0 s,
A9 mit wechselseitigem Laden 75,0 s und das Release-Menü 9,8 s.
Aufträge und Berichte stehen lokal in
`.local-build/astra-mapfix-54656348/auftraege.json`.

### Rust-Schreiber

Auf Baum `19f41aed` übernimmt `ja2_save_message_encode` alle 1.032
Metadatenblöcke der neun Schreibvorgänge. Der C++-Referenzpfad ist
nach dem Präprozessor bytegleich zu `dacc774c`. Der Rust-Pfad und
die Referenz liefern denselben vollständigen Strom wie oben.
`save.written_dispatch` prüft in 193 Schritten drei Eingabedatensätze,
die echten Antworten und den Wechsel zwischen gezielt ersetzten und
unveränderten Rückgaben. Alle 28 Bytes pro Zeile ändern sich in der
Gegenprobe. Kopf, Text und leere Plätze bleiben dabei gleich.

Die Abnahme `20261215T221011.630710Z` dauerte 164,2 s.
289 C++-, 310 Rust-, acht Format- und 44 Sanitizer-CTests bestanden,
dazu 922 Cargo- und 144 Helferprüfungen. Zwei Cargo-Fixtures blieben
separat. Die [Spielprobe](../playtest/README.md#spielstandköpfe) dauerte
85,3 s mit Postfach und 75,3 s in A9. Das Release-Menü bestand in 16,7 s.
Die lokale Zuordnung der Aufträge steht in
`.local-build/astra-mapwrite-dacc774c/auftraege.json`.

## Meldungswege

[Die Regeln](../ja2-core/src/message_route.rs) für Bildschirm, Taktik
und Karte entscheiden, welche Meldungen vor oder nach der Formatierung
entfallen, welche Farbe gilt und welche Sonderausgabe folgt. Der
[Adapter](src/route.rs) übergibt nur Werte. Formatierung, Ton, Listen und
Anzeige bleiben im Spiel. So unterdrückt der Taktikfilter keinen Eintrag
auf der Karte. Eine Testmeldung im normalen Kartenpfad wird zunächst
formatiert und dann verworfen.

Auf Baum `94f3dbfa` liefern die ursprünglichen C++-Einstiege und die
umgestellte Variante bei 10.273 Prüfungen 124.152 identische Bytes
mit SHA-256 `9fffa0d88a1dcd3a675e5adb5de98ad564b88fb63efc66f6bed3ad8c34c7364b`.
82 weitere Prüfungen belegen die Übernahme der Rust-Rückgaben.
Der native Vergleich gilt für die reguläre Konfiguration. Die übrigen
Kombinationen der Debug-, Beta- und Testschalter decken Modultests ab.

Die Abnahme `20261215T200022.431803Z` dauerte 104,0 s. Bestanden sind
277 C++-, 295 Rust-, acht Format- und 38 C++-Sanitizer-CTests, je 27
Spielstandtests, 857 Cargo- und 136 Helferprüfungen. Zwei weitere
Fixture-Tests sind separat. [Die Spielprobe](../playtest/README.md#meldungswege)
vergleicht die beiden Filterstellungen am selben Dialogkanal.

## Taktische Meldungen

[Der Kern](../ja2-core/src/message_scroll.rs) berechnet die Anzeigedauer,
die Abstände zwischen Meldungen, die Zeitkorrektur nach einer Dialogpause
und den Ablauf des letzten Zitats. [Die Schnittstelle](src/scroll.rs)
übernimmt Zahlenwerte. C++ liest die Uhr, besitzt die Warteschlange,
verschiebt die Zeilen und verwaltet Anzeige, Ton und Speicher.

Bei Rückstau bekommt die letzte belegte Anzeigeposition den absoluten
Zeitstempel 10.000. Erst das Überschreiten der verkürzten Anzeigedauer
entfernt die Zeile. Der Beginn der ersten Meldung zählt für den eigenen
Abstand und nochmals für die Folgezeilen. Die Uhr rechnet modulo 2³².
Rust begrenzt die Länge der Warteschlange vor der Multiplikation.
Ab 2.147.484 Einträgen hätte die C++-Multiplikation einen vorzeichenbehafteten
Überlauf. Für diesen Bereich gibt es keinen Paritätsnachweis.

Auf Baum `76f91f89` ergeben 36.040 Prüfungen 343.056 gleiche Bytes
mit SHA-256 `fc6c71cd8683787f195540da5a4f88cbfe13fa783a6123ed499e16c1835e231a`.
Die Matrix prüft die ursprüngliche Warteschlange mit einer bis 36 Zeilen,
beide Inventarvarianten, Lücken, große Schrift- und Bildschirmhöhen,
Uhrenüberlauf und die Zeitgrenzen für Meldungen und Zitate. Sie protokolliert
die Aufrufe der ersetzten Anzeige- und Dialogfunktionen. 382 weitere
Prüfungen umfassen sieben gezielte Änderungen an den Rust-Rückgaben.
Bei einer einzigen Zeile war der Ton in dieser Matrix gesperrt. Bei
erlaubtem Signal konnte der damalige C++-Tonpfad in `Utils/message.cpp` über
`ubLines - 2` vor die Liste greifen.

Die Abnahme `20261215T201441.021508Z` bestand in 164,2 s mit
278 C++-, 297 Rust-, acht Format- und 40 C++-Sanitizer-CTests, je 27
Spielstandtests sowie 864 Cargo- und 136 Helferprüfungen. Zwei
Fixture-Tests sind separat. [Die Spielprobe](../playtest/README.md#taktische-meldungen)
prüft auch die erste tatsächlich übernommene Position.

### Meldungsregel A

F10 korrigiert die gemeinsame Tonbedingung in `Utils/message.cpp`.
Bei einer wirksamen Zeile fragt `ScrollString` keinen Vorgänger ab und
ruft für jede zulässige neu angezeigte Meldung einmal `PlayNewMessageSound`
auf. Ein laufender Ton verhindert dort einen erneuten Start. Die Karte
verlässt `ScrollString` schon vor der Anzeige. Ein anderer Bildschirm,
ein aktives Gesichtspanel oder die Tonsperre verhindern den Hinweis.
Ab zwei Zeilen gilt die bisherige Prüfung nach dem Einfügen. Bei genau
zwei ist Platz null bereits belegt und die Meldung bleibt stumm.
Die freigegebene Korrektur gilt bei `P710_RUST_SAVE` aus und an.

`Ja2/GameSettings.cpp` liest `MAXIMUM_MESSAGES_IN_TACTICAL` im Bereich
1 bis 36. Unterhalb des Eintrags `_800x600` in der Auflösungsliste hebt
die Engine das Minimum auf 20 an, danach bis ausschließlich `_1024x768`
auf 26. Dazu gehört auch `_1280x720`. Die vorhandenen englischen
Grund- und Mod-Einstellungen geben jeweils 36 vor.

Die separate CTest-Matrix `save.tone_matrix` prüft 1, 2, 3 und 36
wirksame Zeilen. Sie vergleicht Warteschlangenkopf, Reihenfolge und
Positionen der angezeigten Meldungen, Bildschirm und Tonereignisse.
Der echte Tonhelfer läuft mit ersetzter Abfrage und Wiedergabe. Bei
einer und 36 Zeilen bleibt der erste Ton für die zweite Anzeige aktiv,
die dritte startet wieder. Jede der acht gezielten Änderungen je Variante
fiel auf. Das schließt fehlende und doppelte Aufrufe ein.

Die unveränderte C++-Referenz W lief ausschließlich mit 2, 3 und 36 Zeilen.
Ihre 30.040 Bytes stimmen mit demselben Teil der neuen Matrix überein.
Für eine Zeile gibt die freigegebene Regel den Sollwert vor. Die neue
Matrix ergibt 4.153 Prüfungen und 31.824 gleiche Bytes einschließlich
der Einzeilenfälle mit SHA-256
`0e0291229bf6db1544f8aa2b85376845c6816cc1293cdd1a204a34117959bbe9`.
Die bisherigen 343.056 Bytes von `save.scroll_matrix` sind unverändert.
Referenzvergleich und Gegenproben liegen lokal in
`.local-build/astra-f10-c7cdf9d7/` unter `vergleich.log`, `vorprobe/`
und `gegenprobe.log`.

Der Fokuslauf `20261216T155258.598358Z` bestand in 20,4 s mit 22
und 43 CTests. Der Meilenstein `20261216T155326.827975Z` bestand
in 73,2 s mit 458 C++-, 479 Rust-, acht Format- und 45
C++-Sanitizer-CTests, je 27 Spielstandtests, 1.327 Cargo- und 263
Helferprüfungen. Zwei Fixture-Tests liefen gesondert. Die [Spielprobe](../playtest/README.md#taktische-meldungen)
prüft die Übernahme im Sektor.

## Anzeige der Kartenmeldungen

[Der Rust-Kern](../ja2-core/src/message_display.rs) steuert den Ablauf
von `DisplayStringsInMapScreenMessageList` bis zum Zurücksetzen des
Bildausschnitts. Er liest die Zeilengrenze und das Ringende vor jeder
weiteren Zeile und beendet die Anzeige auch beim ersten leeren Platz.
Die X-Koordinate wird vor dem Versatz auf 16 Bit verengt. Die Y-Koordinate
verwendet vorzeichenbehaftete 16 Bit. Als Farbe gehen die unteren acht
Bit an die Schriftfunktion. [Der Adapter](src/display.rs) ruft die
C++-Dienste synchron auf. C++ behält Texte, Schrift und Bildpuffer und
reicht Ausnahmen erst nach der Rückkehr aus Rust weiter.

Auf Baum `e77f3359` ergeben 79.989 Prüfungen 1.368.348 identische Bytes
mit SHA-256 `d1de0332f6e6bb4a8eac89d3c5717498eef17e86d44946e7a96238b36bc1e8e2`.
Die Matrix prüft alle 256 Startpositionen, die regulären Begrenzungen
auf sechs und neun Zeilen, Breitbild, Ringumlauf, Lücken und eine Ausnahme
beim Zeichnen. Eine künstlich veränderte Endmarke nach 255 Zeilen
prüft auch den Umlauf des Zeilenzählers. 36 weitere Prüfungen belegen
die Übernahme geänderter Farben, Koordinaten und eines Abbruchs.
Bei extremen, im Spiel nicht verwendeten Breiten kann die ursprüngliche
32-Bit-Rechnung überlaufen. Diese Fälle sind vom Vergleich ausgenommen.

Die Abnahme `20261215T202548.966589Z` bestand in 155,6 s mit 279 C++-,
299 Rust-, acht Format- und 42 C++-Sanitizer-CTests, je 27 Spielstandtests,
876 Cargo- und 136 Helferprüfungen. Zwei Fixture-Tests sind separat.
Die [Spielprobe](../playtest/README.md#anzeige-der-kartenmeldungen) prüft
die Zeichenfolge und den sichtbaren Ausschnitt.

## Logbuch und Finanzbuch

Die [Datensätze](../ja2-core/src/save/ledger.rs) verwenden explizites
Little Endian. Das Logbuch speichert 12 Bytes pro Eintrag, darunter
zwei vorzeichenbehaftete 16-Bit-Koordinaten und eine 8-Bit-Ebene.
Das Finanzbuch hat einen separaten vier Byte langen Saldo und danach
14 Bytes pro Eintrag. Der vollständige Leser erhöht das Datum um
genau 1.500 Minuten mit 32-Bit-Überlauf. Der Seitenleser übernimmt es
unverändert. Beim Rückwärtslesen für die Finanzübersicht addiert
auch C++ 1.500 Minuten.

C++ behält Dateizugriff, Listen und Bedienung der Schaltflächen. Die Aufrufe für
die einzelnen Felder bleiben in derselben Reihenfolge. Bei einem
verkürzten Folgeeintrag stammen ungelesene Bytes weiterhin aus
dem vorigen Eintrag. Vor der ersten Zeile ist der Rust-Puffer
genullt. Für einen schon im ersten Eintrag verkürzten Wert mit zuvor
uninitialisierten C++-Feldern gibt es keine Paritätsaussage.

`save.ledger_matrix` prüft über FileMan im privaten VFS 45 Logbuch-
und 35 Finanzzeilen, drei gefüllte Seiten je Datei, Seitengrenzen,
Anhängen und Überschreiben. Der alte Versatz von vier Bytes beim
seitenweisen Schreiben des Logbuchs bleibt erhalten. Die Matrix enthält
auch elf verkürzte Logbuch- und drei verkürzte Finanzfolgezeilen.
Die 6.040 Prüfungen liefern 22.660 Vergleichsbytes wie beim C++-Lauf
vor der Integration. SHA-256
`45fde386adcbdb33d784ab6f04a9232386953dcf9f2a970d0563519b871215e9`.
`save.ledger_dispatch` belegt mit 27 Prüfungen die Übernahme
veränderter Rückgaben bis in die Listen und die Dateien.
Der [Laptopvergleich](../playtest/README.md#logbuch-und-finanzbuch)
belegt beide Leser in der laufenden Kampagne. Die Felder und die
Bildzeilen des ersten Eintrags stimmen je Buch mit C++ überein.

## Seiten im Laptop

Die [Seitenberechnung](../ja2-core/src/save/pages.rs) führt die
Grenzen, Dateiversätze und Indizes der beiden Bücher mit den
ursprünglichen Integerbreiten zusammen. Das Logbuch zählt 22 Zeilen
pro Seite, das Finanzbuch 17. Ein voller Block von 22 Logbuchzeilen
ergibt beim letzten Seitenzähler 1, beim nullbasierten Seitenindex 0.
Der Versatz für den Schreibzugriff ist dort vier Bytes größer als der
zum Lesen. Der Finanzzähler teilt die Dateigröße abzüglich eines Bytes
durch 14. Bei null Einträgen ergibt der vorzeichenlose Abzug im
Seitenzähler 252.645.135. Für die Seitenfreigabe rechnet die
Finanzfunktion wie C++ mit 64 Bit. Die vorzeitige Ablehnung von Seite 0
und leeren Dateien bleibt in C++.

`save.pages_matrix` vergleicht über FileMan beide Dateien für jede
Größe von 1 bis 810 Bytes. Dazu kommen vollständige Dateien für drei
Seiten und der Seitenwert `UINT32_MAX`. Alle 10.131 Prüfungen und
33.648 Vergleichsbytes stimmen mit dem bisherigen C++-Baum überein.
SHA-256 `f735b75058210e48dfa93f7e7b1c0c0d12036eeec2db0a18f1f354953facd76f`.
`save.pages_dispatch` belegt in 1.729 Prüfungen auch verweigerte
Seiten und absichtlich umgeleitete Lese- und Schreibzugriffe.
Für die in C++ undefinierte Subtraktion von 1 bei `INT32_MIN` im
Finanzzähler verwendet Rust expliziten Überlauf. Die Tests großer
Dateilängen an der Wertgrenze verwenden keine realen GiB-Dateien.

## Finanzübersicht

Der [Finanzkern](../ja2-core/src/save/finance.rs) entscheidet für
sechs Rückwärtssuchen nach jeder Buchung über Summe und Abbruch.
Er übernimmt außerdem die fünf Listenfilter und die Subtraktionen
für die beiden Ausgabensummen. Die Filter für `Debits` addieren
positive Beträge, die für `Credits` negative Beträge als vorzeichenlose
32-Bit-Werte. Die Abfrage bis zu einem Stichtag teilt die signierten
Minuten mit Rundung in Richtung null.

Beim Lesen vom Dateiende zählt der Originalcode 1.500 Minuten zum
Datum. Ein passender Tag kann die nächste Gutschrift freigeben, auch
wenn die aktuelle Buchung aus einer anderen Quelle stammt. Die
Abbruchzeile kann noch zur Summe beitragen. Bei der Suche nach dem
älteren Saldo zieht P710 vor der Tagesberechnung 1.440 Minuten und
danach nochmals zwei Tage ab. Rust erhält diese Reihenfolge samt
vorzeichenlosem Überlauf. Bei signiertem Überlauf, für den C++ kein
Ergebnis definiert, rechnet Rust explizit modulo 2³².

C++ liest die Uhr, hält die Liste und führt die einzelnen
Dateizugriffe aus. Der Vergleich `save.finance_matrix` umfasst drei
feste Buchungsfolgen, 50 deterministisch erzeugte Fälle und einen
zusätzlichen Summenfall mit großen Beträgen. Vor und nach der
Integration stimmten 2.746 Prüfungen und 10.468 Vergleichsbytes
überein. SHA-256
`a8b6f5289f1f1dac0144d61647d201fa73f4109e933d056fbfb721b811d520b3`.
Die 37 Prüfungen in `save.finance_dispatch` belegen auch die
Übernahme geänderter Rückgaben für alle 13 Aufrufer.

## Buchungen

`P710_RUST_SAVE` verlagert in `Laptop/finances.cpp` die Berechnung des
neuen Saldos, der Profilkosten und der Kategorie für die Kampagnenstatistik
nach Rust. C++ führt die Buchung durch und aktualisiert wie bisher Profil,
Kampagnenstatistik, Finanzliste und Dateien. Rust berechnet Kosten und
Saldo modulo 2³². Bei signiertem Überlauf bleibt die C++-Referenz undefiniert.

Der Saldenkopf umfasst vier Little-Endian-Bytes. Bei kurzen Lesevorgängen
überschreibt P710 nur den gelesenen Anfang des bisherigen Saldos.
Fehlt die Datei, erhält `GetBalanceFromDisk` den Saldo und
`LoadCurrentBalance` setzt ihn auf null. Ohne Lesezugriff bleibt die
jeweilige Behandlung in C++. Beim Schreiben bleibt ein vorhandener
Dateirest jenseits der ersten vier Bytes erhalten.

`save.posting_matrix` prüft 804 Buchungen über `AddTransactionToPlayersBook`,
davon drei Beträge für jeden der 256 Codes und 36 Grenzfälle.
Der Test kontrolliert die ganzen Dateien im privaten VFS, beide
Profilkostenstände und alle vier Kampagnensummen. Hinzu kommen fehlende
Dateien, ein bis drei gelesene Bytes und Zugriffe auf vollständige Köpfe.
Der unveränderte C++-Stand und beide integrierten Varianten bestanden
11.375 Prüfungen mit 80.704 identischen Bytes und SHA-256
`eb8a1b7a651fb4302ec5ce20b521062e84647a60ba7ad06bcc5d99440c1dc6f9`.
Die 45 Prüfungen in `save.posting_dispatch` verfolgen auch geänderte
Rückgaben der drei Rust-Funktionen.

Der vollständige Vergleich dauerte 129,1 s mit 196 C++- und 205 Rust-CTests,
8 Formatprüfungen, 20 Prüfungen mit C++-Sanitizern, 606 Cargo-Tests,
zwei separaten Fixture-Tests und 116 Python-Tests.
Der Spielstandvergleich dauerte 67,2 s und der Release-Menütest 16,9 s.

## Dokumentenarchiv

Ein [Dokument](../ja2-core/src/save/dossier.rs) belegt in
`TEMP/files.dat` 263 Bytes. Auf die Kennung und das vier Byte große
Datum folgen zwei Bildpfade mit je 128 Bytes, Format und Lesestatus.
Die Pfade bleiben Bytefolgen. Der Leser übernimmt bei einer verkürzten
Folgezeile die ungelesenen Bytes der vorherigen physischen Zeile.
Zeichen nach dem ersten Nullbyte erreichen die C++-Liste nicht.
Bei fehlender Terminierung begrenzt Rust den Pfad auf 127 Nutzbytes.
Eine schon in der ersten Zeile verkürzte Eingabe beginnt in Rust mit
einem genullten Puffer. Für diese beiden in C++ unbestimmten Fälle
gibt es keine Gleichheitsaussage.

Die Liste und die sechs FileMan-Zugriffe pro Zeile bleiben in C++.
Bei gleicher Dokumentkennung gewinnt der erste Eintrag. Der
Schreibpfad verwendet für alle Datensätze die Bildpfade des
Listenkopfs mit genullten Restbytes. Bei einer kürzeren Liste
blieben im geprüften VFS die alten Bytes am Dateiende stehen.
`OpenFirstUnreadFile` markiert gemäß Original den letzten ungelesenen
Eintrag. Ohne Treffer bleibt die alte Markierung erhalten.

`save.dossier_matrix` prüft verschiedene Lesestatus, leere und
127 Byte lange Pfade, eine doppelte Kennung und jede der 262 möglichen
nichtleeren verkürzten Folgezeilen. Einschließlich der neu geschriebenen
Dateien ergeben 233.603 Prüfungen 924.888 gleiche Vergleichsbytes
gegenüber der C++-Referenz vor der Integration. SHA-256
`97aeaf9dd8994741c58774c29b9e935f771687dff541252a44d7a0ef219e6044`.
`save.dossier_dispatch` belegt bei 280 Prüfungen auch die Übernahme
eines geänderten Datums, Pfads, Formats und Listenindex.

## Gruppenkennungen

`P710_RUST_SAVE` verlagert Kapazität, Vergabe und Belegungsänderungen aus
`Strategic Movement.cpp` nach `ja2_core::save::groups`. Rust erhält acht
32-Bit-Wörter als Wert. Die Vergabe nimmt die kleinste freie Kennung
zwischen 1 und 255. Bei Vollbelegung liefert Rust 0 ohne Maskenänderung.
Für diesen Fall gibt es keinen sicheren alten Vergabeaufruf als Referenz.
Ein belegtes Bit 0 bleibt erhalten. Laden und Entfernen können es wie
bisher ausdrücklich setzen oder löschen.

C++ behält die Listen, die Zeiger und das Lesen der 32 gespeicherten
Maskenbytes. Erst nach vollständigem Einlesen baut es mit Rust die
Belegung aus der Liste neu auf. Die native Matrix prüft auch doppelte
Kennungen, widersprüchliche gespeicherte Bits, das fehlende letzte
Maskenbyte und beide Entfernungspfade. Jeder der 255 Plätze ist
einmal mit gesetztem und einmal mit freiem Bit 0 der einzige freie Platz.
`save.groups_matrix` ergibt 18.557 Prüfungen und 65.812 gleiche Bytes
mit SHA-256 `ead25cc5521e2de882eae1e0f6218d0fed073d75db381ecf1aef798a3b1ba529`.
`save.groups_dispatch` belegt die Übernahme der Ergebnisse mit 82 Prüfungen.

Der vollständige Vergleich dauerte 159,9 s mit 229 C++- und 239 Rust-CTests,
8 Formatprüfungen, 22 Prüfungen mit C++-Sanitizern, 712 Cargo-Tests,
zwei separaten Fixture-Tests und 129 Python-Tests.
Der Spielstandvergleich dauerte 84,6 s und der Release-Menütest 15,2 s.

## Gruppenformat

`ja2_core::save::movement` verarbeitet vier 32-Bit-Felder in Little Endian.
Es sind die Anzahlen der Gruppen, Mitglieder und Wegpunkte sowie die
Profilnummern. Beim Schreiben bleibt die volle Breite erhalten. Beim Laden
aus dem Spielstandpuffer sind nur Werte bis 255 zulässig. Vor Version 161
bedeutet 0 das gegnerische und 1 das eigene Team. Ab 161 gilt die heutige
Nummerierung von 0 bis 10. Das eigene Team hat bei Größe null keine
Mitgliederliste. Alle anderen Teams besitzen auch dann einen eigenen
Datenblock. Rust wählt den Block aus. C++ behält Dateizugriffe, die
rohen Strukturen mit ihren Zeigerfeldern, die Suche nach lebenden
Objekten, Speicherverwaltung und Veröffentlichung der fertigen Liste.

`save.movement_matrix` vergleicht alle Teamwerte an der Versionsgrenze
mit Größen 0, 1 und 256, die drei Listen bis 255 Elemente und abgebrochene
Folgeeinträge. Die 17.287 Prüfungen liefern 16.088 gleiche Vergleichsbytes
mit SHA-256 `4b643a14c55ce033d17b6c3261f9144ef313fe280ccc786a6e0b7a60844485e6`.
Die 119 Prüfungen in `save.movement_dispatch` ändern gezielt gelesene
Werte, Gültigkeit, Team, Blockauswahl und jedes der vier ausgegebenen
Wörter. Die älteren direkten Dateileser bleiben unverändert.

Der vollständige Vergleich dauerte 151,3 s mit 230 C++- und 241 Rust-CTests,
8 Formatprüfungen, 24 Prüfungen mit C++-Sanitizern, 716 Cargo-Tests,
zwei separaten Fixture-Tests und 129 Python-Tests.
Der Spielstandvergleich dauerte 72,6 s und der Release-Menütest 13,4 s.

## Truppzeilen

Rust verarbeitet in `ja2_core::save::squads` zehn Plätze gleichzeitig.
Beim Laden gilt −1 als leer, 0 bis 1.283 verweisen auf die Figurentabelle.
Doppelte Kennungen bleiben zulässig. Beim Speichern bleiben alle 16 Bits
einer vorhandenen Kennung erhalten. Von den zwölf Bytes pro Datensatz
gelangen nur die ersten beiden zu Rust. Die zehn ungenutzten Bytes sind
im C++-Schreibpfad nicht definiert und vom Vergleich ausgeschlossen.
C++ veröffentlicht alle 40 Zeilen und die 40 Bewegungsgruppen erst
nach erfolgreichem Lesen. Der Zeiger des Aufrufers bleibt bei Fehlern stehen.

Die Sortierung tauscht Figuren sofort beim ersten kleineren Wert und
lässt Lücken stehen. Bei gleichen Kennungen kann sich die Reihenfolge
ändern. Das Zusammenrücken erhält dagegen die Reihenfolge. C++ übernimmt
nur vollständige Permutationen und behält die Zeiger. `save.squads_matrix`
prüft beide Wege für alle Belegungen, die gespeicherten Kennungen und
Bewegungsgruppen, beide kurzen Schreibvorgänge sowie fehlerhafte letzte
und erste Einträge. 26.704 Prüfungen ergeben 85.640 gleiche Vergleichsbytes
mit SHA-256 `698d1b06bb76b06c49911c0b282e9d722ddcef98fb2cb3b295e4bc925813e5e7`.
`save.squads_dispatch` belegt bei 2.040 Prüfungen auch die Übernahme
geänderter Kennungen und die Ablehnung fehlerhafter Platzfolgen.

Der vollständige Vergleich dauerte 166,2 s mit 231 C++- und 243 Rust-CTests,
8 Formatprüfungen, 26 Prüfungen mit C++-Sanitizern, 720 Cargo-Tests,
zwei separaten Fixture-Tests und 129 Python-Tests.
Der Spielstandvergleich dauerte 78,9 s und der Release-Menütest 13,8 s.

## Truppabfragen

`ja2_core::save::roster` verarbeitet Belegungsmasken von zehn Plätzen
und 40 Trupps. Bei der Suche setzt C++ ausschließlich Bits für die
gesuchte Zeigeridentität. Verschiedene Figuren können dieselbe Kennung
tragen. Rust liefert Zahl, Kapazitätsentscheidung, ersten Platz,
ersten passenden oder leeren Trupp und letzten belegten Trupp. Ein
leerer Gesamtbestand ergibt beim letzten Trupp wie bisher 0.

Die erste belegte Position bestimmt Sektor und Bewegungsflag.
Bei der Frage nach einem gemeinsamen Sektor prüft Rust zuerst
Reisestatus und ausgeschlossene Zuweisungen. Nur bei zulässiger Figur
und vorhandenem erstem Mitglied benötigt es danach die Koordinaten.
Das Bewegungsflag sperrt hier genau beim Wert 1. Die direkte Abfrage
des Flags reicht den Wert dagegen unverändert durch.

`save.roster_matrix` belegt elf öffentliche Abfragen mit 1.024
Platzmasken, sieben Kapazitätsgrenzen, allen 40 Trupps, doppelten
Zeigern, identischen Nummern verschiedener Figuren und allen 256
Zuweisungswerten. 37.865 Prüfungen ergeben 151.424 gleiche Bytes
mit SHA-256 `c902d5f7e4b10b5fb9f24c0af0ed9a2472a3aa1c007e2d0cdc9421decf036ffb`.
Die 35 Prüfungen in `save.roster_dispatch` ändern Ergebnisse der
drei Rust-Funktionen bis zur öffentlichen Rückgabe. Die Suche nach
dem ersten leeren Trupp bei Vollbelegung bleibt im Original durch
eine Assertion begrenzt und ist nur im Rust-Kern vollständig geprüft.

Der vollständige Vergleich dauerte 204,2 s mit 232 C++- und 245 Rust-CTests,
8 Formatprüfungen, 28 Prüfungen mit C++-Sanitizern, 723 Cargo-Tests,
zwei separaten Fixture-Tests und 129 Python-Tests.
Der Spielstandvergleich dauerte 72,8 s und der Release-Menütest 14,3 s.

## Fahrzeugsitze

`ja2_core::save::vehicle` prüft die Fahrzeugzahl bis zehn und die
Belegung jedes Fahrzeugplatzes. Das Schreiben setzt bei freiem Sitz
immer 200 ein. Beim Lesen bedeutet vor Version 86 ausschließlich 0
einen leeren Sitz, ab 86 ausschließlich 200. Entscheidend ist der
gesamte gespeicherte Wert. Erst bei der Suche nach einem Profil zählt
nur das untere Byte. C++ übergibt deshalb die zehn Bytes und eine
Bitmaske für zusätzliche gesetzte Bits. Rust erhält keine Objektadressen.
Die Suche nach aktiven Figuren, Zeigerfelder der Fahrzeugstruktur und
der Aufbau von Weglisten bleiben in C++.

Das alte Bewegungsformat schreibt fünf einzelne Gruppenkennungen und
ergänzt beim Einlesen fünf Gruppen. Die aktuelle Fassung schreibt und
liest zehn. Rust liefert die Anzahlen. C++ prüft die verfügbare
Kapazität, legt Gruppen an und nimmt sie bei Abbruch wieder zurück.

`save.vehicle_matrix` prüft alle 1.024 Sitzbelegungen beim Schreiben,
alle Profilbytes mit und ohne obere Bits auf beiden Seiten des
Versionswechsels, inaktive Profile sowie unvollständige Folgeeinträge.
29.438 Prüfungen liefern 61.724 identische Vergleichsbytes mit SHA-256
`11c10c4972cbfaf8447bf9590e209b98eae326436bc6b8f9c8206796a833dd81`.
Die 86 Prüfungen in `save.vehicle_dispatch` belegen die Übernahme
geänderter Sitzwerte, Ablehnungen und einer verschobenen Aufteilung
zwischen gespeicherten und neu angelegten Gruppen.

Der vollständige Vergleich dauerte 144,8 s mit 233 C++- und 247 Rust-CTests,
8 Formatprüfungen, 30 Prüfungen mit C++-Sanitizern, 727 Cargo-Tests,
zwei separaten Fixture-Tests und 130 Python-Tests.
Der Spielstandvergleich dauerte 73,4 s und der Release-Menütest 14,1 s.

## Patrouillenwege

`ja2_core::save::patrol` bestimmt die Zahl der Wege aus der Version.
Vor 162 entfällt die Tabelle. Ab 162 trägt sie 30 Einträge mit je vier
Bytes für die Knotenzahl und zwei Bytes für die Gruppenkennung. Die
Kennung darf −1 bis 255 sein. Die Knoten dazwischen haben Sektorwerte
von 0 bis 323 und Geschwindigkeitswerte von 0 bis 1. C++ behält
Speicherverwaltung, Zeigerfelder und die Prüfung des verfügbaren
Puffers. Erst nach vollständigem Einlesen ersetzt es die alten Wege.

`save.patrol_matrix` vergleicht alle möglichen Kopfbytes, die Sektoren
und Geschwindigkeitsbytes, Gruppenwerte an den Grenzen sowie einen Weg
mit 257 Knoten. Es prüft die Vorwärts- und Rückwärtsverknüpfungen,
kurze Schreibvorgänge und Fehler am Listenende. 7.246 Prüfungen liefern
16.616 gleiche Bytes mit SHA-256
`ff4b55bbe9c4435d33b802a9e50588bb28b5335c1161551cab57abdc8673115c`.
`save.patrol_dispatch` belegt mit 155 Prüfungen und geänderten
Rückgaben, dass die fünf Rust-Ergebnisse im Originalpfad wirken.

Der vollständige Vergleich dauerte 87,2 s mit 234 C++- und 249 Rust-CTests,
8 Formatprüfungen, 32 Prüfungen mit C++-Sanitizern, 731 Cargo-Tests,
zwei separaten Fixture-Tests und 130 Python-Tests.
Der Spielstandvergleich dauerte 73,1 s und der Release-Menütest 9,4 s.

## Tagespläne

`ja2_core::save::schedule` begrenzt die gespeicherte Anzahl auf 32.
C++ zählt nur dauerhafte Pläne. Beim Einlesen addiert Rust im
historischen Sonderfall `gfSchedulesHosed` 256 zur Anzahl aus dem
ersten Byte. Die verknüpfte Liste und deren Austausch nach vollständiger
Prüfung bleiben in C++.

Rust ermittelt die drei Auswahlschritte zum Sortieren der vier Zeiten.
Bei gleichen Zeiten gewinnt der erste Treffer im verbleibenden Bereich.
Die ursprünglichen Tauschoperationen kürzen die zwei Datenfelder des
verdrängten Eintrags über 16-Bit-Zwischenwerte. Der andere Eintrag
behält seine 32-Bit-Werte. Bei mehrfacher Ankunft, Abreise, Öffnung oder
Schließung zählt jeweils das letzte Vorkommen. Das gilt auch bei
gemeinsamer Ausgabeadresse. Die Suche nach der frühesten Zeit vor
12 Uhr berücksichtigt alle Einträge. Die getrennte Abfrage nach einer
Morgenaktivität überspringt Schlaf und leere Plätze.

`save.schedule_matrix` vergleicht 625 Kombinationen von Uhrzeiten
und 2.401 Aktionsfolgen, hohe Datenbits, kurze Schreibvorgänge sowie
vollständige und gekürzte Listen mit bis zu 511 Einträgen.
72.480 Prüfungen liefern 289.892 identische Vergleichsbytes mit SHA-256
`18f86b80832b812cec24dc569e82638e95db2b78f55b960b9fc02c5cdf456210`.
Die 118 Prüfungen in `save.schedule_dispatch` belegen die Übernahme
der sieben Rust-Rückgaben durch gezielte Änderungen.

Der vollständige Vergleich dauerte 149,1 s mit 235 C++- und 251 Rust-CTests,
8 Formatprüfungen, 34 Prüfungen mit C++-Sanitizern, 738 Cargo-Tests,
zwei separaten Fixture-Tests und 130 Python-Tests.
Der Spielstandvergleich dauerte 74,0 s und der Release-Menütest 13,5 s.

## Sektormarkierungen

`ja2_core::save::sector` schreibt und liest die Anzahl unterirdischer
Sektoren als vier Bytes. C++ behält die nativen Datensätze, Zeigerfelder
und das Ersetzen der Liste. Für die öffentlichen Zugriffe gelten X und Y
von 1 bis 16 sowie Ebenen 0 bis 3. An der Oberfläche ergibt sich der
Index aus Zeile und Spalte. Unter der Erde gewinnt der erste Treffer.
Die direkte Suche vergleicht die Koordinaten in voller Breite, die
internen Markierungsfunktionen kürzen X und Y jeweils auf ein Byte.

Die Rust-Funktionen liefern das Ergebnis von Setzen, Löschen und
Abfragen einer Bitmaske. Bei einer Abfrage genügt ein gemeinsames Bit.
Nur die einzelne Besuchsmarkierung erhöht bei einem neuen Besuch den
Tageszähler. Der vierte Besuch setzt den Aktivitätstag fort, wenn
der aktuelle Tag später liegt. Das Byte läuft nach 255 auf null über.
Ein öffentlicher Schreibaufruf auf gültige Koordinaten meldet auch
dann Erfolg, wenn unterirdisch ein Eintrag fehlt. Die Markierung
bleibt in diesem Fall aus. Die ursprüngliche Zählung bleibt erhalten.

`save.sector_matrix` prüft alle Kartenfelder, ungültige Randwerte,
mehrfache Einträge, den Aktivitätstag, eine Liste mit 257 Einträgen
und Abbrüche beim Speichern und Laden. 1.744.092 Prüfungen ergeben
40.520 identische Vergleichsbytes mit SHA-256
`1bd0110c05be84d7d4f900a6028c69ab7da8d4e2e260851751afc142b92e82b1`.
`save.sector_dispatch` belegt die Übernahme der sechs Rust-Ergebnisse
mit 33 Prüfungen einschließlich veränderter Rückgaben.

Der vollständige Vergleich dauerte 132,6 s mit 236 C++- und 253 Rust-CTests,
8 Formatprüfungen, 36 Prüfungen mit C++-Sanitizern, 746 Cargo-Tests,
zwei separaten Fixture-Tests und 131 Python-Tests.
Der Spielstandvergleich dauerte 77,0 s und der Release-Menütest 17,3 s.
