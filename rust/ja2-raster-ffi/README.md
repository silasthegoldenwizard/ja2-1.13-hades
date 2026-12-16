# PCX und TGA

Der [Rust-Kern](../ja2-formats/src/pcx_tga.rs) verarbeitet die von der
P710-Engine verwendeten Bildvarianten ohne Abhängigkeit von SDL oder dem
Dateisystem. Der [Adapter](src/lib.rs) exportiert vier Funktionen aus
`libja2_raster_ffi.a`. [Raster.cmake](../cmake/Raster.cmake) erzeugt den
C-Header. Der [Engine-Patch](../../patches/rust-pcx-tga-b465.patch) schaltet
die Dateilader mit `P710_RUST_PCX_TGA` um. Die Voreinstellung von CMake
ist `OFF`. Der gemeinsame [Spielbuild](../README.md#das-spiel-mit-rust-bauen)
aktiviert den Rust-Pfad.

## Grenzen der Übergabe

| Funktion | Verhalten |
| --- | --- |
| `ja2_raster_pcx_header` | Prüft 128 Kopfbytes und die Dateigröße. Gibt Breite, Höhe, Zeilenlänge und Größe der kodierten Daten zurück. |
| `ja2_raster_pcx_decode` | Prüft den vollständigen 8-Bit-RLE-Strom für eine Ebene. Ein Nullzeiger mit Länge null fordert nur die Prüfung an. Mit Ziel schreibt die Funktion ausschließlich sichtbare Pixel in Zeilenfolge. |
| `ja2_raster_tga_header` | Prüft 18 Kopfbytes für unkomprimierten Typ 2. Berücksichtigt Kennung und optionale Farbtabelle beim Bestimmen des Bildanfangs. |
| `ja2_raster_tga_row` | Ordnet eine vollständige Zeile gemäß beiden Orientierungsbits an. Bei 24 Bit wird BGR zu RGB, bei 16 Bit bleiben beide Bytes je Pixel erhalten. |

Status `0` bedeutet Erfolg, `1` Ablehnung. Der Aufrufer garantiert für
die Dauer eines Aufrufs lesbare initialisierte Eingaben, beschreibbare
Zielbereiche mit bekannter Kapazität und getrennte Speicherbereiche.
Rust behält keine Zeiger. Zu kurze und zu lange Zeilen, ein RLE-Lauf
über die Zeilengrenze oder zusätzliche Daten im PCX-Strom führen zur
Ablehnung. Füllbytes am Zeilenende zählen zur kodierten Zeilenbreite.

Eine interne Abweichung gibt es beim Ablehnungszeitpunkt. Ein korrekt
aufgebauter PCX-Kopf mit zu kurzer Zeilenlänge oder ohne kodierte
Bilddaten (897 Dateibytes einschließlich Palette und Kennbyte) scheitert
in Rust bereits vor der Reservierung des temporären `PcxObject`. Beide
Lader liefern denselben Fehler und lassen das bisherige Bild unverändert.

C++ öffnet die Datei über FileMan, liest und schließt sie, verwaltet
den Speicher und übernimmt das fertige Bild. Der PCX-Lader validiert
auch beim reinen Lesen der Metadaten den ganzen Strom. Die eigentliche
Dekodierung verwendet einen neuen Puffer. Nach einem späten Fehler
darf er bereits teilweise beschriebene Bytes enthalten. Der TGA-Lader
übernimmt das Bild erst nach der letzten erfolgreichen Zeile. Bei
einem Fehler werden die temporären Daten verworfen und das bisherige
`HIMAGE` bleibt erhalten. Der öffentliche Einstieg `BlitPcxToBuffer`
bleibt in C++, da seine Parameter keine vollständig initialisierte
Eingabe und keine Zielkapazität belegen.

## Reproduktion

Im Projektstamm mit vorbereitetem [Buildsystem](../PARITAET.md) ausführen.

```sh
python3 -B rust/parity.py raster
python3 -B rust/parity.py raster --milestone --vfs-reference --save-tests
python3 -B rust/playtest.py gesamt --mail --rust-calls
```

Der [VFS-Vergleich](../playtest/raster_vfs.py) erzeugt zwei konkurrierende
Bildquellen und prüft beide Prioritäten. Er vergleicht die gelesenen
Dateibytes, Bildfelder, Pixel, PCX-Paletten und verwalteten Ausgabeflächen
einschließlich Zeilenfüllung. Eine beschädigte Datei mit Vorrang muss
scheitern, auch wenn die andere Quelle ein gültiges Bild enthält. Die
erste Zeile und die PCX-Palette des unvollständigen Bildes weichen vom
bestehenden Bild ab. Ein versehentliches frühes Überschreiben verändert
dadurch die erwarteten Bytes. `--vfs-reference` wiederholt beide Fälle
mit ausgeschalteten Rust-Schaltern.

## Prüfergebnisse auf c0922eed

- Die neuen Tests wurden auch gegen die ursprünglichen PCX- und
  TGA-Objekte des Vorgängers `d3ac1b5b` gelinkt. Die 1.046 Lade- und
  Besitzprüfungen lieferten dort und in allen Varianten des neuen Baums
  den Digest `4690944214676645555`. Der reine C++-Bau bestand jeweils
  1.640 Flächenprüfungen. Mit eingeschaltetem Rust-STCI kamen vier hinzu.
  Die Rust-Bildlader bestanden zusätzlich 25 ABI-Prüfungen und 31 Prüfungen
  des Aufrufpfads einschließlich erzwungener Fehler.
- Eine lose Datei mit Vorrang ergab 11.951 Vergleichsbytes, ein vorrangiges
  Archiv 11.921. Je Fall waren die Bytes beim Vorgänger, beim reinen
  C++-Spielbau sowie bei ausgeschaltetem und eingeschaltetem Bildschalter
  identisch. Auf der Rust-Seite gab es je Fall acht PCX-Kopfprüfungen,
  13 PCX-Dekoderaufrufe, sieben TGA-Kopfprüfungen und acht TGA-Zeilen.
  Drei PCX-Ströme und drei TGA-Köpfe wurden jeweils wie erwartet abgelehnt.
- Die lokalen Berichte liegen unter `.local-build/current-dev/reports/`.
  `20261215T022900.334217Z` enthält den Vorgängervergleich mit den
  neuen nativen Tests, `20261215T023136.431066Z` die reine C++-Probe
  und `20261215T023350.132708Z` die vollständige Abnahme mit beiden
  Spielvarianten, VFS, Spielständen und nativen Sanitizern.

## Spielpfad

Der unabhängige Vergleich benutzt das englische Profil und wechselt
nur `P710_RUST_PCX_TGA`. Sechs PCX-Ladevorgänge für Karte,
Schwierigkeitsdialog, Laptop und Popup-Hintergrund ergaben 3.603.861
gleiche Dateibytes, 4.026.328 gleiche Indizes, 9.216 gleiche Palettenbytes
und 6.283.872 gleiche Flächenbytes. Je Ladevorgang führte Rust eine
Kopfprüfung, eine Prüfung des Datenstroms und eine Dekodierung aus.
Beim Zeichnen stimmten 107.512 Zielbytes im Schwierigkeitsdialog und
1.848.960 auf der Karte einschließlich Zeilenfüllung überein. Drei
Versuche, die 16-Bit-Desktopfläche als indizierte Quelle zu verwenden,
scheiterten in beiden Varianten ohne Änderung des Ziels. Im regulären
Spielweg wurde kein TGA geladen. Die TGA-Nachweise stammen aus den
synthetischen Tests. Die lokalen Belege stehen in
`.local-build/astra-raster-sol/PRUEFUNG.md`.

Das Release-Spiel mit allen 16 Schaltern verlinkte auf 62 ABI-Funktionen
in 34 aufrufenden Spielobjekten. Der zweite Link war bytegleich und
die Menübilder stimmten mit der C++-Referenz überein. Die lokalen
Berichte zum [Gesamtvergleich](../playtest/README.md#gesamtvergleich)
und Release-Start liegen in `.local-build/current-dev/reports/` unter
`20261215T023548.124322Z` und `20261215T023700.296252Z`.
