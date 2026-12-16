# Textverarbeitung über die C-ABI

Die Bibliothek hat getrennt schaltbare Pfade für [EDT](#edt-textdekoder),
[XML](#xml-textlader), [Unicode](#native-textkonvertierung),
[Bitmapschriften](#bitmapschriften) und
[Formatzeichenketten](#formatzeichenketten).
Alle verwenden den reinen Rust-Code aus
[`ja2-formats`](../ja2-formats/src/lib.rs).

## Bitmapschriften

`P710_RUST_FONT` verbindet [die beiden C++-Adapter](../../patches/rust-font-b465.patch)
mit dem [Rust-Kern](../ja2-formats/src/font.rs) und der [C-ABI](src/font_ffi.rs).
Die englische Zeichentabelle enthält 229 zugewiesene Werte und 26 Nullen.
Rust erstellt beim Laden aus der jeweiligen Tabelle einen Index für alle
65.536 Codes. Der erste passende Eintrag gewinnt. So trifft die Null
in der englischen Tabelle auf Index 229, unbekannte Zeichen auf Index 0.

`StringPixLength`, `StringNPixLength` und `SubstringPixLength` verwenden
die Breiten der jeweils aktiven Glyphen. Nur der letzte Aufruf kann
die abschließende Null als Zeichen mitzählen. Die Breite einer Glyphe
enthält ihren vorzeichenbehafteten horizontalen Versatz. Die Summe
sättigt bei 32.767. Rust liest ausschließlich Breite und Versatz der
benötigten Einträge. C++ prüft Größe und Feldpositionen der nativen
Struktur beim Kompilieren. Zentrierung und Rechtsausrichtung behalten
die bisherige Ganzzahldivision bei. Besitz, Auswahl und Messung von
Ersatzschriften bleiben in C++.

`python3 -B rust/parity.py font` prüft die Tabelle, eigene Übersetzungen,
Extremwerte, inklusive Teiltexte, ungültige Bereiche und die Reihenfolge
bei identischen Ausgabezeigern. Auch die unveränderten C++-Objekte des
Vorgängers ergaben für 70.648 Prüfungen den Digest `a15de7b62babaf72`.
Dazu kommen 92 Layoutprüfungen, 159 zur Ersatzschrift und 3.685 zu
Hilfetexten. Je 15 ABI- und Weiterleitungsprüfungen kontrollieren unter
anderem Ablehnungen und die tatsächliche Übernahme veränderter Ergebnisse.
Lokale Berichte liegen unter `.local-build/current-dev/reports/` in
`20261215T043946.505345Z` und `20261215T044230.754899Z`.

### Bitmapglyphen

Derselbe Schalter aktiviert die [Glyphenausgabe](../../patches/rust-font-glyph-b465.patch).
Der [gemeinsame ETRLE-Leser](../ja2-formats/src/stci.rs) liefert dem
[Schriftkern](../ja2-formats/src/font/glyph.rs) zusätzlich die transparenten
Abschnitte. Lauf `0x80` verbraucht ein Steuerbyte und keine Spalte.
Bytes nach dem letzten Zeilenende bleiben unberührt.

Beim Laden prüft Rust alle Glyphen. Vor der Flächensperre prüft es die
gesamte Zeichenfolge und vor dem ersten Schreiben nochmals die aktuellen
Daten und das Ziel. `LockedNativeSurfaceView` liefert die Kapazität eines
gesperrten RGB565-Puffers. Die [temporären Hilfeflächen](../../patches/rust-help-glyphs-b465.patch)
reichen die Größe ihrer eigenen Vektoren direkt weiter. Bei passendem
Zeilenabstand zeichnet Rust in beide Arten von Puffern. Für unbekannte Rohpuffer und mögliche Überlappungen mit
Eingaben zeichnet C++ weiter. Eine ungültige Anfrage löst keine erneute
Ausgabe aus.

Die Palette wird nur an sichtbaren, tatsächlich verwendeten Indizes
gelesen. Im Farbmodus ist Index null ein Farbwert. Im einfarbigen Modus
verwenden Null und transparente Läufe die Hintergrundfarbe, Index eins
die Schattenfarbe. Hintergrund und Schatten mit Wert null werden
ausgelassen. Eine Vordergrundfarbe null wird geschrieben. Der Stift
rückt mit dem vorzeichenbehafteten Versatz weiter. Das kann bei
negativem Versatz von der gemessenen Breite abweichen.

Das Profil `font` vergleicht 2.880 Ausgabevarianten mit dem Rohpufferweg,
einschließlich Zeilenfüllung, Schutzbytes, Clipping und Umbruch. Dazu
kommen Farbcodes und abgebrochene Folgedaten. Die 403.321 Prüfungen
lieferten mit den unveränderten C++-Objekten und beiden integrierten
Varianten den Digest `9a73031461f67ab8`. Weitere 20 ABI-Prüfungen und
33 Prüfungen des Aufrufwegs decken unter anderem kurze Paletten,
abgelehnte Schriften und veränderte Rust-Farben ab. Lokale Berichte
liegen unter `.local-build/current-dev/reports/` in
`20261215T044954.302075Z` und `20261215T045154.100843Z`.

### Farbcodes und Hilfetexte

`P710_RUST_FONT` schaltet auch die [Steuerzeichen](../../patches/rust-font-text-b465.patch)
auf die [Rust-Auswertung](../ja2-formats/src/font/markup.rs) um.
Bei `mprintf_coded` und `mprintf_buffer_coded` verbraucht Zeichen 180 den
nächsten Wert als acht Bit breiten Farbindex. Zeichen 181 stellt die
ursprüngliche Farbe wieder her. Ein abschließender vollständiger
Farbwechsel gilt auch ohne nachfolgendes Zeichen. Fehlt der Index,
bleiben Fläche und aktive Farbe unverändert. C++ formatiert den Text,
liest die Palette und behält den bisherigen Pfad für Ersatzschriften.

Für Hilfetexte gruppiert Rust normal und fett gesetzte Abschnitte,
bestimmt die Zeilen und setzt bei Platzmangel Auslassungspunkte.
`|` vor einem Zeichen aktiviert Fettdruck. Benachbarte markierte
Zeichen gehören zum selben Abschnitt. Eine leere markierte Zeile
kann den Fettdruck auf die Folgezeile übertragen. C++ misst die
Abschnitte mit der tatsächlich gewählten Schrift und veröffentlicht
das Layout erst nach vollständigem Erfolg.

`python3 -B rust/parity.py font` vergleicht 109.225 Kombinationen
von Hilfetext und Bildschirmhöhe sowie 3.906 Farbcodefolgen. Die
121.605 Prüfungen einschließlich Grenzfällen ergaben auch mit
den unveränderten C++-Objekten den Digest `fec44e637b02ec31`.
Je 19 ABI- und Weiterleitungsprüfungen decken zu kurze Ausgaben,
Überlappungen und gezielt veränderte Rust-Ergebnisse ab. Die
ursprünglichen 3.685 Hilfetextprüfungen enthalten auch skalierte
Schriften und die Ausgabe in eine echte RGB565-Fläche.

### Hilfefenster

Für Bitmap- und skalierte Schrift berechnet [Rust](../ja2-formats/src/font/panel.rs)
die Position und Größe der [Hilfefenster](../../patches/rust-help-panel-b465.patch)
unter `P710_RUST_FONT`. Die rechte und untere Kante lösen bereits bei
Gleichheit mit dem Bildschirmrand eine Korrektur aus. Der helle Rahmen
überdeckt den dunklen an den Schnittpunkten. Innere Pixel durchlaufen
die aktuelle Schattentabelle zweimal. C++ behält die Flächensperre,
beide Momentaufnahmen, die Schriftwahl und die Veröffentlichung.

Beim Ausblenden setzt Rust nur Pixel zurück, die noch den Wert aus
der gezeichneten Momentaufnahme haben. Eine Änderung mit exakt demselben
Farbwert ist wie in C++ nicht unterscheidbar. Bei Ablehnung bleibt
die Sicherung für die nächste Wiederherstellung verfügbar. Zeilenabstand,
Kapazität, Rechteckgrenzen und Überlappungen mit den beiden Schnappschüssen
werden vor der ersten Änderung geprüft.

Das Profil `font` prüft 25 Positionen mit je fünf Texten, nachträglich
veränderten Pixeln und zweimaligem Wiederherstellen. Die 1.635 Prüfungen
ergaben auch auf den unveränderten C++-Objekten den Digest
`68cc8ed6e95fed0e`. Dazu kommen 20 ABI-Prüfungen und 33 Prüfungen
der Weiterleitung, etwa mit absichtlich geänderter Position und
Rahmenfarbe oder abgelehnter Wiederherstellung. Die 250 Prüfungen
zur WinFont-Anbindung laufen im selben Profil.
Beim [Postsymbol](../playtest/README.md#hilfe-am-postsymbol) prüft der Spieltest
auch die gezeichnete Fläche und die Wiederherstellung des Hintergrunds.

## Formatzeichenketten

Der [Engine-Patch](../../patches/rust-native-format-b465.patch)
schaltet in `sgp/NativeFormat.cpp` mit `P710_RUST_NATIVE_FORMAT`
die Übersetzung der Formatangaben für `VFormatWide` und `VFormatNarrow`
um. Der [Rust-Parser](../ja2-formats/src/native_format.rs) verarbeitet
unveränderte Einheiten von einem oder vier Bytes in nativer Bytefolge.
Auch Zeichen außerhalb von Unicode bleiben als Literale erhalten.
Die erste Null beendet das Format.

Die Windows-Konventionen für `%s`, `%S`, `%c` und `%C` hängen von der
Breite des Formats ab. Ein ausdrückliches `h` oder `l` hat Vorrang.
Die Regeln für Ganzzahlen, Gleitkomma, Zeiger, Breite, Genauigkeit und
das unmittelbare `%%` entsprechen dem bisherigen Parser. Ein unbekannter
oder abgebrochener Platzhalter macht das gesamte Format ungültig.
Der C++-Adapter behält die variadischen Argumente, die Ausgabe durch die
Laufzeitbibliothek, die Spracheinstellungen und die Fehlerbehandlung.

`ja2_text_host_format` verwendet `size_t` für Quelllänge, Zeichenbreite,
Zielkapazität und Ergebnislänge. Alle Längen zählen Zeicheneinheiten
ohne Abschlussnull. Der Quellbereich muss initialisiert sein. Eine
Abfrage mit Nullzeiger und Kapazität null liefert die benötigte Länge.
Der zweite Aufruf erhält einen separaten Puffer. Überlappungen der
benötigten Bereiche und zu kleine Ziele werden vor dem Schreiben
abgelehnt. Die Größenabfrage analysiert die Quelle einmal. Der
Schreibaufruf prüft sie erneut und schreibt im dritten Durchlauf
direkt in den reservierten C++-String. Eine zusätzliche Rust-Allokation
entfällt. Auch bei leerer Ausgabe muss die zweite Antwort zur Abfrage
passen.

Die native Matrix vergleicht 733 Fälle mit 736 Prüfungen und dem
Digest `0x77577f9568fc9d1b`. Sechs weitere Prüfungen mit zehn
ABI-Aufrufen kontrollieren die Übernahme eines geänderten Ergebnisses,
Fehler und widersprüchliche Längen. Die Prüfung unzulässiger Formate
testet zuerst den Parser, bevor sie die variadische Schnittstelle
ohne Argumente aufruft.

`python3 -B rust/parity.py format --milestone` vergleicht zusätzlich
die ABI mit der unveränderten Grammatik aus `b4652956`. Der
[Direktvergleich](../playtest/host_format.cpp) umfasst 128.066 Fälle,
davon 14.783 Erfolge und 113.283 Ablehnungen. Er prüft für alle
14.779 nichtleeren Ausgaben zusätzlich ein zu kleines Ziel. Er
vergleicht die vollständigen Ausgaben und die unveränderten Randbytes.
Die Gegenprobe verändert ein Ausgabezeichen.

Die [Paritätsprüfung](../PARITAET.md) auf Baum `309fd4ca` bestand
26 CTests in der C++-Variante, 27 in der Rust-Variante, acht im
Formatvergleich und acht im C++-Sanitizer-Build. 198 Rust-Tests, zwei
separate Fixture-Tests und 60 Prüfungen der Helfer bestanden ebenfalls.
Der Bericht liegt in
`.local-build/current-dev/reports/20261215T004130.005810Z/BERICHT.md`.
Ein zusätzlicher Release-Build mit ausschließlich
`P710_RUST_NATIVE_FORMAT=ON` bestand die drei nativen Formatprüfungen.

Im englischen Spiel erreichten 60 schmale Dateipfade die Händlerlader
und sechs breite Minenbeschriftungen die Breitenmessung. Hinzu kam der
breite Mailtitel im Laptop. Einschließlich der sechs inneren Aufrufe
von `VFormatWide` stimmten 73 Rückgaben und 4.047 Ausgabebytes überein.
Der Beobachter zählte 134 erfolgreiche ABI-Aufrufe in der Rust-Variante
und keinen in der C++-Kontrolle. Eine separate synthetische Eingabe
erreichte den Diagnosezweig von `LineWrap` mit `FormatNarrow` und
ergab 158 gleiche Bytes. Die Prüfung umfasst die Übergabe der Texte
an ihre Verbraucher. Leere Formate prüft die native Matrix.
Der lokale Nachweis liegt in `.local-build/astra-format-sol/final/PRUEFUNG.md`.

## Native Textkonvertierung

Auf Linux x86-64 entsprechen die vier Bytes eines `wchar_t` einem
Unicode-Skalarwert in nativer Bytefolge. Der
[Engine-Patch](../../patches/rust-native-text-b465.patch) schaltet
`sgp::Utf8ToNativeWide` und `sgp::NativeWideToUtf8` mit
`P710_RUST_NATIVE_TEXT` gemeinsam um. Der Schalter ist standardmäßig aus.

| Export | Eingabelänge | Zielkapazität und Ergebnislänge |
| --- | --- | --- |
| `ja2_text_utf8_to_native_wide` | UTF-8-Bytes | Wide-Zeichen |
| `ja2_text_native_wide_to_utf8` | Wide-Zeichen | UTF-8-Bytes |

Der C++-Adapter bestimmt für Länge `-1` die Quelllänge bis zur ersten
Null und verlangt eine Abschlussnull im Ergebnis. Bei positiver Länge
bleiben eingebettete Nullen erhalten. Der Aufrufer kann die benötigte
Länge mit Nullzeiger und Kapazität null abfragen. Die Eingabe muss
vollständig initialisiert und lesbar sein, das Ziel für den angegebenen
Umfang beschreibbar. Bei überlappenden Puffern übernimmt C++.

Der [Rust-Kern](../ja2-formats/src/native_text.rs) validiert alle Zeichen
und berechnet die Ergebnisgröße einschließlich einer angeforderten
Abschlussnull. Er begrenzt sie auf `INT_MAX` und reserviert den nötigen
Speicher mit `try_reserve_exact`. Die ABI prüft die Bytebereiche und
kopiert erst nach erfolgreicher Konvertierung in den Zielpuffer. Der
Puffer darf vor dem Schreiben uninitialisiert sein. Ungültige Eingaben
und zu kleine Ziele ergeben in C++ null und lassen das Ziel unverändert.
`Utf8FieldToNativeWide` leert das Ziel bereits vor dem Aufruf und behält
seine eigene C++-Feldlogik.

### Vergleich der nativen Konvertierungen

`python3 -B rust/parity.py unicode --milestone --save-tests` vergleicht
die beiden Richtungen für alle 1.112.064 gültigen Unicode-Skalarwerte,
überprüft die Randbereiche der Puffer und kontrolliert manipulierte
Rückgaben sowie beide Aliasfälle. Die 54 gemeinsamen Prüfungen ergeben
den Digest `0xe4d67d0f8809e7c3`. Der Rust-Dispatch ergänzt sechs Prüfungen.

Der erste Stand auf `7b800f4a` bestand 46 C++-, 47 Rust-, acht Format- und vier
Sanitizer-CTests sowie 174 Rust-Tests, zwei separate Fixture-Tests und
45 Gegenproben. Darunter sind 139 Prüfungen an der privaten Zwischenablage,
80 an Dateioperationen sowie die [27 Spielstandtests](../PARITAET.md#spielstandtests)
je Variante. Der lokale Bericht liegt unter
`.local-build/current-dev/reports/20261214T232232.123840Z/BERICHT.md`.

Der vorangegangene Baum `689dca6c` unterscheidet sich nur in
`native_text_tests.cpp`. Die SHA-256-Werte beider Debug-Spielprogramme
stimmen jeweils mit denen des Spieltests `20261214T232113.068274Z`
überein. Alle sechs Speicher- und Ladezyklen und das wechselseitige
Laden in zwei neuen Prozessen gelangen.

Die unabhängige Probe mit privaten Linkkopien beobachtete beim englischen
Kampagnenstart 19.794 UTF-8-Konvertierungen je Variante. Die 19.788 Erfolge
lieferten bytegleiche Ergebnisse. Sechs zu kleine Ziele führten in beiden
Varianten zur Rückgabe null. Ein ASCII-Text im Beschreibungsfeld erreichte
beim Einfügen und Kopieren beide Konvertierungen mit je einer Größenabfrage
und einem Schreibaufruf. Beim Speichern und Laden stimmten fünf Betreffzeilen
und zwei Kartenmeldungen bytegenau überein. Die UTF-16LE-Helfer verwendeten
hier noch die UTF-8-Zwischenstufe. Der lokale Bericht liegt unter
`.local-build/astra-unicode-sol/PRUEFUNG.md`.

Die Aufrufer müssen terminierte Quellen und gültige Längen liefern sowie
die Rückgabe vor dem Lesen eines Ziels prüfen. Beim bestehenden
`LuaWStringRep` kann die Wiederholung mit null eine uninitialisierte
Abschlussstelle hinterlassen. In `MiniEventsLua_MessageBox` können
abgeschnittene UTF-8-Texte bei ignorierter Fehlerrückgabe zu ungültigem
Text führen. Diese bisherigen C++-Fehlerpfade sind offen.

### UTF-16LE in Spielständen

Der [zweite Patch](../../patches/rust-native-utf16-b465.patch) schaltet
auch die beiden Konvertierungen für E-Mail-Betreff und Kartenmeldungen
mit `P710_RUST_NATIVE_TEXT` um. Die Längenpräfixe im Spielstand zählen
Bytes. Die Obergrenzen von 128 und 512 UTF-16-Einheiten schließen die
Abschlussnull ein. Eine Länge von null bei Kartenmeldungen kennzeichnet
einen fehlenden Text. Zwei Nullbytes speichern einen leeren Text.

| Export | Eingabe | Ausgabe |
| --- | --- | --- |
| `ja2_text_native_wide_to_utf16le` | Native Wide-Zeichen ohne Abschlussnull | Little-Endian-Bytes einschließlich Abschlussnull |
| `ja2_text_utf16le_to_native_wide` | Little-Endian-Bytes einschließlich Abschlussnull | Native Wide-Zeichen ohne Abschlussnull |

Der Rust-Kern prüft Surrogatpaare, Feldlänge und genau eine abschließende
Null. Er konvertiert direkt und berücksichtigt beim Lesen auch die
frühere Grenze von `INT_MAX` UTF-8-Bytes einschließlich der Abschlussnull.
Beim Schreiben gilt für die maximale Feldbreite weiterhin `INT_MAX / 4`.
Bei einer Größenabfrage ist das Ziel null und seine Kapazität null.
Beide Puffer müssen für die angegebene Länge gültig sein. Nichtleere
überlappende Bereiche weist die ABI ab. C++ behält Besitz und tauscht
die Ausgabe erst nach erfolgreicher Konvertierung. Leere Texte
brauchen nach der Größenabfrage keinen zweiten Aufruf.

Die Matrix prüft alle 1.112.063 von null verschiedenen Unicode-Skalarwerte
und die Abschlussnull. Die resultierenden Bytes stimmen mit einer
unabhängig erzeugten Sequenz überein. Beide Wege liefern beim Zurücklesen
dieselben Skalarwerte. Die 72 gemeinsamen Prüfungen auf `46377501`
ergaben `0xe4d67d0f8809e7c3` für UTF-8 und `0xe90337f678dafd83`
für UTF-16LE. Zehn Dispatch-Prüfungen bestätigen alle vier Wege mit
2/2/3/3 Aufrufen einschließlich bewusst abgelehnter Größenabfragen.
Die Abnahme bestand 105 CTests einschließlich je 27 Spielstandtests,
181 Rust-Tests, zwei separate Fixture-Tests und 49 Gegenproben.
Der lokale Bericht liegt unter
`.local-build/current-dev/reports/20261214T233408.280087Z/BERICHT.md`.

Im englischen Debug-Spiel stimmten die 142 gespeicherten Bytes von
fünf Betreffzeilen und die 84 Bytes von zwei Kartenmeldungen mit C++
überein. Je Richtung liefen sieben Größenabfragen und sieben Schreibaufrufe
über die direkte Rust-ABI. Die C++-Kontrolle rief keinen der beiden
Exporte auf. Nach dem Ladevorgang stimmten die fünf Betreffzeilen in der
E-Mail-Liste und der Kartenfilter wieder mit dem gespeicherten Zustand
überein. Die unabhängigen Kampagnen erzeugten unterschiedlich große
Spielstände. Der Bytevergleich betrifft die sieben Textfelder.
Siehe `.local-build/astra-utf16-sol/PRUEFUNG.md`.

Der separate Spieltest mit einem Wechsel nur bei `P710_RUST_NATIVE_TEXT`
bestand die sechs Speicher- und Ladezyklen und beide wechselseitigen
Ladevorgänge in neuen Prozessen. Der lokale Bericht liegt unter
`.local-build/current-dev/reports/20261214T233529.958309Z/BERICHT.md`.

### Feste Namen

Der [Profil- und Kartenpatch](../../patches/rust-fixed-names-b465.patch)
verwendet `P710_RUST_NATIVE_TEXT` auch für feste UTF-16LE-Namen.
Das Profilformat 101 enthält 30 Einheiten für den vollen Namen und
zehn für den Kurznamen. Auch die Platzierungen der Formate 101, v6
und v7 enthalten ein Feld mit zehn Einheiten. Eine Null beendet den
Text. Ein volles Feld benötigt keine Abschlussnull. Ungültige
Surrogatpaare vor dem Ende führen zur Ablehnung. Der Rest nach der
ersten Null bleibt auch bei ungültigen Werten unbeachtet.

`ja2_text_decode_fixed_utf16le_name` erhält die Breite in UTF-16-Einheiten
und die Zielkapazität in nativen 32-Bit-Zeichen. Die ABI verlangt die
volle Feldbreite für den Zielpuffer. Eine reine Längenabfrage ist mit
Nullzeiger und Kapazität null möglich. Rust validiert das gesamte
Nutzpräfix vor der Ausgabe. C++ übernimmt bei Erfolg nur die gemeldete
Zeichenzahl aus einem privaten Puffer. Damit bleiben auch bereits
belegte Restzeichen des Aufrufers erhalten. Bei einem Fehler verwirft
der neue Helfer den ganzen Entwurf. Die alten Leser nutzten ebenfalls
private, anfangs genullte Felder und verwarfen Teilwerte bei Fehlern.
Die Dateiauswahl, Entschlüsselung, binären Layouts und übrigen Felder
bleiben in C++.

Der Lauf `python3 -B rust/parity.py unicode --milestone --save-tests`
vergleicht die ABI auch direkt mit der ursprünglichen C++-Funktion aus
`b4652956`. Der [Direktvergleich](../playtest/fixed_names.cpp) prüft
für beide Breiten jedes mögliche 16-Bit-Wort an fünf Stellen bzw.
in fünf Nachbarschaften sowie alle 1.048.576 gültigen Surrogatpaare am
Feldende. Bei 2.486.274 Erfolgen stimmen Länge und sämtliche Zielbytes
überein. 266.238 Ablehnungen lassen das Rust-Ziel unverändert. Eine
Gegenprobe verändert ein Zeichen im leeren Feld. Der Vergleich erkennt
die Abweichung.

Im integrierten Baum `3320ddfa` bestätigten 17 Prüfungen am Adapter und
seinen Verbrauchern den Digest `0x414aa791291cab9`. Fünf weitere
Prüfungen belegen den Dispatch. Die ursprünglichen Tests bestanden mit
2.578 Profil- und 10.219 Platzierungsprüfungen in beiden Varianten.
Der Abnahmebericht mit allen 118 CTests liegt unter
`.local-build/current-dev/reports/20261215T001445.626360Z/BERICHT.md`.

Die [Spielprobe](../playtest/README.md) mit zusätzlichem privatem
Beobachter lud in vier englischen Debug-Kampagnen jeweils 170 Profile
aus `Prof.dat` und weitere 170 aus `Prof_Experienced_TonsOfGuns.dat`.
Mit und ohne XML-Überschreibung stimmten je 136.000 Prüfbytes zwischen
den Backends überein. Rust bestätigte jeweils 680 Aufrufe, C++ keinen.
XML änderte die Namensfelder von 13 Profilen je Dateilauf. Ohne diese
Überschreibung erreichten 40 unterschiedliche Kurznamen und ein voller
Name die Zeichner von A.I.M. Alte IMP-Dateien und Platzierungen wurden
in diesen Spielabläufen nicht eingelesen.

Der Spielbericht `.local-build/astra-fixed-names-sol/PRUEFUNG.md`
gehört zum Baum `b20ed167`. Bis `3320ddfa` änderte sich nur
`native_fixed_name_tests.cpp`. Alle 1.128 Einträge des Manifests
stimmten beim Abgleich mit den finalen Build-Eingaben überein.
Siehe `.local-build/astra-integration/fixed/kontrolle.log`.

## EDT-Textdekoder

`ja2_text_ffi` stellt die schreibgeschützte JA2-EDT-Transformation aus
`ja2-formats` bereit, ohne Besitz an Speicher über die ABI zu übertragen.

```c
struct Ja2TextDecodeResult {
    uint32_t status;
    uint32_t length;
};

struct Ja2TextDecodeResult ja2_text_decode_encrypted_utf16le(
    const uint8_t *data, size_t len, uint32_t *output, size_t capacity);
```

Die Eingabe ist ein vollständiger UTF-16LE-Datensatz. Jeder von null
verschiedene 16-Bit-Wert größer als 33 wird vor der UTF-16-Prüfung einmal
dekrementiert. Der erste rohe Nullwert beendet den Text und muss vorhanden
sein; nachfolgende Bytes bleiben unbeachtet. Die Ausgabe enthält
Unicode-Skalarwerte und keine UTF-16-Codeeinheiten.

Status `0` bedeutet Erfolg, `1` ungültige Daten oder ABI-Argumente und `2`
eine zu kleine Ausgabekapazität. Bei Erfolg und Kapazitätsfehler enthält
`length` die benötigte Anzahl Skalarwerte. Ungültige Aufrufe liefern Länge
null. Der Ausgabepuffer bleibt unverändert, solange nicht der vollständige
Datensatz gültig ist und hineinpasst.

Nichtleere Ein- und Ausgabebereiche müssen gültig sein und dürfen sich nicht
überlappen. Die Ausgabe muss für `uint32_t` ausgerichtet sein. Eine
Nullausgabe mit Kapazität null ist als Größenabfrage zulässig; ein leerer
dekodierter Text gelingt ohne Ausgabepuffer. Der Aufruf behält keine Zeiger
oder Puffer und fängt Paniken an der ABI-Grenze ab.

## Engine-Parität

Der Schalter `P710_RUST_ENCRYPTED_TEXT` ist standardmäßig aus. Mit aktivem
Schalter bleiben FileMan/VFS, Datensatzoffsets, Zufallsauswahl und der
Engine-Zielpuffer in C++; Rust übernimmt nur die Dekodierung eines bereits
gelesenen Bytebereichs. Der C++-Standardpfad bleibt unverändert.

Ein getrenntes Clang-23-Buildpaar mit allen vorherigen Rust-Schaltern
unterschied sich ausschließlich bei diesem Schalter. Beide Varianten
bestanden denselben echten `DecodeString`-/FileMan-/VFS-Test mit 62
Prüfungen, 20 Dekodierfällen und demselben Ergebnis-Digest:

```text
PASS: 62 encrypted UTF16 text/FileMan assertions; decode_cases=20 digest=0xdf4391af8d8e02fe
```

Der gemeinsame Korpus umfasst ASCII und BMP-Grenzen, alle 63.487 gültigen
nicht terminierenden gespeicherten BMP-Werte außerhalb dekodierter
Surrogate, alle 1.024 High-Surrogates mit einer Permutation aller 1.024
Low-Surrogates, Skalarwerte bis `U+10FFFF`, ungültige Surrogatfolgen, einen
frühen oder fehlenden Terminator, ignorierte Nachlaufbytes, einen langen
Datensatz und eine ungerade Bytezahl. Fünf synthetische EDT-Dateien sowie ein
fehlender Pfad prüfen Leseoffsets, Kurzlesen, leere und ungültige Datensätze,
Zufallsauswahl und die bestehende Auswahlregel für den letzten Datensatz.

Der instrumentierte Rust-Dispatch bestand zehn zusätzliche Prüfungen für den
tatsächlichen ABI-Aufruf, getrennte Puffer, Fehlerleerung und native
Vorabprüfungen. Der C++-Build bestand 1/1 und der Rust-Build 2/2 CTests. Der
Rust-Build bestand dieselben 2/2 Tests außerdem mit ASan, UBSan und
LeakSanitizer; die Rust-Interna decken die Rust-Unit-Tests ab. Beide
vollständigen Spielziele linkten; ihre `--help`-Ausgabe war bytegleich. Im
C++-Spielbinary fehlt das neue ABI-Symbol, im Rust-Binary ist es vorhanden.

Der frisch rekonstruierte Enginebaum liegt unter
`.local-build/p710-rust-encrypted-text/final-source/`, umfasst 1.896 Dateien
und hat die SHA-256-Baumidentität
`c36fce64f74106edc2c00aed6e120ae5769bf94a782d60be9d1899818da0d1e9`.
Der Komponententest verwendet ausschließlich synthetische Daten.

Mit `python3 -B rust/parity.py edt` im Projektstamm lässt sich der
Vergleich auf dem aktuellen Enginebaum wiederholen. Die Option
`--milestone` prüft zusätzlich die vollständigen Spielziele, die
Komponententests der übrigen Profile, den EDT-Adapter mit Sanitizern und
die Format-Fixtures. Das [Prüfverfahren](../PARITAET.md) unterscheidet
die beiden getrennt kompilierten EDT-Objekte.

Auf dem Enginebaum `8e8a1f5e` bestand das Profil am 14. Dezember 2026
12 C++-, 13 Rust-, acht Format- und vier Sanitizer-CTests. Der lokale
Bericht liegt unter `.local-build/current-dev/reports/20261214T225733.792654Z/`.
Im Release-Spieltest `20261214T225754.912695Z` stimmten die Menüs,
18 Speicher- und Ladezyklen und das gegenseitige Kaltladen überein.
Die aktive Zeit bis zur Karte änderte sich um +0,11 %. Beim ersten und
dritten Laden gab es Zeitwarnungen (+15,17 % und +10,48 %). Dieser
Spieltest misst den Kampagnenstart. Der folgende Test belegt den
tatsächlichen Aufruf des EDT-Dekoders in der Hilfe.

### Sichtbarer EDT-Titel

Auf dem Stand `6a08e80` öffnete die englische Einzelspielerkampagne im
Laptop mit `H` die Hilfe. Beide privaten Debug-Links verwendeten dieselben
559 gemeinsamen Eingaben. Nur das EDT-Objekt und das zusätzliche Rust-Archiv
unterschieden sich. Die 14 vollständigen Lesevorgänge aus `Help.edt`
ergaben bytegleich 1.266 Unicode-Skalarwerte. Der Rust-Link führte genau
14 erfolgreiche Dekoderaufrufe aus, der C++-Link keinen.

Für den Titel las FileMan 1.280 Bytes ab Offset 2.560. Derselbe Puffer mit
30 Skalarwerten erreichte `IanDisplayWrappedString`. Der Zeichner änderte
jeweils 393 RGB565-Pixel. Der sichtbare Ausschnitt mit 25.824 RGB-Bytes
stimmte unter Xvfb bytegenau überein. Beide Spiele erreichten anschließend
die strategische Karte und endeten mit Status 0. Die Text- und Bilddaten
blieben im Arbeitsspeicher. Lokale Befehle und Prüfsummen stehen in
`.local-build/astra-edt-sol/PRUEFUNG.md`. Andere Sprachen, EDT-Verbraucher
und die genaue Herkunft aus einer bestimmten VFS-Schicht bleiben offen.

## XML-Textlader

`P710_RUST_XML_TEXT` ist standardmäßig aus. Expat erzeugt die Ereignisse.
FileMan und das virtuelle Dateisystem bestimmen, welche Datei geöffnet
wird. Die Zieltabellen gehören der Engine.

### Absender und Logbuch

Nach den [ersten Übergängen](../../patches/rust-xml-text-b465.patch)
übernimmt der [Tabellenkern](../ja2-formats/src/xml_table.rs) auch
die Namen der XML-Elemente, die Sammlung der Zeichendaten, die
Indexkonvertierung, die UTF-8-Dekodierung und die Entscheidung, welche
Zeile geschrieben wird. Der [Adapter](../../patches/rust-xml-table-b465.patch)
verwendet `ja2_text_xml_table_event` für jedes Start-, Daten- und
Endereignis. Die Schemata sind `SENDER_LIST/NAME/uiIndex/Name` und
`STRINGS/TEXT/uiIndex/sHistory`. Groß- und Kleinschreibung zählen.

Für jede Datei beginnt ein neuer, nullinitialisierter Zustand. Er umfasst
1.032 Bytes mit Ausrichtung 4, darunter 500 Eingabebytes und 128
native 32-Bit-Zeichen. Die 20-Byte-Antwort enthält Status, Aktion,
Ablehnungsgrund, Zeilenindex und Anzahl der Einheiten einschließlich
Abschlussnull. Der Eingabebereich ist nur während des Aufrufs lesbar
und muss vom Zustand getrennt sein. Bei einem ABI-Fehler bleibt der
Zustand unverändert. C++ meldet nach Freigabe des Parsers einen Fehler
und übernimmt keine Folgezeilen. Bereits abgeschlossene Zeilen bleiben.

Ein fehlendes Feld behält den letzten Wert derselben Datei. Ein leeres
Textfeld setzt ihn auf die leere Zeichenkette. Abgeschnittenes UTF-8
oder mehr als 127 Zeichen lassen den letzten gültigen Text stehen.
Der Index entspricht auf Linux x86-64 der Verengung von `atol` auf
`UINT16`. Nur der letzte Index einer Zeile zählt. 500 gefolgt von 7
schreibt daher nach 7. Einen endgültigen Index ab 500 lehnt Rust ab.
Der Referenzcode greift hier ungeprüft auf die Tabelle zu. Dafür gibt
es keinen definierten Vergleichswert. Die Ablehnung eines Feldes oder
einer einzelnen Zeile beendet die Verarbeitung der Datei nicht.

Bei einer Übernahme prüft C++ die Länge, den Index, die Skalare und die
Abschlussnull. Es kopiert nur das Präfix samt Null in die derzeit aktive
Sprachtabelle. Der Textrest und `HistoryName[].uiIndex` bleiben erhalten.

### MERC-Post und Mineralien

Für Meldungen bei Verfügbarkeit und Aufstieg sowie für Mineralien
ordnet der [Rust-Kern](../ja2-formats/src/xml_pair.rs) die XML-Namen
zu und führt zwei unabhängige Texte. Der [C++-Adapter](../../patches/rust-xml-pair-b465.patch)
übergibt jedes Expat-Ereignis an `ja2_text_xml_pair_event`. Der Zustand
hat 3.596 Bytes, die Antwort 24 Bytes und beide die Ausrichtung 4.
Die 500 Eingabebytes und zwei Felder mit Platz für 128 und 640
32-Bit-Zeichen gehören zum Zustand. Keine Zeiger bleiben in Rust.

| XML-Liste und Eintrag | Erstes und zweites Feld | Grenzen mit Abschlussnull | Verengung des Index |
| --- | --- | --- | --- |
| `EMAIL_MERC_AVAILABLE/EMAIL` | `Subject` und `Message` | 128 und 640 | `UINT8` |
| `EMAIL_MERC_LEVEL_UP/EMAIL` | `Subject` und `Message` | 128 und 640 | `UINT8` |
| `MINERALS/TYPE` | `sNameType` und `sMineral` | 50 und 50 | `UINT16` |

Jede Datei startet mit leeren Texten. Ein fehlendes Feld behält den
bisherigen Wert derselben Datei, ein leeres setzt ihn zurück. Ein zu
langer oder ungültiger Text lässt das betreffende Feld unverändert.
Vor jedem Ereignis prüft Rust die gespeicherten Längen gegen das
Schema. Die ABI-Probe öffnet eine gültige Mineralienzeile und vergleicht
für beide Felder 50 mit 51 Einheiten. Bei 50 gelingt die Übernahme,
bei 51 erhält der Aufrufer einen Fehler und alle Zustandsbytes bleiben
erhalten.

Die drei Tabellen haben je 255 Zeilen. Der letzte `uiIndex` zählt erst
am Zeilenende. Durch die Verengung von `atol` wird 256 bei E-Mails zu
0. Bei Mineralien bleibt der Wert 256. Ab einem verengten Index von
255 greift die C++-Referenz außerhalb der Tabelle zu. Rust verwirft
diese Zeile und verarbeitet die nächste. Für den ungültigen Zugriff
gibt es keinen definierten Vergleichswert.

Der Adapter prüft beide Textbereiche samt Abschlussnull, bevor er
einen davon kopiert. Er überschreibt nur die beiden Präfixe.
Beim Grunddatensatz setzt er `MineralsName[].Type` auf null, beim
Laden der Übersetzung bleibt dieser Wert erhalten.

### Vier Datensatzlader

Der [Rust-Kern](../ja2-formats/src/xml_record.rs) verarbeitet die Ereignisse
für Kampagne, Ladehinweise, das A.I.M.-Archiv und I.M.P.-Stimmen.
Der [Adapter](../../patches/rust-xml-record-b465.patch) ruft dafür
`ja2_text_xml_record_event` auf. Schema und Sprachmodus gelten für die
ganze Datei. Der initialisierte Zustand umfasst auf Linux x86-64 13.032
Bytes mit Ausrichtung 4. Die unveränderlichen Eingabebytes müssen davon
getrennt sein. Eine ungültige Übergabe lässt den Zustand unverändert.
Die 20-Byte-Antwort enthält Status, Aktion, Ablehnungsgrund, Index und
Schreibfreigabe. Daten hinter der ersten Abschlussnull bleiben erhalten,
wenn sie in die Tabelle übernommen werden können.

| Inhalt | Native Zeichen je Feld | Übernahme |
| --- | --- | --- |
| Kampagne | zehnmal 300 | Index unter 20 |
| Ladehinweise | 190 | Index unter 1.000, Zähler gemäß gelesenem Index |
| A.I.M.-Archiv | 160, 160, 1.120 | Index 255 wird verworfen, Sichtbarkeit bleibt erhalten |
| Stimmen | 20 | An den Vektor anhängen |

Ein zu langer Text führt zu einer Ablehnung des Feldes. Der Lader
verarbeitet den Datensatz weiter. Bei unbekannten Unterbäumen bestimmt
die Tiefe vor dem Ereignis, ob ein gleichnamiges schließendes Element
zum aktiven Datensatz gehört. Der Vergleich mit den unveränderten
C++-Objekten des Vorgängers ergab dieselben 816 Prüfungen und denselben
Digest wie der integrierte Test. Die negative ABI-Prüfung deckt auch
veränderte Zustände beim Überspringen eines Unterbaums ab.

Die isolierte Spielprobe mit dem englischen Profil auf Baum `978c75fc`
verglich 2.485.420 Tabellenbytes. Bei 5.672 Rust-Ereignissen blieben
die 16 Kampagnenereignisse, 159 Ladehinweise, 28 Alumni und 15 Stimmen
trotz zweier zu langer Felder erhalten. Im A.I.M.-Archiv gelangten
20 Kurznamen, ein voller Name und eine Biografie zum Textzeichner.
Für die drei übrigen Lader belegt diese Probe die geladenen Daten.
Die [VFS-Prüfung](#vfs-priorität) verwendet eigene Daten für die
Stimmenauswahl und den Ladehinweis. Das lokale Spielergebnis liegt in
`.local-build/astra-xml-record-sol/run-qt0kwia6/result.json`.

### E-Mail und Truppnamen

Für die [beiden Listen](../../patches/rust-xml-lists-b465.patch) bündelt
[xml_list.rs](../ja2-formats/src/xml_list.rs) die Erkennung der Elemente,
die Sammlung von höchstens 500 Eingabebytes und die Positionsregeln.
`ja2_text_xml_list_event` verarbeitet pro Aufruf ein Expat-Ereignis.
Der Zustand belegt 2.524 Byte, die Antwort 24 Byte. Die Engine stellt
den initialisierten Zustand exklusiv und die Eingabe getrennt bereit.
Bei einem Fehler bleibt das laufende Ereignis ohne Wirkung. Bereits
übernommene Einträge bleiben wie beim Original erhalten.

- In der Grunddatei erzeugt jeder `Sender` eine neue Zeile. Betreff
  und Nachricht beziehen sich auf die letzte Zeile. Ein `Index` kann
  nachfolgende Felder desselben Eintrags unterdrücken.
- Eine Übersetzung ersetzt vorhandene Texte nach Position. Der Absender
  bleibt erhalten. Jedes schließende `EMAIL` erhöht die Position und
  setzt die Nachrichtennummer zurück. Beide Zähler laufen mit 16 Bit um.
- Ein Betreff hat 128 Plätze einschließlich NUL. Kürzere Texte lassen
  den Rest hinter der Null unverändert. Scheitert die Konvertierung
  eines Nachrichtenfragments an der 500-Byte-Grenze, verwendet die
  Engine den letzten Inhalt des Nachrichtenpuffers.
- Jeder gelesene `Squad` hängt einen Namen an, unabhängig von `uiIndex`.
  Der definierte Bereich endet bei 29 Zeichen plus NUL. Fehlende
  Zielzeilen, fehlende Nachrichten und ungültige Truppnamen weist der
  Rust-Pfad ab. Für diese Fälle hat die Referenz keine sichere Ausgabe.

Die 19 gemeinsamen Prüfungen stimmen mit dem ursprünglichen Spielobjekt
auf `2253451c` überein. Das schließt fragmentierte UTF-8-Daten,
doppelte Einträge, leere Übersetzungen und die Reste sämtlicher
Betreffpuffer ein. Die [VFS-Prüfung](#vfs-priorität) erfasst zusätzlich
die tatsächlichen Verbraucher. Die Zähler des englischen Spielstarts
belegen die Ladeaktionen. Die Anzeige einer bestimmten XML-Nachricht
wurde im regulären Spielablauf nicht geprüft.

### Briefing und Versandziele

Der [Rust-Kern für Kartendaten](../ja2-formats/src/xml_map.rs) verarbeitet
Elementnamen, 500 Eingabebytes und die Felder beider Datensätze.
Der [Adapter](../../patches/rust-xml-map-records-b465.patch) übergibt
`ja2_text_xml_map_event` pro Ereignis einen eigenen initialisierten Zustand
von 1.192 Byte und eine getrennte Eingabe. Die 20-Byte-Antwort nennt
Status, Aktion, Namenslänge einschließlich NUL und abgeleitete Werte.
Ein abgewiesenes Ereignis verändert weder Zustand noch Ziel.

- Beim Briefing übernehmen Folgeeinträge ausgelassene Felder. Für Index,
  Seiten und Bildpositionen gilt die auf Linux x86-64 beobachtete
  C23-Basiswahl von `strtoul`, einschließlich binärer Präfixe.
  `Hidden` wird nach der Verengung auf ein Byte invertiert. Nur Typ 4
  erhält `NextMission`. Namen haben 160 Plätze und ersetzen nur das
  geschriebene Präfix. `SecretCode` wird wie in der Referenz ignoriert.
- Der Adapter ermittelt für die Spieltabelle die Kapazität aus dem
  tatsächlichen Array. Tests mit kleineren Tabellen reichen ihre eigene
  Größe weiter. Ein Index außerhalb des Ziels wird abgewiesen. Für
  fremde Zeiger ohne Größenangabe bleibt die bisherige Schnittstelle
  mit drei Übergängen erhalten. Der englische Spielstart benutzt sie
  nachweislich kein einziges Mal.
- Ein Versandziel beginnt mit leeren Feldern. Index und Koordinaten
  werden dezimal gelesen und auf acht Bit verengt. Die Namensgrenze
  beträgt 32 Plätze einschließlich NUL. C++ vergibt die interne ID
  und aktualisiert bei Übersetzungen den ersten passenden Namen.
  Fehlende Übersetzungsziele werden vor dem Zugriff abgewiesen.

Der gemeinsame Grenztest stimmt mit den ursprünglichen Spielobjekten
auf `a527e05c` überein. Alle 22 Prüfungen erfassen unter anderem
Überläufe, fehlende Felder und doppelte Zielindizes. Die zusätzlichen
Rust-Fälle kontrollieren fehlerhafte Ergebnisse und Tabellengrößen.
Bei ungültigen Zugriffen hat die C++-Referenz keine definierte Ausgabe.

### Allgemeine Übergänge bei unbekannter Briefingkapazität

Der [frühere Briefingadapter](../../patches/rust-xml-map-b465.patch)
ordnet die Elementnamen zu, hält den Zeichenpuffer, konvertiert den
Text und schreibt in die übergebene Tabelle.

Der [Rust-Kern](../ja2-formats/src/xml_text.rs) ist unabhängig vom Spiel
und dem XML-Parser. Jeder Aufruf erhält eine Kopie des bisherigen Zustands
mit Stufe, aktueller Tiefe, maximal lesbarer Tiefe und verwendeten Bytes.
Alle vier Felder sind `u32`. Der [ABI-Adapter](src/lib.rs) liefert Status,
Folgezustand und einen Wert. Der Zustand umfasst 16 Byte, das Ergebnis 24
Byte. Beide sind auf 4 Byte ausgerichtet. Kein Zeiger wechselt die Seite.

| Ereignis | Rust-Funktion | Bedeutung des Wertes |
| --- | --- | --- |
| Öffnendes Element | `ja2_text_xml_start` | Ob der C++-Textpuffer zu leeren ist |
| Zeichendaten | `ja2_text_xml_data` | Zahl der vom aktuellen Fragment zu übernehmenden Bytes |
| Schließendes Element | `ja2_text_xml_end` | Keine Aktion, Index lesen, Text konvertieren oder Eintrag übernehmen |

Der Anfangszustand besteht aus Nullen.
Der Beginn eines unbekannten Kindes auf lesbarer Tiefe
verwirft bisherigen Text, der Inhalt dieses Kindes bleibt unbeachtet.
Ein fehlendes Textfeld kann den zuletzt gelesenen Wert übernehmen.
Ungültige Stufen, unbekannte numerische Tag-Codes und arithmetische
Tiefenfehler liefern `JA2_XML_TEXT_INVALID` mit dem ursprünglichen Zustand.
Ein reguläres unbekanntes XML-Element hat dagegen einen eigenen gültigen Code.

### Dateizugriff und Parserfehler

Der [Test der 13 Lader](../../patches/rust-xml-load-tests-b465.patch)
vergleicht 109 Aufrufe mit eigenen Daten. Acht Lader liefern beim
fehlgeschlagenen Öffnen das unveränderte Byte der Sprachwahl zurück,
fünf liefern immer null. Zwei dieser fünf haben keinen Sprachparameter.
Bei vorhandener Sprachwahl sind auch 128 und 255 geprüft. Eine
gezielte Ablehnung am Eingang von `FileOpen` simuliert den fehlenden
Zugriff. Die übrigen Fälle lesen aus einem eigenen VFS-Verzeichnis.
Für einen kurzen Lesevorgang liefert der Test nach dem Lesen aller
Bytes bis auf das letzte eine Ablehnung.

Die Prüfung kontrolliert die Reihenfolge der Dateiaufrufe, Länge und
Inhalt einschließlich des Abschlussbytes am Expat-Eingang sowie bei
leeren und unvollständigen Dateien die vollständige Meldung an
`LiveMessage`. Im Fehlerfall blieben auf dem Referenzstand Parser
und beim kurzen Lesen auch die Datei offen. Der Test zählt sie vor
dem Aufräumen. Die Vergleichsbytes enthalten die Rückgaben,
Nutzlängen, Aufrufreihenfolge und Fehlertexte. Das Freigeben nach
Fehlern wird getrennt geprüft. Der Test legt seine Protokolle im
jeweiligen Testverzeichnis ab.

Auf `d9410271` stimmen die 8.022 Bytes im C++-, Rust- und
Sanitizer-Lauf mit der vorab am unveränderten Baum `2b796ab5`
erfassten Referenz überein. `python3 -B rust/parity.py xml --sanitizer`
bestand in 20,5 s mit 9, 21 und 23 CTests und 137 Cargo-Tests.
Belege sind `20261216T013300.477929Z` und
`.local-build/astra-xmlopen-2b796ab5/auftraege.json`. Die
Produktionsdateien blieben gleich. Die [Spielvergleiche](#tabellen-im-spiel)
gelten weiterhin für ihre jeweiligen Bäume.

### Größen und Ressourcen

Der [gemeinsame C++-Eingang](../../patches/xml-input-cleanup-b465.patch)
gilt für alle 13 Lader mit und ohne `P710_RUST_XML_TEXT`. Der Nutzer
hat die Ablehnung eines Größenüberlaufs oder fehlenden Speichers
sowie die Freigabe auf Fehlerpfaden bestätigt. `NativeXmlInput` hält
den Expat-Parser, den Dateihandle und den Lesepuffer für genau einen
Ladevorgang. Die Lader behalten ihre spezifische Vorbereitung, die
Ereignisfunktionen und ihre fachliche Schlussprüfung.

Expat erwartet für `XML_Parse` eine vorzeichenbehaftete Länge vom Typ
`int`. Größen über `INT_MAX` werden vor dem Anfordern des Puffers
abgelehnt. Damit bleibt auch für das zusätzliche Abschlussbyte Platz.
Bei null Bytes muss ein Byte verfügbar sein. Eine erfolgreich gelesene
leere Datei erreicht weiterhin Expat. Schlägt das Öffnen fehl, gilt
selbst bei gleichzeitig fehlendem Parser der bisherige Rückgabewert
für fehlende Dateien. Bei geöffneter Datei und fehlendem Parser,
Puffer oder vollständigem Leseergebnis liefert der Lader null.
Der Parser erhält nur den bis zum Ende gelesenen Puffer. Die Datei
ist dann schon geschlossen. Syntaxfehler melden wie bisher Dateiname,
Expat-Text und Zeilennummer. Bereits übernommene Datensätze bleiben
erhalten.

Die neue Prüfung `--resources` führt 23 Fälle je Lader aus. Die
Grenzen `INT_MAX`, `INT_MAX + 1` und `UINT32_MAX` werden über die
Größenabfrage simuliert. Bei `INT_MAX` prüft der Test die Anforderung
von 2.147.483.648 Bytes und lehnt sie ohne große Speicherbelegung ab.
Die gleichen Prüfungen erfassen fehlende Parser, leere Dateien, kurze
Lesevorgänge sowie Ausnahmen beim Öffnen, bei der Größenabfrage, beim
Lesen, Schließen, Parsen und Melden. Bei jeder Ausnahme bleiben
Identität und Freigabereihenfolge überprüfbar. Die Dateihandles dieser
Fehlersimulation sind Testwerte. `--file-matrix` verwendet weiterhin
die Dateien des eigenen VFS.

Auf `01849932` sind die 41.997 Bytes von `--resources-record` zwischen
C++, Rust und Sanitizer gleich. SHA-256 ist
`a66e12e49a6633c873e2840e9863b98bd2c5c2e0b78264c4fca649a3a09461c7`.
Die bisherigen 8.022 Bytes stimmen auch mit dem unveränderten
C++-Vorgänger überein. Sieben isolierte Gegenproben im Absenderlader
erkennen Änderungen an Sprachrückgabe, Speicherfehler, Größenprüfung,
Datei-, Parser- und Pufferfreigabe sowie Meldungstext.

Der Komponentenlauf `20261216T032448.446713Z` bestand in 62,5 s mit
373 C++-, 385 Rust-, acht Format- und 24 Sanitizer-Tests. Dazu kommen
1.086 Cargo-Tests und zwei eigenständige Fixturetests. In allen fünf
VFS-Konfigurationen stimmten die vollständigen Ausgaben der Lader mit
der separaten C++-Referenz überein. Zuvor konnten vier Videotests
beim Aufruf über das XML-Profil im Lauf `20261216T032218.845819Z`
kein X11-Fenster initialisieren. Der Helfer fordert nun für jede dieser
Prüfungen auch einzeln einen privaten Xvfb-Bildschirm an.

Die Debug-Spielvergleiche mit allen Schaltern aus und an bestanden
unter Xvfb mit Tonausgabe und beidseitigem Kaltladen in 75,3 s für
das Postfach und 76,3 s für A9. Der Release-Start bis zum Menü
bestand in 11,7 s. Die Belege liegen in
`.local-build/astra-xmlfix-76a31ac8/` unter `auftraege.json`,
`erstversuch.json` und `negative.log`.

### Ladeablauf in Rust

Der [Rust-Kern](../ja2-formats/src/xml_load.rs) steuert mit
[`P710_RUST_XML_TEXT`](../../patches/rust-xml-load-b465.patch) die
13 Lader vom Öffnen bis zur fachlichen Schlussprüfung. Die Wertfunktion
`ja2_text_xml_load` erhält Schema, Sprachbyte, abgeschlossene Phase,
Status und Dateigröße. Sie liefert die nächste Aktion, gegebenenfalls
die genaue Länge oder den Rückgabewert. Ein regulärer Ladevorgang
benötigt elf Aufrufe. Die Rückgabe ist acht Byte groß und enthält
keine Zeiger. Der C++-Adapter prüft die Voraussetzungen und Längen
vor jedem Zugriff. Er hält die Datei, den Puffer und den Parser und
führt die VFS- und Expat-Aufrufe, die Meldungen und die Schreibzugriffe
auf die Spieltabellen aus. Auch Ausnahmen verlassen nur C++.

Bei fehlender Datei liefern Absender, Verlauf, beide MERC-Tabellen,
Mineralien, Alumni, E-Mail und Briefing das ursprüngliche Sprachbyte
einschließlich der Werte 2 bis 255. Kampagnenereignisse, Ladehinweise,
Stimmen, Truppnamen und Versandziele geben null zurück. Die
Fehlerbehandlung folgt der freigegebenen [C++-Referenz](#größen-und-ressourcen).
Die 13 vorverarbeiteten Lader bei ausgeschaltetem Rust-Schalter wurden
nach Angleichung von Pfad und Diagnosezeile mit dem Vorgänger verglichen.

Die nativen Tests auf `97af50af` vergleichen die Rückgaben für gültige
und ungültige Phasen und verändern einzelne Aktionen, Längen und
Rückgabewerte innerhalb der echten Lader. Die beiden binären Spuren
mit 8.022 und 41.997 Bytes blieben gegenüber `01849932` unverändert.
Eine getrennte Probe des Spielzählers mit Clang-Sanitizern bestätigte
617.292 Ergebnisse und erkannte 2.469.168 veränderte Rückgabewerte.
Die fünf VFS-Konfigurationen ergeben jeweils 24 vollständige
Ladevorgänge mit 264 geprüften Rust-Schritten und 19.927.710
Vergleichsbytes je Variante einschließlich separater C++-Referenz.

Der Komponentenlauf `20261216T033523.842222Z` bestand in 147,7 s mit
373 C++-, 387 Rust-, acht Format- und 26 Sanitizer-Tests, 1.091
Cargo-Tests, zwei separaten Fixturetests und 174 Helferprüfungen.
Die Debug-Spielvergleiche unter Xvfb mit Tonausgabe dauerten 74,3 s
für das Postfach und 76,4 s für A9. Das Release-Spiel erreichte das
Menü im Prüflauf von 15,2 s. Die [Spielprobe](../playtest/README.md#xml-ladeablauf)
erfasst die Aufrufe bei Spielstart und Kaltladen. Die Berichte stehen
in `.local-build/astra-xmlload-01849932/auftraege.json`.

### Porträts und Archiv nach dem Laden

Nach den Tabellenlesern bestimmen zwei [Rust-Funktionen](../ja2-formats/src/xml_post.rs)
die Porträtindizes und die Reihenfolge der A.I.M.-Archiveinträge.
Der [Adapter in `Init.cpp`](../../patches/rust-xml-post-b465.patch)
übergibt nur Werte. Die globale Speicherung und das Kopieren der
Datensätze bleiben in C++.

- `ja2_text_xml_faces` erhält die 200 bisherigen Indizes und für Platz
  null die vier Augen- und Mundkoordinaten und den Gesichtsindex.
  Ein Index null wird auf 65.535 gesetzt. Für den ersten Platz gilt
  dies nur, wenn auch alle fünf Zusatzfelder null sind.
- `ja2_text_xml_archive` erhält die 255 vorzeichenbehafteten Gesichts-IDs.
  Nur der Wert −1 bedeutet einen freien Platz. Rust gibt in ursprünglicher
  Reihenfolge die Quellplätze der belegten Zeilen und deren Anzahl zurück.
  C++ prüft vor der ersten Änderung die aufsteigende Reihenfolge,
  alle Quellgrenzen und die ungenutzten Positionen. Es kopiert die
  ganzen Zeilen nach vorn und setzt in den übrigen Zeilen nur die ID
  rückwärts auf −1. Damit bleiben auch Textreste und Sichtbarkeitswerte
  in den unbenutzten Plätzen erhalten.

Der Vergleich umfasst zwölf Belegungen mit jeweils zwei aufeinanderfolgenden
Durchläufen. Er prüft auch den vollständig leeren und den mit 255 Einträgen
gefüllten Zustand. Für eine wechselnde Belegung vergleicht er alle
1.471.420 Nutzbytes einschließlich der vollständigen Wide-Felder, ohne
C++-Strukturpadding. Die aus dem C++-Vorgänger `97af50af` entnommenen
Originalschleifen liefern für dieselben synthetischen Eingaben den Digest
`35c921dfa6ee8cf2` und SHA-256
`9a8433c4220068fbc0005777f2cb412a17cc2d1762fcecbbf332f8aacc052a8b`.
Gezielte Rückgabeänderungen erzwingen einen anderen Porträtindex und
eine andere Archivbelegung. Fünf ungültige Reihenfolgen werden ohne
Teiländerung abgewiesen.

Der Komponentenlauf `20261216T034710.370717Z` auf `28556ade` bestand in
117,3 s mit 374 C++-, 390 Rust-, acht Format- und 29 Sanitizer-Tests,
1.096 Cargo-Tests, zwei separaten Fixturetests und 176 Helferprüfungen.
Die beiden [Spielvergleiche](../playtest/README.md#porträts-und-aim-archiv)
unter Xvfb dauerten 74,5 und 76,0 s. Das Release-Spiel bestand die
Menüprüfung in 16,5 s. Belege in `.local-build/astra-post-97af50af/`
unter `reference.py`, `reference.log` und `auftraege.json`.

### Auswahl der Spielsprache

Der [Rust-Kern](../ja2-formats/src/xml_language.rs) wählt die Sprache,
das Dateipräfix und die maximale Zahl der Kartenmeldungen. Der
[Adapter](../../patches/rust-xml-language-b465.patch) übergibt die
ersten sieben Bytes bis zum ersten NUL, die auf acht begrenzte Länge
und das Alphabet A bis Z, jeweils mit der aktuellen C-Locale in
Kleinschreibung. `ja2_text_xml_language` vergleicht die Namen in
der bisherigen Reihenfolge. Unbekannte oder leere Angaben ergeben
Englisch mit dem bisherigen Diagnosezweig. Das eingebettete NUL
beendet den Namen auch bei weiteren Bytes in der Zeichenkette.

`ja2_text_xml_locale` liefert neun Bytes für das Präfix samt NUL
und die Zeilenzahl. Chinesisch erhält sechs Zeilen, die übrigen
sieben Sprachen neun. Die acht Datensätze werden beim ersten Zugriff
gemeinsam aufgebaut. Damit bleiben ausgegebene Präfixzeiger auch nach
einem Sprachwechsel gültig. Die acht Aufrufe im Spiel betreffen den
Aufbau dieser Tabelle. Die Auswahl der aktiven Sprache erfolgt einmal.
C++ behält INI-Zugriff, Groß- und Kleinschreibung nach Locale,
Startwerte, globale Einstellungen und Bindung der Sprachtexte.

Die native Probe im echten Spielobjekt vergleicht unter `C` und
`C.UTF-8` alle Varianten der Groß- und Kleinschreibung, jede einzelne
Byteersetzung, abgeschnittene Namen, eingebettete Nullbytes und
ungültige Kennungen mit `strcasecmp`. 350.526 Prüfbytes mit
Sprachkennung, Zeilenzahl und Präfix haben SHA-256
`7a4feceac1791a8ad8c9cf7ecb0da717c8538eb9ad82b866e5e29410123e9e9a`.
Die Testvarianten verändern auch die zurückgegebene Auswahl, die
Zeilenzahl und das Präfix. Ein unvollständig aufgebauter Sprachbestand
wird nach der ausgelösten Ausnahme neu aufgebaut. Eine zusätzliche
isolierte Probe des Aufrufzählers unter Clang-Sanitizern mit `C`,
`POSIX` und `C.UTF-8` bestätigte 47.084 Ergebnisse und erkannte
34.665 abweichende oder ungültige Fälle. Andere Locales sind offen.

Der Komponentenlauf `20261216T040043.988017Z` auf `111db2da` bestand in
105,6 s mit 375 C++-, 393 Rust-, acht Format- und 32 Sanitizer-Tests,
1.103 Cargo-Tests, zwei separaten Fixturetests und 178 Helferprüfungen.
[Zwölf Startprofile](../playtest/README.md#sprachwahl-beim-spielstart)
stimmten zusätzlich mit dem reinen C++-Spielbau überein.
Die englischen Debug-Läufe unter Xvfb mit Ton bestätigten im Postfach
(74,8 s) und in A9 (77,0 s) je Prozess eine Auswahl und acht
Tabelleneinträge. Beide Vergleiche umfassten das Laden der jeweils
anderen Spielstände. Der Release-Bau samt Menüprobe dauerte 15,3 s.
Die vier Berichte verzeichnet `.local-build/astra-lang-28556ade/auftraege.json`.
Im selben Verzeichnis liegen die zusätzliche Prüfquelle `proof/compare.cpp`
und der Nachweis `lang-observer-ok.log`.

### Vergleich mit den C++-Ladern

```sh
python3 -B rust/parity.py xml
python3 -B rust/parity.py xml --milestone --vfs-reference
python3 -B rust/playtest.py xml --release --save --cpus 2 3
```

In beiden Spielzielen ist auch der EDT-Dekoder aktiv. Die 13 XML-Symbole
stehen daher in beiden Programmen. Der Helfer prüft separat für jedes
Loader-Objekt die erwarteten Rust-Verweise. Bei deaktiviertem XML-Schalter
erwartet er keinen. Bei aktivem Schalter erwartet er in jedem der 13 Lader
`ja2_text_xml_load`. Hinzu kommen in zwei Ladern
`ja2_text_xml_table_event`, in drei Ladern `ja2_text_xml_pair_event`,
in vier Ladern `ja2_text_xml_record_event`, in zwei Ladern `ja2_text_xml_list_event`
und in den übrigen zwei `ja2_text_xml_map_event`. Das Briefingobjekt
referenziert zusätzlich die drei allgemeinen Übergänge. Das verlinkte
`Init.cpp` benötigt `ja2_text_xml_faces` und `ja2_text_xml_archive`.
`language.cpp` verwendet `ja2_text_xml_language` und `ja2_text_xml_locale`.
Der native Test verwendet eigene XML-Dateien im echten VFS und echten Expat.

| CTest | Prüfungen | Digest |
| --- | ---: | --- |
| `text.original_xml_resources` | 3.889 | `66a3e6fcdc722ed2` |
| `text.original_xml_file_matrix` | 881 | `7fd82a3c61892595` |
| `text.original_xml_transitions` | 51 | `d0440c14554d7744` |
| `text.original_xml_error_paths` | 18 | `5f887f4e8726fa16` |
| `text.original_xml_ui_transitions` | 71 | `fbd04e1e797fb5ed` |
| `text.original_xml_map_transitions` | 66 | `e18094e259a20747` |
| `text.original_xml_pair_tables` | 132 | `4f9f978bc6919751` |
| `text.original_xml_record_tables` | 816 | `f2977ce826204d72` |
| `text.original_xml_lists` | 19 | `e08ca238d7ff312f` |
| `text.original_xml_language` | 159.342 | `f8a5172373bfa603` |
| `text.xml_language_ffi_contract` | 1.042 nur mit Rust | Einzelprüfungen ohne Nutzdatendigest |
| `text.xml_language_rust_dispatch` | 477 nur mit Rust | Einzelprüfungen ohne Nutzdatendigest |
| `text.original_xml_post` | 65.520 | `35c921dfa6ee8cf2` |
| `text.xml_post_ffi_contract` | 966 nur mit Rust | Einzelprüfungen ohne Nutzdatendigest |
| `text.xml_post_rust_dispatch` | 29.768 nur mit Rust | Einzelprüfungen ohne Nutzdatendigest |
| `text.xml_load_ffi_contract` | 191.120 nur mit Rust | `59ae04f67eb76fcc` |
| `text.xml_load_rust_dispatch` | 11.236 nur mit Rust | `c0d0bc62541b851b` |
| `text.xml_list_ffi_contract` | 36 nur mit Rust | `66df5379547fcc5f` |
| `text.xml_list_rust_dispatch` | 28 nur mit Rust | `eaf9f51949bc5f9c` |
| `text.original_xml_map_fields` | 22 | `6cae99fbbe207828` |
| `text.xml_map_ffi_contract` | 36 nur mit Rust | `bf09609f3cbb7009` |
| `text.xml_map_record_dispatch` | 16 nur mit Rust | `3738cbe9356e3000` |
| `text.xml_rust_dispatch` | 86 nur mit Rust | `3ae0528c1ce4d247` |
| `text.xml_table_ffi_contract` | 47 nur mit Rust | Einzelprüfungen ohne Nutzdatendigest |
| `text.xml_pair_rust_dispatch` | 193 nur mit Rust | `2d17f3ff499f57ea` |
| `text.xml_pair_ffi_contract` | 106 nur mit Rust | Einzelprüfungen ohne Nutzdatendigest |
| `text.xml_ui_rust_dispatch` | 38 nur mit Rust | `c2bd2d85ecd999c7` |
| `text.xml_map_rust_dispatch` | 42 nur mit Rust | `ded66d36a0922d83` |
| `text.xml_record_ffi_contract` | 55 nur mit Rust | Einzelprüfungen ohne Nutzdatendigest |
| `text.xml_record_rust_dispatch` | 494 nur mit Rust | `ae80e3675dcfd082` |

Die Übergangsprüfung vergleicht unter anderem Indizes 0 und 499, CDATA,
unbekannte Kinder, fehlende Felder und die Grenzen 499/500/501 Byte und
127/128 Wide-Zeichen. Beim angeschnittenen Eurozeichen passen zuvor 125
gültige Zeichen in 499 Byte. Dadurch ist die UTF-8-Grenze unabhängig von
der Größe des Zielfelds prüfbar. Die ungültige Zeichenfolge lässt den
vorherigen konvertierten Feldwert bestehen.

Vor und nach der Sprachüberlagerung sortiert `FromCallback` zwei E-Mails
anhand der geladenen Namen. Der erwartete erste Absender wechselt.
`ProcessHistoryTransactionString<512>` formatiert den Verlaufseintrag
für `HISTORY_ENTERED_HISTORY_MODE`. In den Digest gehen die beiden
Verbraucherergebnisse und alle 500 Tabellenplätze je Lader und Sprachstand
einschließlich der Textreste und Indexfelder ein. Ein eigener Dispatch-Test
verändert den Index und den Text, unterdrückt eine Übernahme und
provoziert eine ungültige Länge zwischen zwei gültigen Zeilen.
Der direkte ABI-Test vergleicht 13 Indextexte mit der auf `UINT16`
eingeengten Rückgabe von `std::atol` auf Linux x86-64. Dazu gehören
Leerraum, Vorzeichen und Überläufe in beiden Richtungen. In beiden
echten Ladern wählen ` +65556tail` mit CDATA-Teilung und `-65515` nach
der Verengung die Zeilen 20 und 21. Die Nachbarn 19 und 22 behalten
ihre Vorbelegung. Der reine C++-Lauf `20261215T011517.596509Z` liefert
die 51 Prüfungen und den Digest für diesen Vergleich.

Für Absendernamen und Verlauf sind Basisdateien erforderlich und
Sprachdateien optional. Fehlende Übersetzungen für dynamische E-Mails
werden akzeptiert, für Kampagnenereignisse abgelehnt. Ein späterer
Syntaxfehler lässt bereits übernommene Einträge stehen. Bei acht geprüften
frühen Rückgaben werden alle acht Parser freigegeben. LeakSanitizer
bleibt aktiv. Die fehlende Bereichsprüfung der alten Lader ist offen. Die C++-Vergleiche beschränken
sich auf gültige Tabellenplätze. In einer gesonderten Probe verwirft
der Lader mit Rust den ungültigen Endindex 500 und übernimmt danach
die nächste gültige Zeile. Die Fälle decken nur die genannten XML-Schemata ab.

### Drei Paartabellen im Spiel

Auf Baum `1d15bedd` wechselte im englischen Debug-Spiel ausschließlich
`P710_RUST_XML_TEXT`. Der Beobachter prüfte für alle 255 Plätze jeder
Tabelle den Zeilenindex und den vollständigen Inhalt einschließlich
Abschlussnull und Textrest. Die 1.675.860 Vergleichsbytes stimmten
zwischen C++ und Rust überein. Sie enthalten zusätzlich zum Nutzinhalt
der [VFS-Prüfung](#vfs-priorität) die Positions- und Indexangaben der
Spielprobe.

| Tabelle | Start | Daten | Ende | Übernahmen | Vergleichsbytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| MERC-Verfügbarkeit | 1.021 | 3.458 | 1.021 | 255 | 785.400 |
| MERC-Aufstieg | 1.021 | 3.384 | 1.021 | 255 | 785.400 |
| Mineralien | 9 | 27 | 9 | 2 | 105.060 |

Die 10.971 Aufrufe des Paar-Exports führten zu 512 Übernahmen.
In der C++-Variante gab es keinen Aufruf des Exports. Die strategische
Karte nutzte die beiden Typnamen für sechs Minentitel. Die Ausgaben
und ihre Breiten stimmten bis zum Fontpfad überein. Das Minenfenster
und die beiden späteren MERC-Nachrichten bleiben in der Kampagne offen. Der lokale Bericht
`.local-build/astra-xml-pair-sol/PRUEFUNG.md` nennt die Grenzen der
Spielprobe. Die synthetische VFS-Prüfung löst die beiden Nachrichten
separat aus.

Der gezielte Vergleich und die Abnahme liefen unter
`.local-build/current-dev/reports/` in `20261215T014814.889344Z` und
`20261215T014835.601402Z`. Die Abnahme dauerte 50,70 Sekunden.
50 CTests mit deaktivierter und 56 mit aktivierter XML-Option,
acht Formattests und 13 C++-Sanitizer-Tests bestanden. Die ersten
beiden Gruppen enthalten jeweils 27 Spielstandtests. Hinzu kommen
222 Cargo-Tests, zwei separate Fixture-Tests und 69 Helfertests.
Das Release-Spiel erreichte das Hauptmenü in der Prüfung
`20261215T015217.776696Z`. Der [Gesamtvergleich](../playtest/README.md#rust-aufrufe-im-spiel)
prüfte das Laden und den Postfachzustand mit allen 14 Schaltern.

### Tabellen im Spiel

Auf Baum `98ffa9d5` bestanden 20 CTests mit deaktivierter und 24 mit
aktivierter XML-Option, acht Formattests und zehn C++-Sanitizer-Tests.
208 Rust-Tests, zwei separate Fixture-Tests und 65 Gegenproben der
Helfer bestanden. Die fünf [VFS-Konfigurationen](#vfs-priorität)
lieferten in allen drei Varianten dieselben Tabellenbytes. Die Berichte
unter `.local-build/current-dev/reports/` sind `20261215T010043.390352Z`
für den gezielten Lauf, `20261215T010057.430571Z` für die Abnahme und
`20261215T010337.073910Z` für das Release-Spiel bis zum Hauptmenü.

Im englischen Debug-Spiel wechselte ausschließlich `P710_RUST_XML_TEXT`.
Der Beobachter prüfte die beiden vollständigen Tabellen nach dem
Laden und beim späteren Verbrauch. Die Absenderliste umfasst 258.000
Vergleichsbytes, das Logbuch 260.000. Neben den 514.000 Bytes der
Tabellen erfasst diese Probe je einen 32-Bit-Zeilenindex pro Slot.

| Tabelle | Start | Daten | Ende | Übernahmen |
| --- | ---: | ---: | ---: | ---: |
| Absender | 178 | 623 | 178 | 59 |
| Logbuch | 244 | 1.015 | 244 | 81 |

Ein Textfeld im Logbuch war leer. Die Probe verfolgte den Eintrag
mit Index 5 und drei durch XML geänderte Absender bis zur Ausgabe im
Laptop. Die C++-Kontrolle rief die Rust-Tabellenfunktion keinmal auf.
Der lokale Bericht liegt in `.local-build/astra-xml-table-sol/PRUEFUNG.md`.
Im [Gesamtvergleich](../playtest/README.md#postfach-und-spielstände)
bestätigten auch beide Rust-Prozesse die 140 Übernahmen.

Die abschließenden Grenzfälle erweiterten ausschließlich den nativen Test.
Auf Baum `e7ed2d9d` bestanden der gezielte Lauf `20261215T011535.360496Z`
und die Abnahme `20261215T011549.938179Z` mit `--vfs-reference --save-tests`.
Die Abnahme dauerte 33,66 Sekunden. Die 116 CTests umfassen 47 mit deaktivierter und
51 mit aktivierter XML-Option, darunter je 27 Spielstandtests. Hinzu
kommen innerhalb dieser 116 Tests acht Format- und zehn C++-Sanitizer-Tests.
Alle 1.128 Eingaben der privaten Spiellinks sowie die beiden Debug-Spiele,
die reine C++-Referenz und das Rust-Release-Spiel hatten dieselben SHA-256-Werte
wie beim Spielnachweis auf `98ffa9d5`. Die Prüfsummen liegen lokal unter
`.local-build/astra-integration/xml-table/sol-after-final.log`.

### Vier Lader für Kartendaten

| Datei | Geprüftes Verhalten |
| --- | --- |
| `Strategic/XML_Minerals.cpp` | Eine Übersetzung ersetzt die beiden Namen und erhält den Typ. Am letzten Index 254 passen 49 Zeichen. Bei 50 bleibt der vorherige Wert erhalten. |
| `Tactical/XML_LoadScreenHints.cpp` | Nur eine angenommene Basisliste leert die Tabelle. Der letzte gelesene Index bestimmt den Zähler, in der Basis 2 und in der Übersetzung 1. Texte mit 499, 500 und 501 Bytes sowie ein abgeschnittenes UTF-8-Zeichen prüfen die Puffergrenze. |
| `Laptop/XML_BriefingRoom.cpp` | Das Ausblenden wird invertiert. Nur Dateityp 4 übernimmt die Folgemission. Der Vergleich prüft Typ 3, fehlende Felder und die Begrenzung auf 500 Bytes. |
| `Laptop/XML_ShippingDestinations.cpp` | Der Postdienst erhält beide Ziele mit Koordinaten und Rasterposition. Index 298 wird zu 42. Die Übersetzung in umgekehrter Reihenfolge verwendet den XML-Index. Die Namen testen 31 und 32 Zeichen. |

Der Vergleich prüft bei jedem Lader die fehlende Basisdatei, die fehlende
Übersetzung und eine abgebrochene Datei nach einer gültigen Zeile.
Die gültige Zeile bleibt übernommen. Bei zwölf solchen Rückgaben prüft
der Test die Freigabe aller zwölf Parser. Für die Übersetzung von Versandzielen werden nur vorhandene
Indizes verwendet. Der alte Code kann bei unbekannten Indizes einen
ungültigen Iterator lesen. Je Lader prüft der Test einen normalen Durchlauf
und gezielte Änderungen der drei Rust-Rückgaben.

Im Baum `11cc1050` bestanden 16 C++-, 19 Rust-, acht Format- und neun
Sanitizer-CTests. Hinzu kamen 181 Rust-Tests, zwei separate Fixture-Tests,
53 Gegenproben und die drei Vergleiche der VFS-Priorität.
Die lokalen Berichte liegen unter `.local-build/current-dev/reports/`
in `20261214T234950.310438Z` für den gezielten Lauf und
`20261214T235010.070608Z` für die Abnahme.

Die englische Kampagne lief mit privaten Kopien der Spielobjekte.
Der Vergleich erfasste die folgenden Daten in fester Feldreihenfolge.

| Lader | Gelesene XML-Bytes | Rust-Übergänge | Bytegleiche Tabellendaten |
| --- | ---: | ---: | ---: |
| Ladehinweise | 35.168 | 3.422 | 78.776 |
| Versandziele | 1.650 | 316 | 948 |
| Briefing | 870 | 51 | 73.496 |
| Mineralien | 787 | 45 | 4.156 |
| Gesamt | 38.475 | 3.834 | 157.376 |

Die C++-Kontrolle rief keinen der drei Rust-Exporte auf.
`SetDestinationDeliveryInfo` verarbeitete die geladenen Ziele 51 Mal.
`BackupBRandEncyclopedia` übernahm die Briefingdaten einmal.
Die Darstellung im Minenfenster und auf dem Ladebildschirm wurde
in diesem Ablauf nicht erreicht. Die vier XML-Dateien liegen in
`Base` und `Data-1.13` jeweils bytegleich vor. Die gelesenen Bytes
erlauben deshalb keine Aussage über den Vorrang dieser beiden Quellen.
Siehe `.local-build/astra-xml-map-sol/run-wbattspe/result.json`.
Der davon getrennte Spieltest bis zur Karte lief mit gleichen Menübildern
und Zustandsfolgen. Der Bericht liegt unter
`.local-build/current-dev/reports/20261214T235143.977038Z/BERICHT.md`.

### Sieben weitere Textlader

| Dateien im Enginebaum | Geprüfte Besonderheiten |
| --- | --- |
| `XML_EmailMercAvailable.cpp` und `XML_EmailMercLevelUp.cpp` | Getrennte Tabellen, fehlende Felder, 500-Byte-Grenze, angeschnittenes UTF-8 und Sprachüberlagerung |
| `XML_Email.cpp` | Absenderreihenfolge, mehrere Nachrichten, Ignorieren des übersetzten Absenders und bisherige Unterdrückung nach `Index` |
| `XML_OldAIMArchive.cpp` | Abbruch nach 1.000 von 1.001 Bytes, Tabellenindex und `FaceID` nur im Basislauf |
| `XML_IMPVoices.cpp` | Fehlende Stimmfelder, 20 Zeichen ohne Platz für die Abschlussnull, Auswahl und Rücksprung mit `IncrementVoice()` |
| `XML_CampaignStatsEvents.cpp` | Rücksetzung bei akzeptiertem Basiseintrag, ignoriertes verschachteltes Ereignis, letztes Textfeld und Erhalt numerischer Daten beim Übersetzen |
| `XML_SquadNames.cpp` | Zwei Namen im selben Eintrag, ein Eintrag ohne Namen, Reihenfolge unabhängig vom Index, 29 gültige Wide-Zeichen |

Der Dispatch-Test lädt dieselbe Datei pro Lader zuerst unverändert und
dann dreimal mit jeweils einem abweichenden Start-, Daten- oder Endergebnis.
Er kontrolliert die genauen Aufrufzahlen und die Wirkung im Ziel. Alle
13 Parser der normalen UI-Fälle und alle 28 Parser der Dispatch-Fälle
wurden im Produktionspfad freigegeben.

Die dynamischen E-Mails setzen passende Absender und genügend vorhandene
Nachrichten für die Sprachüberlagerung voraus. Für die drei Tabellen mit
255 Plätzen endet der gültige Bereich bei 254. Zu lange oder ungültige
Gruppennamen können im alten Lader uninitialisierten Text hinterlassen.
Für solche Eingaben liegt kein definierter C++-Vergleich vor.

Der Vergleich am Baum `d7cad02a` umfasste 13 CTests mit deaktiviertem und
15 mit aktiviertem XML-Schalter, acht Formattests und sieben Prüfungen im
Sanitizer-Build. 165 Rust-Tests, zwei separate Fixture-Tests und
41 Gegenproben des Helfers bestanden. Die Berichte liegen unter
`.local-build/current-dev/reports/` in `20261214T230501.646568Z` für
den gezielten Vergleich und `20261214T230515.691266Z` für die Abnahme.

Die Release-Vergleiche unter Xvfb in `20261214T230632.212786Z` und
`20261214T230817.077135Z` nutzten drei beziehungsweise sechs Paare.
Alle 54 Speicher- und Ladezyklen und die vier Kaltstarts bestätigten
die erwarteten Kartenfilter. Die Menüs stimmten je Profilzustand überein.
Die aktive Zeit bis zur Karte änderte sich um +0,07 % und −0,29 %.
Warnungen betrafen insbesondere das erste Laden (+43,72 % und +18,18 %)
und in der zweiten Reihe die Menü-Bildrate (−13,44 %). Weitere Warnungen
zu CPU- und Speicherzeiten wechselten zwischen den Reihen. Die
[Kontrollmessung](../playtest/README.md#streuung-bei-identischen-programmen)
zeigt die mögliche Streuung. Die Vergleiche messen den Gesamtablauf.

### Sieben Lader im Kampagnenstart

Auf demselben Baum lasen zwei private Debug-Links über FileMan, VFS und
Expat die sieben zusätzlichen englischen XML-Dateien mit insgesamt
174.877 Bytes. Die C++-Variante führte keinen der drei Rust-Übergänge aus.
Die Rust-Variante bestätigte 3.040 Start-, 10.122 Daten- und 3.040
Endereignisse. Die 399.048 serialisierten Tabellenbytes waren identisch.
Die Quellen der Gruppennamen in `Base` und `Data-1.13` waren bytegleich,
weshalb sich die verwendete Schicht damit nicht unterscheiden lässt.

Im A.I.M.-Alumniarchiv erhielt `DrawTextToScreen` 20 Kurznamen und den
vollen Namen des ersten geöffneten Eintrags direkt aus der Tabelle.
`DisplayWrappedString` erhielt die 432 Zeichen der Biografie desselben
Eintrags und meldete in beiden Spielen 77 Pixel Texthöhe. Die Beobachter
belegen die Übergabe an die Textzeichner. Ein Bildvergleich des Archivs
und nachgelagerte Spielverbraucher der sechs weiteren Tabellen bleiben
offen. Beide Spiele endeten mit Status 0. Der lokale Nachweis mit
Reproduktion steht in `.local-build/astra-xml-ui-sol/PRUEFUNG.md`.

### Abnahme der ersten beiden XML-Lader

Der Vergleich am Baum `990b5984` bestand 10 CTests mit dem C++-Lader,
11 mit dem Rust-Lader, acht für die Dateiformate und fünf im
Sanitizer-Build einschließlich der beiden Diagnoseproben. Beide Spielziele
enthielten dieselben 43 ABI-Symbole. 161 Rust-Tests, zwei separate
Fixture-Tests und 34 Gegenproben des Helfers bestanden.

Im Release-Spieltest mit Xvfb und vCPU 2/3 stimmten die sechs
Zustandsfolgen überein. Alle 18 Speicher- und Ladezyklen und beide
wechselseitigen Kaltstarts gelangen. Die aktive Zeit bis zur Karte
änderte sich im Median der drei Paare um −0,09 %. Keine Kennzahl
verschlechterte sich in mindestens zwei Paaren um mehr als zehn Prozent.
Die Messung betrifft den gesamten Ablauf. Die Dauer der einzelnen
Parseraufrufe wurde dabei nicht gemessen.

Die lokalen Berichte liegen unter `.local-build/current-dev/reports/`
in `20261214T222245.284556Z` für die Abnahme und
`20261214T222351.695798Z` für den Spieltest.

### Spielpfad bis zum Laptop

Eine unabhängige Debug-Probe nutzte private Kopien der Spielobjekte des
isolierten XML-Kandidaten. Die beiden Lader, `Init.cpp`, Textkonvertierung,
Verlauf und E-Mail waren bytegleich mit den Produktionsquellen von
`84e4e9d`. Der Spielnachweis betrifft dieses englische Einzelspielerprofil.

| Datei aus dem VFS | Öffnungen der XML-Elemente | Textfragmente | Schließungen | Übernommene Einträge |
| --- | ---: | ---: | ---: | ---: |
| `Base/TableData/Email/EmailSenderNameList.xml` | 178 | 623 | 178 | 59 |
| `Data-1.13/TableData/History.xml` | 244 | 1.015 | 244 | 81 |

Die Expat-Ereignisse stimmten überein. In Rust wurden alle 2.482
Übergänge angenommen. Der C++-Lauf rief keinen der drei Exporte auf.
Die Hashes über jeweils 500 Tabellenzeilen stimmten nach dem Laden,
im Logbuch und auf der strategischen Karte überein. Im Logbuch wurde
Verlaufseintrag 5 formatiert, im E-Mail-Programm die Absender 0, 5 und 1.
Beide Spiele endeten regulär. Die Zuordnung der Dateien beruht auf
Länge und Hash der gelesenen Bytes. Das Profil prüft keine vollständige
Rangfolge konkurrierender Mod-Quellen und keine anderssprachige Kampagne.

Der lokale Bericht mit Reproduktion liegt unter
`.local-build/astra-xml-sol/PRUEFUNG.md`. Die erste Klickfolge wurde
durch den Hinweis auf neue E-Mail unterbrochen. Der vollständige Lauf
`run-15ja1fgi` schloss ihn vor dem Aufruf des Logbuchs.

### VFS-Priorität

`python3 -B rust/parity.py xml --milestone` erzeugt pro Backend fünf
neue private Profile. Die [Testdaten](../playtest/xml_vfs.py) enthalten
zwei schreibgeschützte Verzeichnisse mit verschiedenen Versionen derselben
zwölf Dateien. Dazu zählen Absender, zwei MERC-Mailtabellen, Mineralien,
Kampagnenereignisse, Ladehinweise, das A.I.M.-Archiv, I.M.P.-Stimmen,
E-Mails, Truppnamen, Briefing und Versandziele.
Im dritten Fall enthält das Benutzerprofil eigene Fassungen. In den letzten
beiden Fällen stellt ein selbst erzeugtes SLF-Archiv alle zwölf Dateien bereit.
Der [Testtreiber](../playtest/xml_vfs.cpp) ersetzt den Programmeinstieg im
privaten Link und verwendet `ParseNativeOptions`, `InitializeNativeVFS`,
FileMan und alle 13 produktiven XML-Textlader.

| Reihenfolge in `vfs_config.ini` | Zwölf Dateien im Benutzerprofil | Gewählte Quelle für diese zwölf Dateien |
| --- | --- | --- |
| `base,mod,user` | nein | `mod` |
| `mod,base,user` | nein | `base` |
| `base,mod,user` | ja | `user` |
| `archive,base,mod,user` | nein | `mod` |
| `base,mod,archive,user` | nein | `archive` |

Der Verlauf stammt jeweils aus der einzigen verfügbaren Basisdatei.
Die Probe lädt außerdem elf deutsche Teilübersetzungen aus `mod`.
Sie ersetzen teilweise längere Texte, lassen Felder aus oder geben
abweichende Werte für Felder vor, die bei der Übersetzung erhalten bleiben.
Bei Absendern und Verlauf vergleicht die Probe die sichtbaren Einträge 0 und 499
und den gesamten Speicher der 500 Textfelder. Die 500 Indexfelder
der Verlaufstabelle, ungenutzte Zeilen und die Werte hinter der
Abschlussnull müssen erhalten bleiben. Beide Tabellen ergeben zusammen
514.000 Bytes je Zustand. Ein unabhängiger Sollwert in Python prüft
alle 1.028.000 Bytes je Konfiguration vor und nach der Überlagerung.
Die Schnittstelle für diese beiden Lader meldet je Rust-Lauf 22 Start-, 12 Text- und
22 Endereignisse, sechs Übernahmen und keine Ablehnung. Im C++-Lauf
bleiben die Zähler null. Die Eingabedateien müssen unverändert bleiben.

Für die [drei weiteren Tabellen](../playtest/xml_pair.h) vergleicht ein
[eigener Python-Sollwert](../playtest/xml_pair.py) die Felder aller
255 Zeilen. Beide Mailtabellen enthalten je einen ein Byte breiten
Index sowie 128 und 640 Wide-Zeichen. Die Mineralientabelle enthält
je Zeile vier Indexbytes, zwei Typbytes und zweimal 50 Wide-Zeichen.
Ohne Strukturausrichtung ergeben sich 6.552 Bytes je Zeilennummer,
1.670.760 je Stand und 3.341.520 je Konfiguration. Die Übersetzung beginnt
in Zeile 6 mit einem Index allein. Beide Texte werden leer, und die
Zeichen hinter der Abschlussnull bleiben erhalten. Zeile 8 behält die
Basisfassung. In Zeile 254 fehlt jeweils eines der beiden übersetzten
Felder. Es behält den in Zeile 7 gelesenen Wert. Vor dem zweiten Laden
gesetzte Typmarkierungen bleiben erhalten.

Die [Verbraucherprobe](../playtest/xml_pair_consumers.h) erzeugt je zwei
E-Mails vor und nach der Übersetzung. Die beiden älteren Nachrichten
behalten ihren Betreff. Sie prüft die Nachrichtentexte nur in der
Tabelle. Für eine synthetische Mine prüft sie `AddTextToMineBox` mit
einer Erzangabe und nach dem Leeren der Mine. Die Überschrift enthält
in beiden Fällen den Typ. Nur bei nicht leerer Mine erhält die zweite
Spalte den Mineralnamen direkt aus der Tabelle. Die Prüfung endet an
den beiden umgeleiteten Ausgabefunktionen. Das Eintreten der Ereignisse
in einer Kampagne und die Bildschirmausgabe bleiben gesonderte Nachweise.

Die [Datensatzprobe](../playtest/xml_records.h) vergleicht Ereignisse,
Ladehinweise, das Archiv und die Stimmen in zwei Zuständen von je
2.477.218 Bytes. Sie prüft auch beim Überlagern unveränderliche Indizes,
den Status eines bereits angezeigten Hinweises, die Archivsichtbarkeit
und die Erhaltung eines vorher angelegten Stimmenlisteneintrags. Die
viermalige Auswahl mit `IncrementVoice` erreicht die Einträge 1, 3, 0 und 1.
`SetNewLoadScreenHint` wählt den einzigen zulässigen Eintrag.
`ShowLoadScreenHintInLoadScreen` reicht den zugehörigen Text an die in
der Probe umgeleitete Ausgabe weiter. Einschließlich der 1.104 Bytes
dieser Verbraucher vergleicht das [Python-Modell](../playtest/xml_records.py)
4.955.540 Bytes pro Konfiguration. Die Prüfsummen der vier möglichen
Gewinner stammen aus dem C++-Spielbau auf `c0922eed`. Die fünf
Konfigurationen lieferten auf diesem Baum mit beiden XML-Einstellungen
und im reinen C++-Programm jeweils dieselben 9.325.060 Vergleichsbytes.
Das ist der Ausgangsvergleich vor der Migration der vier Datensätze.
Der lokale Bericht steht in
`.local-build/current-dev/reports/20261215T024209.129662Z/BERICHT.md`.

Der [Listentest](../playtest/xml_lists.h) ergänzt 2.608 Prüfbytes.
`AddEmailFromXML` übernimmt vor und nach der Übersetzung je zwei E-Mails.
`GetMapscreenMercAssignmentString` formatiert drei Truppnamen bei
aktivierter XML-Option. Der [Sollvergleich](../playtest/xml_lists.py)
schließt alle 128 Plätze der Betreffzeilen, Absender, Nachrichten und
Verbraucherergebnisse ein. Je Profil entstanden 82 Rust-Ereignisse mit
zwei neuen E-Mails, vier Betreffzeilen, drei angehängten und zwei
ersetzten Texten sowie drei Namen. Alle elf Lader und ihre Verbraucher
ergaben auf `a527e05c` pro Konfiguration 9.327.668 identische Vergleichsbytes.

Auf Baum `b6367ec8` ergänzt die [Kartenprobe](../playtest/xml_map.h)
die reguläre Tabelle mit 1.020 Briefingzeilen, die von
`BackupBRandEncyclopedia` übernommenen Felder und drei über
`GetDestination` erreichbare Versandziele. Pro Konfiguration vergleicht
das [Sollmodell](../playtest/xml_map.py) vor und nach den beiden
Teilübersetzungen insgesamt 10.600.042 zusätzliche Bytes. 123 Ereignisse
ergaben zwei Briefingeinträge, drei Ziele und je eine Namenskorrektur.
Die 13 Textlader und ihre Verbraucher stimmen über alle fünf Fälle in
je 19.927.710 Prüfbytes mit dem C++-Spielbau überein.

Im regulären Paar läuft der Rust-SLF-Leser auf beiden Seiten. Bei
eingebundenem Archiv müssen ein Header und zwölf Verzeichniseinträge
erfolgreich gelesen werden, auch wenn am Ende lose Dateien gewinnen.
Die Option `--vfs-reference` prüft dieselben fünf Fälle zusätzlich im
Spielbau ohne Rust. Dieser private Link enthält keine Rust-Archive
und exportiert keine Rust-ABI. Weitere Archivtypen, Konfigurationen
und die automatische Sprachauswahl im Spiel bleiben offen.

Auf Baum `1d15bedd` bestanden die fünf Fälle mit ursprünglicher
C++-Referenz und mit aus- und eingeschalteter XML-Option. Pro Fall
stimmten 4.369.520 Vergleichsbytes überein. Für jede der drei Tabellen
zählte die Probe im Rust-Pfad 23 Start-, 15 Text- und 23 Endereignisse.
Die sechs übernommenen Zeilen hatten die Indizes 7, 8, 254, 6, 7 und 254.
Der Bericht liegt in
`.local-build/current-dev/reports/20261215T014835.601402Z/BERICHT.md`.

Auch die vorherige Prüfung auf Baum `83be8536` bestand in allen drei Varianten.
Dieser Ausgangsstand verwendet für die beiden MERC-Mailtabellen und
Mineralien noch die drei allgemeinen XML-Übergänge. Der Bericht liegt unter
`.local-build/current-dev/reports/20261215T013611.719072Z/BERICHT.md`.
Drei getrennte Gegenproben mit privaten C++-Links in `20261215T013656.100291Z`
erkannten eine zusätzliche Spalte bei leerer Mine, einen vertauschten
Mailtyp und einen nachträglich veränderten alten Betreff.
Die Datei `bericht.json` enthält unter `xml_vfs_sha256` und `xml_pair_sha256`
die Prüfsummen der beiden Gruppen pro Konfiguration.
