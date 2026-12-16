# STCI im nativen Bildlader

Der aktuelle lokale Diff baut auf
`65a2a72b6f84507194950cb6299ac87525d6f1fd` in DEB13-JA2 auf. Der
[ursprüngliche STCI-Patch](../m3-stci-engine.patch) bindet Header und ETRLE an;
der [Deflate-Nachtrag](../../patches/rust-stci-deflate-b465.patch) schaltet
die Stromprüfung im selben echten Bildlader auf Rust um. Der
[Inflate-Nachtrag](../../patches/rust-stci-inflate-b465.patch) übernimmt auch
die tatsächliche Pixelausgabe für komprimierte STCI-Oberflächen.

**`P710_RUST_STCI=ON`** schaltet die Header-, Abschnitts-, ETRLE- und
zlib-Stromprüfung sowie die Expansion komprimierter STCI-Pixel in Rust ein.
Der Schalter benötigt `P710_IMAGES` und ist
unabhängig von `P710_RUST_SLF` und `P710_RUST_BLIT`. Alle drei sind
standardmäßig aus. [Stci.cmake](../cmake/Stci.cmake) bindet das lokale
Crate mit Corrosion ein und erzeugt `ja2_stci.h` mit cbindgen.
Für Deflate ist `flate2` 1.1.11 ohne Standardfeatures und ausschließlich mit
`rust_backend` festgeschrieben. Damit laufen Prüfen und Dekodieren über
`miniz_oxide` ohne C-zlib-Aufruf. Die transitive Auflösung ist in
`Cargo.lock` festgehalten; `flate2` deklariert Rust 1.67 und liegt damit
unter der Workspace-Untergrenze 1.85. System-zlib bleibt für den
C++-Referenzpfad und libpng Teil des Gesamtbuilds.

## C-ABI und Zuständigkeiten

- `ja2_stci_decode_header` erhält genau 64 Headerbytes und die Gesamtlänge
  der Datei separat. `Ja2StciHeader` enthält die dekodierten Werte, absolute
  Abschnittsoffsets und die Kanäle in RGBA-Reihenfolge. Die Typabfrage
  `IsSTCIETRLEFile` endet nach der Headerprüfung.
- `ja2_stci_decode_subimage` erhält genau einen 16-Byte-Deskriptor und
  den ganzen gespeicherten Pixelabschnitt. `Ja2StciSubimage` enthält
  relativen Offset, volle Länge einschließlich Restbytes, vorzeichenbehaftete
  X-/Y-Offsets, Höhe und Breite. Die Prüfung erfolgt auch bei einer reinen
  Palettenanfrage an ein ETRLE-Bild.
- `ja2_stci_validate_deflate` erhält den vollständigen gespeicherten
  Pixelabschnitt und die erwartete Ausgabelänge. Erfolg verlangt einen
  vollständigen zlib-Strom, exakt diese Ausgabelänge und vollständig
  verbrauchte Eingabe. Ein zweiter verketteter Strom oder Restbytes im
  Pixelabschnitt werden deshalb abgelehnt; App-Daten beginnen erst danach.
- `ja2_stci_decode_deflate` verlangt zusätzlich einen getrennten Zielpuffer
  mit der exakten Ausgabelänge. Rust dekodiert zunächst in eigenen Speicher
  und kopiert erst nach erfolgreicher Strom-, Prüfsummen- und Längenprüfung.
  Bei ungültigem Strom, falscher Länge oder überlappenden Bereichen bleibt
  der Zielpuffer unverändert.
- C++ hält die initialisierten Eingabepuffer für den Aufruf lesbar und
  unverändert. Das Ergebnis muss separat, ausgerichtet und beschreibbar
  sein. Rust speichert keine Zeiger und schreibt nur bei `JA2_STCI_OK` (0).
  1 kennzeichnet ungültige Argumente oder Header. 2 bis 6 unterscheiden
  Teilbildgrenzen, fehlenden Zeilenabschluss, zu kurze Zeile, zu langen
  Lauf und abgeschnittenes Literal. Nach Ablehnung gibt es keinen
  zweiten Dekodierversuch.
- FileMan, Speicherverwaltung, komprimierte Quelldaten, Palette,
  Pixelkonvertierung und Zeichnen bleiben in C++. `NativeSurface::imagePixels`
  fordert die Expansion über `DecodeSTCIDeflate` an. Bei eingeschaltetem
  Schalter dekodiert Rust; bei ausgeschaltetem Schalter bleibt `uncompress`
  der C++-Referenzpfad.
- Der aktuelle ABI-Vertrag gilt für Linux x86-64. Eingabe- und Ausgabelängen
  sind auf 32 Bit begrenzt, Zeiger werden nicht gespeichert und Ausgabe darf
  die Eingabe nicht überlappen.

## Ergebnisse

| Prüfung | Ergebnis |
| --- | --- |
| [47 synthetische Dateien](../M3.md) | 31 gültige Header, 19 geladene Bilder. Identische Ausgaben und Diagnosen vor der Änderung, mit C++ und mit Rust. |
| 13 zusätzliche Deflate-Dateien | C++ und Rust akzeptieren dieselben fünf und verwerfen dieselben acht. Enthalten sind 4.095/4.096/4.097 Ausgabebytes, dynamische und gespeicherte Mehrblockströme, Größenabweichungen, Restbytes, ein leerer verketteter zweiter Strom, Wörterbuch, Wrapper-, Prüfsummen- und Trailerfehler. Die Entscheidungslisten sind bytegleich mit SHA-256 `f594f8cd1e1742acf8de78a647c6996c6714411a5e5bcdee43cbca4267c438f2`. |
| `stci.header_parity` und `stci.rust_loader_parity` | Derselbe Rust-Test prüft den unabhängigen C++-Lader und den umgeschalteten Lader. Je 10/10 CTests im STCI-Build und im kombinierten Vergleich. |
| `stci.rust_dispatch` | Der echte Bildlader rief Rust für 12 Header, 3 Teilbilder und 6 Deflate-Prüfungen auf. Eine reine Palettenanfrage prüfte den Strom. Erzwungene Fehler ließen das Bild unverändert und lösten keinen C++-Wiederholungsversuch aus. |
| Deflate-Direktvergleich | Die Rust-Variante bestand 91 Prüfungen mit 18 Rust-Validierungen und fünf echten Rust-Dekodierungen. Alle fünf gültigen Pixelströme waren bytegleich zur unabhängig erzeugten Erwartung. Linker-Wrapper beobachteten dabei null direkte Aufrufe von `inflateInit_`, `inflate` oder `inflateEnd`; der Test selbst verwendet für die fünf gültigen Fälle weiterhin `uncompress` als unabhängiges C++-Orakel. Die C++-Variante bestand 77 Prüfungen auf denselben 13 Dateien. |
| Produktionsnaher Surface-Pfad | `rendering.menu_surface_resources` bestand 1.409 C++- und 1.413 Rust-Prüfungen. Fünf zlib-komprimierte 8-/16-/24-/32-Bit-STCI-Oberflächen liefen im Rust-Produktionspfad durch Rust, keine durch `uncompress`. Eine erzwungene Rust-Ablehnung erzeugte keine Oberfläche, setzte die Ergebnis-ID auf 0 und löste keinen C++-Rückfall aus. |
| Bestehender Bildtest | C++ und Rust bestanden jeweils 21.362 Prüfungen, 303 Ladevorgänge und 8.259 guarded draws. Die Ergebnisdateien sind bytegleich. |
| Schalter | Alle acht Kombinationen und der Wechsel zurück auf C++ bestanden. Ohne Ressourcenmanager bestanden alle 3 Bildtests. Ohne `P710_IMAGES` lehnte CMake die Aktivierung ab. |
| Native Spielbuilds | 40/40 ausgewählte CTests mit C++, 42/42 mit allen drei Rust-Schaltern. Der SLF-Vergleich bestand in beiden Builds mit denselben 16 Archiven. |
| Zusätzliche Builds | Der aktuelle fokussierte GCC-14-Lauf bestand 10/10 CTests mit ASan, UBSan und LeakSanitizer, einschließlich Deflate, Loader, Bildressourcen und Surface-Expansion. Frühere breitere Läufe bestanden außerdem je 12/12 in Clang-19-Release und mit GCC-14-Sanitizern. |
| Aktueller Rust-Arbeitsbereich | 101 Tests in zehn Gruppen bestanden, zwei externe Vergleiche blieben im Cargo-Lauf begründet ausgelassen. Formatierung, Clippy und `git diff --check` bestanden. |
| Aktueller kombinierter Spielbuild | Das vollständige Ziel `p710_native_game` linkte mit allen fünf Rust-Schaltern; `--help` war erfolgreich. Das STCI-Archiv hat keine undefinierten C-zlib-Symbole. Das Spiel bleibt wegen libpng und des abschaltbaren C++-Referenzpfads insgesamt mit zlib verbunden. |

Die Testprogramme verwenden Linker-Wrapper für Aufrufzähler und
Fehlereinspeisung. Die regulären Spielprogramme enthalten keine Test-Wrapper.

## Spieltest

Zwei Abläufe starteten je eine neue Kampagne im C++-Build, im kombinierten
Build und in einem separat aus dessen Objekten gelinkten Messprogramm.
Der erste öffnete die Optionen samt Rückfrage vor dem Kampagnenstart,
der zweite aus der strategischen Karte heraus. Alle sechs Läufe erreichten
Laptop und Karte und endeten mit Status 0. Die SHA-256-Werte des
Fensterinhalts stimmten an allen 11 bzw. 10 Messpunkten zwischen den
drei Programmen überein. Nach Abbruch der Rückfrage war das Optionsbild
jeweils wiederhergestellt.

Im zweiten Messlauf wurden 22 SLF-Header, 28.707 Verzeichniseinträge
(davon 133 inaktiv), 2.615 STCI-Header und 18.432 Teilbilder an Rust
übergeben. Die Rückfrage löste beim Öffnen und Schließen je eine
Rust-Kopie aus. Die Messung ergab keine Rust-Fehler. Die Aufrufzahlen
hängen von der Anzahl der dargestellten Bilder ab.

Ein weiterer Test verglich die beiden Spielprogramme und je ein
Messprogramm für C++ und Rust. Beide erfassten die Klicks auf B9, B10
und wieder B9. `PollLeftButtonInMapView` in `Strategic/mapscreen.cpp`
ignoriert die Auswahl bei aktivem `fDidGameJustStart`. Der ausgewählte
Sektor blieb in beiden Fällen A9. Zweimal `w` wechselte `fShowTownFlag`
von 1 auf 0 und zurück. Nach dem Wiedereinschalten der Ortsnamen hatte
die Karte wieder dieselbe Prüfsumme. Alle 15 Messpunkte stimmten in den
vier Läufen überein. Ein Sektorwechsel nach der Startphase, die taktische
Ansicht, Speichern/Laden und Laufzeitvergleiche bleiben offen.

## Reproduktion ab dem Checkout

Im lokal rekonstruierten `engine-source/` sind die hier beschriebenen
ursprünglichen Patches bereits angewandt. Auf einer frischen Rekonstruktion
folgen auf `rust/m2-engine.patch` zuerst
`rust/m3-blit-engine.patch` und dann einmalig die folgenden Befehle.
Dieser Abschnitt reproduziert den gesicherten ursprünglichen M3-Stand; der
aktuelle Deflate-Nachtrag verwendet den integrierten Baum und die Befehle in
[M3.md](../M3.md#reproduktion-des-deflate-vergleichs).

```sh
git apply --check --directory=engine-source rust/m3-stci-engine.patch
git apply --whitespace=error --directory=engine-source rust/m3-stci-engine.patch
```

### Rust und synthetischer Vergleich

```sh
set -eu
d="$PWD/.local-build/p710-stci-engine"
deps="$HOME/workspace/ja2-build-deps"
b="$d/stci-only"
export CARGO_TARGET_DIR="$b/cargo" CARGO_NET_OFFLINE=true
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo test --manifest-path rust/Cargo.toml --workspace --offline
cargo test --manifest-path rust/Cargo.toml --workspace --offline --locked --release
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets --offline -- -D warnings
cmake -S rust/stci -B "$b" -DCMAKE_BUILD_TYPE=Debug -DP710_RUST_STCI=ON \
  -DCMAKE_C_COMPILER=clang-19 -DCMAKE_CXX_COMPILER=clang++-19 \
  -DP710_FREETYPE_ROOT="$deps/freetype-2.15.0-system-zlib/prefix"
cmake --build "$b" --parallel 5 --target stci_oracle stci_rust_oracle \
  p710_native_rust_stci_tests p710_native_image_tests p710_native_resource_tests \
  p710_native_object_tests p710_native_vfs_tests
ctest --test-dir "$b" -R '^(stci\.|images\.|resources\.|objects\.|vfs\.)' \
  --output-on-failure --no-tests=error
git diff --check
```

### Spielbuilds und zugehörige Regressionstests

```sh
set -eu
d="$PWD/.local-build/p710-stci-engine"
deps="$HOME/workspace/ja2-build-deps"
for variant in cpp all; do
  case "$variant" in
    cpp) enabled=OFF decoder=cpp ;;
    all) enabled=ON  decoder=rust ;;
  esac
  b="$d/$variant"
  export CARGO_TARGET_DIR="$b/cargo" CARGO_NET_OFFLINE=true
  cmake -S engine-source/platform/linux -B "$b" -DCMAKE_BUILD_TYPE=Debug \
    -DCMAKE_C_COMPILER=clang-19 -DCMAKE_CXX_COMPILER=clang++-19 \
    -DP710_RUST_STCI="$enabled" -DP710_RUST_SLF="$enabled" -DP710_RUST_BLIT="$enabled" \
    -DP710_MULTIPLAYER=OFF -DP710_VFS=ON -DBFVFS_WITH_SLF=ON \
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
    p710_native_vfs_tests p710_native_runtime_tests p710_native_menu_api_tests \
    p710_native_image_tests p710_native_resource_tests p710_native_object_tests \
    p710_native_png_tests p710_native_render_resource_guard_tests
  if [ "$enabled" = ON ]; then
    set -- "$@" p710_native_rust_stci_tests p710_native_rust_blit_tests
  fi
  cmake --build "$b" --parallel 4 --target "$@"
  pattern='^(rendering\.|video\.|vfs\.|runtime\.original_profile_boundaries$|images\.|resources\.|objects\.|png\.|stci\.|ui\.original_menu_apis$|world\.original_render_resource_guards$)'
  xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp -noreset' \
    ctest --test-dir "$b" -R "$pattern" --output-on-failure --no-tests=error
  sh rust/compare.sh "$b/foundation" "$decoder"
done
```

### Lokale Messungen in DEB13-JA2

Die Hilfsprogramme, `stci-only/paritaet.tsv`, `spieltest.txt`, `kartentest.txt`
und die Build-Protokolle liegen unter `.local-build/p710-stci-engine/` außerhalb
von Git. `matrix.sh` prüft alle Schalterkombinationen im selben Build.
Für jede Spielmessung kopiert `stage.py` nur `Ja2.ini`, `Language.ini` und
`vfs_config.native.ini`, setzt `PROFILE_ROOT` auf die neue Kopie und
prüft sie mit `--check-profile`. Die vorhandenen Spieldaten sind nur lesbar
eingebunden. Der Test verwendet keine vorhandenen Spielstände und speichert
vom Fenster nur Prüfsummen.

```sh
set -eu
d=.local-build/p710-stci-engine
sh "$d/matrix.sh"
sh "$d/link-probe.sh"
for sequence in play campaign; do
  python3 "$d/stage.py" cpp all probe
  for variant in cpp all probe; do
    xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp -noreset' \
      python3 "$d/$sequence.py" "$variant"
  done
done
sh "$d/map-link.sh"
python3 "$d/map-stage.py" cpp all map-cpp map-rust
for variant in cpp all map-cpp map-rust; do
  xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp -noreset' \
    python3 "$d/map.py" "$variant"
done
python3 "$d/verify-map.py"
```
