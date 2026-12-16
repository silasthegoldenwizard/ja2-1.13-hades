# Inkrementeller Build und Paritätsvergleich

Im Projektstamm auf DEB13-JA2 ausführen. [parity.py](parity.py) unterstützt
den Gameplay-Timer (`timer`), die monotone SGP-Uhr (`clock`),
die [Kartenfilter](ja2-map-ffi/README.md) (`map`),
den [Laptopzustand](ja2-laptop-ffi/README.md) (`laptop`),
die [strategischen Ereignisse](ja2-event-ffi/README.md) (`events`),
die [Spielstandköpfe](ja2-save-ffi/README.md) (`save`),
die [Dateioperationen](ja2-file-ffi/README.md) (`fileman`),
den [Stereomischer und die Medienquellen](ja2-audio-ffi/README.md) (`audio`),
die [Eingabeverarbeitung](ja2-input-ffi/README.md) (`input`),
die [INI-Leseregeln](ja2-ini-ffi/README.md) (`ini`),
die [Plattformdienste](ja2-platform-ffi/README.md) (`platform`),
[PNG und JPC](ja2-png-ffi/README.md) (`png`),
die [PCX- und TGA-Lader](ja2-raster-ffi/README.md) (`raster`),
die [Bildgeometrie und Mauskoordinaten](ja2-blit-ffi/README.md#bildgeometrie-und-mauskoordinaten) (`viewport`),
die [Bitmapschriften](ja2-text-ffi/README.md#bitmapschriften) (`font`),
[Hintergrundkopien und Scrollen](ja2-blit-ffi/README.md#scrollen-und-hintergrundpuffer) (`scroll`),
die [verwalteten Grafikflächen](ja2-blit-ffi/README.md#verwaltete-grafikflächen) (`surface`),
die [RGB565-Paletten](ja2-palette-ffi/README.md) (`palette`),
den [EDT-Dekoder](ja2-text-ffi/README.md#engine-parität) (`edt`),
die [native Textkonvertierung](ja2-text-ffi/README.md#native-textkonvertierung) (`unicode`),
die [Formatzeichenketten](ja2-text-ffi/README.md#formatzeichenketten) (`format`) und
die [XML-Textlader](ja2-text-ffi/README.md#xml-textlader) (`xml`).
Der Profilname bestimmt den einen Schalter, der zwischen C++ und Rust wechselt.
Alle weiteren Rust-Schalter bleiben in beiden Spielvarianten an.
Die Produktvorgaben ändern sich dadurch nicht.

| Befehl | Umfang |
| --- | --- |
| `python3 rust/parity.py timer` | `ja2-core`, `ja2_clock_ffi`, beide Timer-Varianten, Matrix, Belastungsprobe und Dispatch |
| `python3 rust/parity.py clock` | Dieselben Crates, beide Varianten der SGP-Uhr und Dispatch |
| `python3 rust/parity.py palette` | `ja2-core`, `ja2_palette_ffi`, Farbmatrix, Durchsatz, Lichtknoten, Grundlicht, Lichtquellen, Türwechsel, Strahlen, Vorlagen, Anlage, Lichtwege und Dispatch |
| `python3 rust/parity.py platform` | Initialisierung und Abschaltung, erneutes Einrichten der Spieluhr, Teilstarts, Hauptprogramm, Schleifenbedingung, Bildschirmwechsel, Überblendung, Ladebildauswahl und Ausgabe, Fortschrittsbalken, Hauptmenü, Fehlerpriorität |
| `python3 rust/parity.py ini` | Startoptionen, VFS-Profilaufbau, virtuelle Namen, Profilreihenfolge, Fehlerfortsetzung, Wertgrenzen, Wahrheitswerte, Texte, Listen, Zahlenkonvertierung und Override-Pfade |
| `python3 rust/parity.py png` | PNG- und JPC-Lader mit Positionsdaten, ETRLE-Kodierung und RGB565 |
| `python3 rust/parity.py raster` | PCX- und TGA-Bilddaten, Ersetzung, Zeilenfolge, Speicherbesitz und Aufrufpfade |
| `python3 rust/parity.py map` | Kartenfilter, Farbansichten, Rahmen, Schaltflächen, Sektorkoordinaten, Teamliste, Meldungsleiste und Zeitsteuerung |
| `python3 rust/parity.py laptop` | Lesezeichen, Warteschlange geöffneter Programme, Minimieren, beide Tab-Richtungen, Browserbesuche, Ladebalken, Hinweiszeit, Titelleiste, Leuchten, A.I.M.-Sortierung, Porträtseiten, Dossier, Kontaktfenster, Bildstörungen, Verfügbarkeit, Vertragsgespräch, Vertragsauswahl, Buchung, Ankunft, Bindung, Vertragsfristen, Postfachseiten, Sortierung, Lesestatus, Nachrichtentexte, Dokumentennavigation, Seitenumbruch, Dokumentenspeicher, Zusatzdateien, Dokumentenliste, Katalogspeicher, Nachrichtenköpfe, Postfachbedienung, Postfachzeilen, Nachrichtenseiten, Textquellen, Textumbruch, Textkürzung, Zeilenlisten und Textdarstellung |
| `python3 rust/parity.py events` | Zeitplanung, [Tageslicht und Temperatur](ja2-event-ffi/README.md#tageslicht-und-temperatur), [Lichtgruppen und Wetterhelligkeit](ja2-event-ffi/README.md#lichtgruppen-und-wetterhelligkeit), [lokale Wetterverteilung](ja2-event-ffi/README.md#lokale-wetterverteilung), gleiche Zeitpunkte, Fälligkeit, Sperre, Wiederholungen und Löschregeln in der strategischen Warteschlange, Weltuhr, Zeitfortschritt und Tageswechsel, Pause, Zeitstufen, Spielerpause, Uhrenbereich, Zeitbeschleunigung, Taktübergänge, Ansehen, Fortschrittsmeldungen und Aktivität, Uhrformat und Ereignisse im Spielstand |
| `python3 rust/parity.py save` | Speicherplätze, Dateinamen, Terminatoren, Versionsmeldungen, Ladepuffer, Feldausrichtung, E-Mails, Lesen und Schreiben gespeicherter Kartenmeldungen einschließlich Zeitstempel und Füllbytes, deren Anzeige, Meldungsfilter, Sonderausgaben und taktische Meldungsanzeige, Logbuch und Finanzbuch mit Tagessummen, Buchungen und Saldenkopf, Seitenberechnung, Dokumentenarchiv sowie strategische Gruppen, Truppzeilen, Platzreihenfolge, Sektorabfragen, Fahrzeuge, Patrouillenwege, Tagespläne und Sektormarkierungen. `--save-tests` ergänzt die 27 bestehenden Prüfungen |
| `python3 rust/parity.py fileman` | Verschachteltes Öffnen, Profilwahl, Kennungsvergabe, Teilübertragungen, überlange Antworten, Wiedereintritt, doppelte Ausnahmen, Seek, Position, Größen, Dateiende, Zeilenlesen, Kennungsgrenzen, gemeinsames Schließen, Rückrufe, VFS-Prioritäten, Dateinamen, Verzeichniseinträge, Tondateisuche und Änderungszeiten |
| `python3 rust/parity.py audio` | PCM, Panorama, Schleifen, Ringpuffer, Begrenzung, Kanalwahl, Lautstärkeregler, räumliche Dämpfung, Titellisten, Musik- und Stimmensteuerung, Cache-Aufnahme und Verdrängung, WAV-Dekodierung, Nachfüllen, Zeitsteuerung, Schaltflächenklänge, Medienquellen, Video- und Audiodecoder, Zustandsbytes und SDL-Dummy-Gerät |
| `python3 rust/parity.py input` | Tastaturzustand, Belegungen, Maustasten, Mausrad, Mausbegrenzung mit Fenster- und Pixelkoordinaten, Wiederherstellung und Rücknahme bei SDL-Fehlern, Startposition, Fensterwahl, simulierte Mausbewegung, Fensterfokus, Freigaben beim Schließen, Mausregionen mit vollständigem Kennungsumlauf, Positionsänderungen, Cursorvererbung, wechselnden Rückrufen, aktiver Mausbindung und zeitgesteuerten Hilfetexten, alle 256 Eingabeplätze samt Zeitstempeln und Umlauf, Schaltflächen mit Platzierung, Sperren, Ausblenden, Löschung im Rückruf, Neuzeichnung, Rahmenteilen, Hintergrundkacheln, Schraffur und Schattierung mit vollständigem Bildvergleich, Besitzwechsel und Freigabe gemeinsam genutzter Bilder, alle 400 Plätze und Reihenfolge der Freigaben beim Schließen, verschachtelte Klick- und Tonrückrufe, Mausbindung, Schriftfarben, Zeilenumbruch, Zeichenablauf mit Sperrfehlern und Ausnahmen, Kontrollkästchen, Erstellungsvarianten, Textattribute, das Laden und Freigeben der Rahmen und Symbole sowie X11-Eingaben |
| `python3 rust/parity.py viewport` | [Auflösung und Spielschleife](ja2-blit-ffi/README.md#auflösung-und-spielschleife), Bildrechteck, Mauszeigerausgabe, Bildschirmbereiche, Eingaben und Bildaktualisierung unter Xvfb und SDL-Dummy, dazu [Bild- und Z-Puffer](ja2-blit-ffi/README.md#bildübertragung) und [Bildaufbau mit Rücknahme](ja2-blit-ffi/README.md#ablauf-des-bildaufbaus) unter X11 |
| `python3 rust/parity.py font` | Zeichentabelle, Schriftmaße, Position, Glyphenausgabe, Farbcodes, Ersatzschriften und Hilfefenster |
| `python3 rust/parity.py scroll` | Überlappende Hintergrundkopien, Bild- und Z-Puffer, Overlay, Scrollgeometrie, [Scrollrichtungen](ja2-blit-ffi/README.md#scrollrichtungen), [Kamerasteuerung](ja2-blit-ffi/README.md#kamerasteuerung), [Sichtgrenzen](ja2-blit-ffi/README.md#sichtgrenzen), [Kartenposition](ja2-blit-ffi/README.md#kartenposition) und [Rastergeometrie](ja2-blit-ffi/README.md#rastergeometrie) |
| `python3 rust/parity.py surface` | 8 und 16 Bit, SMK und RGB565-Filme, Clipping, Aliasfälle, Schatten, Palette, ABI und Dispatch |
| `python3 rust/parity.py edt` | `ja2-formats`, `ja2_text_ffi`, UTF-16LE, Lesefehler, FileMan und Dispatch |
| `python3 rust/parity.py unicode` | UTF-8, native Wide-Zeichen, UTF-16LE-Spielstandfelder, feste Namen, alle Unicode-Skalarwerte und Dispatch |
| `python3 rust/parity.py format` | Formatgrammatik, schmale und breite Zeichen, Zielgrößen, Aufrufer, Schriftlayout und Dispatch |
| `python3 rust/parity.py xml` | `ja2-formats`, `ja2_text_ffi`, VFS, Expat, Tabellen, Textverbraucher, Aufrufreihenfolge und vollständige XML-Fehlermeldungen, kurze Lesevorgänge, [Größen und Ressourcen](ja2-text-ffi/README.md#größen-und-ressourcen) und Dispatch |
| `python3 rust/parity.py xml --save-tests` | Zusätzlich alle 27 Spielstandtests in beiden Varianten |
| `python3 rust/parity.py xml --milestone --vfs-reference` | XML-VFS-Fälle zusätzlich mit dem reinen C++-Spielbau |
| `python3 rust/parity.py raster --milestone --vfs-reference` | Bild-VFS-Fälle zusätzlich mit dem reinen C++-Spielbau |
| `python3 rust/parity.py timer --sanitizer` | Gezielter Vergleich plus C++-Instrumentierung für das Rust-Backend |
| `python3 rust/parity.py timer --milestone` | Abnahme für alle Profile, Spielziele, Formatprüfungen und Sanitizer für den Timer |

`--vfs-reference` ergänzt die Abnahmen für `ini`, `xml`, `png` und `raster`. Die übrigen Optionen
gelten für alle Profile. Beim Meilenstein
umfasst die Instrumentierung jeweils die gewählte Gruppe. Für die vorbereitete
VM sind zwölf parallele Build-Aufträge voreingestellt. `--jobs 4` begrenzt sie.
Ein erfolgreicher Lauf endet mit Status 0 und nennt den Berichtspfad.
Der [Spieltest](playtest/README.md) prüft Menü, Karte, Speichern und
erneutes Laden mit isolierten Profilen. Ein Paar genügt für den normalen
Spielvergleich. Wiederholte Leistungsmessungen an größeren Meilensteinen
bündeln. Die Rust-Entwicklung geht während der Auswertung weiter.

```sh
python3 -B rust/playtest.py timer --save
python3 -B rust/playtest.py gesamt --save --no-performance
```

Der zweite Befehl vergleicht den [gemeinsamen Spielpfad](playtest/README.md#gesamtvergleich)
aller Rust-Schalter mit der vollständig ausgeschalteten Referenz.
Den Einzelvergleich beibehalten, um Abweichungen einer Gruppe zuordnen zu können.
Für einen Nachweis der erreichten Rust-Funktionen statt
`--no-performance` die [Aufrufzählung](playtest/README.md#rust-aufrufe-im-spiel)
mit `--rust-calls` wählen. Sie schaltet die Zeitmessung aus.

## Voraussetzungen und Wiederverwendung

Für den [Spielbuild mit allen Rust-Gruppen](README.md#das-spiel-mit-rust-bauen)
gelten dieselben Voraussetzungen. `python3 -B rust/build.py --menu`
prüft zusätzlich das unveränderte Spielprogramm über den X11-Fensterinhalt.
Der Sollwert von 2.764.800 RGB-Bytes stammt aus dem frischen englischen
Profil des [C++-Gesamtvergleichs](playtest/README.md#gesamtvergleich).
Andere Auflösungen und Mod-Menüs sind damit nicht geprüft.

Auf `5e4005e` brauchte der inkrementelle Release-Build einschließlich
Prüfungen 5,523 Sekunden für 16 aktualisierte native Objekte. Beim zweiten
Lauf ohne Quelländerungen blieben alle Objekte und die Programmprüfsumme
gleich. Die lokalen Berichte unter `.local-build/current-dev/reports/` sind
`20261214T235545.541457Z` und `20261214T235607.879291Z`. Den direkten
Release-Spielstart bis zum Hauptmenü belegt `20261214T235815.666886Z`.

- Die Referenz unter `~/workspace/ja2-native-core` muss den von
  [prepare-current-engine.py](prepare-current-engine.py) gepinnten Commit
  enthalten. Die [lokalen Buildabhängigkeiten](README.md#aktuellen-integrierten-enginebaum-erzeugen)
  liegen unter `~/workspace/ja2-build-deps/`. Der Helfer nutzt die vorhandenen
  Werkzeuge, darunter Clang 23, CMake, Ninja, Cargo, Corrosion, cbindgen und
  `nm`. Die Timer-Abnahme nutzt zusätzlich `objcopy` und `readelf`.
  Cargo arbeitet offline mit der vorhandenen Lockdatei.
- [parity_cache.py](parity_cache.py) sperrt `.local-build/current-dev/`
  für genau einen Lauf. Unter `source/` liegt der erzeugte Baum. Unter
  `cpp/`, `rust/`, `sanitizer/` und `formate/` liegen getrennte Ninja-Builds
  mit eigenen Cargo-Ausgaben. `cargo/` dient den Workspace-Tests.
- Jeder Lauf prüft die Patch-Prüfsummen und den Quellbaum mit Dateinamen,
  Rohbytes und Ausführbarkeitsbit. Beim ersten Lauf, nach einer Änderung der
  Baumidentität und bei jedem Meilenstein wird der Stand separat rekonstruiert.
  Bei einem Wechsel behalten identische Dateien ihre Zeitstempel. Ein neuer
  oder geänderter Quellstand muss zuerst zu den [Pins](prepare-current-engine.py)
  passen. Für einen ungeprüften Entwurf eine separate Kopie verwenden.
- Bei einem unbekannten oder lokal geänderten Baum bleibt der Inhalt erhalten.
  Die Abweichung außerhalb des Caches sichern und prüfen. Nach einem
  unterbrochenen Austausch auch `source.previous/` prüfen. Im Zweifel den
  gesamten Cache bei ruhenden Builds beiseitelegen und neu erzeugen.
  Laufende Prüfungen nicht durch manuelle Builds in denselben Verzeichnissen
  oder Änderungen an ihren Eingaben stören.

## Vergleich mit dem Original

Für die [Architekturentscheidungen](ZIEL.md#architekturentscheidungen-f01-bis-f09)
gilt der folgende Ablauf je betroffener Funktionsgruppe. Er ergänzt die
bestehenden Berichte und die [vier Nachweisstufen](ZIEL.md#woran-wir-fortschritt-erkennen).

1. **Referenz festhalten.** Für [F03](ZIEL.md#f03-unabhängige-originalreferenz)
   Stammrevision, genaue Patchgrenze, lokale Änderungen, Symbol, Header,
   Compileroptionen und Linkeingaben festhalten. Prüftreiber, Eingaben,
   Datenherkunft, Profile, erwartete Ablaufspuren und genehmigte Abweichungen
   derselben Fassung zuordnen. Das Original aus diesen Angaben rekonstruieren.
   An den tatsächlich verlinkten Objekten und Archivmitgliedern prüfen, dass
   die Referenzberechnung ohne Rust auskommt. Ein ausgeschalteter Schalter
   isoliert eine Gruppe. Für die vollständig native Referenz alle Schalter
   und den [gesamten Spiellink](playtest/README.md#gesamtvergleich) prüfen.
   Bei `#ifdef` muss das Makro im C++-Zweig fehlen. Beispielsweise würde
   `P710_RUST_GAME_TIMER=0` in `Utils/native_game_timer.cpp` weiter den
   Rust-Einstieg für `UpdateCountdown` auswählen.
2. **Läufe zuordnen.** Im jeweiligen [Bericht](#berichte-und-erweiterung)
   Git- und Arbeitsstand, Prüfsummen von Quellbaum, Prüfcode, Binärdatei
   und Eingabedaten, wirksame Schalter, Profile und Ergebnisse verbinden.
   Gleiche Eingaben an zwei getrennte, gleich initialisierte Zustände mit
   eigenen Profilen und temporären Dateien geben.
3. **Wirkung verfolgen.** Aufruf, Rückgabe, tatsächliche Übernahme, etwaigen
   Rückfall und die nächste Aktion des Verbrauchers getrennt beobachten.
   Vertraglich definierte Bytes bytegenau und fachliche Zustände nach ihrer
   Bedeutung vergleichen. Fehler und anschließenden Erfolg im selben Prozess
   prüfen. Beim ersten Unterschied Schritt, Eingabe, Herkunft, Soll, Ist und
   Folgen festhalten.
4. **Gegenprobe durchführen.** Genau ein Feld einer isolierten Ergebniskopie
   ändern. Der Vergleich muss an der erwarteten Stelle scheitern.
   Portierungsfehler, unbestimmtes Altverhalten und bewusst genehmigte
   Abweichungen getrennt ausweisen. Je Abweichung Regel, Geltungsbereich
   und Regressionstest angeben. Unbestimmte Altwerte nie als Soll übernehmen.
5. **Ablösung prüfen.** Für jeden riskanten Teil einen bei der Entwicklung
   unbekannten Abnahmefall reservieren. Dient er der Fehlerbehebung, in die
   Regression übernehmen und einen neuen wählen. Verbleibende Aufrufer,
   Rückfälle und Doppelberechnungen prüfen und den Originalvergleich nach
   der Ablösung wiederholen.

Ein Beschluss beschreibt eine Anforderung. Implementierung und Beobachtung
im Spiel brauchen eigene Belege. Einen formalen Nachweis nur mit geprüfter
Eigenschaft, Modell, Voraussetzungen, Reichweite und Ergebnis ausweisen.
Abgebrochene Prüfungen und unerreichbare Fälle bleiben offen.

## Was ein grüner Lauf belegt

Die Auswahl prüft die CMake-Einstellungen, die tatsächlichen Compileroptionen
und die direkten Rust-Verweise jedes beteiligten C++-Objekts. Die beiden
Uhren teilen eine Rust-Bibliothek, ebenso die XML-Lader und der EDT-Dekoder.
Allein die Existenz eines Symbols im Spiel
belegt deshalb keinen Aufruf. Die Dispatch-Tests prüfen die Weitergabe von
Argumenten und Ergebnissen mit kontrollierten Rückgaben.

`NativeEncryptedText.cpp` wird separat für die Spielbibliothek und das
EDT-Testprogramm übersetzt. Der Paritätslauf prüft beide Objekte auf den
erwarteten Schalter und den direkten Verweis auf den Rust-Dekoder. Der
Spieltest prüft das Objekt aus der Spielbibliothek.

CTest muss die erwarteten Namen genau einmal ausführen. Fehlende, zusätzliche,
deaktivierte, übersprungene oder fehlgeschlagene Fälle verhindern den Erfolg.
Der Helfer vergleicht die deterministischen Ergebniszeilen aus dem JUnit-XML
mit ihren Sollwerten und zwischen den Varianten. Die Timer-Digests decken
216 Matrixfälle und fünf Millionen Countdown-Übergänge ab. Das Profil
`timer` prüft zusätzlich die [Timer-Fristen](#timer-fristen).
Bei fehlenden XML-Dateien müssen sechs bekannte FileMan-Diagnosen für die
ersten Lader und acht für die vier Kartendatenlader in der erwarteten
Reihenfolge vorliegen, für `missing.edt` genau eine passende
Diagnose. Ihre lokalen Zeitstempel dürfen abweichen.
Die Rohmeldungen bleiben in den JUnit-Dateien erhalten.
Die XML-Prüfung vergleicht zusätzlich 8.022 Bytes der bisherigen
Dateivorgänge, 41.997 Bytes der simulierten Ressourcenfälle und 350.526
Bytes der Sprachwahl. Die
Tests für Bildübertragung und Bildaufbau erhalten auch bei anderen
Profilen einen eigenen Xvfb-Bildschirm.

Der Meilenstein ergänzt folgende Nachweise.

- Die [Gegenproben des Helfers](test_parity.py) und der
  [Spielsteuerung](test_playtest.py), [Workspace-Prüfung](check.py)
  mit rustfmt, Tests, Clippy und Diff-Prüfung sowie die Doku-Prüfung laufen
  erneut. Die Doku-Prüfung `python3 -B .github/scripts/check_docs.py --rust`
  bezieht die Anleitungen unter `rust/` ein.
  Die beiden regulär ignorierten Fixture-Tests laufen separat gegen
  das C++-Orakel aus demselben geprüften Baum. Die älteren Einzelbefehle für
  [SLF und STCI](M3.md#reproduktion-des-separaten-c-vergleichs-ab-dem-checkout)
  behalten ihren Standardpfad `engine-source/`.
- Beide Varianten bauen `p710_native_game`. Die exportierten Rust-Funktionen
  müssen mit den aktiven generierten Headern übereinstimmen.
  Die Palettenbibliothek hat vierzehn eigene Exporte. Beim Vergleich der
  Uhr-, XML-, EDT-, Unicode-, Flächen- und Formatprofile müssen die Symbolmengen identisch bleiben. `--help` und
  `--check-profile` müssen bytegleiche Ausgaben liefern. Das Profil und die
  leere Datenwurzel entstehen im Berichtsverzeichnis. Dabei startet kein Spiel.
- Im Profil `ini` prüfen sechs [VFS-Szenarien](playtest/ini_vfs.py)
  die Profilreihenfolge, SLF, Benutzerdateien und Überlagerungen.
  Für die 204 Sollwerte jedes Profils sind Ergebnisbytes, Länge,
  Reihenfolge und Diagnosezustand festgelegt. Die zehn Exporte des
  INI-Lesers müssen mit den erwarteten Aufrufzahlen erfolgreich sein.
  Der Vergleich der [Startoptionen](ja2-ini-ffi/README.md#startoptionen-und-anzeige)
  prüft 14.370 Bytes. Für die vier zusätzlichen Exporte prüft der
  Meilenstein 47 Startprofile je Variante und drei geänderte Rückgaben.
  Der [VFS-Profilaufbau](ja2-ini-ffi/README.md#vfs-profilaufbau)
  vergleicht 76.421 Bytes und die erste Diagnose bei Fehlern. Die
  sechs VFS-Fälle prüfen zusätzlich die Aktionszahlen, die virtuellen
  Namen und die Exklusivmarkierungen. Im Fall `basis` muss das
  Schreibprofil automatisch hinzukommen.
  Der Helfer unterscheidet in `NativeRuntime.cpp` die Verweise auf
  `P710_RUST_INI`, `P710_RUST_VIEWPORT` und `P710_RUST_PLATFORM`.
- Im Profil `platform` prüft der [Vergleich](ja2-platform-ffi/README.md#vergleich)
  die Folge der Dienstaufrufe und den Zustand bei jedem Aufruf. Er
  vergleicht 1.895.597 Bytes mit der C++-Referenz und prüft die
  ABI für alle 65.536 Eingabepaare. Der Spieltest erfasst tatsächliche
  Übergänge über den [Beobachter](playtest/platform_calls.h).
  Für das [Hauptprogramm](ja2-platform-ffi/README.md#hauptprogramm-und-spielschleife)
  kommen 19.101 Protokollbytes und alle Kombinationen der drei Eingabebytes
  hinzu. Die Abnahme prüft sechs frühe Ausstiege pro Spielvariante mit
  privaten Profilen und vergleicht auch die Fehlerausgabe.
  Beim [Bildschirmwechsel](ja2-platform-ffi/README.md#bildschirmwechsel)
  werden 315.210 Bytes einschließlich geänderter Ziele, Tonkennungen
  und Endzustände verglichen. Die Adapterprüfung verwendet das im Spiel
  gelinkte `gameloop.cpp`-Objekt.
  Beim [Ein- und Ausblenden](ja2-platform-ffi/README.md#ein--und-ausblenden)
  kommen 58.580 Bytes mit Zuständen, Rückrufen und vollständigen
  Testflächen hinzu. Die Prüfung umfasst die Zeitbasis, die
  Bildschritte und die nach jedem Aufruf erneut gelesenen Werte.
  Für die [Ladebildauswahl](ja2-platform-ffi/README.md#auswahl-der-ladebilder)
  vergleicht der Helfer die Reihenfolge der Abfragen, die Pfade,
  Bildkennungen und Auswirkungen in 697.887 Bytes mit dem Original.
  Mit der [Ausgabe](ja2-platform-ffi/README.md#ausgabe-der-ladebilder)
  und den Rechtecken umfasst die Aufzeichnung insgesamt 972.236 Bytes.
  Der Spieltest mit `--fixed-loading` lädt A9 mit festen Bildern
  und wechselt für den importierten Spielstand das Backend.
  Die [Fortschrittsbalken](ja2-platform-ffi/README.md#fortschrittsbalken)
  ergänzen 318.458 Prüfbytes mit Bereichsgrenzen, Rundung, Füllaufrufen,
  Zeitentscheidungen und [Zeichenbefehlen](ja2-platform-ffi/README.md#darstellung-der-fortschrittsbalken).
  Die Spielprobe prüft die tatsächlich gefüllten RGB565-Pixel. Mit
  `--hint-mod` vergleicht sie außerdem die erste Textausgabe eines
  eigenen Ladehinweises im Bildspeicher.
  Das [Hauptmenü](ja2-platform-ffi/README.md#hauptmenü) ergänzt 592.412
  Prüfbytes mit Startbild, Eingaben, Zielwahl und Diensten. Die
  [Spielprobe](playtest/README.md#eingaben-im-hauptmenü) wählt mit
  `--menu-click` die tatsächliche Schaltfläche für Neustart oder Laden.
  Für die [Schaltflächen](ja2-platform-ffi/README.md#menüschaltflächen)
  vergleicht der Helfer 167.196 Bytes. `--menu-layout` prüft denselben
  Weg mit verschobenen Positionen aus einer privaten XML-Kopie.
  Die [Startphasen](ja2-platform-ffi/README.md#startphasen-und-intro)
  ergänzen 30.041 Prüfbytes. Die [Intro-Probe](playtest/README.md#start-mit-und-ohne-intro)
  prüft mit `--intro` den Eintritt in die Wiedergabe, Escape und die
  von Lua gesetzten Zielbildschirme. Für die [Startbilder](ja2-platform-ffi/README.md#startbilder)
  vergleicht der Helfer 33.035 Bytes und [im Spiel](playtest/README.md#startbilder-im-bildspeicher)
  die vollständigen RGB565-Flächen vor der Bildausgabe.
  Für den [Videoplayer](ja2-platform-ffi/README.md#videoplayer) vergleicht
  er 24.643 Bytes und prüft [im Spiel](playtest/README.md#videodienste)
  die tatsächlichen Dienste und ihre Reihenfolge bis zum Schließen.
  Für den [Bink-Dienst](ja2-platform-ffi/README.md#bink-dienst) sind
  es 101.598 Vergleichsbytes. Die Abnahme von Plattform, Flächen oder Audio startet auch die
  zwei `movies.*`-Tests im privaten Xvfb. Für den Ausgabeabgleich
  entfallen die wechselnden FFmpeg-Adressen und die geprüfte VFS-Diagnose
  zur absichtlich fehlenden Datei. Die [Spielprobe](playtest/README.md#bink-dienst-mit-avi-testfilmen)
  nutzt ebenfalls synthetische AVI-Dateien. Die [Tonprobe](playtest/README.md#avi-testfilme-mit-ton)
  mit `--bink-audio` prüft zusätzlich die gespeicherten Streamergebnisse.
  Bei den [Medienquellen](ja2-audio-ffi/README.md#medienquellen)
  prüft `audio` 18.706 Bytes aus beiden FFmpeg-Zugriffswegen.
  Die [Spielprobe](playtest/README.md#medienquellen) trennt
  Tonwiedergabe und stumme Testfilme.
  Für den [Videodecoder](ja2-audio-ffi/README.md#videodecoder)
  vergleicht `audio` weitere 9.707 Bytes. Die [Spielprobe](playtest/README.md#videodecoder)
  prüft den Paketablauf und die ganze Bildfolge bis zum Ende oder Escape.
  Die [Pegel und das Panorama](ja2-audio-ffi/README.md#pegel-und-panorama)
  ergänzen 1.212.620 Bytes mit Rundung, Grenzabständen und Projektionen.
  Die [Spielprobe](playtest/README.md#pegel-und-panorama) prüft mit
  `--audio-points` zusätzlich 81 Kacheln in A9.
  Für die [Umgebungsklänge](ja2-audio-ffi/README.md#umgebungsklänge)
  vergleicht `audio` 258.236 Bytes aus Dateizugriffen, Tabelleneinträgen,
  Zeitfenstern und Folgeaufrufen. Die [A9-Probe](playtest/README.md#umgebungsklänge)
  trennt den Einstieg, das Laden im Spiel und das Laden im neuen Prozess.
  Die [Titellisten](ja2-audio-ffi/README.md#titellisten) ergänzen
  808.948 Bytes zu Suchfolge, Treffern und Einträgen. Die
  [Spielprobe](playtest/README.md#titellisten) prüft mit `--music-mod`
  acht zusätzliche WAV-Dateien in zwei Listen.
  Die [Musiksteuerung](ja2-audio-ffi/README.md#musiksteuerung)
  vergleicht 907.488 Bytes aus Moduswechseln, Blenden und dem
  Verhalten bei Rückrufen. Die [Spielprobe](playtest/README.md#musiksteuerung)
  unterscheidet einen Startversuch von der tatsächlichen Blende.
  Die [Stimmensteuerung](ja2-audio-ffi/README.md#stimmensteuerung)
  ergänzt 65.492 Bytes zu Kennungen, Lautstärke und Rückrufreihenfolge.
  Die [Spielprobe](playtest/README.md#stimmensteuerung) gleicht auch
  jede Änderung der 256 gespeicherten Streamergebnisse ab.
  Beim [Audiocache](ja2-audio-ffi/README.md#audiocache) erfasst
  `audio` weitere 1.884 Bytes. Die [Spielprobe](playtest/README.md#audiocache)
  trennt Aufnahmen und Wiedergaben aus dem Cache von reinen Streamläufen.
  Für den [Audiodecoder](ja2-audio-ffi/README.md#audiodecoder)
  kommen 34.182 Bytes aus Format-, Puffer-, Paket- und Lesetests hinzu.
  Die [Spielprobe](playtest/README.md#audiodecoder) vergleicht die
  dekodierten Tonspuren der Startfilme bis zum letzten Leseschritt im RAM.
  Bei den [SMK-Tonspuren](ja2-platform-ffi/README.md#smk-tonspuren)
  vergleicht er 483.634 Prüfbytes. Der [Intro-Lauf](playtest/README.md#tonspuren-im-intro)
  prüft zusätzlich die vollständigen Tonpuffer beider Videos im RAM.
  Bei der [SMK-Wiedergabe](ja2-platform-ffi/README.md#smk-wiedergabe)
  vergleicht der Helfer 126.333 Prüfbytes. Der [vollständige Start](playtest/README.md#beide-startvideos-bis-zum-ende)
  prüft außerdem den Wechsel zum zweiten Logo, das automatische
  Schließen und die Rückgabe der tatsächlich gestarteten Tonspuren.
- Im Profil `png` prüft der [Bildvergleich](playtest/png_vfs.py) die
  gezielte Ersetzung und den Rückgriff auf das STI-Bild für beide
  Dateiprioritäten. Er vergleicht Bilddaten, Objekte und Flächen und
  zählt die drei Rust-Aufrufpfade. Die [gemeinsame Probe](playtest/image_probe.py)
  verwendet private Programme und selbst erzeugte Spieldaten.
- Im Profil `raster` prüft der [Bildvergleich](playtest/raster_vfs.py)
  die beiden möglichen Prioritäten für lose Dateien und ein SLF-Archiv.
  Er vergleicht Bild- und Flächenbytes, die vollständigen PCX-Paletten,
  die Ablehnung defekter Dateien und das bisherige Bild nach einem Fehler.
  Die Aufrufprüfung verfolgt beide Dateilader bis zu den vier Rust-Funktionen.
  `--vfs-reference` wiederholt die Fälle mit allen Rust-Schaltern aus.
- Im Profil `scroll` prüft die Abnahme zusätzlich die Bildausgabe unter
  Xvfb einschließlich Rücknahme. Der Test `--world-record` vergleicht
  750.691 Bytes der ganzzahligen Projektionen, Richtungsfolgen und
  Anforderungen mit dem C++-Vorgänger. `--motion-record` prüft zusätzlich
  372.670 Bytes der Eingaben, Zeitgeber und Wiederherstellung.
  `--camera-record` vergleicht 1.066.564 Bytes der Sichtgrenzen,
  Korrekturen und Nebenwirkungen. `--iso-record` prüft 917.231 Bytes
  der Maus- und Kartenpositionen. Die Komponentenabnahme ergänzt den
  Spielverbraucher `tactical.original_sector_exit_cursor`. Bei deaktiviertem
  Schalter kann der Linker das ungenutzte Objekt mit 27 Exporten weglassen.
  `--grid-record` vergleicht 630.686 Bytes für die Rastergeometrie.
  Dasselbe gilt für die 15 Funktionen bei `font`. Bei `viewport` liegen die
  sieben Funktionen der Bildgeometrie und Laufzeit, drei des Videomanagers und zwei
  des Mauszeigers in separaten Objekten. Die Übertragung liegt mit
  anderen Flächenoperationen in einem weiteren Objekt. Der Linker kann
  diese Gruppen unabhängig voneinander weglassen.
  Teilmengen eines einzelnen Objekts sind unzulässig. Die jeweiligen C++-Adapter müssen unabhängig
  davon genau die zum Schalter passenden Referenzen enthalten.
- Im Profil `viewport` vergleicht der Helfer 189.320 Bytes der
  Auflösungswahl, Skalierung und Spielschleife. Die Komponentenabnahme
  prüft zusätzlich [43 Startprofile](playtest/README.md#auflösung-beim-spielstart)
  bis zur echten Videokonfiguration oder zur erwarteten Diagnose.
- Im Profil `surface` prüft der Helfer die sieben Aufrufe des Flächenmanagers,
  je einen Aufruf aus `Cinematics.cpp` und `NativeCinematicsBink.cpp`
  und die neun Rust-Verweise in `NativeSurfaceOps.cpp`.
  Der [RGB565-Filmtest](ja2-blit-ffi/README.md#rgb565-filme)
  vergleicht 35.148 Bytes der gesperrten Flächen und ihrer Änderungen.
  Bei der [SMK-Bildausgabe](ja2-blit-ffi/README.md#smk-bildausgabe)
  kommen 30.240 Vergleichsbytes und der [Spielnachweis](playtest/README.md#smk-bilder-im-bildspeicher)
  mit zwei vollständigen Startfilmen hinzu. Nur bei aktiviertem
  Schalter darf dieses Objekt entstehen. Zwei private Spiellinks vergleichen
  [4.864 Operationen](ja2-blit-ffi/README.md#vergleich-der-flächen) einschließlich
  der Zielbytes nach einer abgelehnten Operation. Die
  [Bildübernahme](ja2-blit-ffi/README.md#bildübernahme) hat einen eigenen
  Vergleich mit dem C++-Lader und zwei gegenübergestellte STCI-Bildbereiche.
- Das Profil `xml` prüft mit `--vfs-reference` zusätzlich die
  [Sprachwahl beim Spielstart](playtest/README.md#sprachwahl-beim-spielstart)
  in zwölf privaten Profilen. Es vergleicht Sprachbindung, Präfix und
  Meldungszeilen in drei Varianten bis zur Bindung der Sprachtexte.
- Das Profil `xml` prüft für [Porträts und Archiv](ja2-text-ffi/README.md#porträts-und-archiv-nach-dem-laden)
  die beiden Rust-Verweise im verlinkten `Init.cpp`. Die eigenständige
  Kompilierprobe wird dabei ausgelassen. Der Helfer vergleicht 1.471.420
  synthetische Nutzbytes und den Referenzhash. `--rust-calls` prüft im
  Spiel die Eingabe und das Ergebnis beider Tabellen im Arbeitsspeicher.
- Das Profil `xml` prüft zusätzlich [fünf VFS-Konfigurationen](ja2-text-ffi/README.md#vfs-priorität)
  in privaten Testprogrammen aus den Spielobjekten. Die Testdaten
  umfassen lose Dateien, ein selbst erzeugtes SLF-Archiv mit zwölf XML-Dateien
  und deutsche Teilübersetzungen. Die 13 Lader liefern je Konfiguration
  mit ihren Verbrauchern 19.927.710 Vergleichsbytes. Im Rust-Lauf
  erwartet die Probe je Konfiguration 24 vollständige Ladevorgänge und
  264 passende Rückgaben von `ja2_text_xml_load`. Die C++-Kontrolle
  muss ohne diesen Aufruf auskommen. Die Probe erfasst
  die Briefingsicherung, Versandziele, Postfacheinträge, Truppnamen,
  E-Mail-Betreffe, beide Mineralspalten im Minenfenster, die Stimmenauswahl
  und einen Ladehinweis am Aufruf des Textzeichners. Die vier Datensatzlader
  müssen je Konfiguration zusammen 217 Rust-Ereignisse und je vier
  Übernahmen liefern. Die beiden Listenlader durchlaufen zusammen 82
  Ereignisse. Briefing und Versandziele ergänzen 123 Ereignisse.
  Beim C++-Vergleich bleibt der XML-Aufrufzähler null.
  Die Probe braucht keine
  installierten Spielressourcen.
  `--vfs-reference` ergänzt den dritten Vergleich im wiederverwendbaren
  Buildpfad `reference`. Hier bleiben alle Rust-Schalter aus.
- Das Profil `unicode` prüft FileMan mit eigenen Testdateien und die
  Zwischenablage in einem privaten Xvfb ohne TCP-Zugriff. Die Prüfung
  verwendet ausschließlich Testtexte. Für [feste Namen](ja2-text-ffi/README.md#feste-namen)
  laufen die ursprünglichen Tests der 101-Profile und der statischen
  Kartenplatzierungen. Für die Textfelder in Spielständen zusätzlich
  `--save-tests` wählen.
- Das Profil `format` vergleicht die Rust-ABI mit dem ursprünglichen
  [Formatparser](playtest/host_format.cpp). Es prüft gültige und
  ungültige Zeichenfolgen ohne Zugriff auf variadische Argumente.
  Die ursprünglichen Tests der Laufzeitformatierung, der Aufrufer und
  des Schriftlayouts bleiben zusätzlich aktiv.
- ASan und UBSan instrumentieren die nativen Adapter und Tests. Zwei
  Diagnoseproben kontrollieren die Instrumentierung. LeakSanitizer ist aktiv.
  Rust-Interna bleiben außerhalb dieser Instrumentierung. Unter einer
  ptrace-Sandbox kann LeakSanitizer abbrechen. Dann ist der Lauf fehlgeschlagen.
  Für die Wiederholung eine dafür zugelassene lokale Umgebung verwenden.

## Wetterfolge und Zufallsabrufe

`python3 -B rust/parity.py events` prüft die [Wetterverteilung](ja2-event-ffi/README.md#lokale-wetterverteilung)
vor der Auswertung der CTests. Der Test zeichnet die Eingaben,
Zeitschritte, Pausenmarken, Zustände, Zufallsquelle, Abrufgrenzen,
Antworten und Folgeaktionen in ihrer tatsächlichen Reihenfolge auf.
Die Pausenmarke bezeichnet eine Testeingabe. Für die echte Uhr und
die Warteschlange gilt der [Spielvergleich](playtest/README.md#wetter-am-zweiten-spieltag).

`cpp-weather.log`, `rust-weather.log` und bei der Abnahme
`sanitizer-weather.log` enthalten pro Zeile sechs 32-Bit-Werte in
Little Endian. Die erste Zahl kennzeichnet die Zeilenart entsprechend
`Tag` in `native_weather_tests.cpp`. Bei einem Unterschied nennt der
Vergleich die erste betroffene Zeile ab 1 und beide Wertefolgen.
Die Gegenproben umfassen einen geänderten oder zusätzlichen Wurf,
vertauschte Termine, fehlende und abgeschnittene Zeilen.

Die [Tagesprognose](ja2-event-ffi/README.md#tagesprognose) verwendet
dasselbe Zeilenformat. Für `cpp-forecast.log`, `rust-forecast.log` und
`sanitizer-forecast.log` gelten die Kennungen in `native_forecast_tests.cpp`.
Jeder beobachtete Aufruf wird mit dem Zustand der beiden Tageszähler,
der Minute, dem Tonhandle und der Generatorauswahl aufgezeichnet.
Der Test prüft auch nachträglich veränderte Optionen und abgelehnte
Termine. Die [Spielprobe](playtest/README.md#tagesprognose-und-terminfolge)
prüft den eigenständigen Aufbau der Warteschlange.

Für [Sektorwetter](ja2-event-ffi/README.md#sektorwetter) enthalten
`cpp-atmosphere.log`, `rust-atmosphere.log` und `sanitizer-atmosphere.log`
die Zeilen von `native_atmosphere_tests.cpp`. Zu den Vergleichsfällen
gehören Änderungen in der Namensabfrage, im Dialog und beim Starten
oder Stoppen des Tons. `events.atmosphere_bounds` ist ein getrennter
Regressionstest. Die hierfür verwendeten ungültigen Textindizes dürfen
den ungeschützten C++-Pfad nicht erreichen.

Die [Gewitterfolge](ja2-event-ffi/README.md#gewitterfolge) ergibt
`cpp-lightning.log`, `rust-lightning.log` und `sanitizer-lightning.log`.
Die sechs Wörter je Zeile sind Kennung, Schritt, Verschachtelungstiefe
und drei Werte nach `native_lightning_tests.cpp`. Zu prüfen sind beide
Zufallsgeneratoren, der erste Takt am Uhrmaximum, Rücksprung und Überlauf,
die Grenze von 15 auf 16 Millisekunden, ein genau fälliger und ein
überfälliger Ton sowie erneute Anforderungen im Teamwechsel.
Im Spiel [denselben gespeicherten Zustand](playtest/README.md#gewitter-in-a9)
direkt nach erfolgreicher Laderückgabe verwenden. Die spätere Weganzeige
kann bereits zusätzliche Objekte in die Lichtberechnung einbringen.

Die [Lichtknoten](ja2-palette-ffi/README.md#lichtknoten) prüft
`palette` mit `cpp-tile_light.log`, `rust-tile_light.log` und im
Meilenstein mit `sanitizer-tile_light.log`. `native_tile_light_tests.cpp`
schreibt je Zeile sechs 32-Bit-Wörter in Little Endian.
Vergleiche beim Rückruf auch den Zwischenzustand und nach der Rückkehr
die Änderungen eines verschachtelten Aufrufs. Die [Probe auf A9](playtest/README.md#lichtknoten-in-a9)
hält die Reihenfolge der Renderaufrufe und aller besuchten Ebenen fest.

Zum [Grundlicht](ja2-palette-ffi/README.md#grundlicht-und-helligkeitsabfrage)
gehören `cpp-base_light.log`, `rust-base_light.log` und im Meilenstein
`sanitizer-base_light.log`. `native_base_light_tests.cpp` prüft
Ränder auf wechselnden Rastergrößen sowie die Felder vor und nach
Rückrufen. Der Vergleich umfasst 936.072 Bytes. Bei der Übernahmeprüfung
jeweils nur ein Ergebnisfeld ändern. So können sich die Änderung des
Grundwerts und die des Schattenflags nicht gegenseitig aufheben.
Die [Spielprobe](playtest/README.md#grundlicht-in-a9) umfasst auch die
Rückgaben für Felder ohne Dach.

Die [einzelnen Lichtquellen](ja2-palette-ffi/README.md#einzelne-lichtquellen)
prüft `native_light_sprite_tests.cpp` mit `cpp-light_sprite.log`,
`rust-light_sprite.log` und `sanitizer-light_sprite.log`. Das
Testprogramm beobachtet über `-finstrument-functions` Eintritt und
Rückkehr der Zeichen- und Löschfunktionen. Ihre Vorlagenzeiger sind
hier null. Darum erfasst die zusätzliche lokale Gegenprobe die
Argumente direkt am Funktionseingang. Die [Spielprobe](playtest/README.md#trupplicht-in-a9)
belegt den Aufruf mit geladener Vorlage und vergleicht die Lichtwerte
aller Knoten nach jedem Schritt.

Den [Durchlauf über die Lichtquellen](ja2-palette-ffi/README.md#neuzeichnen-und-türwechsel)
prüft `native_light_pass_tests.cpp`. Zu den 34 Fällen gehören
Änderungen an bereits besuchten und noch ausstehenden Plätzen,
Kartenmaße im Rückruf und Treffer auf allen Kanten. Alle 4.096
Plätze werden nach jedem Durchlauf verglichen. Dazu dienen
`cpp-light_pass.log`, `rust-light_pass.log` und `sanitizer-light_pass.log`.
Die zusätzliche lokale Eintrittsprobe prüft sämtliche Zeichenargumente,
darunter wechselnde Vorlagen und Lichttypen. Die [Türprobe in A9](playtest/README.md#türwechsel-in-a9)
belegt den Weg über die Strukturverwaltung.

Die [Strahlprobe](ja2-palette-ffi/README.md#lichtstrahlen)
vergleicht 672 Zeichen- und Löschaufrufe und 2.104.656 Bytes in
`cpp-light_ray.log`, `rust-light_ray.log` und `sanitizer-light_ray.log`.
`images.light_ray_guards` prüft zusätzlich 18 Grenzfälle und
41 Fehler beim Laden. Der lokale Vergleich `argumente.py` unter
`.local-build/astra-lichtstrahl-96333438/` erfasst die Positionen, Typen,
Flags, Lichtstärken und Wandentscheidungen an den echten Empfängern.
Die vier Kombinationen von `P710_RUST_PALETTE` und `P710_RUST_FILEMAN`
nutzen in `datei/matrix.py` die echte Handle-Verwaltung mit einem
synthetischen Speicherbackend. Das schließt kurze Zähler, Lesefehler,
eine gleichzeitig fehlschlagende Freigabe und ungültig gewordene
Handles ein. Der [Spielvergleich](playtest/README.md#lichtstrahlen-in-a9)
belegt den Aufruf bei eingeschaltetem Spielerlicht.

Die [Lichtvorlagen](ja2-palette-ffi/README.md#lichtvorlagen)
werden mit demselben Testprogramm geprüft. `--template-record`
erzeugt 3.190.392 Bytes für 51 Fälle bis 65.535 Knoten und Wörter.
Die vollständigen Ausgaben stehen in `cpp-light_templates.log`,
`rust-light_templates.log` und `sanitizer-light_templates.log`.
Dazu kommen die geschachtelte Platzbelegung, geänderte Namen,
Ausnahmen bei der Reservierung und bei aktivem Rust 35 ABI- und
drei Dispatch-Fälle. Der Zusatzvergleich unter
`.local-build/astra-lichtvorlage-d7b0c8d9/datei/matrix.py` prüft
alle acht Kombinationen von `P710_RUST_PALETTE`,
`P710_RUST_FILEMAN` und `P710_RUST_SCROLL` mit der echten
Projektion und der Dateiverwaltung über einem Speicherbackend.
[Die Spielprüfung](playtest/README.md#lichtvorlagen-in-a9) nutzt
die unveränderten Vorlagen im englischen Profil.

Die [Anlage von Lichtquellen](ja2-palette-ffi/README.md#anlage-von-lichtquellen)
wird im selben Testprogramm mit `--creation-record` geprüft. Es
vergleicht alle 4.096 Plätze nach jedem Schritt. Die zwölf Referenzfälle
liefern 5.352 Bytes in `cpp-light_creation.log`, `rust-light_creation.log`
und `sanitizer-light_creation.log`. Hinzu kommen zwei Schutzfälle, 19
direkte ABI-Prüfungen und sieben Prüfungen der Anbindung. Die acht
Kombinationen mit Dateiverwaltung und Projektion stehen unter
`.local-build/astra-lichtstart-5526e2c5/datei/matrix.py`.
Der [Spieltest](playtest/README.md#anlage-von-lichtquellen-in-a9)
belegt den Weg von der ersten Datei bis zur erneuten Nutzung eines Platzes.

Die [Lichtwege](ja2-palette-ffi/README.md#lichtwege) vergleichen
336 Fälle von `LightStepWallBlocked` und `LightMarchClear` in
`p710_native_light_path_tests`. Der Modus `--record` liefert
546.424 Bytes mit Quell- und Zielkoordinaten, tatsächlich abgefragten
Kartenfeldern in Reihenfolge und Ergebnis. Die Ausgaben stehen in
`cpp-light_path.log`, `rust-light_path.log` und `sanitizer-light_path.log`.
Bei aktivem Rust werden außerdem 74 ABI-Prüfungen und drei gezielte
Änderungen von Rückgaben geprüft. [Die Spielprobe](playtest/README.md#lichtwege-in-a9)
belegt den Aufruf beim Öffnen und Schließen der Tür.

## Spielstandtests

Bei Änderungen an Speicherformaten oder verwendeten Konvertierungen
`--save-tests` ergänzen. Das funktioniert auch mit `--milestone`. Die
Option baut 24 native Testziele und prüft mit CTest die vollständige
Gruppe `saves.*` einschließlich der drei Quellprüfungen in beiden regulären
Varianten. Der Sanitizer bleibt auf die gewählte Funktionsgruppe begrenzt.

Die Referenz auf `d7cad02a` lief mit allen zwölf Rust-Schaltern aus.
Der Bericht liegt in `.local-build/current-dev/reports/20261214T231315.584006Z/`.
Die 27 nach Namen sortierten Ausgaben ergeben als kompaktes JSON die
SHA-256 `184bdd1231c6899fe27a51e2c61871447954aa5960d8d0d575536ac351d86b8f`.
Die ältere JUnit-Datei des Layouttests endete nach 1.024 Bytes.
Der vollständige Vergleich enthält auch die letzte Zeile mit 2.290
Prüfungen. Zusätzliche, fehlende und doppelte Tests sowie gekürzte oder
veränderte Ausgaben lassen ihn scheitern.

Die 27 Tests und erfolgreiche Kreuzladungen belegen für sich keine sichere
Übergabe des gesamten Spielstands. Die folgenden Abnahmen stehen noch aus.
Nur isolierte Profile und Testkopien verwenden. Nutzerspielstände bleiben
unangetastet. Pfade beziehen sich auf den rekonstruierten Enginebaum.

### Unterbrochenes Speichern

Für [F01](ZIEL.md#f01-sicheres-ersetzen-eines-spielstands) den Weg von
`Ja2/SaveLoadScreen.cpp` über `SaveGame` in `Ja2/SaveLoadGame.cpp` und
`SaveInventoryPoolQ` in `Strategic/Map Screen Interface Map Inventory.cpp`
bis zum VFS verfolgen. Der bisherige Ablauf löscht die alte Hauptdatei vor
dem Öffnen der neuen und ersetzt die optionale Begleitdatei separat.
`FileClose` in `sgp/FileManIO.cpp` liefert keinen Abschlussstatus.
Alle Schreib-, Abschluss- und Fehlerpfade einschließlich der Rückkehr vor
der gemeinsamen Fehlerbehandlung erfassen. Sichtbarkeit und Beständigkeit
auf dem tatsächlichen Profildateisystem getrennt nachweisen.

Den ersten Abbruch im privaten Profil mit aktivem Inventarpool nach
`SaveInventoryPoolQ` und vor dem Öffnen der Hauptdatei setzen. Im
F10-Baum löscht `Ja2/SaveLoadGame.cpp` in Zeile 5316 zuerst die alte
Hauptdatei. Die Zeilen 5324–5328 trennen die beiden Schreibvorgänge.
`Strategic/Map Screen Interface Map Inventory.cpp` ersetzt in den
Zeilen 4030–4034 die Datei mit angehängtem `.IPQ`. Vor dem Umbau
den C++-Stand mit allen Rust-Schaltern aus samt Linkeingaben sichern
und nach [F03](ZIEL.md#f03-unabhängige-originalreferenz) prüfen.

Beim ersten Speichern einen gültigen Platz ohne Vorgänger erwarten. Dann
mit B als aktuellem Stand und A als Rückfall den Ersatz durch C vor und nach
jedem Übergabepunkt unterbrechen. In einem neuen Prozess beide Generationen
einschließlich der Anwesenheit oder Abwesenheit ihrer `.IPQ` prüfen.

| Ergebnis des Wechsels | Aktuell | Rückfall |
|---|---|---|
| Vor dem verbindlichen Wechsel oder bei abgewiesenem Ersatz | B | A |
| Nach dem verbindlichen Wechsel | C | B |

Alle Kombinationen mit und ohne `.IPQ` prüfen, insbesondere beide Wechsel
zwischen Anwesenheit und Fehlen. Platzmangel, Kurzschreiben, Abschlussfehler
und eine beschädigte Generation einbeziehen. Kein Mischpaar, keine veraltete
Begleitdatei, kein Verlust eines intakten Rückfalls und keine Änderung
anderer Plätze. Wiederhergestellte Stände mit bisherigem C++-Leser und Port
laden und anhand unterscheidbarer Spielzustände prüfen.

### Abgelehntes Laden

Für [F02](ZIEL.md#f02-geschützte-übernahme-beim-laden) den Zustand vor
`LoadSavedGame` sichern. Der bisherige Weg ruft bereits vor dem Öffnen
`TrashWorld`, `ShutdownStrategicLayer` und `InitTacticalSave(TRUE)` auf.
Letzteres ruft in `Tactical/Tactical Save.cpp` schon `EraseDirectory(MAPS_DIR)` auf.
`LoadInventoryPoolQ` kommt erst spät hinzu. Neben den einzelnen Lesern
des [früheren Prüfstands](../docs/STATUS.md#source-changes) auch alle
globalen Wirkungen bis zur endgültigen Übernahme erfassen.

Als ersten Fall nach dem Laden von A nur das Öffnen des zweiten
Spielstands im privaten Profil scheitern lassen. Im F10-Baum stehen die
Eingriffe in `Ja2/SaveLoadGame.cpp` in den Zeilen 6395–6411 vor dem Öffnen
in Zeile 6423. Die Begleitdatei folgt in Zeile 8300. Nach der Ablehnung
einen Kartenfilter in A umschalten, das angezeigte Ergebnis mit einer
ungestörten Kontrollpartie vergleichen und denselben Spielstand nach
Aufhebung des Lesefehlers erneut laden.

Partie A laden. Im selben Prozess eine nicht zugängliche Datei, einen
fehlerhaften späten Abschnitt und einen fehlenden Mod-Verweis jeweils
ablehnen lassen. Nach jedem Versuch Welt, temporäre Karten, Dialoge,
Uhr, Flags, Rückrufe und Ressourcen mit A vergleichen und eine vorab
festgelegte Spielaktion mit erwartetem Folgezustand ausführen. Anschließend
erneut erfolgreich laden. Ältere, unabhängig erzeugte C++-Spielstände und
aktuelle Kreuzladungen in beiden Richtungen einbeziehen.

## Native Gegenprobe für UpdateCountdown

Der native Test `clock.original_gameplay_core` enthält die Eingabe
`(10, 100)` in seiner Matrix. Auf Audiostand W verglich
`.local-build/astra-position-e702d296/abnahme-W-153353/countdown.py`
zusätzlich die Timer-Objekte aus den beiden Debug-Spiellinks. Im
Referenzobjekt fehlten `P710_RUST_GAME_TIMER` und Rust-Verweise.
Im Rust-Lauf kam genau ein erfolgreicher Aufruf von
`ja2_game_timer_update_countdown` an. Beide Aufrufer erhielten
`(counter, time_left, notify) = (0, 0, false)`. Nur `time_left` der
Ergebniskopie auf 100 zu setzen ließ genau diesen Vergleich scheitern.
Die unveränderten Ergebnisse stimmten anschließend wieder überein.
`countdown.json` enthält Compileroptionen und Prüfsummen.

Ein späterer Kani-Pilot braucht eine eigene Freigabe. Dann den reinen
Rust-Kern mit einer unabhängig aus dem C++-Original abgeleiteten Regel
vergleichen. Nach beiden Berechnungen auf demselben Pfad mit
`kani::cover!` die Erreichbarkeit belegen. Unerreichbare oder abgebrochene
Fälle bleiben offen. Der Modellnachweis umfasst weder ABI noch C++-Aufrufer.

## Timer-Fristen

Schon `python3 -B rust/parity.py timer` linkt eine
[Grenzprobe](playtest/timer_wait.cpp) mit dem jeweiligen Timer-Objekt.
Sie vergleicht 1.300.061 Wartezeiten und Folgefristen jeweils mit einer
unabhängigen Rechnung aus vorzeichenlosen Abständen. Der Digest ist
`0x9e12337bd6125529`. Der Rust-Lauf zählt eine erfolgreiche Rückgabe
je Aufruf. Er prüft auch den Übergang von `DecideTick` zu `NextWait` über
die Grenze des 64-Bit-Zählers. Eine manipulierte Rückgabe mit der alten
Wartezeit 125 und der Folgefrist 119 muss genau an diesem Übergang
scheitern. Die [vier Rust-Sonderfälle](ja2-clock-ffi/README.md#fristen-beim-überlauf)
bleiben außerhalb der C++-Matrix.

## Timer-Verbraucher

`python3 rust/parity.py timer --milestone` ruft nach dem Spielbuild
den [privaten Testlink](game_probe.py) auf. Er übernimmt die Linkeingaben
aus Ninja und die Compileroptionen des Timer-Objekts. Nur in einer Kopie
macht `objcopy` die lokale Funktion `ApplyPulse` zugänglich. Der Helfer
prüft Maschinencode und Relokationen und ersetzt den Programmeinstieg
für die [Probe](playtest/timer.cpp). Die Spielobjekte bleiben unverändert.

Sieben bereits angenommene Pulse prüfen je Variante 374 Bedingungen.
Der Vergleich umfasst die beiden Uhren, Pause, Standard-, Spezial- und
Soldatenzähler und einen einmaligen Callback bei Spieluhr 130. Die 1.580
Zustandsbytes müssen sowohl untereinander als auch mit dem geprüften
SHA-256-Wert übereinstimmen. Der Rust-Lauf zählt sieben `AcceptedTick`,
sieben `AdvanceClocks` und 203 Countdown-Aufrufe. Die Gegenprobe verändert
genau einen Countdown von 15 auf 16. Nur der erwartete Fehler an
`TOVERHEAD` mit Exitcode 1 bestätigt die Wirksamkeit des Vergleichs.
Worker, SDL, Überlauf und `NextWait` bleiben außerhalb dieser Probe.

## Messung am Timer-Wechsel

Am 14. Dezember 2026 wurden die beiden gepinnten Enginebäume und die
zugehörigen Rust-Quellen aus `6a08e80` und `01220f8` in separaten lokalen
Arbeitsverzeichnissen geprüft. Der Build umfasste das Spiel mit aktivierten
Rust-Schaltern sowie die beiden Clock-Testziele mit Clang 23, Debug und
zwölf parallelen Ninja-Aufträgen. Der Wechsel erhielt 1.892 von 1.896
Quellzeitstempeln.

| Build von `01220f8` | Aktualisierte native Objekte | Konfiguration und Build |
| --- | ---: | ---: |
| Frisches Verzeichnis | 638 | 25,319 s |
| Wechsel vom Vorgänger im selben Verzeichnis | 5 | 3,242 s |
| Wiederholung ohne Änderung | 0 | 0,242 s |

Alle drei Varianten bestanden die fünf Clock-Tests und den Hilfeaufruf.
Die Zeiten sind Einzelmessungen für diesen Build. Rekonstruktion,
Testausführung und die übrige Abnahme sind darin nicht enthalten.
Die lokalen Rohdaten liegen in
`.local-build/current-dev/reports/20261214-wechsel/ergebnisse.json`.

Eine separate Abnahme von `fd994a8` mit `timer --milestone` benötigte im
frischen lokalen Klon 59,324 s und bei identischer Wiederholung 4,068 s.
Beim zweiten Lauf änderte sich in keinem der vier Buildverzeichnisse ein
natives Objekt. Beide Läufe verwendeten dieselben lokalen Abhängigkeiten.
Die Git-Regel für `.local-build/current-dev/` hält die Ergebnisse auch in
frischen Klonen aus der Liste unversionierter Dateien heraus.

## Berichte und Erweiterung

Jeder gestartete Vergleich hat ein eigenes Verzeichnis unter
`.local-build/current-dev/reports/<UTC-Zeit>/`. `BERICHT.md` zeigt Ergebnis,
Grenzen und Zeiten. `bericht.json` enthält die Befehle, den Git-Stand,
Prüfsummen, direkte Rust-Verweise und die Testauswahl. Daneben liegen XML
und Einzelprotokolle. Die Symbolprotokolle enthalten die geprüften
`ja2_*`-Funktionen. Die Anzahl aktualisierter nativer Objekte beruht auf
den Ausgaben aus `compile_commands.json`. Sie misst weder die Rust-Kompilation
noch die Zeit für das Linken.

Für eine weitere Gruppe zuerst unabhängige Referenzausgaben, Schalter,
Adapter und Dispatch-Prüfung festlegen. Diese in `PROFILES` ergänzen und
die passenden Cargo-Pakete und Meilensteintests auswählen. Für Gruppen mit
einer eigenen Bibliothek auch die erwarteten Header pro Variante anpassen.
Gegenproben ohne Engine-Build laufen mit
`python3 -B -m unittest discover -s rust -p test_parity.py -v`.
Spielabläufe und Kompatibilität bleiben eigene [Abschlusskriterien](ZIEL.md).
