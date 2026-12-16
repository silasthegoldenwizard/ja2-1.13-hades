# CPU-Übersetzungspilot für Effect-Blitter

Der Pilot auf `d9fe1727342fb178d46b93ff698496f648992378` prüft, welche
mechanischen Arbeiten sich vor der sicheren Rust-Umsetzung lokal erledigen
lassen. Er verwendet nur Python, Clang 19 und Rust aus DEB13-JA2. Es wurden
keine Werkzeuge oder Abhängigkeiten installiert.

## AST-Inventar

Nach dem Erzeugen von `.local-build/current-engine-world-z` läuft:

```sh
python3 rust/effect/inventory.py
rustc --edition 2021 -D warnings \
  .local-build/cpu-translation-pilot/effect-policies.rs \
  -o .local-build/cpu-translation-pilot/effect-policies
.local-build/cpu-translation-pilot/effect-policies
```

Das Skript prüft die Definitionen im echten `NativeEffectBlitters.cpp` gegen
den Header und erzeugt ein vollständiges JSON-Inventar sowie eine
kompilierbare Rust-Policy-Tabelle. Der geprüfte Lauf fand alle 30 Exports und
ordnete sie zwölf Effect-Varianten zu. Es fehlten weder Definitionen noch
Policy-Zuordnungen. Die Tabelle meldete 21 Z-Pfade, 15 Clip-Pfade und 13
Pfade mit statischer oder dynamischer Z-Schreibregel.

Clang benötigte je AST-Abfrage rund 0,05 bis 0,09 Sekunden. Die gefilterte
Rohdarstellung der Wrapper umfasste 245.456 Byte. Das Skript reduziert sie
auf die Zuordnungen und Kennzahlen, ohne den Roh-AST in die Arbeitsnotizen zu
übernehmen.

## Probeübersetzung

Der reine C++-Helfer `gradient` diente als günstiger Positivfall. Eine
mechanische Tokenübersetzung erzeugte eine Rust-Signatur, kompilierte aber
nicht. Alle acht ausführbaren Zeilen benötigten Nacharbeit für getrennte
Deklarationen, bedingte Ausdrücke, Indexumwandlungen, Integererweiterung und
Blocksyntax.

Die korrigierte sichere Rust-Funktion wurde anschließend direkt gegen den
gleichnamigen Helfer aus dem vorbereiteten C++-Quelltext geprüft. Acht
synthetische vorzeichenbehaftete 16-Wert-Patches und alle `dx`-/`dy`-Paare
von -240 bis 240 ergaben 1.850.888 `i32`-Ergebnisse. Beide 7.403.552-Byte-
Ausgaben waren bytegleich und hatten den SHA-256-Wert
`3a4095823647d18600912d9f8395517c669283680427a1a3307264f09ac05d2e`.
Der öffentliche LandGrad-Pfad war nicht Gegenstand dieses isolierten
Helfervergleichs.

Der gemeinsame Pixelkern `run` ist kein günstiger Transpilationsfall. Sein
gefilterter AST enthält 759 Knoten, darunter 25 Bedingungen, 68
Memberzugriffe, neun Arrayzugriffe, 14 unäre Operationen und zwei explizite
Casts. Eine automatisch kompilierende Fassung würde deshalb die
sicherheitsrelevante Pointer-, Alias- und Ownership-Arbeit nicht ersparen.

## Entscheidung

- Das AST-Inventar und die Erzeugung von Policy- und Testtabellen werden für
  weitere Blitterfamilien verwendet.
- Reine arithmetische Helfer können als Übersetzungskandidaten dienen, müssen
  aber weiterhin bytegenau gegen den echten C++-Pfad geprüft werden.
- Pointerkern, Slices, Vorabprüfung und Schreibatomarität bleiben eine
  manuelle sichere Rust-Umsetzung. Automatisch erzeugter Code gelangt nicht
  ungeprüft in den Produktpfad.
- Das frühere
  [`m-pedro/cpp2rust`](https://github.com/m-pedro/cpp2rust)-Beispiel bleibt
  nur als Vorbild für parallele C++-/Rust-Vergleiche relevant. Es ist kein
  benötigtes Werkzeug und bleibt entfernt.
- RTK, sccache und Blaze erzeugen keinen Rust-Code. Sie bleiben für diesen
  Übersetzungspiloten entfernt; die gemessenen AST- und Wiederholungsbuilds
  sind zudem nicht der aktuelle Zeitengpass.

## Cpp2Rust-Gegenprobe

Der davon unabhängige
[`Cpp2Rust/cpp2rust`](https://github.com/Cpp2Rust/cpp2rust)-Transpiler wurde am
Commit `c6d235c7c24c1e2530cf9248f59fe1cbcc5c1eb5` gebaut. Rust 1.100.0 und
`nightly-2026-11-11` liegen dafür getrennt vom System-Rust unter
`.local-build/tools/`. Der Quellstand erwartet Clang 23. Unter Clang 22.1.8
genügten in der isolierten Werkzeugkopie zwei versionsbedingte Guards: der
erst ab Clang 23 vorhandene `ExplicitInstantiationDecl`-Besucher und die dort
erweiterte `InitListExpr`-Signatur. Die Produktquellen und die Cpp2Rust-Referenz
blieben unverändert.

Die beiden betroffenen Upstream-Fixtures bestanden mit Refcount- und
Unsafe-Modell. Zusätzlich bestanden 86 `libcc2rs`- und 24 Makrotests. Von den
721 Lit-Tests liefen 720: 690 bestanden und 30 erwartete Negativfälle blieben
XFAIL. Ausgeschlossen wurde nur `vector.capacity.cpp`, weil dieser C++-Fall
auf dem Host bereits vor der Übersetzung mit Clang 19, Clang 22 und GCC 14 an
libstdc++ 14 scheitert. Acht lokale Socket- und Interface-Tests benötigen den
Lauf außerhalb der Sandbox; mit weiterhin deaktiviertem Cargo-Netzwerk waren
sie erfolgreich.

Der unveränderte `gradient`-Helfer erzeugte in beiden Modellen Rust, das wegen
fünf nicht aufgelöster `std::clamp`-Aufrufe nicht kompilierte. Nach Ersetzen
dieser Aufrufe durch einen wertbasierten C++-Helfer mit derselben
Ganzzahlsemantik kompilierten beide Ausgaben ohne weitere Korrektur. Die
Refcount-Fassung umfasste 54, die Unsafe-Fassung 51 Zeilen. Acht Patches und
alle `dx`-/`dy`-Paare von -240 bis 240 ergaben je 1.850.888 bytegleiche Werte
mit SHA-256
`3a4095823647d18600912d9f8395517c669283680427a1a3307264f09ac05d2e`.
Weitere 786.432 Ergebnisse über den vollständigen `i16`-Wertebereich und
zwölf Koordinatengrenzen stimmten ebenfalls überein; ihre Ausgabe hatte
SHA-256
`80292a810b1a4b111794867a3740f048fc324cad6e41aa499d44d38450a88e67`.

Die lokalen Mediane für den 1.850.888-Fälle-Lauf lagen bei 9,99 ms für die
manuelle sichere Rust-Fassung, 13,79 ms für die vorbereitete Refcount-Ausgabe
und 8,12 ms für die vorbereitete Unsafe-Ausgabe. Eine erst im erzeugten Rust
ergänzte Refcount-Begrenzung benötigte dagegen 368,07 ms, weil sie pro Aufruf
15 `Rc<RefCell<_>>`-Temporaries erzeugte. Diese Prozessmessung ist kein
Spiel- oder Bildratenbenchmark.

Damit bleibt Cpp2Rust ein nützliches unabhängiges Kontrollwerkzeug für kleine,
wertbasierte Rechenhelfer. Für den Produktpfad ist die handgeschriebene sichere
Rust-Fassung kürzer, ohne zusätzliche Laufzeit und leichter auf Slice-, Alias-
und Lebensdauerverträge zu prüfen. Automatisch erzeugter Code und `libcc2rs`
werden nicht in die Engine übernommen. Befehle, vollständige Ausgaben und
Prüfsummen liegen unter `.local-build/astra-cpp2rust-review/`.
