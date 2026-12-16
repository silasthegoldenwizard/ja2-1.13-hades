# FileMan

`P710_RUST_FILEMAN` schaltet die Regeln in `sgp/FileManIO.cpp` und
`sgp/NativeFileMan.cpp` um.
[Der Rust-Kern](../ja2-core/src/fileman.rs) wählt den Suchweg und prüft
Richtung, Pufferverfügbarkeit, Bytezahl, Position, Größe und Dateiende.
Die [Wertschnittstelle](src/lib.rs) übergibt dafür keine Dateinamen oder
Datenpuffer. Die Engine besitzt weiterhin die Backendobjekte, sperrt die
Zugriffe und gibt die Aufrufe an VFS oder den jeweiligen Testdienst weiter.

Schreiben hat auch bei kombiniertem Zugriff Vorrang und sucht das erste
beschreibbare Profil. Lesende Zugriffe können ein Profil angeben. Ohne
Angabe gilt die oberste passende Datei. Die letzte 32-Bit-Kennung ist
reserviert. Ein zulässiger Zugriff mit null Bytes benötigt keinen Puffer.
Ein kurzer Zugriff meldet die tatsächlich übertragene Menge. Eine zu
große Antwort löst den bisherigen Fehlerpfad für alle betroffenen
Kennungen aus. Der Seek-Abstand ist als vorzeichenbehafteter 32-Bit-Wert
kodiert. Vom Ende aus wird ein positiver Abstand negiert. Bei unbekannten
Ursprungswerten gilt die aktuelle Position.

## Nachweise

`python3 -B rust/parity.py fileman` vergleicht auf Baum `c419e82b` 28.424
Prüfungen und 373.068 Bytes mit dem ursprünglichen C++ einschließlich
der Aufrufe des Dateidienstes. SHA-256
`813cffbc0217dbf9157beff46a832b3b876f3483e57c1905e4f09dddfa32e16c`.
Alle 256 Seek-Codes laufen mit sieben Abständen und beiden Zugriffsarten.
Vierzehn zusätzliche Prüfungen einschließlich des Testaufbaus belegen
die Übernahme veränderter ABI-Antworten. Die bestehenden Tests ergänzen
145 Kennungsprüfungen, 52 Prüfungen von Metadaten und Diensten und
302 Prüfungen über das echte VFS mit losen Profilen, SLF und 7z.
Dazu zählen die Priorität gleichnamiger Dateien in Mod und Basis,
gezieltes Lesen eines Profils und der Schreibzugriff bei Überlagerung.
Der Vergleich normalisiert in der VFS-Ausgabe nur neun Zeitstempel und
den absoluten Quellpfad. Weitere Mod-Konfigurationen bleiben offen.

Der Lauf `20261215T072917.179263Z` mit `--milestone --save-tests` bestand in
51,4 s mit 151 C++-, 152 Rust-, acht Format- und acht Sanitizer-CTests,
439 Cargo-Tests und 107 Helferprüfungen. Zwei gesonderte Fixture-Tests
waren im Cargo-Lauf ausgenommen. Der [Spielvergleich](../playtest/README.md#dateioperationen)
dauerte 66,3 s und die Release-Menüprüfung 11,4 s.

## Offene Dateien

[Die Kennungstabelle](../ja2-core/src/fileman/registry.rs) ordnet die
Einträge nach aufsteigender Kennung. Scheitert die Speicherreservierung
vor dem Einfügen, bleibt die Tabelle unverändert. Auch Duplikate lassen
den vorhandenen Eintrag
unverändert. Für das Schließen zählt die Identität des Dateikontexts,
auch bei gemischten Lese- und Schreibzugriffen. Im Fehlerfall entfallen
alle zugehörigen Kennungen vor dem Rückruf. Beim Herunterfahren bestimmt
die kleinste verbleibende Kennung den nächsten Kontext.

[Die Brücke](src/registry.rs) hält die fremden Zeiger als `AtomicPtr`.
Sie liest die Zeigerwerte, greift aber nie auf die referenzierten
Objekte zu. Die C++-Seite hält die Backendobjekte und Operationstabellen
bis zum letzten Aufruf gültig. Ihre rekursive Sperre bleibt über die
vollständige Operation erhalten. Der Rust-Mutex schützt nur einzelne
Tabellenschritte und ist bei jedem Backendaufruf wieder frei. So kann
etwa ein Schließrückruf weitere Dateien öffnen. Die Nummernvergabe und
das Weiterreichen oder Abfangen von C++-Ausnahmen verbleiben im Adapter.

Auf Baum `6cea4172` stimmen bei 214 Prüfungen mit 85 Kennungen die
1.132 aufgezeichneten Bytes mit dem ursprünglichen C++ überein. SHA-256
`e38d339acd87e5887544a9c552df48ed04d69a517427d4e09c8cfed2fb09ab0e`.
Ein Leser eröffnet im Rückruf 64 weitere Kennungen und meldet anschließend
einen Fehler. Auch bei einer zweiten Ausnahme beim Schließen bleibt
die ursprüngliche Ausnahme erhalten. 20 weitere Prüfungen einschließlich
der Backendabfragen verändern unter anderem die Zugriffsart, die
Operationstabelle und die Registrierungsantwort. Ein tatsächlicher
Speichermangel wurde dafür nicht erzeugt.

`20261215T073623.417053Z` bestand in 65,3 s mit 152 C++-, 154 Rust-, acht
Format- und zehn Sanitizer-CTests, 448 Cargo-Tests und 107 Helferprüfungen.
Zwei gesonderte Fixture-Tests waren im Cargo-Lauf ausgenommen.
Der [Spielvergleich](../playtest/README.md#dateioperationen) dauerte 68,1 s,
die Release-Menüprüfung 11,2 s.

## Dateinamen und Metadaten

[Die Dateiregeln](../ja2-core/src/fileman/paths.rs) wählen MP3, Ogg und WAV
in dieser Reihenfolge. Fehlen alle drei, bleibt der WAV-Name im ausreichend
großen Ausgabepuffer. Für Verzeichniseinträge gelten die 32-Bit-Größengrenze
und Platz für die abschließende Null. Der Adapter ermittelt den aktiven
VFS-Pfad und die lokale Zeit. Rust überträgt die Felder einschließlich
Nanosekunden und akzeptiert die Jahre 1 bis 9999.

[Die Pfadschnittstelle](src/paths.rs) kombiniert Präfix, konvertierten Namen
und Suffix als Bytes. Die äußeren Teile dürfen beliebige Bytes außer Null
enthalten. Der erste Aufruf ermittelt die Länge. Der zweite schreibt genau
diese Nutzbytes ohne Terminator in einen getrennten Puffer. Überlappungen
mit dem Ziel sowie zu kleine Ziele werden vor dem Schreiben abgewiesen.
C++ tauscht die fertige Zeichenkette erst danach gegen die Ausgabe aus.
Diese darf auf der Spielseite auch das Präfix oder Suffix sein.

Auf Baum `3bfd4795` stimmen bei 228 Prüfungen alle 44.304 aufgezeichneten
Bytes mit dem C++-Stand vor der Umstellung überein. SHA-256
`c43d960e7dc6ab6fd3e41e649f00a99d31832b39008cb21095f5bbf67f8365d4`.
Die Fälle umfassen unter anderem eine überlagerte Datei zum 29. Februar 2000
in UTC, nicht darstellbare Größen und identische Ein- und Ausgabepuffer.
16 weitere Prüfungen decken den ABI-Vertrag ab und zeigen, dass Änderungen
an den fünf Rust-Antworten die öffentlichen Ergebnisse beeinflussen.

`20261215T074754.138960Z` bestand in 53,8 s mit 154 C++-, 157 Rust-, acht
Format- und 13 Sanitizer-CTests, 455 Cargo-Tests und 107 Helferprüfungen.
Zwei gesonderte Fixture-Tests waren im Cargo-Lauf ausgenommen.
Der [Spielvergleich](../playtest/README.md#dateioperationen) dauerte 65,9 s,
die Release-Menüprüfung 11,2 s.

## Lesen und Schreiben

Auf Baum `f44f060f` bündelt der [Rust-Kern](../ja2-core/src/fileman/io.rs)
die Prüfung der offenen Kennung, der Zugriffsrichtung und des Puffers.
[`ja2_file_begin_io`](src/io.rs) gibt die geliehenen Adressen aus der
Kennungstabelle nur für einen geplanten Lese- oder Schreibzugriff zurück.
Auch bei null Bytes haben ungültige Kennungen und die falsche Richtung
Vorrang. `ja2_file_finish_io` vergleicht die Antwort des Dateidienstes
in voller Breite und gibt die zu veröffentlichende Anzahl zurück.
Die bisherigen internen Exporte für Zugriffs- und Zählprüfung entfallen.
Die C++-Schnittstelle für das Spiel bleibt erhalten.

C++ setzt den optionalen Ausgabezähler vor dem Sperren auf null und
schreibt ihn bei einem kurzen oder vollständigen Zugriff nach dem
Dateidienst. Das gilt auch, wenn der Zähler im Puffer liegt. Die
rekursive Sperre umfasst den Dateizugriff. Die Rust-Tabellensperre endet
vor dem Aufruf des Dateidienstes. Bei einer Ausnahme oder zu großer
Antwort verwirft die Engine alle Kennungen mit demselben Kontext,
schließt den Dienst einmal und reicht die ursprüngliche Ausnahme weiter.
C++ behält dazu den ursprünglichen `catch` mit `throw;`. Kein Rust-Aufruf
umfasst den Dateidienst oder das Schließen.

`fileman.cycle` kombiniert beide Richtungen mit getrenntem, überlagertem
oder fehlendem Ausgabezähler und fünf Antworten. Neben kurzem und
vollständigem Zugriff prüft es `SIZE_MAX`, die Sollgröße plus 2³² und
eine Ausnahme. Der Dienst öffnet währenddessen eine zweite Kennung und
fragt die Größe ab. Beim Fehler prüft das Schließen die beiden ungültigen
Kennungen und löst selbst eine zweite Ausnahme aus. Der Aufrufer prüft
Typ, Meldung und Identität der ersten Ausnahme. Bei 800 Prüfungen stimmen
alle 3.128 Vergleichsbytes zwischen C++, Rust und Sanitizer überein.
Die 16 Dispatch-Prüfungen umfassen eine erzwungene Ablehnung sowie
abweichende Erfolgs- und Zählwerte.

Der Lauf `20261215T204019.739003Z` mit `--milestone --save-tests` bestand
in 107,0 s mit 301 C++-, 304 Rust-, acht Format- und 14 Sanitizer-CTests,
881 Cargo-Tests und 137 Helferprüfungen. Zwei gesonderte Fixture-Tests
waren im Cargo-Lauf ausgenommen. Ein lokaler Zusatztest unter Linux
beendete einen separaten Thread im Lese- und Schreibdienst mit
`pthread_exit`. Beide Varianten räumten genau einmal auf und gaben die
Sperre frei. Der Beleg liegt in `.local-build/astra-io-630fd9a/abbruch.sh`.

Der Release-Start bis zum Menü bestand auf demselben Baum in 13,4 s
unter `20261215T204548.016702Z`. Die Spielvergleiche und alle vier
Berichte sind in `.local-build/astra-io-630fd9a/auftraege.json` verknüpft.

## Dateien öffnen

Auf Baum `39d1369e` entscheidet der [Rust-Kern](../ja2-core/src/fileman/opening.rs),
ob die Engine das erste Zeichen des Profilnamens lesen soll. Er wählt
den Suchweg und vergibt die Kennung erst nach der Rückkehr aus dem
Dateidienst. Bei verschachteltem Öffnen zählt der dann aktuelle Stand.
C++ hält den 64-Bit-Zähler unter seiner rekursiven Sperre und übernimmt
von [Rust](src/registry.rs) die Kennung und den neuen Zählerstand.
Die externe Schnittstelle bleibt unverändert. `ja2_file_publish` ersetzt
intern `ja2_file_register`.

Bei einem unvollständigen Zeigerpaar bleibt der Stand erhalten.
Scheitert das Eintragen wegen Speichermangels, ist eine Kennung verbraucht.
C++ räumt einen bisher unbekannten Kontext auf und behält bei einem
bekannten Kontext die alten Kennungen. Der [Spielbeobachter](../playtest/file_registry_calls.h)
führt die Zählerfolge ab eins und die Tabelle unabhängig nach.
Speichermangel gilt im Spielvergleich als Fehler.

Im Test `fileman.open_cycle` stimmen bei 25 Prüfungen alle 88 Bytes.
Der Sonderfall beginnt zwei Werte vor dem 32-Bit-Umlauf. Vier bereits
zugelassene Öffnungen kehren in umgekehrter Reihenfolge zurück.
Sie ergeben `0xfffffffe`, `0xffffffff`, null und eins. Beim Duplikat
bleibt der alte Eintrag erhalten. Ein neuer Aufruf nach Erreichen
der Grenze scheitert noch vor dem Dateidienst. Die künstliche
Zählerposition gibt es nur in diesem Test. Der normale Spielweg ist
kein Nachweis für diese Grenze.

Die 27 Dispatch-Prüfungen zur Tabelle ändern unter anderem die aktuelle
und die nächste Kennung unabhängig. Ein weiterer lokaler Test
(`.local-build/astra-open-f44f060f/allocation.sh`) simuliert das Scheitern
einer C++-Knotenallokation und die entsprechende Rust-Fehlermeldung
am ABI. Er prüft auch einen weiteren Fehler beim Aufräumen und den
Schutz gemeinsam genutzter Kontexte. Der Rust-Kern prüft den
Einfügefehler separat. Reale Speicherknappheit und ihr Zusammentreffen
mit einer doppelten Kennung sind nicht abgedeckt.

`20261215T205011.535124Z` bestand in 138,2 s mit 302 C++-, 305 Rust-,
acht Format- und 15 Sanitizer-CTests, 886 Cargo-Tests und 138
Helferprüfungen. Zwei gesonderte Fixture-Tests waren ausgenommen.
Der Release-Start bis zum Menü bestand auf demselben Baum in 13,6 s
unter `20261215T205535.511965Z`. Die [Spielvergleiche](../playtest/README.md#dateioperationen)
und die beiden anderen Berichte sind in
`.local-build/astra-open-f44f060f/auftraege.json` verknüpft.

## Dateiabfragen

Auf Baum `b53ea42d` übernehmen [Rust](../ja2-core/src/fileman/query.rs)
und [die Brücke](src/query.rs) den gemeinsamen Ablauf von `FileReadLine`,
`FileSeek`, `FileGetPos`, `FileGetSize` und `FileCheckEndOfFile`.
`ja2_file_query` löst die Kennung einmal auf und gibt einen unmittelbaren
Rückgabewert oder einen Auftrag mit den geliehenen Adressen zurück.
Bei Seek enthält er Abstand und Ursprung. Für die anderen Abfragen
entscheidet `ja2_file_query_result` anhand der ungekürzten Messwerte
über das Ergebnis oder das Lesen einer Zeile. Die separate Größenabfrage
über einen Dateinamen verwendet weiterhin `ja2_file_size`.

C++ hält die rekursive Sperre, ruft die Dienste auf und reicht Ausnahmen
weiter. Rust hält während dieser Aufrufe keine Sperre oder Referenz auf
die Daten des Dateidienstes. Die bereits ermittelten Adressen müssen
wie bisher bis zum Ende der laufenden Abfrage gültig bleiben.

`fileman.query_cycle` prüft die tatsächliche Reihenfolge von Positions-
und Größenabfrage unter Clang 23 auf Linux x86-64. Die C++-Referenz
schreibt diese Reihenfolge im Vergleichsausdruck nicht plattformübergreifend
vor. Weitere Fälle prüfen große 64-Bit-Werte, acht Ausnahmen und eine
geschriebene Zeile trotz negativer Rückgabe. Bei einem Wiedereintritt
schließt der Test die ursprüngliche Kennung und vergibt sie für ein
zweites Objekt erneut. Beide Objekte leben bis zum Testende. Die
laufende Abfrage verwendet das erste Objekt, die nächsten das zweite.
Alle 1.076 Bytes stimmen bei 96 Prüfungen überein. Die 17 Dispatch-
Prüfungen umfassen auch das Umleiten einer Positions- auf eine Größenabfrage.

`20261215T205914.171781Z` bestand in 143,3 s mit 303 C++-, 306 Rust-,
acht Format- und 16 Sanitizer-CTests, 893 Cargo-Tests und 139
Helferprüfungen. Zwei gesonderte Fixture-Tests waren ausgenommen.
Die vom Clang-Präprozessor mit ausgeschaltetem FileMan-Schalter
erzeugte C++-Quelle war vor und nach dem Schritt bytegleich.
Die [Spielvergleiche](../playtest/README.md#dateioperationen)
umfassen Postfach und A9 mit einem dokumentierten Zeitablauf im
ersten A9-Versuch. Der Release-Start bis zum Menü bestand auf demselben
Baum in 13,8 s unter `20261215T210612.744993Z`.

## Dateisuche

Auf Baum `a7679fcb` entscheidet der [Rust-Kern](../ja2-core/src/fileman/search.rs)
bei `GetFileFirst` und `GetFileNext`, wann die aktuelle Aufzählung erhalten
bleibt, neu beginnt oder weiterläuft. Er prüft für den Eintrag die Größe
und den Platz für den Namen einschließlich Abschlussnull. C++ bedient den
VFS-Iterator, ermittelt die Attribute und prüft das Kopieren. Bei
`SoundFileExists` steuert Rust die Reihenfolge MP3, Ogg und WAV. Ohne
Treffer erhält der Aufrufer bei ausreichendem Platz den WAV-Pfad und
`FALSE`. Die öffentlichen C++-Signaturen bleiben erhalten. Intern ersetzen
`ja2_file_find` und `ja2_file_sound_search` die bisherigen Einzelfunktionen
`ja2_file_entry` und `ja2_file_extension`.

Bei 81 Prüfungen stimmen alle 15.352 Bytes einschließlich der Zielpuffer
überein. Dazu gehören die unterbrochene Aufzählung, die Attribute und
lange Namen mit und ohne Treffer. 22 Prüfungen zur Weiterleitung belegen
unter anderem, dass der Adapter auf eine geänderte Größe und eine
andere Endung reagiert. Die Dateipfade bleiben mit 44.304 gleichen
Bytes separat geprüft.

Der Gesamtbericht `20261215T211333.027611Z` umfasst 304 C++-, 307 Rust-,
acht Format- und 17 Sanitizer-CTests, 898 Cargo-Tests und 140 Helferprüfungen
in 77,8 s. Zwei separate Fixture-Tests waren ausgenommen. Der Release-Start
bis zum Menü bestand in 13,6 s unter `20261215T212037.158739Z`. Die
[Spielvergleiche](../playtest/README.md#dateioperationen) belegen beide
Funktionen. Größen- und Kapazitätsgrenzen decken die gezielten Tests ab.
