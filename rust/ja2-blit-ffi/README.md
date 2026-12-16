# Bilder auf den Bildschirm bringen

[ja2_blit_ffi](src/lib.rs) verbindet die Bildfunktionen in Rust über die
C-ABI mit dem Spiel. Die Schalter lassen sich einzeln setzen.

## Welcher Pfad ist zuständig?

| Aufgabe | CMake-Schalter | Vergleich |
| --- | --- | --- |
| [RGB565-Rechtecke kopieren](NACHWEISE-20261216.md#c-abi-und-speicher) | `P710_RUST_BLIT` | [Kopiertests](NACHWEISE-20261216.md#grenzwerte-und-alle-65536-rgb565-farben) |
| [Flächen, Paletten und Filme](src/surface.rs) | `P710_RUST_SURFACE` | `surface` |
| [Hintergrund, Kamera und Kartenposition](src/scroll.rs) | `P710_RUST_SCROLL` | `scroll` |
| [Bildgeometrie, Maus und Bildausgabe](src/viewport.rs) | `P710_RUST_VIEWPORT` | `viewport` |
| [ETRLE-Sprites, Schatten und Tiefenpuffer](src/etrle.rs) | `P710_RUST_ETRLE_BLIT` | [Grafiktests](NACHWEISE-20261216.md#vergleich-und-grenzfälle) |

## Tests starten

Vom Projektstamm aus lassen sich die Rust-Funktionen direkt prüfen.

```sh
cargo test --manifest-path rust/Cargo.toml --locked -p ja2_blit_ffi
```

Für die [Vergleiche mit C++](../PARITAET.md) in der vorbereiteten
Entwicklungsumgebung wähle das passende Profil.

```sh
python3 -B rust/parity.py surface
python3 -B rust/parity.py scroll
python3 -B rust/parity.py viewport
```

## Worauf es beim Kopieren ankommt

- C++ verwaltet die Bildflächen, Paletten und Tiefenpuffer. Bei der
  einfachen Rechteckkopie müssen beide Puffer bekannt sein, damit Rust
  übernimmt. Andernfalls kopiert C++. Eine Ablehnung durch Rust ist endgültig.
- Breite und Höhe zählen Pixel. Zeilenabstand und Kapazität zählen Bytes.
  Vergleiche auch die ungenutzten Bytes am Zeilenende und den Tiefenpuffer.
- Beim transparenten ETRLE-Pfad prüft Rust zuerst die Struktur des gesamten
  Datenstroms, dann die sichtbaren Paletteneinträge und Zielbereiche.
  Erst der dritte Durchlauf zeichnet. Ein Fehler im letzten Abschnitt
  darf auch die ersten Pixel nicht verändern.

## Nachweise vom 16. Dezember 2026

[Alle Grafikvergleiche und Spielbelege](NACHWEISE-20261216.md)

<details>
<summary>Rechteckkopie und Speicher</summary>

- <a name="c-abi-und-speicher"></a>[C-ABI und Speicher](NACHWEISE-20261216.md#c-abi-und-speicher)
- <a name="grenzwerte-und-alle-65536-rgb565-farben"></a>[Grenzwerte und alle 65.536 RGB565-Farben](NACHWEISE-20261216.md#grenzwerte-und-alle-65536-rgb565-farben)
- <a name="rust-tests-und-pfadauswahl-im-gemeinsamen-entwicklungsbuild"></a>[Rust-Tests und Pfadauswahl im gemeinsamen Entwicklungsbuild](NACHWEISE-20261216.md#rust-tests-und-pfadauswahl-im-gemeinsamen-entwicklungsbuild)

</details>

<details>
<summary>Grafikflächen und Filme</summary>

- <a name="verwaltete-grafikflächen"></a>[Verwaltete Grafikflächen](NACHWEISE-20261216.md#verwaltete-grafikflächen)
- <a name="rgb565-filme"></a>[RGB565-Filme](NACHWEISE-20261216.md#rgb565-filme)
- <a name="smk-bildausgabe"></a>[SMK-Bildausgabe](NACHWEISE-20261216.md#smk-bildausgabe)
- <a name="bildübernahme"></a>[Bildübernahme](NACHWEISE-20261216.md#bildübernahme)
- <a name="vergleich-der-flächen"></a>[Vergleich der Flächen](NACHWEISE-20261216.md#vergleich-der-flächen)
- <a name="grafikflächen-im-spiel"></a>[Grafikflächen im Spiel](NACHWEISE-20261216.md#grafikflächen-im-spiel)

</details>

<details>
<summary>Bildgeometrie, Maus und Hintergrund</summary>

- <a name="scrollen-und-hintergrundpuffer"></a>[Scrollen und Hintergrundpuffer](NACHWEISE-20261216.md#scrollen-und-hintergrundpuffer)
- <a name="auflösung-und-spielschleife"></a>[Auflösung und Spielschleife](NACHWEISE-20261216.md#auflösung-und-spielschleife)
- <a name="bildgeometrie-und-mauskoordinaten"></a>[Bildgeometrie und Mauskoordinaten](NACHWEISE-20261216.md#bildgeometrie-und-mauskoordinaten)
- <a name="geänderte-bildschirmbereiche"></a>[Geänderte Bildschirmbereiche](NACHWEISE-20261216.md#geänderte-bildschirmbereiche)
- <a name="mauszeigerausgabe"></a>[Mauszeigerausgabe](NACHWEISE-20261216.md#mauszeigerausgabe)

</details>

<details>
<summary>ETRLE, Tiefenpuffer und A9</summary>

- <a name="etrlergb565-im-produktionspfad"></a>[ETRLE→RGB565 im Produktionspfad](NACHWEISE-20261216.md#etrlergb565-im-produktionspfad)
- <a name="vergleich-und-grenzfälle"></a>[Vergleich und Grenzfälle](NACHWEISE-20261216.md#vergleich-und-grenzfälle)
- <a name="a9-rendernachweis-im-produktionspfad"></a>[A9-Rendernachweis im Produktionspfad](NACHWEISE-20261216.md#a9-rendernachweis-im-produktionspfad)

</details>

<details>
<summary>Frühere Builds und Vergleichstests</summary>

- <a name="prüfergebnis-der-ursprünglichen-blitter-integration"></a>[Prüfergebnis der ursprünglichen Blitter-Integration](NACHWEISE-20261216.md#prüfergebnis-der-ursprünglichen-blitter-integration)
- <a name="spieltest"></a>[Spieltest](NACHWEISE-20261216.md#spieltest)
- <a name="reproduktion-ab-dem-checkout"></a>[Reproduktion ab dem Checkout](NACHWEISE-20261216.md#reproduktion-ab-dem-checkout)
- <a name="direkter-vergleich-und-rust-tests"></a>[Direkter Vergleich und Rust-Tests](NACHWEISE-20261216.md#direkter-vergleich-und-rust-tests)
- <a name="native-builds-und-ctests"></a>[Native Builds und CTests](NACHWEISE-20261216.md#native-builds-und-ctests)
- <a name="lokaler-menütest-in-deb13-ja2"></a>[Lokaler Menütest in DEB13-JA2](NACHWEISE-20261216.md#lokaler-menütest-in-deb13-ja2)

</details>

<details>
<summary>Bildausgabe, Kamera und Karte</summary>

- <a name="bildübertragung"></a>[Bildübertragung](NACHWEISE-20261216.md#bildübertragung)
- <a name="ablauf-des-bildaufbaus"></a>[Ablauf des Bildaufbaus](NACHWEISE-20261216.md#ablauf-des-bildaufbaus)
- <a name="scrollrichtungen"></a>[Scrollrichtungen](NACHWEISE-20261216.md#scrollrichtungen)
- <a name="kamerasteuerung"></a>[Kamerasteuerung](NACHWEISE-20261216.md#kamerasteuerung)
- <a name="sichtgrenzen"></a>[Sichtgrenzen](NACHWEISE-20261216.md#sichtgrenzen)
- <a name="kartenposition"></a>[Kartenposition](NACHWEISE-20261216.md#kartenposition)
- <a name="rastergeometrie"></a>[Rastergeometrie](NACHWEISE-20261216.md#rastergeometrie)

</details>
