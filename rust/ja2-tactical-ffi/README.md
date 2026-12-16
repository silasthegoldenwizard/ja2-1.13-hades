# Taktische Rust-Kerne

`ja2-tactical-ffi` bildet die Entscheidung pro Soldat aus
`NumCapableEnemyInSector()` in `Tactical/Overhead.cpp` ab. Mit
`P710_RUST_CAPABLE_ENEMY=ON` importiert `rust/cmake/Tactical.cmake` das Crate
und erzeugt den internen C-Header. Der vorhandene C++-Code durchläuft weiter
`Menptr`, zählt die Treffer und behält die öffentliche Engine-ABI; der Schalter
ist standardmäßig aus.

## ABI und Verhalten

Die pointerfreie interne ABI übergibt nur die für die Entscheidung benötigten
Skalare:

```c
uint8_t ja2_tactical_is_capable_enemy(
    uint8_t active,
    uint8_t in_sector,
    uint8_t dead,
    int8_t life,
    uint8_t prisoner_of_war,
    uint8_t neutral,
    uint8_t side,
    int8_t ok_life);
```

Rust zählt genau aktive, im Sektor befindliche, nicht tote, nicht neutrale
Gegner mit einer Seite ungleich null, die keine Kriegsgefangenen sind. Die
Lebenspunkte müssen mindestens `OKLIFE` betragen. Wie im gepinnten P710-Code
besteht der Sonderfall `life == 0` dennoch die Lebenspunktschranke; alle
anderen Ausschlüsse einschließlich `SOLDIER_DEAD` gelten unverändert. Negative
Lebenswerte sowie `1..OKLIFE-1` werden abgelehnt. Nur
`SOLDIER_POW` schließt aus; ein allein gesetztes `SOLDIER_POW_PRISON` nicht.

Der Adapter normalisiert C-Wahrheitswerte mit `!= 0`, übergibt `bLife` und
`bSide` mit ihrer vollen Breite und erhält `OKLIFE` aus der C++-Engine. Die
Antwort ist stets null oder eins. Keine Panik darf die C-ABI überschreiten;
bei einem internen Fehler lautet die Antwort null.

## Rust-Tests

Die Tests decken alle Ausschlussmerkmale, nichtkanonische C-Wahrheitswerte,
die vorzeichenbehafteten Lebensgrenzen von `-128` bis `127`, den
Null-Lebenspunkte-Sonderfall, den frei übergebenen Schwellwert und die
kanonische Antwort ab.

```sh
cargo test --manifest-path rust/Cargo.toml -p ja2_tactical_ffi \
  --locked --offline
```

Der vollständige Workspace bestand 126 Tests; zwei bestehende, von nativen
Artefakten abhängige Tests blieben erwartungsgemäß ignoriert.

## Engine-Parität

Die Clang-23-Debug-Builds unter `.local-build/p710-capable-enemy/` verwenden
denselben rekonstruierten Enginebaum und alle bisherigen Rust-Schalter. Nur
`P710_RUST_CAPABLE_ENEMY` ist im Verzeichnis `cpp` aus und in `rust` an.

```sh
ctest --test-dir .local-build/p710-capable-enemy/cpp \
  -R '^combat[.](capable_enemy_matrix|original_melee_battle_end_.*)$' \
  --output-on-failure
ctest --test-dir .local-build/p710-capable-enemy/rust \
  -R '^combat[.](capable_enemy_(matrix|rust_dispatch)|original_melee_battle_end_.*)$' \
  --output-on-failure
```

Der C++-Build bestand 10/10, der Rust-Build einschließlich Dispatch-Test
11/11 CTests. Die gemeinsame Matrix bestand 22 Assertions für die einzelnen
Felder und ihre Grenzwerte. Der Rust-Dispatch ersetzte die Antwort gezielt,
belegte genau einen Aufruf pro `Menptr`-Eintrag und bestand drei weitere
Assertions.

Die normierten Ausgaben aller neun vorhandenen Nahkampfvarianten waren
zwischen C++ und Rust bytegleich. Die acht nicht gestaffelten Varianten
erreichten den tatsächlichen Gefechtsende-Verbraucher; dort belegte der Wrapper
die vollständige Abfrage des Soldatenfeldes. Der gestaffelte Fall erreicht die
Gegnerzählung absichtlich noch nicht.

Der fokussierte Clang-23-Lauf bestand Matrix, Dispatch sowie den tödlichen
und den überlebten Nahkampftreffer 4/4 mit ASan, UBSan und LeakSanitizer. Die
Sanitizer instrumentieren die C++-Engine, den Adapter und die Testgrenze; die
Rust-Interna decken die Rust-Unit-Tests ab. Beide vollständigen Spielziele
linkten, die Rust-Variante enthält `ja2_tactical_is_capable_enemy`, und beide
Programme beantworteten `--help` erfolgreich. Ein vollständiger Spielablauf
mit dieser Rust-Entscheidung wurde in diesem Schritt nicht ausgeführt.

```sh
ctest --test-dir .local-build/p710-capable-enemy/asan \
  -R '^combat[.](capable_enemy_(matrix|rust_dispatch)|original_melee_battle_end_(lethal-hit|surviving-hit))$' \
  --output-on-failure
```

LeakSanitizer muss dabei außerhalb eines `ptrace`-Werkzeugrahmens laufen.

## NCTH-Gegenkraft

Mit `P710_RUST_RECOIL=ON` berechnet Rust den deterministischen Kern von
`AdjustCounterForceAccuracyForSight()` und `CalcCounterForceChange()` aus
`Tactical/LOS.cpp`. Der Schalter ist standardmäßig aus. C++ behält den
`SOLDIERTYPE`-Zugriff, die sieben optionalen `ScreenMsg`-Meldungen, beide
Aufrufe von `Random()` und den restlichen `CalcRecoilOffset()`-Ablauf.

Die pointerfreie ABI teilt die Berechnung in Plan und Abschluss. Der Plan
liefert Delta, Mindestfehler, Zufallsgrenze und Meldungscode. Danach ruft C++
unverändert zuerst `Random(plan.random_bound)` und anschließend `Random(2)`
auf und übergibt beide Ergebnisse an den Abschluss. Dadurch bleiben Zustand
und Reihenfolge des Engine-Zufallsgenerators in C++.

```c
struct Ja2CounterForcePlan {
    uint32_t accepted;
    uint32_t random_bound;
    float delta;
    float min_error;
    uint32_t message;
};

struct Ja2CounterForcePlan ja2_tactical_counter_force_plan(
    uint32_t accuracy, float counter_force_max, float muzzle_offset,
    float recoil, float previous_counter_force, uint32_t intended_bullets,
    int8_t burst_count, uint8_t attacking_second_hand,
    uint8_t valid_second_hand_burst, float max_increment,
    float min_error_factor);
float ja2_tactical_counter_force_finish(
    float delta, float min_error, uint32_t random_error,
    uint8_t positive_error);
uint32_t ja2_tactical_adjust_counter_force_accuracy(
    uint32_t accuracy, uint32_t range, int32_t sight_range,
    uint8_t visibility_penalty);
```

`Ja2CounterForcePlan` ist 20 Byte groß und auf vier Byte ausgerichtet; die
Felder liegen bei `0/4/8/12/16`. Die Meldungscodes `1..7` entsprechen den
sieben historischen Zweigen. Die Rust-Umsetzung erhält P710s ternäre
`__min`-/`__max`-Operandenwahl einschließlich Gleichheit und vorzeichen-
behafteter Null, die `FLOAT`-Auswertungsfolge sowie das `UINT32`-Wrapping bei
Genauigkeit und verbleibenden Schüssen.

Nur `FE_TONEAREST` verwendet Rust. Ein anderer Prozessrundungsmodus sowie
negative Burst-Zähler, ungültige oder überlaufende Fließkommazustände und
mehr als 1.000.000 Simulationsschritte fallen vor den Zufallsaufrufen auf den
unveränderten C++-Kern zurück. Diese Fälle sind kein Vertrag gültiger
P710-Spielzustände. Paniken dürfen die C-ABI nicht überschreiten.

`platform/linux/NativeRecoil.cpp` ist eine schmale, verhaltensneutrale
Brücke für Maximalstärke und Genauigkeit. Sie erlaubt dem synthetischen Test,
den echten Aufruf `CalcRecoilOffset()` zu durchlaufen, obwohl GNU-`--wrap`
Aufrufe innerhalb derselben `LOS.cpp`-Objektdatei nicht ersetzt.

### Paritätsnachweis

Die getrennten Clang-23-Debug-Builds unter
`.local-build/p710-rust-recoil/{cpp,rust}` unterscheiden sich nur durch
`P710_RUST_RECOIL`. Beide bestanden die 60 bisherigen Assertions sowie eine
Matrix aus 240 Gegenkraft- und 400 Sichtfällen. Die normierte Ausgabe war
bytegleich:

- Gegenkraft: `4aa5d1048d13502f`
- Sichtskalierung: `f7c35b76a87f9e27`
- echter `CalcRecoilOffset()`-Verbraucher mit Einzel-, Haupt- und Zweithand:
  `af407c635909f513`

Die Matrix prüft zusätzlich alle sieben Meldungszweige, beide Fehlerzeichen,
Zufallsgrenzen sowie Haupt-/Zweithand und Dual-Burst. Der Verbraucher bestand
27 Assertions und beobachtete zwei Zufallsaufrufe je Achse. Der Rust-Dispatch
bestand 16 Sentinel- und Rückfallprüfungen, darunter einen abgelehnten Plan
vor jedem Zufallsaufruf und den C++-Rückfall bei `FE_DOWNWARD`.

```sh
ctest --test-dir .local-build/p710-rust-recoil/cpp \
  -R '^combat[.](original_ncth_counter_force|original_ncth_counter_force_consumer)$' \
  --output-on-failure
ctest --test-dir .local-build/p710-rust-recoil/rust \
  -R '^combat[.](original_ncth_counter_force|original_ncth_counter_force_consumer|ncth_counter_force_rust_dispatch)$' \
  --output-on-failure
```

Der C++-Build bestand 2/2, der Rust-Build 3/3 CTests. Der fokussierte
Clang-23-Lauf bestand dieselben drei Rust-CTests mit ASan, UBSan und
LeakSanitizer; LeakSanitizer lief außerhalb des `ptrace`-Rahmens. Beide
vollständigen Spielziele linkten und lieferten für `--help` bytegleiche
Ausgaben. Das Rust-Spielbinary enthält die drei neuen ABI-Symbole. Ein
vollständiger Spielablauf mit diesem NCTH-Pfad wurde noch nicht ausgeführt.
