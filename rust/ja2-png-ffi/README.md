# PNG und JPC

Der [Adapter](../../patches/rust-png-jpc-b465.patch) schaltet mit
`P710_RUST_PNG` die JA2-spezifische Prüfung und Umwandlung von
PNG-Einzelbildern und den Bildern eines JPC-Archivs um. Der
[Rust-Spielbuild](../README.md#das-spiel-mit-rust-bauen) aktiviert
den Schalter. In CMake bleibt die Vorgabe aus.

## Zuständigkeiten

- [ja2-formats](../ja2-formats/src/png.rs) prüft Signatur und IHDR vor
  libpng. Erlaubt sind 8 Bit je Kanal, positive Abmessungen bis 65.535
  und eine veröffentlichte Größe bis `UINT32_MAX`. RGB ergibt zwei
  Ausgabebytes je Pixel, RGBA vier und ein Palettenindex eines.
- libpng dekodiert die Pixel und prüft Prüfsummen. Anschließend prüft
  Rust die Chunkgrenzen bis zum ersten IEND und höchstens ein oFFs
  mit zwei vorzeichenbehafteten 16-Bit-Koordinaten. Die Einheit
  ändert die Koordinaten nicht.
- Der Index null steht beim Erzeugen eines ETRLE-Bildes für Transparenz.
  Läufe enden nach spätestens 127 Pixeln, jede Zeile endet mit null.
  RGB-Tripel verwenden die [RGB565-Konvertierung](../ja2-core/src/palette.rs).
  C++ kopiert RGBA und verarbeitet abweichende Farbmasken.
- Dateizugriff, 7z, Reihenfolge und Zusammenbau der Bilder, XML-Überlagerung,
  Speicherbesitz und Veröffentlichung des fertigen Bildes bleiben in C++.

## Schnittstelle

Die [drei Exporte](src/lib.rs) leihen initialisierte Bytes jeweils aus
einer lebenden Allokation. Die Eingabe bleibt während des Aufrufs stabil.
`ja2_png_header` liefert Breite, Höhe und Kanalzahl, `ja2_png_offsets`
den Versatz. `ja2_png_frame` erwartet einen Kanal für ETRLE oder drei
für RGB565. Ein Nullziel mit Größe null fragt die Ausgabelänge ab.
Beim Schreiben muss das initialisierte Ziel exklusiv verfügbar,
getrennt von der Quelle und exakt passend sein. Ein Fehler liefert
Status 1 mit leeren Ergebnisfeldern und unverändertem Ziel. Bei
Erfolg ist der Status null. Keine Zeiger bleiben gespeichert.

## Vergleich

```sh
python3 -B rust/parity.py png
python3 -B rust/parity.py png --milestone --vfs-reference --save-tests
```

Der ursprüngliche C++-Lader und beide integrierten Varianten bestanden
je 3.005 Prüfungen. Hinzu kommen 16 ABI- und 43 Aufrufprüfungen im
Rust-Build. Der reine Rust-Test liest 4.096 Zweizeilenmuster mit dem
STCI-Dekoder zurück.

Der [VFS-Vergleich](../playtest/png_vfs.py) verwendet eigene PNGs,
STIs und JPC-Archive. Bei Vorrang der losen Mod-Dateien stimmten 56.186
Bytes überein, bei Vorrang des Archivs 56.174. Je Reihenfolge wurden
70 Bilder angenommen, sechs abgelehnt, elf verwaltete Flächen und zehn
Videoobjekte geprüft. Die vier erwarteten Ablehnungen unter 131
Versatzprüfungen betreffen absichtlich zu große Koordinaten. Das
Vorgängerbild blieb nach einem Ladefehler erhalten.

## Spielpfad

Auf Baum `fed31e86` lud das englische Hauptmenü einen Hintergrund in
1.024 × 768 und ein RGBA-Logo in 320 × 207. Die zweite Probe ersetzte
das Logo über ein privates Benutzerprofil durch ein indiziertes
JPC-Bild in 160 × 48. Die XML-Koordinaten (−3, 11) überschrieben die
PNG-Koordinaten (−7, 9). Die Bilddaten, die verwalteten Flächen und
je vier vollständige Zeichenpuffer mit zusammen 7.395.840 Bytes
stimmten pro Variante überein. Alle vier Spiele endeten regulär.
Das lokale Ergebnis liegt in
`.local-build/astra-png-sol/run-zsk951ee/result.json`.
Für JPC ist dies eine künstliche Mod-Variante. Im regulären englischen
Menü wurde kein JPC geladen.
