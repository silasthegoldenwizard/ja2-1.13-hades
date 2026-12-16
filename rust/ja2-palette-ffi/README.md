# RGB565-Paletten

`P710_RUST_PALETTE` aktiviert die Rust-Berechnung für `Create16BPPPalette`
und `Create16BPPPaletteShaded` sowie für `BuildShadeTable` und
`BuildIntensityTable`, die [Lichtknoten](#lichtknoten), das
[Grundlicht](#grundlicht-und-helligkeitsabfrage), die
[einzelnen Lichtquellen](#einzelne-lichtquellen) und
[Neuzeichnen und Türwechsel](#neuzeichnen-und-türwechsel) einschließlich
der [Lichtstrahlen](#lichtstrahlen), [Vorlagen](#lichtvorlagen) und
der [Anlage von Lichtquellen](#anlage-von-lichtquellen) und der
[Lichtwege](#lichtwege).
Standard ist aus.
Der [Rust-Kern](../ja2-core/src/palette.rs) verarbeitet Farbwerte unabhängig
von SDL3 und libpng. Die [C-Schnittstelle](src/lib.rs) verwendet für Farben und Koordinaten
Werte fester Breite. Die Lichtfunktionen nutzen zusätzlich synchrone
Rückrufe. Der [erste Patch](../../patches/rust-palette-b465.patch)
führt die Formatauswahl ein. Der [Folgepatch](../../patches/rust-palette-batch-b465.patch)
übergibt alle 256 Farben in einem Aufruf. Allokation, Tabellenbesitz und
Fehlerpfade bleiben in C++. Das zusätzliche Flag-Feld bleibt unberührt.

## Übergabe der Palette

Nach erfolgreicher Allokation packt C++ die drei Farbkanäle in
`Ja2PaletteColors`. Die 256 `uint32_t`-Werte enthalten Rot in Bit 0–7,
Grün in Bit 8–15 und Blau in Bit 16–23. Das obere Byte wird auf null
gesetzt und vom Rust-Kern ignoriert. Rust liefert `Ja2PaletteWords` mit
256 RGB565-Werten zurück. C++ kopiert das vollständige Ergebnis in die
vorher reservierte Tabelle. Beide Seiten prüfen die Größe und Ausrichtung
der beiden Strukturen. Sie betragen 1.024 und 4 Byte für die Eingabe
sowie 512 und 2 Byte für das Ergebnis. Die ABI enthält keine expliziten
Zeiger. Speicher für die Rückgabe verwaltet der Compiler.

## Rechenvertrag

Für den Rust-Pfad müssen die Masken `f800/07e0/001f`, die Verschiebungen
`8/3/−3` und die Alphamaske null sein. Andernfalls gilt der bisherige
C++-Pfad. Exaktes Schwarz bleibt null. Fällt eine andere Farbe durch die
Reduktion auf null, liefert die Funktion eins.

Bei Schattierung aktiviert jeder von null verschiedene Mono-Wert die
Graustufenberechnung. Die gewichteten Beiträge von Rot, Grün und Blau
werden mit 299, 587 und 114 multipliziert und **einzeln** durch 1000 geteilt.
Die Skalierung multipliziert in 32 Bit ohne Vorzeichen mit Überlauf modulo
2³². Erst nach der Division durch 256 folgt die Begrenzung auf 255. Den
Schwarzwert bestimmen die resultierenden Farbkanäle.

## Schatten- und Intensitätstabellen

Der [Tabellenpatch](../../patches/rust-rgb565-lighting-b465.patch) berechnet die
beiden Tabellen des Spielstarts in Blöcken von 256 Farbwerten. Ein Aufruf
von `ja2_palette_rgb565_lighting_block` erhält das obere Byte des
RGB565-Index und einen Faktor als `float`. Die 256 Wörter der Rückgabe
gehören zu den unteren Bytes 0 bis 255. Die Zeiger auf die globalen
Tabellen bleiben in C++. Beim Aufbau von `ShadeTable` setzt C++ auch die
256 Einträge von `White16BPPPalette` auf `0xffff`. Der Aufbau von
`IntensityTable` lässt sie unberührt.

Die Referenz durchläuft je Farbkanal die Werte 0 bis 252 in Viererschritten.
Von den 262.144 Kombinationen bleibt für jeden Tabellenplatz der letzte
Schreibzugriff wirksam. Für die drei Teilwerte R, G und B des RGB565-Index
sind dessen Eingangskanäle `8R + 4`, `4G` und `8B + 4`. Index 0 erhält
ausschließlich reines Schwarz. Bei Index 1 steht die Kombination
`(4, 0, 12)` nach allen anderen Treffern einschließlich der auf 1
umgeleiteten dunklen Farben. Rust berechnet diese letzten Werte direkt.

Die Multiplikation erfolgt mit einfacher Genauigkeit, vor der Umwandlung
in RGB565 werden die Nachkommastellen abgeschnitten. Bei `0.48f` ergibt
Index `0x0320` den Wert `0x0180`. Die Berechnung braucht das oben
beschriebene Standardformat, einen Faktor von 0 bis einschließlich 1 und
Rundung zum nächsten Wert. Der Adapter prüft auf x86-64 auch die
SSE-Rundung in MXCSR. Bei abweichenden Einstellungen läuft die ursprüngliche
Schleife. Die C++-Vergleiche beschränken sich auf Faktoren, deren Produkte
nach dem Abschneiden in die ursprünglichen Ganzzahltypen passen.
Die acht Bit breiten Zuordnungstabellen von `ShadesCalculateTables`
bleiben in C++.

## Reproduktion

```sh
python3 -B rust/parity.py palette
python3 -B rust/parity.py palette --milestone
python3 -B rust/playtest.py palette --release --save
```

Der [Paritätslauf](../PARITAET.md) ändert gezielt den Palettenschalter.
Der [Spieltest](../playtest/README.md) prüft den Kampagnenstart bis zum
Laden der Schnellspielstände.

| Prüfung | Abnahmekriterium |
| --- | --- |
| `images.palette_matrix` | 16.777.216 Grundfarben und 1.572.864 Schattierungen einzeln geprüft, Digest `f38f62904e28fc79` |
| `images.palette_throughput` | 400.000 vollständige Paletten mit 102.400.000 Werten, Digest der Stichproben `b59785777cf04b71` |
| `images.palette_rust_dispatch` | Genau ein Aufruf pro Palette. Zwei fehlgeschlagene Allokationen und sieben geänderte Formate erreichen Rust nicht. Für die beiden Standardpaletten werden alle 512 Kontrollwerte geprüft |
| `images.lighting_tables` | 33 vollständige Tabellen, 2.162.688 Wörter mit Digest `f864464468592c61`. Sieben Formatänderungen, zwei Faktoren außerhalb des Rust-Bereichs, drei Rundungsmodi und eine getrennte SSE-Änderung |
| `images.lighting_rust_dispatch` | Beide Tabellen übernehmen jeweils alle 256 gezielt ersetzten Blöcke in Reihenfolge |
| [Isolierter Adapter](../playtest/palette.cpp) | Je eine abgelehnte Allokation für beide Funktionen. Alle sieben Formatbedingungen einzeln verändert. Im Standardformat kontrollierte Ersatzwerte für alle 512 Einträge |
| Bild- und Objektverbraucher | 300.159 Bildprüfungen einschließlich der aktivierten ETRLE-Vergleiche, 76.110 Objekt- und Schattierungsprüfungen |

Der Rust-Build hat drei zusätzliche ABI-Symbole. Der Helfer prüft den aktiven
Header und die direkten Verweise in beiden Objekten. `ImagePalette.cpp.o`
erwartet `ja2_palette_rgb565_palette` und `ja2_palette_rgb565_shaded_palette`.
`ShadingTables.cpp.o` erwartet nur `ja2_palette_rgb565_lighting_block`. Beim Wechsel
des Schalters darf ein alter generierter Header im Buildverzeichnis
verbleiben. Ein falscher Verweis oder Export führt zum Abbruch.

## Lichttabellen im Spiel

Bei der Initialisierung mit Baum `83be8536` stimmten alle 262.656 Bytes
der beiden Farbtabellen und der Weißpalette überein. Je 256 Rust-Blöcke
mit den Faktoren 0,48 und 0,80 erreichten in der richtigen Reihenfolge
die globalen Tabellen. In der C++-Kontrolle gab es keinen solchen Aufruf.
Für zwei Aufrufe im Menü prüfte der Beobachter den Einsatz der Intensitätstabelle
an jeweils 1.848.960 Zielbytes einschließlich acht unveränderter Füllbytes
pro Zeile. Die Flächen stimmten überein. Die gesonderte Prüfung des
Spielpfads von `ShadeTable` reicht hier bis zum vollständigen Aufbau.
Die beiden englischen Debug-Spiele erreichten die Karte und endeten regulär.
Der unabhängige Bericht und die Befehle liegen in
`.local-build/astra-lighting-sol/PRUEFUNG.md`.

Das lokale Verzeichnis `.local-build/current-dev/reports/` enthält
folgende Nachweise für diesen Baum.

| Lauf | Ergebnis |
| --- | --- |
| `20261215T012441.487829Z` | Fokussierter Vergleich mit 33 Rust-Tests und 3 bzw. 5 CTests |
| `20261215T012454.145812Z` | Abnahme in 16,51 Sekunden mit 211 Rust-Tests, zwei separaten Fixture-Tests, 66 Helferprüfungen und 71 CTests einschließlich sieben C++-Sanitizer-Tests |
| `20261215T012758.821055Z` | Die 33 Tabellen und die Gegenprobe mit ersetzten Rust-Ergebnissen bestanden auch im Release-Build |
| `20261215T012633.733168Z` | [Kampagne und wechselseitiges Kaltladen](../playtest/README.md#postfach-und-spielstände) mit je 512 Blöcken in beiden Rust-Prozessen |
| `20261215T012735.931640Z` | Bytegleicher zweiter Link des Release-Spiels und unveränderte Menü-Prüfsumme |

Die erste Fassung des Adapters prüfte nur `std::fegetround()`. Bei getrennt
auf Abrunden gesetztem MXCSR zählte die Gegenprobe unerwartete Rust-Aufrufe.
Nach der Korrektur bleiben beide Tabellen in diesem Fall in C++. Beim
separaten Alpha-Helfer `blendWithAlpha` bestimmt x87 die Rundung.
`20261215T012811.037220Z` prüft das mit drei Eingaben und vier Kombinationen
der Rundungsmodi in privaten Links der reinen C++-Referenz und der beiden
Rust-Spielbuilds. Dieser Befund gilt für die geprüfte Linux-x86-64-Umgebung.

## Spielpfad und Leistung der gebündelten Übergabe

Im separaten Debug-Spielstart des Kandidaten `ee97057` wurden 85 normale,
542 farbig schattierte und 243 monochrome Tabellen erzeugt. C++ rief keine
Rust-Palettenfunktion auf. Rust verarbeitete die 870 Paletten mit genau 870
Aufrufen. Die 222.720 RGB565-Wörter und die 2.764.800 RGB-Bytes des Menüs
waren bytegleich. Die Prüfung kontrollierte alle gepackten Farben und
Rückgaben. Der Bericht liegt unter
`.local-build/astra-palette-sol/real-batch/PRUEFUNG.md`.

Im ersten Release-Build rief die Rust-Schleife die Schattierungsfunktion
für jeden Eintrag separat auf. Die kombinierte Folge benötigte 313,24 ns
je Palette. Zwei `#[inline]`-Hinweise an der Schattierung und der
Kanalskalierung ermöglichen im geprüften Linux-x86-64-Build die
Vektorisierung. Der endgültige Vergleich verwendet dieselben
uninstrumentierten C++-Testobjekte für alle drei Varianten. Der
CTest-Wrapper würde pro Aufruf eine weitere Eingabekopie verursachen.

| Median in ns je Palette | C++ | Rust einzeln | Rust gebündelt | Änderung zu Rust einzeln | Änderung zu C++ |
| --- | ---: | ---: | ---: | ---: | ---: |
| Grundfarbe und farbige Schattierung im Wechsel | 177,98 | 587,71 | 211,22 | −64,05 % | +18,63 % |
| Grundfarbe | 116,21 | 162,71 | 148,70 | −8,61 % | +28,05 % |
| Farbige Schattierung | 236,18 | 1.006,42 | 267,31 | −73,44 % | +13,30 % |
| Monochrome Schattierung | 359,90 | 1.006,58 | 395,63 | −60,68 % | +9,86 % |

Die zwölf Durchgänge auf vCPU 11 verwenden jede Reihenfolge zweimal.
Prozentwerte sind Mediane der paarweisen Änderungen. Der kombinierte
Fall misst 400.000 Paletten einschließlich Prozessstart, jeder Einzelfall
500.000 nach 20.000 Aufwärmaufrufen. **Leistungswarnung** gegenüber C++
in allen zwölf Durchgängen der ersten drei Fälle und in fünf der zwölf
Mono-Durchgänge. Die Zeitwerte beziehen sich nur auf diese Routinen.
Rohdaten, Eingabehashes und Vergleichsskript liegen unter
`.local-build/astra-integration/palette-time/` mit den Läufen
`20261214T223813Z` und `20261214T224251Z`.

Die Abnahme des Baums `8e8a1f5e` bestand 40 CTests, 36 Gegenproben des
Helfers, 164 Rust-Tests und die zwei separaten Fixture-Tests. Der
Release-Spieltest mit Xvfb und vCPU 2/3 bestätigte in fünf Paaren zehn
gleiche Zustandsfolgen, 30 Speicher- und Ladezyklen und zwei Kaltstarts.
Die aktive Zeit bis zur Karte änderte sich um −0,03 %. Warnungen betrafen
CPU-Zeit, Bildzeiten, Kartenbildrate und die Ladevorgänge zwei und drei.
Die Ergebnisse schwankten zwischen den Läufen. Daraus lässt sich keine
Ursache für die Unterschiede im Spiel ableiten. Die lokalen Berichte
unter `.local-build/current-dev/reports/` tragen die Kennungen
`20261214T224013.168910Z` und `20261214T224036.881948Z`.

## Frühere Einzelaufrufe

Der isolierte Kandidat `c8909db` und der erste integrierte Stand `88c28bc` hatten
denselben Rechenkern und Adapter. Die Integration begrenzt die Sichtbarkeit
des Include-Verzeichnisses auf die beteiligten Ziele. In der separaten
Debug-Spielprobe am Kandidaten entstanden bis zum Hauptmenü 85 normale,
542 farbig schattierte und 243 monochrome Paletten. Alle 222.720
Rust-Ergebnisse stimmten mit dem jeweiligen Tabellenwert überein.
Die beiden RGB888-Menübilder von 1280 × 720 waren bytegleich, SHA-256
`a4296f5f1b04cd699dff5f73f74a9ab3cad3eb3cf8d41b695b923018774afde0`.
Die Prüfung umfasst das Menü und die dort verwendeten Paletten.

Im damaligen instrumentierten CTest zählte der Rust-Build jeden Eintrag über einen
Wrapper. Der unabhängige Release-Vergleich verwendete auf beiden Seiten
denselben Treiber ohne Wrapper. Bei sieben Messpaaren auf vCPU 15 lag
der Median für die gemischte Folge bei 174,7 ns pro Palette in C++ und
576,4 ns in Rust. Der gepaarte Zusatzaufwand lag bei 401,8 ns.
Die Schattierung trug den größten Teil bei. Die lokalen Nachweise stehen in
`.local-build/astra-palette-sol/PRUEFUNG.md` und
`.local-build/astra-palette-sol/batch/PRUEFUNG.md`.

Die Abnahme am integrierten Baum `6843378d` bestand 34 CTests und 32
Gegenproben des Helfers. Beim Wechsel vom Timer- zum Palettenprofil
änderten sich neun native Objekte in der C++-Variante und keines in der
Rust-Variante. Der lokale Bericht liegt in
`.local-build/current-dev/reports/20261214T221009.386062Z/BERICHT.md`.

Der Release-Spieltest mit `--cpus 2 3` ergab bei drei Paaren sechs gleiche
Zustandsfolgen mit je drei Speicherzyklen. Beide zusätzlichen Kaltstarts
luden den fremden Stand erfolgreich. Die aktive Zeit bis zur Karte
änderte sich im Median der Paare um −0,06 %. Warnungen über zehn Prozent
betrafen die Bildrate und den Median der Bildzeiten im Menü, Median und
P99 auf der Karte sowie den ersten und dritten Ladevorgang. Die Messung
belegt keine eindeutige Ursache. Der lokale Vergleich liegt in
`.local-build/current-dev/reports/20261214T221119.036151Z/BERICHT.md`.

## Lichtknoten

Der [Kern](../ja2-core/src/tile_light.rs) steuert vier Änderungen
eines einzelnen Knotens. Die [Wertschnittstelle](src/tile_light.rs)
`ja2_palette_tile_light` übergibt und liefert je acht Bytes.
Der [Adapter in lighting.cpp](../../patches/rust-palette-tile-light-b465.patch)
liest nur die vom jeweiligen Originalpfad benötigten Felder. Er
übergibt für ungenutzte Felder null. Listen, Zeiger und das Neuzeichnen
bleiben bei C++.

| Operation | Wirkung |
| --- | --- |
| 0, Licht hinzufügen | Summe und gegebenenfalls Scheinlicht laufen bei 256 um. Der stärkste Betrag bleibt maßgeblich. |
| 1, Licht abziehen | Summe und gegebenenfalls Scheinlicht fallen höchstens auf null. Das Maximum sinkt bei Bedarf auf die neue Summe. |
| 2, natürliches Licht setzen | Summe und Maximum werden null. Der Knoten übernimmt die vorgegebene Helligkeit. Scheinlicht bleibt erhalten. |
| 3, zurücksetzen | Summe und Maximum werden null. Die natürliche Helligkeit gilt wieder. Scheinlicht wird erst nach einem möglichen Renderaufruf gelöscht. |

Beim Hinzufügen und Abziehen wird der natürliche Wert abzüglich
des Maximums vorzeichenbehaftet auf 1 bis 15 begrenzt. Bit 0 in
`flags` wählt Scheinlicht für diese beiden Operationen. Bit 1
kennzeichnet den Editor. Bei geänderter Helligkeit außerhalb des
Editors ruft C++ nach Übernahme der Werte `SetRenderFlags` auf.
Weitere Änderungen aus diesem Aufruf bleiben bis auf das nachträgliche
Löschen beim Zurücksetzen erhalten. Unbekannte Operationen und unzulässige
Flags ergeben ein vollständig genulltes Ergebnis mit `ok == 0`.

Die 2.117 nativen Prüfungen ergeben 204.744 Vergleichsbytes. Die
65.541 ABI-Prüfungen umfassen alle Kombinationen aus Operation und Flags.
Sieben gezielte Eingriffe prüfen die Übernahme der Ergebnisse. Der
Spielbeobachter verlangt zusätzlich die kanonischen Nullwerte des
Adapters. [Spielvergleich und Grenzen](../playtest/README.md#lichtknoten-in-a9).

## Grundlicht und Helligkeitsabfrage

Der [Rust-Kern](../ja2-core/src/base_light.rs) erhält die aktuellen
Kartenmaße und Werte über vier [Wertfunktionen](src/base_light.rs).
Der [Adapter in lighting.cpp](../../patches/rust-palette-base-light-b465.patch)
verwaltet die Welt, den Trupp, die Listen und die Renderaufrufe.

| Aufruf | Neuer Grundwert | Wert je Kachel | Eingang der Schattenentscheidung |
| --- | --- | --- | --- |
| `LightSetBaseLevel(n)` | n | n auf 1 bis 15 begrenzt | ursprüngliches n |
| `LightAddBaseLevel(t, n)` | alter Wert minus n, mindestens 1 | n | Grundwert nach den Kachelaufrufen |
| `LightSubtractBaseLevel(t, n)` | alter Wert plus n, höchstens 15 | n | Grundwert nach den Kachelaufrufen |

`ja2_palette_base_light` berechnet Grund- und Kachelwert vor der
Schleife. Die einzige Aufrufstelle von `LightSetNaturalTile` übergibt
den bereits begrenzten Wert. `ja2_palette_shadows` aktiviert Schatten
unter 8. Beim direkten Setzen werden zuerst die Trupplichter und danach
die Kacheln aktualisiert. Der Aufruf der Schattenfunktion folgt erst
nach dem Zeichnen der Lichtquellen.

`LightTrueLevel` wählt bei Ebene null den Boden, sonst das Dach.
Fehlt der Kopf, gibt C++ den aktuellen Grundwert unverändert zurück.
Sonst entnimmt C++ dem Knoten vor den Strukturabfragen drei Werte.
Der alte Ausdruck mit `__max` ruft `StructureHeight` ab erster Höhe
1 zweimal auf. Der zweite Wert bestimmt dann den Zuschlag.
`ja2_palette_true_light` berechnet den natürlichen Wert abzüglich Summe
zuzüglich Scheinlicht und Zuschlag und begrenzt das Ergebnis auf 1 bis 15.

Für `LightMarkGradDirty` beschreibt `ja2_palette_light_bounds` die
zulässigen relativen Versätze. Bei verbesserter Beleuchtung liegen sie
auf jeder Achse zwischen −2 und 1. Sonst zählt nur das eigene Feld.
Die Berechnung verwendet die aktuellen Maße. Leere Bereiche und
nichtpositive oder in `INT32` nicht darstellbare Flächen liefern auf
beiden Achsen die leere Spanne 0 bis −1. Solche ungültigen Maße sind
nur an der isolierten Schnittstelle geprüft. Im Spiel besucht der
Adapter X außen und Y innen. Bei vorhandener Welt außerhalb des Editors
erfolgt die Meldung auch ohne Treffer.

Die 1.664 nativen Fälle enthalten 3 × 5, 1 × 1, 5 × 3 und die Rückkehr
zur ersten Breite. Hinzu kommen 273.096 ABI-Prüfungen und elf getrennte
Eingriffe. Die [Probe auf A9](../playtest/README.md#grundlicht-in-a9)
belegt den Truppaufruf und die Lichtwerte auf Boden und Dach.

## Einzelne Lichtquellen

Der [Rust-Kern](../ja2-core/src/light_sprite.rs) entscheidet in
höchstens drei Schritten über Änderungen an einer Lichtquelle.
`ja2_palette_light_sprite` übergibt 24 Bytes und liefert acht Bytes
[als Werte](src/light_sprite.rs). Der [C++-Adapter](../../patches/rust-palette-light-sprite-b465.patch)
prüft zuerst den Platz von 0 bis 4.095. Er behält das Array und alle
Aufrufe zum Zeichnen, Löschen und Markieren.

| Funktion | Verhalten am gültigen Platz |
| --- | --- |
| `LightSpriteFake` | Kennzeichnet nur aktive Quellen als Scheinlicht. |
| `LightSpriteDestroy` | Entfernt die Aktivierung und gegebenenfalls das Löschbit. |
| `LightSpritePosition` | Meldet bei unveränderter aktiver Position Erfolg ohne Zeichnen. |
| `LightSpriteRoofStatus` | Meldet bei unverändertem Dachstatus keinen Wechsel. |
| `LightSpritePower` | Ändert auch inaktive Plätze. Einschalten setzt den alten X-Wert auf die aktuelle Kartenbreite. Ausschalten setzt das Löschbit. |

Bei der Ortsprüfung zählen nur die Obergrenzen der Karte. Negative
Positionen bleiben zulässig. Nach Löschen und Markieren beziehungsweise
nach Zeichnen setzt Rust die Aktion mit den aktuellen Werten desselben
Platzes fort. Ein Wechsel des Inhalts kann dabei die weiteren Wirkungen
ändern. Ein fehlgeschlagenes Zeichnen allein bricht die Folge nicht ab.
Es entsteht kein dauerhafter Verweis auf eine Spielinstanz.

Die 7.726 nativen Prüfungen liefern 1.184.640 gleiche Bytes. Dazu kommen
zwölf direkte ABI-Prüfungen und fünf geänderte Rückgaben. Der
[Spielvergleich](../playtest/README.md#trupplicht-in-a9) umfasst alle fünf
Operationen. Die Reihenfolge über alle Plätze wird separat geprüft.

## Neuzeichnen und Türwechsel

Der [Rust-Kern](../ja2-core/src/light_pass.rs) entscheidet für jeden
betroffenen Platz über Zeichnen, Entfernen, Markieren und das Merken
der Position. `ja2_palette_light_pass` erhält [32 Bytes](src/light_pass.rs)
und liefert 16 zurück. Die [C++-Schleife](../../patches/rust-palette-light-pass-b465.patch)
liest Platz, Kartengröße und Vorlagenmaße jeweils unmittelbar vor
dem Aufruf. Sie verwaltet die Welt und führt die einzelnen Schritte
in der bisherigen Reihenfolge aus. Die Kanten des Vorlagenrechtecks
sind eingeschlossen. Die Summen werden einzeln auf 16 Bit verengt.
Für die Weltprüfung gelten nur die Obergrenzen der Karte.

| Durchlauf | Regel |
| --- | --- |
| `LightSpriteRenderAll` | Zuerst alle Kacheln zurücksetzen. Das Löschbit immer entfernen. Aktive eingeschaltete Quellen unabhängig von der Position zeichnen, das Bit setzen und markieren. Ganz zuletzt bei allen Plätzen die dann aktuelle Position merken. |
| `LightSpriteStateChangePre` | Nur aktive Quellen mit gültiger Vorlage prüfen. Liegt die Tür im Rechteck und ist das Löschbit gesetzt, bei gültiger Position entfernen und markieren. Danach auch außerhalb der Obergrenzen das Löschbit entfernen und die Neuzeichnung vormerken. |
| `LightSpriteStateChangePost` | Eine Vormerkung mit gültiger Vorlage bei passender Tür verbrauchen, auch wenn die Quelle inaktiv ist. Nur aktive eingeschaltete Quellen innerhalb der Obergrenzen zeichnen. Dann das Löschbit setzen, markieren und Erfolg melden. |

Nach einem Eingriff gelten die dann aktuellen Flags. Eine bereits
erfolgreiche Quelle beendet die Schleife nicht. Der [Spielvergleich](../playtest/README.md#türwechsel-in-a9)
nutzt eine geladene Vorlage und einen echten Strukturwechsel.

## Lichtstrahlen

`LightDraw` und `LightErase` verwenden denselben [Rust-Kern](../ja2-core/src/light_ray.rs).
Er durchläuft die Strahlwörter in der Reihenfolge der Lichtvorlage.
Ein Marker setzt den Ausgangspunkt zurück. Bei einer harten Sperre
kann der aktuelle Knoten noch die Wand beleuchten. Eine weiche
Sperre reduziert die Stärke um sechs Prozentpunkte. Ist die Dimmung
auf null gesunken, überspringt der Kern den Rest des Strahls.
Dachlicht umgeht die Blockprüfung. Ein bereits bearbeiteter Knoten
beeinflusst den Weg weiter, trägt aber kein zweites Mal bei.

[`ja2_palette_light_ray`](src/light_ray.rs) erhält alle Daten als Werte
und verwendet synchrone Rückrufe. [C++](../../patches/rust-palette-light-ray-b465.patch)
besitzt die Tabellen, hält sie während des Aufrufs stabil, entfernt
zu Beginn die Zeichnungsbits und führt Weltabfragen und Kachelzugriffe
aus. Erst nach jedem Aufruf von `LightAddTile` oder `LightSubtractTile`
setzt C++ das Zeichnungsbit, auch bei erfolglosem Kachelzugriff.
Die veränderlichen Werte werden nach Rückrufen erneut gelesen.
Keine Ausnahme darf die Sprachgrenze passieren. Eine optionale
Diagnose für das Zeichnen bleibt im Spiel abgeschaltet.

Beide Varianten behandeln einen Sprung ans Ende von 65.535 Wörtern
ohne Rücklauf. Erst ein tatsächlich erreichter ungültiger Knoten
bricht den Durchlauf mit Fehler ab. Schon ausgeführte Beiträge bleiben
wirksam. Marker und übersprungene Wörter werden nicht als Knoten geprüft.
Der [Lader](#lichtvorlagen) veröffentlicht nur vollständig gelesene Nutzblöcke.
Bei den Zählern bleiben fehlende Bytes wie im freien Platz null. So kann
eine Datei mit vollständigen Knoten ohne Strahlteil weiter geladen werden.
Beim Abbruch werden Datei und Speicher freigegeben, der Platz bleibt
wiederverwendbar. Eine Ausnahme beim Schließen kann jetzt auch nach
einem Speicherfehler sichtbar werden, wo die Datei zuvor offen blieb.

## Lichtvorlagen

Für `LightLoad` und `LightCalcRect` wählt der [Rust-Kern](../ja2-core/src/light_template.rs)
anhand der belegten Plätze den ersten freien von 32. Erst danach
lässt er die Datei öffnen. Es folgen vier Lesevorgänge für die Anzahl
der Knoten, die Knoten selbst, die Anzahl der Wörter und die Wörter
selbst. Jeder Knoten umfasst sechs Bytes, jedes Wort zwei. Bei Länge null
erfolgen weiterhin eine Reservierung und der Leseaufruf über null Bytes.
Der Lader schließt vor dem Kopieren des Namens. Für die Grenzen zählen
ausschließlich Knoten mit Lichtstärke größer null. Auch ohne einen solchen
Knoten gelten die historischen Anfangsgrenzen von plus und minus 99.999
sowie die Verengungen auf 16 Bit.

[`ja2_palette_light_template`](src/light_template.rs) reicht den Kontext
des [Adapters](../../patches/rust-palette-light-template-b465.patch)
nur synchron an dessen Funktionen zurück. Bis zur ersten Projektion
gehören die Reservierungen dem lokalen C++-Aufruf. Ein Lesefehler mit
Ausnahme hat das Handle bereits geschlossen. Bei anderen Fehlern
werden die bis dahin belegten Ressourcen freigegeben. C++ wirft eine Ausnahme
erst nach der Rückkehr aus Rust erneut. Ein während
der Vorbereitung anderweitig belegter Platz behält die fremde Vorlage.
Ein inzwischen längerer Name darf die Reservierung nicht überschreiten.
Beide Varianten melden dafür einen Fehler. Ein kürzerer Name wird
bis zur jetzt gültigen Abschlussnull kopiert.

Rust erhält jeweils höchstens 32 Knoten als Werte. C++ überträgt
den Besitz unmittelbar vor dem ersten Aufruf von
`FromCellToScreenCoordinates` an die Tabelle. Die folgenden drei
Aufrufe sehen die bisherigen Zwischenwerte von Grenzen, Höhe, Breite
und Versatz. Für die Projektion selbst bleibt `P710_RUST_SCROLL`
unabhängig wählbar. Aus den vier Ergebnissen bestimmt der Lader die
Abmessungen samt Rand. Die Projektionsfunktion arbeitet ohne
Rückruf in die Vorlagenverwaltung. Namen, Endungen und die Reihenfolge
der Auflösung im virtuellen Dateisystem bleiben erhalten.

## Anlage von Lichtquellen

`ja2_palette_light_create` wählt den ersten inaktiven Platz unter
4.096 Einträgen. Der [Rust-Kern](../ja2-core/src/light_creation.rs)
veranlasst die Initialisierung vor dem Namensvergleich. So darf der
übergebene Name im gewählten Eintrag selbst liegen. Bei einem Treffer
gewinnt die erste der 32 benannten Vorlagen. Nur bei ausbleibendem
Treffer fordert Rust den [Lader](#lichtvorlagen) an.

C++ behält die Tabellen und die Namen. Vier synchrone Rückrufe
lesen die Flags, setzen den gesamten Eintrag samt alten und neuen
Koordinaten, vergleichen mit `_stricmp` und laden die Vorlage.
Der [Adapter](src/light_creation.rs) reicht den Kontext nur für die
Dauer des Aufrufs zurück. Namen müssen bei ihrer Verwendung gültig und
nullterminiert sein. Ausnahmen bleiben in C++ und werden nach Rückkehr
vor den abschließenden Schreibzugriffen erneut geworfen. Bei regulärem
Fehlschlag wird die Vorlagennummer −1 eingetragen. Beim Erfolg kommt
das Aktivbit zu den dann vorliegenden Flags hinzu.

Beide Varianten behandeln zwei vorher undefinierte Fälle gleich.
Ein Nullzeiger als Name führt auch bei belegtem Cache nach der
Initialisierung zur Rückgabe −1. Bei `INT32_MAX` als Kartendimension
ergibt die um eins erhöhte und auf 16 Bit gekürzte Koordinate null.
Der [Vergleich](../PARITAET.md) prüft zusätzlich Aliase bis zur
Dateiöffnung, doppelte Namen, volle Tabellen und Änderungen durch
einen Lader vor einer Ausnahme.

## Lichtwege

Der [Rust-Kern](../ja2-core/src/light_path.rs) prüft für einen
Einzelschritt zunächst das Zielfeld. Bei einer geraden Bewegung gehört
die maßgebliche Kante je nach Richtung zum Quell- oder Zielfeld. Bei
einer Diagonale werden nacheinander zwei Süd- und zwei Ostkanten
abgefragt. Die erste Sperre beendet die Suche. Eine Bewegung zum
selben Punkt löst keine Abfrage aus.

Die Sichtlinie beginnt am Lichtursprung. Bei gleich großen
Koordinatendifferenzen hat die X-Achse Vorrang. Die zweite Achse
ändert sich erst beim Überschreiten des Grenzwerts. Die Referenz kürzt
Differenzen und Beträge auf 16 Bit. So bleibt −32.768 auch als Betrag
negativ. Das kann Schritte entfallen lassen und ist für die Parität
beabsichtigt. Der Fehlerterm bleibt auch dann im 32-Bit-Bereich.

[`ja2_palette_light_path`](src/light_path.rs) verwendet zwei
Koordinatenpaare als Werte und einen synchronen Funktionszeiger.
Die Modi 0 und 1 melden eine Sperre ohne bzw. mit Fensterprüfung.
Modus 2 meldet einen freien Weg ohne Fensterprüfung. Die Rückgabe 2
steht für einen ungültigen Modus, einen fehlenden Rückruf oder eine
ungültige Antwort. C++ wertet die Struktur- und Türlisten für das
jeweils angefragte Feld oder die Kante aus. Der Zeiger muss bis zur
Rückkehr gültig bleiben. Über die Schnittstelle gelangen keine
Listen oder Weltzeiger. Die C++-Anbindung bricht bei einem
Vertragsfehler ab.
