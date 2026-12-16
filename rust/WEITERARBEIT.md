# Hades Core auf Linux x86-64

Der [öffentliche Entwicklungsstand](../docs/RUST-PORT.md) vom 16. Dezember
2026 enthält den Rust-Workspace und die 228 Integrationspatches bis zu den
[Lichtwegen](ja2-palette-ffi/README.md#lichtwege). Der integrierte Baum
umfasst 1.998 Dateien. Seine SHA-256-Prüfsumme lautet
`f9dd7393fa30f66ec391aca0e97e4cd53cf6090b6080173cdf6c2618e70e5bd8`.

## Geprüfter Stand

Im Projektstamm führt `cargo test --manifest-path rust/Cargo.toml --locked --workspace`
die Rust-Tests aus. Der letzte lokale Abgleich ergab 1.438 bestandene Tests.
Zwei weitere Tests für SLF und STCI verwenden separat erzeugte Testdaten.
Der [Meilensteinvergleich](PARITAET.md) und die [Spielprüfungen](playtest/README.md)
erfordern die vollständige Entwicklungsumgebung. Die geprüften Spielwege
umfassen das Menü, den ersten Sektor, das Postfach und das wechselseitige
Laden. Eine vollständige Kampagne bleibt offen.

## Offene Punkte und nächste Schritte

- Die [Rekonstruktion](prepare-current-engine.py) setzt die separate
  C++-Referenz `b4652956ed9fc9df795d8e3efa22450c0a08d228` voraus. Für
  einen vollständigen Spielbuild aus öffentlichen Quellen fehlt diese Basis.
- Weitere Komponenten nach den [Architekturentscheidungen](ZIEL.md)
  migrieren. Mod-Konfigurationen und fortgeschrittene Spielstände
  brauchen eigene Vergleiche.
- Vor der Übernahme der gesamten Spielstandsteuerung die [Abbruchfälle](PARITAET.md#unterbrochenes-speichern)
  und die [unabhängige Referenz](ZIEL.md#f03-unabhängige-originalreferenz)
  prüfen.
