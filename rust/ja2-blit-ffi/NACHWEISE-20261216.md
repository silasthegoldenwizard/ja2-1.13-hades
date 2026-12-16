# RGB565-Kopie im nativen Spielbuild

DEB13-JA2, Linux x86-64, Branch `codex/slf-reader`, Basis
`67d21eac545ff76245cd5e7cd9d4527e95925caf` (M3 und Blitter-Pilot).
Der [Engine-Patch](../m3-blit-engine.patch) ändert nur
`tests/native-core/CMakeLists.txt` und `sgp/NativeRawBlitters.cpp`
im rekonstruierten Baum nach M2.

Mit **`P710_RUST_BLIT=ON`** ruft `Blt16BPPTo16BPP` für die einfache
Rechteckkopie Rust auf, wenn `sgp::BackgroundBufferView` beide Basiszeiger
kennt. Dazu gehören gesperrte 16-Bit-Oberflächen sowie eigene Hintergrund-
und Z-Puffer. Bei unbekannter Quelle oder unbekanntem Ziel bleibt die
gesamte Kopie in C++. Eine Ablehnung aus Rust ist endgültig.

Der Schalter ist standardmäßig aus und unabhängig von `P710_RUST_SLF`.
Die CMake-Module [Blit](../cmake/Blit.cmake) und [Slf](../cmake/Slf.cmake)
importieren mit Corrosion jeweils genau ihr Crate. cbindgen erzeugt
`ja2_blit.h` im Build-Verzeichnis. Ohne beide Optionen benötigt der
Spielbuild keine Rust-Werkzeuge.

Andere Kopiermodi bleiben unverändert. Insbesondere leitet
`TileEngine/Render Dirty.cpp` den gleichnamigen Aufruf unter Linux per
Makro an `sgp::CopyBackgroundBuffers` weiter. Dort gelten eigene Regeln
für Clipping und Überlappungen.

## C-ABI und Speicher

`ja2_blt16_to_16` erhält Ziel- und Quellzeiger mit je einer `Ja2BlitRegion`
sowie Breite und Höhe. Koordinaten und Abmessungen zählen Pixel, `pitch` und
`bytes` zählen Bytes. Bei registrierten Puffern liefert `sgp::BackgroundBufferView`
die tatsächliche Breite, Höhe, Zeilenlänge und Kapazität. Für freie Puffer ist
`surface_pitch` null.

Der Aufrufer garantiert für jede Kopie ausreichend initialisierten Speicher
einschließlich der Zeilenabstände und exklusiven Zugriff auf die betroffenen
Bereiche. Das Ziel muss beschreibbar sein. Rust speichert keine Zeiger.
Die Prüfung beider Bereiche erfolgt vor dem ersten Schreiben. Überlappungen
werden wie bei P710 einschließlich der Abstände zwischen Zeilen geprüft.
Disjunkte Bereiche derselben Allokation sind zulässig. Eine leere Kopie
erfolgt nach der Bereichsprüfung ohne Speicherzugriff. Erfolg liefert 1,
Ablehnung liefert 0 und lässt das Ziel unverändert.

Bei freien Puffern kennt nur der direkte Vergleich die echte Kapazität.
Die ursprüngliche C++-Signatur enthält keine Länge. Auch Zeiger mitten
in einer Allokation gelten als unbekannt. Aus dem angeforderten Rechteck
lässt sich keine Kapazität ableiten. Zu kurze freie Puffer werden nur in
Rust getestet.

## Grenzwerte und alle 65.536 RGB565-Farben

Auf dem gemeinsamen Stand mit Rust-Basis `7659364f` und C++ `b4652956`
prüfen zwei [Rust-Tests](src/lib.rs) die Kopie ohne Engine-Build.
`exact_pitch_and_surface_edges` prüft die exakte Zeilenlänge und die
rechte untere Ecke einer registrierten Fläche mit Zeilenpadding. Eine
Überschreitung um ein Pixel oder eine Zeile muss scheitern.
`copies_every_rgb565_value` kopiert alle Werte von `0x0000` bis `0xffff`.
Jedes Zielwort beginnt mit dem bitweisen Komplement seines Sollwerts.

Der [native Vergleich](tests/compare.cpp) erzeugt ein temporäres STCI
mit 256 × 256 Pixeln, X als niedrigem und Y als hohem Byte. Er lädt es
über bfVFS und `CreateImage` und prüft jedes Wort vor der Kopie.
Die vier zusätzlichen Fälle verwenden 512 Byte je Quellzeile und
518 Byte je Zielzeile. Ein freies Pufferpaar hat 16 Schutzbytes je
Seite. Bei registrierten Puffern sind die Zielpositionen X = 1 und
X = 3 gültig. X = 4 muss das gesamte Ziel unverändert lassen.
Geprüft werden Rückgabe, alle Zielbytes und die unveränderte Quelle.

| CTest | STCI in C++ | STCI in Rust |
| --- | --- | --- |
| `rendering.rgb565_rust_parity` | 60/60 | 60/60 |
| `rendering.rgb565_rust_dispatch` | 61/61 | 61/61 |
| `rendering.original_raw_kernels` | 58/58 | 58/58 |

Die Pfadprüfung zählte jeweils 24 Rust-Aufrufe einschließlich einer
erzwungenen Ablehnung und 37 C++-Fälle. Separate Testkopien erkannten
alle drei Verschärfungen von `>` auf `>=`, den Wegfall jeder einzelnen
Grenzprüfung und das Auslassen des letzten Pixels pro Zeile.

### Rust-Tests und Pfadauswahl im gemeinsamen Entwicklungsbuild

```sh
cargo test --manifest-path rust/Cargo.toml -p ja2_blit_ffi --locked --offline
b="$PWD/.local-build/aktuell/build"
CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$b/cargo" cmake --build "$b" --parallel 4 \
  --target p710_native_rust_blit_tests p710_native_raw_blitters_tests
python3 rust/check.py blitter --ctest
```

Für den [direkten Vergleich](#direkter-vergleich-und-rust-tests) auf
derselben C++-Basis in DEB13-JA2 als CMake-Quellverzeichnis
`.local-build/aktuell/rust/ja2-blit-ffi` wählen. Pro STCI-Lader ein
eigenes Build-Verzeichnis mit `-DP710_RUST_STCI=OFF` oder `ON` verwenden.
Der Schalter `P710_RUST_BLIT` bleibt für diesen Vergleich aus.

## Verwaltete Grafikflächen

Der Schalter `P710_RUST_SURFACE` aktiviert neun Pixeloperationen. Sechs davon stehen in
[NativeSurface.cpp und NativeSurfaceOps.cpp](../../patches/rust-surface-b465.patch).
Die CMake-Vorgabe ist aus. Der [Rust-Spielbuild](../README.md#das-spiel-mit-rust-bauen)
aktiviert den Schalter. Der [sichere Kern](src/surface.rs) kennt weder
SDL noch JA2-Handles. Die [C-ABI](src/surface_ffi.rs) prüft Formate,
Puffergrenzen, Abstände aufeinanderfolgender Zeilen und überlappende
Speicherbereiche. Status 0 bedeutet Erfolg.

C++ hält die Flächen am Leben und prüft die Sperren. Bei einer Kopie
auf dieselbe Fläche erzeugt es vor der Änderung eine vollständige Kopie
der Quelle. Der Adapter übergibt die Kapazität aus dem zugehörigen
Speicherobjekt. Für die indizierte Ausgabe aus einer verwalteten Fläche müssen Ziel und Quelle am
Anfang einer nachweislich gesperrten Fläche liegen. Die ABI bekommt
die Zeiger direkt vom Manager. Die externe Ausgabe an sonstige
Rohpuffer bleibt in C++. Nach einem abgelehnten Rust-Aufruf ist der
Vorgang beendet.

| Export mit Präfix `ja2_blt_surface_` | Verhalten |
| --- | --- |
| `image` | Ein Bild oder ein einzelner ETRLE-Bildbereich in eine neue Fläche |
| `fill` | 8 oder 16 Bit, halb offene Rechtecke, optionaler Clip |
| `copy` | Ganzer oder begrenzter Quellausschnitt, Farbvergleich vor Palettenumsetzung, auch bei Selbstkopie |
| `scale` | Abbildung bezogen auf das ursprüngliche Zielrechteck, auch bei abgeschnittener Ausgabe |
| `shadow_rect` | Inklusive Endpunkte, erst Flächengrenzen, dann Breitenprüfung und Clip, 65.536 Einträge für Schatten oder Intensität |
| `shadow_image` | Zwei Schattenstreifen aus der Geometrie des ersten Bildes in der Reihenfolge des Originals |
| `indexed` | Indizierte Quelle mit 256 Palettenwörtern nach RGB565, Schritt 1 oder 2, Abrunden ungerader Maße |
| `smk` | Indiziertes Decoderbild mit 256 Palettenwörtern und Begrenzung auf den Bildschirm |
| `movie` | RGB565-Decoderbild mit getrennten Zeilenabständen und vorzeichenloser Zielposition |

### RGB565-Filme

Für `ja2_blt_surface_movie` belegt der [Adapter](../../patches/rust-surface-binkblit-b465.patch)
beide Puffer über ihre Eigentümer. Der Decoder hält sein initialisiertes
Bytefeld für das aus FFmpeg übernommene RGB565-Bild. Jede Achse ist auf
4.096 Pixel und das Bild auf 4.096 × 2.160 Pixel begrenzt. Der
Flächenmanager bestätigt über `LockedNativeSurfaceView` eine lebende,
gesperrte 16-Bit-Fläche mit höchstens 65.535 Pixeln je Achse.

Rust prüft die Layouts, die benötigte Länge bis zum letzten Pixel und
die Trennung beider Speicherbereiche vor dem ersten Schreibzugriff.
Breite und Höhe werden einzeln an der rechten und unteren Kante
begrenzt. Auch bei einer Position von `UINT32_MAX` bleibt ein vollständig
abgeschnittenes Bild ein Erfolg ohne Schreibzugriff. C++ gibt die Sperre
frei und meldet das tatsächlich kopierte Rechteck. Bei einem Fehler
bleibt das Ziel unverändert. Die Referenz setzt gültige, getrennte
Decoder- und Ausgabepuffer voraus. Überlappungen und ungültige
Adressbereiche prüft die Rust-Schnittstelle separat.

Der ursprüngliche Code aus `49fc1780` und beide Varianten auf `92dcfcf8`
liefern für 20 Fälle 35.148 identische Bytes mit SHA-256
`8197031a0e9de138a25f316c94d839c3945b3f89633a09e9aa743eaa829c72e4`.
178 Prüfungen decken unter anderem den gesamten Zielpuffer, den
unveränderten Quellpuffer, Fehlermeldungen, Sperren und die
Rechteckmeldung ab. Alle 16 gezielten Änderungen fielen auf.
48 ABI-Prüfungen und 282 Prüfungen der Anbindung bestanden. Erzwungene
Fehler, verschobene Kopien und geänderte Rückgabemaße belegen die
Übernahme der Rust-Ergebnisse.

Die Abnahme `20261216T100402.766213Z` bestand in 125,9 s mit 450 C++-,
458 Rust-, acht Format- und 25 Sanitizer-Tests. Dazu kommen 1.256
Cargo-Tests, zwei separat geprüfte Fixtures und 247 Helfertests.
Der Release-Bau bis zum Menü dauerte 13,8 s. Die [Spielvergleiche](../playtest/README.md#rgb565-filme)
und die übrigen Nachweise stehen im lokalen Index
`.local-build/astra-binkblit-49fc1780/auftraege.json`.

### SMK-Bildausgabe

Der [Adapter](../../patches/rust-surface-smkblit-b465.patch) verwendet
die von libsmacker gelieferte Indexfläche. Der Decoder liest Breite und
Höhe als 32-Bit-Werte und reserviert mit `calloc` genau ihr Produkt
in Bytes. Die Farbpalette besteht aus 256 RGB-Tripeln. C++ setzt sie
weiterhin mit `Get16BPPColor` in 256 Wörter um. Dafür gelten die
aktuellen Farbmasken und die bisherige Unterscheidung zwischen Schwarz
und einer zu Schwarz gerundeten Farbe. Die auf dem Stapel angelegte
Palette, der Decoder und der gesperrte Bildspeicher leben bis zur
Rückkehr des Aufrufs.

`LockedNativeSurfaceView` bestätigt Basis, Größe und Zeilenabstand der
gesperrten RGB565-Fläche. Der Manager initialisiert die gesamte
Belegung einschließlich der Füllbytes jeder Zeile. Die ABI überprüft
die drei Speicherbereiche vor dem Ausleihen. Die Schnittmenge mit dem
logischen Bildschirm ergibt sich aus den vorzeichenlosen Startwerten
und dem Rest bis zum rechten und unteren Rand. Ein vollständig außerhalb
liegendes Bild verändert nichts. Bei einem sichtbaren Ausschnitt muss
das reale Ziel vor dem ersten Schreiben alle betroffenen Zeilen aufnehmen
können. Die nächste Quellzeile beginnt nach der vollen Decoderbreite,
auch bei einem rechts abgeschnittenen Bild. Der Index null ist deckend.
Der Adapter entsperrt die Fläche einmal, auch nach einer Ablehnung.
Die bisher ungenutzten Y-Skalierungsmodi bleiben offen.

Auf `162db972` lieferten das Original aus `2d06ba42` und beide neuen
Varianten für 18 Fälle je 30.240 identische Zielbytes mit SHA-256
`030218e3f388309ca790342a1a8404e63d3b18b7a7dc8cfa2be569078a799c13`.
133 Prüfungen umfassen alle Indexwerte, eine 65.537 Pixel breite Quelle,
Fehler vor dem Sperren und eine bereits gesperrte Fläche. 13 gezielte
Änderungen fielen auf. 39 ABI-Prüfungen und 21 Aufruferprüfungen decken
auch überlappende Puffer, zu kurze Eingaben, `UINT32_MAX` als Position,
eine versetzte Ausgabe mit veränderten Farben und eine erzwungene
Ablehnung ohne erneuten Kopierversuch ab.

Die Abnahme `20261216T093145.163510Z` dauerte 79,5 s. 444 C++-,
450 Rust-, acht Format- und 22 Sanitizer-Tests bestanden. Hinzu kommen
1.241 Cargo-Tests, zwei separat geprüfte Fixtures und 244 Helfertests.
Der Release-Bau mit Menüprobe dauerte 17,3 s. Im ersten Abnahmeversuch
verwendeten die Prüfungen der Plattform und der Bildausgabe denselben
Protokollnamen für `Cinematics.cpp`. Beide Protokolle haben jetzt
getrennte Namen. Die [Spielprobe](../playtest/README.md#smk-bilder-im-bildspeicher)
und der lokale Index `.local-build/astra-smkblit-2d06ba42/auftraege.json`
ergänzen den Vergleich.

Im kurzen Release-Vergleich auf vCPU 15 lief die ursprüngliche C++-Schleife
mit Clang 23 und `-O3` gegen die Rust-ABI aus dem Release-Spielarchiv.
Bei warmer Ausführung und wechselnder Reihenfolge gab es je sieben Paare
mit je 70 Kopien synthetischer Daten. Alle vollständigen Zielflächen
stimmten überein. Bei 640×480 betrugen die Mediane 42,16 µs für C++
und 42,18 µs für Rust. Bei 620×336 waren es 28,72 und 28,82 µs.
Die Mediane der paarweisen Änderungen waren +0,47 % und +0,18 %.
Gemessen wurde die Kopie ohne Decodierung, Palettenaufbau, Sperren
oder Bildschirmausgabe. Messdaten, Archivhash und Prüftreiber liegen
lokal neben dem Index in `bench.json`, `bench.py` und `bench.cpp`.

### Bildübernahme

Der [Adapter](../../patches/rust-surface-image-b465.patch) übergibt die
ausgewählten Bildbytes vor der Veröffentlichung der Flächen-ID.
C++ hält das Bild, entpackt bei Bedarf STCI-Deflate und prüft
Bildanzahl, Abmessungen, Offset und Länge. Nur 8 nach 16 Bit benötigt
genau 256 Palettenwörter. Die übrigen Fälle verwenden einen Nullzeiger
mit Länge null. Quelle, verwendete Zielspanne und Palette dürfen sich
nicht überschneiden. Der [sichere Kern](src/surface/image.rs) unterstützt
Indizes, ETRLE, RGB565, TGA555, BGR, BGRX, RGB und RGBA.

Der ETRLE-Durchlauf prüft jede Zeile und den vollständigen Verbrauch
vor dem ersten Schreibzugriff. Ein literaler Index null ist deckend.
Bei RGBA bleibt ein Pixel mit Alpha null stehen. Sonst wird erst in
doppelter Genauigkeit durch 255 geteilt, dann multipliziert und gekürzt.
Bei abweichender Gleitkommarundung für RGBA oder Farbmasken außerhalb des
RGB565-Standards für 24- und 32-Bit-Quellen bleibt die Umwandlung in C++.

Die unveränderten C++-Objekte und der Rust-Pfad ergaben bei 169
Prüfungen den Digest `58e826d9bb3d4f77`. Für zwei STCI-Dateien mit
identischen Bildbytes und Offset 1 akzeptiert der Bildlader die
Bereichslängen 3 und 4. Die Fläche lehnt das vierte Byte im Bereich
ab. Die 67 ABI- und 345 Aufrufprüfungen decken unter anderem Überlappung,
Fehler in der letzten Zeile und eine erzwungene Rust-Ablehnung ab.
Alle 65.536 Eingangswörter der TGA555-Umwandlung sind in Rust geprüft.

In der englischen Spielprobe auf Baum `6f29677b` waren sechs indizierte
Bilder, zwei RGB565-Bilder und ein RGBA-Bild zu sehen. Die neun neuen
Flächen mit 8.033.520 Bytes und sieben gezeichnete Zielpuffer mit
11.201.272 Bytes stimmten überein. Der Prüfer liest Höhe vor Breite
aus dem nativen ETRLE-Deskriptor. Nach Korrektur dieser Feldreihenfolge
lief der Vergleich mit denselben Spielprogrammen erfolgreich.
Das Ergebnis liegt in `.local-build/astra-image-sol/run-o38g_ujl/result.json`.
Die übrigen Formate sind mit synthetischen Daten geprüft.

### Vergleich der Flächen

```sh
python3 -B rust/parity.py surface
python3 -B rust/parity.py surface --milestone --save-tests
```

Die gemeinsame Matrix umfasst 136.980 Prüfungen einschließlich aller
65.536 RGB565-Werte. Die reine C++-Referenz und beide Varianten der
Einzelprüfung ergeben `bc7ce8d83c945d47`. Die Rust-Seite prüft zusätzlich
65.558 Bedingungen im ABI-Test mit sieben direkten Aufrufen und
104 Bedingungen für den Aufrufweg. Die Zähler
unterscheiden verwaltete Kopien, leere Bereiche, abgelehnte Zeiger und
die externe Ausgabe. Vier Kontrollpixel liegen außerhalb der Clipgrenzen.
Vier weitere prüfen beim Kopieren und Skalieren, ob ein transparenter
RGB565-Pixel das Ziel auch bei einer Selbstkopie unverändert lässt.

Der [zusätzliche Treiber](../playtest/surface.cpp) ersetzt in privaten
Kopien der Spiellinks den Programmeinstieg. Er prüft für jede Operation
die Quelle, die Rückgabe, die Zielpixel, das Ende jeder Zeile und bei
Ablehnung den gesamten Zielpuffer. Die [Auswertung](../playtest/surface.py)
vergleicht 2.046.464 Bytes aus 4.864 Operationen. Die ursprüngliche
C++-Ausgabe ist mit SHA-256
`d9d778d27ca9cf6f78cd083e91638c948f4f922940a02f60ef58450d9eff5b49`
festgehalten. Bei 2.758 Operationen meldete die öffentliche Schnittstelle
Erfolg. Vor dem Aufruf eines Rust-Exports kann C++ bereits ungültige
Parameter abweisen oder eine leere Operation abschließen.

| Aufruf im privaten Spiellink | Rückgaben | Davon abgelehnt |
| --- | ---: | ---: |
| Kopie | 457 | 0 |
| Füllen | 432 | 0 |
| Indizierte Ausgabe | 56 | 0 |
| Skalierung | 370 | 0 |
| Bildschatten | 384 | 0 |
| Rechteckschatten | 768 | 162 |

Die 162 erwarteten Ablehnungen betreffen nach der Begrenzung zu schmale
oder zu niedrige Rechtecke. Die Referenz lehnt dieselben Eingaben ab.

### Grafikflächen im Spiel

Bei acht erfolgreichen Aufrufpaaren unter Xvfb stimmten 13.050.232
Zielbytes überein. Die Menü- und Optionspfade füllten, skalierten und
schattierten Flächen. Der Bestätigungsdialog zur Schwierigkeit nutzte
die indizierte Ausgabe mit Schritt 1, die strategische Karte Schritt 2.
In drei zusätzlichen Paaren hatte der Laptop-Desktop bereits 16 Bit.
Die indizierte Ausgabe gab in beiden Varianten `FALSE` zurück und
ließ jeweils 1.848.960 Zielbytes unverändert.

Der englische Kampagnenstart belegt die Kopie über einen Aufrufzähler.
Der vollständige Vergleich von Kopie, Selbstkopie, direktem `HalfRect`
und Bildschatten stammt aus den synthetischen Fällen. Die unabhängige
Spielprobe steht unter `.local-build/astra-surface-sol/PRUEFUNG.md`.
Der [Gesamtvergleich](../playtest/README.md#rust-aufrufe-im-spiel)
umfasst zusätzlich die Speicher- und Ladezyklen.

Die Abnahme auf Baum `d3ac1b5b` bestand in 12,937 Sekunden bei
wiederverwendeten Bauten. Sie enthält 68 CTests mit deaktivierter und
70 mit aktivierter Option, acht Formattests und 16 C++-Sanitizer-Tests.
Hinzu kommen 249 Rust-Tests, zwei separate Fixture-Tests und
72 Helfertests. Die Berichte liegen unter `.local-build/current-dev/reports/`.

| Schritt | Lokales Verzeichnis |
| --- | --- |
| Reine C++-Matrix | `20261215T015404.470502Z` |
| Fokussierter Vergleich | `20261215T015547.745047Z` |
| Vergleich der drei Spiellinks einschließlich reiner C++-Referenz | `20261215T020640.723557Z` |
| Abnahme mit vollständigem Puffervergleich | `20261215T020655.978797Z` |
| Absichtlich geänderter RGB565-Farbschlüssel erkannt | `20261215T020718.443710Z` |
| Release-Start bis zum Hauptmenü | `20261215T015903.328315Z` |

## Scrollen und Hintergrundpuffer

`P710_RUST_SCROLL` schaltet die [Anbindung](../../patches/rust-scroll-b465.patch)
von `native_background.cpp` und `NativeScroll.cpp` zusammen um.
Der [Rust-Kern](src/scroll.rs) bestimmt den Speicherbedarf, beschneidet
Quelle und Ziel gemeinsam und plant acht Scrollrichtungen. Bei diagonaler
Bewegung bilden zwei disjunkte Streifen die neu sichtbare Fläche. Nur
deren Tiefenwerte werden gelöscht. Die reine Planung schreibt keine Pixel.

Die [vier Pufferfunktionen](src/scroll_ffi.rs) erhalten Zeiger, Kapazität,
Breite, Höhe und Zeilenabstand in Bytes. Der letzte sichtbare Pixel muss
in die Kapazität passen, nachfolgende Füllbytes sind optional. Überlappen
sich Quell- und Zielpuffer, sichert Rust vor dem Schreiben sämtliche
betroffenen Quellzeilen. So bleiben auch unterschiedliche Zeilenabstände
und nicht initialisierte Bytes zulässig. Bild und Z-Puffer beim Scrollen
müssen getrennt sein. Eine Ablehnung oder eine fehlgeschlagene Reservierung
lässt beide unverändert. C++ verwaltet Speicher, Sperren, Overlays und
die Rücknahme nach fehlgeschlagener Ausgabe.

`python3 -B rust/parity.py scroll` vergleicht 2.520 Kopien und 2.100
Scrollanfragen einschließlich kompletter Puffer, Füll- und Schutzbytes.
Die 22.692 Prüfungen ergaben auch mit den unveränderten C++-Objekten
des Vorgängers den Digest `30ad14b97d933795`. Dazu kommen 246 Prüfungen
der Hintergrundpuffer, 131 der Overlays und 1.786 der Scrollgeometrie.
Die Rust-Seite prüft die ABI in 26 Fällen und die tatsächliche Weiterleitung
einschließlich erzwungener Ablehnung in sieben Fällen.

Mit `--milestone` kommen 998 Prüfungen im echten Ausgabeweg unter Xvfb
hinzu. Der Test erzwingt unter anderem eine fehlgeschlagene Reservierung
und prüft Rücknahme und erneuten Bildaufbau. Lokale Berichte zur
C++-Ausgangsmessung und zur Abnahme liegen unter
`.local-build/current-dev/reports/20261215T042242.179848Z/` und
`.local-build/current-dev/reports/20261215T043228.056834Z/`.

## Auflösung und Spielschleife

`P710_RUST_VIEWPORT` schaltet im [Laufzeitadapter](../../patches/rust-viewport-layout-b465.patch)
drei Wertfunktionen aus [viewport.rs](src/viewport.rs) ein. C++ liest
weiterhin die Einstellungen in der bisherigen Reihenfolge, fragt den
Monitor ab, veröffentlicht die Werte und richtet das Ausgabegerät ein.

- `ja2_blt_viewport_scaled` berechnet aus der Monitorgröße und einem
  Faktor von eins bis vier die logische Größe. Nach der ganzzahligen
  Division gelten mindestens 1280 × 720. Der Seitenvergleich, das
  Aufrunden des korrigierten Maßes und die Rundung auf gerade Zahlen
  verwenden 64 Bit. Bei einem Fehler bleiben beide Ausgabeziele unberührt.
  Fallen die Adressen zusammen, gewinnt wie bisher die Höhe.
- `ja2_blt_viewport_layout` wählt aus 25 Vorgaben und den
  benutzerdefinierten oder randlosen Maßen. Eine unbekannte Nummer
  ergibt 800 × 600. Bei 1280 × 720 ergeben die feste und die randlose
  Einstellung die Stufe 4, eine freie Eingabe gleicher Größe die Stufe 2.
  Freie Maße unter 640 × 480 werden je Achse angehoben. Bei ungeraden
  Maßen bleibt der Rest im inneren Bild. Überschreitet die Eingabe
  32.768, setzt der Aufrufer noch die Auflösungsstufe und bricht vor
  der Veröffentlichung von Maßen und Versätzen mit der alten Meldung ab.
  Für den randlosen Fall akzeptiert die neue Schnittstelle nur Ergebnisse
  aus dem Größenbereich der erfolgreichen Skalierung mit geraden Maßen.
- `ja2_blt_viewport_frame` setzt die Spielschleife bei laufendem
  Programm fort, solange weder das Fenster noch die Eingabe ein Ende
  angefordert haben. Fokusverlust allein beendet sie nicht.

Die 11.485 gemeinsamen Prüfungen liefern 189.320 gleiche Bytes mit
SHA-256 `01be63cbb61ef77876a5df554b47a3c7db1c6eb1c86cdc061c47015e3ecef3a7`.
Die unabhängige Referenz in `.local-build/astra-screen-111db2da/reference.py`
verwendet die ursprünglichen Funktionskörper und den Berechnungsabschnitt
aus `GetRuntimeSettings`. Die Prüfung der neuen Vorbedingungen für
unmögliche randlose Maße liegt außerhalb dieses Altpfads. Sieben
Gegenproben verändern Fokus, Schreibreihenfolge, Rundung, beide
Stufenwahlen, Restbreite und Größenlimit. Alle sieben sind aufgefallen.
596 ABI-Prüfungen decken auch die Belegung der Strukturen und ungültige
Wahrheitswerte ab. 46 weitere Kontrollen erzwingen geänderte Rückgaben.

Auf Baum `8ed0c582` bestand der Komponentenlauf
`20261216T041814.515826Z` in 93,7 s mit 392 C++-, 404 Rust-, acht
Format- und 28 Sanitizer-Tests. Dazu kamen 1.109 Cargo-Tests, zwei
separate Fixturetests und 180 Helferprüfungen. Die
[Spielstartprobe](../playtest/README.md#auflösung-beim-spielstart) prüft
auch die Übernahme der Werte in die tatsächlichen Bildschirmvariablen.

## Bildgeometrie und Mauskoordinaten

[`viewport.rs`](src/viewport.rs) berechnet das zentrierte Bildrechteck
in Bildschirmpixeln und übersetzt zwischen Fenster- und Spielkoordinaten.
Die Seitenverhältnisse werden mit 64-Bit-Kreuzprodukten verglichen.
Eine ungerade Restbreite lässt rechts einen Pixel mehr frei, eine ungerade
Resthöhe unten. Die linke und obere Kante gehören zum Bild. Die rechte
und untere Kante sind ausgeschlossen.

`P710_RUST_VIEWPORT` schaltet die vier [Funktionen](../../patches/rust-viewport-b465.patch)
in der gemeinsamen Übersetzungseinheit `SDLPresentation.cpp` um.
Die Schnittstelle übergibt nur Werte. Status 0 verwirft ungültige
Eingaben vor dem Schreiben. Status 1 liefert zwei endliche Koordinaten.
Bei Status 2 werden wie in P710 auch die übergelaufenen Ergebnisse
veröffentlicht. Teilen sich beide Ausgaben eine Adresse, zählt für die
Rückgabe der zuletzt geschriebene Wert. SDL-Ereignisse und die Berechnung
der Mausbegrenzung mit `long double` bleiben in C++.

`python3 -B rust/parity.py viewport` prüft 133.939 Fälle und Invarianten
mit dem Prüfwert `c83af490b1e85b14` des ursprünglichen Inline-Codes.
Dazu gehören die benachbarten Gleitkommazahlen an jeder Kante, getrennte
Fenster- und Pixelmaße, beide Nullvorzeichen, ungültige Größen,
Überläufe und gemeinsame Zieladressen. Elf ABI-Prüfungen und acht
Prüfungen mit veränderten Rückgaben belegen die Weiterleitung.
Unter Xvfb laufen zusätzlich zehn Auflösungen und die SDL-Eingabeprobe.
Ohne Fenstermanager ist beim Vollbildwechsel nur die Ablehnung geprüft.

## Geänderte Bildschirmbereiche

Der [Videomanager](../../patches/rust-video-regions-b465.patch) nutzt
`P710_RUST_VIEWPORT` auch für die [Größen- und Bereichsprüfung](src/video.rs).
Rust prüft die Grenzen für die skalierten Abmessungen sowie den Speicher
für drei gepolsterte Bildpuffer und die vergrößerte Ausgabe. Bei geänderten
Bildbereichen schneidet Rust das Rechteck zu und teilt es gegebenenfalls
am unteren Rand der Spielansicht. Die beiden Listen mit je 128 Plätzen
bleiben beim Videomanager. Passt nur die erste Hälfte, trägt der Adapter
sie noch ein. Danach setzt er beide Zähler zurück und fordert wie bisher
die Aktualisierung des ganzen Bildes an.

Im Profil `viewport` prüft der native Test die tatsächlichen Funktionen
mit beiden Listen, einschließlich unbenutzter Einträge und der Abfragen
des Spielzustands. 15.613 Prüfungen ergaben mit dem ursprünglichen
`NativeVideo.cpp` und mit Rust denselben Prüfwert `3caae30f1d5ff957`.
Elf ABI-Prüfungen und sechs Prüfungen der Weiterleitung kontrollieren auch
veränderte Ergebnisse und die Schranke vor dem Schreiben in die Listen.
Unter Xvfb laufen zusätzlich 291 Prüfungen des Videomanagers und 998
Prüfungen der Bildaktualisierung und Rücknahme beim Scrollen.

## Mauszeigerausgabe

Mit `P710_RUST_VIEWPORT` berechnet [Rust](src/cursor.rs) die Bildgröße
und den Klickpunkt des Mauszeigers. Auch negative Koordinaten und
Klickpunkte außerhalb des Quellbilds vergrößern die Fläche. Rust skaliert
die RGB565-Pixel und wandelt sie in ARGB8888 um. Der Wert null bleibt
transparent. Die [Anbindung](../../patches/rust-video-cursor-b465.patch)
verwaltet die Sperre und die SDL-Objekte in C++.

Die [C-ABI](src/cursor_ffi.rs) übernimmt Größe und Zeilenabstand aus der
gesperrten 64 × 64 großen Quellfläche und dem neu angelegten SDL-Ziel.
Sie prüft die Geometrie erneut und verwirft zu kurze oder überlappende
Bereiche vor dem Schreiben. Nur sichtbare Quellzeilen werden ausgeliehen.
Die Zielbytes dürfen uninitialisiert sein. Das Padding bleibt unangetastet.

Der native Vergleich erfasst direkt vor `SDL_CreateColorCursor` alle
Pixel und den Klickpunkt. Die 26 Fälle enthalten alle 65.536 RGB565-Werte,
unterschiedliche Fenster- und Pixelmaße und die 4.096-Pixel-Grenze.
Die unveränderte C++-Funktion und der Rust-Pfad lieferten beide
`35a7fc7f37a04daa`. Die Probe setzt die Geometrie vor und lässt die
Erzeugung des Systemzeigers gezielt scheitern, um den vorherigen Zustand
und die Freigabe der Quelle zu prüfen. Hinzu kommen elf Ablehnungen ohne
Teiländerung, ein gepolstertes Ziel sowie vier veränderte Rückgaben oder
Pixel. Die separaten Cursor-Tests prüfen 134 Aussagen unter Xvfb und 90
mit dem SDL-Dummy-Treiber. Die [Spielprobe](../playtest/README.md#fenster-und-maus)
zählt tatsächliche Aufrufe.

## ETRLE→RGB565 im Produktionspfad

Der aktuelle lokale Kandidat auf C++-Basis
`b4652956ed9fc9df795d8e3efa22450c0a08d228` ergänzt mit
`P710_RUST_ETRLE_BLIT=ON` den transparenten Sprite-Pfad sowie die
kapazitätsgebundenen Non-Z-Color-Outline-, Outline-Shadow-, Shadow- und
Intensity-Pfade. Auch die tabellenbasierten Shadow-/Intensity-Pfade mit
Z-Puffer, die vier normalen World-Z-Palettenpfade und die vier
Translucent-Z- sowie die vier reinen Pixelate-Z-Einstiege verwenden Rust.
Die beiden einfachen Obscured-Z-Einstiege verwenden dieselbe begrenzte
Palette-Z-Infrastruktur mit eigener Tiefen- und Checkerentscheidung.
Die drei World-Outline-Z-Einstiege verwenden diese Infrastruktur mit ihrer
eigenen Marker- und Z-Stempelregel. Die beiden rohen Effect-OutlineShadow-
Einstiege verwenden die bestehende begrenzte Outline-Shadow-ABI.
Zehn Nicht-Alpha-`TransShadow`-Einstiege verwenden eine gemeinsame Rust-ABI
mit fünf expliziten Policies. Die acht External-Alpha-Einstiege verwenden
eine zweite Rust-ABI mit den vier tatsächlich vorhandenen Policies.
`NativeSurface` verwendet die transparente und die Color-Outline-ABI nur für
echte 16-Bit-Oberflächen mit bekannter Bytekapazität.
`NativeVideoObjectBridge` verwendet die transparente und die
Outline-Shadow-ABI. Direkte `HVOBJECT`s, Manager-IDs und der Override-Pfad
nutzen dieselbe begrenzte transparente ABI. `NativeEffectBlitters` verwendet
die allgemeine Tabellen-ABI für Non-Z-`Effect::Shadow` und
`Effect::Intensity` sowie die Outline-Shadow-ABI für die beiden rohen
OutlineShadow-Einstiege. Mit Z-Puffer verwendet es eine zweite ABI für diese
beiden Effekte, eine dritte für `Effect::Translucent` und eine vierte für
`Effect::Pixelate`, eine fünfte für `Effect::Obscured` sowie eine sechste für
`Effect::OutlineObscured`. Der Land-Gradient-Pfad verwendet eine siebte ABI;
C++ behält dabei Objektposition, Gradient-Patch und die 48 Shade Tables.
`NativeTileBlitters` verwendet eine weitere ABI für die sieben produktiven
Tile-Z-Policies Inc, Same, Obscure, Shadow, ShadowObscure, Alpha und
AlphaObscure. C++ behält Videoobjekt, Teilbild-, Oberflächen-, Z-Strip- und
Palettenmetadaten.
`NativeShadowBlitters` verwendet zwei weitere ABIs
für TransShadow ohne und mit externer Alphaquelle. Ein nicht in der
i32-Clip-ABI darstellbares Rechteck bleibt in C++. External-Alpha und
ObscuredTest mit festem Alpha 127 bleiben auch bei einem anderen
Prozessrundungsmodus als `FE_TONEAREST` im C++-Pfad. C++ behält Besitz von
Oberfläche, Z-Puffer, Videoobjekt und Tabelle sowie die P710-Auswahl des Clips
und der Schreibregel. Der Schalter ist standardmäßig aus und unabhängig von
`P710_RUST_BLIT`.

`ja2_blt_etrle_to_16` und `ja2_blt_etrle_outline_to_16` erhalten die
Zielkapazität mit Breite, Höhe und Byte-Pitch, den ETRLE-Ausschnitt mit seiner
Länge, einen Palettenzeiger, die vorzeichenbehaftete Frameposition und einen
halboffenen Clip. Die Outline-ABI erhält zusätzlich die RGB565-Farbe und das
P710-`BOOLEAN`. Rust validiert
zuerst den vollständigen Strom und liest dabei ausschließlich Steuerbytes.
Erst nach erfolgreicher Strukturprüfung liest ein zweiter, allokationsfreier
Durchlauf die sichtbaren Literalindizes, prüft alle Zielbereiche und sammelt die
benötigten Paletteneinträge. Der dritte Durchlauf zeichnet ohne einen
Pixelplan auf dem Heap. Ausgeclipte Literale und ungenutztes Tail-Padding dürfen
uninitialisiert bleiben. Die sichtbaren RGB565-Einträge werden vor dem ersten
Schreiben in eine lokale Tabelle kopiert. Nur wenn mindestens ein Eintrag
benötigt wird, muss der Palettenzeiger ausgerichtet sein und seine Allokation bis
zum höchsten sichtbaren Index reichen; nicht referenzierte Einträge müssen
nicht initialisiert sein. Alle Bereiche, Additionen und Multiplikationen werden
vor dem ersten Schreiben geprüft. Ein transparenter Lauf lässt das Ziel
unverändert; ein literal gespeicherter Palettenindex `0` schreibt dagegen den
Wert der Palette. Im Outline-Modus schreibt Literalindex `254` die explizite
RGB565-Farbe nur bei `drawOutline == TRUE`, also exakt beim Bytewert `1`. Die
Werte `0`, `2` und `255` lassen das Ziel an Markerstellen unverändert.
Paletteintrag `254` wird für einen Marker nie gelesen; alle anderen Literale
verwenden die Palette. Ungültige Eingaben liefern 0 und verändern kein
Zielbyte.

`ja2_blt_etrle_outline_shadow_to_16` erhält statt einer Palette die aktuelle
`ShadeTable` mit ihrer Kapazität. Ein sichtbares Literal einschließlich Index
`0` liest den bisherigen RGB565-Zielwert, verwendet ihn als einen der 65.536
Tabellenindizes und schreibt den Tabelleneintrag zurück. Transparente Läufe
zeichnen nicht. Für Literalindex `254` übergibt C++ einen expliziten Modus:
Außerhalb des historischen globalen Clipzweigs bleibt der Marker unverändert,
im global geclippten Zweig wird er wie jedes andere Literal schattiert. Damit
bleibt die ungeclippte Markersemantik auch erhalten, wenn ausschließlich die
tatsächliche Oberflächengrenze das Sprite schneidet. Nur die Werte `0` und `1`
sind gültige Modi. `pShadeCurrent` wird von diesem Pfad nicht verwendet.

`ja2_blt_etrle_shadow_to_16` verwendet dieselbe kapazitätsgebundene
Oberflächen-, Frame-, Clip- und Shade-Table-ABI ohne Markermodus. Jedes
sichtbare Literal einschließlich `0`, `254` und `255` schattiert den
vorherigen RGB565-Zielwert; nur transparente Läufe zeichnen nicht. Der
C++-Dispatch kann trotz des historischen ABI-Namens `ShadeTable` oder
`IntensityTable` übergeben. Er behält Zielregistrierung, Geometrie,
vollständige Quell- und Tabellen-Aliasprüfung sowie die Auswahl zwischen den
ungeclippten und geclippten Einstiegen. Eine Ablehnung aus Rust ist endgültig.

`ja2_blt_etrle_table_z_to_16` erhält zusätzlich einen registrierten Z-Puffer,
seine vollständige Kapazität, die vorzeichenlose Tiefe und ein Schreibflag.
Farb- und Z-Puffer müssen Breite, Höhe und Pitch teilen; unterschiedliche
Kapazitäten einschließlich Tail-Padding sind zulässig. Ein Literal zeichnet
nur bei `oldZ < depth`. Der Schreibmodus aktualisiert dann Farbe und Tiefe,
NB nur die Farbe. Gleichheit sperrt beide Schreibzugriffe. Transparente Läufe
erhalten beide Puffer; gespeicherte Indizes einschließlich `0`, `254` und
`255` verwenden den vorherigen RGB565-Farbwert als Tabellenindex. Nur die
Schreibflags `0` und `1` sind gültig. Rust validiert den vollständigen Strom,
beide Zielbereiche und die vollständige Tabelle vor der ersten Änderung. Die
vorhandene P710-Aufruferwahl bleibt unverändert, auch wo beide Zweige eines
historischen `fZWrite`-Falls bereits die schreibende Clipvariante auswählen.

`ja2_blt_etrle_palette_z_to_16` zeichnet die normalen World-Varianten
`TransZ`, `TransZNB`, `TransZClip` und `TransZNBClip`. C++ behält
Oberflächenregistrierung, Objektbindung, Clipauswahl und die Aliasprüfung von
Objekt, Deskriptoren, vollständig deklariertem ETRLE-Bereich und nominellem
256-Einträge-Palettenbereich. Rust prüft den vollständigen Strom vor dem ersten
Schreiben und zeichnet ein Literal bei unsigned `oldZ <= depth`. Schreibende
Varianten setzen Farbe und Tiefe, NB nur die Farbe. Indizes `0`, `254` und
`255` sind normale Palettenwerte; transparente Läufe erhalten beide Puffer.
Nur tatsächlich sichtbare und durch Z zugelassene Paletteneinträge werden
gelesen. Deshalb genügt auch eine kürzere Allokation, wenn höhere sichtbare
Indizes sämtlich an Z scheitern. Die beiden Ziele müssen Geometrie und Pitch
teilen, ihre Kapazitäten dürfen sich unterscheiden. Eine Rust-Ablehnung ist
endgültig.

`ja2_blt_etrle_outline_z_to_16` bedient `OutlineZ`, `OutlineZNB` und
`OutlineZClip` mit derselben inklusiven unsigned Tiefenprüfung. Marker `254`
liest nie die Palette, schreibt die übergebene Farbe nur bei exakt
`draw_outline == 1` und ändert niemals Z. Andere ausgewählte Literale
verwenden die Palette. WriteZ stempelt ihre Tiefe als
`(depth & 0xff00) | index`; NB erhält sie. Nur `0` und `1` sind gültige
WriteZ-Flags. C++ normalisiert das historische `BOOLEAN`, behält Clip- und
Einstiegsauswahl und behandelt eine Rust-Ablehnung endgültig.

`ja2_blt_etrle_translucent_z_to_16` verwendet dieselbe Vorprüfung und
inklusive vorzeichenlose Tiefenregel für `TransZTranslucent`,
`TransZNBTranslucent`, `TransZClipTranslucent` und
`TransZNBClipTranslucent`. Bei zugelassener Tiefe mischt Rust den
Palettenwert `source` und den bisherigen Zielwert `target` nach
`((source >> 1) & mask) + ((target >> 1) & mask)`. C++ übergibt den
vollständigen 32-Bit-Wert von `guiTranslucentMask`; Rust verengt ihn nicht.
Schreibende Varianten aktualisieren die Tiefe, NB-Varianten nicht. Auch hier
sind `0`, `254` und `255` gewöhnliche Palettenindizes, während transparente
Läufe beide Puffer erhalten. Der vollständige Strom und alle Bereiche werden
vor dem ersten Lesen eines alten Zielpixels geprüft.

`ja2_blt_etrle_pixelate_z_to_16` verwendet dieselbe Vorprüfung und inklusive
Tiefenregel für `TransZPixelate`, `TransZNBPixelate`,
`TransZClipPixelate` und `TransZNBClipPixelate`. Ein zugelassenes Literal
zeichnet nur, wenn Bit `0x2` seiner tatsächlichen Zieladresse mit der
Zeilenphase übereinstimmt. Die erste nach Top-Clipping sichtbare Zeile beginnt
mit der Parität des ursprünglichen Frame-Y; danach wechselt die Phase je
Zeile. Schreibende Varianten setzen Farbe und Tiefe, NB nur die Farbe.
Transparente Läufe erhalten beide Puffer, während `0`, `254` und `255`
gewöhnliche Palettenindizes sind. Der vollständige Strom wird vor jeder
Änderung validiert und nur für tatsächlich checker- und tiefenberechtigte
Pixel werden Paletteneinträge gelesen.

`ja2_blt_etrle_obscured_z_to_16` bedient
`TransZPixelateObscured` und `TransZClipPixelateObscured`. Bei unsigned
`oldZ < depth` zeichnet Rust jedes sichtbare Literal und setzt die Tiefe.
Bei gleicher oder größerer Tiefe zeichnet es nur, wenn Bit `0x2` der
tatsächlichen Farbzieladresse mit der absoluten Zielzeile übereinstimmt; eine
solche Checkerzeichnung erhält den alten Z-Wert. Top-Clipping rebasiert diese
Zeilenphase nicht. `0`, `254` und `255` sind normale Palettenindizes,
Transparenz bleibt ohne Wirkung. Der aktuelle Linux-P710-Pfad erhält den
Z-Wert in beiden Checkerphasen. Der historische ungeclippte Assembler schrieb
ihn in einer Phase, während der historische Clip-Pfad dem heutigen Verhalten
entspricht; Rust übernimmt den aktuellen Linux-Vertrag.

`ja2_blt_etrle_outline_obscured_z_to_16` bedient
`OutlineZPixelateObscured` und `OutlineZPixelateObscuredClip`. Der
ungeclippte Einstieg zeichnet gewöhnlich bei `oldZ < depth`; der Clip-Einstieg
schließt Gleichheit ein. Hinter Z zeichnen beide nur auf der Checkerposition.
Der ungeclippte Einstieg verwendet die absolute Zielzeile, während der
Clip-Einstieg nach Top-Clipping die ursprüngliche Framephase erhält. Index
`254` schreibt die rohe Outline-Farbe nur bei exaktem `TRUE` und liest nie die
Palette. Ein
gewöhnlicher Marker setzt Z auch bei deaktiviertem Outline; ein nur per
Checker sichtbarer Marker erhält Z. Andere Literale verwenden die Palette.
Der Clip-Einstieg stempelt bei jeder ausgewählten Nichtmarkerposition Z als
`(depth & 0xff00) | index`, auch hinter Z. Ein Vollrechteck über den
Clip-Einstieg behält diese Clipsemantik. Transparenz ändert keinen Puffer.
Die ABI überträgt die Eintrittsart deshalb ausdrücklich und lehnt andere
Werte als `0` und `1` für dieses Flag ab.

`ja2_blt_etrle_trans_shadow_to_16` bedient die zehn Nicht-Alpha-Einstiege mit
den Policies Plain, WriteZ, NoWriteZ, Obscured und ObscuredTest. Plain zeichnet
Nichtmarker aus der Palette und Marker `254` über `ShadeTable`, sofern
Schatten nicht deaktiviert sind. WriteZ wählt nur bei `oldZ < depth` und setzt
Z bereits vor der Markerentscheidung; auch ein deaktivierter Marker beansprucht
dadurch die Tiefe. NoWriteZ erlaubt Nichtmarker bei `oldZ <= depth`, Marker
aber nur bei strikter Tiefe. Obscured zeichnet hinter Z ausschließlich
Nichtmarker auf der aus tatsächlicher Zieladresse und absoluter Zeile
bestimmten Checkerposition. ObscuredTest verwendet dieselbe Auswahl und
mischt Nichtmarker mit festem Alpha 127. Transparente Läufe bleiben
wirkungslos; `0` und `255` sind normale Palettenindizes, `254` liest nie die
Palette. Nur die Flags `0` und `1` sind gültig; historische Nichtnullwerte von
P710-`BOOLEAN` normalisiert die C++-Brücke vor dem ABI-Aufruf auf `1`.

`ja2_blt_etrle_trans_shadow_alpha_to_16` bedient Plain, WriteZ, NoWriteZ und
Obscured mit einem rohen Alpha-Sidecar. Dieser zweite Bereich ist kein eigener
ETRLE-Strom: Ungeclippt entspricht sein Index dem Byteoffset des Farbliterals.
Beim Linksclip wird die kumulierte Zahl der Farb-Steuerbytes abgezogen, deren
Lauf links der sichtbaren Grenze beginnt. Dieser historische Shift läuft über
sichtbare Zeilen weiter; vollständig vertikal ausgeblendete Zeilen erhöhen ihn
nicht. Nach jeder Farbzeile muss `source_cursor - shift` innerhalb der
deklarierten Alpha-Länge liegen, auch wenn rechts oder unten geclippt wird.
Marker `254` lesen kein Alpha, ein explizites Literal `0` wird dagegen normal
gemischt. Der vollständige Alpha-Bereich muss von beiden schreibbaren Zielen
disjunkt sein, darf aber andere unveränderliche Quellen überlappen. Kanalweise
gilt im normalen Rundungsmodus
`(alpha * fresh + (255 - alpha) * old + 127) / 255`. Da das C++-Original den
aktuellen Fließkomma-Rundungsmodus übernimmt, prüft die Brücke für externes
Alpha und das feste Alpha 127 `FE_TONEAREST` und verwendet andernfalls
weiterhin den C++-Mischer.

`ja2_blt_etrle_tile_z_to_16` erhält Farb- und Z-Oberfläche, den gebundenen
ETRLE-Bereich, Palette, Shade Table, optionales Alpha-Sidecar sowie das
Z-Strip-Startstück und seine Änderungen. Rust prüft die Teilbildgeometrie,
den vollständigen Stream, alle sichtbaren Zielbereiche und die benötigten
Quellbereiche vor der ersten Änderung. Der erste Stripabschnitt ist höchstens
20 Pixel breit. Anfang und normale Grenzen ändern die Tiefe mit dem
vorzeichenbehafteten Wert mal 80; Shadow- und Alpha-Policies verwenden nach
dem ersten Abschnitt Schritte von 8. Beim Linksclip reagieren die historischen
P710-Regeln nur auf exakt `-1` und `1`, während spätere Stripgrenzen das
Vorzeichen jedes von null verschiedenen Änderungswerts verwenden. Ein Ende
genau auf der letzten Grenze verbraucht keinen weiteren Änderungswert.

Inc, Obscure und AlphaObscure sperren bei `oldZ >= level`; Same, Shadow,
ShadowObscure und Alpha erst bei `oldZ > level`. Die Obscure-Policies können
gesperrte Pixel auf der P710-Checkerphase zeichnen. Index `254` schattiert den
vorherigen RGB565-Zielwert über die Shade Table, sofern Schatten nicht
deaktiviert sind. Ein ausgewähltes Literal stempelt auch dann die Strip-Tiefe,
wenn sein Marker ignoriert wird. Alpha liest sein Sidecar am rohen Byteoffset
des Farbliterals; ein transparenter Lauf und ein explizit gespeicherter
Palettenindex `0` bleiben dadurch verschieden. Bei einem Rundungsmodus ungleich
`FE_TONEAREST` führt C++ die beiden Alpha-Policies aus, weil sein historischer
Mischer dem Prozessrundungsmodus folgt. Eine Rust-Ablehnung ist endgültig.

Ein direkt vollständig ausgeclipptes oder flächenloses Sprite bleibt in den
bisherigen Clip-Pfaden wie in P710 ein erfolgreicher früher No-op vor dem
Zugriff auf Palette und Pixeldaten. Die geclippten Shadow-/Intensity-Einstiege
behalten diesen Erfolg auch mit Z-Puffer und bei einem leeren oder invertierten
Schnitt; die ungeclippten Einstiege lehnen einen leeren Frame ab. Beim
Shadow-Override validiert die C++-Brücke
auch einen vollständig ausgeclippten Stream vor dem niedrigeren Effect-Kernel;
ein dort defekter Stream bleibt daher abgelehnt.
Überlappt ein tatsächlich verbrauchtes ETRLE-Präfix oder ein referenzierter
Paletteneintrag die Zielallokation, erzeugt Rust keine widersprüchlichen
Borrows. Die Color-Outline-Brücke bewertet jeden sichtbaren Marker getrennt:
Index `254` liest nie die Palette und schreibt nur bei exaktem `TRUE`.
Disjunkte Aliase, rein transparente Läufe, deaktivierte Marker und
Überschneidungen nur mit ungenutztem Tail-Padding behalten dort nach
vollständiger Vorprüfung das beobachtete C++-Verhalten. Outline-Shadow lehnt
dagegen die Überlappung des gesamten deklarierten ETRLE-Bereichs mit dem Ziel
ab, weil bereits die Produktionsbrücke diesen stärkeren P710-Vertrag besitzt.
Die direkte Outline-Shadow-ABI benötigt eine Shade Table nur, wenn nach
Clipping, Transparenz und Markerentscheidung mindestens ein sichtbares Pixel
tatsächlich schattiert wird; dann muss sie ausgerichtet, vollständig
initialisiert, mindestens 65.536 Einträge groß und vom Ziel disjunkt sein. Die
allgemeine Shadow-Produktionsbrücke prüft die vollständige globale Shade Table
und ihre Disjunktheit unabhängig vom sichtbaren Inhalt und erhält damit den
stärkeren P710-Vertrag. Der Z-Tabellenpfad prüft beide vollständigen
Zielbereiche und die Tabelle ebenfalls dann, wenn Transparenz oder Tiefe alle
Pixel sperrt. Würde ein Literal seine aktive
ETRLE-, Paletten-, Objekt- oder Frame-Metadatenquelle überschreiben, lehnt die
Brücke den Aufruf ohne Teilzeichnung ab. Der World-Z-Pfad erhält denselben
starken Aliasvertrag der C++-Brücke, liest innerhalb der Rust-ABI aber keine
durch Z gesperrten Paletteneinträge. Diese Eingaben besitzen im
zweiphasigen C++-Dekoder kein allgemein sicheres Verhalten. In C++ bleiben
insbesondere der derzeit ohne Produktionsaufrufer vorhandene
ObscuredColor-Pfad und wirklich
kapazitätslose Rohpufferpfade.

### Vergleich und Grenzfälle

Der Produktionsvergleich verwendet 13 gültige und 28 fehlerhafte
synthetische STCI-Dateien mit zwei normalen Sprites, leeren Frames und langen
Läufen. Der Testcode ergänzt davon getrennte synthetische Color-Outline-,
Outline-Shadow- und allgemeine Shadow-Ströme. Beide Builds verarbeiteten
jeweils 303 Ladevorgänge und
73.829 C++-Zeichenszenarien. Im Rust-Build erreichten 68.344 vergleichbare
Fälle zusätzlich die Rust-ABI. Der C++-Build meldete 152.505, der Rust-Build
mit zusätzlichem Vergleich 300.159 Prüfungen. Bei den transparenten
Fixture-Zeichnungen stimmten Rückgabewert und gesamte Zielallokation
einschließlich Zeilenpadding sowie Schutzbereichen mit dem unabhängigen
`.rgb565le`/`.mask`-Oracle überein. Color-Outline wurde gegen einen unabhängig
im Test aufgebauten Erwartungspuffer und anschließend zwischen C++ und Rust
bytegleich geprüft. Die getrennten C++- und Rust-Produktionsbuilds prüfen die
Outline-Shadow-Fixtures gegen dieselben unabhängig aufgebauten Sollpuffer.
Der instrumentierte Rust-Vollbereich prüft alle 65.536 möglichen
RGB565-Zielwerte und den vollständigen Zielpuffer einschließlich
Zeilenpadding. Die direkten Rust-Tests prüfen zusätzlich alle Zielwerte für
beide Markerzustände. Enthalten sind außerdem alle 65.536
Outline-Farbwerte, vollständige und teilweise Clips, gerader und ungerader
Pitch sowie ausgerichtete und fehlausgerichtete Zielanfänge.

Der allgemeine Shadow-Vollbereich führt im instrumentierten Rust-Build den
produktiven `OutlineShadowClip`- und den `Shadow`-Dispatch jeweils gegen einen
unabhängig aus der Shade Table aufgebauten Sollpuffer aus. Das Fixture enthält
ausschließlich normale Literale und deckt alle 65.536 RGB565-Zielwerte ab.
Rückgabewert, vollständiger Zielpuffer einschließlich Randpixeln und
Zeilenpadding, ETRLE-Quelle sowie Shade Table bleiben kontrolliert. Die
kleinen gemeinsamen Fixtures laufen in getrennten Produktionsbuilds auch über
den eigentlichen C++-`Shadow`-Einstieg und prüfen transparente Läufe,
Literalindizes `0` und `254` sowie explizites und globales Clipping.

Der Z-Tabellenvergleich führt alle acht öffentlichen Shadow-/Intensity-Einstiege
mit demselben synthetischen 6×2-ETRLE über C++ und Rust aus. Er vergleicht die
vollständigen Farb- und Z-Puffer einschließlich Padding, strikte Tiefe,
Schreib- und NB-Regel sowie explizites und globales Teilclipping. Ein erst in
der zweiten Zeile fehlerhafter Strom erreicht Rust genau einmal und lässt beide
Puffer unverändert. Falscher Pitch, Null- und Fremd-Zeiger, Farb-/Z-Alias,
abweichende registrierte Geometrie, Zielgrenzen und ein ETRLE-Alias zum
Z-Puffer werden vor Rust abgewiesen. Vollständig ausgeclippte, invertierte und
flächenlose Clipfälle bleiben frühe No-ops ohne ABI-Aufruf. Zwei absichtlich
erzwungene Rust-Ablehnungen belegen den fehlenden C++-Fallback für Schreiben
und NB.

Der World-Z-Vergleich verwendet dasselbe synthetische 5×2-ETRLE in einem
registrierten 8×4-Farb- und Z-Puffer. Alle vier öffentlichen Einstiege
vergleichen Rückgabewert sowie beide vollständigen Puffer einschließlich
Zeilenpadding. Enthalten sind transparente Läufe, die Palettenindizes `0` und
`254`, unsigned Tiefen unter, gleich und über `0x8000`, globales und explizites
Clipping sowie negative Spriteoffsets. Ein zusätzlicher Fall belegt, dass ein
durch Z gesperrter Index `255` keine kurze Palette überliest. Der C++- und der
Rust-Build bestanden jeweils 380 Prüfungen; das instrumentierte Rust-Ziel
bestand 406. Sein Paletten-Linker-Wrapper beobachtete 13 ABI-Aufrufe, davon
fünf mit Z-Schreiben und acht NB. Ein fehlerhafter Folgestrom, eine abweichende
deklarierte Breite und zwei absichtlich erzwungene Ablehnungen blieben atomar
und ohne C++-Fallback. Frühe Clip- und Blankframe-No-ops erreichten Rust nicht.
Der Outline-Z-Wrapper beobachtete 21 Aufrufe: 15 WriteZ und sechs NB, elf mit
aktivierter und zehn mit deaktivierter Outline. Seine Fälle ergänzen Marker
`254`, die Z-Stempelung normaler Literale, Flags `0`, `1`, `2` und `255`,
inklusive Tiefengleichheit und einen Wert direkt darüber.

Der Land-Gradient-Wrapper zählte acht ABI-Aufrufe, davon fünf mit
Z-Schreiben, drei ohne Z-Schreiben und zwei ohne Z-Puffer. Vier gemeinsame
gültige Szenarien ergaben in den C++- und Rust-Produktionspfaden für die
vollständigen Farb- und Z-Puffer denselben Digest `32f9f70d143b89de`.
Abgedeckt sind ein flaches getöntes Patch, die diagonale P710-Interpolation,
vorzeichenbehaftete Objektversätze, Transparenz, die inklusive unsigned
Tiefengrenze sowie Schreib- und NB-Regel. Ungültige Banken, unsichere
Gradient-Ecken, fehlerhafte ETRLE-Ströme und Aliasfälle bleiben atomar.
Vollständig ausgeclippte und leere Frames dispatchen nicht; eine erzwungene
Rust-Ablehnung hat keinen C++-Fallback. Ein direkter Rust-Test übernimmt alle
65.536 RGB565-Palettenwerte. Diese Vollabdeckung ist Rust-only. Die Mutation
der Tiefengrenze von `oldZ <= depth` zu `oldZ < depth` ließ den Gleichheitsfall
gezielt scheitern und wurde zurückgenommen.

Der Tile-Z-Vergleich führt alle sieben produktiven Policies auf denselben
synthetischen Strips durch den C++- und Rust-Pfad. Rückgabewert sowie die
vollständigen Farb- und Z-Puffer einschließlich Padding stimmen bytegleich;
beide Pfade erzeugten den Digest `d71e5171aea9ab32`. Der reguläre Test bestand
167, das instrumentierte Dispatch-Ziel 173 Prüfungen. Sein Wrapper beobachtete
21 ABI-Aufrufe mit der Policyverteilung 13/1/1/2/1/2/1. Abgedeckt sind
Stripgrenzen bei 3 und 20 Pixeln, Zeilenrücksetzung, Linksclip, transparente
Läufe, unsigned Tiefengleichheit, Marker, Checkerphase sowie Alpha `0`, `128`
und `255` am rohen ETRLE-Byteoffset. Ein geänderter Rundungsmodus bleibt in
C++; eine erzwungene Rust-Ablehnung löst keinen C++-Fallback aus. Der direkte
Rust-Test prüft zusätzlich sämtliche 65.536 RGB565-Palettenwerte. Eine Mutation
der Inc-Gleichheitsgrenze von `>=` zu `>` ließ den qualifizierten Grenztest
gezielt scheitern und wurde zurückgenommen.

Die Videoobjektbrücke bestand mit 223 regulären und 318 Prüfungen im
Rust-Dispatch-Ziel. Ihr Linker-Wrapper beobachtete 14 transparente
Rust-Aufrufe, davon zwölf gültige und zwei defekte, sowie sieben
Color-Outline-Aufrufe, davon sechs gültige und einen defekten. Zehn
Outline-Shadow-Aufrufe umfassten sechs gültige, drei fehlerhafte und eine
absichtlich erzwungene Rust-Ablehnung; letztere belegt, dass kein
C++-Fallback folgt. Der erweiterte Effect-Test bestand regulär 480 Prüfungen
und im Rust-Dispatch 600. Der rohe Outline-Shadow-Wrapper zählte acht Aufrufe,
davon drei mit Markermodus `0` und fünf mit Markermodus `1`. Der
Translucent-Z-Wrapper zählte 16 Aufrufe: 13
gültige, einen fehlerhaften und zwei absichtlich abgelehnte ohne
C++-Fallback. Neun verwendeten das Z-Schreibflag und sieben NB. Die Fälle
umfassen beide historischen Masken, `UINT32_MAX` und `0x80000010`, negative
Frameoffsets, explizites und globales Clipping, Transparenz, die
Palettenindizes `0`, `254` und `255` sowie vollständige Farb- und Z-Puffer.
Der Pixelate-Z-Wrapper zählte zehn Aufrufe: sieben gültige, einen fehlerhaften
und zwei absichtlich abgelehnte ohne C++-Fallback. Sechs Aufrufe verwendeten
das Z-Schreibflag und vier NB. Die vollständigen Farb- und Z-Puffervergleiche
decken die physische Checkerphase mit `pitch % 4 == 2`, Teilclips, negative
Frameoffsets, unsigned Tiefen unter, gleich und über `0x8000`, Transparenz
sowie die Palettenindizes `0`, `254` und `255` ab. Obscured-Aufrufe erreichen
diese ABI nicht. Der Obscured-Z-Wrapper zählte sieben Aufrufe: fünf gültige,
einen fehlerhaften und einen absichtlich abgelehnten ohne C++-Fallback. Die
vollständigen Farb- und Z-Puffervergleiche decken strikte unsigned Tiefe,
beide Checkerzweige, `pitch % 4 == 2`, Top-Clipping, negative Frameoffsets,
Transparenz sowie `0`, `254` und `255` ab. Der OutlineObscured-Wrapper zählte
20 Aufrufe: 18 gültige, einen fehlerhaften und einen absichtlich abgelehnten
ohne C++-Fallback. Der Vergleich prüft beide öffentlichen Einstiege und ihre
verschiedenen Tiefenschwellen, den Vollclip als echte Clipsemantik, beide
Checkerphasen, Marker-Z-Erhaltung, Z-Stempelung, Outline-Flags `0`, `1`, `2`
und `255`, `pitch % 4 == 2`, Top-Clipping, einen negativen Frameoffset,
`0xffff`, die Indizes `0`, `254` und `255` sowie vollständige Farb- und
Z-Puffer einschließlich Padding. Der Non-Z-Wrapper zählte acht
gültige Aufrufe, einen
fehlerhaften Strom und eine absichtlich erzwungene Ablehnung; zwei der
gültigen Aufrufe verwendeten `IntensityTable`. Der Z-Wrapper zählte 17
Aufrufe: 14 gültige, einen
fehlerhaften und zwei absichtlich abgelehnte. Zehn verwendeten `ShadeTable`,
sieben `IntensityTable`, neun das Z-Schreibflag und acht das NB-Flag. Eigene
Gegenproben erfassen einen leeren Frame ohne Palette, gültige und defekte
vollständig ausgeclippte Overrides, direkte und beide Managerpfade mit genau
einem benötigten Paletteneintrag, einen disjunkten Quellbereich im Padding,
einen transparenten Eingabe-Alias, einen unbenutzten fehlausgerichteten
Palettenzeiger, ungenutztes ETRLE-Tail-Padding, einen ausgeclippten hohen
Palettenindex und einen ETRLE-Literal-Alias sowie gekreuzte
Ziel-/Paletteneinträge und aktive Frame-Metadaten. Die Outline-Gegenproben
prüfen zusätzlich die Flags `0`, `1`, `2` und `255`, eine kurze oder bei
reinen Markern unbenutzte Palette, eine fehlerhafte Folgezeile und den frühen
vollständig ausgeclippten No-op. Ein deaktivierter Marker mit
Präfixüberlappung bleibt als sicherer C++-No-op erhalten; der entsprechende
aktive Marker und ein aktiver Marker, der einen später benötigten
Paletteneintrag überschreiben würde, werden vor Rust atomar abgelehnt.
Die deaktivierte Variante erhält denselben Paletteneintrag und liest ihn im
C++-Fallback für das nachfolgende Literal.
Die allgemeinen Shadow-Gegenproben prüfen fehlende unbenutzte Palette,
tatsächliche Breite statt Pitch-Padding, fremde und entsperrte Ziele, den
vollständigen deklarierten ETRLE-Alias, leere ungeclippte Frames sowie frühe
Erfolge für vollständig ausgeclippten oder invertierten `ShadowClip`. Der
Shadow-Override weist einen vollständig ausgeclippten fehlerhaften Strom
weiterhin vor Rust ab; Transparenz hat bei kombinierten Flags weiterhin
Vorrang.
Der TransShadow-Produktionsvergleich bestand im C++- und im Rust-Build mit
jeweils 1.481 Prüfungen; das instrumentierte Rust-Dispatch-Ziel bestand 1.554.
Jeder der zehn Nicht-Alpha- und acht External-Alpha-Einstiege wurde einzeln
der erwarteten ABI und Policy zugeordnet. Die Wrapper beobachteten jeweils 27
Aufrufe: 9/6/4/4/4 auf Plain, WriteZ, NoWriteZ, Obscured und ObscuredTest ohne
externe Alphaquelle sowie 19/4/2/2 auf die vier External-Alpha-Policies.
Vollständige Farb- und Z-Puffer einschließlich Rand, Padding und Schutzbereichen decken
Tiefengrenzen, die Indizes `0`, `254` und `255`, Transparenz, Ignore-Werte,
Checkerphasen, `pitch % 4 == 2`, Top-Clipping, `0xffff`, fehlerhafte
Folgezeilen und frühe vollständig ausgeclippte No-ops ab. Ein nativer
Vollbereich vergleicht alle 65.536 ShadeTable-Zielwerte. Der Alpha-127-Test
vergleicht alle unabhängigen Rot-, Grün- und Blau-Kanalpaare gegen das echte
C++-`blendWithAlpha`; wegen der kanalweisen Operation ist diese Zerlegung
vollständig. Der External-Alpha-Test vergleicht zusätzlich alle 256 Alphawerte
mit allen unabhängigen RGB565-Kanalpaaren, insgesamt 1.572.864 Fälle. Ein
`FE_DOWNWARD`-Gegenfall belegt für externes und festes Alpha den beabsichtigten
C++-Fallback. Weitere Fälle
prüfen den historischen kumulativen Linksclip-Cursor, exakte und um ein Byte
zu kurze Sidecars, Zielaliase, den erlaubten Source-/Alpha-Lesealias,
endgültige Rust-Ablehnung ohne Retry und `i64::MIN` als atomar abgelehnte
Koordinatengrenze.
In den transparenten und Color-Outline-Pfaden laufen disjunkte,
transparente und reine Tail-Aliase bytegleich über C++; aktive
Quellüberschreibungen werden ohne Teilzeichnung abgelehnt. Die 58
Rust-Tests prüfen zusätzlich uninitialisiertes Tail-Padding, ein ausgeclipptes
uninitialisiertes Literal, eine erst in der Folgezeile erkennbare
Fehlstruktur, die reine Steuerbyteprüfung, einen leeren Präfix-Alias, die
Outline-Shadow-Modi `0` und `1`, die Ablehnung von `2` und `255`, eine kurze
oder überlappende Shade Table und die Überlappung nur mit ungenutztem
ETRLE-Tail. Der Vollbereichstest ruft die allgemeine Shadow-ABI und die neue
Z-Tabellen-ABI mit Literal `1` für alle 65.536 Zielwerte auf und prüft beim
Z-Pfad zusätzlich jede geschriebene Tiefe sowie unterschiedliches Tail-Padding
beider Puffer. Weitere Z-Fälle prüfen die vorzeichenlosen Schwellen `0`, `1`,
`0x8000` und `0xffff`, Write/NB, Teilclipping, ungeraden Pitch, abweichende
Geometrie sowie Ziel-, ETRLE-Tail- und Tabellenaliase. Ein getrennter Test mit
gemischten Läufen unterscheidet Transparenz von den gespeicherten Indizes `0`,
`254` und `255`. Die World-Z-ABI kopiert in 256 Durchläufen alle 65.536
RGB565-Palettenwerte und prüft zusätzlich inklusive Tiefengrenzen, Write/NB,
unterschiedliche Zielkapazitäten, fehlerhafte Folgeströme, Aliase und eine nur
für den tatsächlich benötigten Index `0` gültige Palette. Der
Outline-Z-Test ergänzt Marker- und Nichtmarkerfälle bei Tiefengleichheit und
einen Wert direkt darüber, WriteZ/NB, Flags `0`, `1`, `2` und `255`, kurze
oder unbenutzte Paletten, atomare Fehler und alle 65.536 Outline-Farben. Eine
gezielte Mutation von `oldZ > depth` zu `oldZ >= depth` wurde vom Grenztest
erkannt und anschließend zurückgenommen. Der
Translucent-Z-Vollbereichstest verwendet beide historischen Masken und jeden
der 65.536 RGB565-Werte einmal als Quell- sowie einmal als Zieloperand. Ein
weiterer Fall prüft freie 32-Bit-Masken, Write/NB, Transparenz, die drei
besonderen Palettenindizes, Schutzbereiche und eine erst in der Folgezeile
erkennbare Fehlstruktur. Der Pixelate-Z-Vollbereichstest kopiert in 256
Durchläufen alle 65.536 RGB565-Palettenwerte auf die ausgewählten
Checkerpositionen. Weitere Fälle wechseln die physische Basisadressphase,
verwenden einen Zwei-mod-vier-Pitch, Top-Clipping bei negativem Frame-Y,
Write/NB, Tiefenschwellen, eine kurze tatsächlich benötigte Palette und eine
erst in der Folgezeile erkennbare Fehlstruktur. Die OutlineObscured-Tests
decken dieselben Adressphasen, beide Eintrittsarten, alle vier Outline-Flags,
kurze beziehungsweise unbenutzte Paletten, atomare Fehlerablehnung und alle
65.536 RGB565-Outline-Farben ab. Die direkten TransShadow-Tests prüfen alle
fünf Policies, beide Zieladressphasen, atomare ABI-Fehler, alle 65.536
Palettenfarben sowie den vollständigen External-Alpha-Kanalraum ab. Die
Palette-Vollabdeckung ist Rust-only; der native C++/Rust-Vergleich deckt
stattdessen den vollständigen ShadeTable-Zielraum und beide Alpha-Mischer ab. Der
Shade-Table-Test bestand 278 Prüfungen für
fehlende, nicht zu öffnende, kurze, mit Rückgabefehler oder Ausnahme
abbrechende sowie vollständige Dateien.

Bei fehlerhaften Dateien sind kurze Shade Tables die einzige absichtliche
Änderung: P710 veröffentlichte zuvor teilweise uninitialisierte Paletten. Der
neue Stand verwirft den Leseversuch, räumt alle bis dahin angelegten Tabellen
auf und verwendet den vorhandenen Regenerationspfad. Vollständige Tabellen
bleiben unverändert.

Der gemeinsame Debug-Build bestand den 35-Test-Fokus. Der getrennte
C++-ETRLE-Build bestand `images.resource_and_pixels`,
`rendering.original_vobject_bridges`, `rendering.original_effect_kernels` und
`rendering.original_world_z_kernels` einschließlich Fixture-Erzeugung 5/5.
Die erweiterte Auswahl mit dem VFS-Produktionsprovider bestand 7/7.
Der vorherige isolierte Neuaufbau bestand mit GCC 14, ASan, UBSan und LeakSanitizer
11/11 Tests. Dieser Lauf deckt Bild-, STCI-, VFS-, World- und Effect-Code ab,
nicht die Plattformbrücke. Der endgültige rekonstruierte Baum bestand
denselben 11-Test-Satz mit Clang 23.1.8, ASan, UBSan und LeakSanitizer. Die
Effect-Ziele meldeten im regulären Fokus 480 und 600 Prüfungen. Ein
vollständiger produktäquivalenter Clang-23-Debug-Build desselben Baums bestand
35/35 CTest-Ziele. Die Tile-Z-Ziele bestanden zusätzlich isoliert mit Clang 23,
ASan, UBSan und LeakSanitizer 4/4 Tests. Die vorherigen Bridge-, World- und
Effect-Ziele bestanden zusätzlich 6/6 Tests
mit Clang 19 und der vorhandenen GNU-UBSan-Laufzeit. Das
Spielbinary enthält
`ja2_blt_etrle_to_16`, `ja2_blt_etrle_outline_to_16`,
`ja2_blt_etrle_outline_shadow_to_16` und
`ja2_blt_etrle_outline_z_to_16` sowie
`ja2_blt_etrle_shadow_to_16`, `ja2_blt_etrle_table_z_to_16` und
`ja2_blt_etrle_palette_z_to_16`,
`ja2_blt_etrle_translucent_z_to_16` und
`ja2_blt_etrle_pixelate_z_to_16` sowie
`ja2_blt_etrle_obscured_z_to_16` und
`ja2_blt_etrle_outline_obscured_z_to_16` sowie
`ja2_blt_etrle_trans_shadow_to_16` und
`ja2_blt_etrle_trans_shadow_alpha_to_16` sowie
`ja2_blt_etrle_land_gradient_to_16` und `ja2_blt_etrle_tile_z_to_16` zusammen
mit den sieben bisherigen Rust-ABI-Symbolen, insgesamt 22, und beantwortet
`--help`.

### A9-Rendernachweis im Produktionspfad

Zwei getrennte Clang-23-Debug-Builds verwendeten denselben Enginebaum,
getrennte gleich erzeugte Profile und dieselben schreibgeschützten Spieldaten.
Im Rust-Build waren alle fünf Rust-Schalter aktiv; im C++-Vergleichsbuild war
nur `P710_RUST_ETRLE_BLIT` ausgeschaltet. Ein
ausschließlich im lokalen Messbuild vorhandener Linker-Wrapper ließ die normale
Initialisierung durchlaufen, lud anschließend `A9.dat` mit `LoadWorld` und
zeichnete die Karte einmal mit `RenderWorld`. Beide Programme beendeten sich
mit Status 0.

Der Rust-Build führte dabei 52 akzeptierte Aufrufe von
`ja2_blt_etrle_tile_z_to_16` aus: 45 mit der Policy `Inc` und 7 mit `Same`.
Der C++-Build führte erwartungsgemäß keinen Rust-Aufruf aus. Beide Varianten
lieferten für den World-Viewport von 1280 × 600 Pixeln denselben FNV-1a-Hash
`830d64ba7d0dae52` und für dessen Z-Puffer denselben Hash
`3069acf61cacd00a`. Ein weiterer Rust-Lauf wiederholte beide Hashes und die
Aufrufzahlen unverändert.

Der Vergleich beschränkt sich bewusst auf den World-Viewport, weil der
einmalige `RenderWorld`-Aufruf andere Bereiche des Framebuffers mit Resten der
Initialisierungsanzeige zurücklässt. Die synthetischen CTests vergleichen
weiterhin die vollständigen Ziel- und Z-Puffer einschließlich Schutzbereichen
bytegenau. Der A9-Lauf ergänzt diese Tests um den tatsächlichen Kartenrenderer,
deckt in dieser Szene aber nur `Inc` und `Same` ab. Spielzustand, Eingaben und
ein vollständiger Gameplay-Ablauf bleiben offen.

Der aktuelle Enginebaum und beide Vergleichsvarianten werden mit den
Befehlen in [rust/README.md](../README.md#aktuellen-integrierten-enginebaum-erzeugen)
erzeugt. Die maßgeblichen CTests lassen sich anschließend gezielt ausführen:

```sh
pattern='^(vfs[.]production_provider|stci[.]rust_dispatch|images[.]resource_and_pixels|rendering[.](rgb565_rust_dispatch|original_vobject_bridges|original_effect_kernels|original_world_z_kernels|original_shadow_kernels|original_tile_kernels|etrle_rust_dispatch|etrle_shadow_rust_dispatch|etrle_world_z_rust_dispatch|etrle_transshadow_rust_dispatch|etrle_tile_rust_dispatch|etrle_shade_table_input)|tactical[.]original_sector_exit_.*|inventory[.]original_kit_stack_.*|combat[.]original_melee_battle_end_.*)$'
ctest --test-dir .local-build/current-etrle/rust \
  -R "$pattern" --output-on-failure --no-tests=error
cargo test --manifest-path rust/Cargo.toml -p ja2_blit_ffi --locked --offline
```

## Prüfergebnis der ursprünglichen Blitter-Integration

| Build unter `.local-build/p710-blit/` | `P710_RUST_BLIT` | `P710_RUST_SLF` | CTests | Menü und Dialog |
| --- | --- | --- | --- | --- |
| `cpp` | OFF | OFF | 37/37 | OK |
| `rust` | ON | OFF | 38/38 | OK |
| `slf` | OFF | ON | 37/37 | OK |
| `combined` | ON | ON | 38/38 | OK |

- `rendering.rgb565_rust_parity` prüfte 56 Fälle im separaten Build
  `oracle` gegen die C++-Funktion mit ausgeschaltetem Rust-Blitter.
  Der [Test](tests/compare.cpp) setzt die Puffer zwischen den Aufrufen
  zurück und prüft Rückgabewert, alle Zielbytes und die getrennte Quelle
  gegen unabhängige Sollwerte. Er erfasst Randpixel, Zeilenpadding,
  16 Schutzbytes je Seite bei freien Puffern, leere Rechtecke, falsche
  Zeilenlängen, Koordinaten, Ausrichtung, Überlappungen und gemeinsame
  Allokationen. Alle 58 Prüfungen von `rendering.original_raw_kernels`
  bestanden ebenfalls.
- `rendering.rgb565_rust_dispatch` wiederholte dieselben 56 Fälle über
  den eingeschalteten Engine-Pfad. Ein Linker-Wrapper prüfte Kapazität,
  Zeilenlänge und Abmessungen beider Puffer gegen die Registrierung.
  Er zählte 20 echte Rust-Aufrufe und 36 C++-Fälle. Im 57. Fall erzwang
  er eine Ablehnung für eine gültige Kopie. Ziel und Rückgabewert belegen, dass kein
  zweiter Kopierversuch erfolgt. Nur dieses Testziel enthält den Wrapper.
- `nm` bestätigte im jeweiligen Spielbinary genau die eingeschalteten
  Rust-Funktionen. Beim Wechsel von OFF über ON zurück zu OFF im selben
  `native-core`-Build verschwanden Rust-Symbol und zusätzlicher Test
  wieder. Der SLF-Vergleich bestand in allen vier Builds.
  19 eigenständige Cargo-Tests und die acht [M3-CTests](../M3.md)
  bestanden. Die zwei im Cargo-Standardlauf ausgelassenen Vergleiche
  liefen über `rust/compare.sh` und `stci.header_parity`.
  Formatierung, Clippy und die Prüfung des Diffs einschließlich der
  neuen Dateien waren fehlerfrei.
- Fünf zusätzliche native Tests mit GCC 14, ASan, UBSan und LeakSanitizer
  bestanden. Die Instrumentierung betrifft die C++-Seite. Auch mit
  `CMAKE_BUILD_TYPE=Release` und beiden Rust-Optionen bestanden die vier
  nativen Tests für Pfadauswahl, Rohkopien und VFS einschließlich der
  Fixture-Erzeugung sowie alle 19 eigenständigen Rust-Tests mit `--release`.

### Spieltest

Alle vier Builds erreichten im isolierten Xvfb-Fenster (1280 × 720)
das Hauptmenü und beendeten sich über `q` mit Status 0. Bei einem zweiten
Lauf stimmten die SHA-256-Werte des Fensterinhalts an allen fünf Messpunkten
zwischen den Builds überein. Nach Abbruch des Dialogs war das Optionsbild
bytegleich mit dem vorherigen. Bei der Rückkehr unterschied sich das
Hauptmenü in allen vier Builds gleichermaßen vom Startbild. Der zusätzliche
Pixelvergleich in `cpp` und `rust` ergab jeweils 2.288 veränderte Pixel
in den Zeilen 12–18, 388–521 und 700–708. Die Ursache ist offen.

Ein separat aus den Objekten von `rust` gelinktes Messprogramm zählte
beim reinen Start und Beenden **keinen** Aufruf von `Blt16BPPTo16BPP`.
Erst die Rückfrage in `Ja2/MessageBoxScreen.cpp` führte zu zwei echten
Rust-Aufrufen. Der erste sicherte 315 × 73 Pixel ab (482, 323), der zweite
stellte sie wieder her. Beide lieferten 1. Der Messlauf hatte dieselben
Fensterprüfsummen wie die vier regulären Binaries. Es wurde keine Partie
gestartet. Die Laufzeit und das Verhalten im Gameplay bleiben offen.

## Reproduktion ab dem Checkout

Auf der VM sind beide Patches schon angewandt. Auf einer frischen
[M2-Rekonstruktion](../README.md) nach Anwendung von `rust/m2-engine.patch`
folgt einmalig der Blitter-Patch.

```sh
git apply --check --directory=engine-source rust/m3-blit-engine.patch
git apply --directory=engine-source rust/m3-blit-engine.patch
```

### Direkter Vergleich und Rust-Tests

```sh
b=.local-build/p710-blit/oracle
export CARGO_TARGET_DIR="$PWD/$b/cargo"
cmake -S rust/ja2-blit-ffi -B "$b" -DCMAKE_BUILD_TYPE=Debug \
  -DCMAKE_C_COMPILER=clang-19 -DCMAKE_CXX_COMPILER=clang++-19 \
  -DP710_FREETYPE_ROOT="$HOME/workspace/ja2-build-deps/freetype-2.15.0-system-zlib/prefix"
cmake --build "$b" --parallel 4 --target rgb565_compare p710_native_raw_blitters_tests
ctest --test-dir "$b" -R '^rendering\.(original_raw_kernels|rgb565_rust_parity)$' --output-on-failure --no-tests=error
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo test --manifest-path rust/Cargo.toml --workspace --locked --offline
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets --locked --offline -- -D warnings
git diff --check
```

### Native Builds und CTests

```sh
set -eu
deps="$HOME/workspace/ja2-build-deps"
export CARGO_NET_OFFLINE=true
for variant in cpp rust slf combined; do
  case "$variant" in
    cpp)      blit=OFF slf=OFF ;;
    rust)     blit=ON  slf=OFF ;;
    slf)      blit=OFF slf=ON ;;
    combined) blit=ON  slf=ON ;;
  esac
  b="$PWD/.local-build/p710-blit/$variant"
  export CARGO_TARGET_DIR="$b/cargo"
  cmake -S engine-source/platform/linux -B "$b" -DCMAKE_BUILD_TYPE=Debug \
    -DCMAKE_C_COMPILER=clang-19 -DCMAKE_CXX_COMPILER=clang++-19 \
    -DP710_RUST_BLIT="$blit" -DP710_RUST_SLF="$slf" -DBFVFS_WITH_SLF=ON \
    -DP710_MULTIPLAYER=OFF -DP710_VFS=ON \
    -DSDL3_DIR="$deps/sdl3-x11-linked/prefix/lib/cmake/SDL3" \
    -DP710_FFMPEG_ROOT="$deps/ffmpeg-7.1.5-movies/prefix" \
    -DP710_FREETYPE_ROOT="$deps/freetype-2.15.0-system-zlib/prefix"
  set -- p710_native_game \
    p710_native_tile_database_capacity_tests p710_native_vobject_bridge_tests \
    p710_native_quantizer_tests p710_native_overlay_scroll_tests \
    p710_native_indexed_surface_tests p710_native_background_tests \
    p710_native_world_blitter_tests p710_native_raw_blitters_tests \
    p710_native_shadow_blitters_tests p710_native_effect_blitters_tests \
    p710_native_tile_blitters_tests p710_native_scroll_tests \
    p710_native_presentation_tests p710_native_scroll_refresh_tests \
    p710_native_video_tests p710_native_video_viewer \
    p710_native_render_tests p710_native_surface_resource_tests \
    p710_native_vfs_tests p710_native_runtime_tests \
    p710_native_menu_api_tests p710_native_image_tests \
    p710_native_render_resource_guard_tests
  if [ "$blit" = ON ]; then set -- "$@" p710_native_rust_blit_tests; fi
  cmake --build "$b" --parallel 4 --target "$@"
  pattern='^(rendering\.|video\.|vfs\.|runtime\.original_profile_boundaries$|images\.|ui\.original_menu_apis$|world\.original_render_resource_guards$)'
  xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp -noreset' \
    ctest --test-dir "$b" -R "$pattern" --output-on-failure --no-tests=error
  if [ "$slf" = ON ]; then decoder=rust; else decoder=cpp; fi
  sh rust/compare.sh "$b/foundation" "$decoder"
  nm -g --defined-only "$b/p710_native_game" | grep -E ' T ja2_(blt|slf)' || true
done
```

Bei einem Wiederholungslauf ohne `-noreset` meldete SDL in
`video.presentation_fit` beim erneuten Öffnen eines Fensters einmal
`x11 not available`. Mit `-noreset` bestanden alle vier Testläufe
und zehn zusätzliche Wiederholungen dieses Tests im Build `slf`.

Der zusätzliche Lauf mit `P710_SANITIZERS` benutzt die schon vorhandene
GCC-Laufzeit. Für die X11-Tests und die Leak-Prüfung wurde die Ausführung
außerhalb der Prozess-Sandbox benötigt.

```sh
b=.local-build/p710-blit/sanitizers
export CARGO_TARGET_DIR="$PWD/$b/cargo" CARGO_NET_OFFLINE=true
cmake -S engine-source/tests/native-core -B "$b" -DCMAKE_BUILD_TYPE=Debug \
  -DCMAKE_C_COMPILER=gcc -DCMAKE_CXX_COMPILER=g++ \
  -DP710_RUST_BLIT=ON -DP710_SANITIZERS=ON \
  -DP710_FREETYPE_ROOT="$HOME/workspace/ja2-build-deps/freetype-2.15.0-system-zlib/prefix"
cmake --build "$b" --parallel 4 --target p710_native_rust_blit_tests \
  p710_native_raw_blitters_tests p710_native_background_tests \
  p710_native_world_blitter_tests p710_native_indexed_surface_tests
ctest --test-dir "$b" --output-on-failure --no-tests=error \
  -R '^rendering\.(rgb565_rust_dispatch|original_raw_kernels|original_background_buffers|original_world_z_kernels|native_indexed_surfaces)$'
```

### Lokaler Menütest in DEB13-JA2

Nur die bereits vorhandenen, schreibgeschützten Daten unter
`~/workspace/ja2-playtest/assets` verwenden. Je Lauf wurden ausschließlich
`Ja2.ini`, `Language.ini` und `vfs_config.native.ini` in ein neues Profil
kopiert. Der beschreibbare `PROFILE_ROOT` zeigt auf diese Kopie.
Der Test legt `Maps/Temp`, `Temp` und `ShadeTables` darin an.

Die lokalen Hilfsprogramme und Protokolle liegen unter
`.local-build/p710-blit/` außerhalb von Git. `stage.py` prüft die Kopie
mit `--check-profile`. `check-dialog.py` startet das Spiel mit
`/NOSOUND /WINDOW` und sendet nur an das fokussierte Spielfenster
`o`, `q`, `Esc`, `Esc`, `q`. Das durchläuft Hauptmenü, Optionen,
Rückfrage, Optionen und Hauptmenü. Die Messung speichert Prüfsummen
statt Bilddaten. Ergebnisse stehen in `ergebnisse.txt`, je Variante
in `menu.log` und `dialog.log` sowie in `probe/dialog.log` für die
separat gelinkten Zähler. `cpp/pixel-check.log` und `rust/pixel-check.log`
enthalten den Vergleich der beiden Menüzeitpunkte.

```sh
d=.local-build/p710-blit
python3 "$d/stage.py" cpp rust slf combined
for v in cpp rust slf combined; do
  xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp -noreset' \
    python3 "$d/check-dialog.py" "$v"
done
```

## Bildübertragung

Auf Baum `9290c482` wählt [video.rs](src/video.rs) die Bildbereiche für
`P710_RUST_VIEWPORT` aus. [scroll_ffi.rs](src/scroll_ffi.rs) übernimmt
die Zeilenkopie über `ja2_blt_video_transfer`. Modus 0 verarbeitet zuerst
bis zu 128 normale und dann bis zu 128 erweiterte Rechtecke. Beim Scrollen
entfallen nur erweiterte Rechtecke mit Unterkante höchstens am unteren
Rand des Spielfelds. Modus 1 kopiert das Vollbild in den Rückpuffer,
Modus 2 einen neu gezeichneten Scrollstreifen und Modus 3 das vollständige
Ergebnis in die primäre Fläche. Die Rückgabe ist eins plus die Zahl der
kopierten Bereiche. Null bedeutet Ablehnung vor der ersten Änderung
dieses Aufrufs.

Der [Adapter](../../patches/rust-video-transfer-b465.patch) leiht zwei
unterschiedliche gesperrte RGB565-Flächen bis zur Funktionsrückkehr aus.
Er übergibt die tatsächliche Kapazität und Zeilenlänge jeder Fläche.
Die Rechtecke stammen aus dem gesetzten Teil eines lokalen Arrays. Rust
prüft alle Bereiche einschließlich später ausgelassener Einträge sowie
die Adressspannen beider Puffer und der Metadaten auf Überschneidungen.
Die letzte Zeile braucht nur Platz für die sichtbaren Bytes. Die Kopie
lässt Zeilenenden unberührt. Sperren, Overlay-Hooks, Sicherung und
Wiederherstellung sowie SDL liegen weiterhin in C++. Die Rücknahme
setzt wie bisher voraus, dass die Flächen wieder gesperrt werden können.

`python3 -B rust/parity.py viewport --milestone --save-tests` verglich
C++, Rust und die Variante mit Sanitizern unter X11. Der Test
`video.frame_transfers` prüft 151 Bedingungen. Elf erfolgreiche Frames
und ein abgebrochener Versuch liefern jeweils drei vollständige
6×6-Flächen und den Tiefenpuffer, zusammen 6.912 Bytes mit SHA-256
`dc91c89c3b8ffde1ebf677ce6c53661e3774eaf67cae6bc436381bdcc4be3f3a`.
Nach dem Fehler am Ende des Scrollens gelang die Wiederholung ohne
erneutes Vormerken der Änderungen. Hinzu kommen 272 ABI-Prüfungen,
49 Kontrollen des tatsächlichen Aufrufpfads und die bisherigen 998
Prüfungen des Scrollens. Der präprozessierte C++-Referenzpfad in
`NativeVideo.cpp` blieb gegenüber dem Vorgänger bytegleich.

Der Komponentenlauf `20261216T014223.609720Z` bestand in 132,6 s mit
365 C++-, 373 Rust-, acht Format- und 21 Sanitizer-Tests, dazu 1.050
Cargo-Tests und zwei eigenständige Fixturetests. Die [Spielvergleiche](../playtest/README.md#bildübertragung)
und der Release-Start bis zum Menü in 12,2 s sind mit dem Komponentenlauf
unter `.local-build/astra-frame-d9410271/auftraege.json` verzeichnet.

## Ablauf des Bildaufbaus

Auf Baum `29a087b7` bestimmt [video.rs](src/video.rs) für
`P710_RUST_VIEWPORT` den nächsten Schritt von `RefreshNativeVideo`.
`ja2_blt_video_refresh` erhält vier Zahlen mit je 32 Bit. Sie bezeichnen
die vorherige Aktion, die unveränderten Bedingungen zu Beginn des Bildes,
deren Erfolg und die Anzahl der geplanten Scrollstreifen. Bit 0 bedeutet
Scrollanforderung, Bit 1 erzwungenes Vollbild im Spiel und Bit 2 vollständige
Overlay-Funktionen. Ein erzwungenes Vollbild hat Vorrang. Ab der erfolgreichen
Planung sind bis zu zwei Streifen möglich. Rust benötigt für die Entscheidung
weder Zeiger noch globalen Speicher.

Der [C++-Adapter](../../patches/rust-video-refresh-b465.patch) führt die
Aktionen aus und behält die Sperren, Sicherungskopien, Zeichenfunktionen
und Ausnahmebehandlung. Bei Fehlern vor dem Öffnen der Overlays endet der
Versuch direkt. Scheitert das erneute Sperren gleich nach dem Öffnen,
schließt der Adapter die Overlays ohne Übernahme. Bei späteren Fehlern
während des Scrollens fordert Rust die bisherige Rücknahme an. Erst nach
erfolgreichem `Present565` werden die Listen geleert und das Bild bestätigt.

Der X11-Test `video.refresh_flow` umfasst 220 Prüfungen in zwölf Versuchen
mit einer diagonalen Bewegung, zwei Streifen und einem erzwungenen Vollbild.
Er verweigert unter anderem jede der vier Overlay-Funktionen einzeln,
das erneute Sperren, den zweiten Streifen und die Ausgabe. Er prüft
Ausnahmen beim Öffnen und Abschließen. Ohne erneutes Vormerken gelingt
anschließend das Scrollen. Drei Bildflächen, Tiefenpuffer, Zeilenenden
und Aufrufreihenfolge ergeben insgesamt 6.939 übereinstimmende Bytes
in C++, Rust und im Sanitizer-Lauf. SHA-256 ist
`d5103404341480e23986bd8c1a95820ae0747f107603783967fdb81e68a32aee`.
3.800 ABI-Fälle prüfen die Übergänge. 75 weitere Prüfungen verfolgen
den Produktionspfad mit zehn gezielt abgebrochenen Folgen und der
unveränderten Wiederholung. Der präprozessierte C++-Referenzpfad
blieb bytegleich.

Der Komponentenlauf `20261216T015654.497700Z` bestand in 95,6 s mit
366 C++-, 376 Rust-, acht Format- und 24 Sanitizer-Tests, dazu
1.051 Cargo-Tests und zwei eigenständige Fixturetests. Der Release-Lauf
mit Menütest bestand in 11,8 s. Alle vier Berichte einschließlich der
[Spielvergleiche](../playtest/README.md#ablauf-des-bildaufbaus) sind
unter `.local-build/astra-refresh-9290c482/auftraege.json` verzeichnet.

## Scrollrichtungen

[Zwei Adapter](../../patches/rust-world-scroll-b465.patch) verwenden
mit `P710_RUST_SCROLL` fünf weitere [Rust-Funktionen](src/scroll_ffi.rs).
Die beiden ganzzahligen Projektionen rechnen mit 32-Bit-Zwischenwerten
und verengen erst das Ergebnis auf 16 Bit. Bei der Rückrechnung bleiben
die Korrektur um zwei und die Division gegen null erhalten. Die
Gleitkommafunktionen bleiben unverändert.

Der [Kern](src/scroll.rs) fasst die Pfeilrichtungen nach der Reihenfolge
von `ScrollWorld` zusammen. `HandleScrollDirections` selbst behandelt
auch kombinierte Richtungsbits. Links, rechts, oben und unten werden
einzeln geprüft. Die vier Diagonalen prüfen ihre beiden Achsen in der
jeweils ursprünglichen Reihenfolge. Die nächste Rechnung übernimmt den
Mittelpunkt nach jedem Aufruf. Bei einer abgelehnten Einzelrichtung
kann trotzdem eine Anforderung zum Verschieben des Bildes folgen.
Eine reine Richtungsprüfung verschiebt das Bild nie.

Der synchrone Rückruf erhält nur den geliehenen C++-Kontext und Werte.
`ApplyScrolling` und der Zugriff auf die Engine-Zustände bleiben in C++.
Bei einer Ausnahme stoppt Rust. C++ wirft sie vor dem Schreiben der
Ausgabekoordinaten erneut. Der Rust-Kern führt die Richtungsbits und
Schrittweiten wartender Anforderungen zusammen. Ohne Video-Scrollen
bleiben das Löschen des Tiefenpuffers und das direkte Neuzeichnen in C++.

Der native Test übernimmt die Funktionskörper bei der Konfiguration
aus den Engine-Quellen. Er protokolliert die Aufrufe mit kontrollierten
Antworten, Änderungen des Mittelpunkts und Ausnahmen an jeder erreichbaren
Position. Alle 256 Richtungskombinationen, unbekannte Bits, Extremwerte,
gemeinsame Ausgabezeiger und mehrfache Anforderungen sind enthalten.
65.065 Prüfungen, 19 ABI-Prüfungen und neun Kontrollen der tatsächlichen
Übernahme bestehen. Die 750.691 Bytes stimmen zwischen dem unveränderten
C++-Vorgänger, C++, Rust und dem Sanitizer-Lauf überein. SHA-256 ist
`5fb6fc622482728d9e82d299c2aa81f4459c5da8eec342c8bbbbabab570a146f`.
Nach Abgleich der Quellpfade und Zeilennummern in den Diagnoseaufrufen
sind beide präprozessierten C++-Dateien bei ausgeschaltetem Schalter
unverändert.

Der Komponentenlauf `20261216T022518.008767Z` bestand in 161,9 s mit
369 C++-, 373 Rust-, acht Format- und elf Sanitizer-Tests. Dazu kommen
1.058 Cargo-Tests und zwei eigenständige Fixturetests. Der Release-Lauf
bis zum Menü bestand in 12,9 s. Die vier Berichte einschließlich der
[Spielvergleiche](../playtest/README.md#scrollrichtungen) sind unter
`.local-build/astra-world-29a087b7/auftraege.json` verzeichnet.

## Kamerasteuerung

Der [Rust-Kern](src/scroll.rs) bestimmt in `MotionFrame::advance` den
nächsten Schritt von `ScrollWorld`. Er unterscheidet gesperrte Eingaben,
automatisches Folgen, Pfeiltasten und Bildschirmränder. Er berechnet
die Schritte für beide Geschwindigkeitsreihen, das Vormerken und
Anhalten der Bewegung und die Reihenfolge der Wiederherstellung.
Eine noch laufende Wartezeit am Bildschirmrand lässt gedrückte
Pfeiltasten wirksam. Nach einer abgelehnten automatischen Bewegung
können bereits ermittelte Richtungen in die manuelle Wahl eingehen.
Der acht Bit breite Trägheitszähler läuft von 255 auf null über.

Die [Schnittstelle](src/scroll_ffi.rs) übergibt die Eingaben und das
Ergebnis als Werte von 36 und 16 Bytes. Sie leiht keine Engine-Zeiger
aus. Der [Adapter](../../patches/rust-scroll-world-flow-b465.patch)
führt die angeforderte Aktion aus und übergibt den aktualisierten
Zustand. In C++ bleiben unter anderem Zielsuche, die beiden Timer,
die Geschwindigkeitsreihen, der gespeicherte Geschwindigkeitswert,
die Richtungsaufrufe und das Wiederherstellen der Oberfläche.
Die zwei Videomodi verwenden je fünf Geschwindigkeitsstufen. Ungültige
Phasen oder Tabellenzugriffe außerhalb dieser Stufen bricht der neue
Pfad ab. Die Engine setzt nur gültige Indizes. Die getrennte Prüfung
der Grenzfälle verwendet die Rust-ABI.

Die native Matrix übernimmt den vollständigen Funktionskörper aus
`renderworld.cpp`. Sie zeichnet die Eingaben, Zustandsänderungen und
Effekte in ihrer Reihenfolge auf. 96 Folgen zu je zwölf Durchläufen
ergänzen die Einzelfälle und Ausnahmen an 22 Aufrufpositionen.
5.022 Prüfungen und 372.670 Bytes stimmen zwischen dem unveränderten
C++-Vorgänger, C++, Rust und dem Sanitizer-Lauf überein. SHA-256 ist
`516e37ddfdf8707283c6d38b57140cbb6e74c60254e77e271f87ac6aa3d5b8ec`.
39 ABI- und 132 weitere Prüfungen belegen unter anderem die Übernahme
von Richtung, Geschwindigkeitsstufe, Tabellenindex und Trägheit.
Der präprozessierte C++-Pfad blieb nach Abgleich der Quellpfade und
der Zeilennummern in den Diagnoseaufrufen unverändert.

Der Komponentenlauf `20261216T023857.438243Z` bestand in 85,3 s mit
370 C++-, 376 Rust-, acht Format- und 14 Sanitizer-Tests. Dazu kommen
1.064 Cargo-Tests und zwei eigenständige Fixturetests. Der Release-Lauf
bis zum Menü bestand in 12,3 s. Belege einschließlich der
[Spielvergleiche](../playtest/README.md#kamerasteuerung) liegen unter
`.local-build/astra-motion-13638f42/auftraege.json`. Der erste abgebrochene
Spielversuch steht separat in `erstversuch.json` im selben Verzeichnis.

## Sichtgrenzen

Mit `P710_RUST_SCROLL` berechnet der [Rust-Kern](src/scroll.rs) die
Ausgangslage der Kamera, die Entscheidung bei zu großem Radarausschnitt,
die sichtbaren Sektorausgänge, die Reihenfolge der Korrekturen und die
neue Lage nach einer erlaubten Bewegung. Fünf [ABI-Funktionen](src/scroll_ffi.rs)
verwenden ausschließlich Werte. Der [Adapter](../../patches/rust-camera-limits-b465.patch)
behält die Gleitkommarechnung für die Radarpositionen, die vier Aufrufe
von `atan2`, die Diagnoseausgabe, die Engine-Variablen und die
Aktualisierung der Positionsgeräusche. Er übergibt die ursprüngliche
Winkelschwelle `3.1415926 / 2` an Rust. Dadurch bleibt eine Achse mit
einem Winkel von genau 90 Grad bereits jenseits der Schwelle.

Die Dialogprüfung reagiert nur auf das Statusbyte eins. Bei Ablehnung
löscht sie dieses Byte und lässt die Ausgänge und Diagnose unverändert.
Eine reine Positionsprüfung kann die Ausgänge ändern. Bei erzwungener
Korrektur gilt die Reihenfolge rechts, oben, unten, links. Jede Korrektur
bezieht sich auf den ursprünglichen Ausschnitt. Die letzte bestimmt die
neue Mitte. Die zweite Ausrichtung am Zellmittelpunkt bleibt erhalten,
auch wenn sich negative Werte dabei erneut ändern. Die vier veröffentlichten
Ecken stammen vom ursprünglichen Ausschnitt.

Die native Matrix prüft die Produktionskörper einschließlich aller
zehn Geschwindigkeitskombinationen, gemeinsamer Ausgabezeiger, des
vollständigen Diagnosepuffers und einer Ausnahme bei der Tonaktualisierung.
4.096 zusätzliche Fälle nutzen einen festen Startwert. Die Radarfaktoren
lassen sich binär exakt darstellen und die Umwandlungen der Radarwerte
liegen im Bereich von `INT16`. Geprüft sind 46.375 Bedingungen,
45 ABI-Fälle und 59 Kontrollen der Übernahme. Alle 1.066.564 Bytes sind
zwischen dem unveränderten C++-Vorgänger, C++, Rust und dem Sanitizer-Lauf
gleich. SHA-256 ist
`809f273c20bbe7fddd0dbf65014b7d8ba7ad038c680f6e47062a4ee1347ae311`.
Der präprozessierte C++-Pfad ist nach Abgleich der Quellpfade und der
Zeilennummern in den Diagnoseaufrufen unverändert.

Der Komponentenlauf `20261216T025003.629522Z` bestand in 76,4 s mit
371 C++-, 379 Rust-, acht Format- und 17 Sanitizer-Tests. Dazu kommen
1.069 Cargo-Tests und zwei eigenständige Fixturetests. Der Release-Lauf
bis zum Menü bestand in 12,4 s. Die vier Berichte einschließlich der
[Spielvergleiche](../playtest/README.md#sichtgrenzen) sind unter
`.local-build/astra-apply-7ed3d108/auftraege.json` verzeichnet.

## Kartenposition

Der [Rust-Kern](src/scroll.rs) berechnet die Mausposition in der
Welt, die Zelle mit Rest und Mitte, das Kartenfeld, den bildweisen
Zwischenspeicher sowie die relativen und absoluten Projektionen.
Die fünf [ABI-Funktionen](src/scroll_ffi.rs) nehmen und liefern nur
Werte. Der [Adapter](../../patches/rust-isometric-coordinates-b465.patch)
liest die Engine-Variablen, hält den Zwischenspeicher und schreibt die
Ausgaben der elf Funktionen in der ursprünglichen Reihenfolge.

Die Maus erhält zehn zusätzliche Bildpunkte in Y. Die Umkehrung der
absoluten Projektion verzichtet auf den Zuschlag von zwei vor der
Division durch vier. Im Mauspfad begrenzt die Zeilenzahl X und die
Spaltenzahl Y. Das Kartenfeld prüft dagegen die Zeile mit Y und die
Spalte mit X. So kann eine gültige Position auf einer rechteckigen
Karte den Feldwert −1 liefern. Ein frisch bestimmtes Feld null ist
gültig, der nächste Zugriff im selben Bild liefert dafür falsch.
Der Anfangswert des gespeicherten Bildzählers bleibt 99.999.

Bei gemeinsamen Ausgabezeigern gehen die schon geschriebenen Werte in
die Berechnung der Reste ein. Das gilt auch für die X-Ausgabe auf
einer anschließend gelesenen Y-Variablen der beiden Projektionen.
Außerhalb des Mausbereichs setzen zwei Funktionen die Koordinaten auf
null. Die Varianten mit Rest oder Zellmitte lassen die Ausgaben stehen.
Die Rust-ABI behandelt auch Werte außerhalb der maximalen Kartengröße
von 2.000 × 2.000 Zellen ohne arithmetischen Abbruch. Die Multiplikation
extremer 32-Bit-Zellwerte mit zehn kann im ursprünglichen C++ überlaufen.
Dafür gibt es keine Paritätsaussage.

Die native Matrix enthält alle 15 Belegungen der vier Restzeiger,
den Bildzählerüberlauf und 3.200 reproduzierbare Folgen. Bei 60.146
Prüfungen waren die 917.231 Bytes zwischen dem unveränderten C++-Vorgänger,
C++, Rust und Sanitizer gleich. SHA-256 ist
`74307da63df88608aa27b81617cbd33ce989518ea9f5ad99c950abfbf0688560`.
25 ABI-Prüfungen und 62 Kontrollen der Übernahme ergänzen den Vergleich.
Der präprozessierte C++-Pfad blieb nach Abgleich der Quellpfade und
einer Diagnosezeilennummer gleich.

Der Komponentenlauf `20261216T030348.474748Z` bestand in 73,7 s mit
373 C++-, 383 Rust-, acht Format- und 20 Sanitizer-Tests. Dazu gehören
24 Prüfungen des Sektorausgangszeigers in beiden Spielvarianten.
Dazu kommen 1.075 Cargo-Tests und zwei eigenständige Fixturetests. Der Release-Lauf
bis zum Menü bestand in 11,7 s. Die vier Berichte einschließlich der
[Spielvergleiche](../playtest/README.md#kartenposition) sind unter
`.local-build/astra-iso-30ec5d9b/auftraege.json` verzeichnet.

## Rastergeometrie

Der [Rust-Kern](src/grid.rs) übernimmt die Zahlenrechnung von 16
Funktionen aus `Isometric Utils.cpp`. Die sieben [ABI-Funktionen](src/scroll_ffi.rs)
verarbeiten nur Werte. Im [Adapter](../../patches/rust-grid-geometry-b465.patch)
bleiben die Ausgabezeiger, die Kartengröße und die veränderliche
Tabelle `DirIncrementer`. Bei einem ungültigen Richtungsbyte verwendet
Rust den Nordindex der aktuellen Tabelle.

Die schnelle Randprüfung im Inneren akzeptiert auch einen negativen
Vorschlag. Die Umrechnung einer Feldnummer schreibt zuerst Y und
dann X. Mit demselben Zeiger für beide Koordinaten skaliert die
Engine X zweimal. Die Luftlinie, ihr Quadrat, das Maximum und die
Summe verwenden für den Spaltenrest die Zeilenzahl. Die Entfernung
in Zellkoordinaten verwendet dafür die Spaltenzahl und multipliziert
erst nach dem Abrunden der Wurzel mit zehn. Der Rust-Kern nutzt
ganzzahlige Quadratwurzeln. Die Drehrichtung bei Gleichstand und die
Schrittzahl ohne den letzten Schritt zum Ziel bleiben erhalten.

Die Matrix vergleicht alle 65.536 Paare zweier vorzeichenbehafteter
Richtungsbytes, alle 256 Tabellenindizes und 4.000 reproduzierbare
Fälle. 165.785 Prüfungen und 630.686 Bytes stimmen zwischen dem
unveränderten C++-Vorgänger, C++, Rust und Sanitizer überein. SHA-256 ist
`4f12bcd086958dcdf1692190b5c157d72c9cfd9decd5b18805bf348695162bc6`.
31 ABI-Prüfungen und 44 Kontrollen der Aufrufe und Übernahme ergänzen
den Vergleich. Der präprozessierte C++-Pfad blieb nach Abgleich der
Quellpfade und einer Diagnosezeilennummer gleich.

Die Paritätsaussage betrifft definierte Operationen bei positiven
Kartengrößen bis 2.000 × 2.000. Direkte Grenztests der Rust-ABI decken
zusätzlich ungültige Divisoren, Überlauf der 32-Bit-Schrittaddition
und Wurzeln außerhalb von `INT16` ab. Dort liefert Rust definierte
Rückgaben und nimmt die Verengungen explizit vor.

Der Komponentenlauf `20261216T031133.851254Z` bestand in 75,3 s mit
374 C++-, 386 Rust-, acht Format- und 23 Sanitizer-Tests. Dazu kommen
1.086 Cargo-Tests und zwei eigenständige Fixturetests. Der Release-Lauf
bis zum Menü bestand in 13,0 s. Die vier Berichte einschließlich der
[Spielvergleiche](../playtest/README.md#rastergeometrie) sind unter
`.local-build/astra-grid-571ba145/auftraege.json` verzeichnet.
