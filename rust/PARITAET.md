# C++ und Rust vergleichen

Mit [parity.py](parity.py) prüfst du eine Funktionsgruppe in beiden
Varianten. Für den Einstieg genügt ein einzelner Vergleich. Die folgenden
Befehle laufen im Projektstamm von DEB13-JA2.

| Ziel | Befehl |
| --- | --- |
| Paletten und Beleuchtung prüfen | `python3 -B rust/parity.py palette` |
| Zusätzlich die Spielstandtests ausführen | `python3 -B rust/parity.py palette --save-tests` |
| Meilenstein mit Spielbuilds, Formatprüfungen, Sanitizern und Spielstandtests | `python3 -B rust/parity.py palette --milestone --save-tests` |
| Alle verfügbaren Profile und Optionen anzeigen | `python3 -B rust/parity.py --help` |

## Voraussetzungen und Wiederverwendung

Du brauchst die [separate C++-Referenz](README.md#aktuellen-integrierten-enginebaum-erzeugen)
unter `~/workspace/ja2-native-core`, die lokalen Bibliotheken unter
`~/workspace/ja2-build-deps/` und den vorbereiteten Cargo-Cache.
Zum Werkzeugbestand gehören Clang 23, CMake, Ninja, Cargo, Corrosion,
cbindgen und die Binutils.

[Der Helfer](parity_cache.py) sperrt `.local-build/current-dev/` für
einen Lauf. Er prüft die Patches und den Quellbaum und verwendet getrennte
Buildverzeichnisse für C++, Rust, Sanitizer und Formate. Bearbeite
`source/` dort nie von Hand. Nutze für Entwürfe eine eigene Kopie.

## Vergleich mit dem Original

1. Halte Revision, Patches, Eingaben, Compileroptionen und tatsächlich
   verlinkte Objekte der [unabhängigen Referenz](ZIEL.md#f03-unabhängige-originalreferenz)
   fest. Prüfe, dass die ursprüngliche Berechnung ohne Rust auskommt.
2. Beim Einzelvergleich wechselt genau ein Schalter. Bei `palette` ist es
   `P710_RUST_PALETTE`. Alle übrigen Rust-Gruppen bleiben auf beiden Seiten
   aktiv. Der [Gesamtvergleich](playtest/README.md#gesamtvergleich) schaltet
   alle Gruppen gemeinsam aus und ein.
3. Belege die tatsächlichen Aufrufe. Vergleiche bei gleichen Eingaben
   Rückgaben, Zustandsänderungen und deterministische Ausgaben bytegenau.
   Prüfe mit einer gezielten Abweichung, dass der Test sie erkennt.
4. Halte Abweichungen und ungeprüfte Fälle im Bericht fest. Prüfe
   Spielverhalten, Spielstände und Mods gesondert nach den
   [vier Nachweisstufen](ZIEL.md#woran-wir-fortschritt-erkennen).

## Spielstandtests

`--save-tests` ergänzt in diesem Stand 27 Tests je Variante.
Der [Spieltest](playtest/README.md) prüft zusätzlich das wechselseitige
Laden in neuen Prozessen.

### Unterbrochenes Speichern

Prüfe bei einer Unterbrechung, welche Fassung der Hauptdatei und der
Begleitdatei zusammen lesbar bleibt. Der [Prüfplan für F01](PARITAET-20261216.md#unterbrochenes-speichern)
beschreibt die offenen Fehlerfälle.

### Abgelehntes Laden

Vergleiche bei einem Ladefehler auch die laufende Partie vor und nach dem
Versuch. Der [Prüfplan für F02](PARITAET-20261216.md#abgelehntes-laden)
erfasst dabei Änderungen, die schon vor dem ersten Lesezugriff passieren.

## Berichte und Erweiterung

Jeder Vergleich schreibt `BERICHT.md`, `bericht.json` und Einzelprotokolle
nach `.local-build/current-dev/reports/<UTC-Zeit>/`. Die Kurzfassung nennt
Ergebnis und Grenzen. Die JSON-Datei enthält Befehle, Git-Stand,
Prüfsummen und Testauswahl.

[Alle Profile, Messungen und Prüfkriterien vom 16. Dezember 2026](PARITAET-20261216.md)

## Timer-Fristen

`python3 -B rust/parity.py timer` prüft Wartezeiten und Folgefristen
gegen eine [unabhängige Rechnung](PARITAET-20261216.md#timer-fristen).

## Timer-Verbraucher

`python3 -B rust/parity.py timer --milestone` prüft zusätzlich mit einem
[privaten Testprogramm](PARITAET-20261216.md#timer-verbraucher), wie
`ApplyPulse` die Zeitimpulse verarbeitet.
