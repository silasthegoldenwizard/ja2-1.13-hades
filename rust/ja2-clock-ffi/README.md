# Monotone SGP-Uhr und Gameplay-Timer in Rust

`ja2-clock-ffi` bildet den Zustandskern aus `sgp/NativeClock.cpp` als statische
Rust-Bibliothek ab. Mit `P710_RUST_CLOCK=ON` importiert
`rust/cmake/Clock.cmake` das Crate und erzeugt den C-Header. Der vorhandene
C++-Adapter behält die öffentliche Engine-ABI und die beiden Datensymbole;
der Schalter ist standardmäßig aus.

## ABI und Verhalten

Die interne C-ABI entspricht den fünf bestehenden Operationen mit einem
`ja2_clock_`-Präfix:

```c
typedef struct Ja2ClockSample {
    uint32_t current;
    uint32_t value;
} Ja2ClockSample;

uint8_t ja2_clock_initialize(void);
uint32_t ja2_clock_shutdown(void);
uint32_t ja2_clock_get(void);
Ja2ClockSample ja2_clock_set_countdown(uint32_t duration);
Ja2ClockSample ja2_clock_is_ticking(uint32_t deadline);
```

`Ja2ClockSample` enthält in `current` den bei derselben gesperrten Operation
beobachteten Uhrwert und in `value` die berechnete Deadline beziehungsweise
Restdauer. Der Adapter kann damit die vorhandenen C++-Datensymbole atomar zur
Uhrberechnung nachführen. Shutdown gibt aus demselben Grund den eingefrorenen
Uhrwert zurück.

Ein Prozess startet mit dem Uhrwert null. Die Initialisierung beginnt eine
neue monotone Millisekundenepoche, Shutdown speichert den letzten Wert und
friert ihn ein, und eine erneute Initialisierung beginnt wieder bei null.

Die Umwandlung der verstrichenen Zeit und die Addition eines Countdowns
erfolgen modulo 2^32. Die Deadline-Prüfung bleibt absichtlich nicht
überlaufbewusst: Nur eine numerisch größere Deadline gilt als aktiv. Damit
bleibt das beobachtete Verhalten des C++-Kandidaten auch an der 32-Bit-Grenze
erhalten.

Ein globaler Mutex serialisiert sämtliche Zustandsänderungen. Ein vergifteter
Mutex wird mit seinem letzten Zustand weiterverwendet. Keine Panik darf die
C-ABI überschreiten; bei einem internen Fehler liefern Initialisierung,
Shutdown und die direkte Uhrabfrage null. Countdown und Deadline-Prüfung
liefern dann in beiden Ergebnisfeldern null.

Die C++-Datensymbole `guiStartupTime` und `guiCurrentTime` gehören nicht zu
diesem Crate. Der schmale Engine-Adapter führt sie weiter und serialisiert ihre
Aktualisierung zusammen mit dem Rust-Aufruf. Größe, Ausrichtung und Feldoffsets
von `Ja2ClockSample` werden auf beiden Seiten geprüft.

## Tests

Die Unit-Tests prüfen Kaltzustand, Initialisierung, Freeze und Neustart,
32-Bit-Überläufe von Zeit, Countdown und Deadline, Poison-Recovery sowie
gleichzeitige ABI-Aufrufe aus acht Threads.

```sh
cargo test --manifest-path rust/Cargo.toml -p ja2_clock_ffi --locked --offline
```

## Engine-Parität

Zwei getrennte Clang-23-Debug-Builds unter `.local-build/p710-rust-clock/`
verwenden denselben rekonstruierten Enginebaum und alle bisherigen
Rust-Schalter. Nur `P710_RUST_CLOCK` ist im Verzeichnis `cpp` aus und in
`rust` an. Der gemeinsame Test prüft zehn Zeitinvarianten; seine normierte
Ausgabe ist in beiden Prozessen bytegleich. Der zusätzliche Rust-Test ersetzt
die drei Wertantworten gezielt durch Sentinelwerte und belegt damit, dass die
öffentliche C++-ABI den Rust-Rückgabewert sowie denselben Uhrsnapshot übernimmt.
Linker-Wrapper beobachteten alle fünf internen Rust-Aufrufe.

```sh
ctest --test-dir .local-build/p710-rust-clock/cpp \
  -R '^clock[.]sgp_monotonic$' --output-on-failure
ctest --test-dir .local-build/p710-rust-clock/rust \
  -R '^clock[.](sgp_monotonic|sgp_rust_dispatch)$' --output-on-failure
```

Der vorhandene synthetische Filmtest ruft über `BinkPollFlics()` den echten
Produktionspfad `GetClock()` auf. Im Rust-Build prüft ein Wrapper genau einen
Rust-Uhrabruf an dieser Stelle. Beide Backends bestanden denselben Test unter
einem privaten Xvfb:

```sh
xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp -noreset' \
  ctest --test-dir .local-build/p710-rust-clock/rust \
  -R '^movies[.](generate_fixtures|original_bink_native_interfaces)$' \
  --output-on-failure
```

Der isolierte Clang-23-Lauf instrumentierte den C++-Adapter und den ABI-Test
mit ASan und UBSan; LeakSanitizer lief ebenfalls. Die 2/2 Clock-CTests
bestanden. Die Rust-Interna decken die Rust-Unit-Tests ab. Beide vollständigen
Spielziele linkten; die Rust-Variante exportiert die fünf `ja2_clock_*`-Symbole
neben der unveränderten öffentlichen Uhr-ABI, und beide Programme beantworteten
`--help` erfolgreich.
Live-Millisekunden aus getrennten Prozessen werden nicht bytegenau verglichen;
für sie sind die gemeinsamen Invarianten maßgeblich. Ein vollständiger
Spielablauf mit der Rust-Uhr wurde in diesem Schritt nicht ausgeführt.

## Gameplay-Timer-Übergänge

Der getrennte Schalter `P710_RUST_GAME_TIMER` übernimmt fünf reine
Zustandsübergänge aus `Utils/native_game_timer.cpp`. Er ist unabhängig von
`P710_RUST_CLOCK` und standardmäßig aus. Thread, monotone Zeitquelle,
SDL-Weckereignis, Callbackregister, Engine-Globals und Soldatenzugriffe
bleiben in C++. Rust erhält ausschließlich Werte und gibt ausschließlich
Werte zurück:

- `ja2_game_timer_accepted_tick` bestimmt Tick, Benachrichtigung und
  Restzeit eines angenommenen Pulses.
- `ja2_game_timer_decide_tick` prüft die strikte High-Speed-Deadline und
  liefert die nächste Deadline.
- `ja2_game_timer_next_wait` berechnet den Wartehinweis und die historische
  125-µs-Reparatur.
- `ja2_game_timer_advance_clocks` aktualisiert Spiel- und No-Pause-Uhr.
- `ja2_game_timer_update_countdown` aktualisiert einen 10-ms-Zähler und den
  kleinsten Restzeithinweis.

Jede Funktion liefert ein eigenes `repr(C)`-Ergebnis mit Status `0` für
Erfolg oder `1` für ungültige Eingaben beziehungsweise einen abgefangenen
Panikfall. Der C++-Adapter veröffentlicht ein Ergebnis nur bei Status `0`;
sonst führt er die unveränderte C++-Operation mit den ursprünglichen
Eingabewerten aus. Größen, Ausrichtungen und sämtliche Feldoffsets werden
auf beiden Seiten statisch geprüft. Die gültigen Updateperioden entsprechen
dem Treibervertrag `1..INT32_MAX`.

### Fristen beim Überlauf

`NextWait` interpretiert die Differenz `deadline.wrapping_sub(now)` als
`i64`. Das entspricht der Konvertierung von Clang 23 unter Linux x86-64.
Ist der Betrag größer als 15.000 µs, setzt der Timer Wartezeit und
Folgefrist auf 125 µs beziehungsweise `now + 125` mit möglichem Überlauf.
Sonst bleibt die Frist erhalten und die Wartezeit beträgt mindestens null.
Damit führt eine neue Frist von `4` bei `now = u64::MAX - 5` zu 10 µs.
Der frühere Rust-Kern setzte in diesem Fall die Frist auf `119`.

Die Konvertierung großer vorzeichenloser Werte ist in C++17
implementierungsabhängig. Wenn `now > deadline` und der Abstand genau
`2^63` ist, negiert die C++-Referenz `INT64_MIN`. Das ist undefiniert.
Rust berechnet den Betrag mit `unsigned_abs()` und wendet die 125-µs-Regel
an. Vier solche Eingaben laufen nur durch die Rust-ABI. Die
[Grenzmatrix](../PARITAET.md#timer-fristen) lässt diese Fälle für C++ aus.

Der Vergleich auf dem Enginebaum `8e8a1f5e` zeigte vor der Korrektur bei
`now = 0` und Frist `u64::MAX` fälschlich 125 µs. Die alten CTests
bestanden dabei. Unter `.local-build/current-dev/reports/` enthält
`20261214T225446.670472Z` die Abweichung. Nach der Korrektur bestanden
die gezielte Prüfung `20261214T230102.418980Z` und die Abnahme
`20261214T230116.898474Z` mit 38 CTests und 165 Rust-Tests sowie zwei
getrennten Formatprüfungen. Der Release-Vergleich `20261214T230206.945013Z`
bestätigte 18 Speicher- und Ladezyklen und beide Kaltstarts. Die aktive
Zeit bis zur Karte änderte sich um +0,30 %. Warnungen betrafen die
CPU-Zeit im Menü und auf der Karte, die Laptop-Phase und das zweite Laden.
Spiel und Xvfb liefen auf den vCPUs 8 und 9, parallel zur Kontrollmessung
auf vCPU 2 und 3.

### Parität und Belastungsprobe

Zwei Clang-23-Builds unter `.local-build/p710-rust-game-timer/` unterschieden
sich ausschließlich durch `P710_RUST_GAME_TIMER`. Beide bestanden 43
Produktionskernprüfungen und 216 gemeinsame Matrixfälle mit demselben Digest:

```text
PASS: 43 production gameplay timer checks; matrix_cases=216 digest=0xcd384180025b66fc
```

Der Rust-Build bestand zusätzlich 25 Dispatch- und Rückfallprüfungen. Eine
selbstprüfende Belastungsprobe führte in beiden Varianten fünf Millionen
Countdown-Übergänge aus und ergab denselben Digest
`0xa9cd4bedfa3f21f7`. Ein einzelner Release-Lauf benötigte auf der Test-VM
ungefähr 0,012 s in C++ und 0,060 s über die Rust-ABI. Das ist eine
Beobachtung ohne festes Zeitlimit; der zusätzliche Aufwand liegt grob bei
10 ns pro Aufruf.

```sh
ctest --test-dir .local-build/p710-rust-game-timer/cpp \
  -R '^clock[.](original_gameplay_core|gameplay_countdown_stress)$' \
  --output-on-failure
ctest --test-dir .local-build/p710-rust-game-timer/rust \
  -R '^clock[.](original_gameplay_core|gameplay_countdown_stress|gameplay_rust_dispatch)$' \
  --output-on-failure
```

Der isolierte Clang-23-Lauf bestand dieselben drei Rust-CTests mit ASan,
UBSan und LeakSanitizer. Zwei vollständige Spielziele mit allen vorherigen
Rust-Schaltern linkten und lieferten bytegleiche `--help`-Ausgabe. Der
Rust-Schalter wurde außerdem bei deaktiviertem `P710_RUST_CLOCK` erfolgreich
gebaut, womit die unabhängige Anbindung belegt ist. Der Test durchläuft den
echten `Driver` mit Worker und Wake-Callback. Zusätzlich liefen beide
vollständigen Spielbuilds mit getrennten Profilkopien und demselben Asset-Root
je zwölf Sekunden unter Xvfb bis zum absichtlichen Timeout. Laut Quellcode
ruft der native Hauptloop `PumpJA2Clock()` auf. Angenommene Pulse führen zu
`Timer Control.cpp::ApplyPulse`. Der Starttest hat diesen Aufruf nicht
gemessen. Die spätere [Pulsprobe](../PARITAET.md#timer-verbraucher)
prüft den echten Verbraucher im Spielobjekt einschließlich Callback
und vergleicht die Zustände nach sieben kontrollierten Pulsen.
Den Weg vom laufenden Worker bis zum gerenderten Bild prüft sie nicht.

Der rekonstruierte Enginebaum liegt unter
`.local-build/p710-rust-game-timer/final-source/`, umfasst 1.896 Dateien und
hat die SHA-256-Baumidentität
`fd5d53c9edb3b9eab2fd8d654200ddd0c14be77f554dda6ec19a31351bf12440`.
