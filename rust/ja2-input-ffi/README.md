# Eingaben und Tastenbelegung

`P710_RUST_INPUT` aktiviert die [Anbindung](../../patches/rust-input-keys-b465.patch)
an die [Rust-Funktionen](../ja2-core/src/input.rs). Der Schalter ist
standardmäßig aus. Der vollständige Build über `rust/build.py` aktiviert
ihn mit den übrigen Gruppen. Die [C-Schnittstelle](src/lib.rs) übergibt
Einzelereignisse als Werte. Für den [Eingabering](src/ring.rs) und die
[Tastatur](src/keyboard.rs) leiht sich Rust den Speicher des Adapters
für die Dauer des Aufrufs.

## Tastatur

Bei einem neuen Tastendruck ordnet Rust den physischen SDL-Tastencode
einer Spieltaste oder der linken bzw. rechten Seite eines Modifikators
zu. Bis zum Loslassen behält die Taste die erste Zuordnung auch dann,
wenn Num Lock inzwischen wechselt. Eingabetaste und Ziffernblock-Enter
belegen denselben Spielcode. Erst das Loslassen der letzten gehaltenen
Taste löst das gemeinsame Loslassereignis aus. Rust entscheidet auch über
Wiederholungen, fasst die Modifikatoren zusammen und übersetzt die
historischen Belegungen für Maus, Tastatur und Ziffernblock.

Auf Baum `8700e4f6` bündelt der [Rust-Kern](../ja2-core/src/input/keyboard.rs)
die bisherigen fünf Einzelaufrufe zu `ja2_input_key` und `ja2_input_bound`.
Er aktualisiert die Zuordnung aller 512 physischen Tasten, die
256 Belegungszähler und die sechs Modifikatorseiten. Vor einer Suche
nach gehaltenen Tasten haben direkte Maus- und Modifikatorabfragen
Vorrang. Der [Adapter](../../patches/rust-input-keyboard-b465.patch)
prüft die verwendeten SDL-Konstanten beim Kompilieren. Er fragt die
Übersetzungstabelle mit dem von Rust bestimmten Index ab und liest die
SDL-Uhr erst beim Einreihen.

C++ stellt den initialisierten, ausgerichteten Tastaturzustand und das
separate Feld `gfKeyState` mit 256 Bytes bereit. Die beiden Bereiche
überlappen nicht und stehen Rust während des Tastaturübergangs exklusiv
zur Verfügung. Externe Änderungen des gedrückten Zustands vor dem
Aufruf bleiben wirksam. Die Abfrage der Belegung leiht den Zustand
nur lesend aus. Beide Aufrufe erfolgen ohne Rückruf auf dem Eingabethread.
Bei ungültigem Scan, Nullzeiger oder nicht binären Num-Lock- und
Druckflags liefert der Übergang eine leere Antwort ohne Schreibzugriff.
Die Belegungssuche überspringt beschädigte Zuordnungen außerhalb von
1 bis 256. Der reguläre Übergang erzeugt solche Werte nicht.

## Maustasten, Mausrad und Fokuswechsel

Die [Rust-Regeln](../ja2-core/src/input/mouse.rs) unterscheiden fünf
Maustasten. Außerhalb des Bilds zählt nur das Loslassen einer bereits
gedrückten Taste. Im Bild kann ein Loslassen ohne vorigen Druck als
Eingabe gelten, ohne ein neues Ereignis auszulösen. Beim Mausrad
entscheidet das Vorzeichen vor der ganzzahligen Kürzung über die Richtung.
So kann bei einem Bruchteil einer Rastung der gespeicherte Wert null sein
und das Spiel trotzdem ein Radereignis erhalten.

Beim Fokusverlust ermittelt Rust die nötigen Loslassereignisse.
Zuerst kommen die gehaltenen Tasten mit unverschobener Übersetzung,
dann die Maustasten und anschließend die bereits wartenden Freigaben.
Nur beim Leeren der Warteschlange zählt jedes Paar aus Ereignis und
Parameter einmal. Die [Anbindung](../../patches/rust-input-mouse-b465.patch)
übergibt feste Wertfelder für 256 Plätze. Sie setzt den Zustand zurück
und trägt die Ergebnisse mit den bisherigen Zeit- und Positionswerten ein.

## Fensterfokus

Auf Baum `54656348` steuert [Rust](../ja2-core/src/input/focus.rs)
die Eingabe beim Einrichten des Fensters, während der Ereignisverarbeitung
und beim Abschalten. Der [Adapter](../../patches/rust-input-focus-b465.patch)
übergibt über die [Wertschnittstelle](src/focus.rs) Aktivität, Fokus,
Endzustand und Fensterbindung. Die Fenster-ID und SDL bleiben in C++.
Normale Eingabe erfordert einen aktiven, fokussierten Manager vor dem
Endzustand. Die Abfrage einer Tastenbelegung braucht auch eine Fensterbindung.

| Ereignis | Wirkung |
| --- | --- |
| Fokusverlust oder Ausblenden | Nur bei bisherigem Fokus ausstehende Freigaben sichern und Warteschlange leeren |
| Fokusgewinn | Vor dem Endzustand Eingaben wieder zulassen |
| Schließen, Zerstören oder Beenden | Freigaben anhängen, Bindung erhalten, weitere Eingaben sperren |
| Trennen des Fensters | Vor dem Aufheben der Bindung sichern und leeren |
| Abschalten | Erst deaktivieren, dann freigeben, Bindung und Endzustand zurücksetzen |

Der Rücksetzzähler steigt pro Freigabe bis `u64::MAX`. Doppelte
Schließereignisse lösen jeweils eine Freigabe aus. Bei erneutem
Fokusverlust ohne zwischenzeitlichen Fokusgewinn bleibt der Zähler gleich.
C++ führt den von Rust bestimmten Ablauf aus. Es wendet Änderungen
an Fokus und Bindung erst nach dem Erzeugen der Freigaben an.

Die Ereignisfolge stimmt bei 12.983 Prüfungen und 192.950 Bytes mit C++
überein. Erfasst sind auch die Eingabeplätze, die Tastatur und alle
Belegungen für inaktive, ausgeblendete und bereits geschlossene Fenster.
20.741 ABI-Prüfungen und acht Gegenproben betreffen die Rückgaben
und ihre Verwendung im Adapter. Der Spielbeobachter erkannte alle
896 einzeln verfälschten Felder in 128 gültigen Kombinationen.
Der vorverarbeitete Produktionscode bei ausgeschaltetem Schalter
blieb bytegleich.

Der Gesamtbericht `20261215T214852.484959Z` umfasst 304 C++-, 318 Rust-,
acht Format- und 37 Sanitizer-CTests, 916 Cargo-Tests und 142
Helferprüfungen in 132,8 s. Zwei separate Fixture-Tests waren ausgenommen.
Der Release-Start bis zum Menü bestand auf demselben Baum unter
`20261215T215353.644995Z` in 14,0 s. Die [Spielvergleiche](../playtest/README.md#eingaben-im-spiel)
belegen auch die Anzahl der Rücksetzungen.

## Mausbegrenzung

Auf Baum `75a7be59` berechnet [der Kern](../ja2-core/src/input/clip.rs)
das Fensterrechteck für `RestrictMouseCursor`. C++ begrenzt die logischen
Kanten auf die Bildgröße und behält Fenster, SDL-Aufrufe und die Rücknahme
bei Fehlern. Die [Schnittstelle](src/clip.rs) übergibt das Rechteck und
die Geometrie als Werte. Eine ungültige Geometrie führt zurück zu C++.
Ist das Ergebnis leer, bleibt die bisherige Begrenzung erhalten.

Rust rundet das höchstens 93 Bit breite Zählerprodukt mit 64 Bit
Genauigkeit zur nächsten Zahl und bei Gleichstand zur geraden Zahl.
Bei der Division prüft der Rest, ob die Rundung auf eine der beiden
benachbarten ganzen Zahlen fällt. Erst danach wird die linke und obere
Kante aufgerundet und die rechte und untere abgerundet. In zwei
Grenzfällen bei logischer Breite 32.768 bleibt dadurch genau eine
Fenstereinheit sichtbar. Eine einzige exakte Ganzzahldivision ergäbe
in beiden Fällen ein leeres Rechteck.

Der Adapter verwendet den Rust-Pfad bei glibc auf x86-64 mit der
erweiterten x87-Genauigkeit, Rundung zur nächsten Zahl und maskierten
Ausnahmen, ohne Fast Math. Er stellt das Genauigkeitsflag auch für
leere Rechtecke nach. Produktverlust oder ein Rest nach Teilung durch
den ungeraden Teil des Nenners setzt dieses Flag. Die Referenz prüft
`FE_INEXACT` beim Übersetzen mit Clang 23 und der lokalen Mathematikbibliothek.
Andere Rundungsarten und verringerte x87-Präzision bleiben in C++.
Für extreme Fenstergrößen bei verringerter Präzision gilt keine
Überlaufgarantie des Altpfads. Bei 24 Bit Genauigkeit kann die rechte
Kante eines Fensters mit Breite `INT_MAX` auf 2³¹ runden. Diese
Konstellation dient nicht als Vergleichsfall.

Die native Probe vergleicht 4.108 Aufrufe einschließlich zweier
Rundungsgrenzen und vier Fehler- und Rücknahmefällen. Bei 10.064
Prüfungen stimmen 558.688 Bytes einschließlich Gleitkommaflags, alter
Begrenzung und SDL-Anforderungen überein. SHA-256
`80213a35ae4f06ebb21e73b10939ab18b262f77adb80d41979b936be2590b889`.
Von 2.921 Aufrufen des Rust-Kerns lieferten 956 ein leeres Ergebnis,
alle übrigen ein Fensterrechteck. Kein gültiger Aufruf wurde abgewiesen.
Eine zusätzliche Übersetzung der Testdatei samt Eingabecode mit
`-O3 -DNDEBUG` bestätigte dieselben Bytes mit den bisherigen
Linkeingaben. Die ABI-Prüfung umfasst 8.192 Geometrien und 21
Ablehnungen. 44 Prüfungen belegen die Übernahme der Rückgaben und
den C++-Pfad bei anderen Einstellungen.

Die Abnahme `20261215T222454.247285Z` dauerte 127,2 s.
Es bestanden 307 C++-, 323 Rust-, acht Format- und 40 Sanitizer-CTests,
928 Cargo- und 145 Helferprüfungen. Zwei Cargo-Fixtures blieben separat.
Der Postfachlauf dauerte 87,6 s und erreichte die neue Funktion ohne
geändertes Profil nicht. In A9 lief sie einmal in 74,8 s.
Die [Laptopprobe](../playtest/README.md#mausbegrenzung-am-laptop)
prüft den gezielt aktivierten Pfad. Das Release-Menü bestand in 13,1 s.
Die Aufträge sind lokal in `.local-build/astra-barrier-19f41aed/auftraege.json`
zusammengefasst.

## Mausregionen

Der [Adapter](../../patches/rust-input-pointer-b465.patch) übergibt die
Ereignisnummer, die bisherige Position und den Tastenzustand als Werte.
`ja2_input_action` unterscheidet 15 Tastenereignisse und liefert die
Maske, Richtung, den Rückrufgrund und die Einstufung für den erweiterten
Mausmodus. Die mittlere Wiederholung ist auch im einfachen Modus erlaubt.
Die beiden Seitentasten benötigen für Wiederholungen den erweiterten Modus.

`ja2_input_replay` unterdrückt das Loslassen einer zuvor ungedrückten
Taste im Ereignisstrom. Der direkte Aufruf von `ja2_input_motion`
übernimmt dagegen immer den übergebenen Zustand für links und rechts.
Er interpretiert beide Koordinaten vorzeichenbehaftet, begrenzt den
Radzähler auf den Bereich von `INT16` und entscheidet über
Positionsaktualisierung und Freigabe des Mausankers. C++ übernimmt den
Zustand vor der Freigabe und verwaltet Regionen, Lebensdauer und Rückrufe.

Bei `NativeMouseSystem.cpp` hängt die erwartete Symbolmenge von zwei
Schaltern ab. `P710_RUST_FONT` steuert drei Funktionen für Hilfetexte und
`P710_RUST_INPUT` die zehn für Mausregionen und Cursor sowie zwei für die Maushilfe. Der Prüfhelfer kontrolliert
die Compilerdefinitionen und die exakte Menge der Verweise im Objekt.

### Zustellung nach einem Regionswechsel

Seit Baum `53623be7` prüft der [Rust-Kern](../ja2-core/src/input/region.rs),
ob die aktuelle Region die Maus gebunden hat oder die Maus frei ist.
`ja2_input_region` berechnet die relativen Koordinaten mit dem
16-Bit-Überlauf der Referenz. Auch bei einer fremden Bindung erhält
die Region die neue Position. Tastenzustand und Rad bleiben dann
unverändert. Erst die nächste berechtigte Region bekommt den Radwert.
Ein Loslassen über einer fremden, aktiven Region löst die Bindung.

Der [Adapter](../../patches/rust-input-region-b465.patch) führt die
Bewegungsrückrufe aus und prüft danach die Lebensdauer der Region.
Ein Rückruf darf die Region entfernen und an derselben Adresse eine
neue anlegen. Die aktuelle Eingabe endet dann sofort. Bleibt die
Registrierung bestehen, verwendet `ja2_input_region_button` die neuen
Freigaben und die aktuelle Rückruffunktion. Die Berechtigung aus dem
ersten Schritt bleibt erhalten. Der Adapter liest die Kennung zum
Zeitpunkt der Bindung. Die [Schnittstelle](src/region.rs) tauscht
ausschließlich Werte aus.

Die Referenz und Rust lieferten 380.448 gleiche Bytes einschließlich
der geordneten Rückrufe, der Zustände beider Regionen und der
Radbewegungen. Neben gezielten Wechseln enthält die Folge 2.048
reproduzierbare Eingaben. Sie erreichte 2.082 Aufrufe der ersten
und 1.510 der zweiten Funktion. 568.146 ABI-Prüfungen und 17 Prüfungen
zur Übernahme der Ergebnisse ergänzen den Vergleich. Die Gegenproben
ändern Koordinaten und Tasten, unterdrücken die Zustellung und das
Ausblenden der Hilfe oder ändern die Freigabe und den Rückrufgrund.

Die [Spielprobe](../playtest/README.md#zustellung-an-mausregionen)
erreichte beide Phasen. Der Komponentenlauf `20261215T223809.126420Z`
dauerte 122,0 s. Es bestanden 308 C++-, 326 Rust-, acht Format- und
43 Sanitizer-CTests, 934 Cargo- und 146 Helferprüfungen. Zwei
Cargo-Fixtures blieben separat. Das Release-Spiel erreichte das Menü
in der Abnahme mit 15,5 s Gesamtlaufzeit. Die Aufträge stehen in
`.local-build/astra-region-75a7be59/auftraege.json`.

## Registrierung und Änderung von Mausregionen

Auf Baum `888c2caf` vergibt [Rust](../ja2-core/src/input/registry.rs)
die numerischen Kennungen 1 bis 65.535. Pro Registrierung liest der
[Kern über die Schnittstelle](src/registry.rs) die aktuellen Kennungen
und Prioritäten einmal in Listenreihenfolge. Ein lokales Bitfeld von
8.192 Bytes erfasst belegte Kennungen einschließlich doppelter Werte.
Die Suche beginnt bei der nächsten Kennung und läuft bei Bedarf von
vorn weiter. Ist keine frei, bleiben die Region und der Zähler unverändert.

Der erste Eintrag mit gleicher oder niedrigerer Priorität ist die
Einfügeposition. Eine spätere Änderung der Priorität ordnet die Liste
nicht neu. Rust entscheidet außerdem über Aktivieren, Deaktivieren,
Hilfe für gesperrte Regionen und absolute sowie relative Bewegung.
Eine einzige nicht darstellbare Koordinate verhindert die gesamte
Bewegung. Der [Adapter](../../patches/rust-input-registry-b465.patch)
verwaltet die Einträge, Zeiger, Generationen und die öffentliche
Verkettung. Die Werte werden erst nach Rückkehr aus Rust übernommen.

Der Vergleich umfasst 76.833 Prüfungen mit 993.300 gleichen Bytes,
65.714 Registrierungen und 615 Änderungsaufrufen. Alle Kennungen
wurden im echten Registrierungsweg mindestens einmal vergeben.
Die direkte ABI-Prüfung umfasst 288.108 Kontrollen, darunter volle
Belegung und eine einzige Lücke bei 65.536 Einträgen mit Doppelung.
Zehn Prüfungen mit veränderten Antworten belegen unter anderem die
Einfügeposition, eine abgelehnte Registrierung und die Freigabe der Hilfe.

Die Abnahme `20261215T230131.682738Z` dauerte 120,4 s. Es bestanden
311 C++-, 335 Rust-, acht Format- und 54 Sanitizer-CTests sowie
951 Cargo- und 149 Helferprüfungen. Zwei Cargo-Fixtures blieben separat.
Die [Spielprobe](../playtest/README.md#registrierung-im-spiel) erreichte
beide Exporte. Der Release-Bau mit Menüprüfung dauerte 13,4 s.
Die [vier Prüfberichte](../PARITAET.md) sind lokal im Verzeichnis
`.local-build/astra-registry-947a6509/` in `auftraege.json` zugeordnet.

## Regionssuche und Cursorvererbung

Auf Baum `947a6509` wählt [Rust](../ja2-core/src/input/pick.rs)
die erste passende Region in Listenreihenfolge. Die Rechteckränder gehören
zur Region. Eine mit `MSYS_GrabMouse` festgehaltene Region hat Vorrang,
auch außerhalb ihres Rechtecks. Die Suche nach dem Cursor beginnt erst
nach den Rückrufen zum Verlassen und Betreten. Sie sieht dadurch auch
direkt geänderte Felder. Beim Ziel lässt `MSYS_NO_CURSOR` die Suche
weiterlaufen. Bei einer passenden Folgeregion mit gesetztem Cursorflag
und diesem Wert endet sie ohne Cursorwechsel.

Die [Schnittstelle](src/pick.rs) liest über einen synchronen Funktionszeiger
die benötigten Einträge bis zur ersten Entscheidung. [C++](../../patches/rust-input-pick-b465.patch)
prüft den Index gegen die aktuelle Listengröße und liefert sechs
initialisierte Felder als Werte. Die Liste bleibt während dieser Abfrage
stabil. Der Leser hat keine Nebenwirkungen und löst keine Spielrückrufe
aus. Rust speichert weder Leser noch Regionen. Erst nach Rückkehr
setzt der Adapter den Cursor oder ruft die Bewegungsfunktion auf.
Er prüft die Registrierung und Änderungen der Liste wie die Referenz.

Die native Folge mit 115 Prüfungen einschließlich 512 erzeugter Schritte
lieferte 262.044 identische Bytes. Sie erreichte 537 Zielsuchen, 537
Cursorsuchen, 1.610 Entscheidungen über Bewegungsmeldungen und 151
Anforderungen zum Wechsel des Cursors. Die Fälle umfassen auch das
Entfernen durch die Cursorwahl und eine neue Region an alter Adresse.
114.667 ABI-Prüfungen belegen unter anderem Lesegrenzen und Reihenfolge.
Acht weitere Prüfungen betreffen die Übernahme veränderter Ergebnisse.

Die Komponentenabnahme `20261215T225339.953397Z` dauerte 139,4 s.
310 C++-, 332 Rust-, acht Format- und 51 Sanitizer-CTests bestanden,
außerdem 944 Cargo- und 148 Helferprüfungen. Zwei Cargo-Fixtures blieben
separat. Die [Spielprobe](../playtest/README.md#regionssuche-im-spiel)
bestätigte alle drei Exporte. Die Release-Abnahme bis zum Menü dauerte
13,1 s. Die Aufträge stehen in `.local-build/astra-pick-41703e4e/auftraege.json`.

## Zeitsteuerung der Maushilfe

Auf Baum `41703e4e` berechnet [Rust](../ja2-core/src/input/help.rs)
das Ein- und Ausschalten, die Verzögerung, das Rücksetzen und die
Entscheidung je Bild. Das Setzen einer Verzögerung wirkt erst beim
nächsten Rücksetzen. Wiederholtes Einschalten lässt die laufende
Wartezeit unverändert, Ausschalten setzt sie jedes Mal zurück.
Eine gehaltene Maustaste unterbricht das Herunterzählen. Erreicht
die Restzeit null, erscheint die Hilfe frühestens im nächsten Bild.
Eine rückwärts laufende Uhr verbraucht keine Wartezeit.

[Der Adapter](../../patches/rust-input-help-b465.patch) stellt zunächst
den Hintergrund wieder her. Er liest die Uhr an der bisherigen Stelle,
setzt die Zeitmarke auch bei fehlender Region und prüft die Registrierung
vor dem Lesen ihrer Felder. [Die Schnittstelle](src/help.rs) überträgt
nur Werte. C++ behält Uhr, Speicher, Schrift, Bildausgabe und Rückrufe.

Bei 737 Prüfungen lieferten die Varianten 1.207.040 gleiche Bytes
einschließlich der RGB565-Zeilen und ihres Paddings. Geprüft sind
128 Kombinationen der Anzeigebedingungen, sechs Verzögerungen,
Zeitsprünge bis `UINT64_MAX` und der Wechsel zu einer anderen Region.
Die Folge erreichte 171 Bildentscheidungen und alle sechs Steuerbefehle.
365.581 direkte ABI-Prüfungen und 29 Prüfungen der Übernahme ergänzen
den Vergleich. Veränderte Antworten beeinflussten die Wartezeit,
die Anzeige, das Rücksetzen und die tatsächlich gezeichneten Pixel.

Die Komponentenabnahme `20261215T224559.573282Z` dauerte 107,2 s.
309 C++-, 329 Rust-, acht Format- und 48 Sanitizer-CTests bestanden,
außerdem 939 Cargo- und 147 Helferprüfungen. Zwei Cargo-Fixtures
blieben separat. Die [Postfachprobe](../playtest/README.md#maushilfe-im-postfach)
bestätigte den Timer und die Zeichenfreigabe. Die Release-Abnahme bis
zum Menü dauerte 13,1 s. Die vier Aufträge stehen in
`.local-build/astra-help-53623be7/auftraege.json`.

## Ereigniswarteschlange

Der [erste Adapter](../../patches/rust-input-queue-b465.patch)
übergab nur Positionen und Ereigniscodes. Auf Baum `d92e11cc`
übernimmt der [Rust-Kern](../ja2-core/src/input/queue.rs) auch alle
Zugriffe auf die 256 Ereignisse. [C++](../../patches/rust-input-ring-b465.patch)
stellt dafür einen statischen, vollständig nullinitialisierten
`Ja2InputRing` bereit. Ein Atom umfasst Zeitstempel, Modifikatoren,
Ereignis, Parameter und Position. Es belegt 16 Bytes. Die Anzahl
unterscheidet leere von vollen Puffern mit identischen Positionen.

Die [Schnittstelle](src/ring.rs) erwartet für `ja2_input_queue` einen
ausgerichteten, exklusiv verfügbaren Ring. `ja2_input_queue_pending`
liest ihn nur. Die Eingabeverarbeitung im SDL-Hauptthread ruft
während dieser Zugriffe keine Rückrufe auf. Rust hält keine Zeiger
über die Rückkehr hinaus. Ein Nullzeiger, unplausible Positionen
oder eine unbekannte Operation ergeben eine leere Rückgabe ohne
Änderung. Vor dem Einfügen prüft Rust den freien Platz, damit der
Adapter bei vollem Puffer die SDL-Uhr nicht liest.

| Operation | Wann erfolgreich | Ausgabe und Positionsänderung |
| --- | --- | --- |
| 0 Einfügen | Platz vorhanden | Eintrag an bisheriger Schreibposition, dann weiterschalten |
| 1 Entnehmen | Puffer gefüllt | Vordersten Eintrag kopieren und entfernen |
| 2 Maskenabfrage | Mindestens ein gemeinsames Bit | Bei gefülltem Puffer immer kopieren, nur bei Treffer entfernen |
| 3 Vorschau | Mindestens ein gemeinsames Bit | Puffer und Ausgabe bleiben unverändert |
| 4 Maus | Exakter Mauscode | Nur bei Treffer kopieren und entfernen |
| 5 Leeren | Gültiger Puffer | Nur Positionen und Anzahl auf null setzen |
| 6 Leerabfrage | Keine Einträge | Keine Änderung |
| 7 Platzabfrage | Weniger als 256 Einträge | Keine Änderung |

Beim Fokusverlust liest Rust vor dem Leeren die belegten Ereigniscodes
und Parameter in Einfügereihenfolge. Die bestehende Freigabelogik
entfernt doppelte Paare. Die SDL-Ereignispumpe, die Uhr und die
Ausführung des [Fokuswechsels](#fensterfokus) bleiben in C++.

Die Abfrage `ja2_input_inside` verwendet beide Hälften der gepackten
Position als vorzeichenlose 16-Bit-Werte und schließt alle Ränder ein.

## Schaltflächen

Die [fünf Zustandsübergänge](../ja2-core/src/input/buttons.rs) liegen
zwischen den Rückrufen der [Schaltflächen](../../patches/rust-input-buttons-b465.patch).
Beim Drücken zählt der Zustand vor dem ersten Klick. Rust bestimmt,
ob der Klick einen Mausanker setzt, eine Umschaltung auslöst oder
einen Rückruf benötigt. Die Freigabe einer Checkbox ohne passenden
vorherigen Anker bricht die Verarbeitung ab. Der Ton nach einem Klick
hängt von den dann aktuellen Schaltflächenflags ab.

C++ verwaltet Objekte, Ankeridentität und Regionengeneration. Nach
Rückrufen prüft C++ zuerst die Gültigkeit. Ein Rückruf kann die
Schaltfläche verändern oder entfernen. Die Auswahl der Tondatei und
die Audioausgabe bleiben in C++. Beim Abbruch hat der vor dem Drücken
gespeicherte Zustand Vorrang vor dem alten Umschaltwert.

## Rückrufreihenfolge

Auf Baum `471470d7` bestimmt der [Rust-Kern](../ja2-core/src/input/buttons/flow.rs)
für jede Mausbewegung und jeden Klick die nächste Aktion. Die
[Schnittstelle](src/flow.rs) nimmt Zustandswerte entgegen und gibt eine
Aktion mit dem folgenden Schritt zurück. Beim Wechsel der Mausregion
hat der Gewinn der Region für die Tonauswahl Vorrang vor dem Verlust.
Ein deaktivierter Klick kann nach dem Ton einen geänderten Rückruf
mit gesetztem höchstem Bit im Ereignisgrund auslösen.

Der [Adapter](../../patches/rust-input-flow-b465.patch) führt die Aktion
nach der Rückkehr aus Rust aus. Bei jedem Rückruf oder Ton prüft er
danach die Identität und die Generation der Mausregion. Er liest die
aktuellen Zustandswerte vor dem nächsten Schritt erneut ein.
Beim Loslassen außerhalb des Rechtecks stellt Rust den ursprünglichen
Zustand wieder her. Alle vier Ränder zählen zum Rechteck.
C++ hält die Ankeridentität und setzt die Merker aller Plätze zurück.

Neben der bisherigen Matrix mit 2.789.420 Ausgabebytes prüft
`input.flow_matrix` in 172 Prüfungen weitere 1.296 Bytes. Die neuen
Fälle ändern Rückrufe während eines Tons, verschachteln eine
Mausbewegung mit einem Klick, entfernen Schaltflächen in Rückrufen
und registrieren dieselbe Region neu. Dazu kommen 7.080 ABI-Prüfungen
und sieben Prüfungen mit veränderten Rückgaben im Adapter.

Die Abnahme `20261215T235458.847061Z` bestand in 129,2 s mit
318 C++-, 353 Rust-, acht Format- und 72 Sanitizer-Tests, 997 Cargo-Tests
und den beiden gesonderten Fixturetests. Die [Spielprobe](../playtest/README.md#klickfolge)
vergleicht die Schritte mit den bisherigen Aufrufen. Release-Build und
Menüstart dauerten zusammen 14,0 s. Zuordnung der vier Nachweise unter
`.local-build/astra-flow-d89c77d9/auftraege.json`.

## Schaltflächentexte

Auf Baum `19f621b4` bestimmt der [Rust-Kern](../ja2-core/src/input/buttons/caption.rs)
die Farbe von Schrift und Schatten getrennt. Er berücksichtigt die
Reihenfolge der Hervorhebung, des gedrückten Zustands und der Grundfarbe
sowie die Umschaltung auf RGB565 bei unverändertem Schatten.

Beim Zeilenumbruch gibt die [Schnittstelle](src/caption.rs)
Messauftrag, Fortschritt oder Zeilenende zurück. Sie bekommt nur Werte.
Der [Adapter](../../patches/rust-input-caption-b465.patch) besitzt den Text,
misst die angeforderte Glyphe und prüft Indizes und Fortschritt vor der
nächsten Teilzeichenkette. Leerzeichen an der Breitenüberschreitung
und die Steuerzeichen 10 und 177 sind abgedeckt. Die Breiten der
verwendeten Bitmap- und Ersatzschriften liegen zwischen 0 und 32.767.
Der Kern weist bei künstlichen negativen Breiten einen Überlauf des
32-Bit-Akkumulators zurück. Dafür gibt es keine definierte C++-Ausgabe.

Die Gegenprobe `20261216T000120.765172Z` änderte während der Messung
einer ganzen Zeile die verfügbare Breite von zehn auf 15 Pixel. Im
bisherigen Rust-Zweig konnte der Aufrufer den alten Wert übergeben.
Die Messung ist jetzt vor dem Lesen der Breite abgeschlossen.
Die ursprüngliche C++-Referenz blieb präprozessiert bytegleich.

`input.caption_matrix` umfasst 401.615 Prüfungen und 3.549.320
bytegleiche Ausgabebytes. Darin enthalten sind 2.049 vollständige
RGB565-Bilder mit je 32 × 24 Pixeln, 12.324 Textmessungen und 5.185
Zeichenvorgänge mit Position, Farbe und Text. Das Zeilenpadding blieb
unverändert. Hinzu kommen 1.249 ABI-Prüfungen und 599 Prüfungen im
Adapter mit geänderten Rückgaben für Farbe, Zeilenende und fehlenden
Fortschritt. Die Abnahme `20261216T000250.738472Z` bestand in 107,4 s
mit 319 C++-, 356 Rust-, acht Format- und 75 Sanitizer-Tests, 1.003
Cargo-Tests und den beiden gesonderten Fixturetests. Die [Spielprobe](../playtest/README.md#beschriftungsfarben)
prüft die Farbauswahl im Postfach und in A9. Der Release-Start bis zum
Menü bestand in 13,3 s einschließlich Build. Die vier Berichte sind in
`.local-build/astra-caption-471470d7/auftraege.json` verzeichnet.
Die anschließende [I.M.P.-Probe](../playtest/README.md#imp-hauptseite)
verfolgt 35 Zeichen über den Umbruchpfad bis zu vier sichtbaren Zeilen.

## Zustand und Neuzeichnung

Auf Baum `72737f10` verarbeitet [Rust](../ja2-core/src/input/buttons/control.rs)
das Aktivieren und Sperren, die Sichtbarkeit sowie das Anfordern der
Löschung. Beim Sperren setzt Rust zunächst die Auswahl vom Beginn
der Mausbindung zurück, danach den Zustand vor dem Drücken und bei
aktivem Umschalter dessen alten Wert. Beim Verstecken entfällt die
letzte Wiederherstellung. Der [Adapter](../../patches/rust-input-control-b465.patch)
verwaltet die Regionen und die Lebensdauer der Objekte. Beim Entfernen
innerhalb eines Rückrufs bleibt der Platz bis zum Ende des Rückrufs belegt.

Die [Wertschnittstelle](src/control.rs) prüft beim Anlegen und Verschieben
die Koordinaten und die Priorität. Breite und Höhe sind Differenzen der
Endpunkte. Ein erzwungenes Auslassen der nächsten Neuzeichnung löscht
auch die Markierung für eine geänderte Schaltfläche. Nach erfolgreicher
Bildausgabe übernimmt die Schaltfläche den bisherigen Zustand in
`uiOldFlags`, bevor sie die Änderungsmarkierung löscht.

`input.control_matrix` umfasst 42.002 Prüfungen einschließlich 1.024
Kombinationen und einer Neuanlage während des Löschens. Die 2.804.444
Ausgabebytes stimmen mit der C++-Referenz überein. Dabei zählte der
Test 8.204 Platzierungen, 9.222 Zustandsaufrufe und 13.312 Aufrufe zur
Neuzeichnung. `input.repaint_matrix` vergleicht mit 99.852 Prüfungen
je 128 Zustände einfacher und generischer Schaltflächen. Die 395.264
Bytes enthalten die vollständigen Bilder und beide Flagwörter.
Die Füllbytes jeder Zeile wurden separat geprüft. Dazu kommen
1.786.653 direkte ABI-Prüfungen. Mit veränderten Rust-Rückgaben prüfen
zehn bzw. 593 Kontrollen unter anderem die Platzierung, die Sichtbarkeit
und das Auslassen oder Erzwingen der tatsächlichen Bildausgabe.

Die Abnahme `20261215T231310.518645Z` dauerte 137,5 s. Es bestanden
313 C++-, 340 Rust-, acht Format- und 59 Sanitizer-CTests sowie
956 Cargo- und 150 Helferprüfungen. Beide zusätzlichen Cargo-Fixtures
bestanden separat. Die [Spielprobe](../playtest/README.md#zustand-der-schaltflächen-im-spiel)
erreichte alle drei neuen Exporte. Der Release-Bau mit Menüprüfung
dauerte 14,3 s. Die vier Berichte sind lokal in
`.local-build/astra-control-888c2caf/auftraege.json` zugeordnet.

## Darstellung

[Sechs Funktionen](../ja2-core/src/input/layout.rs) berechnen die Bildauswahl,
den Ausschnitt, die Positionen von Text und Symbolen sowie die Ausrichtung
umgebrochener Zeilen. Der [Adapter](../../patches/rust-input-button-layout-b465.patch)
übergibt nur Werte. Der Ausschnitt eines Symbols richtet sich nach der
Position der Schaltfläche. Für Text zählt die Breite der Mausregion.
Beide Maße können voneinander abweichen. Negative Abstände werden wie
in C++ bei der Division in Richtung null gerundet. Das Messen der Zeichen,
die Zeilenumbrüche, die Farbwahl und das Zeichnen bleiben im Aufrufer.

## Rahmen und Schattierungen

Auf Baum `192d9c84` erzeugt der [Rust-Kern](../ja2-core/src/input/buttons/decor.rs)
die Füllfläche, die Folge der Hintergrundkacheln und die Randstücke
generischer Schaltflächen. Die Kachelphase berücksichtigt die
vorzeichenbehafteten Bildversätze und den gedrückten Zustand. Für eine
ungerade Höhe kommt ein zusätzliches Seitenpaar vor die übrigen Seiten.
Der [Adapter](../../patches/rust-input-decor-b465.patch) reicht die
Stücke synchron an die gesperrte Bildfläche und den vorhandenen
ETRLE-Blitter weiter. Beim ersten Fehler endet die Folge. Bereits
ausgegebene Stücke bleiben erhalten. Die Sperre wird auch dann freigegeben.

Für gesperrte Schaltflächen prüft Rust die Verfügbarkeit des grauen
Bilds und die Stilvorgabe. Bei der Schraffur ist die erste sichtbare
Spalte immer schwarz. Das Wechselmuster beginnt am beschnittenen
Ursprung. Für die Schattierung wird jeder Farbwert durch den Eintrag
der vorhandenen Tabelle ersetzt.

Die [Schnittstelle](src/decor.rs) erhält die tatsächliche Bytezahl aus
`LockedNativeSurfaceView`. Die 16-Bit-Fläche ist exklusiv gesperrt,
mit allen Zeilenfüllbytes initialisiert und bleibt während des Aufrufs
beim Besitzer. Rust prüft Breite, Höhe, Zeilenabstand, Gesamtlänge und
Rechteck vor dem ersten Schreiben und verarbeitet Pixel als Bytepaare.
Nur beim Schattieren wird die getrennte, ausgerichtete Tabelle mit
65.536 Einträgen gelesen. Überlappungen mit dem angegebenen Zielbereich
werden vor der Bildung der Rust-Referenzen abgewiesen. Der Kontext für
die Ausgabe verbleibt auf dem C++-Stack. Der Rückruf speichert keine
Zeiger und gibt keine Ausnahmen über die Schnittstelle weiter.

`input.decor_matrix` vergleicht 2.560 Bilder zu je 32 × 24 Pixeln mit
insgesamt 3.932.160 bytegleichen Bildbytes und gesondert geprüftem
Zeilenende. Die 501.791 Prüfungen umfassen 1.920 Rahmensequenzen,
1.024 Füllungen, 172 Schraffuren und 164 Schattierungen. Dazu kommen
2.314 ABI-Prüfungen mit vollständigen Aufruffolgen und vorzeitigem
Abbruch sowie 1.180 Kontrollen mit veränderten Antworten und Rückrufen.
Der erste Abnahmelauf beanstandete die Anzahl der Parameter im Kern.
Breite und Höhe bilden dort nun ein Wertepaar.

Die Abnahme `20261215T232532.862840Z` dauerte 142,9 s. Es bestanden
314 C++-, 343 Rust-, acht Format- und 62 Sanitizer-CTests sowie
969 Cargo- und 151 Helferprüfungen. Beide zusätzlichen Cargo-Fixtures
bestanden separat. Die [Spielprobe](../playtest/README.md#gesperrte-schaltflächen)
erreichte beide Stile. Der Release-Bau mit Menüprüfung dauerte 16,5 s.
Unter `.local-build/astra-decor-72737f10/` nennt `auftraege.json`
die vier Abschlussberichte und `vorlauf.json` den Clippy-Befund.
`probe.cpp` und `probe.log` enthalten die Prüfung des Beobachters.

## Gemeinsam genutzte Bilder

Auf Baum `b9d63b05` prüft der [Rust-Kern](../ja2-core/src/input/buttons/pictures.rs)
die fünf möglichen Bildzustände in ihrer ursprünglichen Reihenfolge.
Die auswählbaren Bilder benötigen positive Abmessungen und Endpunkte
im Bereich von 1 bis 32.767. Beim abschließend geprüften Ersatzbild
an Position null genügen positive Abmessungen. Die erste freie Kennung
zwischen 0 und 255 wird erst nach diesen Prüfungen vergeben.

Die [Schnittstelle](src/pictures.rs) übergibt zwei Bitfelder für den
Besitz und die vorgemerkte Freigabe als Werte. Eine Anforderung für
ein aktiv genutztes Bild bleibt ohne Wirkung. Warten alle zugehörigen
Schaltflächen auf Löschung, wird die Freigabe verschoben. Beim Entfernen
eines Besitzers übernimmt der erste andere Eintrag mit demselben
Grafikobjekt dessen Verantwortung. Bei einer Bildänderung fordert Rust
die Freigabe des alten Bilds genau dann an, wenn es der Schaltfläche
gehört und der Austausch akzeptiert wurde und das Bild wechselt.

Der [C++-Adapter](../../patches/rust-input-pictures-b465.patch)
vergleicht die Objektzeiger und stellt die öffentlichen Bild- und
Schaltflächentabellen bereit. Der Lesekontext des Bilds bezeichnet
für die Dauer des Aufrufs die ausgerichteten, initialisierten
Frame-Metadaten des lebenden Objekts. Rust prüft jeden Index vor dem
synchronen Rückruf. Die Schaltflächen werden im selben UI-Thread
gelesen. Keiner der beiden Leser speichert einen Zeiger oder ruft
Anwendungscode auf.

Das letzte Grafikobjekt löscht C++ erst nach Rückkehr aus Rust.
Schlägt die Löschung fehl, bleibt der Besitz erhalten. Ein erster
Entwurf überschrieb ein inzwischen gesetztes Besitzbit eines anderen
Platzes. Ein zusätzlicher Test legt beim Löschen über einen Testhelfer
ein zweites Bild an. Der korrigierte Adapter übernimmt nach der
Löschung nur die beiden Bits des betroffenen Platzes. Die Gegenprobe
vor der Korrektur liegt in `20261215T233421.925889Z`.

`input.pictures_matrix` umfasst 2.524 Prüfungen und 278.036 bytegleiche
Ausgabebytes. Das Füllen aller Plätze mit anschließender Freigabe
in drei Reihenfolgen gehört ebenso dazu wie die Freigabe aus einem
Klick-Rückruf. Es gab 842 Platzanfragen, 842 Freigabeentscheidungen
und 32 Bildwechselanfragen. Dazu kommen 2.725 ABI-Prüfungen,
15 Kontrollen mit veränderten Rückgaben und die bisherigen 591
Prüfungen der gemeinsamen Bildnutzung.

Der Komponentenlauf `20261215T233553.898363Z` dauerte 116,8 s.
Alle 316 C++-, 347 Rust-, acht Format- und 66 Sanitizer-Tests
bestanden. 981 Cargo-Tests und die zwei gesonderten Fixturetests waren
erfolgreich. Die [Spielprobe](../playtest/README.md#gemeinsame-bilder-im-spiel)
umfasst Postfach und A9. Der Release-Start bis ins Menü dauerte 13,7 s
einschließlich Build und Prüfung. Zuordnung der vier lokalen Berichte
und Aufträge in `.local-build/astra-pictures-192d9c84/auftraege.json`.

## Platzvergabe und Freigabe

Auf Baum `d89c77d9` findet der [Rust-Kern](../ja2-core/src/input/buttons/sweep.rs)
den ersten freien der 400 Plätze. Vorgemerkte Schaltflächen zählen
weiterhin als belegt. Bei erschöpftem Generationszähler gibt er keinen
Platz frei. Erst nach erfolgter Speicheranforderung übernimmt
[C++](../../patches/rust-input-sweep-b465.patch) die neue Generation.

Die [Schnittstelle](src/sweep.rs) nimmt die Belegungsmaske als Wert
und neun synchrone Funktionen entgegen. Rust speichert keine Zeiger.
Solange ein Rückruf oder die Mausverarbeitung läuft, erfolgt keine
Freigabe. Danach bestimmt Rust die Reihenfolge für vorgemerkte
Schaltflächen und ihre Bilder. Nach jedem Bild liest es die noch
folgenden Bits erneut. Beim Schließen kommen nach der letzten
Schaltfläche alle Bildplätze, 40 Rahmen und 40 Symbole an die Reihe.
Nur wenn alle Ressourcen freigegeben sind, leert C++ die Tabellen.
Die Speicherverwaltung und die Zugriffe auf die Objekte bleiben dort.

`input.sweep_matrix` vergleicht 2.003 Prüfungen und 38.716 Ausgabebytes
einschließlich zweier Diagnosen bei voller Tabelle. Der Test umfasst
eine Löschung von 400 Schaltflächen in einem Klick, die erneute
Belegung, das Schließen im Rückruf und einen gescheiterten Löschversuch
mit anschließendem Neustart. Dazu kommen 1.383 ABI-Prüfungen und
13 Kontrollen der Übernahme im Adapter. Im ersten Abnahmelauf
`20261215T234623.562012Z` fehlten die beiden Diagnosen im erwarteten
CTest-Text. Der Prüfhelfer vergleicht jetzt jede Zeile.

Auf demselben Enginebaum bestand die Abnahme `20261215T234750.949593Z`
in 67,1 s mit 317 C++-, 350 Rust-, acht Format- und 69 Sanitizer-Tests,
990 Cargo-Tests und den beiden gesonderten Fixturetests.
Die [Spielprobe](../playtest/README.md#freigabe-von-schaltflächen)
erreichte beide Eingriffe in die Lebensdauer der Schaltflächen.
Release-Build und Menüstart dauerten zusammen 13,8 s.
Die vier erfolgreichen Berichte und lokalen Auftragskennungen liegen
in `.local-build/astra-sweep-b9d63b05/auftraege.json`.

## Nachweise

`python3 -B rust/parity.py input` spielt für alle 512 Tastencodes beide
Num-Lock-Zustände direkt am Eingang der SDL-Ereignisverarbeitung durch.
Erfasst sind Wiederholung, Loslassen, Fokusverlust, volle Warteschlange
und die Abfrage der Tastenbelegungen. Die Prüfsumme schließt die
veränderlichen Zeitstempel aus. Das ursprüngliche `NativeInput.cpp`
und der Rust-Pfad lieferten bei 4.264.135 Prüfungen beide
`8f37fb5ba2dd3367`. Hinzu kommen 1.474 direkte ABI-Prüfungen und 34
Prüfungen der Weiterleitung mit gezielt veränderten Rückgaben.

Die Tastaturfolge vergleicht bei kontrollierter Uhr 26 Zustände mit
insgesamt 200.434 Bytes. Bei 130 Prüfungen stimmen auch die Ausgabe
nach einem Wechsel der Umschalttaste, eine von außen gesetzte Taste,
beide Eingabetasten, Num-Lock-Wechsel und das Loslassen bei gleicher
Übersetzung zweier Tasten überein. Für jeden Zustand sind alle 256
Belegungsabfragen und alle Warteschlangenplätze erfasst. Der
vorverarbeitete C++-Produktionspfad ohne Rust blieb bytegleich.

Der Gesamtbericht `20261215T214149.608020Z` umfasst 303 C++-, 315 Rust-,
acht Format- und 34 Sanitizer-CTests, 912 Cargo-Tests und 141
Helferprüfungen in 33,9 s mit warmem Cache. Zwei separate Fixture-Tests
waren ausgenommen. Die [Spielprobe](../playtest/README.md#eingaben-im-spiel)
prüft beide Schnittstellen anhand der tatsächlichen Eingaben.
Der Release-Start bis zum Menü bestand auf demselben Baum in 13,9 s
unter `20261215T214525.937583Z`.

Für die Maus stimmen in 73.076 Prüfungen die ursprüngliche
Ereignisverarbeitung und Rust mit dem Wert `6fb044065ae273ab` überein.
Der Vergleich klassifiziert alle 65.536 Ereigniscodes, darunter 18
Mausereignisse. Er prüft beide Bildränder, das umgedrehte Mausrad,
ungültige Werte, den Umlauf der Warteschlange und die Reihenfolge
beim Zurücksetzen. Die Fenstergeometrie ist vorgegeben.
264 ABI-Prüfungen und acht Prüfungen mit veränderten Rückgaben
kontrollieren die vier zusätzlichen Exporte.

Die 7.860 Prüfungen der Mausregionen ergeben für den ursprünglichen
C++-Stand und beide integrierten Varianten `a27e7c0685ee7e2d`.
Sie prüfen 32 Anfangszustände mit 18 Ereignissen und vier Kombinationen
der beiden Haupttasten im direkten Aufruf. 68.576 ABI-Prüfungen decken
alle 65.536 Codes und Grenzfälle der Zustände ab. Acht Prüfungen mit
drei gezielt veränderten Rückgaben belegen die Verwendung in C++.
Die lokalen Berichte zur unveränderten Referenz und zum privaten Rust-Link
liegen unter `.local-build/current-dev/reports/` in den Verzeichnissen
`20261215T060625.366731Z` und `20261215T060625.996373Z`.

Die Warteschlange stimmt in 292.170 Prüfungen mit dem ursprünglichen
C++-Stand überein. Prüfsumme `5902ef434ef9faac`. Verglichen sind die
einzelnen Felder einschließlich vorgegebener Zeitstempel. Ein separater
Test ersetzt für seine Dauer die SDL-Uhr, durchläuft den 32-Bit-Überlauf,
prüft den Umlauf im vollen Ring und löst den Fokusverlust aus. Bei 2.636
Prüfungen stimmen alle 98.944 Bytes. Die Folge enthält die 256 Plätze
einschließlich unbenutzter Inhalte, Positionen, Füllstand, Anzahl der
Uhrabfragen und ausgegebene Atome. Damit lassen sich auch Zeitstempel
nach dem Einreihen exakt vergleichen.

592.190 ABI-Prüfungen umfassen alle 65.792 gültigen Positionen und
Füllstände mit acht Operationen und der Sicherung vor dem Leeren.
14 Prüfungen mit geänderten Antworten belegen die Verwendung in C++.
Bei ausgeschaltetem Schalter stimmt der vorverarbeitete Produktionscode
vor und nach dem Schritt bytegenau überein.

Der Gesamtbericht `20261215T213018.762799Z` umfasst 302 C++-, 314 Rust-,
acht Format- und 33 Sanitizer-CTests, 905 Cargo-Tests und 141
Helferprüfungen in 104,0 s. Zwei separate Fixture-Tests waren ausgenommen.
Vier Fenstertests konnten beim ersten Teillauf in der Sandbox X11
nicht öffnen. Der private Xvfb-Lauf `20261215T212903.066367Z` bestand.
In der ersten Gesamtprüfung erwartete ein Helfertest noch unbewertete
Aufrufzahlen für den Ring. Der Test prüft nun beide neuen Vergleiche.
Der Release-Start bis zum Menü bestand unter `20261215T213502.345883Z`
in 21,7 s. Die [Spielprobe](../playtest/README.md#eingaben-im-spiel)
belegt sieben Ringoperationen sowie die Sicherung.

Für die Schaltflächen kombiniert die Prüfung 512 Flagkombinationen,
vier Belegungen der Rückrufzeiger und acht Folgen von Ereignissen.
Der Test zeichnet Zustände vor und nach Rückrufen, deren Gründe und
die angeforderten Klangereignisse auf. Eine Schaltfläche entfernt sich
im eigenen Rückruf. 108.550 Prüfungen liefern `b079072d757e0a2f`.
Acht ABI-Prüfungen und acht Prüfungen mit gezielt veränderten Rückgaben
ergänzen den Vergleich. Die Vorprüfungen in `.local-build/current-dev/reports/`
unter `20261215T062230.666456Z` und `20261215T062249.982434Z` ergaben
2.789.420 bytegleiche Ausgabebytes. Das Profil `input` prüft diese
Ausgabe zusätzlich gegen den gespeicherten SHA-256-Wert der ursprünglichen
C++-Implementierung und vergleicht die aktuellen Varianten direkt.

Die Bildprüfung kombiniert 576 Text- und Symbolfälle, eine deaktivierte
Fläche und 64 Bildzustände. Je Bild werden 32 × 24 RGB565-Werte verglichen
und die Füllbytes am Zeilenende geprüft. 125.007 Prüfungen liefern den
Wert `685fcd2212aaeff1`. Zusätzlich laufen 5.148 ABI-Prüfungen und 1.579
Prüfungen mit veränderten Rückgaben. Die vollständigen 984.576 Pixelbytes
der unabhängigen Vorproben stehen in `layout-state.log` unter
`.local-build/current-dev/reports/20261215T063345.309943Z/` und
`.local-build/current-dev/reports/20261215T063346.072190Z/`.

Die SDL-Eingabeprobe, die Mausweiterleitung der Spielschleife und die
Cursorproben prüfen zusätzlich die Integration unter Xvfb und mit dem
SDL-Dummy-Treiber. Sie verwenden synthetische Eingaben.

## Zeichenablauf

Auf Baum `2a7d13b2` steuert [Rust](../ja2-core/src/input/buttons/canvas.rs)
`DrawButton` über einen synchronen [Rückruf](src/canvas.rs). Der Kern prüft
Sichtbarkeit, reine Klickbereiche, Bildindex und Farbtiefe. Er verwirft
invertierte Clipgrenzen vor dem Begrenzen auf die Zielgröße. Ein leerer
Ausschnitt bleibt zulässig. Nach Grundbild, Symbol, Text und Darstellung des
gesperrten Zustands folgt die Bestätigung nur bei Erfolg aller Ebenen.
Der Aufrufer erhält das letzte Ergebnisbyte unverändert zurück.

Der [C++-Adapter](../../patches/rust-input-canvas-b465.patch) besitzt die
Objekte, sperrt die Bildfläche, prüft die Zeilenlänge und gibt die Fläche
vor dem Symbol frei. Jeder Aufruf hat einen eigenen Zustand auf dem Stack.
Rust bekommt den Kontext als undurchsichtigen Zeiger und reicht ihn
unverändert weiter. Alle Aufträge und Antworten sind Werte. Die
C++-Seite prüft die Reihenfolge vor Objektzugriffen und hält Ausnahmen
bis zur Rückkehr aus Rust fest. Der Test löst eine Ausnahme beim Zeichnen
auf die gesperrte Fläche aus. In beiden Varianten kommt sie nach der
Freigabe beim Aufrufer an.

Beim erzwungenen Zeichnen eines Kontrollkästchens setzt Rust die Markierung
für die Maus im Bereich und ändert nur das linke Tastenbit. Nach normaler
Rückkehr stellt C++ die vorherigen Tasten wieder her, auch bei einem
Fehlerergebnis. Die Bereichsmarkierung bleibt gesetzt. Bei einer Ausnahme
entfällt die Wiederherstellung wie in der Referenz.

`input.canvas_matrix` umfasst 8.675 Prüfungen, darunter 17 Bildschaltflächen-
und fünf Rahmenfälle mit je 32 × 24 Pixeln und unverändertem Zeilenpadding.
Der Vergleich von 69.568 Bytes enthält auch Teilbilder bei Fehlern,
Sperrfolgen und Mauszustände. Die ABI besteht 196.747 Prüfungen, darunter
alle 65.536 Tastenzustände mit drei Eingabebytes und verschachtelte Aufrufe.
3.770 weitere Prüfungen verfolgen die Rückgaben bis zur Wirkung im Adapter.
Ein veränderter Clip, Abbruch nach einzelnen Ebenen, fehlender Aufruf und
veränderte Tastenbits wirken sich jeweils auf die erwarteten Felder aus.

Die Abnahme `20261216T002354.728131Z` bestand in 174,8 s mit 320 C++-,
359 Rust-, acht Format- und 78 Sanitizer-Tests, 1.011 Cargo-Tests und
zwei gesonderten Fixturetests. Die [Spielprobe](../playtest/README.md#zeichnen-der-schaltflächen)
belegt den Bildpfad mit und ohne frühen Abbruch. Der Release-Build mit
Menütest bestand in 18,4 s. Die vier Berichte stehen in
`.local-build/astra-canvas-19f621b4/auftraege.json`.

## Texteigenschaften

Auf Baum `225280e1` prüft der [Rust-Kern](../ja2-core/src/input/buttons/style.rs)
die Eingaben für Text-, Bild- und kombinierte Schaltflächen sowie reine
Klickbereiche. Beim Erstellen einer Bildschaltfläche mit Text bleibt das
übergebene Ausrichtungsbyte erhalten. Der nachträgliche Aufruf für die
Ausrichtung setzt ungültige Werte auf zentriert zurück. Eine ungültige
Schrift oder Zeilenbreite lässt dagegen auch den Änderungsstatus unberührt.
Beim Entfernen des Textes bleiben der Stil der gesperrten Schaltfläche und
das ursprüngliche Mehrfarbbyte erhalten.

Alle 15 Änderungen und alle vier Erstellungsvarianten verwenden
[Werte ohne Zeiger](src/style.rs). Die [Anbindung](../../patches/rust-input-style-b465.patch)
liest die initialisierten Felder aus dem von C++ angelegten Objekt.
Zeichenketten bleiben Eigentum des C++-Aufrufers oder der Schaltfläche.
Der Austausch kopiert den neuen Text vor der Freigabe des alten Speichers,
auch bei einer Zuweisung aus dem eigenen Feld. Die zusammengesetzten
Aufrufe behalten die Reihenfolge ihrer Teilschritte bei.

Die native Matrix umfasst 186 Prüfungen mit 3.932 identischen Bytes.
69.776 ABI-Prüfungen decken unter anderem alle 65.536 Breiten und
alle 32 einzelnen Flagbits ab. 55 Gegenproben gelten den tatsächlich
übernommenen Rückgaben. Der lokale Beobachter nahm 4.896 echte Ausgaben
an und erkannte ebenso viele manipulierte Ergebnisse.

Im ersten Entwurf fehlte das erlaubte Bit 9 für Rückrufe bei gesperrten
Schaltflächen. Der Rust-Test schlug vor der Integration fehl. Die
Erstellung und die Klicklogik verwenden jetzt dieselbe Konstante.
Der erste Gesamtvergleich `20261216T003321.438866Z` meldete die zusätzliche
Diagnose für eine absichtlich abgelehnte Bildschaltfläche. Die
Erwartung enthält jetzt die vollständige Ausgabe. Der korrigierte Lauf
`20261216T003543.886533Z` bestand in 41,0 s mit wiederverwendeten Builds.
321 C++-, 362 Rust-, acht Format- und 81 Sanitizer-Tests, 1.020 Cargo-Tests
und zwei gesonderte Fixturetests bestanden.

Die [Spielprobe](../playtest/README.md#anlegen-der-schaltflächen) bestätigt
die Initialisierung und die nachträglichen Textänderungen. Der Release-Build
mit Menütest bestand in 14,4 s. Die vier endgültigen Berichte stehen in
`.local-build/astra-style-2a7d13b2/auftraege.json`. Im selben Ordner
liegen der isolierte Vergleich in `proof/` und `style-observer.log`.


## Rahmen und Symbole

Auf Baum `340d2afd` wählt der [Rust-Kern](../ja2-core/src/input/buttons/parts.rs)
den ersten freien der jeweils 40 Plätze und bestimmt die Ladereihenfolge
für bis zu sechs Rahmenteile und ein Füllpixel. Er prüft Abstände,
Belegung und Verweise vor dem Freigeben. Die [Anbindung](../../patches/rust-input-parts-b465.patch)
besitzt die Bildobjekte und liest die tatsächlichen Maße und Paletten.
Der synchrone [Rückruf](src/parts.rs) behält keine Zeiger. Nur vollständig geladene
Bilder gelangen in die Bildtabelle.

Die Tabelle erhält bei einem Fehler kein neues Bild. Der C++-Adapter
gibt zuvor geladene Teile auch dann frei, wenn der zweite Ladevorgang
oder die Füllpixelabfrage eine Ausnahme auslöst. Beide Fehler wurden
im Test künstlich ausgelöst. Die Ausnahme gelangt erst nach der
Rust-Rückkehr wieder zum Aufrufer. Der Test zählt alle Löschungen
und belegt die anschließende Wiederverwendung des ersten Platzes.

Bei externen Symbolen bleibt die Suche nach dem Bildobjekt auch vor
der Ablehnung eines Bildindex über 32.767 erhalten. Entfernen mit
Kennung −1 markiert die Schaltfläche für die nächste Darstellung und
liefert wie bisher `FALSE`. Die native Matrix umfasst 341 Prüfungen
mit 4.540 identischen Bytes einschließlich der Ausgabe einer echten
Schaltfläche. Hinzu kommen 2.343 ABI-Prüfungen und 31 Prüfungen
zur Verwendung der Rückgaben und zur Freigabe bei Abbruch.

Der [Spieltest](../playtest/README.md#blumengalerie) belegt die Zuordnung
externer Symbole. Der isolierte Test des Beobachters bestätigte 20.224
Rückgaben und erkannte ebenso viele veränderte Werte und 12.800
zusätzliche Rückrufe. Die Prüfung umfasst den mit Clang instrumentierten
C++-Teil und das reguläre Rust-Archiv. Reproduktion über
`.local-build/astra-parts-225280e1/proof/compare.sh`, Ausgabe in
`parts-observer-ok.log` eine Ebene darüber.

Der Gesamtvergleich `20261216T004939.685815Z` bestand in 121,0 s mit
322 C++-, 365 Rust-, acht Format- und 84 Sanitizer-Tests. Dazu kommen
1.029 Cargo-Tests und zwei separate Fixturetests. Der Release-Build
mit Menütest bestand in 16,8 s. Alle vier Berichte verzeichnet
`.local-build/astra-parts-225280e1/auftraege.json`.


## Fensterprüfung und Mausposition

Auf Baum `02d1caed` prüft der [Rust-Kern](../ja2-core/src/input/coords.rs)
beim Start die logische Größe von 1 bis 32.768 je Achse und ermittelt
die Mitte. Für Bewegungen begrenzt er das letzte zulässige Pixel
einschließlich, beim Lesen des Rechtecks rechnet er bis zur exklusiven
rechten und unteren Kante. Die Eingabeposition wird vor der Begrenzung
auf die Zugehörigkeit zur Spielfläche geprüft. So kann beim Loslassen
außerhalb des Bilds der Mauszustand zurückgesetzt werden. Das Versetzen
des Zeigers verwendet die Pixelmitte und den vorzeichenlosen Vergleich
der Größen aus der ursprünglichen Implementierung.

Die [drei Wertfunktionen](src/coords.rs) führen keine Fensteroperationen
aus. Die [Anbindung](../../patches/rust-input-coords-b465.patch) ruft die
vorhandene Präsentationsgeometrie auf. Für leere oder überlaufende
Begrenzungen bei Bewegung und unzulässige ganzzahlige Umwandlungen
verwirft Rust die Ausgabe. Die ABI prüft solche ungültigen Vorgaben
getrennt vom C++-Vergleich. Beim bloßen Auslesen bleiben auch vertauschte
Kanten darstellbar. Nur vollständig berechnete Koordinaten gelangen
zurück in den Spielzustand.

861 native Prüfungen vergleichen Aufrufreihenfolge, Positionen, beide
Ecken, Fehlerausgänge und den Eintrag in die Ereigniswarteschlange.
Bei allen vier Kombinationen von `P710_RUST_INPUT` und
`P710_RUST_VIEWPORT` stimmen die 18.071 Bytes überein. Für die zwei
zusätzlichen Kombinationen wurde nur das Objekt für `SDLPresentation.cpp`
in privaten Testprogrammen mit der C++-Projektion neu gebaut. Die
140 ABI- und 134 Aufrufprüfungen liefen mit beiden Projektionen.
Die [Spielbeobachtung](../playtest/README.md#mausposition-und-fenstergrenzen)
bestand auch separat mit 6.036 echten Rückgaben und ebenso vielen
erkannten Abweichungen.

Der Komponentenlauf `20261216T010337.404872Z` bestand in 107,9 s mit
323 C++-, 368 Rust-, acht Format- und 87 Sanitizer-Tests. Dazu kommen
1.038 Cargo-Tests und zwei eigenständige Fixturetests. Der Release-Build
mit Menütest bestand in 13,7 s. Die [Spieltests](../playtest/README.md#mausposition-und-fenstergrenzen)
sind zusammen mit beiden Buildberichten in
`.local-build/astra-pointer-340d2afd/auftraege.json` verzeichnet.
Der Ordner enthält zusätzlich `four.py`, `four.log`, `proof/compare.cpp`
und `coords-observer-ok.log`.

## Steuerung der Mausbegrenzung

Auf Baum `2b796ab5` steuert der [Rust-Kern](../ja2-core/src/input/confine.rs)
das Setzen, Wiederherstellen, Freigeben und Abfragen. Er beschneidet
das Rechteck und entscheidet anhand der einzelnen Rückmeldungen über
das weitere Vorgehen. Schlägt das Setzen fehl, erhält SDL eine Kopie
des alten Rechtecks oder einen Nullzeiger. Misslingt auch diese Rücknahme,
wird die Anforderung gelöscht. Eine fehlgeschlagene einfache Freigabe
behält sie. Bei einer Abfrage sucht der aktive Pfad mit Fensterbindung
auch ohne Anforderung das Fenster.

Die [Schnittstelle](src/confine.rs) behält keine Zeiger. Im
[C++-Adapter](../../patches/rust-input-confine-b465.patch) bleiben
Fenster, Geometrie, die vorhandene exakte Kantenberechnung mit
`long double` als Ausweichpfad und der vorbereitete Zustand. Erst eine
passende Rust-Rückgabe gibt die Änderung frei. Der Adapter fängt
Ausnahmen im Rückruf und wirft sie nach der Rückkehr erneut.

Die Sequenz vergleicht bei 725 Prüfungen 7.175 Bytes einschließlich
Aufrufreihenfolge, beider Schreibversuche, gespeicherter Geometrie und
Gleitkommaausnahmen. 70.180 Prüfungen betreffen die ABI und 78 den
tatsächlichen Aufruf einschließlich geänderter Rückgaben, veränderter
Kante, verschachtelter Abfrage und Ausnahme. Der separate Prüflauf des
[Beobachters](../playtest/confine_calls.h) bestätigte 26.372 Folgen
und erkannte jede geänderte Rückgabe sowie fünf fehlerhafte Abläufe.

Der Komponentenlauf `20261216T011941.886577Z` bestand in 118,5 s mit
324 C++-, 371 Rust-, acht Format- und 90 Sanitizer-Tests, dazu
1.044 Cargo-Tests und zwei eigenständige Fixturetests. Die
[Spieltests](../playtest/README.md#zeigerposition-in-a9) und der
Release-Build mit Menütest in 13,5 s sind zusammen mit dem
Komponentenlauf in `.local-build/astra-confine-02d1caed/auftraege.json`
verzeichnet. Im gleichen Ordner liegen `proof/compare.cpp` und
`confine-observer-ok.log`.
