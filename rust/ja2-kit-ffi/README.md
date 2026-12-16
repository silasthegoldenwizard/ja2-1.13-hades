# Kit-Verbrauch in Rust

Dieser Migrationsschritt verlegt die deterministische Entscheidung über einen
einzelnen Kit-Stapeleintrag nach Rust. Die beiden bestehenden Aufrufer
`UseKitPoints` und `UseTotalMedicalKitPoints` behalten ihre Schleifen,
Objektverwaltung, Statistik und Oberflächenaktualisierung in C++.

`ja2-core` enthält die sichere, reine Berechnung ohne externe Abhängigkeiten.
`ja2-kit-ffi` stellt sie als statische Bibliothek über
`ja2_kit_consume_entry` bereit. Mit `P710_RUST_KIT=ON` bindet Corrosion das
Crate ein und cbindgen erzeugt `ja2_kit.h`. Der Schalter ist standardmäßig
aus; dann läuft dieselbe zusammengefasste Berechnung vollständig in C++.

## Verhaltensgrenze

Die Eingaben sind der vorzeichenbehaftete Objektstatus, die noch benötigten
Punkte, der positive prozentuale Statusverbrauch und die Information, ob ein
leerer Behälter erhalten bleibt. Das Ergebnis enthält die verbleibenden
Punkte, den neuen Status und eine der Aktionen `Finish`, `KeepEmpty` oder
`Remove`.

Die Ganzzahlarithmetik entspricht P710: zuerst wird in 32 Bit multipliziert,
dann ganzzahlig durch 100 geteilt. Beim Ermitteln verfügbarer Punkte wird der
Quotient wie in `UsableKitPointsFromStatus` auf 16 Bit eingeengt. Exakte
Erschöpfung entfernt den Eintrag; ein wiederbefüllbarer Behälter bleibt mit
Status 1 erhalten.

Ein Verbrauchssatz von null bleibt im vorhandenen C++-Sonderpfad. Dort kann
ein Eintrag eine Anforderung erfüllen, ohne Punkte oder Status zu verändern;
die allgemeine Berechnung würde dagegen durch den Verbrauchssatz teilen. Die
ABI weist deshalb null ebenso wie ein ungültiges Kennzeichen oder einen
Nullzeiger zurück und verändert den Ausgabepuffer nicht.

## Paritätsnachweis

Zwei getrennte Debug-Builds unter `.local-build/p710-rust-kit/` verwenden
denselben reproduzierten Enginebaum. In `cpp` ist nur der Kit-Schalter aus, in
`rust` sind alle vier Rust-Anbindungen aktiv. Linker-Wrapper belegen im
Rust-Build echte `ja2_kit_consume_entry`-Aufrufe und weisen ungültige
Rust-Ergebnisse zurück. Der Matrixvergleich fragt beide Backends vorab ab und
lehnt dieselbe Programmdatei auf beiden Seiten ab.

```sh
ctest --test-dir .local-build/p710-rust-kit/cpp \
  -R '^inventory[.]original_kit_stack_' --output-on-failure
ctest --test-dir .local-build/p710-rust-kit/rust \
  -R '^inventory[.]original_kit_stack_' --output-on-failure
python3 rust/kit/compare.py \
  --cpp-build .local-build/p710-rust-kit/cpp \
  --rust-build .local-build/p710-rust-kit/rust
```

Beide Varianten bestanden jeweils 3/3 echte Aufrufertests. Der Matrixlauf
verglich 60.000 vollständige Ausgabezeilen einschließlich Rückgabewert,
Stapelzustand, Nachlegen, Oberflächenmarkierung und Verbrauchsstatistik
bytegenau. Beide Ausgaben haben SHA-256
`47c791d4d336dff748ad2e32a0764f6e2d0f7427f4ede3f3a8978b90453063d7`.

Der integrierte Rust-Build bestand zusätzlich den bisherigen Fokus von 23
CTests. Sein Spielbinary beantwortete `--help` und enthält die fünf früheren
Rust-Funktionen sowie `ja2_kit_consume_entry`. Ein echter Spielablauf und das
Laden bestehender Spielstände wurden in diesem Schritt nicht geprüft.

Ein zusätzlicher Neubau mit ASan und UBSan kompilierte den Enginepfad, konnte
das Testprogramm aber nicht linken: In der vorhandenen Clang-19-Installation
fehlen die benötigten `libclang_rt.asan`-Archive. Es wurde nichts installiert.
Der Sanitizer-Nachweis gilt daher nur für die früheren C++-Kit-Tests, nicht für
diesen neuen Rust-ABI-Pfad.

Ein versuchter Neubau aller nativen Testprogramme erreichte 96 Prozent und
endete beim Linken wegen des vollen Dateisystems. Die dabei zusätzlich
erzeugten Programme wurden wieder entfernt. Deshalb sind für diesen Kandidaten
der 23-Test-Fokus und die Kit-Vergleiche aktuell belegt; die frühere
vollständige native Abnahme ist nur historischer Nachweis des Vorgängerstands.

## Rust-Prüfungen

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo test --manifest-path rust/Cargo.toml --workspace --locked --offline
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets \
  --locked --offline -- -D warnings
git diff --check
```
