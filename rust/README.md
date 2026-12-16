# Jagged Alliance 2 v1.13 Hades Core in Rust

Die [englische Kurzanleitung](../docs/RUST-PORT.md) beschreibt die
Rust-Tests eines frischen Klons. Der vollständige Spielbuild setzt eine
separate C++-Referenz und die Entwicklungsumgebung voraus.

Zum Einstieg dienen [Ziel und Abschlusskriterien](ZIEL.md), der
[geprüfte Arbeitsstand](WEITERARBEIT.md) und die [Prüfanleitung](PARITAET.md).

## Das Spiel mit Rust bauen

Im Projektstamm auf DEB13-JA2 baut [build.py](build.py) den aktuellen
Linux-Einzelspieler mit allen bisher migrierten Rust-Gruppen.

```sh
python3 -B rust/build.py
```

Das Release-Programm liegt unter
`.local-build/current-dev/release-rust/p710_native_game`.
`--debug` baut stattdessen `.local-build/current-dev/rust/p710_native_game`.
`--jobs N` begrenzt die parallelen Ninja-Aufträge. Der Helfer nutzt den
gleichen [geprüften Quellbaum und Cache](PARITAET.md#voraussetzungen-und-wiederverwendung)
wie der Paritätslauf. Bei einem unveränderten Build prüft er das
vorhandene Spiel erneut. Ein zweiter Link mit Diagnoseausgabe muss
bytegleich sein. Hilfe, Profilprüfung, die tatsächlichen Spielobjekte
und die zugehörigen Rust-Archive werden ebenfalls geprüft.

```sh
python3 -B rust/build.py --menu
```

Mit `--menu` startet das erzeugte Programm direkt im privaten Xvfb.
Der Test braucht das lokale englische Referenzprofil und dessen
Spieldaten. In einem frischen Profil müssen zwei aufeinanderfolgende
Menübilder mit der C++-Referenz übereinstimmen und das Spiel muss sich
regulär beenden. Im Spielprogramm sind dabei keine Testbeobachter aktiv.
Die [Spieltests](playtest/README.md) prüfen weitere Szenen und das
wechselseitige Laden. Die CMake-Einstellungen für manuelle Einzelvergleiche
bleiben unverändert. Noch ausstehende JA2-Funktionen laufen weiter in C++.

## Aktuellen integrierten Enginebaum erzeugen

Der neueste lokal geprüfte Stand verwendet die C++-Referenz
`b4652956ed9fc9df795d8e3efa22450c0a08d228`. Neben SLF, STCI einschließlich
reiner Rust-Deflate-Prüfung und -Pixel-Expansion, [PCX und TGA](ja2-raster-ffi/README.md),
[PNG und JPC](ja2-png-ffi/README.md), den [INI-Regeln](ja2-ini-ffi/README.md),
den [Kartenfiltern](ja2-map-ffi/README.md),
dem [Laptopzustand](ja2-laptop-ffi/README.md),
den [strategischen Ereignissen](ja2-event-ffi/README.md),
den [Spielstandköpfen](ja2-save-ffi/README.md),
den [Dateioperationen](ja2-file-ffi/README.md),
der [Eingabeverarbeitung](ja2-input-ffi/README.md), dem
[Stereomischer](ja2-audio-ffi/README.md), der
RGB565-Rechteckkopie, den [verwalteten Grafikflächen](ja2-blit-ffi/README.md#verwaltete-grafikflächen),
den [RGB565-Paletten](ja2-palette-ffi/README.md), der [Bildgeometrie](ja2-blit-ffi/README.md#bildgeometrie-und-mauskoordinaten),
den [Hintergrundkopien und Scrollbewegungen](ja2-blit-ffi/README.md#scrollen-und-hintergrundpuffer)
und der Kit-Verbrauchsentscheidung kann er den
Zustandskern der monotonen SGP-Uhr, fünf reine Übergänge des Gameplay-Timers
und die Gegnerfähigkeitsentscheidung aus `NumCapableEnemyInSector()` sowie
Sichtskalierung und Gegenkraftänderung des NCTH-Rückstoßpfads und den
EDT-UTF-16LE-Dekoder, die [XML-Tabellen und Textübergänge](ja2-text-ffi/README.md#xml-textlader),
die [native Textkonvertierung](ja2-text-ffi/README.md#native-textkonvertierung),
die [Zeichentabelle, Schriftmaße, Farbcodes und Glyphenausgabe](ja2-text-ffi/README.md#bitmapschriften),
die [Analyse von Formatzeichenketten](ja2-text-ffi/README.md#formatzeichenketten),
den transparenten sowie die
kapazitätsgebundenen Non-Z-Color-Outline-,
Outline-Shadow-, Shadow- und Intensity-ETRLE→RGB565-Pfade sowie die
tabellenbasierten Shadow-/Intensity-Pfade mit Z-Puffer und die vier normalen
World-Z-Palettenpfade, die vier Translucent-Z-Einstiege sowie die vier reinen
Pixelate-Z-Einstiege, die beiden einfachen Obscured-Z- und die beiden
OutlineObscured-Z-Einstiege, alle 18 `TransShadow`-Einstiege, die drei
World-Outline-Z-Einstiege, die beiden rohen Effect-OutlineShadow-Einstiege und
den Land-Gradient-Pfad aus `NativeEffectBlitters` sowie die sieben produktiv
verwendeten Tile-Z-Strip-Policies aus `NativeTileBlitters` in Rust ausführen. Die
Korrekturen für
Sektorausgänge, Kit-Stapel und verzögerte Nahkampftreffer bleiben enthalten.
Der Stand lässt sich ohne Änderung der beiden Quell-Checkouts in ein neues
Verzeichnis schreiben:

```sh
python3 rust/prepare-current-engine.py \
  --base-repo ~/workspace/ja2-native-core \
  --output .local-build/current-engine
```

Der Helfer liest den C++-Stand direkt aus den lokalen Git-Objekten. Er prüft
den gepinnten Commit, alle Patch-Prüfsummen und jede Anwendung vorab. Der
ETRLE-Grundpatch liegt als
[`patches/rust-etrle-blit-b465.patch`](../patches/rust-etrle-blit-b465.patch)
mit SHA-256
`f04f4d65a5fd4b15f337faa5c6bf2e130336b483e674195f43fc3b456882f411`
vor. Der Color-Outline-Nachtrag liegt als
[`patches/rust-etrle-outline-b465.patch`](../patches/rust-etrle-outline-b465.patch)
mit SHA-256
`3aa8950f4ada9bcca0dde83d6e882246dcc3a81769a15755a4bc9f787eb5db86`
vor. Der Outline-Shadow-Nachtrag liegt als
[`patches/rust-etrle-outline-shadow-b465.patch`](../patches/rust-etrle-outline-shadow-b465.patch)
mit SHA-256
`7e6670f593ccee9bba4b33b3423fe5b1b325ae00e14fad81be6393a845ee665a`
vor. Der allgemeine Shadow-Nachtrag liegt als
[`patches/rust-etrle-shadow-b465.patch`](../patches/rust-etrle-shadow-b465.patch)
mit SHA-256
`fb2685d138651adb4f51272aeae54d0ceace68085b1724cc08c52895305f4ee8`
vor. Der Z-Tabellen-Nachtrag liegt als
[`patches/rust-etrle-table-z-b465.patch`](../patches/rust-etrle-table-z-b465.patch)
mit SHA-256
`4b8e4dcdc4c33e029550e5f38dda1b0296258936a3975dcf46c28cd3460e6c7d`
vor. Der World-Z-Nachtrag liegt als
[`patches/rust-etrle-world-z-b465.patch`](../patches/rust-etrle-world-z-b465.patch)
mit SHA-256
`a35411bc0f2c5d57b80f0bd6c28ecd927f66b0415c2046b42da0ca5be0220cd2`
vor. Der Translucent-Z-Nachtrag liegt als
[`patches/rust-etrle-translucent-z-b465.patch`](../patches/rust-etrle-translucent-z-b465.patch)
mit SHA-256
`f35cc9e196657ad630b221822c97401d37bda44132d2c254286a747556425316`
vor. Der Pixelate-Z-Nachtrag liegt als
[`patches/rust-etrle-pixelate-z-b465.patch`](../patches/rust-etrle-pixelate-z-b465.patch)
mit SHA-256
`9b32f8e52847d97da7090302508604b83d50782b8c20238071218b88ec82368b`
vor. Der Obscured-Z-Nachtrag liegt als
[`patches/rust-etrle-obscured-z-b465.patch`](../patches/rust-etrle-obscured-z-b465.patch)
mit SHA-256
`8f31113cbdfba68559974dc5a7cc3afdf89c2c9c6af22c1269bcf798a7a1e243`
vor. Der OutlineObscured-Z-Nachtrag liegt als
[`patches/rust-etrle-outline-obscured-z-b465.patch`](../patches/rust-etrle-outline-obscured-z-b465.patch)
mit SHA-256
`ad424bde66a00d0ce46b49ecc52f942d93a7bc04f151d5a72a1a8359548c2861`
vor. Der TransShadow-Nachtrag liegt als
[`patches/rust-etrle-transshadow-b465.patch`](../patches/rust-etrle-transshadow-b465.patch)
mit SHA-256
`075a57a6d8d9071114b972d96c3558786af42293a1724c09dc7b7e80d8bf7687`
vor. Der External-Alpha-Nachtrag liegt als
[`patches/rust-etrle-transshadow-alpha-b465.patch`](../patches/rust-etrle-transshadow-alpha-b465.patch)
mit SHA-256
`a025ccec4d1ccaa06ecced1c7b9ac7a7be31d71678fe5df02632448f65b5d35e`
vor. Der Nachtrag für World-Outline-Z und rohe OutlineShadow-Pfade liegt als
[`patches/rust-etrle-outline-z-shadow-b465.patch`](../patches/rust-etrle-outline-z-shadow-b465.patch)
mit SHA-256
`123cd30c12b3137cd95c69e9925f14f89cf83ba3fb95864172d0772d252b2603`
vor. Der Land-Gradient-Nachtrag liegt als
[`patches/rust-etrle-land-gradient-b465.patch`](../patches/rust-etrle-land-gradient-b465.patch)
mit SHA-256
`0ced838aeba1c0db9878ec29a45db0c04def600bc3b5993d0195995f40ec0f05`
vor. Der Tile-Z-Strip-Nachtrag liegt als
[`patches/rust-etrle-tile-z-b465.patch`](../patches/rust-etrle-tile-z-b465.patch)
mit SHA-256
`b1116fe75e4c223bc5e1c29bab4ef18263107ec7445250f648aad6414a4da4bc`
vor. Der STCI-Inflate-Nachtrag liegt als
[`patches/rust-stci-inflate-b465.patch`](../patches/rust-stci-inflate-b465.patch)
mit SHA-256
`7a21362c47f99a19dec37817bcc60f77f6cad65fa981f57f5adebc0f5357b248`
vor. Der Clock-Nachtrag liegt als
[`patches/rust-clock-b465.patch`](../patches/rust-clock-b465.patch) mit
SHA-256
`c52dedc931ac369e35f71a3ae726a1d048c54d771365fe3bcef717f9c4d16489`
vor. Der Gegnerfähigkeits-Nachtrag liegt als
[`patches/rust-capable-enemy-b465.patch`](../patches/rust-capable-enemy-b465.patch)
mit SHA-256
`a48092bd6386eaeafc6cb35751ebce0aa96d6ad02a060418e32f56777ca887a3`
vor. Der NCTH-Gegenkraft-Nachtrag liegt als
[`patches/rust-recoil-b465.patch`](../patches/rust-recoil-b465.patch) mit
SHA-256
`e2fa405d0dc3dbaef0f3b45c71c11d8c160739ac7c7d75ff9fbc9e1b503fca01`
vor. Der EDT-Textdekoder-Nachtrag liegt als
[`patches/rust-encrypted-text-b465.patch`](../patches/rust-encrypted-text-b465.patch)
mit SHA-256
`6cae4030084d4a125dd979bc54f730d239ac743b21cb19aeebf81f3de0f7a255`
vor. Der Gameplay-Timer-Nachtrag liegt als
[`patches/rust-game-timer-b465.patch`](../patches/rust-game-timer-b465.patch)
mit SHA-256
`f0669dec0d2e1b8c80d6c487e7879a788c2ac96684a211e772400d06bb83dee6`
vor. Die RGB565-Paletten liegen als
[`patches/rust-palette-b465.patch`](../patches/rust-palette-b465.patch)
mit SHA-256
`76ed95d398a7862a1ae7825f67da602ba5be00f9d864195e42f997fefe790907`
vor. Die gemeinsamen XML-Textübergänge liegen als
[`patches/rust-xml-text-b465.patch`](../patches/rust-xml-text-b465.patch)
mit SHA-256
`e61f4bb0e57192a851598df4216732c3e707aecb581fa1af077fe4b16e2dfc2b`
vor. Die Übergabe ganzer RGB565-Paletten liegt als
[`patches/rust-palette-batch-b465.patch`](../patches/rust-palette-batch-b465.patch)
mit SHA-256
`3b0ce60281d04790bc3820d434690e905c46bb567f343c2c3f56a31146afc56c`
vor. Sieben weitere UI-Textlader verwenden dieselben Übergänge über
[`patches/rust-xml-ui-b465.patch`](../patches/rust-xml-ui-b465.patch)
mit SHA-256
`97b9aeaf931a3c435b1bafbcb5dea2c5e173348646c87c0c62730247cb43efec`.
Für die UTF-8-Konvertierung folgt
[`patches/rust-native-text-b465.patch`](../patches/rust-native-text-b465.patch)
mit SHA-256
`e0aa5a1829845598426554732426bdf6046963641272ec52f4576553cd6f17d4`.
Die direkte Konvertierung der UTF-16LE-Spielstandfelder ergänzt
[`patches/rust-native-utf16-b465.patch`](../patches/rust-native-utf16-b465.patch)
mit SHA-256
`769b4ce724525b3e217cbc1ace1fce38d44d2872e000f3dac3636470256c4b57`.
Für Mineralien, Ladehinweise, Briefings und Versandziele folgt
[`patches/rust-xml-map-b465.patch`](../patches/rust-xml-map-b465.patch) mit SHA-256
`a4f48d246aaa9a13a5ac7a50b6a3096f1351b6d9f14198854a4e03ccc56bcf90`.
Für feste Namen in Profilen und Kartenplatzierungen folgt
[`patches/rust-fixed-names-b465.patch`](../patches/rust-fixed-names-b465.patch)
mit SHA-256
`d9b607c979b0fa6e1d7d00b1152c3227944526df6d2ab26cda4521008aa915b6`.
Für die Übersetzung der Formatzeichenketten folgt
[`patches/rust-native-format-b465.patch`](../patches/rust-native-format-b465.patch)
mit SHA-256
`61f7f9fbeba730abc577b38d7b4d3a7abd436664a82706f6d6e9e8639291a642`.
Für Absender- und Verlaufstabellen folgt
[`patches/rust-xml-table-b465.patch`](../patches/rust-xml-table-b465.patch)
mit SHA-256
`7f789564f887db3ec7e8728b6f72c9b1ed9059f2515fae72d716fcc0157c3b9b`.
Für die Schatten- und Intensitätstabellen folgt
[`patches/rust-rgb565-lighting-b465.patch`](../patches/rust-rgb565-lighting-b465.patch)
mit SHA-256
`9465c572ee4e56a5aa83db87f29327d14636921532685c130a6798be795f3891`.
Für die beiden MERC-Mailtabellen und Mineralien folgt
[`patches/rust-xml-pair-b465.patch`](../patches/rust-xml-pair-b465.patch)
mit SHA-256
`72fe9db7fc4b3110fd353949136e460e6d813bda467ea6b725b4bc2310ba26be`.
Für die verwalteten Grafikflächen folgt
[`patches/rust-surface-b465.patch`](../patches/rust-surface-b465.patch)
mit SHA-256
`385428f20f5a292dc68de3d6bd20e75a2a0d42b02a42740e65bb59e81f945239`.
Für die PCX- und TGA-Dateilader folgt
[`patches/rust-pcx-tga-b465.patch`](../patches/rust-pcx-tga-b465.patch)
mit SHA-256
`9c9449395c7ea0073eebadc8896adf08a4c30ccc959f9583173fb47ae368b7b7`.
Für vier XML-Datensatzlader folgt
[`patches/rust-xml-record-b465.patch`](../patches/rust-xml-record-b465.patch)
mit SHA-256
`59c45fda6c10d43bf69487da412ec5b67f87276e6890d13fbe05c89e4754f4bd`.
Zur Übernahme der Bilddaten in verwaltete Flächen folgt
[`patches/rust-surface-image-b465.patch`](../patches/rust-surface-image-b465.patch)
mit SHA-256
`1acc201ffd3a3977c0c4635609533ee79c30e323e702c67c690e130af2dc60db`.
Für die PNG- und JPC-Lader folgt
[`patches/rust-png-jpc-b465.patch`](../patches/rust-png-jpc-b465.patch)
mit SHA-256
`a724853e51afafc5e7f6a3eb60c0339939661e4e50a249b4e96bc1667ae22eec`.
Die INI-Leseregeln ergänzt
[`patches/rust-ini-b465.patch`](../patches/rust-ini-b465.patch)
mit SHA-256
`64801402e4cb6fb312f2b4ebb0f46caa6a230d4a82d3c6f70333dc9f4b8ccfcf`.
Die E-Mail- und Trupplisten ergänzt
[`patches/rust-xml-lists-b465.patch`](../patches/rust-xml-lists-b465.patch)
mit SHA-256
`473b576990a2a66ca509e8c014cf92dcdcc360294974f9fb515b28eaf3b1face`.
Die Briefing- und Versanddaten ergänzt
[`patches/rust-xml-map-records-b465.patch`](../patches/rust-xml-map-records-b465.patch)
mit SHA-256
`370c214a48776b66e9c0c90875395443ab8420298d2462984f406ceaebcc17fe`.
Die Hintergrund- und Scrollfunktionen ergänzt
[`patches/rust-scroll-b465.patch`](../patches/rust-scroll-b465.patch)
mit SHA-256
`37e618b76fa02a575198e2ae3aa036d31fd55e5e5d79eb8ab5829d4178e4982c`.
Die Bitmapschriften erweitert
[`patches/rust-font-b465.patch`](../patches/rust-font-b465.patch)
mit SHA-256
`740102b2fefd291d9559107a6e792542a641f1a0bed345609370144a11f0b670`.
Die Prüfung und Ausgabe von Bitmapglyphen ergänzt
[`patches/rust-font-glyph-b465.patch`](../patches/rust-font-glyph-b465.patch)
mit SHA-256
`f51ad7516eea072234a9d2981bf83d9b176eab5b56c1840522f3febd9cb1e1c6`.
Die Auswertung von Farbcodes und Hilfetexten ergänzt
[`patches/rust-font-text-b465.patch`](../patches/rust-font-text-b465.patch)
mit SHA-256
`7282c9b98e607c6a02acd554e484b81cf4f01a3d84c8e2b24393fc44bd31d249`.
Platzierung, Rahmen und Wiederherstellung der Hilfefenster ergänzt
[`patches/rust-help-panel-b465.patch`](../patches/rust-help-panel-b465.patch)
mit SHA-256
`8ca755f19002727ff6b0e84187549491d404dda82f431605010f85a3428c0119`.
Die Größenübergabe für temporäre Hilfeflächen ergänzt
[`patches/rust-help-glyphs-b465.patch`](../patches/rust-help-glyphs-b465.patch)
mit SHA-256
`c282b8f5eb3f546c2feab43c47f9ea20af3b18f980af1c5f869ac8b13a343a12`.
Die Bildgeometrie und die Koordinatenumrechnung ergänzt
[`patches/rust-viewport-b465.patch`](../patches/rust-viewport-b465.patch)
mit SHA-256
`f6ffe57caccfee032b86639ea4a24985c8efef0975c598723add11f12e9b6edc`.
Die Größenprüfung und die Planung geänderter Bildbereiche ergänzt
[`patches/rust-video-regions-b465.patch`](../patches/rust-video-regions-b465.patch)
mit SHA-256
`691a401d0a5300194a59532b982b885003a83fc9a5648c47200f8f930f4381b8`.
Die Ausgabe des Mauszeigers ergänzt
[`patches/rust-video-cursor-b465.patch`](../patches/rust-video-cursor-b465.patch)
mit SHA-256
`5f3142a6da28f0b4a9e3843648c977adbaa80279c802c194fa3e2a823db5c252`.
Die Tastenzuordnung und die Verarbeitung gedrückter Tasten ergänzt
[`patches/rust-input-keys-b465.patch`](../patches/rust-input-keys-b465.patch)
mit SHA-256
`0a717c279c47ca08154d49cffbb30b251dd33f940f0ab51973a57357246d0f81`.
Die Verarbeitung von Maustasten, Mausrad und Fokusverlust ergänzt
[`patches/rust-input-mouse-b465.patch`](../patches/rust-input-mouse-b465.patch)
mit SHA-256
`b09b8d7493b49ebf58061793d4a7fabea9c9857cc0fd4b1ecae1b04e09d4d4e1`.
Die Weiterleitung an Mausregionen ergänzt
[`patches/rust-input-pointer-b465.patch`](../patches/rust-input-pointer-b465.patch)
mit SHA-256
`235241992c1cef0b2d32d8a2dc98c5575657d7903ab01a245e807ca50dbd5d84`.
Die Ereigniswarteschlange und die Positionsprüfung ergänzt
[`patches/rust-input-queue-b465.patch`](../patches/rust-input-queue-b465.patch)
mit SHA-256
`fc5d5c7fb0d4b67f8de0b91560b015bf41a67c5af80b4f9f67be5fa2abbee59e`.
Die Zustandsübergänge der Schaltflächen ergänzt
[`patches/rust-input-buttons-b465.patch`](../patches/rust-input-buttons-b465.patch)
mit SHA-256
`5299ad15fa897966e31c3b736494706f8926b81c4cfdd2057a6c52d3f49f9445`.
Die Bildauswahl und Positionierung von Schaltflächen ergänzt
[`patches/rust-input-button-layout-b465.patch`](../patches/rust-input-button-layout-b465.patch)
mit SHA-256
`110f80d670504073408faeace616927a8455b728e9eae678cc7b1016bb976ab2`.
Den Stereomischer ergänzt
[`patches/rust-audio-mix-b465.patch`](../patches/rust-audio-mix-b465.patch)
mit SHA-256
`fa8737fff275fc997c2edbeeb4789c7106fe88ac1146c2ca9b2098438bcf9c3b`.
Die Audiokanäle ergänzt
[`patches/rust-audio-channels-b465.patch`](../patches/rust-audio-channels-b465.patch)
mit SHA-256
`bd0776c5293f7a0a997e1aa420f8a8cc7306212d0bc57cd40ae6bad0aa70fbc9`.
Das Nachfüllen der Audiopuffer ergänzt
[`patches/rust-audio-refill-b465.patch`](../patches/rust-audio-refill-b465.patch)
mit SHA-256
`3504be4637404879daacf39960230e672511237f4ab2d059e131ea6433eb861c`.
Die Zeitsteuerung von Geräuschen ergänzt
[`patches/rust-audio-schedule-b465.patch`](../patches/rust-audio-schedule-b465.patch)
mit SHA-256
`317b5db4256a0d1ee34fff415e865dcc2ef8a530fac2e86e89d7789c08e3564c`.
Die Klänge der Schaltflächen ergänzt
[`patches/rust-audio-buttons-b465.patch`](../patches/rust-audio-buttons-b465.patch)
mit SHA-256
`f20d4ecbf66add6393ac7c612941705226f20085650422ce037b3f513a8a50a1`.
Die Dateioperationen ergänzt
[`patches/rust-fileman-b465.patch`](../patches/rust-fileman-b465.patch)
mit SHA-256
`324aa71df1a662c78d8add74ccb17e506a84aad7b78b7a2ed25caff87ea05e25`.
Die Tabelle offener Dateien ergänzt
[`patches/rust-fileman-registry-b465.patch`](../patches/rust-fileman-registry-b465.patch)
mit SHA-256
`a464402d2b6177f55f1b593dfba695d18d33bcae9f1fd85c8b690363c031d746`.
Dateinamen und Metadaten ergänzt
[`patches/rust-fileman-paths-b465.patch`](../patches/rust-fileman-paths-b465.patch)
mit SHA-256
`8f14e7e839a2bf95aebb403dbb099b8bdab31da227fab3f1f2308a4d315ee64c`.
Speicherplätze und Spielstandköpfe ergänzt
[`patches/rust-save-header-b465.patch`](../patches/rust-save-header-b465.patch)
mit SHA-256
`561d7aaf465ea81156a567cc38267d23fd08cc47f286e180be58236d6c31e47b`.
Ladepuffer und Feldausrichtung ergänzt
[`patches/rust-save-buffer-b465.patch`](../patches/rust-save-buffer-b465.patch)
mit SHA-256
`fa1246d5f4d7942f4eb0c2f1a741268e9ae9c4e3ff1299c59907503bfc06819e`.
Den Leser für gespeicherte E-Mails ergänzt
[`patches/rust-save-mail-b465.patch`](../patches/rust-save-mail-b465.patch)
mit SHA-256
`bb8a88403cf76ce0ba2ad89a2bab77473fc95c45f4feda21199673db2b5d3cfa`.
Die gespeicherten Kartenmeldungen und die Navigation ergänzt
[`patches/rust-save-messages-b465.patch`](../patches/rust-save-messages-b465.patch)
mit SHA-256
`f6fccbaf8dc6e6b02ac967fbb72fac0bdc87c8dfd47195c3cd8b170d1838dd1d`.
Die strategische Zeitplanung ergänzt
[`patches/rust-event-time-b465.patch`](../patches/rust-event-time-b465.patch)
mit SHA-256
`9a76717f631b0272cf98604d94feaabfcc8db5314c2760c35255a6ab7a966227`.
Die Weltuhr mit Kalenderfeldern und Zeitstufen ergänzt
[`patches/rust-world-clock-b465.patch`](../patches/rust-world-clock-b465.patch)
mit SHA-256
`8a8887a2fc79d93b6e68db7ec048a4de49970dfe19069d5c8375ff024cbe598c`.
Die Taktsteuerung der Weltuhr ergänzt
[`patches/rust-world-tick-b465.patch`](../patches/rust-world-tick-b465.patch)
mit SHA-256
`7466df33b12211d054b8b317544c8799e24ca4064d30202ed633e3a7c62520a2`.
Das 62-Byte-Uhrformat ergänzt
[`patches/rust-clock-wire-b465.patch`](../patches/rust-clock-wire-b465.patch)
mit SHA-256
`cc719b6208f5d0752565b65ea27b15238bfe7a99fa94b7b372e5adb5246c318f`.
Die Steuerung von Pause und Zeitstufen ergänzt
[`patches/rust-clock-control-b465.patch`](../patches/rust-clock-control-b465.patch)
mit SHA-256
`b60b15058545a4ac5f2ba1066c375e1482b30bf0470ffbe6c3a260d5c36041be`.
Die Laptop-Datensätze ergänzt
[`patches/rust-laptop-records-b465.patch`](../patches/rust-laptop-records-b465.patch)
mit SHA-256
`f611b4d8a805ec325c193743ac5cd3780c1b0d79789cd3c9230b72ad5c6d4bc2`.
Die Seitenberechnung für beide Bücher ergänzt
[`patches/rust-laptop-pages-b465.patch`](../patches/rust-laptop-pages-b465.patch)
mit SHA-256
`05bd73b489953fb66918cb58274f586d45c34e0614d83a8ae98277e7cb238dd6`.
Die Tagessummen der Finanzübersicht ergänzt
[`patches/rust-laptop-finance-b465.patch`](../patches/rust-laptop-finance-b465.patch)
mit SHA-256
`2a5cfe50b831819950000ca83a533dd2d41c63084220ed019fda877bb78b4036`.
Das Dokumentenarchiv ergänzt
[`patches/rust-laptop-files-b465.patch`](../patches/rust-laptop-files-b465.patch)
mit SHA-256
`6e510ddfbeee0656a54c9fa5e0705929ff4c6d57941d9a2a1cd4897c87b71024`.
Die Lesezeichen und Programmwechsel im Laptop ergänzt
[`patches/rust-laptop-state-b465.patch`](../patches/rust-laptop-state-b465.patch)
mit SHA-256
`8da226becf22d38c339e5202306da84bd99b675f2cb998f11aa79543859082ec`.
Die Browsersteuerung im Laptop ergänzt
[`patches/rust-laptop-web-b465.patch`](../patches/rust-laptop-web-b465.patch)
mit SHA-256
`3aae544854c602599e48bd34d2ee5f86c825fb109bccb51d905830a5e6936708`.
Titelleiste, Laufwerksleuchte und Ausschaltzeit ergänzt
[`patches/rust-laptop-device-b465.patch`](../patches/rust-laptop-device-b465.patch)
mit SHA-256
`29fff84a2b5eaec467977893ec81dda881ac1befe4cb20c676ffade100940032`.
Die Auswahl und Reihenfolge der A.I.M.-Liste ergänzt
[`patches/rust-laptop-roster-b465.patch`](../patches/rust-laptop-roster-b465.patch)
mit SHA-256
`86547e0201017ca4d7079fa523537d52599fb71cf3ef7acfeb9c51c254f0a624`.
Die Tasten und Porträtseiten von A.I.M. ergänzt
[`patches/rust-laptop-navigation-b465.patch`](../patches/rust-laptop-navigation-b465.patch)
mit SHA-256
`04fecd28d67a14b4a3c6bc02b047bfd64281004727c6836c76b58be8d57083d5`.
Die Dossiersteuerung und Farbstufen ergänzt
[`patches/rust-laptop-member-b465.patch`](../patches/rust-laptop-member-b465.patch)
mit SHA-256
`1520f46edc08fea0a145caf1b5cfc14e61c003f07172a4a2f9e601e7ffed383f`.
Die Titelleiste und die Zeitsteuerung im Kontaktfenster ergänzt
[`patches/rust-laptop-conference-b465.patch`](../patches/rust-laptop-conference-b465.patch)
mit SHA-256
`042f3cace2ee293293487e1d75314f25a2c6564d002420723ddc42fcfe83b2e6`.
Die Bildstörungen im Kontaktfenster ergänzt
[`patches/rust-laptop-noise-b465.patch`](../patches/rust-laptop-noise-b465.patch)
mit SHA-256
`a60e2ea75fbddc1d715c16e19f0d7f809ca69ff56a363755f74a8514b4f87e1f`.
Verfügbarkeit und Gesprächsverlauf im Dossier ergänzt
[`patches/rust-laptop-availability-b465.patch`](../patches/rust-laptop-availability-b465.patch)
mit SHA-256
`326583fcd784f58b9d22ecdc4a10f1f323ee035f92cc7ce7a3af1b05d39ea113`.
Die Entscheidung im A.I.M.-Vertragsgespräch ergänzt
[`patches/rust-laptop-consent-b465.patch`](../patches/rust-laptop-consent-b465.patch)
mit SHA-256
`11db73c6324a8fa147672913a8c5e2022590c8148c57fbb2464288203228d56a`.
Die Preisberechnung und Auswahl im Vertragsfenster ergänzt
[`patches/rust-laptop-terms-b465.patch`](../patches/rust-laptop-terms-b465.patch)
mit SHA-256
`efb039e4bc2df258d6fc9fc95b80afdd36d870873a2ae79707ca1e76072f0ee4`.
Ankunft und Buchungsregeln bei der Einstellung ergänzt
[`patches/rust-laptop-hiring-b465.patch`](../patches/rust-laptop-hiring-b465.patch)
mit SHA-256
`941d375447cd43891b8e38f145e70725ee704335a11c4967ce464cb69ca735ac`.
Buchungsregeln, Kampagnenkategorien und Salden ergänzt
[`patches/rust-save-posting-b465.patch`](../patches/rust-save-posting-b465.patch)
mit SHA-256
`b94d0a6e994f24754ae619214f7a947f657006977a3e73787be64d7ef181ef86`.
Vertragsfristen und Vorwarnung ergänzt
[`patches/rust-laptop-due-b465.patch`](../patches/rust-laptop-due-b465.patch)
mit SHA-256
`7938fe8c151f245aecc79d9e35683227ffbb9ce216767a009728124afdf4f079`.
Ereignisfolge, Zeitfortschritt und vorgemerkte Löschungen ergänzt
[`patches/rust-event-route-b465.patch`](../patches/rust-event-route-b465.patch)
mit SHA-256
`bd2a36b22420f218f00e814965368c9cf88f1e66a6668077d5639f33e0e62f49`.
Uhrfortschritt und Berechnung des nächsten Morgens ergänzt
[`patches/rust-clock-advance-b465.patch`](../patches/rust-clock-advance-b465.patch)
mit SHA-256
`d9ea8b3250db877a3bacd6db8e25b6364c0cf6ccc4d188b33fe68f5ea1503e3c`.
INI-Profilwahl und Fehlerfortsetzung ergänzt
[`patches/rust-ini-layers-b465.patch`](../patches/rust-ini-layers-b465.patch)
mit SHA-256
`715c5f6b96c4fdd3a37ad39bfec94577b19a3d5a49f6b4638210667beaca5e64`.
Umwandlung der INI-Zahlenlisten ergänzt
[`patches/rust-ini-numbers-b465.patch`](../patches/rust-ini-numbers-b465.patch)
mit SHA-256
`62c70d1bcf75ddbb215d0ca2f249f593fb347a0e9c790431ad41fb1b16148b1e`.
Ankunft und Bindungsfrist ergänzt
[`patches/rust-laptop-employment-b465.patch`](../patches/rust-laptop-employment-b465.patch)
mit SHA-256
`b243ae4712b61ca9f3614b93e2635ce6c131a5cbbb19d7f63065ba70415d291c`.
Format der strategischen Ereignisse ergänzt
[`patches/rust-event-record-b465.patch`](../patches/rust-event-record-b465.patch)
mit SHA-256
`d3d68b187ed94fde026c3abb385bc752f3b22e63a960f4839315c2a0ccdd82cd`.
Uhrregion und Spielerpause ergänzt
[`patches/rust-clock-overlay-b465.patch`](../patches/rust-clock-overlay-b465.patch)
mit SHA-256
`f26e16d4eb82d090d7c8bb4e06f50045703c60b6033ee87eb6ecdecb11bb3c64`.
Zeitbeschleunigung und Kartenbefehle ergänzt
[`patches/rust-clock-compression-b465.patch`](../patches/rust-clock-compression-b465.patch)
mit SHA-256
`e7f3b984d65c3cfd1fbe3cca6b23be41c66131568054474aaf35f63e8e30963f`.
Die Ausschlüsse und Folgeschritte der strategischen Kartenfilter ergänzt
[`patches/rust-map-filters-b465.patch`](../patches/rust-map-filters-b465.patch)
mit SHA-256
`a5edae025ccc61bf04546ffbd138a82fc9d02303044665a1ad14235ef2e3e3a4`.
Die Kartenansichten und ihre Schaltflächen ergänzt
[`patches/rust-map-display-b465.patch`](../patches/rust-map-display-b465.patch)
mit SHA-256
`9c5353117eafad46e6b773d1b9d117cb4b57e32c5e9d083bb6ba5da7803ccbb5`.
Kartenlayout und Sektorkoordinaten ergänzt
[`patches/rust-map-geometry-b465.patch`](../patches/rust-map-geometry-b465.patch)
mit SHA-256
`ddb37f19c04fc280476eb1a4e7fa51f781b7acd311551da987c0687a17c4cf15`.
Die Sortierung der Teamliste ergänzt
[`patches/rust-map-roster-b465.patch`](../patches/rust-map-roster-b465.patch)
mit SHA-256
`bf4feabc598a8ad30e5a62d7b4b24dd2e0bd01ceb392873583241b1bc60b57b3`.
Auswahl und Navigation der Teamliste ergänzt
[`patches/rust-map-selection-b465.patch`](../patches/rust-map-selection-b465.patch)
mit SHA-256
`43d9626a9f567f9b0d77f9ffa340101bb460168d7169e7bb978a45cbcc74f0be`.
Gruppenwahl und Sichtfenster der Teamliste ergänzt
[`patches/rust-map-panel-b465.patch`](../patches/rust-map-panel-b465.patch)
mit SHA-256
`f138bf850bff4bde1d28274d39f98b10881230d1ef0f61db0c82b3f301a1e20c`.
Zeilenhervorhebung und Auswahlpfeile der Karte ergänzt
[`patches/rust-map-highlight-b465.patch`](../patches/rust-map-highlight-b465.patch)
mit SHA-256
`b32fbf98afb9b6f238cad912f67247f8dc992c71a7e1d70f9a9e60d7c8af891e`.
Meldungsleiste und Schieberegler der Karte ergänzt
[`patches/rust-map-messages-b465.patch`](../patches/rust-map-messages-b465.patch)
mit SHA-256
`bcd99fd33404be781e440840c9c55f1b4ccf6708980da5f16e271ffccd954500`.
Zeitsteuerung der Karte ergänzt
[`patches/rust-map-time-b465.patch`](../patches/rust-map-time-b465.patch)
mit SHA-256
`9b79431ca070a51f7779da424399275a8ef8837ec307118f8295a24f70123a8b`.
Kennungen strategischer Gruppen ergänzt
[`patches/rust-save-groups-b465.patch`](../patches/rust-save-groups-b465.patch)
mit SHA-256
`507d5218c886f30e73fe5b2d3f28e285f88a8be4197ffef20ec10d414b2438de`.
Format strategischer Gruppen ergänzt
[`patches/rust-save-movement-b465.patch`](../patches/rust-save-movement-b465.patch)
mit SHA-256
`a56ffccad379bf542c4a2ab870bd7e063f548c8855f4d9409d2f55b4e75ee2c0`.
Truppzeilen und Platzreihenfolge ergänzt
[`patches/rust-save-squads-b465.patch`](../patches/rust-save-squads-b465.patch)
mit SHA-256
`348fb43837ec48046774385c3cb8083ecf427d69b8fa6ef3ea92ca383720b4b3`.
Truppabfragen und Sektorzuordnung ergänzt
[`patches/rust-save-roster-b465.patch`](../patches/rust-save-roster-b465.patch)
mit SHA-256
`232557aabad378e0d7ef3e43452407cea0e16cb88b7f6b54e0ccf01110fbb1cd`.
Gespeicherte Fahrzeuge und Sitzplätze ergänzt
[`patches/rust-save-vehicle-b465.patch`](../patches/rust-save-vehicle-b465.patch)
mit SHA-256
`a814a5ae94cfbc23755ae2a3afa6433fc4aa1937e8cff8c7c7d37bf8eb473b43`.
Patrouillenwege ergänzt
[`patches/rust-save-patrol-b465.patch`](../patches/rust-save-patrol-b465.patch)
mit SHA-256
`76ac04d04a43bf7a90f5b5b5dd8e0e2e291688f3a7c00c760e79ad3d12fdfdab`.
Tagespläne ergänzt
[`patches/rust-save-schedule-b465.patch`](../patches/rust-save-schedule-b465.patch)
mit SHA-256
`6e06479c425b44564af6ebfe10c8bb60db306b852ed23b8e581703e3765e44a2`.
Sektormarkierungen ergänzt
[`patches/rust-save-sector-b465.patch`](../patches/rust-save-sector-b465.patch)
mit SHA-256
`d1c04bd90e8f0de668bc074a53754ac4301c1a1ac2e32442568aa2dbb8e47c04`.
Ansehen und Aktivität ergänzt
[`patches/rust-events-standing-b465.patch`](../patches/rust-events-standing-b465.patch)
mit SHA-256
`f3ac40ea5cddbc598f1afdd6a95c460de5756e28542e9726fbad24d0dff5f0c5`.
Tägliche Fortschrittsmeldungen ergänzt
[`patches/rust-events-notice-b465.patch`](../patches/rust-events-notice-b465.patch)
mit SHA-256
`e7505c801362f292d85a1f8bf3100ffed422d379a7da18350893cb0322a9ce8e`.
Postfachseiten ergänzt
[`patches/rust-laptop-inbox-b465.patch`](../patches/rust-laptop-inbox-b465.patch)
mit SHA-256
`9509db79ede6c0c7a9a3119da1a84a15dec37d3b9f49923115faba7cd809e560`.
Postfachsortierung und Lesestatus ergänzt
[`patches/rust-laptop-mail-b465.patch`](../patches/rust-laptop-mail-b465.patch)
mit SHA-256
`17e1b008580b7d5493e6960d3845e1d98f07dcfceaeec7319b7e8efccc6cae3c`.
Speicher und Seitenaufteilung der geöffneten Nachricht ergänzt
[`patches/rust-laptop-letter-b465.patch`](../patches/rust-laptop-letter-b465.patch)
mit SHA-256
`fb83ebb2b3dd4e7d9d4fa99187574f2930674fbb2968d21d98ddce699a5759e9`.
Dokumentennavigation ergänzt
[`patches/rust-laptop-reader-b465.patch`](../patches/rust-laptop-reader-b465.patch)
mit SHA-256
`dd7cf1113de413aac51a4891dbc75ffb3ce74329d702533a8f5149a3158fb8dd`.
Seitenumbruch ergänzt
[`patches/rust-laptop-paper-b465.patch`](../patches/rust-laptop-paper-b465.patch)
mit SHA-256
`112c25d6536ef69e11850a4721f5e0d07a4e399a9102751cdbb7886408a09964`.
Dokumentenspeicher ergänzt
[`patches/rust-laptop-document-b465.patch`](../patches/rust-laptop-document-b465.patch)
mit SHA-256
`a1f53ce68d3e69befc8b983c4d9341c0961b4a71cb74bc6dded8434827f18c74`.
XML-Auswahl zusätzlicher Dokumente ergänzt
[`patches/rust-laptop-catalog-b465.patch`](../patches/rust-laptop-catalog-b465.patch)
mit SHA-256
`62745a7fbed31393961c3728c90478577ef4ba62e0bb622ff8c2b5991ce22304`.
Dokumentenliste ergänzt
[`patches/rust-laptop-archive-b465.patch`](../patches/rust-laptop-archive-b465.patch)
mit SHA-256
`68e6b966dfcab4f7f230890d08a4624de61c6817364f2e234f441075c86a2787`.
Katalogspeicher für Zusatzdokumente ergänzt
[`patches/rust-laptop-shelf-b465.patch`](../patches/rust-laptop-shelf-b465.patch)
mit SHA-256
`91a6c1370e6df0132d101e2fe35241fbd2fb0f0a7152ebb2b4cd853a33063b1f`.
Nachrichtenköpfe und Listenoperationen ergänzt
[`patches/rust-laptop-post-b465.patch`](../patches/rust-laptop-post-b465.patch)
mit SHA-256
`6cd958f7821ebceadb1b8bd89407fd71ec8d6afa52f3dedf6b8debb21683ea32`.
Postfachbedienung ergänzt
[`patches/rust-laptop-controls-b465.patch`](../patches/rust-laptop-controls-b465.patch)
mit SHA-256
`6cd7b243520f4af964fcf3104f67d0dd26541e708ae8ccf95cbbd858af170e7c`.
Anzeige der Postfachzeilen ergänzt
[`patches/rust-laptop-envelope-b465.patch`](../patches/rust-laptop-envelope-b465.patch)
mit SHA-256
`b0c18d36862a57049fc44d2505dc741b15f860ed4806093dcf41b829305d7917`.
Nachrichtenseiten ergänzt
[`patches/rust-laptop-folio-b465.patch`](../patches/rust-laptop-folio-b465.patch)
mit SHA-256
`034951ea3247602e5efd46727420f1b3287397280d23233e7082a8068142d5ae`.
Textquellen ergänzt
[`patches/rust-laptop-origin-b465.patch`](../patches/rust-laptop-origin-b465.patch)
mit SHA-256
`a909331958e5e324b75488c98a564ccd885f72d95e6f920c22b2cfd8a52b26a8`.
Textumbruch ergänzt
[`patches/rust-laptop-wrap-b465.patch`](../patches/rust-laptop-wrap-b465.patch)
mit SHA-256
`6e6f928e95105a6348691e0024272a2950f3952ace134dfee89c2c0812fda623`.
Textkürzung ergänzt
[`patches/rust-laptop-trim-b465.patch`](../patches/rust-laptop-trim-b465.patch)
mit SHA-256
`890b4ed4b17c6eab2ac632a49c6ca488e1041c299410e012aa4ad22773c976e3`.
Zeilenlisten ergänzt
[`patches/rust-laptop-flow-b465.patch`](../patches/rust-laptop-flow-b465.patch)
mit SHA-256
`896d3fa37041a799febf473307051e074b33caa627d15976cba5be168620d017`.
Textdarstellung ergänzt
[`patches/rust-laptop-paint-b465.patch`](../patches/rust-laptop-paint-b465.patch)
mit SHA-256
`26bc288a778669b6089909e300c8d20ac101828d059f8a9f83812753c17665ac`.
Meldungswege ergänzt
[`patches/rust-save-route-b465.patch`](../patches/rust-save-route-b465.patch)
mit SHA-256
`c48af91294f65ae4882e18cc54768ee8dd173177295ff8b2f3ee2e7f3e63a215`.
Die taktische Meldungsanzeige ergänzt
[`patches/rust-save-scroll-b465.patch`](../patches/rust-save-scroll-b465.patch)
mit SHA-256
`f3897a77ceae65fc962dc7670654e4ec768af87c1fd9a86dc06eec3142597412`.
Die Kartenanzeige ergänzt
[`patches/rust-save-display-b465.patch`](../patches/rust-save-display-b465.patch)
mit SHA-256
`4708c2db71a6ae21343f7e85e728fb859b29ffadfd4df9d6c49a490551b54edf`.
Die Dateiübertragung ergänzt
[`patches/rust-file-io-b465.patch`](../patches/rust-file-io-b465.patch)
mit SHA-256
`e3b253533358f5ce4c483afb3a1c35ff63d93869b680c1369f69805c8a740b98`.
Die Vergabe der Dateikennungen ergänzt
[`patches/rust-file-open-b465.patch`](../patches/rust-file-open-b465.patch)
mit SHA-256
`a1a03c4895154bbc2aa81f7d68239480b4957385dfa1e0764f4fd4d3a90fe98a`.
Die fünf Dateiabfragen ergänzt
[`patches/rust-file-query-b465.patch`](../patches/rust-file-query-b465.patch)
mit SHA-256
`dabeef055bcaacf51140978395240abef8d680812e71a89324bfa27dde3b712d`.
Die Dateisuche ergänzt
[`patches/rust-file-search-b465.patch`](../patches/rust-file-search-b465.patch)
mit SHA-256
`e04cd86e9afc25242f79ec52533238f6b63f3dd547153839d9f23df29f3eb93a`.
Die Eingabewarteschlange ergänzt
[`patches/rust-input-ring-b465.patch`](../patches/rust-input-ring-b465.patch)
mit SHA-256
`298bb72b6666432a509c2f3ff5f15e18ee1203e6aab7f08e7d4888687f52b070`.
Den Tastaturzustand übernimmt
[`patches/rust-input-keyboard-b465.patch`](../patches/rust-input-keyboard-b465.patch)
mit SHA-256
`a6585cde5888508a3786a6a65bb554d69292bac259d9c0cba55ddb58f3b371ae`.
Den Fensterfokus und die Freigabe ergänzt
[`patches/rust-input-focus-b465.patch`](../patches/rust-input-focus-b465.patch)
mit SHA-256
`97058bf066050fad8c1bf3e0bf3497599d86e7712e0edf00dae48f5147f05d88`.
Die freigegebene Initialisierung der Kartenmeldungen ergänzt
[`patches/map-message-initialization-b465.patch`](../patches/map-message-initialization-b465.patch)
mit SHA-256
`42c328b0bac1885c53ee3f45eca3743732748e5389e7847afd6fa5ca413cf75f`.
Den Rust-Schreiber für die Meldungsblöcke ergänzt
[`patches/rust-map-message-encode-b465.patch`](../patches/rust-map-message-encode-b465.patch)
mit SHA-256
`be474427e690abac6e3487e3d4f144624c74cf9aa824d7cd79647b6d5a444c42`.
Die Mausbegrenzung für skalierte Fenster ergänzt
[`patches/rust-input-barrier-b465.patch`](../patches/rust-input-barrier-b465.patch)
mit SHA-256
`0449a3283c4bc7249180a3f5b35f958c1ea2cce3b63cd11aec9bf513cfaee7ed`.
Die Klick- und Bewegungslogik der Mausregionen ergänzt
[`patches/rust-input-region-b465.patch`](../patches/rust-input-region-b465.patch)
mit SHA-256
`eb79b71fc9886f736b6aa5ac6381fe13b7ccd3f48b7f939138bd5ec183d83f5e`.
Die Zeitsteuerung der Hilfetexte ergänzt
[`patches/rust-input-help-b465.patch`](../patches/rust-input-help-b465.patch)
mit SHA-256
`ccfb313325f9bd0943a7bdebfda3d4df642291a9ac6a8d11f92ab114288ada37`.
Die Regionssuche und Cursorvererbung ergänzt
[`patches/rust-input-pick-b465.patch`](../patches/rust-input-pick-b465.patch)
mit SHA-256
`aaf7578a2ebce7abe3d0a19ff49aac2c1a21ce33df92c523608cae745668ad86`.
Die Vergabe von Regionskennungen und sechs Änderungen an Mausregionen ergänzt
[`patches/rust-input-registry-b465.patch`](../patches/rust-input-registry-b465.patch)
mit SHA-256
`b87d2119f6c07a8584fc1fbe8171bc6cf2a23577d53d5b2dfd6ea68705ade743`.
Die Platzierung, Sichtbarkeit und Neuzeichnung der Schaltflächen ergänzt
[`patches/rust-input-control-b465.patch`](../patches/rust-input-control-b465.patch)
mit SHA-256
`ae8bc5c9836d50dcb5c1afa2c798663305f202f1f2f752104625fbf48377d517`.
Die Rahmen, Hintergründe und Schattierungen von Schaltflächen ergänzt
[`patches/rust-input-decor-b465.patch`](../patches/rust-input-decor-b465.patch)
mit SHA-256
`7e79e5e46d7d2a5eedc241210044761a04415cd7e2623c3309b14844030f384f`.
Die Vergabe, gemeinsame Nutzung und Freigabe von Schaltflächenbildern ergänzt
[`patches/rust-input-pictures-b465.patch`](../patches/rust-input-pictures-b465.patch)
mit SHA-256
`b57c0a4349a8e49f8a845e66cc6a8cbd04e5cfc43542000e1745a784d4b6ed37`.
Die Vergabe von Schaltflächenplätzen und die aufgeschobene Freigabe ergänzt
[`patches/rust-input-sweep-b465.patch`](../patches/rust-input-sweep-b465.patch)
mit SHA-256
`8f09dc823e34108410491c4c336e5f803332346be787968aa50578a9794de0d0`.
Die Reihenfolge der Schaltflächenereignisse und das Lösen der Mausbindung ergänzt
[`patches/rust-input-flow-b465.patch`](../patches/rust-input-flow-b465.patch)
mit SHA-256
`7961bb528c44398d21373149b41fdf84deb189d9d316e6f38ce4b2226ca20f24`.
Schriftfarben und Zeilenumbruch der Schaltflächen ergänzt
[`patches/rust-input-caption-b465.patch`](../patches/rust-input-caption-b465.patch)
mit SHA-256
`9f492f6bbd2ddc238054a7d050c6d88e3c873bb3fc0403d032017cbc494845af`.
Die Steuerung der Zeichenreihenfolge und erzwungene Kontrollkästchen ergänzt
[`patches/rust-input-canvas-b465.patch`](../patches/rust-input-canvas-b465.patch)
mit SHA-256
`1b4a69e8b57542bf11625c89b2dbdf6df3d6ef1f977ff32ce44661da65252b5f`.
Die Erstellungsregeln und Texteigenschaften für Schaltflächen ergänzt
[`patches/rust-input-style-b465.patch`](../patches/rust-input-style-b465.patch)
mit SHA-256
`30c1118fc436a78465ec05b89699498db44b43383eaf54837e5b397e92e7d5da`.
Die Entscheidungen beim Laden und Freigeben von Rahmen und Symbolen ergänzt
[`patches/rust-input-parts-b465.patch`](../patches/rust-input-parts-b465.patch)
mit SHA-256
`95ff4dd9799b69adbf4813b886f252346d4ed0a1ed0ba8c6f9f5fc631d9392a8`.
Die Fensterprüfung und die Umrechnung von Mauskoordinaten ergänzt
[`patches/rust-input-coords-b465.patch`](../patches/rust-input-coords-b465.patch)
mit SHA-256
`d168a357f56a24139b2db44f60bd1eba2ce65094abd97c4c392435773dae0679`.
Die Steuerung der Mausbegrenzung einschließlich Rücknahme ergänzt
[`patches/rust-input-confine-b465.patch`](../patches/rust-input-confine-b465.patch)
mit SHA-256
`3feb0e69522dc6ace93e0992c395a7680f5a700c4a6da72e5bad2f3f01949c9c`.
Den Vergleich der Dateizugriffe und Parserfehler für 13 XML-Lader ergänzt
[`patches/rust-xml-load-tests-b465.patch`](../patches/rust-xml-load-tests-b465.patch)
mit SHA-256
`03a11701a0bfe3b97792e284d4e77c5d119e273b07ce58f2a8dab0aac1f33031`.
Die Übertragung der Bildbereiche in Rust ergänzt
[`patches/rust-video-transfer-b465.patch`](../patches/rust-video-transfer-b465.patch)
mit SHA-256
`5deb546b65b721035f0e11f49e82ec099524125a32a2b4e05d87e691f2c297a6`.
Den Ablauf des Bildaufbaus in Rust ergänzt
[`patches/rust-video-refresh-b465.patch`](../patches/rust-video-refresh-b465.patch)
mit SHA-256
`ab3e0a3cae081d8d16ca83f101a08d469311fe342e097cb76fabf1003b08bfb2`.
Die ganzzahligen Projektionen und die Richtungswahl beim Scrollen ergänzt
[`patches/rust-world-scroll-b465.patch`](../patches/rust-world-scroll-b465.patch)
mit SHA-256
`1f06d36e785b136f794e23c478c219677ae6bb64b593a5893de0bfafc9214d4e`.
Die Kamerasteuerung mit Wartezeiten und Beschleunigung ergänzt
[`patches/rust-scroll-world-flow-b465.patch`](../patches/rust-scroll-world-flow-b465.patch)
mit SHA-256
`26aeab97248049a14991b0a2b4164bc39deb74900643f066ea1a48e0585ec0fd`.
Die Berechnung der Sichtgrenzen und die Korrektur des Mittelpunkts ergänzt
[`patches/rust-camera-limits-b465.patch`](../patches/rust-camera-limits-b465.patch)
mit SHA-256
`de7c9c2ac91ea90e3d339749f2d7620639a8fbf57f971065ab9f01f7b6293f2e`.
Maus- und Kartenposition ergänzt
[`patches/rust-isometric-coordinates-b465.patch`](../patches/rust-isometric-coordinates-b465.patch)
mit SHA-256
`f4c5e025228f282ac383f0c9fa62d35e77b48922ff0b9c82a2a11e728915275e`.
Die Rastergrenzen, Abstände und Drehrichtungen ergänzt
[`patches/rust-grid-geometry-b465.patch`](../patches/rust-grid-geometry-b465.patch)
mit SHA-256
`35f49fc6a571a57e9893b2e8a4046a729b8df5200f8c41855c71a2730ee20df4`.
Die gemeinsame Größenprüfung und Freigabe der XML-Lader ergänzt
[`patches/xml-input-cleanup-b465.patch`](../patches/xml-input-cleanup-b465.patch)
mit SHA-256
`79daa1929aefe7eb46ddcdf1a567fe1b36d916fde19f940e0ec2f48dac9121df`.
Die Steuerung des XML-Ladeablaufs ergänzt
[`patches/rust-xml-load-b465.patch`](../patches/rust-xml-load-b465.patch)
mit SHA-256
`4a24ad4fb44abe16526438ebbf546b213c3e435747e9f6e9ee8d1a11dd733c76`.
Die Aufbereitung der Porträt- und Archivtabellen ergänzt
[`patches/rust-xml-post-b465.patch`](../patches/rust-xml-post-b465.patch)
mit SHA-256
`2ef56f09ca66310217d8646f4b475497c7f389164e66762fb730fd98e5cb8861`.
Die Sprachauswahl und die Zeilenzahl für die Kartenmeldungen ergänzt
[`patches/rust-xml-language-b465.patch`](../patches/rust-xml-language-b465.patch)
mit SHA-256
`6abf51cd0d14cc80b2cbdb9b7ad6d28740981cb026d998a8a4c65cb5eb43c6c3`.
Die Auflösungswahl, Skalierung und Spielschleifenbedingung ergänzt
[`patches/rust-viewport-layout-b465.patch`](../patches/rust-viewport-layout-b465.patch)
mit SHA-256
`5df220e3ef6fd48694a88de53a78002185897b2059cad6ccba0ee194377b5c4b`.
Die Entscheidung über Startoptionen und Anzeigeeinstellungen ergänzt
[`patches/rust-runtime-options-b465.patch`](../patches/rust-runtime-options-b465.patch)
mit SHA-256
`77b50006f4aa1f5e37ca984aa07bfb1cae7f816a2ca748f59adee997438a7100`.
Den Aufbau der VFS-Profile und die Prüfung virtueller Namen ergänzt
[`patches/rust-ini-mount-b465.patch`](../patches/rust-ini-mount-b465.patch)
mit SHA-256
`86372a5907cbb57a825cfd8c70852cdf669c99e9a426e209275bcbd809af7ee3`.
Die Reihenfolge beim Starten und Beenden der Plattformdienste ergänzt
[`patches/rust-platform-b465.patch`](../patches/rust-platform-b465.patch)
mit SHA-256
`cbde0678751a244d319e4c3cc74b21bcccad12f09ca1abf8b2e02de1f6efb5c4`.
Die Startentscheidungen, Spielschleife und Fehlerausstiege ergänzt
[`patches/rust-platform-main-b465.patch`](../patches/rust-platform-main-b465.patch)
mit SHA-256
`ace4e5cc4cafa588f5b3c4d27a568a7b991c16e4f649a2d3842834507be42bfb`.
Die Entscheidungen beim Bildschirmwechsel ergänzt
[`patches/rust-platform-screen-b465.patch`](../patches/rust-platform-screen-b465.patch)
mit SHA-256
`2715b3bbba4b5b4fc631ef8f06462a46678a94def3b29fe31f6cb26b55cb058d`.
Die Steuerung der Bildübergänge ergänzt
[`patches/rust-platform-fade-b465.patch`](../patches/rust-platform-fade-b465.patch)
mit SHA-256
`36f302864681b07cd2ec05fabf3cccc2e9c21045d3d768c5b843fcbfecdd3c2b`.
Die Auswahl der Ladebilder ergänzt
[`patches/rust-platform-loading-b465.patch`](../patches/rust-platform-loading-b465.patch)
mit SHA-256
`eeee3aafc5640fcc7d5e68535f52ff32f8b6d7c1225903f11237aec98b994a0e`.
Die Bildgeometrie und die Ausgabe ergänzt
[`patches/rust-platform-render-b465.patch`](../patches/rust-platform-render-b465.patch)
mit SHA-256
`3f41432d9c01fbfb98d51354589197465328ab5e317130ede0c64dd031ee1937`.
Die Berechnung der Fortschrittsbalken ergänzt
[`patches/rust-platform-progress-b465.patch`](../patches/rust-platform-progress-b465.patch)
mit SHA-256
`9d1c84c9f099c9f9a4c026fa4ee0c0c0b60e6a8f67f67ae5e5cbe8045d3145ce`.
Die Zeichensteuerung der Fortschrittsbalken ergänzt
[`patches/rust-platform-panel-b465.patch`](../patches/rust-platform-panel-b465.patch)
mit SHA-256
`f38f369047a981c1cc2c4eac8d9a99a7808c31695739c844e040e62227bb30c3`.
Die Steuerung des Hauptmenüs ergänzt
[`patches/rust-platform-menu-b465.patch`](../patches/rust-platform-menu-b465.patch)
mit SHA-256
`549d3e1d1d8b468bc8860cb69ba8c241d8f0ae405997cd1fe0eabad718a23ed3`.
Die Menüschaltflächen ergänzt
[`patches/rust-platform-widgets-b465.patch`](../patches/rust-platform-widgets-b465.patch)
mit SHA-256
`7f2e8d6504ff3dd08f516461dd9d74583a03e4a95738918fdb419ae7f05462ae`.
Die Startphasen und die Intro-Steuerung ergänzt
[`patches/rust-platform-intro-b465.patch`](../patches/rust-platform-intro-b465.patch)
mit SHA-256
`fc60bfad4b0650c73f9ba1bc8eff9ebe0074a1b7cdea75a33a5ae2629f31573a`.
Die beiden Startbildfolgen ergänzt
[`patches/rust-platform-splash-b465.patch`](../patches/rust-platform-splash-b465.patch)
mit SHA-256
`ba65480fbef174d23fd9c9cf73d8009c376579f9301c4a5bf76197df092893d7`.
Die Steuerung des Videoplayers ergänzt
[`patches/rust-platform-player-b465.patch`](../patches/rust-platform-player-b465.patch)
mit SHA-256
`d0cca80dea9c4b6ece5f9760bb8243a037d1a2c9112203a0aef761418d088d86`.
Den Ablauf der SMK-Tonspuren ergänzt
[`patches/rust-platform-smkaudio-b465.patch`](../patches/rust-platform-smkaudio-b465.patch)
mit SHA-256
`4aa69b5d64103b7fc2bfe4d32bd8037f0d69fb32a61471fbce4636367ae1f74d`.
Die Wiedergabesteuerung für SMK-Filme ergänzt
[`patches/rust-platform-smkplay-b465.patch`](../patches/rust-platform-smkplay-b465.patch)
mit SHA-256
`d076625cd28743467152661460d195151901447c163ccd9e108a5ed883361da5`.
Den Bildausschnitt und die Pixelausgabe für SMK-Filme ergänzt
[`patches/rust-surface-smkblit-b465.patch`](../patches/rust-surface-smkblit-b465.patch)
mit SHA-256
`8ff3b11fe59ede522afa8963cd9f843055360171b8d638b4de73e36cf4f8fb77`.
Den zweiten Videodienst ergänzt
[`patches/rust-platform-bink-b465.patch`](../patches/rust-platform-bink-b465.patch)
mit SHA-256
`dc71771b8952fec8ef61a1432bc2c760abdd241f5977de0ecdf2a02c4b4e5caa`.
Die RGB565-Bildausgabe des zweiten Videodienstes ergänzt
[`patches/rust-surface-binkblit-b465.patch`](../patches/rust-surface-binkblit-b465.patch)
mit SHA-256
`491e28c13fc24bba8bd9e544638a7b68fb348b268fff1f6537aa759319cb6f43`.
Die Dateipositionen beider Medienquellen ergänzt
[`patches/rust-audio-media-b465.patch`](../patches/rust-audio-media-b465.patch)
mit SHA-256
`453eded910d27b30ff4a1574a279e929ffe4194af5d3cdf443ba89988569d6b0`.
Die Entscheidungen des Videodecoders ergänzt
[`patches/rust-audio-movie-b465.patch`](../patches/rust-audio-movie-b465.patch)
mit SHA-256
`2d7db34928d3475e3db9ffdcceff169db4eee3d8f67684d3f9ab11908988929e`.
Die Entscheidungen des Audiodecoders ergänzt
[`patches/rust-audio-decode-b465.patch`](../patches/rust-audio-decode-b465.patch)
mit SHA-256
`82095832b2af60d3a013f6e16cfea8a3fc7edb81f685013df8ce3cea497077d8`.
Die Schlüssel und Aufnahmeentscheidungen des Audiocaches ergänzt
[`patches/rust-audio-cache-b465.patch`](../patches/rust-audio-cache-b465.patch)
mit SHA-256
`1276ab674f1ef8323da207f0dad06fa3d6f1b2a2bac85eed1f4e0bf6a409b650`.
Die Stimmensteuerung und die Historie beendeter Streams ergänzt
[`patches/rust-audio-voice-b465.patch`](../patches/rust-audio-voice-b465.patch)
mit SHA-256
`df393da43f316844c4082567f12e837e81a8499a9b2f1e522c01d8659d5dcf45`.
Die Entscheidungen der Musiksteuerung ergänzt
[`patches/rust-audio-music-b465.patch`](../patches/rust-audio-music-b465.patch)
mit SHA-256
`e70b7bdb7ae68c60486428093b7f05d5c5445c2f73b8ad7c8e7fbb58af6984c9`.
Die Titelsuche für Originalmusik und nummerierte Mod-Dateien ergänzt
[`patches/rust-audio-playlist-b465.patch`](../patches/rust-audio-playlist-b465.patch)
mit SHA-256
`9ec7ddc6b188bb08451f3f77e05940346fa43319fbb47b4d2747699427d145a3`.
Die Pegel und Richtungsberechnung ergänzt
[`patches/rust-audio-levels-b465.patch`](../patches/rust-audio-levels-b465.patch)
mit SHA-256
`ce2b72a45c10422a11dd3f7f434dc3c09bfbc6b316e6245204b40987ded2cd29`.
`212a93d` mit den 211 Patches bis einschließlich der Pegelberechnung
ergab 1.982 Ergebnisdateien mit der Baum-Prüfsumme
`e702d296d143ce569fe1a0c6364cab917ec868571779c4c3828fca317d818a21`.
Ein frischer Kontrolllauf dieses Stands war bytegleich mit dem für die
C++- und Rust-Vergleiche verwendeten Quellbaum.
Der lokale Audiostand W ergänzt die [räumlichen Tonquellen](ja2-audio-ffi/README.md#räumliche-tonquellen)
mit [Patch 212](../patches/rust-audio-position-b465.patch) und SHA-256
`065c14e7538d4272bc386b99dda288e90c0e6601bf337e5445b1370baa23f225`.
Die freigegebene [Tonregel für eine Meldungszeile](ja2-save-ffi/README.md#meldungsregel-a)
folgt als [Patch 213](../patches/rust-save-message-tone-b465.patch) mit SHA-256
`352a627848306457dbd703e80676eea608624e16a3c39cff3f2703e9ac590f3c`.
Die [Umgebungsklänge](ja2-audio-ffi/README.md#umgebungsklänge) verwenden
[Patch 214](../patches/rust-audio-ambient-b465.patch) mit SHA-256
`4118d48b415457d3e429f324a359ccae5248cc5ea311d137e050ef2d768d15f0`.
Der [Tagesplan für Licht und Temperatur](ja2-event-ffi/README.md#tageslicht-und-temperatur)
folgt als [Patch 215](../patches/rust-events-environment-b465.patch) mit SHA-256
`ca8ff9d202d8168ee17f585845092756a9d72a49d39fd81c1a17d50d1d8ffb1b`.
Die [Lichtgruppen und Wetterhelligkeit](ja2-event-ffi/README.md#lichtgruppen-und-wetterhelligkeit)
ergänzt [Patch 216](../patches/rust-events-lighting-b465.patch) mit SHA-256
`d3e83d0fda175ec1fb1f0a655149a02724fea857db85f86f0de4d905342f22d2`.
Die [lokale Wetterverteilung](ja2-event-ffi/README.md#lokale-wetterverteilung)
folgt als [Patch 217](../patches/rust-events-weather-b465.patch) mit SHA-256
`3c2ef87499d0298cd67e4efd6abd60c2ceeb5242947f985e5b07994a688fa7fe`.
Die [Tagesprognose](ja2-event-ffi/README.md#tagesprognose)
ergänzt [Patch 218](../patches/rust-events-forecast-b465.patch) mit SHA-256
`575559a0e13c7b51d5631086e18b43cf8f41f41a935bb1accfb6dcd1cd14e527`.
Das [Sektorwetter](ja2-event-ffi/README.md#sektorwetter) folgt als
[Patch 219](../patches/rust-events-atmosphere-b465.patch) mit SHA-256
`0cc8fd7dcb11069c9fd354cd22464bae7575af7f21a2cffd14cb79639f0414e5`.
Die [Gewitterfolge](ja2-event-ffi/README.md#gewitterfolge) ergänzt
[Patch 220](../patches/rust-events-lightning-b465.patch) mit SHA-256
`d7b8f3724cc3239ad2d94f776f0b7d1cbbed67df35070aafbd176930df642b31`.
Die [Lichtknoten](ja2-palette-ffi/README.md#lichtknoten) ergänzt
[Patch 221](../patches/rust-palette-tile-light-b465.patch) mit SHA-256
`332b188a52bdaceb58556506838c5b9973ea08115c9d85d8173910e474807aeb`.
Die Gruppe [Grundlicht und Helligkeitsabfrage](ja2-palette-ffi/README.md#grundlicht-und-helligkeitsabfrage)
ergänzt [Patch 222](../patches/rust-palette-base-light-b465.patch) mit SHA-256
`328a232064ae97a2e2aea8f50dba4e1b8862def04b19950f814e937924993ddc`.
Die [einzelnen Lichtquellen](ja2-palette-ffi/README.md#einzelne-lichtquellen)
folgen in [Patch 223](../patches/rust-palette-light-sprite-b465.patch) mit SHA-256
`5889e7dddc3ea91d234415e8fbfe95fd8b3bfbe51da33fed4766368707ee5f04`.
[Neuzeichnen und Türwechsel](ja2-palette-ffi/README.md#neuzeichnen-und-türwechsel)
folgen in [Patch 224](../patches/rust-palette-light-pass-b465.patch) mit SHA-256
`8d16bb8b28233f5fc2efe044e059a00a5905195b025cd8ba6131bdc1ee33b6ed`.
[Zeichnen und Entfernen der Lichtstrahlen](ja2-palette-ffi/README.md#lichtstrahlen)
folgen in [Patch 225](../patches/rust-palette-light-ray-b465.patch) mit SHA-256
`82824b66ccdb6437927b9369e7380ebdf8a75b2b1662b999b6d607bc193110bf`.
[Lichtvorlagen und ihre Rechtecke](ja2-palette-ffi/README.md#lichtvorlagen)
folgen in [Patch 226](../patches/rust-palette-light-template-b465.patch) mit SHA-256
`eec1ba194d8080ba32fc4d449723bdf1e6523602aaa65e2ff22deec68053e4be`.
[Die Anlage von Lichtquellen](ja2-palette-ffi/README.md#anlage-von-lichtquellen)
folgt in [Patch 227](../patches/rust-palette-light-creation-b465.patch) mit SHA-256
`72351644bb550121649dd337d8a84cc7446575b0c438c65510903de88a05843d`.
[Die Lichtwege](ja2-palette-ffi/README.md#lichtwege)
folgen in [Patch 228](../patches/rust-palette-light-path-b465.patch) mit SHA-256
`3881a01df7fa8b3d581411f1fedf1a20bf43adf871503a319003dd0dc63842a2`.
Für den jeweiligen
[Arbeitsstand](WEITERARBEIT.md#offene-punkte-und-nächste-schritte)
gelten die Dateizahl und Prüfsumme in [prepare-current-engine.py](prepare-current-engine.py).
Der Helfer veröffentlicht das Zielverzeichnis erst nach vollständigem
Erfolg. Das Ziel muss vorher fehlen.

Beim anschließenden Build muss der Rust-Workspace ausdrücklich auf diesen
Checkout zeigen, weil der erzeugte Enginebaum unter `.local-build/` liegt:

```sh
root=$PWD
deps=$HOME/workspace/ja2-build-deps
export CARGO_NET_OFFLINE=true
for variant in cpp rust; do
  case "$variant" in
    cpp)  etrle=OFF ;;
    rust) etrle=ON ;;
  esac
  build=$root/.local-build/current-etrle/$variant
  export CARGO_TARGET_DIR=$build/cargo
  cmake -S "$root/.local-build/current-engine/platform/linux" -B "$build" \
    -DCMAKE_BUILD_TYPE=Debug \
    -DCMAKE_C_COMPILER=clang-23 -DCMAKE_CXX_COMPILER=clang++-23 \
    -DP710_RUST_WORKSPACE="$root/rust" \
    -DP710_RUST_SLF=ON -DP710_RUST_STCI=ON -DP710_RUST_BLIT=ON \
    -DP710_RUST_ETRLE_BLIT="$etrle" -DP710_RUST_SURFACE=ON -DP710_RUST_SCROLL=ON -DP710_RUST_VIEWPORT=ON \
    -DP710_RUST_KIT=ON -DP710_RUST_AUDIO=ON -DP710_RUST_FILEMAN=ON \
    -DP710_RUST_PCX_TGA=ON -DP710_RUST_PNG=ON -DP710_RUST_INI=ON -DP710_RUST_INPUT=ON \
    -DP710_RUST_CLOCK=ON -DP710_RUST_CAPABLE_ENEMY=ON \
    -DP710_RUST_RECOIL=ON -DP710_RUST_ENCRYPTED_TEXT=ON \
    -DP710_RUST_GAME_TIMER=ON -DP710_RUST_PALETTE=ON \
    -DP710_RUST_XML_TEXT=ON -DP710_RUST_NATIVE_TEXT=ON -DP710_RUST_NATIVE_FORMAT=ON -DP710_RUST_FONT=ON \
    -DP710_STCI_DEFLATE_COMPARE=ON \
    -DP710_MULTIPLAYER=OFF -DP710_VFS=ON -DBFVFS_WITH_SLF=ON \
    -DSDL3_DIR="$deps/sdl3-x11-linked/prefix/lib/cmake/SDL3" \
    -DP710_FFMPEG_ROOT="$deps/ffmpeg-7.1.5-movies/prefix" \
    -DP710_LIBPNG_ROOT="$deps/libpng-1.6.59-portable/prefix" \
    -DP710_FREETYPE_ROOT="$deps/freetype-2.15.0-system-zlib/prefix"
  cmake --build "$build" --parallel 12 --target \
    p710_native_game p710_native_vfs_tests p710_native_rust_stci_tests \
    p710_native_stci_deflate_tests p710_native_rust_blit_tests \
    p710_native_image_tests p710_native_surface_resource_tests \
    p710_native_vobject_bridge_tests p710_native_effect_blitters_tests \
    p710_native_world_blitter_tests p710_native_shadow_blitters_tests \
    p710_native_tile_blitters_tests \
    p710_native_team_slot_consumer_tests \
    p710_native_kit_stack_tests p710_native_kit_matrix_tests \
    p710_native_melee_battle_end_tests p710_native_clock_tests \
    p710_native_game_timer_tests \
    p710_native_capable_enemy_tests p710_native_recoil_tests \
    p710_native_encrypted_text_tests p710_native_xml_text_tests p710_native_text_tests \
    p710_native_fixed_name_tests p710_native_profile101_tests p710_native_map_placement_tests \
    p710_native_format_parser_tests p710_native_format_tests p710_native_format_caller_tests \
    p710_native_font_layout_tests
  ctest --test-dir "$build" --output-on-failure --no-tests=error \
    -R '^text[.](native_format_parser_matrix|native_format_rust_dispatch|native_format_contracts|original_caller_capacities|original_font_layout)$'
  ctest --test-dir "$build" --output-on-failure --no-tests=error \
    -R '^(text[.](original_xml_transitions|original_xml_error_paths|original_xml_ui_transitions|original_xml_map_transitions|xml_rust_dispatch|xml_ui_rust_dispatch|xml_map_rust_dispatch|native_unicode_resources|native_unicode_rust_dispatch|original_fixed_names|fixed_names_rust_dispatch)|profiles[.]original_windows101_wire|maps[.]original_static_placement_wire)$'
  if [ "$etrle" = ON ]; then
    cmake --build "$build" --parallel 12 --target \
      p710_native_rust_etrle_dispatch_tests \
      p710_native_rust_world_dispatch_tests \
      p710_native_rust_effect_dispatch_tests \
      p710_native_rust_transshadow_dispatch_tests \
      p710_native_rust_tile_dispatch_tests p710_native_etrle_shade_table_tests
  fi
done
ctest --test-dir "$root/.local-build/current-etrle/cpp" --output-on-failure \
  -R '^(images[.]resource_and_pixels|rendering[.](original_vobject_bridges|original_effect_kernels|original_world_z_kernels))$'
ctest --test-dir "$root/.local-build/current-etrle/cpp" --output-on-failure \
  -R '^(text[.]legacy_encrypted_utf16|clock[.](sgp_monotonic|sgp_rust_dispatch|original_gameplay_core|gameplay_countdown_stress|gameplay_rust_dispatch)|vfs[.]production_provider|images[.]resource_and_pixels|rendering[.](original_vobject_bridges|original_effect_kernels|original_world_z_kernels)|combat[.](original_ncth_counter_force|original_ncth_counter_force_consumer))$'
ctest --test-dir "$root/.local-build/current-etrle/rust" --output-on-failure \
  -R '^(text[.](legacy_encrypted_utf16|encrypted_utf16_rust_dispatch)|clock[.](sgp_monotonic|sgp_rust_dispatch|original_gameplay_core|gameplay_countdown_stress|gameplay_rust_dispatch)|vfs[.]production_provider|stci[.](rust_dispatch|deflate_stream_parity)|images[.]resource_and_pixels|rendering[.](menu_surface_resources|rgb565_rust_dispatch|original_vobject_bridges|original_effect_kernels|original_world_z_kernels|original_shadow_kernels|original_tile_kernels|etrle_rust_dispatch|etrle_shadow_rust_dispatch|etrle_world_z_rust_dispatch|etrle_transshadow_rust_dispatch|etrle_tile_rust_dispatch|etrle_shade_table_input)|tactical[.]original_sector_exit_.*|inventory[.]original_kit_stack_.*|combat[.](capable_enemy_(matrix|rust_dispatch)|original_melee_battle_end_.*|original_ncth_counter_force|original_ncth_counter_force_consumer|ncth_counter_force_rust_dispatch))$'
```

Beide Varianten verwenden Rust für Kit-Verbrauch, Uhren, Gegnerfähigkeit,
NCTH, EDT, die XML-Tabellen und -Übergänge, die Formatgrammatik und die
Konvertierungen von UTF-8 und UTF-16LE. Sie unterscheiden sich nur beim
ETRLE-Schalter. Der
bytegenaue Kit-Vergleich benötigt deshalb weiterhin das
getrennte C++-/Rust-Buildpaar aus dem
[Kit-Nachweis](ja2-kit-ffi/README.md#paritätsnachweis).

Der jüngste Clock-Kandidat wurde zusätzlich in einem getrennten C++-/Rust-Paar
geprüft, das sich nur durch `P710_RUST_CLOCK` unterscheidet. Beide Varianten
bestanden zehn gemeinsame Zeitinvarianten mit bytegleicher normierter Ausgabe.
Der Rust-Build bestand vier Sentinel-Dispatchprüfungen und den vorhandenen
synthetischen Filmtest über den echten Aufruf `BinkPollFlics()` → `GetClock()`.
Der isolierte Clang-23-Lauf instrumentierte den C++-Adapter und den ABI-Test
mit ASan und UBSan; LeakSanitizer lief ebenfalls. Die 2/2 Clock-CTests
bestanden. Die Rust-Interna decken die Rust-Unit-Tests ab. Beide vollständigen
Spielziele linkten und beantworteten `--help`. Einzelheiten und Befehle stehen im
[Clock-Nachweis](ja2-clock-ffi/README.md#engine-parität).

Der Gegnerfähigkeits-Kandidat wurde in einem weiteren C++-/Rust-Paar
geprüft, das sich nur durch `P710_RUST_CAPABLE_ENEMY` unterscheidet. Die
gemeinsame Feld- und Grenzwertmatrix bestand 22 Assertions mit identischer
Ausgabe. Der C++-Build bestand zusammen mit neun vorhandenen
Nahkampfvarianten 10/10 CTests; der Rust-Build bestand mit drei zusätzlichen
Dispatch-Assertions 11/11. Alle neun Nahkampfausgaben waren bytegleich; die
acht nicht gestaffelten Varianten belegen den echten Gefechtsende-Verbraucher.
Der fokussierte Clang-23-Lauf bestand vier Tests mit ASan, UBSan und
LeakSanitizer. Beide vollständigen Spielziele linkten und beantworteten
`--help`. Einzelheiten und Befehle stehen im
[Gegnerfähigkeits-Nachweis](ja2-tactical-ffi/README.md#engine-parität).

Der NCTH-Gegenkraft-Kandidat wurde in einem eigenen C++-/Rust-Paar geprüft,
das sich nur durch `P710_RUST_RECOIL` unterscheidet. Die gemeinsame Matrix
umfasste 240 Gegenkraft- und 400 Sichtfälle; beide normierten Ausgaben waren
bytegleich. Drei echte `CalcRecoilOffset()`-Fälle für Einzel-, Haupt- und
Zweithand ergaben ebenfalls denselben vollständigen Zustandsdigest. Der
C++-Build bestand 2/2, der Rust-Build einschließlich 16 Dispatch- und
Rückfallprüfungen 3/3 CTests. Der fokussierte Clang-23-Lauf bestand diese
drei Tests mit ASan, UBSan und LeakSanitizer. Beide vollständigen Spielziele
linkten und beantworteten `--help` bytegleich. Einzelheiten stehen im
[NCTH-Gegenkraft-Nachweis](ja2-tactical-ffi/README.md#ncth-gegenkraft).

Der EDT-Textdekoder wurde in einem eigenen C++-/Rust-Paar geprüft, das sich
nur durch `P710_RUST_ENCRYPTED_TEXT` unterscheidet. Beide Varianten bestanden
62 gemeinsame `DecodeString`-/FileMan-/VFS-Prüfungen mit 20 Dekodierfällen
und dem bytegleichen Digest `0xdf4391af8d8e02fe`. Der Rust-Dispatch bestand
zehn zusätzliche Sentinelprüfungen. Der Clang-23-Sanitizerlauf bestand 2/2
CTests mit ASan, UBSan und LeakSanitizer. Beide vollständigen Spielziele
linkten und beantworteten `--help` bytegleich. In der englischen
[Laptop-Hilfe](ja2-text-ffi/README.md#sichtbarer-edt-titel) stimmten
die 14 geladenen Texte und der sichtbare Titelbereich überein. Details zum
Komponententest stehen im
[EDT-Textnachweis](ja2-text-ffi/README.md#engine-parität).

Der Gameplay-Timer aus `01220f8` wurde in einem eigenen C++-/Rust-Paar geprüft,
das sich nur durch `P710_RUST_GAME_TIMER` unterscheidet. Beide Varianten
bestanden 43 Produktionskernprüfungen und 216 Matrixfälle mit dem Digest
`0xcd384180025b66fc`. Der Rust-Dispatch bestand 25 zusätzliche Prüfungen.
Fünf Millionen Countdown-Übergänge ergaben in beiden Varianten den Digest
`0xa9cd4bedfa3f21f7`. Der isolierte Lauf mit Rust-Backend bestand drei CTests
mit ASan und UBSan für C++ sowie LeakSanitizer. Beide vollständigen Spielziele
linkten und lieferten bytegleiche `--help`-Ausgabe. Die damalige Abweichung
bei einem Umlauf der 64-Bit-Frist ist mit dem
[Vergleich von Wartezeit und Folgefrist](PARITAET.md#timer-fristen) behoben.
Beide Spielbuilds liefen außerdem mit getrennten Profilkopien je zwölf Sekunden
unter Xvfb bis zum absichtlichen Timeout. Die spätere
[Pulsprobe](PARITAET.md#timer-verbraucher) prüft
`Timer Control.cpp::ApplyPulse` im Spielobjekt mit kontrollierten Eingaben.
Einzelheiten stehen im
[Gameplay-Timer-Nachweis](ja2-clock-ffi/README.md#gameplay-timer-übergänge).

Der vorherige Build mit fünf Rust-Schaltern und den damaligen Rust-Teilpfaden bestand den
35-Test-Fokus einschließlich der beiden benötigten Fixture-Erzeuger. Der
getrennte C++-ETRLE-Vergleich bestand 5/5 Tests auf denselben synthetischen
Bild-Fixtures; die erweiterte Auswahl mit dem VFS-Produktionsprovider bestand
7/7. Beide Varianten führten 303 Ladevorgänge und 73.829
C++-Zeichenszenarien aus; der Rust-Vergleich ergänzte 68.344 direkte
Rust-Zeichenszenarien. Dabei bestanden 152.505 C++- und 300.159
Rust-Vergleichsprüfungen. Die Videoobjektbrücke bestand 223 reguläre und 318
Rust-Dispatch-Prüfungen. Zehn OutlineShadow-Aufrufe umfassten sechs gültige,
drei fehlerhafte und eine absichtlich abgelehnte Eingabe. Der erweiterte
Effect-Test bestand regulär 480 Prüfungen und im Rust-Dispatch 600. Der rohe
OutlineShadow-Wrapper beobachtete acht Aufrufe, davon drei mit ungeclippter
Markerpolitik und fünf mit Clip-Markerpolitik. Der Translucent-Z-Wrapper
beobachtete 16 Aufrufe: 13 gültige, einen fehlerhaften und zwei absichtlich abgelehnte ohne
C++-Fallback. Neun verwendeten das Z-Schreibflag und sieben NB. Der Vergleich
umfasst die beiden historischen Masken, zwei frei gesetzte 32-Bit-Masken,
einen negativen Frameoffset und vollständige Farb- und Z-Puffer. Der
Pixelate-Z-Wrapper beobachtete zehn Aufrufe: sieben gültige, einen
fehlerhaften und zwei absichtlich abgelehnte ohne C++-Fallback. Sechs
verwendeten das Z-Schreibflag und vier NB. Der Vergleich prüft die physische
Adressphase mit `pitch % 4 == 2`, Teilclips und negative Frameoffsets,
inklusive unsigned Tiefengrenzen, die Palettenindizes `0`, `254` und `255`
sowie vollständige Farb- und Z-Puffer einschließlich Padding. Der gemeinsame
Obscured-Z-Wrapper beobachtete sieben Aufrufe: fünf gültige, einen
fehlerhaften und einen absichtlich abgelehnten ohne C++-Fallback. Der
Vergleich prüft strikte unsigned Tiefe, Checkerzeichnungen mit erhaltenem
Z-Wert, die tatsächliche Zieladresse und absolute Zielzeile, Top-Clipping,
`pitch % 4 == 2`, negative Frameoffsets, Transparenz, die Indizes `0`, `254`
und `255` sowie beide vollständigen Puffer. Der aktuelle Linux-Pfad erhält
bei allen verdeckten Checkerzeichnungen den alten Z-Wert. Der historische
ungeclippte Assembler schrieb ihn in einer der beiden Checkerphasen; diese
alte Asymmetrie wird nicht wieder eingeführt. Der OutlineObscured-Wrapper
beobachtete 20 Aufrufe: 18 gültige, einen fehlerhaften und einen absichtlich
abgelehnten ohne C++-Fallback. Beide öffentlichen Einstiege behalten ihre
verschiedenen Tiefenschwellen, Checkerphasen und Z-Schreibregeln. Geprüft sind
außerdem Markerflags `0`, `1`, `2` und `255`, beide Adressphasen,
Top-Clipping, `pitch % 4 == 2`, ein negativer Frameoffset, `0xffff`, die
Indizes `0`, `254` und `255` sowie vollständige Farb- und Z-Puffer. Der gemeinsame
TransShadow-Vergleich bestand im C++- und im Rust-Produktionspfad jeweils
1.481 Prüfungen; das instrumentierte Rust-Ziel bestand 1.554. Alle zehn
Nicht-Alpha- und alle acht External-Alpha-Einstiege erreichten einzeln die
erwartete Rust-ABI und Policy. Die Wrapper beobachteten jeweils 27 Aufrufe:
9/6/4/4/4 für die fünf Nicht-Alpha-Policies und 19/4/2/2 für Plain, WriteZ,
NoWriteZ und Obscured mit externer Alphaquelle. Der native Vergleich prüft
vollständige Farb- und Z-Puffer, alle 65.536 ShadeTable-Zielwerte, alle
unabhängigen RGB565-Kanalpaare für festes Alpha 127 und alle 1.572.864
Kombinationen aus externem Alpha `0..255` und unabhängigen RGB565-Kanalpaaren
gegen den echten C++-Mischer. Ein gezielt geänderter Rundungsmodus lässt sowohl
External-Alpha als auch das feste Alpha 127 im C++-Fallback; der Rust-Pfad
bildet den normalen `FE_TONEAREST`-Modus ab. Der
direkte Rust-Test ergänzt alle 65.536 Palettenfarben; diese
Palette-Vollabdeckung ist Rust-only. Der gemeinsame
Non-Z-Wrapper beobachtete acht
gültige, einen fehlerhaften und einen absichtlich abgelehnten Rust-Aufruf;
zwei der gültigen Aufrufe verwendeten `IntensityTable`. Der Z-Wrapper
beobachtete 17 Aufrufe: 14 gültige, einen fehlerhaften und zwei absichtlich
abgelehnte ohne C++-Fallback. Davon verwendeten zehn `ShadeTable`, sieben
`IntensityTable`, neun das Z-Schreibflag und acht das NB-Flag.
Der World-Z-Test bestand mit C++ und Rust jeweils 380 Prüfungen, darunter
vollständige Farb- und Z-Puffervergleiche; der instrumentierte Rust-Dispatch
bestand 406. Sein Paletten-Wrapper beobachtete 13 Aufrufe: fünf mit
Z-Schreiben und acht NB. Darunter waren zwei strukturell fehlerhafte Eingaben und zwei absichtlich
abgelehnte Aufrufe ohne C++-Fallback.
Der Land-Gradient-Wrapper beobachtete acht Aufrufe: fünf mit Z-Schreiben,
drei ohne Z-Schreiben und zwei ohne Z-Puffer. Vier gemeinsame gültige
Szenarien ergaben in C++ und Rust für die vollständigen Farb- und Z-Puffer
denselben Digest `32f9f70d143b89de`. Geprüft sind flache und interpolierte
Patches, Objektversätze, Tint-Bits, Transparenz, die inklusive unsigned
Tiefengrenze, fehlerhafte Streams und ungültige Gradient-Bänke. Vollständig
ausgeclippte und leere Frames erreichen Rust nicht; eine erzwungene
Rust-Ablehnung fällt nicht auf C++ zurück.
Der Tile-Z-Wrapper beobachtete 21 Aufrufe und erreichte alle sieben Policies
mit der Verteilung 13/1/1/2/1/2/1. Der reguläre C++-Pfad bestand 167, der
instrumentierte Rust-Dispatch 173 Prüfungen; beide erzeugten für die
vollständigen Farb- und Z-Puffer denselben Digest `d71e5171aea9ab32`.
Geprüft sind Stripgrenzen bei 3 und 20 Pixeln, Zeilenrücksetzung, horizontales
Clipping, transparente Läufe, die vorzeichenbehafteten 80er- und 8er-Schritte,
unsigned Tiefengrenzen, Marker `254`, Checkerphasen und das Alpha-Sidecar am
rohen ETRLE-Byteoffset. Eine erzwungene Rust-Ablehnung blieb endgültig. Bei
einem Rundungsmodus ungleich `FE_TONEAREST` bleibt der Alpha-Pfad im C++-Kern.
Der neue Outline-Z-Wrapper beobachtete 21 Aufrufe: 15 WriteZ und sechs NB,
davon elf mit aktivierter und zehn mit deaktivierter Outline. Er prüft die
inklusive unsigned Tiefengrenze, Marker `254`, die Z-Stempelung normaler
Literale, vollständige Farb- und Z-Puffer sowie atomare Ablehnungen. Die
getrennten C++- und Rust-Produktionsbuilds prüfen dieselben synthetischen
OutlineShadow-Sollpuffer. Der instrumentierte Rust-Vollbereich führt
`OutlineShadowClip` und `Shadow` jeweils gegen einen unabhängig aus der
Shade Table aufgebauten Sollpuffer aus. Die kleinen gemeinsamen Fixtures
laufen auch über den eigentlichen C++-`Shadow`-Einstieg. Der direkte
Rust-Z-Test verwendet
zusätzlich alle 65.536 RGB565-Tabellenindizes. Die 66 Tests von
`ja2_blit_ffi` prüfen beim Translucent-Pfad außerdem jeden der 65.536 Werte
als Quell- und Zieloperand. Der Pixelate-Vollbereichstest kopiert ebenfalls
alle 65.536 RGB565-Palettenwerte auf die ausgewählten Checkerpositionen; die
getesteten Outline-Pfade schreiben zusätzlich alle 65.536 möglichen
Outline-Farben. Die direkten Land-Gradient- und Tile-Z-Tests übernehmen
ebenfalls jeden der 65.536 RGB565-Palettenwerte; diese Vollabdeckung ist
Rust-only. Eine
gezielte Verschärfung der inklusiven Tiefengrenze von `>` auf `>=` ließ den
zugehörigen Grenztest scheitern und wurde anschließend zurückgenommen.
Der vollständige Clang-23.1.8-Debug-Build des vorherigen rekonstruierten
Baums mit allen fünf Rust-Schaltern bestand 35/35 CTests. Das Spielbinary
enthält 22 Rust-ABI-Symbole, darunter fünfzehn ETRLE-Funktionen, und
beantwortet `--help` erfolgreich. Die beiden Effect-Ziele bestanden 480 und 600
Prüfungen. Derselbe Quellstand bestand im isolierten Clang-23-Lauf mit ASan,
UBSan und LeakSanitizer einschließlich Bild-, STCI-, VFS-, World- und
Effect-Pfaden 11/11 Tests. Der zusätzliche Tile-Z-Lauf bestand mit ASan,
UBSan und LeakSanitizer 4/4 Tests. Der vorherige umfassendere
GCC-Sanitizerlauf bestand 11/11, die beiden
Bridge-, World- und Effect-Ziele außerdem 6/6 Tests mit Clang 19 und der
vorhandenen GNU-UBSan-Laufzeit. Ein Spielablauf mit den neuen ETRLE-Pfaden
wurde noch nicht ausgeführt.
[ETRLE-Vertrag und Paritätsnachweis](ja2-blit-ffi/README.md#etrlergb565-im-produktionspfad)

Der isolierte Sanitizerlauf verwendet den kleineren
`tests/native-core`-Einstieg, um die betroffenen C++-/Rust-Grenzen unabhängig
vom größeren Plattformbuild zu prüfen. Der folgende umfassendere GCC-Lauf
bleibt als Reproduktion der 11 Tests erhalten:

```sh
root=$PWD
source=$root/.local-build/current-engine
build=$root/.local-build/current-etrle/asan-core
export CARGO_NET_OFFLINE=true
export CARGO_TARGET_DIR=$build/cargo
cmake -S "$source/tests/native-core" -B "$build" \
  -DCMAKE_BUILD_TYPE=Debug -DCMAKE_C_COMPILER=gcc -DCMAKE_CXX_COMPILER=g++ \
  -DP710_SANITIZERS=ON -DP710_RUST_WORKSPACE="$root/rust" \
  -DP710_RUST_SLF=ON -DP710_RUST_STCI=ON -DP710_RUST_BLIT=OFF \
  -DP710_RUST_ETRLE_BLIT=ON -DP710_VFS=ON -DBFVFS_WITH_SLF=ON \
  -DP710_IMAGES=ON -DP710_RESOURCE_MANAGERS=ON \
  -DP710_SDL_PRESENTATION=OFF \
  -DP710_LIBPNG_ROOT="$HOME/workspace/ja2-build-deps/libpng-1.6.59-portable/prefix" \
  -DP710_FREETYPE_ROOT="$HOME/workspace/ja2-build-deps/freetype-2.15.0-system-zlib/prefix"
cmake --build "$build" --parallel 4 --target \
  p710_native_image_tests p710_native_rust_stci_tests \
  p710_native_vfs_tests p710_native_effect_blitters_tests \
  p710_native_rust_effect_dispatch_tests p710_native_world_blitter_tests \
  p710_native_rust_world_dispatch_tests p710_sanitizer_probe
ctest --test-dir "$build" --output-on-failure --no-tests=error \
  -R '^(images[.](generate_fixtures|resource_and_pixels)|stci[.]rust_dispatch|vfs[.](generate_fixtures|production_provider)|rendering[.](original_effect_kernels|etrle_shadow_rust_dispatch|original_world_z_kernels|etrle_world_z_rust_dispatch)|sanitizer[.](asan|ubsan)[.]diagnostic)$'
```

LeakSanitizer muss ohne `ptrace`-Wrapper laufen. Der Lauf deckt Bild-, STCI-,
VFS-, World- und Effect-Code ab, nicht die Plattformbrücke oder den Shade-Table-Test.
Die Plattformbrücke wurde deshalb zusätzlich mit Clang 19,
`-fsanitize=undefined`, `-fno-sanitize-link-runtime` und
`-fno-sanitize-recover=all` für C und C++ sowie
`-DCMAKE_EXE_LINKER_FLAGS=-lubsan` gebaut. Danach bestanden
`rendering.original_vobject_bridges`, `rendering.etrle_rust_dispatch`,
`rendering.original_effect_kernels`, `rendering.etrle_shadow_rust_dispatch`,
`rendering.original_world_z_kernels` und
`rendering.etrle_world_z_rust_dispatch` 6/6 Tests.

Die jüngste STCI-Erweiterung prüft und expandiert zlib-komprimierte
Pixelabschnitte mit dem reinen Rust-Backend von `flate2`. Der echte
P710-Ladepfad traf mit C++ und Rust auf 13 zusätzlichen synthetischen Dateien
dieselben fünf Annahme- und acht Ablehnungsentscheidungen. Die fünf gültigen
Pixelausgaben sind bytegleich; der produktionsnahe Surface-Test beobachtete
fünf Rust-Dekodierungen und keinen C-zlib-Rückfall. Ausgabelängen unmittelbar
unter, auf und über der 4.096-Byte-Puffergrenze sowie dynamische und
gespeicherte Mehrblockströme sind enthalten.
[Vertrag, Fixtures und Reproduktion](ja2-stci-ffi/README.md)

## M2: SLF-Dekoder im nativen Linux-Build

Der zuschaltbare Rust-Pfad dekodiert SLF-Header und Verzeichniseinträge
direkt in `CSLFLibrary::init()`. bfVFS liest weiterhin einzelne Header und
Einträge vom Archiv, montiert die Originalpfade und liefert die Nutzdaten.
Dadurch muss Rust das Archiv nicht komplett in den Speicher laden. Der
C++-Dekoder bleibt mit `P710_RUST_SLF=OFF` der Standard. Der
[C-ABI-Vertrag](ja2-slf-ffi/ABI.md) beschreibt Typen, Puffer, Besitz und Statuswerte.

Corrosion bindet die Cargo-Bibliothek statisch ein. CMake erzeugt
`ja2_rust.h` mit dem lokal installierten cbindgen. Cargo läuft für M2
offline und mit der vorhandenen Lockdatei. Das Projekt verwendet nur
Rust-Standardbibliothek und das vorhandene `ja2-formats`-Crate.

Getestete Umgebung: DEB13-JA2 (x86-64), CMake 3.31.6, Clang 19,
Rust/Cargo 1.99.1, Corrosion 0.5.0 und cbindgen 0.27.0. Beide Crates
deklarieren Rust 1.85 als Mindestversion. Die Engine verwendet die
vorhandenen SDL3-, FFmpeg- und FreeType-Präfixe aus dem gepinnten
[nativen Build](../docs/BUILD-LINUX.md#build-the-single-player-source).

### Reproduktion ab dem Checkout

Der Engine-Patch ist relativ zur manifestgetreu rekonstruierten
`engine-source/`-Basis von `ee53b1145547e1414bcccec1d1ca58c87ec2d5e6`.
Erst die unveränderte Basis rekonstruieren, dann den Patch einmal anwenden.
In DEB13-JA2 ist er bereits angewandt.

```sh
git apply --check --directory=engine-source rust/m2-engine.patch
git apply --directory=engine-source rust/m2-engine.patch
```

Der folgende Lauf prüft die gleichen synthetischen Archive mit beiden
bfVFS-Builds. Der Vergleich benutzt den echten jeweiligen bfVFS-Dekoder.

```sh
for path in cpp rust; do
  case "$path" in
    cpp) build=.local-build/p710-m2-vfs-cpp; option=OFF ;;
    rust) build=.local-build/p710-m2-vfs; option=ON ;;
  esac
  cmake -S engine-source/tests/native-core -B "$build" \
    -DCMAKE_BUILD_TYPE=Debug -DP710_RUST_SLF="$option" -DBFVFS_WITH_SLF=ON \
    -DP710_IMAGES=OFF -DP710_RESOURCE_MANAGERS=OFF -DP710_SDL_PRESENTATION=OFF || exit
  cmake --build "$build" --target p710_native_vfs_tests --parallel 4 || exit
  ctest --test-dir "$build" -R '^vfs\.production_provider$' --output-on-failure || exit
  sh rust/compare.sh "$build" "$path" || exit
done
```

Für den nativen Spielbuild in dieser VM:

```sh
deps="$HOME/workspace/ja2-build-deps"
build=.local-build/p710-m2-native
cmake -S engine-source/platform/linux -B "$build" \
  -DCMAKE_C_COMPILER=clang-19 -DCMAKE_CXX_COMPILER=clang++-19 \
  -DCMAKE_BUILD_TYPE=Debug -DP710_RUST_SLF=ON -DBFVFS_WITH_SLF=ON \
  -DP710_MULTIPLAYER=OFF -DP710_VFS=ON \
  -DSDL3_DIR="$deps/sdl3-x11-linked/prefix/lib/cmake/SDL3" \
  -DP710_FFMPEG_ROOT="$deps/ffmpeg-7.1.5-movies/prefix" \
  -DP710_FREETYPE_ROOT="$deps/freetype-2.15.0-system-zlib/prefix"
cmake --build "$build" --target p710_native_game p710_native_vfs_tests --parallel 4
ctest --test-dir "$build" -R '^vfs\.production_provider$' --output-on-failure
nm "$build/p710_native_game" | grep -E ' T ja2_slf_decode_(header|entry)$'
```

In beiden VFS-Builds und im nativen Rust-Build bestanden
Fixture-Erzeugung und Produktionsprovider. Beide VFS-Builds verwendeten
dieselben 16 bytegleichen SLF-Dateien. Der direkte Vergleich meldete für
beide Dekodervarianten die erwarteten Ergebnisse für die drei Listings und
15 Abfragen. Rust-Formatierung, Clippy und die zwei zusätzlichen ABI-Tests
bestanden. Das native Spielbinary enthält beide Rust-Dekoder-Symbole.

Beide nativen Spielbuilds wiesen im Start mit einem isolierten
Xvfb-Testprofil ein SLF mit negativem Eintragszähler beim VFS-Mount
zurück. Mit gültigem SLF erreichten beide im absichtlich auf ein
Testarchiv reduzierten Profil einen SIGSEGV. Debug-Symbole des
Rust-Builds zeigen auf `CreateFontPaletteTables` in
`Utils/Font Control.cpp:337` nach dem VFS-Mount. Die reproduzierte
Startgrenze mit synthetischen Daten erlaubt keine Aussage zum Gameplay.
Die unabhängige Code-Nachprüfung meldete keinen blockierenden Befund.
Rust 1.85 wurde hier nicht separat gebaut.

Build- und Testprotokolle, Crash-Berichte und die Prüfsummen des
getesteten Stands liegen unter `.local-build/p710-m2-native/`.

## M1: Referenz für den eigenständigen SLF-Reader

Linux x86-64, checkout `ee53b1145547e1414bcccec1d1ca58c87ec2d5e6`.
All 1,635 reconstructed file hashes matched the manifest for upstream
`3394695a387a14c78e92b158cfdcf50e4068c96b`. This M1 evidence predates the M2 engine integration. P710 Owner retains integration and release acceptance.

## Format and lookup

The reference is bfVFS (LGPL 2.1 or later), specifically
`engine-source/ext/VFS/src/Ext/slf/vfs_slf_library.cpp` and its public header.
The [fixture notes](../overlay/tests/native-core/VFS_FIXTURES.md) give the
wire offsets. The standalone tests generate synthetic bytes in Rust.
The comparison also reads the SLF files produced by the native fixture generator.

* The 532-byte header's signed little-endian count at 512 locates the
  280-byte records at EOF. Ignore the used count. Check both header strings
  for a NUL and decode the path prefix as UTF-8.
* Only state zero at record byte 264 is visible. Check its terminated UTF-8
  name and the unsigned offset and length at 256 and 260. Payloads must fit
  between the header and directory. Empty payloads can start at the directory.
* With an empty external mount, CSLFLibrary applies the header prefix.
  CUncompressedLibraryBase and CLibDirectory look up directory and leaf
  through Path::Less and String::less. The latter uses towupper.
  Rust preserves spelling and folds ASCII for the observed C locale.
  The scope is ordinary relative paths. Absolute paths, unusual dot segments
  and locale-dependent Unicode folding have no general parity guarantee.

## Reproduce from the checkout root

The first three checks need only the Rust toolchain. The comparison uses the
prepared native build in `.local-build/p710-slf-vfs` and the matching headers
under `engine-source/`.

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo test --manifest-path rust/Cargo.toml --workspace --offline
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets --offline -- -D warnings
ctest --test-dir .local-build/p710-slf-vfs -R '^vfs\.production_provider$' --output-on-failure
sh rust/compare.sh
git diff --check
```

## Results on DEB13-JA2

* The standalone Rust run passed seven tests. It skips `production_fixtures`,
  which requires the native artifacts. Formatting and Clippy passed.
* CTest ran `vfs.generate_fixtures` followed by `vfs.production_provider`.
  Both passed. The 302 provider checks cover the whole synthetic VFS suite,
  including loose files and 7z. The SLF checks in `archives()` and
  `configuredArchive()` use the production C++ provider and FileMan.
* `sh rust/compare.sh` linked a temporary test executable against the same
  `libbfVFS.a` and `lib7z.a` as the provider. All eight tests passed with the
  oracle enabled. The seven standalone tests also exercised the C++ reader
  on Rust-generated bytes, including binary data and a zero-length member.

### Shared CTest archives

Both readers opened the same 16 files under
`.local-build/p710-slf-vfs/artifacts/vfs/archives/`.
The test compares sorted active paths and lengths via the bfVFS iterator,
then checks exact payloads and misses via `getFileTyped` and `read`.
All three listings and 15 queries agreed (eight reads and seven misses).

| Files | Both readers |
| --- | --- |
| `valid.slf` | Two active members, exact mixed-case and UTF-8 payloads, separator and dot variants, inactive and unknown names hidden |
| `prefixed.slf` | One member at `Prefix/Inner.TXT`, unprefixed query absent |
| `empty.slf` | No members, lookup absent |
| `short-header.slf`, `negative-count.slf`, `overflow-count.slf`, `impossible-count.slf`, `truncated-directory.slf` | Rejected |
| `range-before-payload.slf`, `range-past-eof.slf`, `range-in-directory.slf`, `range-cross-directory.slf` | Rejected |
| `no-nul-entry.slf`, `no-nul-library-name.slf`, `no-nul-library-path.slf` | Rejected |
| `case-collision.slf` | Rejected, as required by the production provider test despite the generator allowing a policy choice |

No acceptance differences were observed. Rust alone checks physical offsets,
its iteration order and typed error variants. The oracle reports failed
initialization for rejected inputs. FileMan mounts, seek behavior and write
denial remain C++ checks. These tests establish synthetic archive behavior
only. M1 measured the standalone parser.
