# Stereomischer

`P710_RUST_AUDIO` schaltet die Berechnung in `sgp/NativeSoundMan.cpp` um.
Der [Rust-Kern](../ja2-core/src/audio.rs) addiert die Stimmen in der
Reihenfolge der Kanäle. `ja2_audio_pcm` interpoliert zwischen zwei
Stereoframes, beachtet das Ende der letzten Schleife und gibt Position,
Restschleifen und Endstatus zurück. Null Schleifen bedeutet endlose
Wiederholung. `ja2_audio_stream` verbraucht vorhandene Frames und
unterscheidet fehlenden Nachschub vom endgültigen Ende.
`ja2_audio_limit` begrenzt erst die Summe auf −1 bis +1.

## Schnittstelle

Die [C-ABI](src/lib.rs) zählt einzelne `float`-Samples, jeweils links und
rechts im Wechsel. Der Aufrufer garantiert für die Aufrufdauer die
Kapazität, gültige initialisierte Werte, exklusive Zielbytes und eine
unveränderte Quelle. Die Brücke prüft unter anderem gerade Länge,
Ausrichtung, Adressgrenzen und Überlappungen. Ungültige Zustände werden
vor dem Schreiben abgewiesen. Lautstärke und Panorama liegen zwischen
0 und 255. Die Mitte 128 trennt die beiden unterschiedlichen Divisoren.
Der PCM-Kern akzeptiert endliche nichtnegative Positionen bis 2⁵³ und
Schritte bis 2⁵². Bei mehreren Umläufen bestimmt er die Zahl vollständig
übersprungener Schleifen ganzzahlig. Die Engine verwendet Schritt 1.
Decoder, SDL-Gerät, Sperren und Pufferbesitz verbleiben im Adapter.

## Nachweise

`python3 -B rust/parity.py audio` vergleicht auf Baum `8692cea0` die
C++-Referenz und Rust einschließlich 256 Panoramawerten, Interpolation,
Schleifen, Ringumbruch, Unterlauf, Endstatus und mehreren Stimmen.
24.771 Prüfungen ergeben `ec807bf153a97e56`. Die 101.964 Bytes der
Samples und Stimmenzustände stimmen einschließlich der C++-Sanitizerprobe
überein. Ihr SHA-256 ist
`ce478db4255e4fc259b730c52c493d17c14b17d66549320d0e7197a0e90b9773`.
16 ABI-Prüfungen, vier Prüfungen des Rust-Aufrufwegs und 292 bestehende
Soundtests ergänzen die Matrix. Die [Spielprobe](../playtest/README.md#tonausgabe)
prüft zusätzlich den Weg bis zum virtuellen Ausgabegerät.

Der vollständige Lauf mit `--milestone --save-tests` bestand 137 C++-,
139 Rust-, acht Format- und sechs Sanitizer-CTests, 388 Cargo-Tests und
105 Helferprüfungen. Zwei separate Fixture-Tests waren ausgenommen.

## Audiokanäle

Auf Baum `df0930c7` berechnet [channels.rs](../ja2-core/src/audio/channels.rs)
die erste freie Stimme, ihre ID, Wiedergabeparameter, den Streamstatus
und den zu verdrängenden Cacheeintrag. Der Adapter übergibt unter der
bestehenden Sperre Werte für die 128 Plätze. Fertige Stimmen bleiben
belegt, bis die Engine sie freigibt. Die Kennung `0xffffffff` bleibt
reserviert. Die Standardlautstärke wird direkt übernommen, eine explizite
Angabe nach Begrenzung auf 127 verdoppelt. Beim Verdrängen entscheidet
die kleinste Trefferzahl, bei Gleichstand der erste zulässige Platz.

Die C++-Referenz vor dem Umbau, Rust und der Sanitizerlauf stimmen in
68.436 Prüfungen und 1.584.464 Zustandsbytes überein. SHA-256
`fac0045b59bd56c5aa8d001d59010e28442555802ca2699c06f99f0db0b05c6b`.
Sechs Gegenproben verändern die Rust-Rückgaben am Linker und belegen den
Weg bis zur tatsächlichen Auswahl, Wiedergabe und gespeicherten Meldung.
Der Lauf `20261215T065829.050411Z` bestand in 52,7 s mit 138 C++-, 141 Rust-,
acht Format- und acht Sanitizer-CTests sowie 399 Cargo-Tests und 105
Helferprüfungen. Zwei separate Fixture-Tests waren ausgenommen.
Der [Spielvergleich](../playtest/README.md#tonausgabe) dauerte 69,0 s,
die Prüfung des Release-Menüs 11,3 s. Das sind Laufzeiten der Prüfungen.

## Nachfüllen

[refill.rs](../ja2-core/src/audio/refill.rs) bestimmt das Wachstum des
PCM-Puffers, die nächste Lesemenge und die Behandlung von Schleifenende,
Leerdatei und ausbleibendem Fortschritt. Der C++-Adapter behält Decoder,
Speicherreservierung, Fehlertexte und Sperren. Er hält die Stimmensperre
während des Dekodierens frei. Beim Einfügen verwendet Rust die dann
gültige Leseposition und Füllmenge, weil die Ausgabe inzwischen Frames
entnommen haben kann. Das Budget bleibt auf die zu Beginn freie Menge
beschränkt. Es gilt derselbe Speichervertrag wie beim Mischen. Das Ziel
ist der gesamte initialisierte Ring und die Quelle der dekodierte Präfix.

Auf Baum `6a8168ab` liefen fünf synthetische WAV-Größen über den echten
Decoder mit knappem, genauem und zusätzlichem Speicher. Ein weiteres
Stereosignal erprobte einen und drei Durchläufe, endloses Abspielen,
Ringumbruch, das Nachfüllen nach einer Entnahme sowie erneutes Aufrufen
nach dem Ende. 241.678 Prüfungen und 966.640 Bytes stimmten mit dem
ursprünglichen C++-Pfad überein. SHA-256
`461d431bc74f7b311d0778ba17edb6e8597535b339e4565dab4202d78ff6bb88`.
Zehn zusätzliche Prüfungen belegen die Übernahme veränderter Rückgaben,
Ablehnung von Überlappungen und Kapazitätsgrenzen. Nur der kontrollierte
WAV-Vergleich belegt bytegleiche Samples. Andere Codecs und gleichzeitiges
Dekodieren unter Last wurden damit nicht separat verglichen.

`20261215T070507.402913Z` bestand in 41,9 s mit 139 C++-, 143 Rust-, acht
Format- und zehn Sanitizer-CTests sowie 408 Cargo-Tests und 105
Helferprüfungen. Zwei separate Fixture-Tests waren ausgenommen. Der
[Spielvergleich](../playtest/README.md#tonausgabe) dauerte 68,7 s,
die Release-Menüprüfung 10,7 s.

## Zeitsteuerung

[schedule.rs](../ja2-core/src/audio/schedule.rs) berechnet die 50-ms-Sperre,
die Position in Millisekunden, Parametergrenzen und die Fälligkeit für
Umgebungsgeräusche. Ein noch gesperrter gleichnamiger Eintrag hat Vorrang
vor jedem freien Platz. Ist die Tabelle voll, rotiert der Ersatzeintrag.
Die Position verwendet auch bei fertigen, noch belegten Kanälen die
ursprüngliche Startzeit und die unteren 32 Bit der SDL-Uhr. Die Engine
hält die Sperre und liefert Uhr, Dateinamensvergleich und Zufallswerte.

Auf Baum `d62c9a71` stimmen bei 175.801 Prüfungen 1.017.008 Bytes mit
dem ursprünglichen C++ überein. SHA-256
`46090fbd1b11f48751c958d5190dde1af9d27a04dbdabee1e51b4a054d9e4104`.
Die Probe nutzt eine synthetische WAV-Datei über FileMan und VFS, eine
kontrollierte SDL-Uhr und eine vorgegebene Zufallsfunktion. Sie prüft
256 Kombinationen expliziter und ausgelassener Parameter, vertauschte
Grenzen, manuelle und zeitgesteuerte Geräusche, belegte Instanzen,
Reihenfolge der Zufallsabfragen, alle Sperrplätze und Zählerumläufe.
Zehn weitere Prüfungen einschließlich des Testaufbaus belegen veränderte
Rust-Rückgaben am Verbraucher.

`20261215T071116.882570Z` bestand in 65,8 s mit 140 C++-, 145 Rust-, acht
Format- und zwölf Sanitizer-CTests sowie 420 Cargo-Tests und 105
Helferprüfungen. Zwei separate Fixture-Tests waren ausgenommen. Der
[Spielvergleich](../playtest/README.md#tonausgabe) dauerte 68,3 s,
die Release-Menüprüfung 10,9 s.

## Schaltflächenklänge

[button.rs](../ja2-core/src/audio/button.rs) bestimmt das Klangschema
aus dem aktuellen Bildschirm, die Aktion für ein Mausereignis und das
Ergebnis der Wiedergabe. Die acht Klangpaare werden als Werte übergeben.
Die Engine prüft weiterhin die Lebensdauer der Schaltfläche und schützt
vor rekursiven Aufrufen. Sie behält die Dienste, Funktionszeiger und den
Dateinamen für gesperrte Schaltflächen.

Die C++-Referenz und Rust auf Baum `fcd17283` lieferten bei 401.083
Prüfungen dieselben 1.620.704 Bytes einschließlich der Callbackparameter.
SHA-256 `71818442cbbdb76517037545298ee0977be5fec90d9eb3837b123144dc634cd2`.
Die Probe setzt jeden vorzeichenbehafteten Schemaverweis bei 34
Bildschirmkonfigurationen. Sie ruft alle 256 gespeicherten Schemata mit
allen 256 Ereignisbytes sowie drei weiteren Ganzzahlgrenzen auf. Bei
gültigen Klangpaaren variiert sie die verfügbaren Dienste, fehlende
Samples und den Rückgabewert. Sechs Prüfungen einschließlich des
Testaufbaus belegen die Übernahme veränderter Rust-Rückgaben.
Die 209 bestehenden Prüfungen bleiben separat erhalten.

`20261215T071806.429383Z` bestand in 68,0 s mit 142 C++-, 148 Rust-, acht
Format- und 15 Sanitizer-CTests sowie 425 Cargo-Tests und 106
Helferprüfungen. Zwei separate Fixture-Tests waren ausgenommen.
Der [Spielvergleich](../playtest/README.md#tonausgabe) mit Ton dauerte
66,6 s und die Release-Menüprüfung 10,9 s. Die zusätzliche Pflichtprüfung
der Sample-Aufrufe lief anschließend auch ohne Tonausgabe in 64,0 s.


## Medienquellen

Auf Baum `92869c25` nutzen die FFmpeg-Rückrufe in `NativeAudioDecoder.cpp`
und `NativeVideoDecoder.cpp` unter `P710_RUST_AUDIO` dieselben
[Leseregeln](../ja2-core/src/media.rs). Die [ABI](src/media.rs)
überträgt nur Zahlen. Die Länge stammt aus `FileGetSize` oder dem
32-Bit-Argument von `OpenMemory`. Der Positionswert liegt zwischen null
und Dateigröße. Der gelesene Gesamtumfang über mehrere Durchläufe
läuft wie der alte 64-Bit-Zähler bei Überlauf um.

- `ja2_audio_media_read` prüft Ziel und Anforderung vor dem Dateiende.
  Die Ausgabe begrenzt die Länge, zerlegt die Position bei Bedarf in
  zwei FileMan-Schritte bis je `INT32_MAX` und liefert die Folgezähler.
  C++ übernimmt sie erst nach vollständiger Kopie. Ein kurzer Lesezugriff
  kann wie bisher einen Teil des Ziels verändern, ohne die Zähler
  fortzuschreiben. Lesefehler bleiben im jeweiligen Decoder vermerkt.
- `ja2_audio_media_seek` priorisiert `AVSEEK_SIZE`, entfernt
  `AVSEEK_FORCE` und prüft vorzeichenbehaftete Abstände zum Anfang,
  zur aktuellen Position oder zum Ende. Die Dateigröße selbst ist
  eine zulässige Position. Die Größenabfrage bewegt den Zeiger nicht.

Dateihandles, Speicher, Zeiger, Sperren, Ausnahmen, AVIO und die Codecs
bleiben in C++. Beim Audiozugriff endet die Dateisperre vor Übernahme
der Zähler, beim Videozugriff danach. Für beide Varianten vergleichen
die nativen Tests Speicher- und Dateizugriffe, Grenzwerte und Fehler
mit den bisherigen Rückrufen aus `ee14f4b`. 139 Fälle ergaben dieselben
18.706 Bytes, SHA-256
`98171fd63373e423181c72c181f38276a03217c13be624f79764383c910046b3`.
Hinzu kommen 56.576 [ABI-Prüfungen und 162 Prüfungen am Aufrufer](tests/media_check.h),
sieben Rust-Tests und 25 erkannte lokale Gegenproben.

Die Abnahme `20261216T101743.535857Z` dauerte 141,4 s mit 450 C++-,
458 Rust-, acht Format- und 18 Sanitizer-CTests, je 27 Spielstandtests
in beiden Builds, 1.263 Cargo-Tests und 249 Helferprüfungen. Zwei
Fixture-Tests bleiben separat. Die Release-Menüprüfung dauerte 15,6 s.
[Spielberichte](../playtest/README.md#medienquellen) und lokale
Zusatzproben liegen unter `.local-build/astra-avio-92dcfcf8/`.

`audio.native_codec_streams` erwartet `/usr/bin/ffmpeg` und gehört auf
dieser VM ohne dieses Programm nicht zur Abnahme. Für einen Zusatzlauf
erhielten beide unveränderten Testprogramme über ihr Encoderargument
den lokalen Helfer `encode.py` mit vorhandenem LAME und libsndfile.
Beide bestanden je 1.544.753 Prüfungen. Der erste MP3-Versuch mit
libsndfile verfehlte die Frequenzprüfung, mit LAME bei 192 kbit/s
bestanden die unveränderten Grenzen. Eine zweite Probe mit `pcm.py`
verglich dieselben Eingabedateien direkt. WAV, MP3, Vorbis und erneut
abgetastetes WAV lieferten je 384.000 gleiche PCM-Bytes, zusammen 1.536.000.
Die Ergebnisse stehen in `avioAudio2.log` und `avioPcm.log`.
Encoderoptionen des FFmpeg-Programms und physische Audioausgabe sind offen.

## Videodecoder

Auf Baum `919a8402` nutzt `NativeVideoDecoder.cpp` unter `P710_RUST_AUDIO`
vier [Wertübergänge](src/movie.rs) des [Videokerns](../ja2-core/src/movie.rs).

- `ja2_audio_movie_layout` begrenzt beide Achsen auf 4.096 und die
  Bildfläche auf 4.096 × 2.160 Pixel. Die RGB565-Zeilen belegen ein
  Vielfaches von 64 Bytes. C++ addiert das FFmpeg-Padding.
- `ja2_audio_movie_cadence` prüft die Rate zwischen 0,1 und 1.000 Bildern
  pro Sekunde und rundet die Standarddauer auf Millisekunden. Bei genau
  einer halben Millisekunde rundet es auf.
- `ja2_audio_movie_time` prüft den Ursprung, die vorzeichenbehaftete
  Differenz und die Reihenfolge der Zeitstempel. Gleichheit ist zulässig.
  Fehlt der Zeitstempel, gilt der vorgemerkte Zeitpunkt. Der erste
  gültige Zeitstempel bleibt auch bei einem späteren Fehler gesetzt.
  Das nächste Bild darf höchstens 10.000 ms dauern und das Ende muss
  in 32 Bit passen. Die Skalierung der Zeitbasis übernimmt FFmpeg.
- `ja2_audio_movie_step` entscheidet über Empfang, Lesen, Paketgrenzen,
  Überspringen, Senden und Leeren. Die Prüfung auf beschädigte Pakete
  und die 32-MiB-Grenze gehen der Streamauswahl vor. Die 65.536. Runde
  kann noch ein Bild oder einen konkreten Fehler liefern.

C++ besitzt die Puffer und FFmpeg-Kontexte, prüft das gelieferte Bild,
konvertiert die Pixel, führt die Bibliotheksaufrufe und Freigaben aus
und bewahrt die ursprünglichen Fehlertexte und Codes. Die ABI enthält
nur Zahlen. Strukturgrößen sind in beiden Sprachen geprüft.

Der native Treiber mit skriptgesteuerten Codec- und Paketantworten
verwendet das echte `av_rescale_q`. 67 Fälle lieferten mit den ursprünglichen
Funktionsabschnitten aus `d7c3e8a` sowie beiden neuen Builds dieselben
9.707 Bytes einschließlich Fehlern, Zählern und Zeitwerten, SHA-256
`17220159c275382b7edec5afb832088b7446069e0f08792cb32c44c7e8a9d82d`.
[1.748.705 ABI-Prüfungen und zehn gezielte Rückgabeänderungen](tests/movie_check.h)
ergänzen sechs Rust-Tests und 25 erkannte lokale Gegenproben.

Die Abnahme `20261216T103323.290849Z` bestand in 135,8 s mit 451 C++-,
461 Rust-, acht Format- und 21 Sanitizer-CTests, je 27 Spielstandtests
in beiden Builds, 1.269 Cargo-Tests und 250 Helferprüfungen. Zwei
Fixture-Tests bleiben separat. Die Release-Menüprüfung dauerte 14,9 s.
Der [Spielvergleich](../playtest/README.md#videodecoder) prüft den echten
Decoder mit erzeugten AVI-Filmen.


## Audiodecoder

Auf Baum `47272e1a` nutzt `NativeAudioDecoder.cpp` unter `P710_RUST_AUDIO`
fünf [Einstiege](src/decode.rs) des [Audiokerns](../ja2-core/src/decode.rs).

- `ja2_audio_decode_frame` prüft 1 bis 32.768 Samples, 8.000 bis 192.000 Hz
  und ein bis acht Kanäle. Es unterscheidet erstmalige Einrichtung,
  Wiederverwendung und Formatwechsel. FFmpeg vergleicht die Kanalanordnung.
- `ja2_audio_decode_limit` bestimmt die Zahl der Stereopaare im Puffer,
  höchstens 65.536. Im Nachlauf steigt der Bedarf zunächst auf mindestens
  128, auch bei einer negativen FFmpeg-Antwort.
- `ja2_audio_decode_pcm` prüft die tatsächlich ausgegebenen Werte auf
  NaN und Unendlich. Der C++-Vektor bleibt während des Aufrufs stabil.
  Seine gerade Länge in `float` begrenzt das ausgerichtete, initialisierte
  Präfix aus zwei Werten pro Paar. Nur dieses Präfix wird ausgeliehen.
- `ja2_audio_decode_step` führt durch Empfang, Umwandlung, Paketwahl,
  Senden und Leeren. Die Größenprüfung geht der Streamauswahl vor.
  Bei einem Sendefehler bleibt das vorgemerkte Paket erhalten.
  Die Arbeit ist auf 65.536 Runden begrenzt.
- `ja2_audio_decode_read` entscheidet bei bis zu 16.384 Paaren pro
  Leseaufruf über Nachfüllen, Kopieren, Abschluss und Fehler.

C++ behält FFmpeg-Aufrufe, Formatumwandlung, Puffer, Kopien und Freigaben.
Für 54 Fälle mit gesteuerten Antworten lieferten die ursprünglichen
Funktionsabschnitte aus `3ab9430` und beide neuen Builds dieselben 34.182
Bytes einschließlich Werte, Zustände, Fehler und Aufrufreihenfolge,
SHA-256 `a4cb248ba415a2ad53e7e4de1fc701f845a76c31a6dc655e4ee2b35b1744bc59`.
[289.115 ABI- und 50 Übernahmeprüfungen](tests/decode_check.h) ergänzen
13 Rust-Tests und 25 erkannte lokale Gegenproben. Der separate native
ASan/UBSan-Lauf mit Leckprüfung bestand nach Wiederholung außerhalb der
Sandbox. Darin verhinderte die Prozessbeschränkung die Leckprüfung.

Beide nativen Decoderprogramme bestanden je 1.544.753 Prüfungen. Für
WAV, MP3, Vorbis und neu abgetastetes WAV stimmten je 384.000 PCM-Bytes
auch mit dem früheren C++-Lauf der Medienquellen überein. Wie dort
erzeugten LAME und libsndfile die Testdateien. Das FFmpeg-Kommandozeilenprogramm
fehlt. Lokale Skripte und Nachweise liegen unter
`.local-build/astra-snd-919a8402/` in `reference.py`, `pcm.py`,
`sndOracle.log`, `sndAudio.log` und `sndPcm.log`.

Die Abnahme `20261216T105012.830122Z` bestand in 118,3 s mit 452 C++-,
464 Rust-, acht Format- und 24 Sanitizer-CTests, je 27 Spielstandtests
in beiden Builds, 1.282 Cargo-Tests und 253 Helferprüfungen. Zwei
Fixture-Tests bleiben separat. Die Release-Menüprüfung dauerte 15,4 s.
Der [Spielvergleich](../playtest/README.md#audiodecoder) prüft die
unveränderten Tonspuren der drei Startfilme im RAM.

## Audiocache

Auf Baum `02dfa2d2` nutzt `NativeSoundMan.cpp` unter `P710_RUST_AUDIO`
vier [Wertschnittstellen](src/cache.rs) des [Cachekerns](../ja2-core/src/audio/cache.rs).

- `ja2_audio_cache_key` normalisiert ASCII-Großbuchstaben und umgekehrte
  Schrägstriche in Blöcken zu 64 Bytes. Der letzte Block ist mit Nullen
  aufgefüllt. Nur die ursprüngliche Länge wird übernommen. C++ bestimmt
  das Ende des Namens an der ersten Null.
- `ja2_audio_cache_change` gibt Flags und Trefferzähler gemeinsam zurück.
  Der Zähler läuft mit 32 Bit um. Endlosschleifen sperren den Eintrag.
  Beim Stoppen der Zufallstöne verlieren nur deren Einträge das Zufalls-
  und das Sperrbit.
- `ja2_audio_cache_admit` entscheidet nach dem Dekodieren über Aufnahme
  und Verdrängung. Die Dateisuche wird unter der Sperre wiederholt.
  Ein zwischenzeitlich eingetragener Ton hat Vorrang. Die Messungen
  folgen der bisherigen Reihenfolge aus Cachebelegung, Gesamtbelegung und
  freiem Platz. Nach jeder Verdrängung beginnen sie bei der Cachebelegung.
  Bereits entfernte Einträge bleiben bei einem späteren Fehlschlag entfernt.
- `ja2_audio_cache_rule` prüft das Speicherlimit, den Dateischwellwert,
  die Freigabe und das gemeinsame 64-MiB-Limit. `SoundPlay` lehnt Dateien
  ab dem Schwellwert ab. Null setzt den Schwellwert auf 256 × 8.024 Bytes.
  Explizites Laden bleibt davon unabhängig. Eine beendete, noch belegte
  Stimme schützt ihr Sample. Eine Sperre allein verhindert die explizite
  Freigabe nicht.

C++ behält Sperren, Dateizugriff, Namen, PCM-Speicher, Streams und Rückrufe.
Die neuen Funktionen benötigen weder Zeiger noch einen zweiten Cache.
Der native Test löst am echten Decoder drei Zustandswechsel während des
Ladens aus. Ein zweiter Aufruf trägt dieselbe Datei ein, das Budget sinkt
oder die Tonverwaltung wird beendet. Die Abläufe sind seriell nachgestellt.
Weitere Fälle prüfen die Gesamtgrenze und eine Überschreitung um vier Bytes
für Cache, Speicherpuffer und Stream einschließlich laufender Wiedergabe.

Die unveränderte C++-Implementierung aus `afe722c` und beide neuen Builds
lieferten bei 546 Prüfungen identische 1.884 Bytes, SHA-256
`9aee298fd72a55f8fe23f0c8f14aff8155c6b6b51157ceadf833fc5b2cdb66b5`.
[47.142 ABI- und 30 Übernahmeprüfungen](tests/cache_check.h) ergänzen
neun Rust-Tests und 18 erkannte lokale Gegenproben. Die erwarteten
Fehlertexte sind geprüft. Im Testprozess sind ihre zusätzlichen
SDL-Protokollzeilen für die Dauer der Probe unterdrückt.

Die Abnahme `20261216T111130.759648Z` bestand in 33,5 s mit warmem Cache.
453 C++-, 467 Rust-, acht Format- und 27 Sanitizer-CTests, je 27
Spielstandtests in beiden Builds, 1.291 Cargo-Tests und 254 Helferprüfungen
bestanden. Die beiden Fixture-Tests liefen separat. Die erste Abnahme
`20261216T110706.174538Z` vor der Anpassung des Spielprüfers dauerte
122,0 s. Die Release-Menüprüfung dauerte 15,7 s.
Das lokale Verzeichnis `.local-build/astra-cache-47272e1a/`
enthält `reference.py`, `cacheRefFinal.log`, `cacheOracle4.log` und
`auftraege.json`. Der [Spielvergleich](../playtest/README.md#audiocache)
prüft die Rückgaben im realen Ablauf.

## Stimmensteuerung

Auf Baum `3c650a80` nutzt `NativeSoundMan.cpp` unter `P710_RUST_AUDIO`
drei [Einstiege](src/voice.rs) des [Stimmenkerns](../ja2-core/src/audio/voice.rs).

- `ja2_audio_control` unterscheidet aktive, fertige und fehlende Stimmen.
  Es prüft Stopp, Wiedergabe, Lautstärke und Panorama. Ein expliziter
  Lautstärkewert wird auf 127 begrenzt und verdoppelt, der Standardwert
  nur begrenzt. Die Abfrage halbiert beide mit ganzzahliger Rundung
  nach unten.
- `ja2_audio_select` wählt aus den 128 Plätzen alle belegten, nur
  fertige, nur Zufallstöne oder aktive Stimmen. Maßgeblich für den
  Zufallsstopp ist das Zufallsbit des zugeordneten Cacheeintrags.
  C++ entfernt die ausgewählten Stimmen in aufsteigender Reihenfolge
  unter der Sperre. Nach dem Entsperren gibt es vor jedem Rückruf die
  zugehörigen Ressourcen frei. Im Rückruf gestartete Stimmen bleiben
  erhalten.
- `ja2_audio_history` verwaltet die letzten 256 beendeten Streams.
  Der 32-Bit-Schreibzähler läuft um. Eine Wiedervergabe der Kennung
  entfernt alle früheren Treffer, ohne die Position zu verschieben.
  Eine Abfrage findet den ersten physischen Treffer. Eine vorhandene
  Stimme hat Vorrang. Die Historie überdauert den Neustart des
  Soundmanagers.

C++ besitzt die Stimmen, Zeiger und Rückrufe. Die Historie liegt als
einziges statisches, vollständig initialisiertes und vierfach ausgerichtetes
Objekt von 2.052 Bytes in C++. Die Sperre schützt auch Abfragen.
Der Adapter prüft Nullzeiger, Ausrichtung und Adressgrenze vor der
exklusiven Ausleihe für genau einen Aufruf. Die beiden anderen Einstiege
verwenden ausschließlich Werte.

Der C++-Stand `a98274d` und beide neuen Builds lieferten je 19.982
Prüfungen und 65.492 gleiche Bytes, SHA-256
`36ed905d0d82b4cec00ddc299c452ab74849a8a24cb36a2a9db02e548cc0f098`.
[50.689 ABI- und 25 Übernahmeprüfungen](tests/voice_check.h)
ergänzen zwölf Rust-Tests und 18 erkannte lokale Gegenproben. Eine
versetzte Schreibposition fiel erst bei zwei gleichen Kennungen beidseits
des Ringendes auf. Der Test räumt auch beim Fehlschlag die Rückrufe vor
dem Ende ihrer Testdaten ab. Das separate chronologische Modell prüft
6.000 Zustandsänderungen einschließlich Lücken und Mehrfacheinträgen.

Die Abnahme `20261216T112100.223774Z` bestand in 178,8 s mit 454 C++-,
470 Rust-, acht Format- und 30 Sanitizer-CTests, je 27 Spielstandtests
in beiden Builds, 1.303 Cargo-Tests und 255 Helferprüfungen. Zwei
Fixture-Tests liefen separat. Der erste Versuch endete wegen einer
Leerzeile nach einem Testattribut bei Clippy. Die [Spielprobe](../playtest/README.md#stimmensteuerung)
prüft die Rückgaben direkt an der Schnittstelle. Die Release-Menüprüfung
dauerte 15,1 s. Unter `.local-build/astra-voice-02dfa2d2/` liegen
`reference.py`, `voiceMut3.log`, `voiceOracle.log` und `auftraege.json`.

## Musiksteuerung

Auf Baum `bea437d9` steuert [Rust](../ja2-core/src/audio/music.rs)
unter `P710_RUST_AUDIO` den Moduswechsel, die Wahl einer Titelliste,
den Lautstärkeverlauf und die Reaktion auf einen beendeten Titel.
[`ja2_audio_music`](src/music.rs) übernimmt einen Zustand von 20 Bytes
und gibt ihn mit Aktion, Argument und Ergebnis in 32 Bytes zurück.
Alle Werte einschließlich der vorzeichenbehafteten Schrittweite und
der beiden 8-Bit-Zähler werden kopiert. Es werden keine Zeiger ausgeliehen.
C++ übernimmt den nächsten Zustand vor jedem externen Aufruf. So sieht
ein synchroner Rückruf den passenden Zwischenstand. Das Entladen kann
seinerseits den Modus ändern. Rust prüft danach die aktuellen Zähler.

Die Lautstärke bleibt auf 127 begrenzt. Ein fehlgeschlagener Start
zählt bei den kurzen Abschlussstücken als Versuch. Beim Wiederherstellen
wird nach diesen Stücken die ruhige Liste gewählt. Nachttitel prüft
C++ nur bei Bedarf. Dateisuche, Zufallsquelle, Taktgeber, Streamzugriffe
und die eigentliche Freigabe der Spielwelt bleiben in C++. Die bestehende
Annahme einer nicht leeren Pflichtliste bleibt unverändert.

Der C++-Stand `7631f50` und beide neuen Builds lieferten je 55.503
Prüfungen mit 28.359 Ereignissen und 907.488 gleichen Bytes, SHA-256
`8143ba2d26ba23709909596d8bb7673abd82c0ac404ef75ba082eb901ee99206`.
Eine nachträgliche Gegenprobe wählte noch während des Titelstarts den
vorherigen Modus. Der Erstentwurf aktualisierte das Feld für den alten
Modus zu spät. Der neue Test scheiterte vor der Korrektur bei Prüfung
31.639. Danach bestanden auch die [380.160 ABI- und 65
Übernahmeprüfungen](tests/music_check.h) mit neun gezielten Eingriffen.
Die Tests erkannten alle 24 lokalen Varianten mit eingebauten Fehlern.

Die Abnahme `20261216T115243.172323Z` bestand in 134,1 s mit 455 C++-,
473 Rust-, acht Format- und 33 Sanitizer-CTests, je 27 Spielstandtests,
1.314 Cargo-Tests und 258 Helferprüfungen. Zwei Fixture-Tests liefen
separat. Die [Spielprobe](../playtest/README.md#musiksteuerung) prüft
die Rückgaben im Programm. Der Release-Menülauf dauerte 30,0 s.
Unter `.local-build/astra-music-3c650a80/` liegen `reference.py`,
`musicMut2.log`, `musicReviewBefore.log`, `musicReviewAfter.log`,
`musicOracleV2.log` und `auftraege.json`.

## Titellisten

Auf Baum `459b5724` gibt [Rust](../ja2-core/src/audio/playlist.rs)
unter `P710_RUST_AUDIO` die Suchfolge von `InitializeMusicLists` vor.
[`ja2_audio_catalog`](src/playlist.rs) erhält die Position und das
Ergebnis der vorhergehenden Vorprüfung. Die 44 Rückgabebytes enthalten
Aktion, Liste, Index und ein 32-Byte-Feld für den nummerierten Namen
einschließlich Abschlussnull. Alle Felder sind initialisiert. Die
Schnittstelle verwendet ausschließlich Werte.

Nach dem ersten Titel der Liste für Gefechtsmusik prüft die Engine,
ob `battle B` vorhanden ist. Bei einem Treffer wird derselbe Name
noch einmal gesucht, andernfalls `tensor B`. Erst die zweite Suche
darf einen Titel aufnehmen. Nach 15 regulären Suchen und einer
Vorprüfung folgen je 100 Suchen in elf Listen, auch hinter Lücken.
Rust erzeugt die Nummern 00 bis 99 direkt als zwei ASCII-Ziffern.
C++ behält die exportierten Tabellen `szMusicList` und `MusicLists`,
die 64-Byte-Einträge, den VFS-Aufruf und die Freigabe. Die
[Erweiterungssuche](../ja2-file-ffi/README.md) hat ihren eigenen Schalter.
Die spätere Zufallsauswahl aus einer leeren Pflichtliste ist ungeprüft.

Der C++-Stand `b5aafd3` und beide neuen Builds lieferten je 28.464
Prüfungen und 808.948 identische Bytes, SHA-256
`dade884f440936c787a5dfe7d5d9f61e76744d204ae387004d0cd58124ac9329`.
Geprüft sind auch wiederholtes Anhängen, wechselnde Treffer zwischen
Vorprüfung und Suche, vollständige und leere Listen und alle Füllbytes.
Die [5.610 ABI- und 6.753 Übernahmeprüfungen](tests/catalog_check.h)
umfassen vier Eingriffe in die Rückgaben. Alle 16 lokalen Varianten
mit eingebauten Fehlern fielen auf.

Die Abnahme `20261216T120249.536190Z` bestand in 156,9 s mit 456 C++-,
476 Rust-, acht Format- und 36 Sanitizer-CTests, je 27 Spielstandtests,
1.317 Cargo-Tests und 259 Helferprüfungen. Zwei Fixture-Tests liefen
separat. Das Release-Spiel erreichte das Menü im Lauf
`20261216T120841.142260Z` (14,3 s). Für die
[Spielvergleiche](../playtest/README.md#titellisten) und Komponenten
liegen unter `.local-build/astra-playlist-bea437d9/` die Nachweise
`reference.py`, `playlistMut.log`, `playlistOracle.log` und
`auftraege.json`.


## Pegel und Panorama

Unter `P710_RUST_AUDIO` übernimmt `ja2_audio_gain` die Begrenzung der
Sprach- und Effektregler auf 127 sowie beide Pegelrechnungen. Division
und Produkt runden jeweils in einfacher Genauigkeit, erst die Addition
von 0,5 erfolgt in doppelter Genauigkeit. Ein ganzzahliges Testmodell
prüft die Zwischenschritte unabhängig. `ja2_audio_space` erhält
ausschließlich sechs 16-Bit-Koordinaten und den vorzeichenbehafteten
Ausgangspegel. Es bestimmt beide Panoramen, die stufenweise Absenkung
sowie die kontinuierliche Dämpfung entlang der Bildschirmdiagonale.
Schwellen bei 64 und halber Breite sind strikt. Die Verkürzung der
Zwischenwerte auf 16 Bit schließt den Abstand −32.768 ein.

`Utils/Sound Control.cpp` verwaltet Regler, ungültige Kacheln und die
Bildschirmprojektion. Bei anderer Rundungsrichtung als `FE_TONEAREST`
bleiben die Gleitkommarechnungen in C++. Rust lehnt den Überlauf vor
der Umwandlung in einen 32-Bit-Pegel, zu große 16-Bit-Radien und eine
Null-Diagonale bei positivem Abstand ab. Der Adapter fällt dabei auf den
Altpfad zurück. Dessen undefinierte Konvertierungen bleiben offen.
Neun solche Pegelfälle aus der Vorprobe zählen nicht zum Vergleich.

Der unveränderte Stand `6fe8f14` und beide Neubauten liefern bei 732.668
Prüfungen dieselben 1.212.620 Bytes mit SHA-256
`4aeb2bdde4df7181dadeb2bfe771834bd45563ff6dd0350bf0811cd95076c0ea`.
Hinzu kommen 92.070 ABI- und 40 Übernahmeprüfungen einschließlich der
anderen drei Rundungsrichtungen. Alle 25 gezielten Änderungen der Referenz
fielen auf. Der gezielte Lauf `20261216T121214.670892Z` dauerte 10,9 s.
Die Gesamtabnahme `20261216T121547.477849Z` bestand in 179,3 s mit
457 C++-, 479 Rust-, acht Format- und 39 Sanitizer-CTests, je 27
Spielstandtests, 1.323 Cargo-Tests und 261 Helferprüfungen. Zwei
Fixture-Tests liefen separat. Das Release-Spiel erreichte das Menü im Lauf
`20261216T122537.517777Z` (15,7 s). Unter
`.local-build/astra-levels-459b5724/` liegen `reference.py`,
`levelsMut2.log`, `levelsOracle.log` und `auftraege.json` mit den
[Spielvergleichen](../playtest/README.md#pegel-und-panorama).

## Räumliche Tonquellen

Im lokalen Audiostand W entscheidet [der Rust-Kern](../ja2-core/src/audio/position.rs)
über zehn Plätze, die erste Lücke, die Suchgrenze und den nächsten
Auftrag je Quelle. Nach Freigabe des letzten belegten Platzes bleibt
die bisherige Suchgrenze erhalten. Der Pegel einer verdeckten Figur
ist auf zehn begrenzt. Für feste Quellen gilt anschließend mindestens
fünf. [Die Schnittstelle](src/position.rs) verarbeitet Werte.
`Utils/NativePositionSound.inc` behält die Einträge, Zeiger, tatsächlichen
Wiedergabekennungen und die Aufrufe des Tonsystems.

Die unveränderte Referenz H, der separate Rust-Lauf sowie C++, Rust
und die C++-Sanitizer-Variante aus W liefern dieselben 159.012 Bytes
mit SHA-256
`7c25cdb18e3fbe30d21278a2b2bdf4aeeebbe864a8f591efc0a01d65c2b3f02e`.
Die Matrix prüft 33.966 Fälle mit Digest `0x180434f3d328ae21`.
Hinzu kommen 320.764 ABI- und 29 Übernahmeprüfungen. Alle 29 gezielten
Änderungen an der Referenz fielen auf. Die lokalen Belege liegen unter
`.local-build/astra-position-e702d296/` in `reference.py`, `positionMut.log`,
`plain.bin` und `rust-standalone.bin`.

Im Fokuslauf `20261216T123447.227956Z` (10,5 s) wechselte allein
`P710_RUST_AUDIO`. 16 bzw. 40 CTests bestanden. Der Audio-Meilenstein
`20261216T152811.728971Z` (58,6 s) rekonstruierte den Baum bytegleich.
458 C++- und 482 Rust-CTests einschließlich je 27 Spielstandtests,
acht Format- und 42 Sanitizer-CTests bestanden. Hinzu kamen 1.327
Cargo-Tests, zwei separate Fixture-Tests und 263 Helferprüfungen.
Das Release-Spiel mit allen 29 Schaltern erreichte im Lauf
`20261216T153218.783868Z` (16,2 s) das Menü und endete regulär.
Die [Spielproben](../playtest/README.md#räumliche-tonquellen) trennen
reguläre Aufrufe von den drei künstlich eingesetzten Quellen.

## Umgebungsklänge

Unter `P710_RUST_AUDIO` erzeugt der [Rust-Kern](../ja2-core/src/audio/ambient.rs)
die Dateinamen für alle 256 Kennungen, dekodiert die einzelnen
116-Byte-Sätze der BAD-Dateien und ermittelt die täglichen Zeitfenster.
Die [drei Exporte](src/ambient.rs) tauschen ausschließlich Werte aus.
Die 100 Namensbytes dürfen vor dem Präfix `AMBIENT\` höchstens 91
Nutzbytes enthalten. Nach der neuen Abschlussnull bleiben alle übrigen
Bytes und die drei Füllbytes vor der Lautstärke erhalten.
Die vier Zeitfenster beginnen bei Tagesminute 407, 425, 1257 und 1275.
Die Nacht dauert 572 Minuten über Mitternacht.

`TileEngine/Ambient Control.cpp` öffnet und liest über FileMan und behält
die Tabelle. `TileEngine/environment.cpp` fragt die Zeitkategorie für
jeden Satz erst ab, wenn der vorherige Rückruf abgeschlossen ist.
Unbekannte Kategorien erzeugen kein Ereignis. C++ behält
Ereignisverwaltung, Regenstopp, Lautstärkeregler und Tonwiedergabe.

### Fehlerfälle im BAD-Lader

- Bei vollständig gelesenem Kopf mit mehr als 100 Sätzen schließen beide
  Varianten die Datei vor dem ersten Satz und stellen die vorherige Anzahl
  wieder her. Eine negative Anzahl löst wie im Original keine Satzlesung aus.
- Bei zu langem oder nicht abgeschlossenem Namen bleibt der vorherige
  Inhalt dieses Platzes erhalten. Nur die bereits erfolgreich gelesenen
  Sätze zählen. Auch ein direkter Aufruf mit diesem Index erhält keinen
  rohen, ungeprüften Namen aus dem abgelehnten Satz.
- Bei kurzem Lesen bleiben die geschriebenen Teilbytes wie bisher im
  Ziel. Der Lader schließt die Datei auch bei diesem Abbruch. Bei einer
  Leseausnahme hat FileMan sie bereits freigegeben. Ein Fehler beim
  Schließen nach erfolgreichem Lesen propagiert weiterhin.
- Ein beschädigter Teilkopf kann eine ungültige Anzahl hinterlassen.
  Die Tagesplanung liest höchstens 100 Einträge. `SetupNewAmbientSound`
  weist einen Zugriff außerhalb der Tabelle und fehlende Abschlussnull mit
  `NO_SAMPLE` ab. Der historische Getter kann weiterhin einen unplausiblen
  Zähler liefern. Er hat im Produktbaum keinen Aufrufer.

Die unabhängige F10-Referenz aus dem Baum `c0d37f7e`, der C++- und der
Rust-Pfad auf `e544e864` sowie der C++-Sanitizer-Lauf ergeben bei den
definierten Vergleichsfällen jeweils 13.010 Prüfungen und 258.236
bytegleiche Ausgabebytes mit SHA-256
`94cd5f930353cf23fd4c7cb19660924ac787c41fe834cd8e49f76fad92cb4dee`.
Die Fehlerfälle liefen separat mit 584 Prüfungen auf den abgesicherten
Varianten. Hinzu kamen 38.147 ABI- und 488 Weiterleitungsprüfungen in Rust-Builds.
Veränderte Rückgaben für Pfad, Felder, Ablehnung, Start und Dauer
und ein ausgelassenes Zeitfenster erreichten die Verbraucher.

Der Fokuslauf `20261216T173921.920093Z` bestand mit 18 und 44 CTests.
Der Meilenstein `20261216T173420.399461Z` bestand mit 461 und 487 CTests,
je 27 Spielstandtests eingeschlossen, acht Format- und 46 Sanitizer-Tests.
Die [Spielprobe](../playtest/README.md#umgebungsklänge) prüft
Originaldaten und eine Datei mit Vorrang im privaten Profil.
