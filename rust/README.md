# Hades Core in Rust

Die Rust-Tests laufen direkt nach dem Klonen. Für das vollständige Spiel
brauchst du zusätzlich den unten beschriebenen C++-Quellstand und eigene
Spieldaten.

[English quick start](../docs/RUST-PORT.md) · [Projektziel](ZIEL.md) · [Arbeitsstand](WEITERARBEIT.md)

## Tests im frischen Klon

Wechsle ins Stammverzeichnis des Projekts. Auf Linux x86-64 brauchst du
Rust ab 1.85, Cargo, Python 3, einen C-Compiler und die Entwicklungsdateien
von zlib. Cargo lädt bei Bedarf die in [Cargo.lock](Cargo.lock) festgelegten
Abhängigkeiten.

```sh
cargo test --manifest-path rust/Cargo.toml --locked --workspace
python3 -B -m unittest discover -s rust -p 'test_*.py'
sha256sum --check --quiet rust/PATCHES.sha256
```

Zwei Vergleichstests für [SLF](compare.sh) und [STCI](ja2-stci-ffi/README.md)
bleiben ohne zusätzliche Testdaten und C++-Referenz aus. Der letzte Befehl
prüft die [228 Patches vom 16. Dezember 2026](PATCHES.sha256) in der
Reihenfolge der Integration. Bei Erfolg bleibt die Ausgabe leer.

## Wo liegt was?

| Aufgabe | Einstieg |
| --- | --- |
| Spiellogik, Uhren und Beleuchtung | [ja2-core](ja2-core/src/lib.rs) |
| Dateien, Bilder und Text | [ja2-formats](ja2-formats/src/lib.rs) |
| C++ und Rust verbinden | [Adapter im Workspace](Cargo.toml) und [CMake-Module](cmake/) |
| Verhalten vergleichen | [Paritätsprüfung](PARITAET.md) und [Spieltests](playtest/README.md) |

## Aktuellen integrierten Enginebaum erzeugen

Die Integration benötigt `ja2-native-core` mit dem Commit
`b4652956ed9fc9df795d8e3efa22450c0a08d228`. Dieser separate Checkout fehlt im
öffentlichen Repository. Der [öffentliche C++-Stand](../RECONSTRUCTION-MANIFEST.json)
ergibt 1.635 Dateien. Die Integration erwartet 1.891 Eingabedateien.

Wenn dir die Referenz vorliegt, passe den Pfad an und wähle ein neues Ziel.

```sh
python3 -B rust/prepare-current-engine.py \
  --base-repo /pfad/zu/ja2-native-core \
  --output .local-build/hc-engine
```

[Das Skript](prepare-current-engine.py) prüft den Ausgangsstand, die
Patches und den fertigen Baum mit 1.998 Dateien. Dieser eigene Export
dient der Kontrolle. Der Spielbuild verwaltet seinen Quellbaum selbst.

## Das Spiel mit Rust bauen

In der vorbereiteten Entwicklungsumgebung DEB13-JA2 verwendet
[build.py](build.py) die [lokalen Abhängigkeiten und den Buildcache](PARITAET.md#voraussetzungen-und-wiederverwendung).
Der Aufruf aktiviert alle migrierten Gruppen. Die übrigen Teile laufen in C++.

```sh
python3 -B rust/build.py
```

Das Release-Programm liegt unter
`.local-build/current-dev/release-rust/p710_native_game`.
`--debug` baut die Debug-Variante. `--menu` vergleicht das Hauptmenü
unter Xvfb mit der C++-Referenz und braucht das englische Testprofil.

[Integrationsprotokoll vom 16. Dezember 2026](INTEGRATION-20261216.md)
mit den einzelnen Änderungen und den früheren SLF-Vergleichen.
