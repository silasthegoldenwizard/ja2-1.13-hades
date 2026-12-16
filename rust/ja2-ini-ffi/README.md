# INI-Leseregeln

`P710_RUST_INI` aktiviert zehn Funktionen für [CIniReader](../../patches/rust-ini-b465.patch),
vier für [Startoptionen und Anzeige](#startoptionen-und-anzeige)
und zwei für den [VFS-Profilaufbau](#vfs-profilaufbau).
Die [Wertregeln](../ja2-formats/src/ini.rs) haben keine VFS-Abhängigkeit.
Für die acht Wertregeln gibt das [FFI](src/lib.rs) jeweils ein `Ja2IniResult` mit Entscheidung,
Status und Diagnoseflag zurück. Die Engine verwirft ungültige Antworten
vor der Übernahme. Der unveränderte C++-Zweig bleibt separat baubar.

- Die vier Zahlenfunktionen entscheiden zuerst über die Untergrenze.
  Auch bei vertauschten Grenzen und NaN gilt die originale Vergleichsfolge.
  C++ übernimmt das ausgewählte Argument direkt, einschließlich negativer Null.
- VFS erkennt die Schreibweisen von `true` und `false`. Rust wählt den
  Rückgabewert und entscheidet bei fehlenden oder ungültigen Werten,
  ob eine Meldung entsteht. C++ formatiert sie und verwaltet den Stapel.
- Der einfache Konstruktor ersetzt für `.Override` nur die letzte Erweiterung
  nach dem letzten Pfadtrenner. Der zweite Konstruktor überspringt diesen
  Schritt. VFS stellt die Profile bereit. Rust bestimmt die Reihenfolge
  beim Zusammenführen. C++ registriert die betreffenden Dateien.
- Die Zielkapazität zählt Bytes einschließlich NUL. Auch bei abgeschnittenem
  UTF-8 bleibt die Bytefolge erhalten. Die allokierende Variante liefert
  weiterhin 255 Byte im Eigentum des Aufrufers.
- Listen belegen höchstens 512 initialisierte Bytes bis einschließlich der
  ersten Abschlussnull. Der Aufrufer gewährt für diesen Teil exklusiven
  Schreibzugriff. Nach vollständiger Prüfung entfernt Rust ASCII-Leerzeichen
  und trennt am Komma. Leere Felder bleiben erhalten. Die [Zahlenlisten](#zahlenlisten)
  behalten gültige Präfixe und die angehängte Null beim ersten Fehler. Kein Zeiger wird gespeichert.

## Vergleich

```sh
python3 -B rust/parity.py ini
python3 -B rust/parity.py ini --milestone --vfs-reference --save-tests
python3 -B rust/playtest.py gesamt --mail --rust-calls
```

Der native Vergleich umfasst 85 ursprüngliche Prüfungen, 6.045 ABI-Fälle
und zehn beobachtete Funktionen. Veränderte Rückgaben prüfen unter anderem
Grenzen, Zahlendarstellung, Fehlerfortsetzung und die Ablehnung inkonsistenter Listen.

Der [VFS-Vergleich](../playtest/ini_vfs.py) bindet den [Prüfeinstieg](../playtest/ini_vfs.cpp)
mit den Spielobjekten. Sechs unabhängige Prozesse je Variante prüfen
lose Dateien, Archiv, Mod, Benutzerprofil und getrennte Herkunft der
Hauptdatei und ihrer Überlagerung. Das Soll je Profil umfasst 204 Einträge,
darunter 27 Meldungen mit Reihenfolge und Stapelhöhe. Die Prüfsummen
stammen aus der C++-Referenz vor der Umstellung. Pro Profil sind die
185 Aufrufe der Wertregeln und 44 oder 48 Schritte der Profilwahl im
Rust-Build zu prüfen. Alle drei Varianten stimmten auf Baum `d7c4b531` überein.

Die Tests betreffen die JA2-Leseregeln und die Profilwahl.
Sie belegen keinen vollständigen Ersatz des VFS-Parsers oder die
Kompatibilität beliebiger Mod-Dateien.

## Startoptionen und Anzeige

Der [Rust-Kern](../ja2-formats/src/ini/runtime.rs) erkennt die
Startoptionen und unterscheidet Hilfe, Profilprüfung, Verzeichnisse,
Ton, Fenstermodus und Schlüssel-Wert-Paare. Er liefert die Positionen
von Schlüssel und Wert als Byteindizes der ursprünglichen Eingabe.
Bei `--`, `-` und `/` zählt das erste Gleichheitszeichen oder der
erste Doppelpunkt nach dem Präfix. Weitere Trennzeichen bleiben im Wert.
Die Reihenfolge wiederholter Optionen, die originale Kommandozeile,
unbekannte Schreibweisen und die Diagnose bei fehlenden Verzeichnissen
bleiben erhalten. Bei einem doppelten Eintrag ohne Folgewert wird zuerst
der fehlende Wert gemeldet.

Die [Schnittstelle](src/runtime.rs) liest nur die während des Aufrufs
initialisierten, unveränderlichen Bytes einer zusammenhängenden
Zeichenkette. Sie speichert keine Zeiger. Die Anzeigeeinstellungen
prüfen die 64-Bit-Werte aus dem VFS vor jeder Verengung. Die
[Spielanbindung](../../patches/rust-runtime-options-b465.patch)
verwendet `P710_RUST_INI`. C++ verwaltet Argumentliste, Pfade,
Zeichenketten und Listen, meldet Fehler und liest die Einstellungen.
Die Berechnung der [Auflösung](../ja2-blit-ffi/README.md#auflösung-und-spielschleife)
erfolgt weiterhin unter dem getrennten Schalter `P710_RUST_VIEWPORT`.

2.090 gemeinsame Prüfungen umfassen unter anderem 196 geordnete
Argumentpaare, leere Werte, Nullzeiger, lange und nicht UTF-8-kodierte
Eingaben. Die vollständigen Ergebnisfelder und Diagnosen ergeben
14.370 gleiche Bytes mit SHA-256
`c0b7fb207f1c11bb2b83831074a52c41ee3694fc164b5124105cc4b06f788b93`.
Die zusätzliche Referenzprobe `.local-build/astra-options-8ed0c582/reference.py`
verwendet die vorherige Fassung von `ParseNativeOptions`. Sie erkannte
acht Mutationen. Der native Vergleich umfasst auch 158 ABI-Prüfungen
und 16 Prüfungen für den Aufruf und die Übernahme der Rückgaben.

Auf Baum `f5b19a0b` bestand die Komponentenabnahme
`20261216T042834.355148Z` in 116,2 s mit 396 C++-, 400 Rust-, acht
Format- und acht Sanitizer-Tests. Dazu kamen 1.117 Cargo-Tests,
zwei separate Fixturetests und 182 Helferprüfungen. Die sechs INI-Profile
sind jeweils mit allen drei Varianten abgedeckt. Die zusätzlichen
[Startprofile](../playtest/README.md#startoptionen-und-anzeige) prüfen
die vier neuen Exporte bis zur Videokonfiguration oder zur Diagnose.

## Profilwahl

Der [Profilablauf](../ja2-formats/src/ini/layers.rs) entscheidet für
beide Konstruktoren über Einzelzugriff, rückwärtigen Profilindex,
Fortsetzung nach einem Fehler und die abschließende Override-Suche.
Auch der zweite Konstruktor mit Argument `FALSE` überspringt die
Override-Datei. Registrierte, in allen Profilen fehlende Dateien
gelten weiterhin als erfolgreich verarbeitet.

Bei einem gemeldeten Lesefehler setzt der erste Konstruktor das
Zusammenführen fort. Der zweite fragt die verbleibenden Profile noch
nach der Datei, ruft aber den Parser nicht mehr auf. Der Status bleibt
in beiden Fällen negativ. Die Tests erzwingen diesen Fehler direkt an
der ABI. Weitere Gegenproben ändern den Profilindex, überspringen
die Override-Datei und liefern eine ungültige Aktion.

C++ behält die VFS-Zeiger, die Dateisuche und den Eigenschaftsspeicher.
Die sechs VFS-Fälle laufen mit getrennten Prozessen und denselben
Sollbytes für C++ ohne Rust, die Variante mit Rust-SLF und die
Variante mit Rust-SLF und Rust-INI. Bei drei Profilen sind 44 Schritte
der Profilwahl nötig, bei vier Profilen 48.

Der vollständige Vergleich dauerte 33,0 s mit 209 C++- und 211 Rust-CTests,
8 Formatprüfungen, 5 Prüfungen mit C++-Sanitizern, 623 Cargo-Tests,
zwei separaten Fixture-Tests und 119 Python-Tests.
Der Spielstandvergleich dauerte 63,1 s und der Release-Menütest 13,0 s.

## Zahlenlisten

Der [Listenkern](../ja2-formats/src/ini/numbers.rs) verarbeitet die durch
NUL getrennten Felder bis zum ersten Konvertierungsfehler. Der
[Adapter](src/numbers.rs) erhält 512 initialisierte Bytes als Wert und
liefert bis zu 256 Wörter, Anzahl, Meldeflag und Status. C++ übernimmt
die gültigen Werte. Bei einem ungültigen Feld ergänzt der vorhandene
Fehlerpfad eine Null und schreibt die Meldung. Ein fehlerhaftes ABI-Paket
bricht vor dem Leeren des Zielvektors ab.

Auf Linux x86-64 verwenden beide Wege dieselbe libc und dieselbe
Locale. Für die Semantik von `std::stoi` und `std::stof` ruft Rust
`strtol` zur Basis zehn und `strtof` auf. Die Konvertierung akzeptiert
ein gültiges Präfix und erhält das vorherige `errno` bei fehlerfreiem
Bibliotheksaufruf. Die getestete ABI setzt 64-Bit-`long`, `ERANGE` 34
und den threadlokalen Zugriff der glibc voraus.

1.162 zusätzliche native Fälle prüfen unter anderem Leerfelder, Präfixe,
Überläufe, negative Null, NaN, Unendlich, die vollständige Ausgabe
einschließlich unbenutzter Wörter und `errno`. Fünf zusätzliche
Aufrufe testen die Übernahme veränderter Werte und Fehlerantworten.

Der vollständige Vergleich dauerte 110,8 s mit 209 C++- und 211 Rust-CTests,
8 Formatprüfungen, 5 Prüfungen mit C++-Sanitizern, 634 Cargo-Tests,
zwei separaten Fixture-Tests und 119 Python-Tests.
Der Spielstandvergleich dauerte 73,8 s und der Release-Menütest 13,9 s.

## VFS-Profilaufbau

[Die Zustandsübergänge](../ja2-formats/src/ini/mount.rs) wählen nach
jedem Leseergebnis die nächste Konfigurationsdatei, das Profil und den
Speicherort. Ein zweites Schreibprofil löst die bisherige Diagnose aus.
Fehlt das Schreibprofil, folgt nach dem letzten Speicherort das implizite
Profil `P710_NATIVE_PROFILE`. Die zweite Funktion prüft virtuelle Namen
als Bytefolgen. Ein führender Schrägstrich, ein führender Rückstrich oder
ein Doppelpunkt hat Vorrang vor einem vollständigen `..`-Pfadbestandteil.
Beide Trennzeichen gelten auch mitten im Namen.

Der [Adapter](../../patches/rust-ini-mount-b465.patch) behält die
VFS-Objekte, die Konfigurationswerte und die Dateioperationen. Er prüft
die phasenabhängigen Antworten und Iteratorgrenzen. Die physische
Wurzelprüfung und die Einbindung selbst laufen weiter in C++.
Das [FFI](src/mount.rs) übernimmt nur vier Zustandsbytes oder eine
geliehene Bytefolge mit Länge. Es speichert keinen Zeiger.

Auf Baum `40950be5` prüfen 2.810 Namen und 13 Konfigurationen unter
anderem die Profilposition, mehrere Orte im letzten Profil, die
Fehlerreihenfolge und einen simulierten Fehlschlag beim zweiten von
drei Leseaufrufen. Der native Vergleich fängt vor der VFS-Einbindung
die Profilwerte und Speicherorte ab und gibt dort `false` zurück.
Die 76.421 Prüfbytes stimmen auch mit den unveränderten C++-Funktionen
des Vorgängers `f5b19a0b` überein. Zehn private Mutationen wurden erkannt.
Hinzu kommen 26.478 ABI-Prüfungen und 39 Prüfungen der Rückgabeübernahme.

Die [Spielprobe](../playtest/README.md#vfs-profilaufbau) belegt die
erfolgreiche Einbindung. Komponentenbericht `20261216T044312.685275Z`
mit 397 C++-, 403 Rust-, acht Format- und elf Sanitizer-Tests in
105,9 s. Dazu kommen 1.124 Cargo-Tests, zwei separate Fixturetests und
183 Helfertests. Der lokale Originalvergleich liegt unter
`.local-build/astra-mount-f5b19a0b/reference.py` und `ref.log`.
