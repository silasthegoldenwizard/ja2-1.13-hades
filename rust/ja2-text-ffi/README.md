# Text zwischen Rust und C++

Die Textregeln liegen in [ja2-formats](../ja2-formats/src/lib.rs).
Die [Textschnittstelle](src/lib.rs) und die [Schriftfunktionen](src/font_ffi.rs)
verbinden sie über die C-ABI mit dem Spiel.

## Welches Profil passt?

| Aufgabe | Profil für `parity.py` | CMake-Schalter |
| --- | --- | --- |
| [Glyphen, Farben und Schriftmaße](NACHWEISE-20261216.md#bitmapschriften) | `font` | `P710_RUST_FONT` |
| [Formatzeichenketten](NACHWEISE-20261216.md#formatzeichenketten) | `format` | `P710_RUST_NATIVE_FORMAT` |
| [UTF-8, Wide-Zeichen und Spielstände](NACHWEISE-20261216.md#native-textkonvertierung) | `unicode` | `P710_RUST_NATIVE_TEXT` |
| [EDT-Dateien](NACHWEISE-20261216.md#edt-textdekoder) | `edt` | `P710_RUST_ENCRYPTED_TEXT` |
| [13 XML-Textlader](NACHWEISE-20261216.md#xml-textlader) | `xml` | `P710_RUST_XML_TEXT` |

## Tests starten

Vom Projektstamm aus kannst du die Rust-Schnittstelle direkt testen.

```sh
cargo test --manifest-path rust/Cargo.toml --locked -p ja2_text_ffi
```

In der [vorbereiteten Entwicklungsumgebung](../PARITAET.md#voraussetzungen-und-wiederverwendung)
prüft der erste Befehl die Konvertierungen. Der zweite vergleicht zusätzlich
die Dateiauswahl der XML-Lader mit dem reinen C++-Build.

```sh
python3 -B rust/parity.py unicode
python3 -B rust/parity.py xml --milestone --vfs-reference
```

## Worauf es an der Schnittstelle ankommt

- UTF-8-Längen zählen Bytes. Ein gültiges natives `wchar_t` enthält auf
  Linux x86-64 einen Unicode-Skalarwert in vier Bytes.
- Bei E-Mail-Betreff und Kartenmeldungen zählen die Längenpräfixe im
  Spielstand UTF-16LE-Bytes einschließlich Abschlussnull. Eine fehlende
  Kartenmeldung hat Länge null, eine leere hat zwei Bytes.
- Bei XML bestimmt Rust die nächste Ladeaktion. C++ öffnet die Datei über
  FileMan und das virtuelle Dateisystem, verwaltet Puffer und Expat-Parser
  und schreibt die Ergebnisse in die Spieltabellen.

## Nachweise vom 16. Dezember 2026

[Alle Textvergleiche und Spielbelege](NACHWEISE-20261216.md)

<details>
<summary>Bitmapschriften und Formate</summary>

- <a name="bitmapschriften"></a>[Bitmapschriften](NACHWEISE-20261216.md#bitmapschriften)
- <a name="bitmapglyphen"></a>[Bitmapglyphen](NACHWEISE-20261216.md#bitmapglyphen)
- <a name="farbcodes-und-hilfetexte"></a>[Farbcodes und Hilfetexte](NACHWEISE-20261216.md#farbcodes-und-hilfetexte)
- <a name="hilfefenster"></a>[Hilfefenster](NACHWEISE-20261216.md#hilfefenster)
- <a name="formatzeichenketten"></a>[Formatzeichenketten](NACHWEISE-20261216.md#formatzeichenketten)

</details>

<details>
<summary>Unicode, Spielstände und EDT</summary>

- <a name="native-textkonvertierung"></a>[Native Textkonvertierung](NACHWEISE-20261216.md#native-textkonvertierung)
- <a name="vergleich-der-nativen-konvertierungen"></a>[Vergleich der nativen Konvertierungen](NACHWEISE-20261216.md#vergleich-der-nativen-konvertierungen)
- <a name="utf-16le-in-spielständen"></a>[UTF-16LE in Spielständen](NACHWEISE-20261216.md#utf-16le-in-spielständen)
- <a name="feste-namen"></a>[Feste Namen](NACHWEISE-20261216.md#feste-namen)
- <a name="edt-textdekoder"></a>[EDT-Textdekoder](NACHWEISE-20261216.md#edt-textdekoder)
- <a name="engine-parität"></a>[Engine-Parität](NACHWEISE-20261216.md#engine-parität)
- <a name="sichtbarer-edt-titel"></a>[Sichtbarer EDT-Titel](NACHWEISE-20261216.md#sichtbarer-edt-titel)

</details>

<details>
<summary>XML-Schemata, Fehler und Ladeablauf</summary>

- <a name="xml-textlader"></a>[XML-Textlader](NACHWEISE-20261216.md#xml-textlader)
- <a name="absender-und-logbuch"></a>[Absender und Logbuch](NACHWEISE-20261216.md#absender-und-logbuch)
- <a name="merc-post-und-mineralien"></a>[MERC-Post und Mineralien](NACHWEISE-20261216.md#merc-post-und-mineralien)
- <a name="vier-datensatzlader"></a>[Vier Datensatzlader](NACHWEISE-20261216.md#vier-datensatzlader)
- <a name="e-mail-und-truppnamen"></a>[E-Mail und Truppnamen](NACHWEISE-20261216.md#e-mail-und-truppnamen)
- <a name="briefing-und-versandziele"></a>[Briefing und Versandziele](NACHWEISE-20261216.md#briefing-und-versandziele)
- <a name="allgemeine-übergänge-bei-unbekannter-briefingkapazität"></a>[Allgemeine Übergänge bei unbekannter Briefingkapazität](NACHWEISE-20261216.md#allgemeine-übergänge-bei-unbekannter-briefingkapazität)
- <a name="dateizugriff-und-parserfehler"></a>[Dateizugriff und Parserfehler](NACHWEISE-20261216.md#dateizugriff-und-parserfehler)
- <a name="größen-und-ressourcen"></a>[Größen und Ressourcen](NACHWEISE-20261216.md#größen-und-ressourcen)
- <a name="ladeablauf-in-rust"></a>[Ladeablauf in Rust](NACHWEISE-20261216.md#ladeablauf-in-rust)

</details>

<details>
<summary>Sprachwahl, Tabellen und XML-Spieltests</summary>

- <a name="porträts-und-archiv-nach-dem-laden"></a>[Porträts und Archiv nach dem Laden](NACHWEISE-20261216.md#porträts-und-archiv-nach-dem-laden)
- <a name="auswahl-der-spielsprache"></a>[Auswahl der Spielsprache](NACHWEISE-20261216.md#auswahl-der-spielsprache)
- <a name="vergleich-mit-den-c-ladern"></a>[Vergleich mit den C++-Ladern](NACHWEISE-20261216.md#vergleich-mit-den-c-ladern)
- <a name="drei-paartabellen-im-spiel"></a>[Drei Paartabellen im Spiel](NACHWEISE-20261216.md#drei-paartabellen-im-spiel)
- <a name="tabellen-im-spiel"></a>[Tabellen im Spiel](NACHWEISE-20261216.md#tabellen-im-spiel)
- <a name="vier-lader-für-kartendaten"></a>[Vier Lader für Kartendaten](NACHWEISE-20261216.md#vier-lader-für-kartendaten)
- <a name="sieben-weitere-textlader"></a>[Sieben weitere Textlader](NACHWEISE-20261216.md#sieben-weitere-textlader)
- <a name="sieben-lader-im-kampagnenstart"></a>[Sieben Lader im Kampagnenstart](NACHWEISE-20261216.md#sieben-lader-im-kampagnenstart)
- <a name="abnahme-der-ersten-beiden-xml-lader"></a>[Abnahme der ersten beiden XML-Lader](NACHWEISE-20261216.md#abnahme-der-ersten-beiden-xml-lader)
- <a name="spielpfad-bis-zum-laptop"></a>[Spielpfad bis zum Laptop](NACHWEISE-20261216.md#spielpfad-bis-zum-laptop)
- <a name="vfs-priorität"></a>[VFS-Priorität](NACHWEISE-20261216.md#vfs-priorität)

</details>
