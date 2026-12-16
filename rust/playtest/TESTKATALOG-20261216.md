# JA2-Spieltests und Leistung

Im Projektstamm von DEB13-JA2 ausführen. Der Test verwendet das lokale
Einzelspielerprofil und startet pro Durchlauf einen eigenen Xvfb.

| Befehl | Umfang |
| --- | --- |
| `python3 -B rust/playtest.py timer` | Ein Debug-Paar bis zur Karte |
| `python3 -B rust/playtest.py timer --save --no-performance` | Drei Speicherzyklen und Kaltladen ohne interne Messung |
| `python3 -B rust/playtest.py gesamt --save --no-performance` | Alle Rust-Schalter aus gegen alle an, mit wechselseitigem Laden |
| `python3 -B rust/playtest.py gesamt --save --rust-calls` | Zusätzlich tatsächliche Rust-Aufrufe und Rückgabestatus zählen |
| `python3 -B rust/playtest.py gesamt --flower-gallery --sound` | Im privaten Profil ein Lesezeichen ergänzen und zehn Blumenbilder sowie den Rückweg prüfen |
| `python3 -B rust/playtest.py gesamt --imp-page --sound` | Im Browser die vier Beschriftungen der I.M.P.-Hauptseite prüfen |
| `python3 -B rust/playtest.py gesamt --mail-delete --sound` | Entfernen abbrechen und bestätigen, danach die Nachricht wieder laden |
| `python3 -B rust/playtest.py gesamt --mail-help --rust-calls --sound` | Zusätzlich den Stereomischer und die Ausgabe an SDL prüfen |
| `python3 -B rust/playtest.py gesamt --document-mod --sound` | Zusatzdokument aus dem privaten Profil |
| `python3 -B rust/playtest.py gesamt --team --sound` | Zwei Verträge und zehn Sortierbefehle |
| `python3 -B rust/playtest.py gesamt --ledger --world-clock --sound --repeat 2` | Zwei Vergleiche von Logbuch, Finanzbuch, Dokumentenarchiv und Weltuhr mit Ton |
| `python3 -B rust/playtest.py gesamt --world-clock --sound --repeat 2` | Zwei Paare mit laufender Weltuhr, erneuter Pause und Aufrufzählern |
| `python3 -B rust/playtest.py gesamt --mail-help --rust-calls` | Zusätzlich das Hilfefenster am Postsymbol einblenden und dessen Hintergrund prüfen |
| `python3 -B rust/playtest.py gesamt --mail --rust-calls` | Im Laptop eine Nachricht lesen, den Lesestatus durch Laden zurücksetzen und nach erneutem Lesen zwischen beiden Spielversionen austauschen |
| `python3 -B rust/playtest.py timer --release --save` | Drei Release-Paare bis zum erneuten Laden |
| `python3 -B rust/playtest.py timer --release --save --overhead` | Zusätzlich drei Rust-Läufe mit abgeschalteter Messung |
| `python3 -B rust/playtest.py timer --release --save --cpus 2 3` | Spiel und Steuerung auf vCPU 2, Xvfb auf vCPU 3 |

Die Einzelprofile stammen aus [parity.py](../parity.py). Der Profilname
wählt den einzigen wechselnden Rust-Schalter. `--repeat N` setzt die Paarzahl.
Der normale Spieltest misst beim Verhaltensvergleich mit einem Paar mit.
An größeren Meilensteinen nach dem [Paritätslauf](../PARITAET.md) die
Release-Reihe bündeln. Beide verwenden dieselbe lokale Buildsperre.
Zusätzliche Messreihen dürfen die Rust-Integration nicht aufhalten.
Mit `--cpus` verwendet der Aufruf `taskset` nur für seine Kindprozesse.
Die Zahlen müssen in der aktuellen CPU-Auswahl liegen. Ergebnisse mit
unterschiedlicher Prozessoraffinität getrennt beurteilen.

## Gesamtvergleich

`gesamt` verwendet für die vollständige C++-Referenz ein eigenes
Buildverzeichnis `reference` und für die Gegenseite den regulären
`rust`-Build. In Release kommt jeweils `release-` vor den Namen.
Der Vergleich prüft alle Schalter in beiden Richtungen, die übrigen
Buildoptionen, Hilfe und Profilprüfung. Der private Link verwendet auf
der Referenzseite kein Rust-Archiv. Für die Rust-Seite vergleicht der
[Helfer](backends.py) die Verweise der tatsächlichen Spielobjekte
einschließlich der Archivmitglieder mit den erwarteten ABI-Funktionen.
Er kontrolliert außerdem die Definitionen in den 19 Rust-Archiven aus
`ARCHIVES` und die Exporte von Original und Testprogramm. Der Link belegt
keinen Aufruf während des Spiels. Dafür gelten die Nachweise der einzelnen
Gruppen.

Auf dem Unicode-Stand `9a47cd7` stimmten bei 13 ausgeschalteten gegenüber
13 eingeschalteten Schaltern die Menübilder, sechs Speicher- und Ladezyklen
und beide Ladevorgänge in neuen Prozessen überein. Im Rust-Link verwiesen
26 Spielobjekte auf 45 ABI-Funktionen. Der Debug-Lauf mit Xvfb und
abgeschalteter Zeitmessung dauerte einschließlich Build 51,087 Sekunden.
Der Bericht liegt in
`.local-build/current-dev/reports/20261214T233116.101689Z/BERICHT.md`.

### Rust-Aufrufe im Spiel

`--rust-calls` erzeugt aus den C-Headern des aktuellen Rust-Builds
[typgeprüfte Weiterleitungen](calls.py). Der private Link prüft jeden
Verweis der Spielobjekte auf die Zähler sowie die Weiterleitung an die
echten Exporte. Das C++-Referenzprogramm bleibt frei von Rust-Symbolen.
Für die [Lichttabellen](../ja2-palette-ffi/README.md#schatten--und-intensitätstabellen)
prüft der Zähler beim Start genau 512 Blöcke. Die oberen Indexbytes müssen
zweimal von 0 bis 255 laufen, zuerst mit dem Faktor `0.48f` für den Schatten,
dann mit `0.80f` für die Intensität. Eine fehlende oder überzählige Rückgabe,
ein falsches Indexbyte oder ein anderer Faktor lässt den Lauf scheitern.
Die Zähler laufen nur im privaten Rust-Spiel, ohne Leistungsmessung.
Der Spieltest prüft wie sonst auch die sichtbaren Menübilder und Zustände.

Der Bericht zeigt je Prozess die Zahl der abgeschlossenen Aufrufe. Bei
Funktionen mit Status folgt nach dem Schrägstrich die Zahl der Aufrufe,
deren Rückgabe vom regulären Status abwich. Bei den Blittern und der
Initialisierung der SGP-Uhr ist der Erfolgswert 1. Für Archiv-, Bild-,
Kit-, Text- und Gameplay-Timer-Status gilt 0.
Ein anderer Status kann etwa einen inaktiven SLF-Eintrag oder ein zu
kurzes Textziel anzeigen. Häufigkeiten allein belegen weder gleiche
Nutzdaten noch eine Übernahme des Ergebnisses durch den Aufrufer.
Funktionsgruppen behalten deshalb ihre eigenen Vergleichsfälle.

Auf `2421163` erreichte der englische Debug-Ablauf mit einer frischen
Kampagne und anschließendem Kaltladen 21 der 47 Rust-Exporte. Dabei
zählte der Beobachter im Kampagnenprozess je 42 direkte Aufrufe für
UTF-16LE-Schreiben und -Lesen. Das Kaltladen des C++-Spielstands in
einem neuen Rust-Prozess erreichte 14 Leseaufrufe und keinen Schreibaufruf.
Alle lieferten den regulären Status. Innerhalb jedes `SaveGame` und
`LoadSavedGame` bestätigte ein eigener Zähler im aufrufenden Thread
sieben erfolgreiche Ausgaben in nichtleere Zielpuffer. Größenabfragen
bleiben dabei außen vor. Die 26 übrigen Exporte sind in
diesen Szenen ungeprüft. Der Lauf ist kein Maß für den Anteil des
migrierten Codes. Der lokale Bericht liegt unter
`.local-build/current-dev/reports/20261214T234545.546598Z/BERICHT.md`.

## Postfach und Spielstände

`--mail` schließt die drei Speicherzyklen und beide Kaltstarts aus
`--save` ein. Die Probe prüft das Verhalten ohne Zeitmessung und
verwendet auch im Release-Modus standardmäßig ein Paar. Die kürzeren
Tests bleiben unverändert.

Im englischen Referenzprofil enthält das Postfach fünf Nachrichten.
Vier sind gelesen, alle fünf als neu markiert. Der Test speichert diesen
Zustand als A. Er öffnet den Laptop über die Tastatur und klickt im
Spielprogramm auf die Mitte der aktiven Region des Postfachsymbols.
Beim Eintritt in `HandleEmail` muss die Anforderung zum Öffnen der
ungelesenen Nachricht gesetzt und nach der Verarbeitung gelöscht sein.
Ein erfolgreich dargestelltes Bild muss die geöffnete Nachricht mit
der Kennung 4 als gelesen bestätigen. Der Test schließt das Fenster
über seine eigene Schaltfläche. So löst der nächste Besuch eine
erneute Auswahl aus. Beim Verlassen des Postfachs verlieren alle
fünf Nachrichten ihre Neu-Markierung.

Nach dem Laden von A müssen alle fünf ursprünglichen Statuspaare
wiederhergestellt sein, sowohl bei Rückkehr aus dem Lader als auch
nach der Überblendung im Kartenbild. Ein zweiter Besuch muss dieselbe
Nachricht erneut öffnen. Die Spielstände B und C behalten den
gelesenen Zustand. Zwei neue Prozesse laden B jeweils aus dem anderen
Backend in einem leeren Profil und prüfen den Zustand erneut.

Die Rohdaten erfassen die vorhandenen Kennungen (`ids`), den Lesestatus
(`read`) und die Neu-Markierung (`fresh`) als Bitmasken. Bit 0 entspricht
Nachricht 0. Der Beobachter verlangt die Reihenfolge 0 bis 4 und
Statusbytes mit den Werten 0 oder 1. Der Test ist an diese
Startbelegung gebunden. Andere
Startpostfächer und spätere Nachrichten benötigen eigene Fälle.

Im Debug-Gesamtvergleich auf Baum `ccc33692` mit Aufrufzählern
erreichte das Spiel 60 von 96 Rust-Exporten. Beide Rust-Prozesse
bauten die Lichttabellen mit je 512 Blöcken auf. Für feste Namen waren
680 Aufrufe im Kampagnenstart und 340 beim Kaltladen erfolgreich.
Für die Formatübersetzung waren es in diesem Durchlauf 48.358 und 2.966
erfolgreiche Aufrufe einschließlich der Größenabfragen.
Bei den [Bitmapschriften](../ja2-text-ffi/README.md#bitmapschriften)
entstand je Prozess ein englischer Zeichensatz samt Index. Die
Kampagne und der Kaltstart erreichten 32.322 und 8.888 Textmessungen,
14.715 und 1.261 Höhenabfragen sowie 7.365 und 262 Positionierungen. Pro
Prozess prüfte Rust 4.673 Glyphen beim Laden. Alle 13.599 und 536
geprüften Zeichenfolgen gingen über die [Rust-Ausgabe](../ja2-text-ffi/README.md#bitmapglyphen).
Im Hilfefenster nutzte das Spiel außerdem je 102 Einzelabfragen für
`GetIndex` und `GetWidth`. Beim Kaltladen blieben beide Zähler null.
Die Farbcodeauswertung erreichte 1.525 und 24 erfolgreiche Aufrufe.
Die separate Aufteilung formatierter Hilfetexte wurde auf diesem Spielweg nicht ausgelöst.
Für [verwaltete Flächen](../ja2-blit-ffi/README.md#grafikflächen-im-spiel)
erreichten beide Prozesse Füllen, Kopieren, Skalieren, indizierte
Ausgabe und Rechteckschatten. Hinzu kamen bei der [Bildübernahme](../ja2-blit-ffi/README.md#bildübernahme)
58 erfolgreiche Aufrufe in der Kampagne und 14 im Kaltstart. Der Bildschatten ist separat mit
synthetischen Fällen in den Originalobjekten geprüft.
Die [Hintergrundkopie](../ja2-blit-ffi/README.md#scrollen-und-hintergrundpuffer)
lief 7.834-mal im Kampagnenstart und 3.759-mal beim Kaltladen ohne
Ablehnung. Beide Prozesse müssen die Funktion erfolgreich aufrufen.
Größenberechnung, separate Gültigkeitsprüfung und Scrollen wurden in
diesen Szenen nicht über die ABI aufgerufen.
Bei den [PCX-Ladern](../ja2-raster-ffi/README.md#spielpfad) liefen in
der Kampagne 52 Kopfprüfungen und 104 Dekoderaufrufe, beim Kaltladen
zehn Kopfprüfungen und 20 Dekoderaufrufe. Alle waren erfolgreich.
Die Zähler erfassen auch wiederholtes Laden derselben Datei. Die
TGA-Funktionen wurden in dieser Szene nicht aufgerufen.
Für [PNG](../ja2-png-ffi/README.md#spielpfad) gab es je Prozess zwei
Kopf- und Versatzprüfungen und eine RGB565-Umwandlung. Die JPC-Ersetzung
ist mit einem eigenen Testprofil geprüft.
Alle acht [INI-Regeln](../ja2-ini-ffi/README.md) liefen in beiden
Prozessen. Beim Kampagnenstart gab es 10.922 und beim Kaltladen
6.877 erfolgreiche Aufrufe. Kein INI-Aufruf wurde abgewiesen.
Die Aufrufzähler prüfen im englischen Profil außerdem die Rückgaben
des [XML-Tabellenkerns](../ja2-text-ffi/README.md#absender-und-logbuch).
In beiden Prozessen ergaben jeweils 2.482 Ereignisse 59 Absender und
81 Logbuchzeilen zur Übernahme. Bei [MERC-Post und Mineralien](../ja2-text-ffi/README.md#merc-post-und-mineralien)
lieferten je 10.971 Ereignisse 255 Verfügbarkeitsmeldungen,
255 Aufstiegsmeldungen und zwei Mineralienzeilen.
Bei diesen fünf Tabellen lässt jede Ablehnung die Prüfung scheitern.
Bei den [vier Datensatzladern](../ja2-text-ffi/README.md#vier-datensatzlader)
prüft der Zähler zusätzlich 16 Kampagnenereignisse, 159 Ladehinweise,
28 Archivzeilen und 15 Stimmen. In beiden Prozessen ergaben jeweils
5.672 Aufrufe genau die zwei erwarteten Feldablehnungen ohne Abbruch. Die Inhalte und den Verbrauch
im Spiel prüft der separate Tabellenvergleich.
Die [E-Mail- und Trupplisten](../ja2-text-ffi/README.md#e-mail-und-truppnamen)
ergaben je Rust-Start 3.026 Ereignisse mit 76 E-Mails, ebenso vielen Betreffzeilen,
210 Nachrichtentexten und 41 Truppnamen. Der Zähler belegt die Aktionen beim
Laden. Die Ausgaben von Postfach und Karte prüft die synthetische VFS-Probe.
Die [Kartendaten](../ja2-text-ffi/README.md#briefing-und-versandziele)
aus 367 Ereignissen je Prozess ergaben ein Briefing und 17 Versandziele.
Alle drei Zähler für Übergänge ohne bekannte Briefinggröße blieben null.
Für jede Speicherung und jeden Ladevorgang wurden sieben Textfelder
über die UTF-16LE-ABI ausgegeben. Alle vier Prozesse endeten regulär.
Siehe `.local-build/current-dev/reports/20261215T051556.649518Z/BERICHT.md`.

## Zeigerposition in A9

Auf Baum `2b796ab5` verfolgt der [Beobachter](observer.cpp)
mit `--sector-cross` die Übergabe von `SimulateMouseMovement` über
`NativeLogicalToWindow` bis `SDL_WarpMouseInWindow`. Der
[Auswerter](drive.py) rechnet die Fensterkoordinaten aus Pixelmitte und
aufgezeichneter Geometrie nach und prüft beide 32-Bit-Werte. Die
Rohdaten stehen unter `pointer_warps` in den Einzelberichten. Auf das
logische Pixel (708, 386) folgten bei 1.280 × 720 in beiden Spielen
die Werte 708,5 und 386,5. Im selben Aufruf liefen einmal die
Rust-Fensterprüfung und einmal die Rückprojektion. Beim wechselseitigen
Kaltladen gab es keinen solchen Aufruf. Der Debug-Lauf mit Xvfb und Ton
`20261216T012346.268284Z` bestand in 75,1 s. Geprüft sind die
Argumente am SDL-Eingang. Die anschließende Desktopposition sowie
weitere Skalierungen im Spiel bleiben offen.

Im Postfachlauf mit `--mail-help --laptop-clip` und Ton
`20261216T012206.910759Z` in 80,3 s setzte und bestätigte der
Rust-Pfad dreimal die Grenzen (344, 142) und (935, 571). Hinzu kamen
13 Freigaben, beim Kaltladen weitere drei. Der
[Beobachter](confine_calls.h) prüft für jeden Aufruf die Reihenfolge
und Rückgabe. Wiederherstellung und Fehler bei der Rücknahme deckt
die [native Matrix](../ja2-input-ffi/README.md#steuerung-der-mausbegrenzung) ab.

## Mausposition und Fenstergrenzen

Auf Baum `02d1caed` prüft der [Beobachter](coords_calls.h) alle
Rückgabefelder der [Koordinatenfunktionen](../ja2-input-ffi/README.md#fensterprüfung-und-mausposition).
Im Postfachlauf mit `--mail-help --laptop-clip --sound` wurden 25
Positionen umgerechnet, davon 21 bei aktiver Mausbegrenzung und vier
ohne Begrenzung. Beim Auslesen des Rechtecks wurden unmittelbar
am Laptop je dreimal Fensterprüfung, Umrechnung der Ecken und
Rundung der Kanten belegt. Beide Spiele erhielten dreimal das
Rechteck von (344, 142) bis (935, 571). Der Debug-Lauf mit Xvfb und
Kaltladen `20261216T010528.799947Z` bestand in 79,8 s.

Der A9-Lauf `20261216T010655.175840Z` bestand in 76,3 s. Dort wurden
81 freie Positionen, eine Abfrage des Rechtecks und ein Aufruf zum
Versetzen des Zeigers bestätigt. Die Umrechnung zurück in Fensterkoordinaten
war erfolgreich. Die direkte Übergabe dieser Position an SDL ist auf
diesem Stand nur für die native Vergleichsmatrix belegt. Beim Kaltladen
beider Szenen wurden jeweils zwei freie Positionen umgerechnet.

## Mausbegrenzung am Laptop

`python3 -B rust/playtest.py gesamt --laptop-clip --sound` öffnet im
englischen Spiel den Laptop mit aktivierter Mausbegrenzung. Nur das
private Testprofil setzt `LAPTOP_MOUSE_CAPTURED = TRUE`. Die Probe
verwendet den Postfachablauf mit Aufrufzählern und wechselseitigem Laden.
Sie vergleicht die logischen Kanten unmittelbar nach dem Aufruf aus
dem Laptop mit dem über SDL zurückgelesenen Rechteck. Der Rust-Prüfer
bestätigt je Aufruf genau eine Umrechnung sowie das [Ergebnis und das
Genauigkeitsflag](barrier_calls.h). Die aktivierte Probe misst keine Zeit
für einen Leistungsvergleich.

Auf Baum `75a7be59` bestätigte der Vergleich `20261215T223100.134223Z`
je drei Begrenzungen von (344, 142) bis (935, 571) bei 1.280 × 720.
Beim Kaltladen öffnet sich kein Laptop. Der reguläre Postfachlauf
`20261215T222711.356212Z` ohne diese Einstellung erreichte den
neuen Export nicht. Die [native Matrix](../ja2-input-ffi/README.md#mausbegrenzung)
deckt Skalierung und fehlgeschlagene SDL-Aufrufe ab.

## Fenster und Maus

Auf Baum `17c31bfa` erreichte der Debug-Lauf mit `--mail-help --rust-calls`
63 von 100 Exporten. Rust berechnete das Bildrechteck beim Kampagnenstart
17.184-mal und beim Kaltladen 7.402-mal. Die Umrechnung von Fenster- in
Spielkoordinaten gelang 16- und zweimal. Acht Prüfungen der Bildgrenzen
liefen in der Kampagne. Die Gegenrichtung ist im
[nativen Test](../ja2-blit-ffi/README.md#bildgeometrie-und-mauskoordinaten)
geprüft. Ein Programmaufruf zum Versetzen der Maus blieb in beiden
Spielprozessen aus. Die Zähler erfassen auch wiederholte Abfragen je Frame.
Siehe `.local-build/current-dev/reports/20261215T052658.225586Z/BERICHT.md`.

Auf Baum `3de9d302` erreichte derselbe Ablauf 65 von 102 Exporten.
Je zwei Größenprüfungen liefen in beiden Rust-Prozessen. Beim Start
berechnete Rust 14.505 Aktualisierungen von Bildschirmbereichen,
beim Kaltladen 5.545. Ein Aufruf kann auch ein leeres Rechteck ergeben.
Die Listeninhalte prüft der [native Vergleich](../ja2-blit-ffi/README.md#geänderte-bildschirmbereiche).
Siehe `.local-build/current-dev/reports/20261215T053652.250084Z/BERICHT.md`.

Auf Baum `4c3d3565` erreichte der Lauf 67 von 104 Exporten. Rust
berechnete und zeichnete den [Mauszeiger](../ja2-blit-ffi/README.md#mauszeigerausgabe)
2.759-mal in der Kampagne und 2.259-mal beim Kaltladen. Mit
`--mail-help --rust-calls` müssen beide Zahlen je Prozess positiv und
gleich sein. Jede Ablehnung lässt die Prüfung scheitern. Die Pixel
prüft der separate native Test vor der Übergabe an SDL.
Siehe `.local-build/current-dev/reports/20261215T054332.074820Z/BERICHT.md`.

## Strategische Ereignisse

Im englischen Kampagnenstart auf Baum `7f15e6f9` mit Ton, Postfach und
Kaltladen liefen `ja2_event_schedule` und `ja2_event_allowed` je 163-mal.
Der Beobachter berechnet Art, Zeitpunkt, Versatz und Zulässigkeit
unabhängig in C++ nach. Alle Ergebnisse stimmten. Beim Kaltladen wurde
kein neuer Termin vergeben. Fälligkeit und Folgetermine deckt hier der
[native Vergleich](../ja2-event-ffi/README.md#zeitplanung) ab.

## Weltuhr

Auf Baum `600649c0` bestätigte der Vergleich für die Kampagne mit
dreimaligem Speichern und Laden sowie für das Kaltladen des C++-Spielstands
alle erreichten Rust-Rückgaben.

| Aufruf | Kampagne | Kaltladen |
| --- | ---: | ---: |
| `ja2_event_clock` | 4 | 1 |
| `ja2_event_minutes` | 117 | 3 |
| `ja2_event_daylight` | 712 | 12 |
| `ja2_event_rate` | 16 | 3 |

Die Häufigkeiten hängen vom Spielablauf ab. Die fünf übrigen Funktionen
der [Weltuhr](../ja2-event-ffi/README.md#weltuhr) sind im nativen Test
geprüft.

Der [Beobachter für die Taktsteuerung](event_clock_calls.h) vergleicht
alle sechs Felder von `ja2_event_tick` und die drei von `ja2_event_finish`.
Auf Baum `a6040d84` erreichte der Einstieg mit Postfach und Kaltladen
keinen der beiden Aufrufe. Die aktive Uhr prüft der
[native Vergleich](../ja2-event-ffi/README.md#taktsteuerung).
Eine separate lokale Gegenprobe mit einer Million Eingaben je Funktion
erreichte alle drei Aktionen und erkannte jede einzeln veränderte
Rückgabe in neun Millionen Versuchen.

## Laufende Weltuhr

`--world-clock` startet eine frische englische Kampagne und wartet
bis zum Ende der Kartenprobe. Der private Prüflink hält die Weltuhr
einmal an, wählt eine Spielsekunde pro Sekunde mit zwei Aktualisierungen
und setzt sie wieder in Gang. Die normale Spielschleife ruft
`UpdateClock` auf. Die Probe ändert weder den Zeitstempel noch die
Ereignisliste direkt. Nach dem ersten Sekundenschritt pausiert sie und
verlangt, dass die Weltzeit für mindestens 1.100 Millisekunden der
laufenden Basisuhr stehen bleibt.

Auf Baum `347dcd68` mit Ton ergaben zwei C++/Rust-Paare dieselbe Folge
90.000, 90.001 und 90.001. Die Rust-Läufe erreichten 94 und 93 Taktpläne
sowie jeweils zwei Abschlüsse, 15 Fälligkeitsprüfungen und 12 Entscheidungen
über Folgetermine. Die Probe prüft Kalenderfelder und Rückgaben. Die
genaue Zahl der Spielschleifen kann variieren. Die Einstellung der
Geschwindigkeit erfolgt im Test über die Engine. Die Bedienung der
Beschleunigungsschaltflächen und längere Zeiträume bleiben offen.

Der Modus aktiviert die Rust-Aufrufzähler selbst und läuft getrennt
von Spielstand-, Postfach- und Leistungstests.

## Uhrformat

Der [Beobachter](event_wire_calls.h) vergleicht die 62 Bytes der
[Weltuhr im Spielstand](../ja2-event-ffi/README.md#weltuhr-im-spielstand)
feldweise mit den Ein- und Ausgaben der Rust-Funktionen. In der
Kampagne auf Baum `39efc133` erreichte der Test sechs Kodierungen und
drei Dekodierungen. Jede Speicherung kodiert einmal. Beim Laden wird
der vorhandene Zustand vor dem Einlesen kodiert und das Ergebnis
anschließend dekodiert. Das Kaltladen des C++-Spielstands erreichte
beide Aufrufe je einmal. Alle Werte stimmten. Der Gegenversuch lud
den Rust-Spielstand mit C++. Das belegt die getesteten Felder und
Abläufe. Vollständige Spielstanddateien können sich unterscheiden.

## Pause und Zeitstufen

Auf Baum `347dcd68` erreichte die Kampagne mit Postfach und Ton
16 Stufenentscheidungen, 32 Pausenaufrufe und 1.824 Abfragen der aktiven
Zeitbeschleunigung. Im Kaltstart mit C++-Spielstand waren es 3, 5 und 34.
Der C++-Beobachter bestätigte die Rückgaben der drei Rust-Funktionen.
Die gezielte Verweigerung einer Änderung deckt die
[native Matrix](../ja2-event-ffi/README.md#pause-und-zeitstufen) ab.

## Logbuch und Finanzbuch

Beim Start mit Postfach und Ton auf Baum `47c07466` wurden drei
Logbucheinträge und ein Finanzdatensatz in Rust kodiert. Das Kaltladen
des C++-Spielstands erreichte die Logbuchkodierung einmal. In diesen
Abläufen blieben die Seitenleser ungenutzt. Der Beobachter prüft
sämtliche Felder gegen die 12 oder 14 Bytes der
[Datensätze](../ja2-save-ffi/README.md#logbuch-und-finanzbuch).

`--ledger` öffnet in einer frischen englischen Kampagne die erste
Logbuchseite, die Finanzübersicht und die erste Buchungsseite. Die
Klickziele kommen aus den aktiven Schaltflächen des Spiels. Auf beiden
Seiten müssen Seite 1 und der erste Eintrag mit ID 0 vorliegen. Die
Probe vergleicht seine Felder in der Ereignisfolge und jeweils 34.560
RGB-Bytes aus dem X11-Fenster ab Position (440, 221). Die beiden
480 × 24 Pixel großen Ausschnitte müssen bei zwei aufeinanderfolgenden
Aufnahmen stabil sein und sich voneinander unterscheiden. Gespeichert
werden ihre SHA-256-Werte. Die Bilder bleiben im Arbeitsspeicher.

Auf Baum `47c07466` mit Ton und Weltuhr erreichten zwei Paare in
54,7 s dieselben Zeilen. Pro Rust-Start liefen drei Schreib- und
zwei Leseaufrufe für Logbucheinträge sowie ein Schreib- und drei
Leseaufrufe für Finanzzeilen. Weitere Seiten prüft die
[native Matrix](../ja2-save-ffi/README.md#logbuch-und-finanzbuch).
Speichern, Postfach und Leistungsmessung laufen separat.

Auf Baum `320900d9` mit Ton und Weltuhr waren die Zeilen erneut gleich.
Die Rust-Variante erreichte in diesem Paar sechs Seitenberechnungen
für das Logbuch, vier für das Finanzbuch und je zwei Aufrufe für
Datensatzanzahl und letzte Seite. Der Lauf dauerte 30,8 s.

Auf Baum `1bb49f2f` ergab dieselbe Probe mit Ton und Weltuhr in
30,7 s gleiche Zeilen und erste Einträge. Von 19 Dekodierungen
im Finanzbuch entfielen 16 auf die Rückwärtssuchen. Der Beobachter
prüfte deren Zustand nach jeder Buchung sowie zwei Ausgabensummen.
Die Listenfilter liefen in der [nativen Matrix](../ja2-save-ffi/README.md#finanzübersicht).
Der separate Postfach-, Speicher- und Kaltladevergleich dauerte 70,5 s.

### Dokumentenarchiv

Seit Baum `5c5606f5` öffnet `--ledger` anschließend das erste
Dokument über seine aktive Mausregion. Die Probe verlangt zunächst
Kennung 0 und ungelesenen Zustand. Nach dem Klick überprüft sie Format
255, erste Zeile, gesetzte Lesemarkierung und eine veränderte
Dokumentenfläche von 345 × 164 Pixeln. Sie wechselt zum Logbuch und
öffnet das Archiv erneut. Der erste Eintrag muss dabei weiterhin
als gelesen erscheinen.

Mit Ton und Weltuhr dauerte der Vergleich 40,1 s. Die Bildausschnitte
vor und nach dem Klick stimmten jeweils zwischen C++ und Rust überein.
Rust erreichte zwei Dekodierungen, vier Kodierungen und 248
Aufrufe für die Auswahl ungelesener Dokumente. Die letzte Zahl hängt
vom Bildablauf ab. Die Prüfung umfasst den erneuten Einstieg in das
Archiv innerhalb derselben Kampagne. Der separate
Spielstandvergleich dauerte 75,9 s.

### Programmwechsel

Seit Baum `c9be2952` wechselt `--ledger` nach dem zweiten Archivbesuch
mit Tab zum Logbuch und mit Strg+Tab zurück. Die Probe betätigt
die Schaltfläche zum Minimieren. Danach müssen das Archiv minimiert,
Seite 1 des Logbuchs aktiv und die erste Bildzeile erneut identisch
sein. Zwei Paare mit Ton und Weltuhr dauerten zusammen 61,3 s.

Die [sechs Rust-Funktionen](../ja2-laptop-ffi/README.md) liefen
im Spiel. Pro Rust-Start gab es neun Aufrufe zu Lesezeichen,
eine Initialisierung der Programmreihenfolge, fünf Öffnungen,
zwei Tabwechsel und je eine Auswahl und Wiederherstellung.
Die Aufrufprobe prüft die einzelnen Übergänge. Das vollständige
Speichern und Laden der Lesezeichen ist damit nicht eigens belegt.

## Browser

Auf Baum `0f1665d5` öffnet `--ledger` nach dem Minimieren den Browser.
JA2 zeigt beim ersten Öffnen die Lesezeichen automatisch an. Die Probe
klickt in die erste echte Mausregion. Vorher ist A.I.M. unbesucht.
Nach dem Laden müssen Modus 11, die geschlossene Liste und der
Besuchsstatus stimmen. Der Vergleich prüft den SHA-256 des sichtbaren
Logos bei (580, 169) über 203 × 51 RGB-Pixel.

Zwei C++/Rust-Paare mit Ton und Weltuhr dauerten 33,9 und 33,8 s.
Alle vier Ausschnitte ergaben
`f875401ba2eaf3f2c47c8d0f05e6b0da646b44416ac7f4d0a8b8ea3252250392`.
Pro Rust-Start gab es einen echten Besuch sowie je 1.342 bzw. 1.326
Aufrufe für die Unterseite, Lesezeichenanzeige, Hinweiszeit und
Ladeanzeige. Die Bildrate bestimmt diese Zahlen. Weitere Seiten und
Wiederholungsbesuche deckt der [native Vergleich](../ja2-laptop-ffi/README.md#browsersteuerung) ab.

## Titelleiste und Leuchten

Auf Baum `150e2f96` erreichte `--ledger --world-clock --sound` beim
Rust-Start 45 Titelschritte, 1.324 Entscheidungen zur Laufwerksanzeige
und 47 zum Verlassen des Laptops. Alle Rückgaben entsprachen den aus
den Eingaben berechneten Werten. Beim Minimieren und beim Öffnen liefen
die echten Zeichner. Die Probe vergleicht die stabilen Bildausschnitte
der Laptopseiten. Zwischenbilder und Zufallsfolgen prüft sie nicht.
Das Paar dauerte 46,7 s einschließlich Buildprüfung.

## Sortierung

Seit Baum `3f391350` setzt ausschließlich `--ledger` im temporären
Spielprofil `MERCS_RANDOM_START_SALARY = FALSE` in einer eigenen
`Ja2_Options.Override`. Das englische 1.13-Profil variiert sonst die
Startgehälter. Die erste Gegenüberstellung mit Zufallsgehältern ergab
verschiedene Preisfolgen bei jeweils lokal korrekter Sortierung.
Die Probe prüft die geladene Option, vergleicht die Schlüssel vor dem
Sortieren und verlangt zwei unterschiedliche Ergebnisse.

Von der A.I.M.-Startseite führt `m` zur Auswahl. Die Probe klickt in die
echten Mausregionen für Preis und aufsteigende Reihenfolge. Erst beim
Verlassen mit `q` wird sortiert. Der zweite Durchgang wählt den Namen
und die absteigende Reihenfolge. Je Durchgang prüft der Beobachter alle
255 Listenplätze mit einer unabhängigen stabilen Sortierung. Über die
beiden Programme hinweg vergleicht er Anzahl und 64-Bit-Prüfwerte von
Eingabe und Ergebnis. Die Spielprobe protokolliert keine Namen oder Preise.

Der Lauf mit Ton und Weltuhr dauerte 36,7 s. Beide Programme sortierten
71 Einträge. Im Rust-Programm liefen zwei Initialisierungen, acht
Auswahlereignisse und zwei Sortierungen ohne abweichende Rückgaben.
Die Standardkampagnen mit Spielständen behalten die ursprünglichen
Einstellungen und erreichten nur die Initialisierung.

## Porträtseiten

Auf Baum `e735adab` verglich `--ledger --world-clock --sound --repeat 2`
zwei C++/Rust-Paare in 73,8 s. Im ersten Versuch mit zufälliger
Startverfügbarkeit wich in einem der Paare das erste Porträt ab.
JA2 schattiert das Bild bei Abwesenheit und zeichnet einen Hinweis.
Die private Testkonfiguration setzt deshalb zusätzlich zu den festen
Gehältern `MERCS_CAN_BE_ON_ASSIGNMENT = 1`. Der Beobachter verlangt
beide geladenen Werte. Die regulären Spielstandtests bleiben unverändert.

Der Weg führt mit zweimal `m` zur Porträtübersicht. Die Schaltfläche
öffnet Seite zwei, `a` und `d` blättern zurück und wieder vorwärts.
Das erste Porträt jeder Seite lieferte in allen vier Läufen denselben
seitenbezogenen SHA-256 über 52 × 48 RGB-Pixel. Ein Klick öffnet
das Dossier mit dem nullbasierten Index 40. Dreimal `q` führt über
Porträts und Sortierung zur A.I.M.-Startseite zurück. Jeder Rust-Lauf
erreichte elf Tastenentscheidungen, elf Beschriftungen, einen
Schaltflächenwechsel und zwei Mausentscheidungen. Die dritte Seite
ist in der nativen Matrix abgedeckt.

## Dossierwechsel

Auf Baum `b30c271e` wechselte `--ledger --world-clock --sound` über
die beiden Schaltflächen von Index 40 zu 41 und zurück. Die Tasten
`d` und `a` wiederholten die Folge. Bei allen fünf Haltepunkten
mussten zusätzlich die Profilnummer und der Biografieeintrag zur
sortierten Liste passen. Mit `q` ging es wieder zu den Porträts.

Das Paar dauerte 59,4 s einschließlich Buildprüfung. Im Rust-Programm
liefen vier Positionswechsel, 80 Farbauswahlen und eine Rückkehr aus
dem Dossier. Der Dialogaufbau, Modifier und Tastenwiederholungen sind
in diesem Lauf nicht enthalten.

## Kontaktfenster

Auf Baum `4060fac1` öffnete `--ledger --world-clock --sound` mit
`e` das Kontaktfenster an Position 40 und schloss es mit `q`.
Beide Varianten erreichten den Verbindungsmodus 3 und anschließend
wieder Modus 0 beim selben Mitglied. Die Spielprobe wartete jeweils
auch auf die Verarbeitung des Moduswechsels.

Das Paar dauerte 51,6 s einschließlich Buildprüfung. Rust verarbeitete
33 Titelschritte, 146 Bildaufrufe und 461 Aufrufe der Sprachsteuerung.
Die Anzahl der Zeitabfragen hängt von der Bildfolge ab. Eine
abgespielte Dialogzeile ist damit nicht nachgewiesen.

## Bildstörungen

Die Spielprobe auf Baum `348da6fe` wartete im Kontaktfenster auch
auf das Ende des anfänglichen Rauschens. `--ledger --world-clock --sound`
dauerte einschließlich Buildprüfung 51,7 s. Das Rust-Programm erreichte
eine Zeitprüfung, eine Zufallsentscheidung und 28 Bildaufrufe ohne
gemeldete Abweichung. Pro Aufruf wurden die Ergebnisse anhand der
tatsächlichen Eingaben geprüft. Je nach Zufallswert kann die Bildfolge
ausbleiben. Die Probe fordert die Zeitprüfung und die Zufallsentscheidung.
Die gezeichneten Pixel der Störung wurden nicht verglichen.

## Verfügbarkeit und Wartezeiten

Auf Baum `8c835474` dauerte `--ledger --world-clock --sound` einschließlich
Buildprüfung 52,2 s. Die Spielprobe erreichte den Erstkontakt an Position
40 und kehrte zum selben Mitglied zurück. 476 Verfügbarkeitsprüfungen
und 132 Aufrufe der Wartezeitsteuerung im Rust-Programm stimmten mit
der Kontrollrechnung überein. Das frühe Schließen löste weder eine
Verärgerung noch einen Rücksetztermin aus.

## Vertragsentscheidung

Auf Baum `c282cd12` öffnete `--ledger --world-clock --sound` beim
Mitglied an Position 40 die Vertragsauswahl über den ersten Kontaktknopf.
Beide Programme erreichten die Modi 3, 4 und 0 in dieser Reihenfolge.
Beim Erreichen von Modus 4 waren alle drei Schaltflächen für die Laufzeit
vorhanden. Die Mitglieds- und Biografiezuordnung blieb erhalten.

Das Paar dauerte einschließlich Buildprüfung 53,0 s. Rust durchlief
elf Schritte der Entscheidung ohne Abweichung zur Kontrollrechnung.
Die Probe schließt das Fenster vor der Bestätigung. Sie belegt weder
eine Einstellung noch eine Abbuchung.

## Vertragskosten und Auswahl

Auf Baum `23fd8c09` benötigte `--ledger --world-clock --sound` mit
Buildprüfung 51,4 s. Beide Programme zeigten zuerst die Wochenlaufzeit.
Die Probe wählte per Schaltfläche einen Tag, zwei Wochen und wieder
eine Woche. An allen vier Haltepunkten stimmte der gespeicherte Betrag
mit der Kontrollrechnung aus dem aktuellen Profil überein. Das Rust-Spiel
erreichte acht Preis- und acht Leuchtenberechnungen sowie sechs
Tastenereignisse. Die Probe belegt die Beträge und die Auswahl.
Der Text selbst, Netzwerkspiel und Änderung der Zusatzoption bleiben
außerhalb dieses Spielvergleichs.

## Einstellung

`python3 -B rust/playtest.py gesamt --hire --world-clock --sound` schließt
in einer frischen privaten Kampagne den zuvor geprüften Wochenvertrag ab.
`--hire` schließt `--ledger` ein. Ohne `--hire` bleibt die
Vertragsauswahl unverbindlich.

Auf Baum `efdc071c` bestätigten beide Spiele ein aktives Teammitglied
mit Vertragsdauer sieben Tage, Vertragsart eine Woche, Status in Anreise
und positivem Ankunftstermin. Die Differenz des Kontostands entsprach
dem zuvor geprüften Preis. Der Test bestätigte den Zahlungsdialog und
die Ankunftsmeldung, kehrte zur Karte zurück und prüfte die Weltuhr.
Rust berechnete einmal die Vertragsdaten, einmal das Zeitfenster,
einmal den Rückgabestatus und zweimal die Buchungsdaten. Die zwei
Berechnungen prüfen den Zustand vor und nach der ersten Buchung.
Die Anzahl der Buchungen hängt von der Kaution ab.

Das Paar dauerte 55,9 s einschließlich Buildprüfung. Eine tatsächliche
Ankunft oder das erneute Laden dieses Vertrags war nicht Teil des Laufs.

## Buchdateien

`--hire` vergleicht zusätzlich die privaten Dateien `finances.dat` und
`History.dat` vor und nach dem Klick auf die Zahlungsfreigabe. Geprüft
werden die bisherigen Zeilen, die neuen Einträge mit Profil und
Weltminute, jeder Zwischensaldo und der Vier-Byte-Kopf. Für die Dateien
enthält der Bericht nur Prüfsummen und die Anzahl neuer Finanzzeilen.

Auf Baum `d7657f05` dauerte `--hire --world-clock --sound` 46,1 s.
Bei beiden Spielen wurden von 35.000 erst 18.500 Honorar und dann
2.200 Kaution abgezogen. Der neue Saldo war 14.300. Das Logbuch
erhielt eine Zeile zur Einstellung. Alle vier Dateiprüfsummen stimmten
überein. Rust berechnete einschließlich der Eröffnung drei Buchungen,
kodierte den Kopf sechsmal und dekodierte ihn dreimal. Die Gegenproben
ändern jedes Byte der beiden Ausgabedateien einzeln und prüfen auch
Verträge ohne Kaution sowie mit Kaution null.

## Gespeicherter Vertrag

`python3 -B rust/playtest.py gesamt --hire --save --sound` kombiniert die
Einstellung mit drei Schnellspielständen je Variante und beidseitigem
Kaltladen der zweiten Generation. Der Test durchläuft den Vertragsschluss,
kontrolliert den Zustand vor jedem Speichern und nach jedem Ladeübergang
und vergleicht ihn mit dem jeweils anderen Backend. Die Kartenfilter
wechseln vor dem Laden. Beide Kaltladungen beginnen in frischen Profilen.

Auf Baum `18b4f67b` stimmten Teamplatz, Profil, Vertragsart, sieben Tage
Laufzeit, Status in Anreise, Kontostand und beide Buchdateien überein.
P710 speichert am Teammitglied Minute 1.890, setzt für die erste Ankunft
aber ein einmaliges Ereignis für Minute 1.860. Das Ereignis für denselben
Teamplatz war nach dem Laden weiterhin vorhanden. Das Vertragsende lag
bei Minute 11.940. Der Vorgang dauerte insgesamt 76,0 s einschließlich
Spielprüfung und privaten Links. Der Test endet vor der tatsächlichen
Ankunft.

Dieser Ablauf enthielt leere Kartenmeldungen. Beim Laden prüft der
Beobachter die 256 Längenfelder direkt im Eingabepuffer. Rust prüfte
jeweils alle 256 Längen und dekodierte keine Nutzdaten. Der getrennte
Postfachlauf verlangt weiterhin belegte Meldungen und deren Dekodierung.

## Ereignisfolge

Mit `--hire --world-clock --sound` auf Baum `8592b415` stimmten der
Vertrag, die Buchdateien und der erste Zeitschritt von 90.000 auf
90.001 Sekunden überein. Das Debug-Paar brauchte 55,0 s. In der
Rust-Variante erreichten zwölf fällige Einträge die Entscheidung
über den nächsten Schritt. Ein Aufruf bestimmte den Zeitrest am Ende.
Für die Löschregeln gab es im gesamten Lauf 5.235 Aufrufe einschließlich
der Prüfung nicht passender Einträge. Alle Ergebnisse entsprachen
den Regeln der C++-Referenz. Zeitgleiche Ziele und unterbrochene
Schritte wurden separat im nativen Test geprüft.

## Tageswechsel

`python3 -B rust/playtest.py gesamt --midnight --sound` setzt im privaten
Profil ausschließlich `GAME_STARTING_TIME = 86399`. Die Einstellung
erreicht die echte Weltuhr. Das Spiel addiert beim Start einen Tag.
Die Probe verwendet denselben Takt wie `--world-clock` und verlangt
den Wechsel von 172.799 auf 172.800 Sekunden. Der Beobachter prüft Tag,
Stunde, Tagesminute und die anschließende Pause.

Auf Baum `de4a80b6` brauchte dieses Debug-Paar 36,9 s. Beim normalen
Start mit `--world-clock --sound` waren es 28,3 s und der Wechsel von
90.000 auf 90.001 Sekunden. Beide Rust-Läufe erreichten je zweimal
Vorbereitung und Abschluss der Uhrfortschreibung. Über Mitternacht
waren 753 Ereignisschritte fällig, beim normalen Start zwölf.
Die Zeiten schließen die Prüfprogramme ein und eignen sich nicht
als Leistungsvergleich.

## Profilwahl im Spiel

Bei der Tageswechselprobe auf `9be1b805` erreichte der echte Spielstart
alle neun INI-Funktionen. Rust entschied 66-mal über den nächsten
Leseschritt und berechnete 26 Override-Pfade. Die Einstellung
`GAME_STARTING_TIME = 86399` führte bei beiden Varianten zur
erwarteten Startzeit. Der Zeitschritt und die Pause über Mitternacht
stimmten überein. Das Debug-Paar brauchte 37,1 s.

## Zahlenlisten im Spiel

Bei der Tageswechselprobe auf `d7c4b531` erreichte der Spielstart 46-mal
die Listentrennung und ebenso oft die Umwandlung. Der [Beobachter](ini_numbers.h)
berechnet jeden Rückgabepuffer einschließlich der unbenutzten Wörter mit
`std::stoi` oder `std::stof` nach. Die Bitmuster, Anzahl, Fehlerangabe
und `errno` stimmten bei allen 46 Aufrufen überein. Das Debug-Paar mit
privater Startzeit und Tonausgabe dauerte 36,8 s.

## Alternative Anreise

```sh
python3 -B rust/playtest.py gesamt --arrival-delay --sound
```

Der Schalter aktiviert die Anwerbung samt Spielstandaustausch. Nur im
privaten Profil ergänzt er `FIRST_ARRIVAL_DELAY = 25259` unter
`[Strategic Gamestart Settings]`. Die 59 zusätzlichen Sekunden prüfen
das Abrunden auf volle Minuten. Auf Baum `611e765a` stand das Ereignis
in Minute 1.920. Mit `--hire --save --sound` und dem Standardwert 21.600
war es Minute 1.860. Am Teammitglied blieb der erste Vorschlag von
Minute 1.890 stehen. In beiden Fällen galten die Freigabe ab Minute 1.500,
das Ende in Minute 11.940 und ein Kontostand von 14.300.

Jede Variante prüfte diese Werte nach der Buchung, beim Speichern und
Laden sowie beim Kaltladen des fremden Spielstands. Die vier neuen
Rust-Funktionen liefen je einmal pro frischer Kampagne. Die beiden
Debug-Vergleiche dauerten 87,4 s mit Änderung und 76,7 s ohne Änderung.

## Ereignisse im Spielstand

Auf Baum `7d4d04d0` prüfte `--arrival-delay --sound` pro Schreibvorgang
die Zahl der Rust-Aufrufe gegen die lebende Ereignisliste. Beim Laden
zählten die gespeicherte Länge und der tatsächliche Puffervorschub.
Für jeden Aufruf verglich der Beobachter die 15 Nutzbytes mit der
Linux-x86-64-Darstellung der sechs Felder. Im Rust-Spiel stimmten
399 kodierte und 399 dekodierte Einträge. Beim Kaltladen aus C++
stimmten 133 weitere Einträge. Die Ankunft in Minute 1.920 blieb
demselben Teamplatz zugeordnet. Das Debug-Paar mit beiden Kaltstarts
dauerte 86,4 s. Die Prüfung umfasst keine Adressdaten im Protokoll.

## Pausentaste

```sh
python3 -B rust/playtest.py gesamt --player-pause --midnight --sound
```

Der Schalter `--player-pause` erweitert den Weltuhrtest. Auf Baum
`26fd5f19` gingen unter Xvfb zwei echte Pausentasten an die strategische
Karte. Nach der ersten Eingabe waren das Pausenfenster angelegt und
die Bildlaufsteuerung gesperrt. Die Spieluhr stand, während die von der
Pause unabhängige Uhr um mindestens 150 ms weiterlief. Die zweite Eingabe
entfernte die Maske und gab Uhr und Bildlauf frei. Bei beiden Versionen
stand die Weltzeit während der Probe auf Sekunde 172.800.

Die Rust-Variante erreichte zweimal die Tastenentscheidung, zweimal
die Uhrgeometrie und 2.877-mal die Maskenentscheidung. Die Anzahl der
Schleifendurchläufe kann variieren. Die Anzeige des eigentlichen
Pausenfensters kam in diesem Kartenpfad nicht zum Einsatz. Das Paar
dauerte 37,8 s.

## Erster Sektor

```sh
python3 -B rust/playtest.py gesamt --first-sector --sound
```

Der Test schließt in einer frischen Kampagne einen Wochenvertrag ab.
Die Leertaste startet auf der strategischen Karte die Zeitbeschleunigung.
P710 lädt dabei den ersten Sektor und zieht die Weltzeit um die Anreisedauer vor.
Auf Baum `9903bf1b` wechselten C++ und Rust von Sekunde 90.000 auf
111.600. Die beobachtete Stufe zwei entspricht 300 Spielsekunden pro
Echtzeitsekunde. Die gebuchte Person war in A9 auf Ebene null aktiv.
Ihre Vertragsdaten zeigten Minute 1.860 als letzte Aktualisierung und
11.940 als Ende. Nach der Rückkehr aus dem taktischen Bildschirmhandler
bestätigte ein erfolgreicher `Present565` die Ausgabe im Spielbildschirm.

Rust verarbeitete eine Kartenanforderung, fünf Entscheidungen zur
Zeitbeschleunigung und je zwei Abfragen von Vertragstag und Frist.
Die 680 Dekodierungen fester Namen vor dem Kartenbefehl und die zehn
weiteren beim Sektoreinstieg wurden getrennt gezählt. Beide Programme
beendeten sich erfolgreich. Das Debug-Paar dauerte 47,0 s. Der Befund
belegt den Übergang in den Sektor. Der folgende Test ergänzt den
Spielstand. Die Pixelgleichheit des ersten Sektorbildes bleibt offen.

## Spielstand in A9

```sh
python3 -B rust/playtest.py gesamt --sector-save --sound
python3 -B rust/playtest.py gesamt --sector-save --time-button --sound
python3 -B rust/playtest.py gesamt --sector-cross --sound
```

Der Test beginnt mit der Anwerbung und erreicht den Startsektor über
die Leertaste oder die Zeitanzeige. Nach dem Einblenden erscheint
der angeworbene Söldner im ersten Trupp. Der Test überspringt die
laufende Ankunftssequenz mit Escape und wartet auf die Freigabe der
Steuerung. Dann speichert er mit Alt+S und lädt mit Alt+L im privaten
Profil. Der Ladeabschluss auf dem taktischen Bildschirm hat einen
eigenen Ablauf. Die Prüfung wartet auf den Lade-Fade und den dritten
erfolgreich dargestellten Spielframe danach.

Auf Baum `1b200f2d` war vor dem Einlesen die Trupptabelle leer. Der
Beobachter verglich die 400 gespeicherten Kennungen und 40
Bewegungsgruppen mit der Truppbelegung vor dem Speichern. Von den
4.840 gelesenen Bytes waren 840 definiert und wurden geprüft. Die
zehn Füllbytes pro Eintrag bleiben außen vor. Direkt nach dem Laden
und nach dem Einblenden passten aktive Figur, Profil, Trupp und Platz
wieder zum Ausgangszustand. Der Spielstand blieb beim Lesen unverändert.

Der Rust-Lauf schrieb und las je 40 Truppzeilen und 82 Gruppenfelder.
Vor dem Laden gab es 690 Dekodierungen fester Namen und danach insgesamt
700. Beide Programme luden jeweils ihren eigenen Spielstand in Slot 0.
Mit `--sector-cross` lädt zusätzlich jede Variante im Hauptmenü den
A9-Spielstand der anderen Variante aus einem frischen Profil.
Der Export enthält als getrennte Testreferenz die 400 Platzkennungen,
die 40 Gruppenkennungen und ein Byte für das angeworbene Profil.
Der Beobachter liest diese Referenz ausschließlich zur Prüfung.
Die Profilnummer muss mit dem Buchungsereignis übereinstimmen.
Der Listenindex in A.I.M. ist dafür ungeeignet.

Auf Baum `c566ef62` waren die 841 Referenzbytes zwischen C++ und
Rust identisch. SHA-256
`b579a5144c8c939b68828bd7fb17ab8f5f79ed5ad185c88aed5551243010dd34`.
Beide Varianten luden den fremden Stand mit unveränderten Dateibytes.
Rust las dabei 40 Truppzeilen und 82 Gruppenfelder. Die Tabelle war
zuvor leer und stimmte nach dem Laden und im dritten dargestellten
Sektorbild nach dem Lade-Fade mit der Referenz überein. Das belegt
den Austausch im Startsektor mit einer angeworbenen Figur.

## Kartenfilter

`--save` prüft nach dem dritten Schnellladen zusätzlich die Miliz mit
`z`, die Gegenstände mit zweimal `i` und die Ortsnamen mit `w`. Der
Beobachter prüft alle fünf Felder nach jedem Tastendruck. Beim Einschalten
der Gegenstände verschwanden Ortsnamen und Miliz. Die letzte Taste stellte
die dritte geladene Kombination wieder her. Diese zusätzlichen Zustände
wurden nicht gespeichert.

Auf Baum `bb267933` liefen mit
`gesamt --sound --mail-help --rust-calls` in der frischen Rust-Kampagne
zwölf Aufrufe von `ja2_map_filters` und einer von `ja2_map_items`.
Die Antworten stimmten mit den Eingaben und den erwarteten Konflikten
überein. Abbruch einer laufenden Routenplanung und die Abfragen einzelner
Sektoren sind im [nativen Vergleich](../ja2-map-ffi/README.md#kartenfilter)
mit kontrollierten Rückgaben geprüft.

## Farbansichten

Nach den Filterwechseln ruft der Spieltest über dreimal `a` nacheinander
die beiden Luftraumansichten und die normale Karte auf. Je zweimal `d`,
`r` und `q` schalten Krankheit, Wetter und Information ein und wieder
aus. Die Ortsnamen blieben aus, bis `w` sie wieder einschaltete.

Auf `d13520c4` ergab
`gesamt --sound --mail-help --rust-calls` in der frischen Rust-Kampagne
24 Aufrufe von `ja2_map_display`, drei von `ja2_map_air_action`,
13 von `ja2_map_filters` und vier von `ja2_map_items`.
Belegt sind der Wechsel im Kartenbild und die Zustandsfelder.
Die [native Matrix](../ja2-map-ffi/README.md#farbansichten)
prüft zusätzlich die Meldungsfolge. Netzwerkspiel und ein Pixelvergleich
dieser Ansichten bleiben offen.

## Sektoren

Nach den Farbansichten bewegt der Test bei 1280 × 720 die Maus erst
nach (675, 272) und dann nach (1105, 447). Der Kartenbildschirm meldete
auf Baum `7f736826` in beiden Varianten die markierten Sektoren
G3 und L13. Der Beobachter prüft die Mausposition und beide
`gsHighlightSector`-Felder nach der Verarbeitung im Spiel.

In der frischen Rust-Kampagne mit `gesamt --sound --mail-help --rust-calls`
liefen 34 Layoutberechnungen, 15 Platzierungen der Schaltflächen,
835 Sektorabfragen und 11.070 Umrechnungen in Bildschirmpositionen.
Die Häufigkeit hängt vom Bildablauf ab.
Seit dem Vergleich der Teamliste erfasst die Probe die Markierung erst
nach drei aufeinanderfolgenden Kartenbildern mit derselben Markierung
unter der neuen Mausposition. Im ersten Bild kann noch der zuvor
markierte Sektor stehen. Die Prüfung umfasst die
Zustandsfelder. Die weiteren Auflösungen und die Hintergrundrechtecke
prüft die [native Matrix](../ja2-map-ffi/README.md#kartengeometrie).

## Sortierbefehle

Nach den Mausbewegungen schaltet der Spieltest zweimal mit F2 die
Aufgabensortierung und wechselt mit F3 bis F6 zum Schlafstatus,
Ort, Ziel und Vertragsende. Alt+F1 wählt die ID, F1 den Namen.
Beide Kampagnen auf `ae913af6` bestätigten Kriterium und
Richtung im Kartenbild. Die Rust-Variante erreichte `ja2_map_sort_mode`
achtmal. Die Startliste ist leer. Die [native Matrix](../ja2-map-ffi/README.md#teamliste)
vergleicht besetzte Listen und die tatsächliche Reihenfolge.

## Zwei Verträge

`python3 -B rust/playtest.py gesamt --team --sound` öffnet zwei Dossiers
in der privaten englischen Kampagne. Die Person an Listenposition 40
erhält den bisherigen Wochenvertrag. Für Position 41 wählt die Probe
einen Tag. Beide Bestätigungen, die Kontostände und die Änderungen
der beiden Buchdateien werden geprüft. Die Ankunftsmeldung wird beim
ersten Vertrag bestätigt. Beim zweiten ist die Anzeige bereits vermerkt.

In der Karte prüft die Probe bei zehn Sortierbefehlen jeweils Kriterium,
Richtung, Profilreihenfolge und die Zuordnung zu den beiden Team-IDs.
Dreimal F6 setzt zuerst den kürzeren, dann den längeren und wieder den
kürzeren Vertrag an die erste Stelle. Alt+F1 sortiert nach ID.
Der Test bleibt getrennt vom Spielstandvergleich.

Auf Baum `ae913af6` dauerte das Paar 48,9 s. Beide Varianten
verbuchten 20.700 und 11.102 von anfänglich 35.000. Die Endsumme betrug
3.198. Die zehn Befehle führten in der Rust-Kampagne zusammen mit dem
Listenaufbau zu elf Paarvergleichen, neun Vertragswerten und drei
Ortswerten. Die Reihenfolgen stimmten in allen Schritten überein.
Beide Personen waren unterwegs. Verschiedene Ziele und Schlafzustände
prüft die [native Matrix](../ja2-map-ffi/README.md#teamliste).
Die separate Einzelanwerbung mit `--hire --save --sound` bestand in
81,0 s einschließlich dreier Speicherzyklen je Variante und Kaltladen
in beiden Richtungen.

## Tastennavigation

`python3 rust/playtest.py gesamt --team --sound` prüft nach den zehn
Sortierbefehlen die aktive Zeile, das Profil und beide Markierungen.
Bei Bedarf bringt Bild auf die Auswahl zuerst an den Anfang. Dann folgen
Bild ab, Bild auf, rechts, links, links und rechts. Die letzten beiden
Schritte wechseln über den Listenrand. Auf `191e9580` ergab sich mit
beiden Varianten die Folge 0, 1, 0, 1, 0, 1, 0. Das Rust-Spiel erreichte
sechs Suchfolgen, 62 Auswahloperationen und 743 Zählungen. Beide
Spielstarts mit je zwei Verträgen dauerten zusammen 59,9 s.

## Gruppenwahl

Auf `8cc69f6d` verwendete `--team --sound` nach der Tastennavigation
die echten Mausregionen der zweiten Zeile. Zweimal Strg und einmal
Umschalt auf dem Namen, zwei Rechtsklicks mit Strg und Umschalt auf der
Aufgabe und ein abschließender Strg-Klick auf dem Namen ergaben in
beiden Spielen dieselben Markierungen. Die Folge in Zeilenreihenfolge
war 11, 10, 11, 00, 11, 10. Das Rust-Spiel erreichte einmal die
Zeilenzahl, 27 Scrollentscheidungen, sechs Tastenentscheidungen und
zwei Gruppenvergleiche. Beide Kampagnen dauerten zusammen 53,1 s.
Fahrzeug- und Trainingsgruppen deckt die native Matrix ab.

## Auswahlpfeile

`--team --sound` prüft ab dem letzten Sortierbefehl Aufrufe des echten
Zeichners. Die erste Position gehört zur aktiven Zeile. Danach folgen
die markierten Zeilen von oben nach unten. Der Prüfer vergleicht Anzahl,
Positionen anhand der Mausregionen, Zielpuffer und erfolgreiche Rückgabe.
Beide Spiele belegten auf `285f2cec` vier Zustände ohne Abweichung.
Aktiv war jeweils eine der beiden einzeln markierten Zeilen oder die
erste Zeile mit beiden bzw. keiner Markierung.

Im Rust-Spiel gab es 461 Hervorhebungsabfragen, zwei Höhenberechnungen,
52 Berechnungen des Listenanfangs, 104 Zeilenentscheidungen und 112
Pfeilpositionen. Die beiden Kampagnen dauerten zusammen 61,9 s.
Der Nachweis gilt für die Zeichenaufrufe und ihre Ergebnisse. Die
Bildpunkte der Pfeile und Netzwerkspiele wurden hier nicht verglichen.

## Meldungsring

`python3 rust/playtest.py gesamt --messages --sound` öffnet im englischen
Testprofil den Laptop und die Karte. Nach dem Kartenabschnitt erzeugt der
Prüfer über `MapScreenMessage` eine [Meldung mit Umbruch](#zeilenlisten)
und 260 synthetische Einzelzeilen. Der Ring fasst 255,
auf der Karte sind neun sichtbar. Vier echte Mausklicks auf die Pfeile
und drei auf den Schieberegler steuern die Anzeige. Nach jedem Wechsel
prüft der Test die aktive Meldung im Ring, die Freigabe beider Tasten
und der Mausregion sowie die Position des erfolgreich gezeichneten Schiebers.

Auf `0a37ba9d` begannen beide Ringe bei Platz 7. Die relativen Indizes
waren 246, 245, 236, 237, 246, 0, 123 und 246. In beiden Kampagnen
stimmten alle 21 Ereignisse überein. Im Rust-Spiel gab es 1.454
Leistenberechnungen, acht Tastenereignisse und drei Mausziele.
Der Vergleich dauerte 51,5 s. Andere Sprachprofile und lange
Tastendrücke im Spiel bleiben offen.

## Zeittext

`python3 rust/playtest.py gesamt --time-button --sound` betritt nach
der Anwerbung den ersten Sektor per Klick auf die Mitte der Zeitanzeige.
Auf `3f646811` erreichte der Klick bei 1146,704 in beiden Spielen
die Stufe 2 mit 300 Spielsekunden pro Sekunde. Nach dem Wechsel von
90.000 auf 111.600 Sekunden bestätigte der Test Sektor A9, Ankunft
und Vertragsende. Die Rust-Variante verarbeitete zwei Mausereignisse,
eine gemeinsame Vorprüfung, 1.148 Tastenfreigaben, 575 Prüfungen der
Mausbereiche und 574 Farbentscheidungen.

Der erste Vergleich sah die Überblendung nur an einem der beiden
Programmenden. Jetzt verlangen beide Eingabewege nach dem ersten
Spielframe eine tatsächliche Überblendung und eine erneute Bestätigung
von A9 im dritten dargestellten Spielframe danach. Der vollständige
Zustandsvergleich bleibt aktiv. Das Mauspaar dauerte 49,6 s und das
Tastaturpaar mit `--first-sector --sound` 49,1 s. Das Anklicken der
beiden Zeitpfeile deckt die native Matrix ab.

## Gruppenkennungen

`python3 -B rust/playtest.py gesamt --hire --save --sound` prüft nach
der Anwerbung bei jeder Vertragskontrolle die strategische Gruppenliste.
Jede Kennung muss zwischen 1 und 255 liegen und eindeutig sein. Alle acht
Maskenwörter müssen genau den gefundenen Gruppen entsprechen. Der Test
vergleicht die Reihenfolge auch nach dem Laden im jeweils anderen Spiel.

Im englischen Durchlauf auf Baum `1ec1b54f` blieben 79 Kennungen in sieben
Zuständen pro Kampagne und beiden Kaltladungen gleich. Rust vergab im
Kampagnenlauf 81 Kennungen und änderte 555 Belegungseinträge, beim
Kaltladen 2 und 160. Alle Rückgaben entsprachen dem unabhängigen
Bitvergleich. Die Kapazitätsabfrage ist hier nur nativ geprüft.

## Gruppenformat

Die englischen Proben `--sound --mail-help` und `--hire --save --sound`
prüfen die 32-Bit-Wörter, die Teamnummer und die Wahl des Folgeblocks
gegen die Werte an der Spielschnittstelle. Auf Baum `17302f3c` waren es
jeweils 240 Ausgaben und 240 eingelesene Felder bei drei Speicher- und
Ladezyklen. Rust bestimmte 237-mal das Format des Gruppenkopfs. Beim
Laden des C++-Spielstands in Rust kamen 80 Felder und 79 Gruppenköpfe
an. Die Versionsgrenze und gefüllte Mitgliederlisten prüft die native
Matrix. In den Spielproben gab es je Gruppe nur die Wegpunktanzahl
und zusätzlich einmal die Gesamtzahl.

## Truppzeilen

Auf Baum `e44ce44c` übernimmt Rust beim englischen Durchlauf mit
`--sound --mail-help` pro Spielstand alle 40 Truppzeilen. Die drei
Speicher- und Ladezyklen ergaben 120 Ausgaben und 120 eingelesene
Zeilen. Weitere 40 Zeilen kamen beim Kaltladen aus C++ hinzu. Der
Beobachter prüft jeden Platz gegen die Kennung und Belegung am Aufruf.
Belegte Spielstandzeilen sind in der nativen Matrix abgedeckt.

Beim separaten Einstieg mit `--first-sector --sound` gab es einen echten
Aufruf der Platzreihenfolge. Nach dem Einblenden von A9 stand die
angeworbene Figur in beiden Spielen als einziges Mitglied auf Platz 0
von Trupp 0. Zeiger, Profil und Zuweisung mussten zusammenpassen.

## Truppabfragen

Beim Einstieg über `--first-sector --sound` auf Baum `1b200f2d` wurden
45 Platzabfragen an Rust weitergegeben. Der Beobachter prüft Zahl,
Kapazität und ersten Treffer mit einem eigenen Durchlauf der zehn Bits.
Alle Rückgaben und der erste Platz in A9 stimmten. Die Abfragen über alle
40 Trupps und der gemeinsame Sektor wurden in diesem Spielweg nicht
aufgerufen und sind über die native Matrix belegt.

## Fahrzeugsitze

Der englische Spieltest auf Baum `54fdc3c3` belegt bei drei
Speicherzyklen drei Rust-Abfragen der Fahrzeugzahl und sechs des
Gruppenformats, beim Kaltladen aus C++ je eine. In A9 löst der
einzelne Speicherzyklus eine Abfrage der Fahrzeugzahl und zwei
des Gruppenformats aus. Die Listen enthalten in diesen Spielständen
keine Fahrzeuge. Sitzfelder und Einträge sind deshalb nur durch die
native Vergleichsmatrix belegt.

## Patrouillenwege

Auf Baum `3df4bf30` durchlaufen alle 30 Plätze die Speicher- und
Ladepfade. In der englischen Kampagne ruft Rust bei drei Speicherzyklen
die Kodierung, die Prüfung der Knotenzahl und das Lesen der Gruppenkennung
je 90-mal auf. Beim Kaltladen aus C++ entfallen die Schreibaufrufe und
es bleiben je 30 Leseaufrufe. Der Speicherzyklus im ersten Sektor A9
zeigt je 30 Schreib- und Leseaufrufe. Alle Wege sind zu diesen Zeitpunkten
leer. Für belegte Wege und die Knotenprüfung gilt die native Matrix.

## Tagespläne

Auf Baum `c566ef62` laufen die Rust-Funktionen für die Anzahl der
Tagespläne beim Speichern und Laden in der englischen Kampagne je
dreimal. In A9 laufen sie je einmal. Das Kaltladen aus C++ löst nur
den Leseaufruf aus. Die fünf Funktionen zu Reihenfolge, Zeit und
Aktionen kommen in diesen Szenen nicht zum Einsatz. Dafür liegt der
Vergleich mit der nativen Referenz vor.

## Sektormarkierungen

Auf Baum `a9da1387` belegen drei Speicherzyklen im englischen Spiel
je drei Schreib- und Leseaufrufe der Anzahl unterirdischer Sektoren.
In der frischen Kampagne kamen 12.189 Indexberechnungen und 12.180
Maskenabfragen oder Änderungen hinzu.

Beim Einstieg in A9 über die Zeitanzeige mit `--sector-cross` gab es
je 2.300 Aufrufe für Index und Masken, 14 Suchaufrufe und einen
Besuchsübergang. Beim Kaltladen aus C++ zählte Rust je 2.325 Index-
und Maskenaufrufe. Alle geprüften Rückgaben entsprachen dem Original.
Der Austausch mit belegtem Trupp bestand auch in Gegenrichtung.
Die Besuche bei fehlenden unterirdischen Einträgen und abgeschnittene
Dateien sind durch die native Matrix geprüft.

## Ansehen und Aktivität

Auf Baum `e8507b7e` ruft der englische Spielweg mit Anwerbung und
Ankunft in A9 die Verlustquote einmal und die gemeinsame Prüfung
der Toleranz zweimal auf. Geduld und Übertrag der neuen Besuche
laufen je einmal. Die vier Rust-Funktionen liefern dieselben Werte
wie die Berechnung des Beobachters. Die fünf übrigen Funktionen sind
in der nativen Matrix geprüft. Der kürzere Weg über das Postfach
erreicht keine der neun Funktionen.

## Fortschrittsmeldungen

Auf Baum `1ebaa771` erreicht die erste Anreise die Fortschrittsprüfung
in Spielminute 1.860. C++ und Rust zeigen den Übergang von null auf
einen inaktiven Tag. Die E-Mail-Markierungen bleiben unverändert, und
der Übertrag der neuen Sektorbesuche stimmt. Der Rust-Lauf zählt je
einen Aufruf der Auswahl, der Beschwerderegel, der Toleranz und des
Übertrags. In diesem Spielzustand ist noch keine Beschwerde fällig.
Die Meldungstexte sind kein Bestandteil der nativen Matrix.

## Postfachseiten

Mit `--mail-help --rust-calls` prüft ein unabhängiges flaches Verzeichnis
die 18 Kennungen jeder von Rust gelieferten Seite. In der ursprünglichen englischen
Kampagne wurden 20 Kennungen eingereiht, siebenmal geleert und elf
Seitenkopien gelesen. Beim Kaltladen kamen fünf Einträge und fünf
Leerungen hinzu. Alle geprüften Rückgaben stimmten. Die fünf
Nachrichten passen auf eine Seite. `ja2_laptop_inbox_step` kam hier
nicht zum Einsatz.

## Betreffsortierung

Seit der Sortiererweiterung drückt `--mail-help` nach dem ersten
Schließen der Nachricht zweimal die sichtbare Spaltenüberschrift.
Der Beobachter prüft die tatsächlichen Betrefftexte lokal mit
`wcscmp`. In beiden Varianten wechselten die Nachrichtenkennungen
von 0, 1, 2, 3, 4 auf 4, 2, 0, 1, 3 und anschließend auf 3, 1, 0, 2, 4.
Die zweite Folge blieb bis zum Laden erhalten. Danach lagen wieder
die fünf gespeicherten Kennungen in der ursprünglichen Reihenfolge vor.

`--rust-calls` bestätigte 20 Tauschentscheidungen und zweimal fünf
Auswahlschritte. Der Lauf enthielt 1.144 Statusprüfungen mit je
fünf Nachrichten. Diese Zahl hängt von der Bildfolge ab. Die beiden
Neuaufbauten nach dem Sortieren führten zu 30 Einträgen, neun
Leerungen, 13 Seitenabfragen und zwei Seitenkorrekturen im
Kampagnenlauf. Ein Wechsel auf eine zweite Postfachseite bleibt offen.

## Nachrichtentext

Mit `--mail-help` beobachtet der Test die Textübergabe an
`IanDisplayWrappedString` beim ersten Öffnen der Nachricht 4.
Der Beobachter zählt die Wide-Werte einschließlich der Abschlussnullen
und bildet eine Prüfsumme über die Folge. Die beiden Läufe ergaben
736 Werte mit derselben Prüfsumme, Position 0 und Höhe 230.

Mit `--rust-calls` kam ein unabhängiger Vergleich sämtlicher 640 Werte
je gelesener Abschnittskopie hinzu. 18 Einfügungen, 112 Lesezugriffe,
sieben Leerungen, 84 Platzprüfungen, zwei Layoutberechnungen und 381
Prüfungen der Schalter waren erfolgreich. Die Aufrufzahlen können je
nach Bildfolge schwanken. Die Seitenwechsel langer Nachrichten sind
im nativen Test abgedeckt.

## Dokumentennavigation

`--ledger` öffnet im Startdokument die zweite Seite und blättert
zurück. Die tatsächlich aktiven Schalter liefern die Klickkoordinaten.
Die Prüfung wartet auf die jeweilige Seitennummer und das Ende der
Wartephase. Der 345 × 164 Pixel große Ausschnitt muss sich auf Seite
zwei ändern und nach dem Zurückblättern wieder mit Seite eins
übereinstimmen. Beide Bildprüfsummen werden mit C++ verglichen.

Der gemeinsame Spielvergleich mit A9 und wechselseitigem Kaltladen
dauerte 74,4 s. Die erste Seite lieferte die Bildprüfsumme
`f3cd772a1902…`, die zweite `0e49ed62940b…`. Eine Zeilenauswahl,
vier Aufrufe für Drücken und Loslassen und zwölf Prüfungen der
Schalter liefen über Rust. Die separate Postfachprobe hat keinen
Dokumentenklick.

## Seitenumbruch

Beim Wechsel zur zweiten Dokumentenseite prüft `--ledger` die
wechselnde Position, laufende Zeile, Breite, Messphase und
Seitennummer gegen einen unabhängigen Beobachter. Die drei
einzelnen Höhenabfragen und der Einstieg für Nachrichtenzeiger
sind nativ geprüft.

Beim Spielvergleich mit A9 und Kaltladen (73,9 s) gab es 24
Regelprüfungen und 15 Messschritte. Die beiden Seitenausschnitte
stimmten wieder mit der Referenz überein.

## Dokumentenspeicher

`--ledger` vergleicht jeden gelesenen Zeichenblock einschließlich
der ungenutzten Wörter mit den zuvor eingereichten Zeilen. Die
Bildprüfung umfasst beide Seiten des ersten Dokuments und die
Rückkehr zur ersten Seite. Beim Lauf mit A9 und gegenseitigem Laden
(73,8 s) bestätigte der Beobachter 539 Übergaben, 70 Leseaufrufe,
sieben Listenanfänge, 69 Zeilenwechsel und 14 Leerungen. Die
Zusatzdateien aus Mods waren in diesem Lauf noch nicht enthalten.

## Zusatzdokument

`--document-mod` schließt `--ledger` ein. Der ursprüngliche Test
erzeugte einen `TableData/Laptop`-Ordner mit `AdditionalFiles.xml`
und einer UTF-8-Textdatei. Inzwischen verwendet er [zwei Quellen](#konkurrierende-dokumentquellen).
Die erste im XML genannte Datei fehlt absichtlich. Der zweite
Eintrag erhält Nummer 101 und erscheint ungelesen in der zweiten
Zeile. Ein dritter Eintrag mit `AtInit=0` bleibt ausgeblendet.

Auf Baum `86f5cbf0` öffneten beide Debug-Spiele die zweite Zeile per
Maus. Der echte Zeichner erhielt die 27 Zeichen der Titelzeile mit
Umlauten und eine vollständige Zeile von 257 Zeichen über zwei
Blöcke. Der Bildausschnitt war beim Vergleich identisch und unterschied
sich von beiden Seiten des ersten Dokuments. Nach dem Wechsel zum
Logbuch und zurück war der Eintrag als gelesen markiert. Der Lauf
mit Ton dauerte 42,9 s. Hier lasen beide Varianten die XML-Struktur
noch in C++. Andere Sprachen und Archivquellen sind offen.

## XML-Auswahl zusätzlicher Dokumente

Auf Baum `ba883f87` erreichte `--document-mod --sector-cross --sound`
fünf vollständige Auswertungen des [Zusatzkatalogs](#zusatzdokument).
Der Beobachter prüfte 220 echte XML-Übergänge und 15 Entscheidungen
über die Gültigkeit. Eintrag 101 erreichte wieder mit 27 und 257
Zeichen den Zeichner. Bildausschnitt und Lesestatus stimmten
überein. Beide Spielvarianten erreichten A9 und luden anschließend
die Spielstände der jeweils anderen Variante. Der Lauf dauerte
75,1 s. Die XML-Fehlerfälle sind nativ abgedeckt.

## Dokumentenliste

`--document-mod` vergleicht den Titelbereich der zweiten Zeile
vor und nach dem Klick. Beide Bilder müssen stabil und sichtbar sein,
ihre Prüfsummen verschieden. Auf Baum `aa102d41` bestätigte der
Beobachter zwölf Suchblöcke, 20 Zeilen und dreimal die vollständigen
28 Mausbereiche. Die Titelbereiche und der Dokumenttext stimmten
zwischen beiden Varianten überein. Mit Ton erreichten beide Varianten
den ersten Sektor und luden jeweils den Spielstand der anderen Variante
(75,3 s).

## Konkurrierende Dokumentquellen

Seit Baum `687cb3c5` legt `--document-mod` zwei getrennte Ordner
im temporären Testbereich an. Nur die zusätzliche schreibgeschützte
Quelle `DocumentSource` liefert `TableData/Laptop/AdditionalFiles.xml`.
Dort und im höher priorisierten Schreibprofil `Player` liegt je
eine andere `JA2Test.txt` am gleichen virtuellen Pfad. Der Titel und
die Zeile mit 257 Zeichen aus `Player` erreichen den Textzeichner.
Der Kontrolltext aus `DocumentSource` würde diese Prüfung verfehlen.
`--check-profile` prüft vorab die Trennung der Wurzeln.

Mit `--sector-cross --sound` bestätigte der Vergleich zehn Übernahmen,
15 Suchergebnisse einschließlich aller Feldenden, vier Aufrufe zur
Startauswahl und acht Leerungen. Beide Varianten erreichten A9 und
luden den jeweils anderen Spielstand (76,5 s). Der normale Start ohne
Zusatzdatei prüfte die leere Ablage. Das Ergebnis gilt für diese
losen Dateien und die gewählte Profilreihenfolge. Konkurrierende
Archive und andere Sprachen sind damit offen.

## Nachricht entfernen

`--mail-delete` schließt `--mail-help` und die Aufrufprüfung ein.
Nach zweimaligem Sortieren nach Betreff öffnet ein Rechtsklick
auf die fünfte Zeile den Löschdialog für Nachricht 4. Der Test bricht
ab und bestätigt erst beim zweiten Aufruf. Beide Varianten müssen
zunächst fünf und anschließend vier gelesene Nachrichten enthalten.
Der zuvor erzeugte private Spielstand stellt alle fünf Einträge
mit der ursprünglich ungelesenen Nachricht 4 wieder her. Nach dem
Laden prüft der Test die Liste erneut und öffnet dieselbe Nachricht.
Die nachfolgenden Spielstandvergleiche und der gegenseitige Import
betreffen wieder fünf Nachrichten.

Auf Baum `ad929bb4` dauerte der Vergleich mit Ton 91,3 s.
Die frische Rust-Kampagne bestätigte fünf neue Nachrichtenköpfe,
325 Suchblöcke und genau eine Entfernung. Die Probe gilt für den
englischen Kampagnenstart und die letzte Zeile der sortierten Liste.

## Postfachaktionen

Auf Baum `6ce38645` erreichte `--mail-delete --sound` in der ersten
Rust-Kampagne vier Sortierentscheidungen, 20 Zeigeraktionen und acht
Tastenentscheidungen. Die Prüfung umfasst die Betreffsortierung,
Abbruch und Bestätigung im Löschdialog sowie das erneute Laden.
Bei dieser Probe blieb der Nachrichtentext auf einer Seite.
Seitenwechsel sind
in der nativen Matrix geprüft.

## Sichtbare Postfachzeilen

`--mail-help` erfasst im englischen Kampagnenstart nach jedem
Sortierklick zweimal denselben stabilen Ausschnitt von 480 × 95
Pixeln ab (444, 214). Für die fünf Zeilen müssen die beiden
Reihenfolgen und die beiden Bilder verschieden sein. Beim Wechsel
zwischen C++ und Rust müssen Reihenfolge und SHA-256 jeweils
übereinstimmen.

Auf Baum `f7b8fb4b` ergab `--mail-delete --sound` die Folgen
`53124` und `42135` mit den Bildhashes `1dd5f3b5…` und `fa6c57ba…`.
Das Rust-Spiel rief die Zeilenberechnung und die Kürzungsprüfung
je 78-mal auf. Die native Matrix prüft die eigentliche Kürzung
mit vorgegebenen Textbreiten.

## Nachrichtenseiten

Auf Baum `42d14829` meldete die erste Rust-Kampagne mit
`--mail-delete --sound` vier Einträge ins Seitenverzeichnis,
187 Abfragen und sieben Freigaben der Textliste. Der Beobachter
führt die Seitengrenzen mit, prüft die Zeilenkennungen gegen die
geladene Liste und vergleicht jede Abfrage. Beim erneuten Öffnen
nach dem Laden müssen Text und Platzierung übereinstimmen.
Die Kapazitätsgrenze prüft die native Matrix.

## Textquellen

Auf Baum `d607ac39` erfasste die frische Rust-Kampagne mit
`--mail-delete --sound` zwei Aufrufe zur Zeilenzahl und 18 zur
Quellenauswahl. Der Beobachter prüft jede Position und den
Auswahlcode. Die Zeichenroutine lieferte denselben Text und
dieselbe Platzierung wie in C++. Die verschiedenen Längenkennungen
und Ersetzungen sind separat in der nativen Matrix geprüft.

## Textumbruch

Im ersten Rust-Spiel auf Baum `1fdd883a` mit `--mail-delete --sound`
wurden 90 Zeichen- und 139 Messaufrufe der gemeinsamen Schnittstelle
bestätigt. Der Lauf mit `--ledger --document-mod --sector-cross --sound`
erreichte im ersten Rust-Start 37 Zeichen- und 60 Messaufrufe. Beide
Vergleiche bestanden einschließlich gegenseitigem Laden. Die Zähler
umfassen jeweils den gesamten Start. Die separate Funktion für
Seitenausgabe wurde in diesen Spielwegen nicht aufgerufen und ist
in der nativen Matrix geprüft.

## Textkürzung

Der Lauf mit `--mail-delete --sound --rust-calls` auf Baum `316da35d`
erreichte 913 Präfixentscheidungen und 40 Bereinigungen ohne ABI-Fehler.
Die Anzahlen gelten für das beobachtete Spiel. Die Betreffsortierung
berechnet bereinigte Texte, vergleicht jedoch die Originale. Die
Sortierfolge allein würde die Bereinigung daher nicht belegen.
Beide Spielvarianten und die wechselseitigen Kaltladungen bestanden.

## Zeilenlisten

`python3 -B rust/playtest.py gesamt --messages --sound --rust-calls`
ergab auf Baum `590897cd` in 46,8 s die gleichen 22 Ereignisse.
Vor dem Füllen des Rings übergibt die Probe jetzt eine zusätzliche
Meldung mit Code 177 an `MapScreenMessage`. Der Schreibindex rückt um
drei Positionen vor. Bei den 260 nummerierten Meldungen danach rückt
er jedes Mal um genau eine Position vor, auch beim Umlauf.
Von 477 erfolgreichen Rust-Aufrufen sind der Umbruch und die 260
fortlaufenden Eingaben am Eintritt einzeln zugeordnet. Die Spielprobe
belegt die Anzahl abgelegter Zeilen. Ihren Text prüft der native Vergleich.

Beim ersten Versuch fehlten die Meldungen, weil die Weitergabe von
`--messages` und der Anwerbeoptionen seit `3ab59e2` vom Dokumenten-Mod
abhing. Die Auswertung wies den Lauf ab. Der Helfer übernimmt diese
Optionen wieder unabhängig voneinander. Eine Gegenprobe kontrolliert
sechs Optionsgruppen mit und ohne Mod. Auch `--sector-cross --sound` bestand
ohne Mod in 74,2 s einschließlich beider Kaltladungen in A9. Dabei wurden
413 Zeilenlisten im ersten Rust-Spiel verarbeitet. Beim Postfachlauf mit
`--mail-delete --sound --rust-calls` waren es 130. Der Einzelzeichenmodus,
chinesische Texte und der Netzwerkchat sind im Spiel weiter offen.

## Meldungswege

`gesamt --messages --rust-calls --sound` setzt im privaten Profil vor
dem Umbruchtest zwei markierte Dialogmeldungen ab. Bei der ersten
erlaubt der Taktikfilter nur Oberflächenmeldungen, bei der zweiten
Dialoge. Beide schieben das Ende des Kartenrings um einen Platz weiter.
Nur die zweite hängt genau eine Zeile an die Taktikliste an. Der Test
prüft dort Text, Priorität, Zeilenbeginn und Farbe 208 und stellt die
vorherige Filterung und Zeitstufe wieder her.

Auf Baum `94f3dbfa` stimmten alle 24 Ereignisse zwischen C++ und Rust
überein. [Der Prüfer](route_calls.h) bestätigte bei 278 Rückgaben
Farbe und Aktionen vor und nach der Formatierung. Beide Markierungen
durchliefen jeweils alle drei Eingänge. Die Meldungen sind synthetisch,
die Filter und Warteschlangen die des Spiels. Der Lauf
`20261215T195818.500566Z` dauerte 50,3 s. Im Postfachlauf mit
wechselseitigem Laden `20261215T200219.379142Z` folgten 24 und drei
erfolgreich geprüfte Meldungsentscheidungen ohne diese Markierungen
(91,4 s). Der Release-Start bis zum Menü `20261215T200409.516520Z`
bestand in 19,5 s. Das lokale Verzeichnis
`.local-build/astra-route-ae8693f/` enthält die Auftragskennungen samt
Berichtshashes in `auftraege.json`. Dort prüft `route-oracle.cpp` den
Beobachter zusätzlich mit 344.064 Fällen und je drei Gegenproben.

## Taktische Meldungen

`gesamt --sector-save --rust-calls --sound` prüft auf dem Weg nach A9
die erste tatsächlich positionierte taktische Meldung. Nach erfolgreicher
Aktualisierung liest der Beobachter die Koordinaten aus dem registrierten
Overlay. Er prüft die Zuordnung zum Kopf der Warteschlange, den Zeilenbeginn
und den Abstand zum unteren Rand. C++ und Rust müssen vor dem Speichern
dieselben Koordinaten liefern.

Auf Baum `76f91f89` lag die erste Zeile bei (2, 505) im 1280 × 720
großen Bild. Im Lauf `20261215T201333.248679Z` (55,9 s) gab es 583
Startpositionen, 42 Altersprüfungen, elf Zählungen der Meldungsanfänge
und sieben Zeilenpositionen ohne abweichende Rückgaben. Der Test prüft
die Position im Overlay. Die Textpixel, eine Dialogpause und der Ablauf
eines Zitats waren kein Bestandteil dieses Spielnachweises.

Der zweite Durchlauf `20261215T201736.764567Z` mit `--sector-cross`
bestätigte die Position und das wechselseitige Laden in 78,7 s.
Alle 400 Truppplätze und 40 Bewegungsgruppen stimmten vor dem Speichern,
im Ladepuffer und im angezeigten Sektor überein. Das Release-Spiel
erreichte im Lauf `20261215T201906.041176Z` das Menü (16,0 s einschließlich
Build). Die Auftragskennungen und Berichte stehen lokal in
`.local-build/astra-scroll-c515cb7/auftraege.json`.

### Meldungston in A9

Auf F10 (`c0d37f7e`) bestanden die Gesamtvergleiche in A9
(`20261216T155455.708711Z`, 87,5 s) und im Postfach
(`20261216T155635.317452Z`, 73,4 s) mit Kaltladen in beide Richtungen.
Bei 1280 × 720 blieb die erste Meldung bei (2, 505). Das Release-Spiel
erreichte im Lauf `20261216T155623.314867Z` in 11,9 s einschließlich
Build das Menü. Die Berichte liegen unter `.local-build/current-dev/reports/`.

Für die [Meldungsregel A](../ja2-save-ffi/README.md#meldungsregel-a)
wechselte zusätzlich allein `P710_RUST_SAVE`. Acht private englische
Debug-Profile nutzten `SCREEN_RESOLUTION = 6` (1280 × 768) unter Xvfb.
Dadurch bleiben auch die kleinen Zeilenzahlen im privaten
`Ja2_Options.Override` wirksam. Die Probe erfasste den tatsächlich
geladenen Wert und drei reguläre Meldungen beim ersten Eintritt in A9.
Der Beobachter leitete die Abfrage des laufenden Tons und die
Wiedergabe an die echten Funktionen weiter. Jede Zahl in der Tabelle
steht für die Anzahl angenommener Starts bei der jeweiligen Meldung.

| Wirksame Zeilen | Erste | Zweite | Dritte mit aktivem Gesichtspanel |
|---:|---:|---:|---:|
| 1 | 1 | 1 | 0 |
| 2 | 0 | 0 | 0 |
| 3 | 1 | 0 | 0 |
| 36 | 1 | 1 | 0 |

Die drei Ereigniszeilen waren je Paar bytegleich. Die erste Meldung
erschien bei (2, 553). Alle acht Spiele speicherten und luden ihren
privaten Schnellspielstand und erreichten A9 nach dem Ladeübergang.
Die Auswertung erkannte 256 Änderungen an Protokollkopien. Eine gültige
Tonkennung belegt die Annahme durch den Spielaufruf. Die SDL-Blöcke
des Dummy-Treibers enthalten den Gesamtmix. Eine Zuordnung einzelner
Samples zum Ausgabesignal und hörbare Geräteausgabe sind offen.
Lokal liegen unter `.local-build/astra-f10-c7cdf9d7/` der Testtreiber
`privat.py`, der Beobachter `spielton.cpp`, die Auswertung
`auswertung.py` und das Ergebnis `f10-spiel.json`.

## Anzeige der Kartenmeldungen

Auf Baum `e77f3359` erfasst `gesamt --messages --rust-calls --sound`
an acht Stationen einen stabilen RGB-Ausschnitt von 40 × 90 Pixeln
ab (20, 617). Die sechs unterschiedlichen Listenanfänge ergeben sechs
verschiedene Bilder. Alle drei Besuche des Listenendes ergeben dasselbe
Bild. Die acht SHA-256-Werte stimmen zwischen C++ und Rust überein.
Der Vergleich gilt für die markierten Meldungen im englischen Profil
bei 1280 × 720, Debug und Xvfb.

Im Lauf `20261215T202836.670918Z` (58,9 s) bestätigte der
[Beobachter](display_calls.h) 741 Aufrufe mit 2.798 gezeichneten Zeilen.
Er prüft die tatsächliche Abfolge einschließlich Zeilenabbruch,
Schriftfarbe, Position und Rückstellung des Bildausschnitts. Unter
`.local-build/astra-display-76f91f89/` prüfen `display-oracle.cpp` und
`display-wrap.cpp` den Beobachter separat anhand von 70 Mutationen,
einer falschen Zeilenzahl und 258 Grenzen bei wanderndem Ende.

Im Postfachlauf mit gegenseitigem Laden `20261215T202942.185297Z`
(72,6 s) zeichnete Rust über die Schriftdienste 1.963 und beim Kaltladen
24 Zeilen. Alle 940 und zwölf Anzeigen folgten dem erwarteten Ablauf.
Das Release-Spiel erreichte im Lauf `20261215T203101.731000Z` das Menü
(15,2 s einschließlich Build). Die Auftragskennungen und Berichte stehen
in `.local-build/astra-display-76f91f89/auftraege.json`.

## Textdarstellung

Auf Baum `13389ef7` prüft der [Beobachter](paint_calls.h) die Folge der
tatsächlich weitergeleiteten Schrift-, Positions- und Rechteckaufrufe.
Er vergleicht bei jeder Zeile die erste Position, die folgenden Abstände
und die Rückgabe mit der zweiten Höhenmessung. Für verschachtelte Aufrufe
bleibt der Zustand pro Aufruf getrennt.

| Debug unter Xvfb mit Ton | Textaufrufe | Zeilenabläufe |
| --- | ---: | ---: |
| Postfach mit Hilfe | 331 | 118 |
| Kaltladen des C++-Spielstands in Rust | 227 | 77 |
| Meldungsleiste | 1.753 | 210 |

Alle Auswertungen stimmten. Der eigenständige Einstieg `ShadowText` wurde
hier nicht aufgerufen. Die [native Matrix](../ja2-laptop-ffi/README.md#textdarstellung)
prüft diesen Einstieg direkt. Der Beobachter prüft die an die Zeichner
übergebenen Werte. Vollständige Pixelvergleiche aller Texte sind offen.

Die lokalen Berichte unter `.local-build/current-dev/reports/` sind
`20261215T194607.361375Z` für das Postfach (75,7 s),
`20261215T195056.046821Z` für die Meldungsleiste (49,1 s) und
`20261215T195030.149703Z` für das unveränderte Release-Spiel bis zum
Hauptmenü (15,7 s). Diese Laufzeiten umfassen den Prüfablauf.

## Spielstandköpfe

Auf Baum `e2e483ab` erreichte die Rust-Kampagne mit Ton und Posthilfe
104 Namensentscheidungen und je drei Prüfungen von Speicherplatz und
Kopf. Das Kaltladen des C++-Spielstands erreichte 46 Namensentscheidungen,
je sechs Platz- und Kopfprüfungen und einen Versionsvergleich.
Der Beobachter prüft die Nummer, die Art des Namens, die Nullterminierung
und die Versionsflags unabhängig von Rust. Alle Ergebnisse stimmten.
[Die Grenzmatrix](../ja2-save-ffi/README.md) ergänzt künstliche Fehler.

Auf Baum `4bb489fd` zeigten die Ladepuffer in der Kampagne 401.030
Bereichsprüfungen, 345 Elementprüfungen und 117.345 Entscheidungen zur
Feldausrichtung. Beim Kaltladen waren es 134.065, 115 und 39.115.
Der Beobachter prüft Größen und Adressabstände numerisch, die benötigte
Gesamtgröße mit 64-Bit-Multiplikation und die nächste Feldposition durch
Aufrunden auf das nächste Vielfache. Alle Rückgaben stimmten.
Adressen und gelesene Spielinhalte werden dabei nicht protokolliert.

Auf Baum `2263ab5e` liefen drei Postfach-Ladevorgänge in der Kampagne
und ein weiterer beim Kaltladen. Der Beobachter verglich die 15 Nutzfelder
jedes der 20 E-Mail-Datensätze mit den eingelesenen Bytes.
Alle Betreffprüfungen und alle vollständigen Dekodierungen stimmten.
Bestelltexte kamen in dieser Szene nicht vor. Sie sind im
[Komponententest](../ja2-save-ffi/README.md#gespeicherte-e-mails) belegt.

Auf Baum `93abc75a` wurden in der Kampagne 768 Plätze der Meldungsliste
geprüft und sechs Metadatenblöcke dekodiert. Beim Kaltladen waren es
256 Plätze und zwei Blöcke. Der Beobachter bestätigte insgesamt sieben
Einfügungen, 1.516 Abfragen der Listenlänge und 29 Positionsentscheidungen.
Das Scrollen an den Grenzen belegt die
[Matrix für Kartenmeldungen](../ja2-save-ffi/README.md#kartenmeldungen).

Auf Baum `dacc774c` zählte der Beobachter im Postfachlauf
`20261215T220408.018488Z` beim Laden der eigenen Rust-Spielstände sechs
Meldungsblöcke und beim Kaltladen des C++-Spielstands zwei weitere.
Im A9-Lauf `20261215T220545.655899Z` waren es jeweils drei.
In allen 14 Blöcken waren der neu angelegte Zeitstempel und alle
13 Füllbytes null. Die fünf Nutzfelder stimmten mit den Eingabebytes
überein. Diese Nullprüfung gilt nur in der frischen Testkampagne.
Die [native Schreibprüfung](../ja2-save-ffi/README.md#gespeicherte-meldungsbytes)
belegt den Erhalt älterer Zeitstempel.

Auf Baum `19f41aed` beobachtet [der Prüfhelfer](message_calls.h)
die Rückgaben des Rust-Schreibers und vergleicht jeden 28-Byte-Block
beim Laden mit der zuletzt geschriebenen Folge. Eine abweichende
Reihenfolge, Anzahl oder Richtung sowie mehr als 256 Einträge lassen
die Probe scheitern. Die Prüfung umfasst alle gespeicherten
Metadatenbytes. Der Text wird getrennt über UTF-16LE geprüft.
Beim Kaltladen aus C++ wird mangels voriger Speicherung im selben
Prozess nur der Eingang mit den dekodierten Feldern verglichen.

Im Postfachlauf `20261215T221300.807482Z` wurden je Speicher- und
Ladepaar zwei Blöcke geprüft, insgesamt sechs. Beim Kaltladen aus C++
waren es zwei. Der A9-Lauf `20261215T221436.065142Z` bestätigte je drei
Blöcke beim Speichern, beim Laden und beim Kaltladen aus C++.
In beiden Szenen waren alle Zeitstempel und Füllbytes der neu
angelegten Meldungen null. In 28 isolierten Gegenproben fiel jede
einzeln geänderte Byteposition beim erneuten Laden auf.

Der Lauf `20261215T221617.433331Z` mit `--hire --save --sound`
bestätigte in 86,2 s die leere Liste. Die drei Speicher- und Ladepaare
sowie das Kaltladen prüften je 256 leere Plätze beim Lesen, ohne
einen Metadatenblock zu kodieren oder zu dekodieren.

## Dateioperationen

Auf Baum `a7679fcb` beobachtete der [Dateitest](file_registry_calls.h)
je Rust-Prozess drei neue Aufzählungen, 247 Fortschaltungen und
247 kopierte Verzeichniseinträge. Der Postfachlauf und beide Kaltstarts
mit einem in C++ erzeugten Spielstand erreichten jeweils 3.348 Versuche
mit Tondateiendungen, 15 Treffer und 1.101 Rückgaben des Ersatzpfads.
Im A9-Spiel waren es 3.357 Versuche, 18 Treffer und 1.101 Ersatzpfade.
Die gezielten [Suchtests](../ja2-file-ffi/README.md#dateisuche) prüfen
zusätzlich die Abbruchpfade.

Postfach und A9 mit Ton bestanden in 79,0 s und 74,7 s. Die Berichte
`20261215T211518.072823Z` und `20261215T211916.990429Z` liegen wie die
anderen Vergleiche unter `.local-build/current-dev/reports/`.
`.local-build/astra-find-b53ea42d/auftraege.json` ordnet die vier
lokalen Aufträge den Berichten und ihren Prüfsummen zu.

Auf Baum `b53ea42d` vergleicht der [Beobachter](file_registry_calls.h)
die Abfrage mit dem offenen Eintrag und den erwarteten Aktionen.
Bei Seek prüft er Abstand und Ursprung. Die Abschlusswerte prüft
er anhand der 64-Bit-Eingaben. In den folgenden Läufen mit Ton
stimmten alle Entscheidungen überein.

| Rust-Spiel | Seek | Position | Größe per Kennung | Größe per Name |
| --- | ---: | ---: | ---: | ---: |
| Postfach | 10.674 | 0 | 2.997 | 3 |
| Postfach aus C++ kalt geladen | 1.725 | 0 | 698 | 3 |
| A9 | 6.747 | 96 | 2.045 | 3 |
| A9 aus C++ kalt geladen | 1.344 | 88 | 664 | 3 |

Zeilenlesen und Dateiende sind in der [Komponentenprüfung](../ja2-file-ffi/README.md#dateiabfragen)
belegt. Die Debug-Läufe unter Xvfb dauerten 82,3 s für das Postfach
(`20261215T210146.040915Z`) und 74,7 s für A9 (`20261215T210454.013564Z`).
Das Kaltladen gelang in beiden Richtungen. Der erste A9-Versuch
`20261215T210326.461742Z` scheiterte nach der Preissortierung im Rust-Spiel.
Auf `roster_digest` folgte innerhalb von 30 s kein `choose_name`.
Der erneute Lauf verwendete dieselben Befehle und identische Engine-
und Rust-Prüfsummen. Die Ursache des Zeitablaufs ist offen. Der lokale
Index `.local-build/astra-query-39d1369e/auftraege.json` enthält auch den Fehlversuch.

Auf Baum `39d1369e` führt der [C++-Beobachter](file_registry_calls.h)
den Zähler ab eins unabhängig nach. Er vergleicht den Öffnungsmodus,
die Kennung, den Zähler nach dem Eintragen und die offenen Kontexte.
Die [Vergabe nach Rückkehr des Dateidienstes](../ja2-file-ffi/README.md#dateien-öffnen)
erreichte im englischen Debug-Spiel mit Ton folgende Zahlen.

| Ablauf | Rust-Kampagne | C++-Spielstand in Rust | Bericht |
| --- | ---: | ---: | --- |
| Postfach | 3.333 | 1.017 | `20261215T205243.280515Z` in 76,5 s |
| Erster Sektor | 3.070 | 1.176 | `20261215T205407.825090Z` in 74,7 s |

Jede veröffentlichte Kennung war neu. Beide Abläufe bestanden den
Vergleich mit der C++-Referenz einschließlich Kaltladen in beide
Richtungen. Leere und doppelte Einträge, die gezielte Profilauswahl
und Fehler beim Eintragen sind über die Komponententests abgedeckt.

Auf Baum `f44f060f` prüft das [unabhängige Register](file_registry_calls.h)
jeden von Rust geplanten Dateizugriff gegen die offenen Kennungen,
ihre Zugriffsart und die beiden geliehenen Adressen. Es vergleicht die
tatsächliche Anzahl des Dateidienstes mit dem Abschlussstatus und
dem zur Veröffentlichung bestimmten Zähler. Die Spielprobe verlangt
für jeden Lese- und Schreibplan einen Abschluss. Überlange Antworten,
Aliasfälle und Ausnahmen deckt [die native Matrix](../ja2-file-ffi/README.md#lesen-und-schreiben) ab.
Die Zähler im JSON protokollieren die Richtung der Pläne. Es werden
weder Dateiinhalte noch Adressen protokolliert.

Im Postfachlauf mit Ton (`20261215T204229.847837Z`, 84,4 s) stimmen
54.008 Lese- und 238.004 Schreibpläne mit 292.012 Abschlüssen überein.
Das Kaltladen des C++-Spielstands in Rust ergab 32.284 Lese- und
791 Schreibpläne mit 33.075 Abschlüssen. Bei keiner der beiden
Rust-Funktionen gab es eine Statusabweichung.
Im A9-Lauf mit wechselseitigem Kaltladen (`20261215T204424.576756Z`, 74,4 s)
stimmten 44.452 Lese- und 85.126 Schreibpläne in der Rust-Kampagne
sowie 34.919 und 2.829 beim Laden des C++-Spielstands in Rust.
Die 129.578 und 37.748 Abschlüsse stimmten ebenfalls überein.
Die Auftragskennungen und Berichte liegen unter
`.local-build/astra-io-630fd9a/auftraege.json`.

Mit `gesamt --rust-calls` prüft der Beobachter die Entscheidungen von
[FileMan](../ja2-file-ffi/README.md) anhand der tatsächlich übergebenen Werte.
Auf Baum `c419e82b` nutzte die Rust-Kampagne mit Ton und Posthilfe
3.103 Öffnungsentscheidungen, 291.879 Übertragungen mit Ergebnisprüfung,
9.777 Positionswechsel und 2.770 Größenabfragen. Beim Kaltladen aus C++
waren es 1.016, 33.071, 1.720 und 697. Alle Entscheidungen stimmten.
`FileGetPos` und die Abfrage auf Dateiende wurden hier nicht erreicht.
Die Profilpriorität in konkurrierenden Verzeichnissen und Archiven wird
gesondert an synthetischen Testdateien geprüft.

Der [C++-Beobachter](file_registry_calls.h) bildet die offenen Kennungen
in einer unabhängigen Tabelle nach. Er vergleicht Kontext, Funktionstabelle,
Zugriffsart und die Entscheidung über das letzte Schließen. Zeiger werden
nur im laufenden Prozess verglichen. Auf Baum `6cea4172` stimmen bei der
Kampagne 3.102 Registrierungen, 304.819 Abfragen und 3.102 Entnahmen überein.
Beim Kaltladen waren es 1.017, 35.499 und 1.017. Beide Prozesse fanden
am Ende eine leere Tabelle vor. Fehler beim Registrieren und das
Ungültigmachen nach einem Übertragungsfehler sind im Komponententest belegt.

Auf Baum `3bfd4795` prüfte der Beobachter bei Kampagne und Kaltladen
je 247 Verzeichniseinträge und 3.348 Versuche mit Tondateiendungen.
Bei Änderungszeiten waren es drei bzw. zwei Aufrufe. Alle Ergebnisse
entsprachen den erwarteten Feldern. Den zusammengesetzten Pfad aus einem
breiten Dateinamen belegt der [Komponententest](../ja2-file-ffi/README.md#dateinamen-und-metadaten).

## Tonausgabe

Standardmäßig startet das Spiel mit `/NOSOUND`. Mit `--sound` öffnet es das
SDL-Dummy-Gerät. Diese Prüfung deaktiviert die Leistungsmessung. Der
Beobachter zählt die von SDL angenommenen Stereoblöcke, prüft die
Samplegrenzen und verlangt in jedem Prozess mindestens einen Block mit
Signal. Die Berichte enthalten Zähler, keine Tonaufnahmen. Bei
`gesamt --rust-calls` muss Rust für jeden angenommenen Block genau einmal
die Summe begrenzen und mindestens eine Stimme im Prozess mischen.
Ohne Ton müssen alle drei Mischerzähler null bleiben.

Auf Baum `8692cea0` erreichte der Rust-Kampagnenstart 76 PCM- und 1.046
Ringpufferaufrufe bei 1.218 Ausgabeblöcken. Das Kaltladen aus C++ lieferte
238 Ringpufferaufrufe bei 413 Blöcken. Alle vier Prozesse lieferten Signal
ohne ungültigen Block. Die Anzahl hängt vom zeitlichen Ablauf ab.
Die [Mischermatrix](../ja2-audio-ffi/README.md) vergleicht die exakten
Samples bei fester Eingabe. Physische Audiogeräte sind ungeprüft.

Auf Baum `df0930c7` starteten neun Kanäle in der Rust-Kampagne und einer
beim Kaltladen. Jeder Start nutzte die Rust-Kanalwahl und die Berechnung
der Wiedergabeparameter. Drei weitere Aufrufe bestimmten den Streamstatus.
Die Cache-Verdrängung war im Spiel nicht nötig.

Auf Baum `6a8168ab` nutzte die Kampagne 16 Rust-Entscheidungen über
PCM-Speicher und 772 Einfügungen in den Ringpuffer. Das Kaltladen fügte
175 Blöcke ein. Für jeden dieser Blöcke nutzte das Spiel auch die
Rust-Berechnung der Lesemenge und des nächsten Schrittes nach dem Lesen.

Auf Baum `d62c9a71` nutzte die Rust-Kampagne sieben Aufrufe zur
Begrenzung gleichnamiger Geräusche und 2.453 Prüfungen der Fälligkeit.
Die Registrierung neuer Zufallsgeräusche und die Positionsabfrage wurden
in diesem Spielablauf nicht erreicht.

Auf Baum `fcd17283` vergleicht [der Beobachter](button_audio_calls.h)
die ausgewählte Klangnummer, die Standardrate, Lautstärke, Schleifenzahl
und das Panorama mit dem Aufruf des Wiedergabedienstes. Er prüft auch
die zurückgegebene Kennung und den Status. Die Kampagne mit Posthilfe
erreichte 451 Schemaentscheidungen und sechs Klangentscheidungen.
Vier davon führten zu je einem vollständigen Sample-Aufruf, sowohl mit
als auch ohne aktivierte Audioausgabe. Das Kaltladen erreichte 85
Schemaentscheidungen. Die Klangdatei für gesperrte Schaltflächen kam
im kurzen Spielablauf nicht vor.

## Blumengalerie

Mit `--flower-gallery` erhält die private Testkampagne über
`SetBookMark` genau ein zusätzliches Lesezeichen. Das ersetzt den
späteren Zugang über die Werbung. Ab dem Postfach öffnet der Test
Browser, Lesezeichen und Galerie über echte Mausklicks. Er blättert
durch alle vier Seiten und einmal zurück. Vor jeder Erfassung prüft
der [Beobachter](observer.cpp) Bildkennung, Bildindex, Position und
Verschiebungsflag an der verwendeten Schaltfläche. Der Treiber prüft
für jeden 60 × 70 Pixel großen Ausschnitt zwei aufeinanderfolgende
identische Aufnahmen. Der Bericht enthält nur Positionen und SHA-256.

Auf Baum `340d2afd` waren alle 13 Ausschnitte zwischen C++ und Rust
gleich. Die ersten zehn Hashes waren verschieden. Auf der Rückkehr zur
dritten Seite erschienen deren drei Bilder erneut in gleicher Reihenfolge.
Die [Aufrufprüfung](parts_calls.h) bestätigte genau 13 externe Zuordnungen.
Generische Rahmen, interne Symbole und ihre Freigabe erreichte nur der
[native Vergleich](../ja2-input-ffi/README.md#rahmen-und-symbole).
Der erste Besuch der I.M.P.-Hauptseite bietet noch keine solchen Symbole.

Der Debug-Lauf mit Xvfb und Ton `20261216T005155.598761Z` bestand samt
Postfach und Kaltladen in 83,7 s. Der separate A9-Lauf
`20261216T005324.841872Z` bestand in 76,2 s und verwendete keine der
beiden neuen Funktionen. Die Zeiten umfassen den gesamten Prüflauf.

## Anlegen der Schaltflächen

Auf Baum `225280e1` prüft der [Beobachter](style_calls.h)
die Ergebnisse der [Erstellung und Textänderungen](../ja2-input-ffi/README.md#texteigenschaften)
feldweise. Er unterscheidet den ersten Aufruf mit Standardwerten vom
anschließenden Setzen der Texte und Farben. Die Erstellungszahlen sind
jeweils durch gleich viele Initialisierungen belegt.

| Debug unter Xvfb mit Ton | Bild | Bild mit Text | Attributaufrufe insgesamt | Davon Textwechsel | Weitere Erstellungen beim Kaltladen |
| --- | ---: | ---: | ---: | ---: | ---: |
| Postfach `20261216T003705.574792Z` in 77,7 s | 433 | 9 | 647 | 42 | 85 |
| A9 `20261216T003833.658698Z` in 77,0 s | 102 | 93 | 449 | 119 | 19 |

Beide Wege erreichen unter anderem die Schrift- und Farbzuweisung und
den Textversatz. Erstellen mit generischem Rahmen, reine Klickbereiche
und die Rücksetzung aller Textfelder bleiben Teil der nativen Tests.
Beim Zeichnen in A9 wurden 44.869 Bildschaltflächen bestätigt.
Alle 540 vorzeitigen Rückgaben traten schon beim Nachschlagen einer
fehlenden oder ausgeblendeten Schaltfläche auf. Keine wurde erst
wegen einer ungültigen Bildressource abgelehnt. Die Zuordnung gilt
für diesen Lauf.

## Zeichnen der Schaltflächen

Auf Baum `2a7d13b2` vergleicht der [Beobachter](canvas_calls.h) für
jeden [Zeichenablauf](../ja2-input-ffi/README.md#zeichenablauf) die Folge
der Aufträge und alle Felder mit den Antworten aus der Oberfläche.
Der letzte Ergebniswert muss mit dem Rust-Rückgabewert übereinstimmen.
Für jedes fertig gezeichnete Bild muss genau eine Bestätigung am
Schaltflächenzustand vorliegen.

| Debug unter Xvfb mit Ton | Aufrufe | Früh beendet | Fertige Bildschaltflächen | Weitere fertige Bilder beim Kaltladen |
| --- | ---: | ---: | ---: | ---: |
| Postfach `20261216T002703.856394Z` in 77,7 s | 28.314 | 0 | 28.314 | 3.932 |
| A9 `20261216T002828.449335Z` in 76,1 s | 44.650 | 530 | 44.120 | 3.668 |

Alle 530 vorzeitigen Rückgaben in A9 entsprachen dem beobachteten
Ablauf. Der Lauf trennt die einzelnen Gründe nicht. Bildauswahl,
Overlay-Entscheidung und Zeichenbestätigung wurden jeweils 44.120-mal
erreicht. Klickbereiche ohne Bild, generische Rahmen und erzwungene Kontrollkästchen
wurden in beiden Spielwegen nicht erfolgreich gezeichnet.
Die native Matrix prüft diese Fälle und die vollständigen Zielbilder.

## I.M.P.-Hauptseite

`--imp-page` ergänzt die [Postfachprobe](#postfach-und-spielstände)
mit Sortierung und Hilfetext. Die Löschprobe bleibt ein eigener Weg.
Im englischen Profil öffnet der Test über den Browser das I.M.P.-Lesezeichen
aus der Einführungsnachricht und gibt die sechs Spielzeichen über die Tastatur
ein. Die gemeldete Eingabelänge muss nach jedem Zeichen in einem neuen Bild
steigen. Es wird kein Profil erstellt.

Der [Spielbeobachter](observer.cpp) prüft in beiden Varianten, ob alle vier
realen Schaltflächen der Hauptseite ihre jeweilige Beschriftung im richtigen
Bereich erfolgreich an die Schriftausgabe übergeben. Im Rust-Spiel prüft
der [Zeilenbeobachter](imp_calls.h) zusätzlich jede Folge aus Messauftrag,
Fortschritt, Zeilenende und Ausrichtung. Nur der unmittelbar folgende
Schriftaufruf darf diese Folge verwenden. Zeichen, Breite, Länge und die
tatsächliche X-Position müssen stimmen. Vier getrennte, sichtbare und stabile
Ausschnitte von je 95 × 18 Pixeln werden nach Position und SHA-256 verglichen.
Die Prüfprogramme speichern an dieser Stelle keine Texte oder Bilddaten.

Auf Baum `19f621b4` bestand der Lauf `20261216T001556.114673Z` mit Ton in
74,7 s unter Xvfb im Debug-Profil. Der Rust-Zweig erreichte 35 Messaufträge,
35 bestätigte Fortschritte und vier Abschlüsse. Die vier Bildausschnitte
stimmten mit C++ überein. Speichern, erneutes Lesen und Kaltladen in beiden
Richtungen bestanden. Alle vier englischen Texte passen jeweils in eine Zeile.
Einen tatsächlichen Wechsel auf die zweite Zeile und weitere Zeichenfolgen
prüft die [native Matrix](../ja2-input-ffi/README.md#schaltflächentexte).
Der separate Löschtest `20261216T001727.470328Z` bestand in 74,6 s.
Beide Aufträge stehen in `.local-build/astra-imp-19f621b4/auftraege.json`.
Die lokale Gegenprobe `proof.cpp` im selben Ordner erkennt 19 fehlerhafte
Folgen und prüft 100 Längen mit ASan und UBSan.

## Beschriftungsfarben

Auf Baum `19f621b4` prüft der [Beobachter](caption_calls.h) die Rückgaben
für [Schaltflächentexte](../ja2-input-ffi/README.md#schaltflächentexte)
einzeln gegen die Farben und Zustände der jeweiligen Schaltfläche.

| Debug unter Xvfb mit Ton | Farbentscheidungen | Grundfarben | Schrift und Schatten geändert | Weitere Grundfarben beim Kaltladen |
| --- | ---: | ---: | ---: | ---: |
| Postfach `20261216T000446.917899Z` in 81,5 s | 1.198 | 1.184 | 14 | 20 |
| A9 `20261216T000630.753332Z` in 75,7 s | 25.138 | 24.851 | 287 | 8 |

Beide Spielwege enthalten keine einzelnen Farbänderungen, RGB565-Schrift
oder Aufrufe des Zeilenumbruchs. Die native Matrix prüft diese Fälle.

## Klickfolge

Auf Baum `471470d7` vergleicht der [Beobachter](flow_calls.h) alle
Ergebnisse der [Ereignissteuerung](../ja2-input-ffi/README.md#rückrufreihenfolge).
Der Auswerter gleicht die Zahl der Aufträge für Drücken, Verlassen
und Klicktonprüfung mit den jeweiligen Rust-Aufrufen ab.

| Debug unter Xvfb mit Ton | Schritte | Tonauftrag | Verlassen | Bewegung | Drücken | Klick | Klicktonprüfung | Abschluss | Ende ohne Auftrag |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Postfach `20261215T235721.034768Z` in 79,0 s | 47 | 3 | 6 | 6 | 8 | 8 | 8 | 8 | 0 |
| A9 `20261215T235844.987891Z` in 76,1 s | 376 | 42 | 92 | 89 | 38 | 38 | 37 | 37 | 3 |

Im Postfach gab es sechs Aufrufe zum Lösen der Mausbindung, vier davon
innerhalb der gebundenen Schaltfläche und zwei ohne Bindung. In A9
lagen 19 von 26 innerhalb, die übrigen sieben hatten keine Bindung.
Das Loslassen außerhalb und die Manipulation des Rückrufs während
eines Tons decken die nativen Tests ab. Beim Kaltladen wurden keine
der beiden neuen Funktionen erreicht. Die Tonaufträge belegen die
Auswahl in der Oberfläche. Sie zählen keine hörbaren Töne.

## Freigabe von Schaltflächen

Auf Baum `d89c77d9` prüft der [Beobachter](sweep_calls.h)
den ersten freien Platz durch lineare Suche. Für die
[Freigabe](../ja2-input-ffi/README.md#platzvergabe-und-freigabe) leitet
er die neun Rückrufe einzeln weiter. Er vergleicht Reihenfolge,
Argumente, Rückgabestatus und die Zahl der einzelnen Aktionen.
Verschachtelte Aufrufe haben jeweils einen eigenen Zustand.

| Debug unter Xvfb mit Ton | Platz vergeben | Aufgeschoben | Durchlauf beendet | Schließen abgeschlossen |
| --- | ---: | ---: | ---: | ---: |
| Postfach `20261215T234908.824514Z` in 78,2 s | 442 | 20 | 36.789 | 1 |
| Kaltladen zum Postfach | 85 | 0 | 7.132 | 1 |
| A9 `20261215T235049.719545Z` in 75,9 s | 195 | 238 | 57.338 | 1 |
| Kaltladen zu A9 | 19 | 0 | 6.602 | 1 |

Ein Durchlauf kann ohne zu löschende Objekte enden. Alle beobachteten
Rückrufe und Ergebnisse stimmten. Platzmangel und eine ausstehende
Ressource beim Schließen sind nur in den nativen Tests belegt.

## Gemeinsame Bilder im Spiel

Auf Baum `b9d63b05` prüft der [Beobachter](pictures_calls.h)
die Belegung der Bildplätze, die [Besitzwechsel](../ja2-input-ffi/README.md#gemeinsam-genutzte-bilder)
und die Anweisung zur Freigabe des letzten Besitzers.

| Debug unter Xvfb mit Ton | Neu | Alias | Behalten | Lösen | Übertragen | Löschen |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Postfach `20261215T233804.744751Z` in 82,0 s | 423 | 42 | 120 | 8 | 34 | 423 |
| Kaltladen zum Postfach | 81 | 26 | 19 | 1 | 25 | 81 |
| A9 `20261215T234151.934749Z` in 75,9 s | 96 | 59 | 24 | 8 | 51 | 96 |
| Kaltladen zu A9 | 9 | 32 | 1 | 1 | 31 | 9 |

Alle beobachteten Entscheidungen stimmten mit der unabhängigen Prüfung
überein. Geliehene Objekte, vorgemerkte Freigaben und der direkte
Bildwechsel einer Schaltfläche sind im nativen Test belegt.

## Gesperrte Schaltflächen

Auf Baum `192d9c84` vergleicht der [Beobachter](decor_calls.h) die
[Stilentscheidung und die gezeichneten Pixel](../ja2-input-ffi/README.md#rahmen-und-schattierungen).
Er berechnet das erwartete Ergebnis aus der vorherigen Bildfläche und
der Schattentabelle. Um die betroffene Fläche prüft er, soweit vorhanden,
einen zusätzlichen Pixelrand auf unbeabsichtigte Änderungen.

| Debug unter Xvfb mit Ton | Ohne Überlagerung | Schraffur | Schattierung |
| --- | ---: | ---: | ---: |
| Postfach `20261215T232808.537550Z` in 85,9 s | 24.486 | 2.814 | 923 |
| Kaltladen zum Postfach | 3.899 | 25 | 14 |
| A9 `20261215T232941.158501Z` in 75,5 s | 43.857 | 1.188 | 554 |
| Kaltladen zu A9 | 3.645 | 9 | 2 |

Jeder gewählten Schraffur und Schattierung entsprach ein erfolgreicher
Pixelaufruf. Die generischen Rahmen und ihre Füllflächen wurden in
diesen Spielen nicht erreicht. Die native Matrix prüft die vollständige
Fläche. Eine getrennte lokale Probe verglich den Beobachter in
14.112 Aufruffolgen und erkannte veränderte Pixel, Rechtecke sowie
eine unvollständige Stückfolge.

## Zustand der Schaltflächen im Spiel

Für Baum `72737f10` prüft der [Beobachter](control_calls.h) alle
Rückgaben für [Zustand und Neuzeichnung](../ja2-input-ffi/README.md#zustand-und-neuzeichnung).
Die Tabelle zählt Aufrufe einschließlich Wiederholungen. Die Platzierung
umfasst Erzeugen und Verschieben. Alle Platzierungsprüfungen waren gültig.

| Debug unter Xvfb mit Ton | Platzierung | Aktivieren, Sperren, Verstecken, Anzeigen, Entfernen | Markieren, Löschen, Auslassen, Prüfen, gezeichnet |
| --- | ---: | --- | --- |
| Postfach `20261215T231541.072986Z` in 79,2 s | 442 | 2.046, 8.514, 0, 0, 442 | 39.145, 0, 0, 39.893, 28.472 |
| Kaltladen zum Postfach | 85 | 25, 103, 0, 0, 85 | 4.157, 0, 0, 4.304, 3.932 |
| A9 `20261215T231711.600958Z` in 74,6 s | 195 | 1.770, 3.960, 105, 76, 195 | 59.803, 23, 1, 75.003, 44.761 |
| Kaltladen zu A9 | 19 | 23, 15, 0, 0, 19 | 3.656, 0, 0, 4.045, 3.665 |

A9 erreichte jede Aktion. Die Zähler belegen die Entscheidungen im
Spiel. Der vollständige Bildvergleich für 256 Zustände erfolgt nativ.

## Registrierung im Spiel

Für Baum `888c2caf` rechnet der [Beobachter](registry_calls.h) die
[Registrierung und Änderungen](../ja2-input-ffi/README.md#registrierung-und-änderung-von-mausregionen)
aus den Eingabewerten und der noch unveränderten Liste nach.
Alle vergebenen Kennungen und Einfügepositionen stimmten.
Die letzten beiden Spalten zählen Aufrufe einschließlich Wiederholungen.

| Debug unter Xvfb mit Ton | Registrierungen | Aktivieren | Sperren |
| --- | ---: | ---: | ---: |
| Postfach `20261215T230342.182153Z` in 81,0 s | 7.751 | 15 | 16.684 |
| Kaltladen zum Postfach | 1.384 | 3 | 1.060 |
| A9 `20261215T230516.484463Z` in 74,7 s | 1.932 | 1.102 | 1.767 |
| Kaltladen zu A9 | 195 | 279 | 19 |

Hilfe für gesperrte Regionen, Änderungen der Priorität und beide
Bewegungsarten sind durch die nativen Tests belegt.

## Regionssuche im Spiel

Für Baum `947a6509` prüft der [Beobachter](pick_calls.h) alle
Rückgaben der [Regionssuche](../ja2-input-ffi/README.md#regionssuche-und-cursorvererbung)
durch erneutes Lesen der unveränderten Liste. Die zusätzlichen
Lesezugriffe gehören nur zum Instrumentierungslauf.

| Debug unter Xvfb mit Ton | Ziele und Cursor | Verlassen, Betreten, Bewegung | Geänderte Cursor |
| --- | ---: | ---: | ---: |
| Postfach `20261215T225606.926786Z` in 77,6 s | je 885 | 2, 6, 6 | 44 von 271 |
| A9 `20261215T225744.669217Z` in 74,4 s | je 691 | 23, 33, 63 | 120 von 158 |

Die Meldungen zählen die von Rust gewählten Gründe vor der Prüfung des
Rückrufzeigers. Beim Kaltladen wurden je 18 bzw. sieben Ziele und Cursor
gewählt. Alle Antworten stimmten. Der sofortige Cursorwechsel durch
den Setter und das Beenden der Suche ohne Auswahl an einer tieferen
Region sind durch die nativen Tests belegt.

## Maushilfe im Postfach

Auf Baum `41703e4e` prüft der [Beobachter](help_calls.h) die Rückgaben
der [Steuerung](../ja2-input-ffi/README.md#zeitsteuerung-der-maushilfe)
für die Maushilfe. Er verlangt in der Kampagne mit `--mail-help`
sowohl einen fortgeschriebenen Timer als auch eine Entscheidung zum
Zeichnen. Der bestehende Bildvergleich prüft das Hilfefenster getrennt.

| Debug unter Xvfb mit Ton | Steuerbefehle | Bildentscheidungen | Timer gesetzt | Zeichnen freigegeben |
| --- | ---: | ---: | ---: | ---: |
| Postfach `20261215T224758.616173Z` in 78,3 s | 58 | 2.084 | 408 | 7 |
| A9 `20261215T224924.141820Z` in 75,1 s | 112 | 4.213 | 527 | 0 |

Beim wechselseitigen Kaltladen wurden im Rust-Spiel weitere 105 bzw.
99 Bilder ohne Timeränderung oder Zeichenfreigabe geprüft. Alle
Rückgaben stimmten. Die Zahlen hängen vom Spielablauf ab. Die Proben
belegen das Initialisieren, Bereinigen und Rücksetzen. Den Wechsel
der Verzögerung sowie das Ein- und Ausschalten prüft der native Test.

## Zustellung an Mausregionen

Auf Baum `53623be7` prüft der [Beobachter](region_calls.h) alle
Rückgabefelder der [beiden Schritte](../ja2-input-ffi/README.md#zustellung-nach-einem-regionswechsel).
Dazu gehören die relativen Koordinaten, die Übernahme des Mausrads,
der Rückrufgrund und die Bindung der Maus. Die Instrumentierung verlangt
bei `--mail-help` das Setzen und Lösen der Bindung während der Kampagne.

| Debug unter Xvfb mit Ton | Entscheidungen je Phase | Bindungen gesetzt und gelöst | Je Phase beim Kaltladen |
| --- | ---: | ---: | ---: |
| Postfach `20261215T224021.055644Z` in 78,1 s | 905 | je 6 | 18 |
| A9 `20261215T224145.621665Z` in 76,0 s | 691 | je 26 | 7 |

Die Anzahl hängt von der Spielschleife ab. Alle Antworten stimmten
mit der Nachrechnung überein. Das wechselseitige Laden bestand.
Eine durch eine fremde Bindung gesperrte Region kam hier nicht vor.
Diese Bedingung, die Wiederverwendung einer Adresse und geänderte
Rückrufe prüft die native Folge.

## Eingaben im Spiel

Auf Baum `54656348` vergleicht der [Fokusbeobachter](focus_calls.h)
Eingabefreigabe, Weiterleitung, Belegungsabfrage, Fensterbindung, Fokus
und Endzustand. Die Anzahl der Rücksetzungen muss der Anzahl der
Freigaben entsprechen. Der Rücksetzzähler erhöht sich bis zur Sättigung.

| Ablauf mit Ton | Normale Fokusabfragen | Ereignisse und Einrichtung | Rücksetzungen |
| --- | ---: | ---: | ---: |
| Postfach | 43.301 | 5 | 3 |
| Postfach kalt geladen | 21.304 | 5 | 3 |
| A9 | 53.730 | 5 | 3 |
| A9 kalt geladen | 21.671 | 5 | 3 |

Je Prozess gab es eine sichtbare Einrichtung, einen Fokusgewinn,
zwei Schließereignisse und ein Abschalten. Fokusverlust, eine verdeckte
Einrichtung und das Trennen vom Fenster wurden auf diesen Spielwegen
nicht erreicht. Dafür gibt es den [nativen Vergleich](../ja2-input-ffi/README.md#fensterfokus).
Alle beobachteten Entscheidungen stimmten. Die Berichte
`20261215T215110.508716Z` und `20261215T215234.974533Z` umfassen Postfach
und A9 mit beiden Kaltladerichtungen in 79,9 s und 75,3 s.
`.local-build/astra-focus-8700e4f6/auftraege.json` ordnet die
Auftragskennungen den Berichten zu.

Auf Baum `8700e4f6` bildet der [Tastaturbeobachter](key_calls.h) die
unveränderten C++-Regeln nach. Für jeden Übergang sichert er vorab
den Tastaturzustand und alle 256 Einträge von `gfKeyState`. Anschließend
prüft er den vollständigen Folgezustand, die Annahme der Taste, das
Ereignis und den Tabellenindex. Belegungsabfragen prüft er anhand
der gehaltenen Tasten und der aktuellen Maustasten. Die beiden
Rust-Exporte ersetzen die fünf früheren privaten Tastaturfunktionen.

| Ablauf mit Ton | Tastaturübergänge | Abfragen der Belegung |
| --- | ---: | ---: |
| Postfach | 102 | 17.508 |
| Postfach kalt geladen | 6 | 7.922 |
| A9 | 56 | 20.723 |
| A9 kalt geladen | 6 | 8.280 |

Es gab keine Abweichung. Das Postfach bestand in 79,2 s und A9
in 75,9 s einschließlich des Kaltladens in beiden Richtungen.
Berichte `20261215T214236.884429Z` und `20261215T214359.935215Z`,
Zuordnung unter `.local-build/astra-keyboard-d92e11cc/auftraege.json`.
Ein zusätzlicher Test unter `.local-build/astra-keyboard-d92e11cc/`
vergleicht 5.120 Übergänge und 524.288 Belegungsabfragen und verändert
einzelne Ausgaben gezielt. Der C++-Beobachter bestand mit Clang 23,
ASan und UBSan. Die LeakSanitizer-Abschlussprüfung benötigte wegen
der Prozessisolation einen Lauf außerhalb der Sandbox. Das dabei
verwendete Rust-Archiv war nicht instrumentiert.

Auf Baum `d92e11cc` prüft der [C++-Beobachter](input_calls.h) alle
256 Plätze einschließlich Zeitstempel und unbenutzter Inhalte, beide
Positionen, Füllstand, Ausgabeflags und das zurückgegebene Ereignis.
Er bildet die Folge aus den tatsächlich eingereihten Werten nach.
Dadurch sind unterschiedlich schnelle Spielabläufe vergleichbar.
Das unabhängige Modell bestätigte alle folgenden Rust-Aufrufe.

| Ablauf mit Ton | Gesamt | Einfügen | Entnehmen | Maske | Vorschau | Maus | Leeren | Leerabfrage | Platz |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Postfach | 11.331 | 102 | 998 | 1.786 | 0 | 4.177 | 3 | 4.163 | 102 |
| Postfach kalt geladen | 4.964 | 6 | 10 | 705 | 0 | 2.117 | 3 | 2.117 | 6 |
| A9 | 19.792 | 102 | 592 | 6.353 | 0 | 6.345 | 5 | 6.293 | 102 |
| A9 kalt geladen | 4.933 | 6 | 8 | 707 | 0 | 2.101 | 4 | 2.101 | 6 |

Die Zähler enthalten auch erfolglose Abfragen. Je Prozess kam eine
Sicherung der ausstehenden Ereignisse hinzu. Die
[native Prüfung](../ja2-input-ffi/README.md#ereigniswarteschlange)
belegt die Vorschau sowie das Freigeben mehrerer ausstehender Ereignisse.
Postfach und A9 einschließlich beider Kaltladerichtungen bestanden
in 85,0 s und 76,0 s unter `20261215T213210.806507Z` und
`20261215T213341.724711Z`. Die Zuordnung von Aufträgen zu Berichten
steht in `.local-build/astra-ring-a7679fcb/auftraege.json`.

Auf Baum `36003991` erreichte der englische Debug-Ablauf mit
`--mail-help --rust-calls` 72 von 109 Exporten. Rust ordnete beim Start
der Kampagne 56 Tastaturereignisse zu und berechnete zwölf Änderungen
der Modifikatoren und 44 Tastenübergänge. Beim Kaltladen waren es sechs
Zuordnungen und sechs Tastenübergänge. Für direkte Belegungsabfragen
liefen 16.043 und 7.966 Aufrufe, für gehaltene Tasten 934 und 393.
Die Zähler erfassen auch wiederholte Abfragen derselben Belegung.
Die Ereignisfolgen und Rückgaben prüft die [native Matrix](../ja2-input-ffi/README.md#nachweise).
Siehe `.local-build/current-dev/reports/20261215T055229.908938Z/BERICHT.md`.

Auf Baum `d0384a85` erreichte der Ablauf 75 von 113 Exporten. Bei der
Kampagne wurden acht Maustastenereignisse verarbeitet. Beim Kaltladen
gab es keine. Rust prüfte 7.406 und 4.183 Ereigniscodes auf Zugehörigkeit
zur Maus und erzeugte je dreimal die Liste der Loslassereignisse.
Das [Mausrad](../ja2-input-ffi/README.md#maustasten-mausrad-und-fokuswechsel)
wurde in diesem Spielablauf nicht bewegt.
Siehe `.local-build/current-dev/reports/20261215T055808.076618Z/BERICHT.md`.

Auf Baum `463e9af1` erreichte der Ablauf 78 von 116 Exporten.
Die [Mausregionen](../ja2-input-ffi/README.md#mausregionen) nutzten
`ja2_input_replay` und `ja2_input_motion` in der Kampagne je 3.589-mal,
beim Kaltladen je 2.157-mal. Die Tastenaktion wurde 719-mal und 18-mal
abgefragt. Die Zahlen hängen vom Ablauf der Spielschleife ab.
Siehe `.local-build/current-dev/reports/20261215T060824.538100Z/BERICHT.md`.

Auf Baum `fea41e63` erreichte der erweiterte Ablauf 80 von 118 Exporten.
Nach der Wiederherstellung des Hintergrunds sendet `--mail-help` an
Position (4, 4) unter X11 je eine Radbewegung nach oben und nach unten.
Erst nach Entnahme des ersten Ereignisses folgt das zweite. Der Beobachter
in den privaten Spiellinks prüft über `DequeueNativeGameMouseEvent` den
Ereigniscode und `gsMouseWheelDeltaValue`. Beide Varianten lieferten
`2048/+1` und `4096/−1`. Der Rust-Zähler belegt zwei Aufrufe von
`ja2_input_wheel` in der Kampagne. Ein sichtbarer Bildlauf war kein Prüfziel.

`ja2_input_queue` erreichte 6.194 Aufrufe in der Kampagne und 2.818 beim
Kaltladen. Für `ja2_input_inside` gibt es bisher den
[nativen Nachweis](../ja2-input-ffi/README.md#ereigniswarteschlange).
Siehe `.local-build/current-dev/reports/20261215T061608.448515Z/BERICHT.md`.

Auf Baum `74e11771` erreichte der Ablauf 84 von 123 Exporten.
Bei den [Schaltflächen](../ja2-input-ffi/README.md#schaltflächen)
erfasste die Kampagne je vier Aufrufe von `ja2_input_gui_press`,
`ja2_input_gui_leave` und `ja2_input_gui_sound`. `ja2_input_gui_cancel`
lief je 25-mal in der Kampagne und beim Kaltladen.
`ja2_input_gui_anchor` wurde im nativen Test erreicht.
Die Aufrufe belegen keine hörbare Audioausgabe.
Siehe `.local-build/current-dev/reports/20261215T062631.801052Z/BERICHT.md`.

Auf Baum `29642d7d` erreichte der Ablauf 87 von 129 Exporten.
Bei der [Darstellung der Schaltflächen](../ja2-input-ffi/README.md#darstellung)
wählte Rust in der Kampagne 22.583-mal ein Bild aus, beim Kaltladen
3.950-mal. Textbegrenzung und Positionierung wurden je 950-mal und 20-mal
aufgerufen. Die Auswahl der generischen Bilder, die Positionierung von
Symbolen und die Ausrichtung umgebrochener Zeilen sind im nativen Bildtest
belegt. Siehe `.local-build/current-dev/reports/20261215T063503.382025Z/BERICHT.md`.

## Hilfe am Postsymbol

`--mail-help` ergänzt `--mail` um eine Mausbewegung über das Symbol
für ungelesene Post. Die Probe wartet auf das gezeichnete Hilfefenster,
vergleicht seinen Rahmen und die RGB-Bytes im X11-Fenster und prüft nach
dem Wegbewegen die vollständige Rückkehr zum vorherigen Bildausschnitt.
Der Bericht enthält nur Lage, Größe und Prüfsummen.

Im englischen Debug-Lauf mit 1280 × 720 Pixeln stimmten an Position
(397, 519) jeweils 5.184 Bytes auf 96 × 18 Pixeln überein. Rust berechnete
sechsmal die Platzierung, zeichnete sechsmal den Rahmen und stellte
sechsmal den Hintergrund wieder her. Die Zähler dürfen mit der Zahl der
Frames schwanken. Der Vergleich verlangt mit `--rust-calls` auch, dass
jede geprüfte Zeichenfolge tatsächlich in Rust gezeichnet wurde.
Er deckt das Bitmapfenster in dieser Szene ab.

## Wo die Ergebnisse liegen

- `.local-build/current-dev/reports/<UTC-Zeit>/BERICHT.md` zeigt den
  Vergleich. `bericht.json` enthält Befehle und Buildkonfiguration.
  Pro Durchlauf enthalten `01-cpp.json`, `01-rust.json` und weitere
  Dateien die Zustandsereignisse, die Zeitreihen in Nanosekunden und
  `menu_rgb_sha256` für das stabile Hauptmenü.
- `.local-build/current-dev/performance/` enthält pro abgeschlossenem
  Messvergleich eine JSON-Datei mit Git-Stand, Eingabe- und
  Programmprüfsummen, Umgebung, Build, Profil, Szene und Ergebnissen je
  Variante und Wiederholung. Fehlerhafte und abgeschaltete Messläufe
  erscheinen nur im Berichtsverzeichnis.
- Die Berichte bleiben lokal. Das temporäre Spielprofil, seine Spielstände
  und die privaten Testprogramme entfallen am Ende des Laufs.

## Szenen und Nachweise

Der [Testlink](../game_probe.py) verwendet die tatsächlichen Spielobjekte,
eine Kopie der beigelegten Fonts und einen [Beobachter](observer.cpp).
Das Spielprogramm bleibt unverändert. `objdump` prüft den Weg von
`RefreshNativeVideo` über den Testwrapper bis zur echten `Present565`.
Die lokale Umgebung benötigt die vorhandenen X11- und Xtst-Bibliotheken,
`xvfb-run`, `xauth` und eine Ausführungsumgebung mit lokalen X11-Sockets.
Das [Eingabeprogramm](window.cpp) steuert das Fenster der gestarteten PID.

Die [Steuerung](drive.py) übernimmt nur `Ja2.ini`, `Language.ini` und
`vfs_config.native.ini` aus `~/workspace/ja2-playtest/profile/`. Die
Schreibwurzel wird in das frische Profil verlegt. Die Spieldaten liegen
unter `~/workspace/ja2-playtest/assets/`. Zuerst prüft das ursprüngliche
Programm mit `--check-profile` die Verzeichnisse. Der Testlink startet
dann eine neue Kampagne über Menü, Startoptionen, Laptop und Karte.
Er wartet auf die verarbeiteten Eingaben und tatsächlich dargestellten
Bildschirme. Ein Timeout oder vorzeitiges Prozessende gilt als Fehler.

Mit `--save` startet die Karte mit sichtbaren Ortsnamen und Teams sowie
unsichtbaren Minen. Der Test erzeugt drei verschiedene Versionen in
`SavedGames/QuickSave.sav`. Die Filter stehen jeweils in der Reihenfolge
Ortsnamen, Minen, Teams.

| Version | Gespeichert und nach Laden erwartet | Unmittelbar vor dem Laden |
| --- | --- | --- |
| A | aus, aus, an | an, aus, an |
| B | aus, an, an | an, aus, an |
| C | an, aus, aus | aus, aus, an |

Die Rückgaben von `SaveGame` und `LoadSavedGame`, der spezifische Lade-Fade
mit `UnLockPauseState` und `UnPauseGame` sowie ein späterer dargestellter
Kartenframe bestätigen die Zustände. Alt bleibt bis zur Verarbeitung der
jeweiligen Tastenkombination gedrückt. Nach den Vergleichspaaren öffnen
zwei weitere Prozesse die Version B des jeweils anderen Backends aus
dem ersten Paar. Sie laden direkt aus dem Hauptmenü in frischen Profilen.
Jede Datei bleibt beim Laden bytegleich. Unabhängig erzeugte Spielstände
können sich schon durch den Zufallswert im Header unterscheiden.

## Messverfahren

- Die [Auswertung](metrics.py) vergleicht die Zustandsfolge unabhängig von
  Zeit, Schleifen- und Bildzählern. Ein gleicher Verlauf gilt für die
  beobachteten Felder. Die Kompatibilität weiterer Spielstände und Mods
  benötigt eigene Vergleichsfälle.
- Nach dem Messfenster im Menü und vor dem ersten Tastendruck liest das
  Eingabeprogramm das sichtbare Fenster der gestarteten Spiel-PID im
  privaten Xvfb. Es müssen zwei aufeinanderfolgende Aufnahmen unter bis
  zu fünf Versuchen bytegleich sein. Einfarbige Bilder werden abgelehnt.
  Der SHA-256-Wert der 2.764.800 RGB-Bytes bei 1280 × 720 muss zwischen
  den Varianten und Wiederholungen mit gleichem Profilzustand übereinstimmen.
  Mit `--save` muss sich das Menü beim Kaltladen vom frischen Profil
  unterscheiden. `Ja2/MainMenuScreen.cpp` deaktiviert die Schaltfläche
  „Laden“, wenn kein Spielstand vorliegt.
  Die Pixel bleiben nur vorübergehend im Arbeitsspeicher. Die Prüfung
  läuft auch mit `--no-performance` und betrifft nur das Hauptmenü.
  Die verstrichene Gesamtzeit bis zur Karte enthält diese Prüfung.
- Die Menüzeit beginnt beim Eintritt in `main` und endet bei der ersten
  erfolgreichen Präsentation des Menüs nach Startbild und Ausblendung.
  Die weiteren Abschnitte beginnen bei der verarbeiteten Taste für
  Startoptionen, Kampagne und Laptop-Ausstieg. Escape kann zunächst einen
  Dialog schließen. Nur die Eingabe mit bestätigtem Ausstieg zählt.
  `to_map_active_ms` summiert diese vier Abschnitte bis zur ersten sichtbaren
  Karte. Skriptpausen, Eingabeverzögerungen vor der Entnahme der Taste,
  Hilfedialoge und die separaten Bildmessfenster gehören nicht dazu.
  `to_map_elapsed_ms` und `to_map_ready_elapsed_ms` enthalten die gesamte
  verstrichene Zeit bis zur ersten Darstellung bzw. zur bestätigten
  Eingabebereitschaft. Die Zahl der Schleifen und Bildausgaben je Abschnitt
  hilft, unterschiedliche CPU-Zeiten beim Warten einzuordnen.
- Die Abschnitte für Speichern und Laden messen den eigentlichen
  Funktionsaufruf. Der Abschnitt danach reicht von der Rückkehr aus
  `LoadSavedGame` bis zur bestätigten Karte nach dem Einblenden.
  `CLOCK_PROCESS_CPUTIME_ID` liefert die CPU-Zeit des Spiels einschließlich
  seiner Threads. Die Abschnitte haben eigene CPU-Werte. Die gesamte
  Prozess-CPU-Zeit schließt auch Aktivitäten zwischen den Abschnitten ein.
  `ru_maxrss` ist die bisherige RAM-Spitze in KiB unter Linux.
- Nach 32 Aufwärmbildern werden je Szene 513 erfolgreiche Rückgaben
  von `Present565` mit `CLOCK_MONOTONIC` im Speicher erfasst. Der Test
  schreibt die beiden Reihen erst beim Spielende. Die 512 Abstände liefern
  Median, P95 und P99 in Millisekunden. P95 und P99 verwenden den aufgerundeten
  Rang. Die Bildrate entspricht 512 geteilt durch die Dauer in Sekunden.
  Auch unveränderte Bilder zählen. Xvfb mit Softwaredarstellung misst
  SDL-Fensteraktualisierungen. Ein realer Monitor hat eigene Grenzen.
- Pro Paar wechselt die Reihenfolge der Varianten. Für den Eigenaufwand
  vergleicht `--overhead` extern beobachtete Messfenster derselben Rust-
  Variante mit und ohne interne Zeitnahme. Beide enthalten die gemeinsamen
  Testwrapper. Beobachtungs- und Systemlast können die Werte beeinflussen.
  Debug und Release getrennt betrachten. Die Werte der Varianten sind
  Mediane. Die relative Änderung ist der Median der paarweisen Änderungen.
  Ein Rückgang der Bildrate zählt als Verschlechterung. Bei mehr als zehn
  Prozent Verschlechterung in mindestens zwei Paaren erscheint eine Warnung.
  Sie beeinflusst das Ergebnis der Verhaltensprüfung nicht.

## Einordnung des ersten Timer-Vergleichs

Am 14. Dezember 2026 liefen die drei Speicherzyklen und das gegenseitige
Kaltladen mit dem Enginebaum `fd5d53c9` in Debug und Release durch.
Die beiden Release-Reihen mit jeweils drei Paaren und drei zusätzlichen
Kontrollläufen liegen unter `.local-build/current-dev/reports/` in
`20261214T215956.753831Z` und `20261214T220227.088970Z`. In der ersten
Reihe teilten sich die Prozesse vier vCPUs. In der zweiten liefen Spiel
und Xvfb getrennt auf den vCPUs 2 und 3. Die aktive Zeit bis zur Karte
änderte sich im Median der Paare um −0,09 % und +0,57 %. Die Warnungen
für die einzelnen Abschnitte weichen erheblich voneinander ab. So lag
der zweite Ladevorgang erst 57,82 % höher und dann 9,98 % niedriger.
Die Messung erlaubt hier keine ursächliche Zuordnung zum Timer.
Der Vorversuch `20261214T215213.984729Z` verwendete noch zwei Speicherzyklen
und das erste JSON-Schema. Die aktuelle Fassung verwendet Schema 2.

## Menüvergleich mit dem Palettenkern

Auf dem Enginebaum `8e8a1f5e` lief der Vergleich am 14. Dezember 2026 in
Debug (`20261214T224659.628402Z`) und Release (`20261214T224813.548555Z`).
Die neun Release-Starts mit frischem Profil ergaben denselben Menü-Hash
`a4296f5f…`. Beide Kaltstarts mit importiertem Spielstand ergaben
`a8af7341…`. Debug bestätigte beide Werte. Als Sollbild dient jeweils
das erste stabile Menü desselben Profilzustands innerhalb des Laufs.

Bei drei Release-Paaren mit Spiel und Xvfb auf vCPU 2 und 3 änderte sich
die aktive Zeit bis zur Karte um +0,06 %. Das externe Messfenster mit
eingeschalteter Zeitnahme war im Menü 0,43 % kürzer und auf der Karte
1,84 % länger. Der erste und dritte Ladevorgang zeigten Warnungen
(+29,33 % und +11,14 %), der zweite war 12,49 % schneller. In keinem
dieser Abschnitte überschritt die CPU-Zeit die Warnschwelle wiederholt.

## Streuung bei identischen Programmen

Eine Kontrollmessung verwendete für A und B dasselbe Release-Programm
mit demselben Beobachter, identisch zum Rust-Link des EDT-Laufs
`20261214T225754.912695Z`. In acht abwechselnd geordneten Paaren auf
vCPU 2 und 3 stimmten die Menüs und Zustandsfolgen aller 16 Starts überein.
Die aktive Zeit bis zur Karte änderte sich um −0,05 %. Der erste
Ladevorgang war in sechs von acht Paaren mehr als 10 % langsamer, der
dritte in vier Paaren. Die mittleren paarweisen Änderungen lagen beim
ersten, zweiten und dritten Laden bei +28,09 %, −8,84 % und +17,25 %.
Die CPU-Zeit änderte sich dabei um +4,52 %, +2,07 % und −3,36 %.

Das zeigt, wie stark die Messwerte auf der VM trotz identischer Programme
streuen können. Ein Teil der Messung lief parallel zu Tests auf anderen
vCPUs. Warnungen bleiben im Bericht. Eine Zuordnung zum jeweiligen
Rust-Modul benötigt einen zusätzlichen isolierten Vergleich. Rohdaten
und Ablauf liegen unter `.local-build/astra-integration/timing-aa/`
in `20261214T230034Z/fertig.json` und `control.py`.

## Bildübertragung

Bei `--rust-calls` prüft [frame_calls.h](frame_calls.h) die Rückgabe von
`ja2_blt_video_transfer` und vergleicht unter den ursprünglichen Sperren
die kopierten Bytes. Alle Scrollvorgänge, die ersten vier Aufrufe je Art
und danach jeder Aufruf mit einer Zweierpotenz als laufender Nummer
umfassen das vollständige Ziel einschließlich Zeilenenden. Dazwischen
prüft der Beobachter die kopierten Bereiche und bei ganzen Bildern
die erste, mittlere und letzte Zeile. Jede erfolgreiche Ausgabe muss
genau einmal den vorbereiteten Puffer mit derselben Adresse, Kapazität
und Zeilenlänge an `Present565` übergeben. Die Prüfung umfasst keine
Bildschirmaufnahme des SDL-Fensters.

Auf Baum `9290c482` ergab sich mit allen 28 Schaltern unter Xvfb
folgende Zahl erfolgreicher Rust-Aufrufe. Die vier Modi sind
[im Blitter beschrieben](../ja2-blit-ffi/README.md#bildübertragung).

| Lauf | Bereiche | Vollbild | Streifen | Ausgabe |
| --- | ---: | ---: | ---: | ---: |
| Postfach und Mausbegrenzung | 8.886 | 96 | 0 | 8.982 |
| Kaltladen dazu | 3.666 | 39 | 0 | 3.705 |
| Erster Sektor A9 | 8.279 | 101 | 0 | 8.380 |
| Kaltladen dazu | 3.970 | 41 | 0 | 4.011 |

Die Berichte `20261216T014600.118100Z` und `20261216T014728.381707Z`
umfassen die beiden Laderichtungen. Scrollstreifen sind hier nur im
nativen X11-Test belegt. Die isolierte Gegenprobe unter Sanitizern
akzeptierte 128 echte Übertragungen und erkannte 18 Abweichungen,
unter anderem Änderungen in übersprungenen Bereichen und eine doppelte
Übergabe. Quelltext und Ausgabe liegen unter
`.local-build/astra-frame-d9410271/proof/compare.cpp` und
`.local-build/astra-frame-d9410271/frame-observer-ok.log`.

## Ablauf des Bildaufbaus

[refresh_calls.h](refresh_calls.h) vergleicht bei `--rust-calls` jede
Entscheidung von `ja2_blt_video_refresh` mit der erwarteten Reihenfolge.
Der Beobachter ordnet jede Übertragung und jeden bestätigten Aufruf
von `Present565` dem laufenden Bild zu. Die Anzahl abgeschlossener
Folgen muss mit den erfolgreichen Ausgaben übereinstimmen.

Auf Baum `29a087b7` liefen mit allen 28 Schaltern unter Xvfb 9.029
Bildfolgen im Postfachlauf und 3.872 beim Kaltladen. Der A9-Lauf erreichte
8.248 und das anschließende Kaltladen 4.143 Folgen. Für diese 25.292 Bilder
führte Rust insgesamt 126.460 Schritte aus. Der Spielweg enthielt weder
eine erzwungene Aktualisierung im Spiel noch einen Scrollstreifen.
Beides samt Fehlerrücknahme deckt die [X11-Prüfung](../ja2-blit-ffi/README.md#ablauf-des-bildaufbaus)
ab. Die Spielberichte sind `20261216T015905.335378Z` und
`20261216T020026.566351Z`.

Die private Prüfung des Beobachters mit Sanitizern akzeptierte 220
zulässige Folgen und erkannte 8.396 Abweichungen. Dazu gehören die
Auslassung oder Verdoppelung eines Aufrufs, ein geändertes Ergebnis
und ein unvollständiges zweites Bild nach einer gültigen Ausgabe.
Belege liegen unter `.local-build/astra-refresh-9290c482/proof/compare.cpp`
und `.local-build/astra-refresh-9290c482/refresh-observer-ok.log`.

## Scrollen in A9

```sh
python3 -B rust/playtest.py gesamt --sector-scroll --sound
```

Dieser Lauf erweitert `--sector-cross`. Nach der Ankunft und Freigabe
der Steuerung drückt X11 die rechte Pfeiltaste. Der private
[Beobachter](scroll_probe.h) verfolgt die erste Rechtsbewegung vom
Öffnen der Overlays über `RenderStaticWorldRect` bis zur Ausgabe und
Bestätigung. Vor dem Abschließen der Overlays muss der Rückpuffer alle
sichtbaren Bytes des gerade gezeichneten Streifens enthalten. Sie müssen
sich vom vorherigen Inhalt des Rückpuffers unterscheiden. Nach dem Loslassen
wartet das Skript auf ein Bild ohne laufende oder vorgemerkte Bewegung
und ohne Scrollträgheit. Dann folgen Speichern, Laden und Kaltladen.

Ein anonymer Speicherpuffer übergibt die RGB565-Bytes des ersten Streifens
an den Vergleich. Der Bericht enthält nur die Maße und die Prüfsumme.
Auf Baum `29a087b7` wanderte der Mittelpunkt in beiden Varianten von
(785, 385) nach (795, 375). Alle 48.000 Bytes des 40 × 600 Pixel großen
Streifens waren gleich. Die SHA-256 lautet
`34e8d1a2cebfc3a20bbff3098cf7e807bc2af4eece31fec3f5d53d4a9d1ee6d9`.
Der Rust-Lauf erreichte zwei Scrollfolgen, vier Aufrufe von
`ja2_blt_scroll` und zwei Streifenkopien. Verglichen wird nur der erste
Streifen. Weitere Bewegungen bis zur verarbeiteten Tastenfreigabe können
zeitabhängig sein. Die Prüfung umfasst keine anderen Scrollrichtungen.

Der Debug-Vergleich unter Xvfb mit Tonausgabe und Aufrufzählern bestand
in 76,1 s. Der Bericht `20261216T020717.400528Z` ist unter
`.local-build/astra-a9scroll-29a087b7/auftraege.json` verzeichnet.
Die isolierte Kontrolle und acht gezielt fehlschlagende Varianten mit
eigenen Puffern und Sanitizern stehen im selben Ordner unter `proof/`.
Die Python-Helfer bestanden 45 Spieltests und 122 Paritätstests.

## Scrollrichtungen

Mit `--rust-calls` prüft der [Beobachter](world_calls.h) die fünf neuen
Rückgaben für [Projektion und Richtungswahl](../ja2-blit-ffi/README.md#scrollrichtungen).
Er leitet jeden tatsächlichen Rückruf einmal weiter und vergleicht die
Folge anschließend mit den Anfragen und den zurückgemeldeten Mittelpunkten.
Der Test mit `--sector-scroll` verlangt alle fünf Funktionen, darunter
eine reine Prüfung und eine Bewegung. Unabhängig davon bleibt der
[Bytevergleich des ersten Streifens](#scrollen-in-a9) aktiv.

Auf Baum `13638f42` erreichte der erste Rust-Prozess in A9 fünf Prüfungen,
zwei Bewegungen und zwei vorgemerkte Verschiebungen. Es gab 1.452
Umrechnungen in Bildschirm- und 346 in Zellkoordinaten. Alle 48.000
Bytes des ersten Streifens waren gleich. Mit dem Postfach erreichte
der erste Rust-Prozess 938 Umrechnungen in Bildschirmkoordinaten und
keine Bewegung. Das Kaltladen gelang in beiden Richtungen. Die beiden
Debug-Vergleiche unter Xvfb mit Tonausgabe dauerten 76,3 s in A9 und
77,2 s im Postfach. Berichte und private Gegenprobe liegen unter
`.local-build/astra-world-29a087b7/auftraege.json` und `proof/` im selben
Verzeichnis. Die Gegenprobe mit C++-Sanitizern akzeptierte 24.579
gültige Beobachtungen und erkannte 61.669 fehlerhafte.

## Kamerasteuerung

Der [Beobachter](motion_calls.h) vergleicht jeden Übergang der
[Kamerasteuerung](../ja2-blit-ffi/README.md#kamerasteuerung) mit den
Eingaben und der jeweils vorherigen Entscheidung. `--sector-scroll`
mit `--rust-calls` fordert das Vormerken, Verschieben und Anhalten
der Kamera. Die Richtungsprüfungen und Bewegungen müssen zu den
separat beobachteten Richtungsaufrufen passen.

Auf Baum `7ed3d108` lieferte Rust im ersten A9-Prozess 93 Entscheidungen.
Vier Richtungsprüfungen und drei Rücksetzungen des Schrittzeitgebers
führten einmal zum Vormerken und zweimal zur Bewegung. Die Kamera
hielt nach der Tastenfreigabe an. 48.000 Bytes des ersten Streifens
waren gleich. Beim Kaltladen durch Rust folgten 27 Entscheidungen ohne
Bewegung. Der Postfachlauf erreichte die Kamerasteuerung erwartungsgemäß
nicht. Die automatische Zielverfolgung und die Grenzfälle der
Beschleunigung sind in der nativen Matrix geprüft.

Beide Debug-Vergleiche unter Xvfb mit Tonausgabe und beidseitigem
Kaltladen bestanden in 76,5 s für A9 und 80,2 s für das Postfach.
Im ersten Versuch `20261216T024201.847009Z` meldete die reine
C++-Variante nach dem Dossierwechsel innerhalb von 30 s kein
Kontaktfenster. Dieser Versuch endete vor dem Sektor. Die Wiederholung
`20261216T024313.192499Z` bestand bei gleichem Quell- und Rust-Prüfwert.
Die Ursache der Zeitüberschreitung bleibt offen. Auftragskennungen
und Berichte sind unter `.local-build/astra-motion-13638f42/` verzeichnet.
Die separate Gegenprobe in `proof/` prüfte 120.032 Rust-Aufrufe und
erkannte alle 581.013 einzelnen Änderungen der Ausgabefelder.

## Sichtgrenzen

Der [Beobachter](camera_calls.h) prüft die fünf Rückgaben für die
[Sichtgrenzen](../ja2-blit-ffi/README.md#sichtgrenzen) vor der
Übernahme in C++. Er ordnet die Aufrufe der Geometrie, Dialogprüfung,
Grenzprüfung und Korrektur einander zu. Der separate Vergleich unter
ASan und UBSan in `.local-build/astra-apply-7ed3d108/proof/` prüfte
45.638 Rust-Aufrufe und erkannte 263.308 gezielte Änderungen an den
Ergebnissen. Er umfasst null bis vier aufeinanderfolgende Korrekturen.

Auf Baum `30ec5d9b` erreichte der erste Rust-Prozess in A9 13 Aufrufe
jeweils für Geometrie, Dialog und Grenzen. Zwölf Positionen kamen ohne
Korrektur aus, eine benötigte einen Korrekturschritt. Neunmal berechnete
Rust die zu veröffentlichende Mitte. Die 48.000 Bytes des ersten
Scrollstreifens waren gleich. Beim Kaltladen durch Rust folgten zwei
Übernahmen ohne Korrektur. Dialogablehnung und mehrere Korrekturen
pro Aufruf sind in der nativen Matrix belegt. Im Postfach wurden die
fünf Funktionen nicht aufgerufen.

Die beiden Debug-Vergleiche unter Xvfb mit Tonausgabe und beidseitigem
Kaltladen bestanden in 75,7 s für A9 und 81,2 s für das Postfach.
Aufträge und Berichte stehen in
`.local-build/astra-apply-7ed3d108/auftraege.json`.

## Kartenposition

Der [Beobachter](iso_calls.h) vergleicht alle Rückgabefelder der
[Kartenposition](../ja2-blit-ffi/README.md#kartenposition) einschließlich
der reservierten Bytes. Der erste Lauf mit `--sector-scroll --rust-calls`
muss die Mausposition sowohl neu berechnen als auch wiederverwenden.
Die Gegenprobe in `.local-build/astra-iso-30ec5d9b/proof/` prüfte
561.934 echte Rust-Aufrufe unter ASan und UBSan und erkannte alle
3.629.638 einzeln veränderten Rückgabefelder.

Auf Baum `571ba145` erreichte der erste Rust-Prozess in A9 28
Bildschirmabfragen und 150 Mausabfragen innerhalb sowie 39 außerhalb
des Bereichs. Von 518 Kartenfeldabfragen berechnete Rust 40 neu und
übernahm 478 aus dem Zwischenspeicher. Dazu kamen 266.787 absolute
Projektionen. Beim Kaltladen durch Rust folgten 54 Positionsabfragen,
neun Neuberechnungen, 117 Treffer und 127.846 absolute Projektionen.
Die relative Projektion und die absolute Rückrechnung sind nur in der
nativen Matrix belegt. Im Postfach lief keine der fünf neuen Funktionen.

Beide Debug-Vergleiche unter Xvfb mit Tonausgabe und beidseitigem
Kaltladen bestanden in 75,9 s für A9 und 76,6 s für das Postfach.
Die 48.000 Bytes des ersten Scrollstreifens waren gleich. Belege unter
`.local-build/astra-iso-30ec5d9b/auftraege.json`.

## Rastergeometrie

Der [Beobachter](grid_calls.h) prüft die sieben Rückgaben für die
[Rastergeometrie](../ja2-blit-ffi/README.md#rastergeometrie). Die
Gegenprobe in `.local-build/astra-grid-571ba145/proof/` prüfte 559.889
Aufrufe und erkannte alle 844.983 einzelnen Veränderungen unter
ASan und UBSan.

Auf Baum `76a31ac8` erreichte der erste Rust-Prozess in A9 10.083
Schrittberechnungen und 384.828 Richtungsindizes. Die 285.028
Positionsberechnungen umfassten 284.167 Feldkoordinaten, 714
Zellkoordinaten und 147 Zellmitten. Von 14.584 Abstandsberechnungen
entfielen 116 auf die Luftlinie, 4.368 auf ihr Quadrat, 7.308 auf
das Maximum und 2.792 auf die Summe. Hinzu kamen 18 Drehrichtungen
im Achterkreis. Beim Kaltladen durch Rust liefen dieselben fünf
Exporte. Im Postfach gab es in beiden Rust-Prozessen jeweils 25.600
Feldberechnungen.

Die direkte Randprüfung, die Entfernung in Zellkoordinaten, die
Drehrichtung im 32er-Kreis und die Zahl der Drehschritte sind
hier nur nativ belegt. Beide Debug-Vergleiche unter Xvfb mit Tonausgabe
und beidseitigem Kaltladen bestanden in 76,6 s für A9 und 78,6 s für
das Postfach. Belege unter `.local-build/astra-grid-571ba145/auftraege.json`.

Beim Kaltladen in A9 auf dem [XML-Referenzstand](../ja2-text-ffi/README.md#größen-und-ressourcen)
`01849932` erreichte Rust zusätzlich 96 Entfernungsberechnungen in
Zellkoordinaten und 50 Berechnungen der Drehschritte. Die direkte
Randprüfung und der 32er-Kreis blieben dort ohne Aufruf. Der Beleg
liegt im Bericht `20261216T032717.779596Z`.


## XML-Ladeablauf

Die Aufrufprobe prüft bei jedem Übergang von `ja2_text_xml_load`
Aktion, Größe, Rückgabe und die reservierten Bits. Außerdem zählt
sie die Starts einzeln nach Schema und die erfolgreichen bzw.
fehlgeschlagenen Schritte über alle Lader. Im englischen Profil auf
`97af50af` erreichte jeder der 13 Lader einmal die Schlussprüfung.
Die 143 Aufrufe pro Prozess stimmten in der neuen Kampagne und beim
Kaltladen sowohl im Postfachlauf `20261216T033823.529918Z` als auch
in A9 `20261216T033943.876114Z` überein. Das Spiel benötigte hier
keine Übersetzungsdateien. Dafür gibt es den gesonderten
[VFS-Vergleich](../ja2-text-ffi/README.md#ladeablauf-in-rust).


## Porträts und A.I.M.-Archiv

Mit `--rust-calls` erfasst der private Spieltest in beiden Varianten die
200 kleinen Porträts nach dem Lesen und das Archiv nach dem XML-Lader.
Vor dem folgenden Lader für Schwierigkeitsstufen erfasst er beide
Tabellen erneut. Je Zustand werden 1.600 Porträtbytes und 1.469.820
Archivbytes feldweise ohne Strukturpadding in einen anonymen Speicherpuffer
geschrieben. [Die Auswertung](xml_post.py) bildet aus den Eingabebytes
das erwartete Ergebnis und vergleicht alle vier Datenabschnitte direkt
zwischen den Prozessen. Die Daten bleiben im Arbeitsspeicher.
Der Rust-Zähler prüft beide Übergaben zusätzlich auf das richtige
Ergebnis und je einen Aufruf pro Prozess.

Auf `28556ade` bestätigten die acht Spielprozesse der Debug-Vergleiche
`20261216T034939.689629Z` für das Postfach und `20261216T035057.692855Z`
für A9 mit Ton und wechselseitigem Kaltladen jeweils dieselben
2.942.840 Bytes. 169 Porträtindizes wechselten auf 65.535. Die
28 belegten Archivzeilen standen schon am Anfang der Tabelle.
Ein tatsächliches Verschieben belegen die [nativen Fälle](../ja2-text-ffi/README.md#porträts-und-archiv-nach-dem-laden).


## Lückenhaftes A.I.M.-Archiv

```sh
python3 -B rust/playtest.py gesamt --mail-help --archive-mod --sound --jobs 3
```

`--archive-mod` schaltet die Aufrufprüfung ein. Die Probe schreibt
ausschließlich in das private Spielprofil. Unter `TableData/OldAIMArchive.xml`
stehen 28 selbst erzeugte Zeilen in umgekehrter Reihenfolge. Die Plätze
reichen von 2 bis 184 in Siebenerschritten und bis zum letzten gültigen
Platz 254. Vor der Verdichtung prüft der Spieltest alle Indizes,
Gesichts-IDs, Kurznamen, Namen und Biografien mit Umlaut. Damit fällt
auch ein versehentlich geladener Originalbestand gleicher Größe auf.

Im Debug-Lauf `20261216T035412.259287Z` auf Baum `28556ade` gelangten alle
28 Zeilen in aufsteigender Reihenfolge ihrer ursprünglichen Plätze
an den Anfang der Tabelle. Im Bereich ab Zeile 28 änderte sich bei
24 belegten Zeilen ausschließlich die Gesichts-ID auf −1. Die 2.942.840
Prüfbytes stimmten in beiden neuen Kampagnen und beim wechselseitigen
Kaltladen überein. Das Spiel erreichte das Postfach und die Karte.
Eine Anzeige der neuen Archivtexte im Laptop ist damit offen.
Der Test mit Xvfb und Ton dauerte 74,9 s. Auftragskennung und Bericht
stehen in `.local-build/astra-post-97af50af/mod-auftrag.json`.

## Sprachwahl beim Spielstart

`python3 -B rust/parity.py xml --milestone --vfs-reference` prüft
zwölf private Startprofile je Variante. Die reine C++-Referenz und das
Paar mit nur einem wechselnden Schalter durchlaufen den echten Start
bis `BindLanguageStrings`. Die Probe prüft dort die Sprachkennung, die
gebundene Meldungstabelle, die maximale Zahl der Kartenmeldungen und
das Dateipräfix. Sie beendet den Prozess vor der SDL-Initialisierung.

Auf `111db2da` stimmten alle acht Sprachvarianten sowie unbekannte,
fehlende, leere und zu lange Angaben überein. Ein nicht leerer Eintrag in
`Language.ini` gewann auch gegen die Kommandozeile, diese gegen `Ja2.ini`.
Der leere Eintrag ließ die vorherige Wahl stehen. Unbekannte Angaben
wählten Englisch mit dem Diagnosezweig. Gemischte Groß- und Kleinschreibung
und die sechs Zeilen für Chinesisch sind abgedeckt. Bei den übrigen
Sprachen waren es neun Zeilen. Der durchgehende Spielvergleich mit
Postfach, Sektor A9 und gegenseitigem Laden lief auf Englisch. Die
weiteren Sprachvarianten sind nur bis zur Textbindung belegt.

## Auflösung beim Spielstart

`python3 -B rust/parity.py viewport --milestone` vergleicht mit
[nativen Beobachtern](screen.cpp) die [43 Startprofile](screen.py)
für beide Stellungen von `P710_RUST_VIEWPORT`. Der Spielprozess liest
die private Konfiguration und erhält die entgegengesetzte Fenstereinstellung
über die Kommandozeile. Für randlose Varianten liefert die Probe festgelegte
Monitorgrenzen oder eine fehlgeschlagene Abfrage.

Auf `8ed0c582` erreichten je 37 Fälle die echte Funktion
`ConfigureNativeVideo`. Die neun globalen Werte vor und nach dem Aufruf,
die übergebenen Maße, Farbtiefe, Anzeigewahl, Fenstermodus und Skalierung
stimmten. Die übrigen sechs Fälle prüften die Diagnose, die noch gesetzte
Auflösungsstufe und das Ausbleiben nachgelagerter Aufrufe. In der
Rust-Variante kontrolliert die Probe zusätzlich Argumente und Anzahl
der Aufrufe für Skalierung und Auflösungswahl. Sie endet vor dem Öffnen
eines Fensters. Eine erfolgreiche randlose Ausgabe auf einem realen
Desktop bleibt offen.

In den beiden englischen Debug-Vergleichen mit Ton unter Xvfb
wählte Rust pro Prozess genau einmal die Vorgabe 4 für 1280 × 720.
Die randlose Skalierung wurde wie erwartet im Fenster nicht aufgerufen.
Der Postfachlauf mit gegenseitigem Laden benötigte 80,9 s und belegte
4407 und 2109 Aufrufe der Schleifenbedingung im Rust-Spiel und beim
Kaltladen. Der Vergleich in A9 mit Scrollen benötigte 76,8 s
und erreichte 6244 und 2088 Aufrufe. Die Anzahl hängt vom zeitlichen
Ablauf ab. Jeder Rückgabewert stimmte mit den übergebenen Zuständen
überein. Das Release-Spiel erreichte das Menü im Prüflauf von 13,2 s.
Die Berichte stehen in `.local-build/astra-screen-111db2da/auftraege.json`.

## Startoptionen und Anzeige

Mit `python3 -B rust/parity.py ini --milestone --vfs-reference`
vergleicht der Helfer die sechs VFS-Szenarien in drei Varianten und
die Bildschirmprofile in einem getrennten Spielpaar. Hier wechselt
nur `P710_RUST_INI`. Die [43 Auflösungsprofile](#auflösung-beim-spielstart)
werden um die beiden Standardkonfigurationen für Fenster und randlose
Darstellung sowie zwei ungültige 64-Bit-Werte ergänzt.

Auf Baum `f5b19a0b` erreichten je 39 Fälle die Videokonfiguration.
Acht Fehlerfälle bestätigten die Diagnose und die Aufrufgrenzen.
Die [Beobachter](option_probe.h) erfassten bei Rust die Reihenfolge und
Argumentpositionen, die belegten Verzeichnistypen und die Ergebnisse von
Fenstermodus, Monitor und Skalierungsfaktor. In drei Zusatzläufen
ersetzten sie jeweils eine der drei letzten Rückgaben. Die echten
Aufrufer verwendeten danach randlose Darstellung, den oberen Monitor
beziehungsweise die dreifache Fensterskalierung.

Die englischen Debug-Läufe unter Xvfb mit Ton wählten in jedem der vier
Rust-Prozesse drei Verzeichnisse für Profil, Einstellungen und temporäre
Dateien, eine Datenquelle und den Fenstermodus. Sie erreichten jeweils
genau einmal die Modus-, Monitor- und Skalierungsprüfung. Der Postfachlauf
mit gegenseitigem Laden dauerte 75,4 s, der Lauf mit Scrollen in A9
und gegenseitigem Laden 76,2 s. Der Release-Bau samt Menüprobe
benötigte 14,4 s. Die vier Berichte verzeichnet
`.local-build/astra-options-8ed0c582/auftraege.json`.

Der erste A9-Versuch `20261216T043200.994802Z` endete nach 50,9 s im
C++-Spiel. Nach dem geschlossenen A.I.M.-Kontakt fehlte innerhalb von
30 s das erste `aim_back`. Die Wiederholung `20261216T043318.881830Z`
bestand mit identischen Engine- und Rust-Prüfsummen und identischen
Original- und Prüfprogrammen beider Varianten. Die Ursache bleibt offen.
Der gesonderte Beleg liegt in `.local-build/astra-options-8ed0c582/fehlversuch.json`.

## VFS-Profilaufbau

Die [sechs INI-Fälle](ini_vfs.py) prüfen auf Baum `40950be5`
die Einbindung in einer reinen C++-Referenz und mit Rust-SLF bei
aus- und eingeschaltetem `P710_RUST_INI`. Alle drei geben je Fall
dieselben 204 Ergebnisse aus. Der [Spieltreiber](ini_vfs.cpp)
prüft unmittelbar nach dem Einbinden die Exklusivmarkierungen von
`Temp`, `Maps/Temp` und `ShadeTables` ohne fehlende Orte anzulegen.

| Fall | Profilübergänge | Virtuelle Namen | Schreibprofil |
| --- | ---: | ---: | --- |
| basis | 10 | 6 | automatisch ergänzt |
| mod | 12 | 6 | explizit |
| archiv, lose, profil, geteilt | je 15 | je 9 | explizit |

Der [Beobachter](mount_calls.h) vergleicht jede Aktion und das Flag für
das Schreibprofil mit einer eigenen Tabelle. Im [englischen Spiel](../ja2-ini-ffi/README.md#vfs-profilaufbau)
erreichte jeder erfasste Rust-Prozess 39 Übergänge für eine
Konfigurationsdatei, vier Leseprofile mit 25 Speicherorten und ein
Schreibprofil. Alle 76 virtuellen Namen pro Prozess wurden geprüft.
Der Postfachlauf mit gegenseitigem Laden dauerte 74,6 s und der
Durchlauf mit Scrollen in A9 und gegenseitigem Laden 76,2 s. Beide
verwendeten Debug-Programme mit Ton unter Xvfb und schalteten die
Zeitmessung im Spiel aus. Der Release-Bau mit Menüprobe dauerte
13,1 s. Die vier Berichte verzeichnet
`.local-build/astra-mount-f5b19a0b/auftraege.json`.

## Plattformdienste

Der [Beobachter](platform_calls.h) vergleicht jeden Schritt beim Starten
und Beenden des Spiels mit der aktuellen Abfrage und ihrer erwarteten
Fortsetzung. Auf Baum `9140a74b` prüften zwei englische Debug-Abläufe unter
Xvfb mit Ton je 64 Übergänge pro Rust-Prozess. Jeder Ablauf umfasst den
Kampagnenstart, eigene Spielstände und das Kaltladen in beide Richtungen.
Die [Komponentenprüfung](../ja2-platform-ffi/README.md#vergleich) wechselt nur
`P710_RUST_PLATFORM`. Im Spielvergleich wechseln alle 29 Schalter.

| Szene | Bericht | Gesamtdauer | Rust-Prozesse |
| --- | --- | ---: | ---: |
| Postfach mit Mausbegrenzung | `20261216T050008.011388Z` | 89,4 s | 2 |
| Sektor A9 mit Scrollen | `20261216T050145.469164Z` | 76,1 s | 2 |
| Strategische Karte ohne Ton | `20261216T050337.784911Z` | 27,5 s | 1 |

Der dritte Lauf mit `python3 -B rust/playtest.py gesamt --rust-calls`
belegt das Abschalten der Tonausgabe als zusätzlichen Übergang unter insgesamt 65.
Bei keinem dieser Starts waren eine erzwungene Strukturdatei, der
XML-Textimport oder die erneute Einrichtung der Spieluhr aktiv. Dafür
liegen Komponentenprüfungen vor. Die Zeiten betreffen die Prüfläufe
mit ausgeschalteter Spielzeitmessung. Der Release-Bau samt Menüprobe
dauerte 15,0 s. Die fünf Aufträge und Berichte verzeichnet
`.local-build/astra-platform-40950be5/auftraege.json`.


## Hauptprogramm

Auf `899ca1ee` prüft [platform_calls.h](platform_calls.h) mit
`--rust-calls` auch jeden Übergang des [Hauptprogramms](../ja2-platform-ffi/README.md#hauptprogramm-und-spielschleife).
Beim englischen Start werden die Verzeichnisse geprüft, die Plattform
gestartet und das Startbild ausgewählt. Danach muss zu jedem Eintritt
in die äußere Schleife genau eine Abfrage des Fensterzustands gehören.
Beim Beenden werden die Dienste abgeschaltet, das Arbeitsverzeichnis
wiederhergestellt und der Erfolg gemeldet. Die folgenden Zähler stammen
aus den Rust-Spielprozessen bei eingeschaltetem Ton unter Xvfb im Debug-Bau.

| Spielweg und Bericht | Eintritte | Beim Laden des C++-Spielstands in Rust | Laufzeit der Prüfung |
| --- | ---: | ---: | ---: |
| Postfach und Mausbegrenzung `20261216T051927.792898Z` | 4.269 | 2.296 | 83,7 s |
| Sektor A9 mit Scrollen `20261216T052107.174712Z` | 6.188 | 2.074 | 76,7 s |

In allen vier Fällen endete die Schleife bei der Prüfung nach dem
Abholen der Ereignisse. Der reguläre Austritt am Schleifenkopf ist
im Komponententest abgedeckt. Die Zahl der Schleifeneintritte ist
kein Maß für die Zahl dargestellter Bilder. Der Sektorlauf erreichte
378 von 498 Exporten. Gegenüber dem früheren Lauf auf `9140a74b`
kam `ja2_platform_main` hinzu. `ja2_audio_evict` und
`ja2_laptop_noise_frame` wurden diesmal nicht aufgerufen.
Die Release-Prüfung mit Menü dauerte 14,2 s. Die vier Aufträge mit
ihren Berichtspfaden stehen in
`.local-build/astra-runtime-9140a74b/auftraege.json`.


## Bildschirmwechsel

Mit `--rust-calls` prüft [platform_calls.h](platform_calls.h) alle
sechs [Bildschirmentscheidungen](../ja2-platform-ffi/README.md#bildschirmwechsel).
Der unabhängige Zähler am Einstieg von `GameLoop` muss der Zahl der
Prüfungen vor und nach dem Bildschirmhandler entsprechen. Zu jedem
Wechsel vor oder nach dem Handler gehört je eine Entscheidung über Hilfe,
Regengeräusch und Umgebungston. Auf `29427c5a` ergaben sich mit Ton unter
Xvfb im Debug-Bau folgende Werte in den vier Rust-Spielprozessen.

| Spielweg | `GameLoop` | Vor dem Handler | Nach dem Handler | Karte verlassen | Laptop verlassen | Umgebungston starten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Postfach | 4.143 | 14 | 18 | 8 | 3 | 0 |
| Kaltladen zur Karte | 2.143 | 3 | 7 | 1 | 0 | 0 |
| Sektor A9 | 6.181 | 9 | 10 | 1 | 2 | 4 |
| Kaltladen im Sektor | 2.075 | 3 | 6 | 0 | 0 | 2 |

Die Spalten vor und nach dem Handler zählen tatsächliche
Wechselentscheidungen. Die Tonspalte erfasst den Auftrag zum Start.
Kein Lauf erreichte den Stopp eines aktiven Regengeräuschs oder
Umgebungstons. Dafür gibt es den Komponentenvergleich. Die Läufe
`20261216T053102.799049Z` und `20261216T053235.636835Z` dauerten
83,8 und 76,2 s. Die Release-Prüfung mit Menü dauerte 15,5 s.
Die vier Aufträge stehen in `.local-build/astra-loop-899ca1ee/auftraege.json`.


## Ein- und Ausblenden

Bei `--rust-calls` bindet der private Link in **beiden** Varianten
den [Bildbeobachter](fade_probe.h) ein. Dieser erfasst am echten
`FadeScreenHandle` jede Wiederholung ohne Fortschritt, die Zähler vor
und nach jedem Bild, die Zahl der Schritte und den Zielbildschirm.
Die Einblendung muss mit dem vollständigen sichtbaren Inhalt der
gesicherten Fläche enden. Bei der Ausblendung müssen alle
RGB565-Pixel schwarz sein. Der Vergleich prüft auch das unveränderte
Zeilenende des letzten Schritts. Die Bilder bleiben im Speicher
des jeweiligen Spiels. Nur Zahlen gelangen in den Bericht.

Auf `9ffc9644` stimmten die Reihenfolge der Übergänge, die Zielbildschirme
und die Schrittzahlen zwischen C++ und Rust überein. Je Variante
ergaben sich die folgenden Werte im Debug-Bau unter Xvfb mit Ton.

| Spielweg | Ein | Aus | Bildschritte | Sichtbare Abschlussbytes | Paddingbytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Postfach | 3 | 4 | 71 | 12.902.400 | 40.320 |
| Kaltladen zur Karte | 1 | 1 | 20 | 3.686.400 | 11.520 |
| Sektor A9 | 2 | 2 | 40 | 7.372.800 | 23.040 |
| Kaltladen im Sektor | 1 | 1 | 20 | 3.686.400 | 11.520 |

Alle 15 Übergänge erreichten die [Rust-Funktionen](../ja2-platform-ffi/README.md#ein--und-ausblenden)
im Rust-Spiel. In A9 meldete eine Einblendung auch ohne registrierten
Rückruf Erfolg. Bei allen übrigen Abschlüssen gab es einen Rückruf.
Die Anzahl der Warteaufrufe darf abweichen. Die Pixel der Zwischenbilder
wurden im Spiel nicht verglichen. Die Laufzeiten der Prüfungen ohne
Leistungsmessung betrugen 77,9 s für `20261216T054534.827345Z`
und 77,3 s für `20261216T054715.860359Z`. Der Release-Bau mit
Menüprüfung dauerte 14,7 s. Alle vier Berichte verzeichnet
`.local-build/astra-fade-29427c5a/auftraege.json`.

## Auswahl der Ladebilder

Mit `--rust-calls` bindet der private Spiellink für beide Varianten den
[Beobachter](loading_probe.h) ein. Er verfolgt die echte Kennung,
die Dateisuche, das Anlegen der Fläche und den anschließenden
`BltStretchVideoSurface` zum Framebuffer. Er prüft die acht
Paddingbytes je Zeile vor und nach der Ausgabe. Der [Vergleich](loading.py)
liest aus einem anonymen Speicherobjekt die Sektoren, Kennungen,
abgefragten Namen, Treffer und alle sichtbaren RGB565-Bytes.
Diese Daten werden zwischen den Varianten byteweise verglichen.
Die Prüfberichte speichern davon nur Zähler.

```sh
python3 -B rust/playtest.py gesamt --sector-scroll --rust-calls --sound --jobs 3
python3 -B rust/playtest.py gesamt --fixed-loading --sound --jobs 3
```

Der zweite Lauf aktiviert `--sector-cross` und `--rust-calls`.
Er setzt nur in seinen privaten Profilen
`USE_EXTERNALIZED_LOADSCREENS = FALSE` zusätzlich zu den üblichen
Einstellungen für die Anwerbung. Bei den Kaltstarts stammen die
Spielstände jeweils vom anderen Backend.

Auf `878c7c18` stimmten im englischen Debug-Spiel unter Xvfb pro
Variante folgende Werte überein. Jede Zeile enthält einen Kampagnenstart
mit eigener Speicherung und Ladung sowie den Kaltstart mit Import.

| Ablauf | Bericht | Bilder | Dateiprüfungen | Sichtbare Bytes | Dauer |
|---|---|---:|---:|---:|---:|
| Postfach mit Hilfe | `20261216T061454.669878Z` | 4 | 4 | 7.372.800 | 87,8 s |
| A9 mit Scrollen | `20261216T061634.443823Z` | 3 | 132 | 5.529.600 | 77,9 s |
| A9 mit festen Bildern | `20261216T061827.444015Z` | 3 | 3 | 5.529.600 | 76,2 s |

Der externe Weg führte zum Startbild und zweimal zum Tagesfeld
aus XML. Der Suchhelfer wählte in allen drei Fällen die letzte
STI-Datei. Der Festbildweg benötigte keine Kandidatenabfrage.
Alternativbilder, Nacht, Lua und fehlende Dateien sind
hier nur im Komponententest belegt. Der Bildvergleich endet direkt
nach der Ausgabe auf den Framebuffer, vor späteren Überlagerungen.
Die Zeiten sind Laufzeiten des Testablaufs ohne Leistungsmessung.

Der Release-Start bis zum Menü dauerte im Prüfablauf 15,2 s.
Alle fünf Aufträge stehen in
`.local-build/astra-loading-9ffc9644/auftraege.json`. Beim Festbildlauf
war die Konsolenausgabe in Scientific Computing nicht abrufbar.
Der Auftragsstatus, das lokale Ereignisprotokoll und der Bericht
mit den Vergleichen waren verfügbar.

## Ausgabe der Ladebilder

Der [Beobachter](loading_probe.h) erfasst seit Baum `366e2af7`
zusätzlich die echten Bildmaße, das globale Seitenverhältnis als
32-Bit-Muster, den Skalierungsmodus und das Zielrechteck. Der
[Auswerter](loading.py) rechnet die Zwischenschritte unabhängig
nach. Außerdem muss der vollständige Quellbereich an den Framebuffer
gehen. Auf Rust-Seite gehören zu jeder erfolgreichen Ausgabe genau
sechs Ablaufentscheidungen, ein Seitenverhältnis und ein Zielrechteck.

Mit `--loading-stretch 0`, `1` oder `2` setzt der Helfer die
Skalierungsoption im privaten A9-Profil. Der Parameter aktiviert
`--sector-cross` und `--rust-calls`. Die beiden zusätzlichen Läufe
neben Postfach und A9 mit Scrollen waren

```sh
python3 -B rust/playtest.py gesamt --loading-stretch 0 --sound --jobs 3
python3 -B rust/playtest.py gesamt --fixed-loading --loading-stretch 2 --sound --jobs 3
```

| Ablauf mit Import | Bericht | Modus | Bilder je Variante | Linke Kante | Dauer |
|---|---|---:|---:|---:|---:|
| Postfach | `20261216T062641.469523Z` | 1 | 4 | 160 | 84,9 s |
| A9 mit Scrollen | `20261216T062817.751622Z` | 1 | 3 | 160 | 76,8 s |
| A9 ohne Seitenverhältniskorrektur | `20261216T063004.663417Z` | 0 | 3 | 0 | 78,7 s |
| A9 mit festen Ladebildern | `20261216T063129.551976Z` | 2 | 3 | 0 | 76,5 s |

In den englischen Debug-Läufen unter Xvfb stimmten je Variante
23.961.600 sichtbare Bytes und alle Zielrechtecke überein. Die Bilder
in Modus 2 erforderten keine Beschneidung. Der Zweig für breitere
Quellen und die Fehleranzeigen sind nur im Komponententest geprüft.
Der Release-Ablauf mit Menütest dauerte 15,5 s. Es gab keine
Leistungsmessung. Alle sechs Berichte stehen in
`.local-build/astra-render-878c7c18/auftraege.json`. Für die beiden
Zusatzläufe fehlte der Konsolenabruf in Scientific Computing.
Auftragsstatus und lokale Projektberichte wurden abgeglichen.


## Fortschrittsbalken

Mit `--rust-calls` überwacht der [Beobachter](progress_probe.h)
in beiden Varianten das Anlegen, Füllen und Löschen der Ladebalken.
Er prüft die Farbe jedes gefüllten Pixels direkt im Bildspeicher,
bevor die Bildausgabe weitere Elemente darüberzeichnet.
Der [Auswerter](progress.py) berechnet die erwarteten Füllgrenzen
und die letzte Prozentangabe unabhängig neu. Er vergleicht
die Werte bitgenau und trennt das Kaltladen vom ersten Start.
Die Anzahl der Musikabfragen hängt von der verstrichenen Zeit ab.
Pro Rust-Lauf muss jede positive Entscheidung zu einem echten
Aufruf führen. Der Vergleich der beiden Varianten lässt nur
diesen zeitabhängigen Zähler aus.

Für den Zusatzlauf auf `14f795f7` gilt

```sh
python3 -B rust/playtest.py gesamt --fixed-loading --loading-stretch 0 --sound --jobs 3
```

| Ablauf mit Import | Bericht | Füllaufrufe je Variante | Geprüfte Bytes | Linke Kante | Dauer |
|---|---|---:|---:|---:|---:|
| Postfach | `20261216T064718.379239Z` | 6.416 | 35.566.848 | 403 | 89,3 s |
| A9 mit Scrollen | `20261216T064900.400218Z` | 3.881 | 25.227.408 | 403 | 77,5 s |
| A9 mit festen Ladebildern in voller Breite | `20261216T065051.143957Z` | 3.881 | 33.634.080 | 324 | 77,2 s |

Die englischen Debug-Läufe unter Xvfb prüften rahmenlose Balken
im Hauptbildspeicher. Die Titellage ist nur im Komponententest
belegt. Die Menüprüfung im Release-Ablauf dauerte zusammen mit dem
Build 15,9 s. Dies sind Laufzeiten der Prüfungen. Die fünf Berichte
stehen in `.local-build/astra-progress-366e2af7/auftraege.json`.
Für den Zusatzlauf fehlte der Konsolenabruf in Scientific Computing.
Status und lokaler Projektbericht stimmen überein.


## Ladehinweise aus einem privaten Profil

```sh
python3 -B rust/playtest.py gesamt --hint-mod --fixed-loading --sound --jobs 3
```

`--hint-mod` legt 16 zulässige Einträge mit identischem eigenem Text
im privaten Profil an. Der Zufallsaufruf im Spiel bleibt bestehen.
Die zusätzliche Wartezeit für das Lesen der Hinweise ist dort null.
Der [Beobachter](progress_probe.h) prüft den Zeiger auf die gewählte
Tabellenzeile, deren Text, das Anzeigeflag und den echten Aufruf von
`DisplayWrappedString`. Die erste Ausgabe pro Prozess wird außerdem
im Bildspeicher geprüft. Der [Vergleich](loading.py) umfasst die
32 Zeilen ab y = 570 mit je 81.920 Bytes vor und nach dem Aufruf.
Die Bildbytes bleiben im Arbeitsspeicher. Erzeugte Texte und zufällig
gewählte Indizes erscheinen nicht in den Berichten.

Auf `e1106621` stimmten in A9 die 106 Ausgaben des ersten Laufs
und 86 Ausgaben beim wechselseitigen Kaltladen überein. Jede erste
Ausgabe änderte 605 Pixel. Der Test belegt die Anzeige des eigenen
Textes. Er trifft keine Aussage über die Auswahlverteilung, leere
Listen oder das Logbuch. Rahmen und Hintergrundfarben sind im
Komponententest geprüft.

| Ablauf unter Xvfb mit Import | Bericht | Rust-Zeichenbefehle einschließlich Stopp | Dauer |
|---|---|---:|---:|
| A9 mit eigenen Hinweisen | `20261216T070008.836406Z` | 19.600 | 81,1 s |
| Postfach | `20261216T070417.923517Z` | 32.340 | 84,8 s |
| A9 mit Scrollen | `20261216T070549.143412Z` | 19.600 | 77,5 s |

Die englischen Debug-Läufe und der Release-Build mit Menüprüfung
(15,1 s) sind in `.local-build/astra-panel-14f795f7/auftraege.json`
erfasst. Die Dauer enthält den Prüfaufwand.

## Eingaben im Hauptmenü

```sh
python3 -B rust/playtest.py gesamt --mail-help --laptop-clip --rust-calls --sound
python3 -B rust/playtest.py gesamt --mail-help --menu-click --sound
```

Der erste Lauf nutzt N für den Neustart und C für den Ladebildschirm.
Der zweite ermittelt die Knopfmitten aus den aktiven Mausregionen und
klickt darauf. Beide Varianten laden in neuen Profilen den Spielstand
der jeweils anderen Seite. Der [Beobachter](menu_probe.h) erfasst auf
beiden Seiten die Änderungen des Startbildzählers, die erste Zeichnung,
die verfügbaren Schaltflächen und den Zielzustand. Die [Prüfung](menu.py)
vergleicht die stabilen Felder und die tatsächlichen Rust-Aufrufe je Lauf.
Wartezeit und Anzahl offener Menübilder dürfen zwischen den Prozessen
abweichen. Der sichtbare Menüinhalt wird zusätzlich über den Bildhash geprüft.

Auf `160a3329` lagen die Knopfmitten bei (640, 326) und (640, 400).
Beim ersten Start war Laden gesperrt, beim Kaltladen freigegeben.
Pro Rust-Prozess kamen 19 Dienstentscheidungen und entweder zwei
Tastenereignisse oder genau ein Drücken und Loslassen an. Die Bewegung
über die Schaltfläche übernimmt der allgemeine GUI-Handler. Der erste
Aufbau erfolgt in `jascreens.cpp`. Zwei Vorproben korrigierten diese
Annahmen im Beobachter und Auswerter. Der Produktionscode blieb gleich.
Die Debug-Vergleiche mit Xvfb dauerten 83,0 s mit Tastatur und 75,9 s
mit Mausklick. Beide Zeiten umfassen den Prüfablauf ohne Leistungsmessung.

Der erste A9-Vergleich `20261216T072946.416565Z` blieb im Rust-Spiel
nach dem Wechsel von Mitglied 41 zurück zu 40 im A.I.M.-Dossier stehen.
Nach D fehlte die erwartete Rückkehr zu 41 innerhalb von 30 Sekunden.
Die Wiederholung `20261216T073123.883718Z` mit identischen Quell-,
Programm- und Beobachterprüfsummen bestand einschließlich Kaltladen
in 77,2 s. Die Ursache des Aussetzers ist ungeklärt.
Die lokalen Dateien `.local-build/astra-menu-e1106621/fehlversuch.json`
und `auftraege.json` verknüpfen die Läufe mit ihren Prüfberichten.
Für die Mausprobe `20261216T072425.736455Z` war das Konsolenprotokoll
von Scientific Computing beim abschließenden Abruf nicht verfügbar.
Auftragsstatus, Projektbericht und vier Einzelprotokolle sind vorhanden.

## Eingabediagnose bei A.I.M.

Die privaten Spieltests mit `--ledger`, darunter `--sector-scroll`,
erfassen die Entnahme der fünf Navigationsbefehle D, A, E, Q und M.
Der [Beobachter](aim_input.h) markiert beim Aufruf der A.I.M.-Seiten
den aktiven Empfänger. Die Originalfunktion läuft genau einmal.
Bis zu 128 Zeilen werden im privaten Profil mit jeder Entnahme
geschrieben. Ein abgebrochener Lauf zeigt die letzten acht geprüften
Zeilen im zugehörigen Spielprotokoll. Erfolgreiche Starts speichern
sie als `aim_eingaben` im jeweiligen Einzelbericht. Eingabetexte,
andere Tasten und allgemeine Tastencodes werden nicht aufgezeichnet.

| Spalte | Bedeutung |
| --- | --- |
| 1 | Schleifenzähler |
| 2 | 1 für Drücken, 2 für Loslassen und 3 für Wiederholung |
| 3 | 1 weiter, 2 zurück, 3 Kontakt, 4 verlassen, 5 Mitglieder |
| 4 | 1 Startseite, 2 Sortierung, 3 Porträts, 4 Dossier, 0 außerhalb der vier Aufrufer |
| 5–7 | Laptopmodus, Index in der Mitgliederliste, Gesprächszustand |
| 8 | Bits 1 für Laden, 2 Vergrößern, 4 Verkleinern, 8 Lesezeichen, 16 Verlassen, 32 neue Post |

Die A9-Probe `20261216T073722.961412Z` auf `160a3329` dauerte 76,3 s.
In jedem der beiden Kampagnenstarts stimmten die 28 Entnahmen bis auf
die Schleifenzähler überein. Das Dossier erhielt D bei Index 40 und
A bei Index 41. Auch Speichern und Kaltladen gelangen. Der Lauf
reproduzierte den früheren Aussetzer nicht. Die Diagnose wiederholt
keine Eingaben und ändert kein Zeitlimit. Der Berichtsindex liegt
unter `.local-build/astra-aim-input-160a3329/auftraege.json`.

## Verschobene Menüschaltflächen

```sh
python3 -B rust/playtest.py gesamt --mail-help --menu-layout --sound
```

Der [Test](menu.py) schaltet die Mausklicks und die Aufrufprüfung ein.
Er ändert nur `MainMenuX`, `MainMenuY` und `MainMenuYSpace` in einer
privaten Kopie von `LayoutMainMenu.xml`. Bei 1.280 × 720 ändern sich
Ausgangspunkt und vertikaler Abstand von (640, 315, 37) auf (526, 229, 49).
Die Mitte der Starttaste liegt bei (526, 240), die der Ladetaste bei
(526, 338). Der [Beobachter](widget_probe.h) erfasst die Mausmaske,
die sechs Schaltflächen, die Hintergrundwiederherstellung und den Abbau.
Der Vergleich berücksichtigt die tatsächliche Zahl offener Menübilder
jedes Laufs. Alle sechs Wiederherstellungen je Bild müssen gelingen.

Auf `bc9161b2` bestand der Lauf `20261216T075401.715197Z` in 74,6 s.
Beim Rust-Start und beim Laden des C++-Spielstands gelangen jeweils
3.624 und 3.714 Wiederherstellungen. Beide C++-Läufe erreichten dieselben
Schaltflächenpositionen und Ziele. Für diese Probe war das Konsolenprotokoll
von Scientific Computing beim Abruf nicht verfügbar. Auftragsstatus,
lokaler Projektbericht und vier Einzelberichte sind geprüft. Der
[Standardweg](#eingaben-im-hauptmenü) mit Tasten dauerte 82,6 s,
die A9-Probe einschließlich Kaltladen 80,3 s. Alle fünf Aufträge stehen
in `.local-build/astra-widget-160a3329/auftraege.json`.

## Start mit und ohne Intro

```sh
python3 -B rust/playtest.py gesamt --mail-help --laptop-clip --rust-calls --sound
python3 -B rust/playtest.py gesamt --mail-help --intro --sound
```

Der [Beobachter](intro_probe.h) erfasst vor und nach jedem Start-, Intro-
und Lua-Aufruf die Argumente, den Zielbildschirm, die Flags, den Modus
und die Medienkennung. Direkt aufeinanderfolgende Wiedergabeschritte
ohne Zustandsänderung und ohne weiteren Lua-Aufruf werden mitgezählt.
Der [Vergleich](intro.py) verlangt die genaue Folge der Zustandswechsel
und prüft die Rust-Aufrufe gegen die tatsächliche Bildzahl des jeweiligen
Laufs. Beim Kaltladen entfällt der Intro-Eintritt einer neuen Kampagne.

Auf `963fe28a` dauerte der Standardlauf `20261216T081034.259652Z`
80,4 s. Mit `PLAY_INTRO = 0` übergab die Engine nach dem ersten
Lua-Ausstieg die fehlende Medienkennung an die nächste Abfrage und
forderte den Ausstieg ein zweites Mal an. Beim Kampagnenstart wurden
acht Lua-Aufrufe, beim Kaltladen vier beobachtet. Beide Wege erreichten
die Karte. Die separate A9-Probe dauerte 76,4 s.

`--intro` aktiviert die Aufrufprüfung und ändert nur den Wert
`PLAY_INTRO` in der privaten `Ja2.ini`. Nach dem ersten aktiven Bild
jedes Intros sendet der Test Escape an das Spielfenster. Im Lauf
`20261216T081343.310717Z` (74,1 s) wählte Lua im englischen Profil
die Medienkennungen 9 und 0. Es gab sechs Lua-Aufrufe beim Kampagnenstart
und drei beim Kaltladen. Rust verarbeitete 87 und 45 Intro-Bilder,
C++ 89 und 44. Die Zustandsfolgen stimmten überein. Je Eintritt erreichte
ein Tastenpaar den Rust-Eingabepfad. Das Konsolenprotokoll von Scientific
Computing war beim Abruf nicht verfügbar. Auftragsstatus, Projektbericht
und vier Einzelberichte sind geprüft.

Die Vorprobe `20261216T080036.477815Z` ohne Escape überschritt im ersten
C++-Spiel nach der Kampagnenbestätigung das Wartefenster von 30 s.
Den [vollständigen Start](#beide-startvideos-bis-zum-ende) prüft
der spätere Lauf getrennt vom Kampagnenfilm. Der Abspann bleibt offen. Die lokalen Dateien `.local-build/astra-intro-bc9161b2/fehlversuch.json`
und `auftraege.json` verknüpfen die Aufträge und die Berichte.

## Startbilder im Bildspeicher

Die [beiden Intro-Läufe](#start-mit-und-ohne-intro) prüfen auch den
Startbildspeicher. Der [Beobachter](splash_probe.h) kopiert jede Fläche
innerhalb des echten Aufrufers vor der Weitergabe an `RefreshScreen`.
Version 3 des Ladebildprotokolls enthält zuerst die schwarze Fläche
und dann die Logoausgaben. Die Flächen bleiben im Arbeitsspeicher.
Der [Vergleich](splash.py) prüft Größe, Reihenfolge, leere Zeilenenden
und die wiederholte Ausgabe. Der [Ladebildtest](loading.py) vergleicht
zusätzlich die gesamten Daten von C++ und Rust bytegenau.

| Englisches Profil auf `849a345b` | Logoausgaben je Prozess | Prüfbytes mit Padding | Davon Padding | Dauer |
| --- | ---: | ---: | ---: | ---: |
| Standard, Postfach und Mausbegrenzung | 2 | 5.546.880 | 17.280 | 80,9 s |
| Standard, Sektor A9 | 2 | 5.546.880 | 17.280 | 77,9 s |
| Aktiviertes Intro mit Escape und Postfach | 1 | 3.697.920 | 11.520 | 87,2 s |

Jeder Lauf enthält vier Starts einschließlich Kaltladen in beide
Richtungen. Rust wählte jeweils die erste Grafik. Die Ersatzgrafik und
andere Sprachen sind in diesem Spielweg ungeprüft. Für den Intro-Lauf
`20261216T081657.780681Z` fehlte beim erneuten Abruf das Konsolenprotokoll
von Scientific Computing. Status, Projektbericht und vier Einzelberichte
sind geprüft. Der Index steht in `.local-build/astra-splash-963fe28a/auftraege.json`.


## Videodienste

Die [Intro-Probe](#start-mit-und-ohne-intro) beobachtet auch die
[Aufrufe der Decoder](player_probe.h). Der [Auswerter](player.py)
prüft pro Folge die Reihenfolge, die Größe bei der Initialisierung,
Bildposition und Abspielflags. Der Beobachter verlangt beim Schließen
denselben Zeiger wie beim Öffnen. Die Anzahl der Statusabfragen muss
jeweils zu den durchlaufenen Intro-Bildern desselben Prozesses passen.

Auf `a3bce644` dauerten die Läufe mit abgeschaltetem Intro 81,5 s für
das Postfach und 77,6 s für A9. In beiden Fällen wurden die Dienste
beendet, ohne ein Video zu öffnen. Im Lauf `20261216T083751.526059Z`
mit eingeschaltetem Intro (75,9 s) scheiterte zuerst der Bink-Versuch.
SMK öffnete im Anschluss bei (320, 120). Die Kampagnenstarts mit zwei
Videos ergaben 43 und 48 Statusabfragen in C++ und 43 und 42 in Rust.
Beim Kaltladen waren es 42 in C++ und 43 in Rust. Alle sechs Videos
wurden per Escape geschlossen. Der [spätere Lauf](#beide-startvideos-bis-zum-ende)
ergänzt das reguläre Ende der beiden Startvideos. Den erfolgreichen
Start des zweiten Dienstes belegt die [AVI-Probe](#bink-dienst-mit-avi-testfilmen).

Beim ersten Vorversuch wurde die private Prüfeinheit hinter dem
Videoarchiv gelinkt. Der korrigierte Prüflink bindet sie vor dem Archiv
ein. Beim endgültigen Intro-Lauf war das Konsolenprotokoll von Scientific
Computing nicht abrufbar. Auftragsstatus, Projektbericht und vier
Einzelberichte sind geprüft. Index unter
`.local-build/astra-player-849a345b/auftraege.json`.


## Tonspuren im Intro

```sh
python3 -B rust/playtest.py gesamt --intro --mail-help --sound
python3 -B rust/playtest.py gesamt --intro --mail-help
```

Der [Beobachter](smk_probe.h) sammelt die von libsmacker gelieferten
Tonstücke spurweise im RAM. Vor jedem Aufruf von `SoundPlayFromBuffer`
prüft er den vollständigen PCM-Inhalt, den WAV-Kopf und die Tonparameter.
Der [Auswerter](smkaudio.py) prüft die Spurfolge, die Zugriffe des
Decoders und die Rückgabe des Sounddienstes. Alle Tonbytes durchlaufen
den anonymen Speicher für die [Bildprüfung](loading.py). Sie werden
zwischen den Prozessen verglichen und bleiben außerhalb der Protokolle.

| Englisches Profil auf `37639e5e` | Bilder im Audiolauf | PCM-Abrufe | PCM-Bytes | Mit WAV-Kopf |
| --- | ---: | ---: | ---: | ---: |
| Erster Film, auch beim Kaltladen | 486 | 456 | 2.857.328 | 2.857.372 |
| Zweiter Film bei neuer Kampagne | 187 | 172 | 2.198.828 | 2.198.872 |

Beide Filme verwenden jeweils Spur 0 mit 44.100 Hz, 16 Bit und zwei
Kanälen. Mit Ton (74,9 s) startete jede Spur über den SDL-Dummy-Treiber.
Ohne Ton (75,6 s) lehnte der Dienst jeden Aufruf wie erwartet ab.
Die Rust-Kampagne durchlief 2.030 Schritte und erzeugte zwei WAV-Köpfe.
Beim Kaltladen waren es 1.456 Schritte und ein Kopf. Mit abgeschaltetem
Intro blieben beide Aufrufzahlen in der Postfachprobe (80,5 s) und in
A9 (77,2 s) null. Die Vergleiche belegen die vollständige Aufbereitung
der Tonspuren bei per Escape beendeter Wiedergabe. Die hörbare Ausgabe
und weitere Tonspuren sind im Spiel ungeprüft.

Für die Läufe mit Ton `20261216T085044.119084Z` und ohne Ton
`20261216T085218.774688Z` fehlten die Konsolenprotokolle von Scientific
Computing. Auftragsstatus, Projektberichte und je vier Einzelberichte
sind geprüft. Der lokale Index liegt in
`.local-build/astra-smkaudio-a3bce644/auftraege.json`.

## Beide Startvideos bis zum Ende

```sh
python3 -B rust/playtest.py gesamt --intro-end --mail-help --sound
python3 -B rust/playtest.py gesamt --intro --mail-help
```

`--intro-end` schaltet das Intro im privaten Profil ein und lässt
beide Startvideos vollständig ablaufen. Erst der Kampagnenfilm erhält
Escape. Beim Kaltladen entfallen Kampagnenstart und drittes Video.
Nur das Wartefenster für den Übergang von den Startvideos zum Menü
steigt auf 60 s. Der [Beobachter](smk_lifetime.h) erfasst die Decoder,
ihre Zustände und das Stoppen der tatsächlich gestarteten Tonspuren.
Der [Auswerter](smkplay.py) gleicht die Aufrufe mit dem Videoplayer
und den vier Rust-Einstiegen ab. Das [zweite Logo](intro.py) öffnet
sich im selben Spielschritt, in dem das erste endet.

Auf `2d06ba42` endeten die Startfilme in allen vier Läufen nach 486
und 109 Aufrufen von `smk_next` zur Bildwiedergabe. Die Tonaufbereitung
läuft getrennt. Das zweite Logo ergänzt 94 PCM-Abrufe und 1.281.548
PCM-Bytes. Alle drei WAV-Puffer einer neuen Kampagne ergeben zusammen
6.337.836 Bytes. Sie stimmen zwischen C++ und Rust überein. Die neue Kampagne stoppte drei Tonspuren,
beim Kaltladen waren es zwei. Jeder Decoder wurde genau einmal
geschlossen. Die Anzahl zeitabhängiger Abfragen bis zum Filmende
darf variieren. Die folgende Tabelle zählt die Videoabfragen mit
einem gültigen Bild und die beiden Abfragen beim Filmende getrennt.

| Lauf mit Ton | C++ mit Bild | Rust mit Bild | Filmenden je Variante |
| --- | ---: | ---: | ---: |
| Neue Kampagne | 12.190 | 12.069 | 2 |
| Wechselseitiges Kaltladen | 12.106 | 11.611 | 2 |

Der Lauf mit Ton dauerte 158,0 s. Ohne Ton (74,3 s) beendete Escape
jeweils den ersten Startfilm und bei neuer Kampagne den Kampagnenfilm.
Der Sounddienst erhielt dabei keinen Stopp für eine abgewiesene Spur.
Bei deaktiviertem Intro im Postfach (78,2 s) und in A9 (76,9 s)
blieb die Prüfung der leeren Plätze aktiv. Es gab keinen Decoderstart.
Die Abfragen belegen keine Bildrate. Das reguläre Ende des
Kampagnenfilms und der Abspann sind noch offen.

Im Vorversuch fehlte im Prüfer Platz für den dritten Film. Beim
Wechsel zum zweiten Logo erwartete er außerdem eine Leerlaufabfrage
zu viel. Beide Abläufe sind jetzt mit Gegenproben abgesichert.
Für die beiden Intro-Läufe `20261216T091128.782041Z` und
`20261216T092007.065105Z` waren die Konsolenprotokolle von Scientific
Computing beim abschließenden Abruf nicht verfügbar. Auftragsstatus,
Projektberichte und je vier Einzelberichte sind geprüft. Lokaler Index
unter `.local-build/astra-smkplay-37639e5e/auftraege.json`.

## SMK-Bilder im Bildspeicher

Die [Bildprüfung](smk_picture.h) läuft mit den beiden Befehlen für die
[Startvideos](#beide-startvideos-bis-zum-ende). Sie erfasst die Abfolge
von Video, Palette, Geometrie, Sperren und Entsperren. Für die erste
Ausgabe jedes Videos baut sie aus dem vorherigen Bildspeicher, den
Indexwerten und der Originalpalette einen Sollpuffer auf. Vor dem
Entsperren müssen alle 1.848.960 Bytes übereinstimmen, einschließlich
5.760 Füllbytes. Bei vollständig ablaufenden Filmen prüft sie auf
dieselbe Weise weitere Decoderbilder bis zum ersten gegenüber dem
Anfang veränderten Filmbild. Das erste ausgegebene Bild jedes Films
geht über den anonymen Speicher in den Vergleich zwischen C++ und Rust.
Die Bildbytes bleiben außerhalb der Protokolle.

Auf `162db972` stimmen die ersten Ausgaben der beiden Startvideos mit
640×480 und 620×336 Pixeln sowie des Kampagnenfilms mit 640×480 Pixeln
überein. Alle beginnen bei (320, 120). Jede erfolgreiche Bildabfrage
hat eine Sperre, eine Freigabe und in Rust genau einen erfolgreichen
Aufruf von `ja2_blt_surface_smk`. Die Tabelle enthält nur die
Bildausgaben. Die Abfragen am Filmende kommen separat hinzu.

| Debug unter Xvfb | C++ | Rust | Zwischen Varianten verglichene Bildbytes |
| --- | ---: | ---: | ---: |
| Ton, beide Logos vollständig, Kampagnenfilm mit Escape | 12.339 | 4.818 | 5.546.880 |
| Ton, beide Logos vollständig, Kaltladen | 11.794 | 5.073 | 3.697.920 |
| Ohne Ton, beide Filme mit Escape | 97 | 40 | 3.697.920 |
| Ohne Ton, erster Film mit Escape, Kaltladen | 42 | 20 | 1.848.960 |

Der Lauf mit Ton dauerte 161,0 s und erreichte 330 von 546 Rust-Exporten.
Ohne Ton waren es 75,8 s und 318 Exporte. Bei deaktiviertem Intro
im Postfach (75,9 s) und in A9 (77,7 s) gab es keine SMK-Bildaufrufe.
Im instrumentierten Debug-Spiel wiederholte Rust die Ausgabe desselben
Bildes seltener. Die vollständigen Startfilme erreichten jeweils
dieselben 486 und 109 Decoderschritte. Die Häufigkeit der Ausgabe ist
zeitabhängig. Der getrennte [Release-Vergleich](../ja2-blit-ffi/README.md#smk-bildausgabe)
misst ausschließlich den Kopieraufwand.

Für `20261216T093636.468440Z` und `20261216T093925.549794Z` waren
die Konsolenprotokolle von Scientific Computing beim abschließenden
Abruf nicht verfügbar. Auftragsstatus, Projektberichte und je vier
Einzelberichte sind geprüft. Der lokale Index liegt in
`.local-build/astra-smkblit-2d06ba42/auftraege.json`.


## Bink-Dienst mit AVI-Testfilmen

```sh
python3 -B rust/playtest.py gesamt --bink-mod --mail-help --sound
python3 -B rust/playtest.py gesamt --intro --mail-help --sound
```

Der [Treiber](drive.py) erzeugt für `--bink-mod` im privaten Profil
drei stumme AVI-Dateien mit der Endung `.bik`. So öffnet der Player
den ersten Dienst, FFmpeg erkennt den AVI-Inhalt. Die zwei Startlogos
laufen vollständig. Den Kampagnenfilm beendet Escape. Das prüft den
Videodienst und die Priorität des privaten Profils. Ein echter
Bink-Datenstrom und Videoton sind in diesem Spielweg ungeprüft.

Der [Beobachter](bink_picture.h) berechnet für jedes gezeichnete Bild
die sechs roten, grünen oder blauen RGB565-Pixel ab (320, 359).
Er vergleicht den gesamten Zielpuffer mit dem erwarteten Ergebnis
und prüft das geänderte Rechteck nach der Freigabe. Die Erstbilder
werden zusätzlich direkt im RAM zwischen beiden Varianten verglichen.
Je Kampagnenstart sind es 5.546.880 Bytes und beim Kaltladen 3.697.920
Bytes einschließlich der acht Füllbytes pro Zeile.
Die [Auswertung](bink.py) verknüpft die Zähler pro Video mit den
[Aufrufen](player.py) und den vier Rust-Schnittstellen.

Auf `49fc1780` lief die AVI-Probe `20261216T095049.961042Z` in 78,2 s.
Sie erreichte 329 von 550 Rust-Exporten. Beide Startfilme zeigten
in allen vier Prozessen je drei Bilder. Beim Kampagnenfilm erreichte
Escape C++ nach zwei Bildern und Rust nach einem Bild. Die Rust-Seite
prüfte 2.117 Aufrufe der Wiedergabesteuerung beim Start und 1.802 beim
Kaltladen. Die Zahl der Abfragen hängt vom Zeitpunkt der Eingabe ab.
Ohne Intro blieben alle vier Bink-Zähler im Postfach (84,6 s) und
in A9 (77,6 s) bei null.

Die Gegenprobe `20261216T095805.255449Z` mit regulären Dateien erreichte
331 Exporte in 75,4 s. Bei allen sechs Versuchen fand der erste Dienst
keinen Film. Nach der Platzsuche öffnete jeweils der SMK-Dienst.
Bei beiden Intro-Läufen fehlten beim letzten Abruf die Konsolenprotokolle
von Scientific Computing. Die Auftragszustände, Projektberichte und je
vier Einzelberichte sind geprüft. Der lokale Index liegt in
`.local-build/astra-bink-162db972/auftraege.json`.


## RGB565-Filme

Auf `92dcfcf8` verbinden die beiden [Filmproben](#bink-dienst-mit-avi-testfilmen)
die Bildinhalte mit den tatsächlichen Aufrufen von
[`ja2_blt_surface_movie`](../ja2-blit-ffi/README.md#rgb565-filme).
Der [Aufrufzähler](calls.py) prüft den Status und beide unabhängig
zugeschnittenen Achsen. Der [Bildvergleich](bink_picture.h)
prüft alle Zielbytes vor der Freigabe und das gemeldete Rechteck danach.

Die AVI-Probe `20261216T100229.820732Z` dauerte 78,6 s und erreichte
330 von 551 Rust-Exporten. Sieben erfolgreiche Kopien beim Rust-Start
und sechs beim Kaltladen entsprachen genau der Zahl gezeichneter Bilder.
Beide Logos spielten je drei Bilder ab. Beim dritten Film kam Escape
im C++-Lauf nach dem zweiten Bild und im Rust-Lauf nach dem ersten.
Die Erstbilder und alle unberührten Bereiche stimmten überein.

Die Gegenprobe `20261216T100936.468267Z` mit regulären Dateien dauerte
75,3 s und erreichte 331 Exporte. Es gab 40 und 20 SMK-Bildaufrufe und
keine RGB565-Filmkopie. Ohne Intro blieben im Postfach (81,6 s) und
in A9 (77,3 s) beide Filmkopien ungenutzt. Bei den zwei Intro-Läufen
fehlte beim abschließenden Abruf die Konsolenausgabe von Scientific
Computing. Auftragsstatus, Projektberichte und je vier Einzelberichte
sind geprüft. Der lokale Index liegt in
`.local-build/astra-binkblit-49fc1780/auftraege.json`.


## Medienquellen

Auf Baum `92869c25` prüft der Aufrufzähler bei jedem Lese- und
Positionierungsauftrag die Eingaben und das vollständige Ergebnis
über ein [C++-Orakel](../ja2-audio-ffi/tests/media_verify.h).
Die Spalten trennen echte Lesepläne, Dateiende, Größenabfragen und
Änderungen der Position. Alle Angaben betreffen die Rust-Variante.
Die jeweils zwei Zahlen stehen für die Kampagne und den neuen
Rust-Prozess beim wechselseitigen Laden.

| Debug unter Xvfb | Bericht | Dauer | Lesen | Ende | Größe | Position |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Postfach mit Ton und Mausbegrenzung | `20261216T102318.058525Z` | 76,7 s | 75 / 15 | 10 / 0 | 40 / 8 | 0 / 0 |
| A9 mit Ton und Scrollen | `20261216T102448.159818Z` | 78,3 s | 107 / 18 | 37 / 4 | 172 / 16 | 6 / 0 |
| Stumme AVI-Testfilme | `20261216T101604.685445Z` | 79,0 s | 3 / 2 | 13 / 10 | 12 / 8 | 0 / 0 |
| Ohne Ton und Film | `20261216T102644.635144Z` | 75,7 s | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

Die beiden unteren Zeilen lassen sich mit
`python3 -B rust/playtest.py gesamt --mail-help --bink-mod` und
`python3 -B rust/playtest.py gesamt --mail-help --rust-calls`
wiederholen. Der stumme Lauf belegt die Videoquelle getrennt von
der Audioquelle. Beide Logos erreichten das Ende. Vor Escape bei
Film drei waren in C++ zwei und in Rust ein Bild sichtbar. Ein
echter Bink-Datenstrom und ein physisches Audiogerät bleiben offen.

Die sechs Aufträge sind mit den Projektberichten unter
`.local-build/astra-avio-92dcfcf8/auftraege.json` verknüpft.
Bei den beiden stummen Läufen fehlte die Scientific-Computing-Konsole.
Auftragsstatus, Projektberichte, Baum- und Eingabehash sowie je vier
Einzelberichte sind geprüft.

## Videodecoder

Auf Baum `919a8402` prüft `python3 -B rust/playtest.py gesamt --mail-help --bink-mod`
die vier neuen [Decoderaufrufe](../ja2-audio-ffi/README.md#videodecoder).
Der [Beobachter](../ja2-audio-ffi/tests/movie_verify.h) gleicht alle
Ergebnisse mit den Eingaben ab. Die [Auswertung](bink.py) verknüpft
die Aufrufe mit dem echten Wiedergabeablauf. Jedes der drei Bilder
eines Testfilms liegt in einem eigenen Paket. Beim Öffnen und nach
jedem gezeigten Bild fordert der Dienst schon das nächste Bild an.

Der stumme Debug-Lauf unter Xvfb `20261216T103158.554176Z` dauerte
79,0 s und erreichte 324 von 557 Rust-Exporten. Mit zusätzlichem
`--sound` erreichte `20261216T103923.114843Z` in 75,9 s 336 Exporte.
Der Spielton war dann aktiv, die AVI-Testfilme selbst haben keine Tonspur.
Beim Rust-Kampagnenstart waren es beide Male drei Layout- und drei
Ratenberechnungen, 24 Zeit- und 54 Dekodierschritte. Von acht dekodierten
Bildern waren sieben sichtbar, eines vor Escape bereits vorgeladen.
C++ zeigte bei beiden Starts acht Bilder. Der Abbruchzeitpunkt variiert.
Die beiden Logos liefen jeweils vollständig. Beim Kaltladen ergaben sich
zwei Layout- und zwei Ratenberechnungen, 18 Zeit- und 44 Dekodierschritte
für sechs sichtbare Bilder. Ein echter Bink-Datenstrom bleibt offen.

Die regulären Läufe mit Postfach und Mausbegrenzung (83,4 s) sowie
A9 mit Scrollen (78,0 s) blieben ohne Videodecoder-Aufruf. Alle sechs
Aufträge stehen unter `.local-build/astra-movie-92869c25/auftraege.json`.
Für beide AVI-Proben fehlte die Scientific-Computing-Konsole. Geprüft sind
Auftragsstatus, Projektberichte, Baum- und Eingabehash sowie je vier
Einzelberichte.


## Audiodecoder

Auf Baum `47272e1a` vergleicht
`python3 -B rust/playtest.py gesamt --intro-end --mail-help --sound`
zusätzlich die dekodierten Stereo-Werte der beiden Logos und des
Kampagnenfilms. Der [Beobachter](decoded_probe.h) ordnet
`OpenMemory` den WAV-Daten aus `SoundPlayFromBuffer` zu. Er folgt
genau diesem Decoder durch `ReadFrames` bis zum Ende. Die
[Auswertung](smkaudio.py) prüft Reihenfolge, paarweise identische Bytes,
Länge nach Umrechnung auf 48 kHz, Lesezahl und Filmzuordnung.
Die PCM-Werte bleiben im RAM. Die gemeinsame Grenze für die Testspur
wurde von 32 auf 48 MiB vereinheitlicht, nachdem der erste Versuch
`20261216T104559.560881Z` nach dem C++-Start am Leser scheiterte.

Beim vollständigen Lauf `20261216T104720.520057Z` (160,2 s) ergaben
sich folgende übereinstimmende Werte.

| Film | Leseaufrufe | Stereopaare | PCM-Bytes |
| --- | ---: | ---: | ---: |
| Erstes Logo | 380 | 777.505 | 6.220.040 |
| Zweites Logo | 171 | 348.721 | 2.789.768 |
| Kampagnenfilm | 293 | 598.321 | 4.786.568 |

Die Kampagne belegt 13.796.376 PCM-Bytes und die beiden Logos beim
wechselseitigen Kaltladen 9.009.808. Von 562 Rust-Exporten wurden 338
erreicht. Im Rust-Kampagnenstart liefen 689 Formatprüfungen, je 701
Puffer- und PCM-Prüfungen, 6.261 Paket- und 4.990 Leseschritte.
Der Lauf `20261216T105950.827789Z` mit `--intro --mail-help` und
abgeschaltetem Ton (73,4 s) blieb in allen vier Prozessen ohne
dekodierte Tonspuren und ohne Aufruf der fünf neuen Rust-Einstiege.

Die regulären Läufe mit Postfach und Mausbegrenzung (76,4 s) sowie A9
mit Scrollen (77,3 s) erreichten 330 und 426 Exporte. Alle Läufe
nutzten Debug-Builds und Xvfb. Die physische Tonausgabe ist offen.
Alle sechs Aufträge stehen in `.local-build/astra-snd-919a8402/auftraege.json`.
Für beide Intro-Proben fehlte die Scientific-Computing-Konsole. Geprüft
sind Auftragsstatus, Projektberichte, Baum- und Eingabehash und je vier
Einzelberichte.

## Audiocache

Auf Baum `02dfa2d2` vergleicht der [Beobachter](../ja2-audio-ffi/tests/cache_verify.h)
die Ergebnisse für Schlüssel, Eintragszustände, Speichergrenzen und die
Reihenfolge der Aufnahmeschritte. Der [Prüfer](calls.py) unterscheidet
eine neue Kampagne von einem Kaltstart mit Spielstand. Der erste
Postfachlauf `20261216T110914.830742Z` scheiterte beim Kaltladen an
der Annahme, jeder Lauf mit Ton starte auch ein Sample aus dem Cache.
Die Auswertung berücksichtigt nun den reinen Streambetrieb. Der
Produktionscode blieb unverändert.

- Postfach und Mausbegrenzung `20261216T111231.363851Z` (75,9 s)
  erreichten 334 von 566 Rust-Exporten. Der Kampagnenstart belegt
  28 Schlüsselblöcke, drei Aufnahmen, elf Starts und drei Durchläufe
  zum Stoppen von Zufallstönen mit je 128 Einträgen. Beim Kaltladen
  gab es 2.290 Prüfungen der Gesamtbelegung und keine Cacheaufnahme.
- A9 mit Scrollen `20261216T111351.093056Z` (78,5 s) erreichte 428
  Exporte. Es gab 113 Schlüsselblöcke, elf Aufnahmen, 42 Starts und
  vier Registrierungen für Zufallstöne. Beim Kaltladen kamen vier
  Schlüsselblöcke, eine Aufnahme und ein Start hinzu. Alle Aufnahmen
  in beiden Läufen gelangen ohne Verdrängung. Die native Matrix prüft
  auch Platzmangel und mehrfache Verdrängung.
- Der Postfachlauf ohne Ton `20261216T111535.883714Z` (74,8 s)
  erreichte 311 Exporte. Beim Kampagnenstart wurden die 128
  Zufallsplätze dreimal durchlaufen. Aufnahme und Wiedergabe blieben
  aus. Beim Kaltladen gab es keinen der vier Aufrufe.

Alle Spiele liefen als Debug-Builds unter Xvfb. Die fünf Aufträge stehen
in `.local-build/astra-cache-47272e1a/auftraege.json`. Für den stummen
Lauf fehlte die Scientific-Computing-Konsole. Geprüft sind Auftragsstatus,
Projektbericht, Baum- und Eingabehash und alle vier Einzelberichte.

## Stimmensteuerung

Auf Baum `3c650a80` prüft der [Beobachter](../ja2-audio-ffi/tests/voice_verify.h)
für jede Rückgabe die erwarteten Felder, bei der Kanalauswahl beide
64-Bit-Masken und bei der Streamhistorie das ganze Objekt einschließlich
Schreibposition. Die [Auswertung](calls.py) verknüpft Starts und
Wiedervergaben sowie die Auswahl der Zufallstöne mit allen 128
Cacheplätzen. Aufrufzahlen der laufenden Tonwartung sind zeitabhängig.

| Spielweg mit Ton | Steuerung | Auswahl | Kennungen vergeben | Ergebnisse eingetragen |
| --- | ---: | ---: | ---: | ---: |
| Postfach und Mausbegrenzung | 141 | 13.030 | 13 | 2 |
| Kaltladen zur Karte | 45 | 6.763 | 1 | 1 |
| A9 mit Scrollen | 451 | 19.160 | 48 | 6 |
| Kaltladen in A9 | 33 | 6.342 | 2 | 1 |

Der erste Lauf `20261216T112414.884849Z` (78,5 s) erreichte 337 von
569 Rust-Exporten, der A9-Lauf `20261216T112543.794467Z` (78,5 s)
431. Keiner dieser Abläufe fragte gespeicherte Streamergebnisse ab.
Panorama, Standardlautstärke und Zählung aktiver Stimmen sind hier
nur im nativen Test belegt.

Der Postfachlauf ohne Ton `20261216T112737.045352Z` (76,7 s)
erreichte 313 Exporte. Es gab drei Stoppanforderungen und 12.796
Auswahlen bei Kampagnenstart sowie 6.519 Auswahlen beim Kaltladen.
Beide blieben ohne Eintrag oder Abfrage der Streamhistorie. Die Spiele
liefen als Debug-Builds unter Xvfb. Die fünf Aufträge stehen in
`.local-build/astra-voice-02dfa2d2/auftraege.json`. Für den stummen
Lauf fehlte die Scientific-Computing-Konsole. Geprüft sind Auftragsstatus,
Projektbericht, Baum- und Eingabehash und alle vier Einzelberichte.

## AVI-Testfilme mit Ton

`python3 -B rust/playtest.py gesamt --mail-help --bink-audio --jobs 3`
aktiviert die AVI-Testfilme und die Tonausgabe. Für jeden Film kürzt
der [Testtreiber](drive.py) die synthetische Stereo-Spur auf einen
einzigen PCM-Block mit 480 Paaren bei 48 kHz. Die zehn Millisekunden
Ton enden während der drei Bilder. Der [Bildbeobachter](bink_picture.h)
ordnet die Abfragen im laufenden Bink-Dienst ihrer Streamkennung zu.
Er akzeptiert nur laufende Wiedergabe bis zur einmaligen Meldung des
Tonendes. Beim per Escape beendeten dritten Film darf der Ton noch laufen.

Die [Auswertung](bink.py) prüft den Paketwechsel im Videodecoder und
die Zahl der Tonabfragen und Freigaben pro Ablauf. Abfragen laufender
Stimmen und der [Streamhistorie](../ja2-audio-ffi/README.md#stimmensteuerung)
müssen zusammen alle Abfragen des Filmdienstes erklären. Dazu werden
von den Ergebnisberechnungen die regulären Austragungen abgezogen.

Auf Baum `3c650a80` bestätigte der Lauf `20261216T113059.484205Z`
(74,5 s) das Tonende aller drei Filme pro Kampagne und beider Logos
beim wechselseitigen Kaltladen. Der Rust-Durchlauf erreichte 348 von
569 Exporten. Von 23 Abfragen zur Kampagne gingen 20 an laufende
Stimmen und drei an die Historie. Beim Kaltladen waren es zwölf und
zwei. C++ meldete 24 und 14 Abfragen. Diese Anzahlen sind zeitabhängig.
Bei Escape waren im dritten Film zwei Bilder mit C++ und eines mit
Rust sichtbar. Die beiden Logos erreichten alle drei Bilder.

Die stumme Gegenprobe `20261216T113224.486963Z` (74,8 s) mit
`--bink-mod --mail-help` erreichte 327 Exporte und blieb in allen
vier Spielen ohne Filmtonabfragen. Beide Läufe nutzten Debug-Builds
und Xvfb. Die Aufträge stehen in
`.local-build/astra-voice-02dfa2d2/tone/auftraege.json`.
Die 257 Helferprüfungen umfassen auch beschädigte Pakete, fehlende
Tonenden und abweichende Abfragezahlen. Ein echter Bink-Datenstrom
und die physische Tonausgabe bleiben offen.

## Musiksteuerung

Im Spieltest mit `--rust-calls` prüft das [C++-Modell](../ja2-audio-ffi/tests/music_verify.h)
bei jedem Aufruf die Aktion, das Argument, die Rückgabe und den gesamten
nächsten Zustand. Der Auswerter paart Startversuch und Ergebnis, Anfang
und Ende einer Taktauswertung sowie Lautstärkeschritt und Übernahme.
Er verlangt auch ohne Ton Startversuche und einen Moduswechsel. Nur
im Tonprofil müssen Schritte der Lautstärkeblende stattfinden.

Auf Baum `bea437d9` liefen mit Debug-Builds und Xvfb diese Vergleiche.
Die Werte geben jeweils die Kampagne und den Kaltstart mit Rust an.

| Szene | Bericht | Dauer | Musikaufrufe | Lautstärkeschritte |
|---|---|---:|---:|---:|
| Postfach mit Ton | `20261216T115503.824922Z` | 79,7 s | 5.054 / 2.391 | 67 / 23 |
| A9 mit Ton | `20261216T115632.250036Z` | 79,1 s | 5.721 / 2.405 | 131 / 16 |
| Postfach ohne Ton | `20261216T115830.434195Z` | 75,9 s | 4.868 / 2.468 | 0 / 0 |

In A9 kamen drei Startversuche, drei Rückrufe, zwei Stopps und eine
Änderung der Schrittweite vor. Die Aufrufzahlen hängen vom Spieltakt ab.
Die Testprofile erreichten weder die Nachtabfrage noch die Abschlussstücke.
Dafür gilt der [Komponententest](../ja2-audio-ffi/README.md#musiksteuerung).
Beide Richtungen des Kaltladens bestanden. Das SDL-Testgerät belegt
keine physische Tonausgabe. Aufträge und Berichte stehen in
`.local-build/astra-music-3c650a80/auftraege.json`.
Beim stummen Lauf fehlte die Scientific-Computing-Konsolenausgabe.
Auftragsstatus und lokaler Projektbericht wurden abgeglichen.

## Titellisten

```sh
python3 -B rust/playtest.py gesamt --music-mod --mail-help
```

Der [Beobachter](playlist_probe.h) erfasst bei `--rust-calls` die
1.116 Aufrufe von `SoundFileExists` während der Musikinitialisierung.
Der [Auswerter](playlist.py) prüft die Namen und Erweiterungen,
rekonstruiert elf Listen aus den Treffern und vergleicht jeden Eintrag
einschließlich Abschlussnull und Füllbytes. Die Suchspur und die
Listen bleiben für den Bytevergleich im RAM. Vor der Initialisierung
und nach der Freigabe müssen alle Listen leer sein. Jeder Rust-Start
erreichte 1.117 geprüfte Aufrufe einschließlich der Endemarkierung.

| Debug mit Xvfb auf `459b5724` | Bericht | Dauer | Titel | Listenbytes |
|---|---|---:|---:|---:|
| Postfach mit Ton | `20261216T120540.098967Z` | 82,2 s | 15 | 960 |
| A9 mit Ton | `20261216T120716.447432Z` | 77,6 s | 15 | 960 |
| Postfach mit `--music-mod` ohne Ton | `20261216T120120.023710Z` | 78,8 s | 23 | 1.472 |

Alle vier Starts je Lauf einschließlich Kaltladen in beide Richtungen
stimmten überein. Das private Profil ergänzte in `EnemyNight` und
`CreepyBattle` je vier selbst erzeugte WAV-Dateien mit den Nummern
00, 09, 10 und 99. Die Vorprüfung für `battle B` blieb erfolglos.
Alle Treffer waren WAV-Dateien. Die Wiedergabe dieser acht Dateien,
MP3- und Ogg-Treffer sowie ein erfolgreicher Vortest sind damit offen.
Die [Komponententests](../ja2-audio-ffi/README.md#titellisten) prüfen
den alternativen Suchzweig. Die Aufträge stehen in
`.local-build/astra-playlist-bea437d9/auftraege.json`.
Beim erneuten Abruf des Mod-Auftrags fehlte die Konsolenausgabe.
Der erste Abruf, der Auftragsstatus und der lokale Bericht stimmen überein.


## Pegel und Panorama

Auf Baum `e702d296` erreichte der Postfachlauf `20261216T121857.527967Z`
(77,7 s) im regulären Rust-Spiel elf Effektpegelrechnungen. Im A9-Lauf
`20261216T122412.827855Z` (77,7 s) kamen 50 Effektpegel und je 35
Richtungs- und Stufenberechnungen vor. Nach Kaltladen durch Rust waren
es ein Effektpegel und je sieben Richtungs- und Stufenberechnungen.
Beide Regler wurden bei jedem Start zweimal gesetzt. Die Anzahlen hängen
vom Ablauf ab. Sprachpegel, das Panorama fester Quellen und deren
kontinuierliche Dämpfung wurden dort nicht regulär angefordert.

```sh
python3 -B rust/playtest.py gesamt --audio-points --jobs 3
```

Dieser Zusatz ruft im ersten Sektor die Pegelberechnungen für Sprache und
Effekte sowie auf einem Raster aus neun mal neun Kacheln alle vier
räumlichen Funktionen des Spiels auf. Die echten Aufrufzähler werden
unmittelbar davor und danach geprüft und für die Auswertung der regulären
Aufrufe getrennt. Der Vergleich `20261216T121419.506601Z` (81,9 s)
lieferte auf beiden Seiten die gleichen 1.648 Bytes, alle fünf
Panoramawerte und 34 unterschiedliche kontinuierliche Pegel. Das belegt
die Berechnung im geladenen Sektor. Die Probe gibt selbst keinen Ton aus.

Alle drei Vergleiche liefen in Debug unter Xvfb mit wechselseitigem
Kaltladen. Auftragskennungen und Berichte stehen in
`.local-build/astra-levels-459b5724/auftraege.json`. Die
[Komponententests](../ja2-audio-ffi/README.md#pegel-und-panorama)
prüfen zusätzlich vorzeichenbehaftete Grenzfälle und Rundung.
Beim erneuten Abruf der Zusatzprobe fehlte die Konsolenausgabe.
Auftragsstatus, erster Abruf und lokaler Projektbericht stimmen überein.

## Räumliche Tonquellen

Auf [Audiostand W](../ja2-audio-ffi/README.md#räumliche-tonquellen)
liefen die folgenden Vergleiche unter Xvfb im Debug-Build mit
SDL-Dummy-Audio und Kaltladen in beiden Richtungen. Bei der Referenz
waren alle 29 Rust-Schalter aus, beim Vergleich alle an. Die Anzahl
erreichter Exporte umfasst beide Rust-Prozesse des jeweiligen Laufs.

| Spielweg | Bericht unter `.local-build/current-dev/reports/` | Erreichte Exporte |
|---|---|---:|
| Postfach, Hilfe und Mausbegrenzung | `20261216T153104.369137Z` | 340 von 575 |
| A9 mit Rechtsbewegung | `20261216T153353.724305Z` | 435 von 575 |
| A9 mit zusätzlichen Pegel- und Quellenproben | `20261216T123504.432878Z` | 439 von 575 |

Im regulären A9-Lauf erreichte der Start dreimal und der Kaltladeprozess
zweimal die Aktivierung. Die Liste war leer. Weder in A9 noch im Postfach
wurde regulär eine Quelle angelegt. Im Einzelspieler ruft
`Tactical/Soldier Control.cpp` für `QUEENMONSTER` die Funktionen
`NewPositionSnd` und `DeletePositionSnd` auf. Der Lüfter in
`Tactical/Ja25_Tactical.cpp` setzt `JA2UB` voraus. Dieser Pfad fehlt im
geprüften Build. Eine regulär erzeugte Quelle von der Anlage über die
Sampleannahme im Mixer bis zur Freigabe bleibt offen. Der Dummy-Treiber
belegt keine hörbare Geräteausgabe.

```sh
python3 -B rust/playtest.py gesamt --audio-sources --jobs 3
```

[Die Zusatzprobe](position_probe.h) setzt in A9 zwei Figurenquellen und
einen Lüfter ein. Sie ersetzt die Wiedergabe durch Testkennungen und
protokolliert drei Starts, drei Pegel (10, 83, 5), drei Panoramaaufträge
und drei Stopps. Alle 148 Bytes einschließlich Kennung stimmen überein.
[Die Auswertung](position.py) zieht die Zusatzaufrufe vor der Zählung
regulärer Aufrufe ab.

Beim ersten regulären A9-Lauf `20261216T152920.602170Z` erreichte
C++ → Rust den geladenen Sektor. Die Prüfung beim Beenden scheiterte
mit 2.190 Schleifeneintritten und 2.189 Bildschirmentscheidungen.
Die private Gegenprobe `fenster.py` unter
`.local-build/astra-position-e702d296/abnahme-W-153353/` reproduzierte
genau diese Differenz im Menü mit einem X11-Schließereignis während
der Mausabfrage. Dann beendet `Ja2/gameloop.cpp` die letzte Schleife
nach `NativeInputTerminated()` vor `NativeScreenFrame.inc`. Beim
Schließen vor dem Schleifeneintritt blieben die Zähler gleich.
Der Erstlauf erfasste den Abbruchpunkt nicht direkt. Er bleibt fehlgeschlagen.

## Umgebungsklänge

Der Gesamtvergleich auf `e544e864` prüft mit `--rust-calls` Dateinamen,
Sätze und Tagesplanung anhand der tatsächlichen Rückgaben. Je nach
Spielweg gelten für das englische A9-Profil unterschiedliche Anzahlen.

| Spielweg | Dateinamen | Sätze | Zeitfenster |
| --- | ---: | ---: | ---: |
| Erster Eintritt ohne Laden | 1 | 10 | 20 |
| Eintritt, Speichern und Laden im Spiel | 3 | 30 | 40 |
| Laden im neuen Prozess | 2 | 20 | 20 |

Die separate Tagesplanung beim Einstieg erklärt die zehn weiteren
Zeitfenster. Der kurze Weg wurde auf dem Vorläufer `f3618b0c` im Lauf
`20261216T173120.862000Z` gemessen. Auf `e544e864` erreichte A9 mit
Rechtsbewegung 438 von 578 Rust-Funktionen (`20261216T173609.036587Z`).
Im Postfach mit Hilfe und Mausbegrenzung waren es 340 von 578
(`20261216T173732.642059Z`), dabei keine der drei BAD-Funktionen.
Beide Vergleiche prüften auch das Kaltladen in beide Richtungen.

Die zusätzliche Probe unter `.local-build/astra-ambient-c0d37f7e/`
vergleicht die unabhängige F10-Referenz mit dem neuen Paar, bei dem
nur `P710_RUST_AUDIO` wechselt. FileMan lieferte pro Laden 1.162 Bytes.
Die vollständige Tabelle, die Ereignisfolge, die beiden an
`SoundPlayRandom` übergebenen Namen, Parameter und Annahmeergebnisse
ergaben 52.792 gleiche Bytes pro Lauf. Im privaten Mod-Profil änderte
eine vorrangige `Ambient/0.BAD` Zeitgrenzen, Lautstärke und eine Kategorie.
Die drei Varianten ergaben dann 52.680 gleiche Bytes, 36 statt 40
Ereignisse und für den ersten Aufruf Lautstärke 12 statt 8.
Der Vergleich deckt die Sampleannahme ab. Die physische Tonausgabe
und eine reguläre räumliche Tonquelle bleiben offen.

## Tageslicht und Temperatur

Auf `ed34f96b` prüft der [Ereignispfad](../ja2-event-ffi/README.md#tageslicht-und-temperatur)
mit `--rust-calls` auch jeden Zeitplan, jede Temperaturänderung und
die Sektortemperatur. Der A9-Lauf `20261216T175421.200578Z` erreichte
442 von 581 Rust-Funktionen. Ein Tagesplan und fünf Sektorabfragen
gehörten zum Start, drei weitere Sektorabfragen zum Kaltladen. Der
Postfachlauf `20261216T175545.258584Z` erreichte 341 von 581 Funktionen
und einen Tagesplan. Beide Läufe bestätigten das Kaltladen in beide
Richtungen. Um 7 Uhr hat der reguläre A9-Einstieg noch keine
Temperaturänderung erreicht.

Die private Probe unter `.local-build/astra-tageslicht-e544e864/`
vergleicht deshalb zusätzlich eine Kampagne mit
`FIRST_ARRIVAL_DELAY = 75600`. Die Ankunft um 22 Uhr durchläuft alle 30
Termine. Der direkte Verbraucher meldete die acht Temperaturcodes
`1, 2, 4, 5, 4, 1, 3, 0`. Bei beiden Ankunftszeiten stimmen die
Aufrufe und Zustände der vorherigen C++-Referenz und des neuen Paars
mit ausschließlich wechselndem `P710_RUST_EVENTS` byteweise überein.
Das sind 5.980 Bytes für 7 Uhr und 8.996 Bytes für 22 Uhr. Der
Eintritt in A9 setzt den Lichtwert nochmals anhand der Ankunftszeit.
Die beobachteten Sektorabfragen betrafen ein Gebiet ohne Wüste.
Wettervarianten in Wüsten sind durch die native Matrix abgedeckt.
Alle sechs Spiele speicherten und luden erfolgreich.

## Lichtgruppen und Wetterhelligkeit

Auf `281b86cb` erreichte A9 in `20261216T181155.739060Z` mit allen
29 Schaltern 443 von 584 Rust-Funktionen. Beim Kampagnenstart wurden
8.192 Schaltentscheidungen, fünf Helligkeitsabfragen und zwei
Wetteranpassungen geprüft. Kaltladen von C++ nach Rust ergab keine
erneute Gruppenschaltung, drei Abfragen und eine Anpassung. Der
Postfachlauf `20261216T181318.057424Z` erreichte 341 von 584 Funktionen
ohne Aufruf dieser drei Exporte. Beide Spielwege bestanden mit Kaltladen
in beide Richtungen.

Je Szene liefen die unveränderte Referenz auf `ed34f96b` und das Paar mit
nur `P710_RUST_EVENTS` aus und an. Verglichen wurden acht Felder je
Lichtquelle vor und nach jedem Gruppentermin, die echten Schaltaufrufe
und die Helligkeitsfolge bis zum Neuzeichnen. Die Ankunft um 7 Uhr
ergab 525.800 identische Bytes, die um 22 Uhr 1.050.312 Bytes. Im
Abendlauf gab es vier Gruppentermine und 16.384 Rust-Entscheidungen.
An diesen Terminen war in beiden regulären Szenen keine Umschaltung nötig.

Eine getrennte Probe belegte am Abend 32 freie Plätze vorübergehend mit
allen Flagkombinationen außerhalb der Karte. Acht echte Schaltvorgänge
und 1.051.208 Vergleichsbytes stimmten überein. Alle neun Spiele
erreichten A9 und speicherten und luden erfolgreich. Sonderwetter und
Hitze sind durch die [native Matrix](../ja2-event-ffi/README.md#lichtgruppen-und-wetterhelligkeit)
belegt. Die Zusatzprobe prüft keine sichtbare Ausleuchtung der Karte.

## Wetter am zweiten Spieltag

Auf `89e5c7bf` erreichte der reguläre A9-Lauf `20261216T182634.806938Z`
446 von 585 Rust-Funktionen. Das Postfach `20261216T182758.068423Z`
erreichte 341. Beide bestanden einschließlich Kaltladen in beide
Richtungen. Am ersten Tag gibt es keine Wetterprognose für einzelne
Sektoren. Die privaten Vergleiche verlängern die Anreise in einem
getrennten Profil auf 86.400 Sekunden. Je eine Gelegenheit für Regen,
Sandsturm und Schnee ist dort mit Tageschance 100 konfiguriert.

Die unabhängige Referenz auf `281b86cb` und das Vergleichspaar mit
`P710_RUST_EVENTS` aus und an berechnen jede Folge selbst. Die erste
Probe liefert extern feste Zufallswerte. In der zweiten wurden nur die
Zufallswerte der echten C++-Prognose nach Prüfung von Quelle und
Abrufgrenze eingespielt. Zeit, Pause, Generatorabrufe, unmittelbare
Rückrufe und eingerichtete Termine stimmen bytegenau überein.

| Szene | Abrufe | Wettertermine | Vergleichsbytes |
| --- | ---: | ---: | ---: |
| A9 am ersten Tag | 0 | 0 | 780 |
| Tag 2 mit Testgenerator | 54 | 36 | 7.332 |
| Tag 2 mit aufgezeichneten Werten | 72 | 56 | 10.348 |

Der [Wetterkern](../ja2-event-ffi/README.md#lokale-wetterverteilung)
verteilte die drei Wetterarten auf 1, 12 und 5 bzw. 7, 16 und 5
Sektoren. Eine weitere Rust-Probe mit frischer Spielzufallsfolge
ergab 175 Abrufe und 160 Termine. Sie wurde gegen ein unabhängiges
Modell aller drei Karten und der Terminfolge geprüft. Die zehn
erfolgreichen Starts umfassen Speichern und Laden in A9. Der Vergleich
reicht bis zur Einreihung der Ereignisse. Ihr späteres Eintreten
und die gesamte Zufallsfolge der Kampagne sind offen.

## Tagesprognose und Terminfolge

Auf `783a23fe` erreichte A9 mit Scrollen und Kaltladen
(`20261216T184416.417928Z`) 444 von 586 Rust-Funktionen. Zwei echte
Aufrufe der [Prognose](../ja2-event-ffi/README.md#tagesprognose)
kehrten erfolgreich zurück. Das Postfach (`20261216T184540.048132Z`)
erreichte 341 Funktionen ohne Aufruf der Prognose.

Zehn zusätzliche private Debug-Starts unter Xvfb prüften den ersten
und zweiten Tag wie im [vorigen Vergleich](#wetter-am-zweiten-spieltag).
Neben den Terminen und Zufallsabrufen enthält die Spur nun die Abfragen
von Tag und Minute sowie den möglichen Stopp des Regenklangs.
Die unveränderte Referenz `89e5c7bf` und beide Varianten des neuen Baums
stimmen in den gemeinsamen Beobachtungen bytegenau überein.

| Szene | Zufallsabrufe | Wettertermine | Gemeinsame Bytes | Zusätzliche Tagesabfragen des Planers |
| --- | ---: | ---: | ---: | ---: |
| A9 am ersten Tag | 0 | 0 | 832 | 10 |
| Tag 2 mit Testgenerator | 54 | 36 | 7.540 | 46 |
| Tag 2 mit aufgezeichneten Werten | 94 | 82 | 14.404 | 92 |

Der vorhandene Rust-Adapter `ScheduleEvent` liest zusätzlich vor jedem
Eintrag den Spieltag, auch für die zehn Umgebungsklänge. Die Auswertung
prüft jeden dieser Zugriffe separat auf Position, Zustand und Wert.
Die Rohspuren unterscheiden sich dadurch und durch die ABI-Beobachtung.
Eine weitere frische Rust-Folge mit 234 Abrufen und 214 Terminen bestand
gegen das unabhängige Modell. Die Probe reicht bis zur Einreihung.
Der spätere Empfang der Ereignisse braucht einen eigenen Nachweis.

## Zugestellte Wettertermine

Auf `98c906de` erreichte der reguläre A9-Lauf `20261216T190130.784878Z`
446 von 589 Rust-Funktionen und das Postfach `20261216T190257.520761Z`
343. Beide Läufe erreichten die Sektorabfrage und die Tonentscheidung.
Keiner löste einen Wetterwechsel aus.

Die Zusatzprobe reiht nach der Landung sieben festgelegte Termine über
`AddStrategicEventUsingSeconds` zur aktuellen Spielsekunde 111.600 ein.
Zwei andere Termine sind bereits fällig. Daher verarbeitet
`ProcessPendingGameEvents` jeweils gezielt den letzten Eintrag für
diese Sekunde. Alle vorher vorhandenen Einträge bleiben nach jedem
Schritt in der ursprünglichen Reihenfolge und mit denselben geprüften
Feldern erhalten. Die Spieluhr bleibt stehen.

| Prüfpfad | Beobachtung |
| --- | --- |
| A9 mit Regen, Regen, Sand, Schnee und Normalwetter | Vier Meldungen, vier Lichtänderungen und vier Dialogaufrufe. Der zweite Regen bleibt ohne weitere Änderung. |
| A9 mit Ton | Der Regenklang startet mit Lautstärke 70, läuft bei Sand weiter und endet bei Schnee. |
| Sektor 255 mit Gewitter und Normalwetter | Zwei Dialogaufrufe. Wetter und Beleuchtung von A9 bleiben unverändert. |

Die unabhängige Referenz `783a23fe` und beide neuen Varianten lieferten
16.368 identische Prüfbytes einschließlich Sektorname, formatierten
Wettertexten und der Reihenfolge der Rückrufe. Die Rust-Spur enthält
zusätzlich 14 Sektorabfragen, sieben Wechselentscheidungen und sieben
Tonentscheidungen. Die drei privaten englischen Debug-Läufe unter Xvfb
erreichten Speichern und Laden. Die [Sektorwetter-Probe](../ja2-event-ffi/README.md#sektorwetter)
belegt die Zustellung der gesetzten Termine. Die reguläre Fälligkeit
aus einer Tagesprognose und die physische Tonausgabe bleiben offen.

## Gewitter in A9

Auf `2ac1dfd2` erreichte der reguläre A9-Lauf `20261216T192002.724569Z`
446 von 592 Rust-Funktionen. Das Postfach `20261216T192127.088369Z`
erreichte 343. Beide Kaltladerichtungen bestanden. Die drei neuen
Gewitterfunktionen blieben in diesen beiden Szenen unbenutzt.

Die Zusatzprobe lädt denselben privaten A9-Spielstand in der Referenz
`98c906de` und im Vergleichspaar mit allein wechselndem `P710_RUST_EVENTS`.
Unmittelbar nach der erfolgreichen Rückgabe von `LoadSavedGame` und vor
dem nächsten Bild prüft der Beobachter die Lichtwerte von sieben Ebenen.
Die beiden künstlich eingereihten Wettertermine für A9 werden über die
reguläre Warteschlange abgearbeitet. Alle übrigen Termine bleiben erhalten.
Während des Gewitters erhält `EnvironmentController` 367 kontrollierte
Uhrwerte und sechs vorgegebene Zufallsantworten. Die Effekte laufen im
Spiel. Anschließend wird die echte Uhr wiederhergestellt.

Die Probe erfasst vier Aufhellungen und Rückwechsel, drei Sichtabfragen,
den Start und das Ende des Regenklangs und einen angenommenen Donner.
Bei 9.920 Millisekunden bleibt er aus. Bei 9.936 Millisekunden spielt er
trotz gesetzter Spielerpause. 91.244.448 gemeinsame Prüfbytes stimmen
überein, einschließlich 949.590 Paaren vor und nach `SetRenderFlags`.
Eine Initialisierung und 367 erfolgreiche Rust-Takte sind nachgewiesen.
Alle drei Spiele erreichen danach den Kartenstand in A9 mit dem geladenen
Trupp. Der Vergleich prüft weder physische Lautsprecher noch die natürliche
Häufigkeit von Gewittern oder einen laufenden Kampf.

Gleiche Startwerte der Zufallsgeneratoren reichten für neue Kampagnen
nicht aus. Die Zahl der Strukturknoten unterschied sich bereits vor
dem Wetterwechsel. Auch nach dem Laden konnte die Wegvorschau an einem
späteren Messpunkt schon aktiv sein. Die Zusatzdiagnose protokollierte
dann je 21 Aufrufe von `AddObjectToTail` aus `PlotPath` in
`Tactical/PATHAI.cpp`, Zeilen 4410 und 4454. Der Objektbestand stieg
dadurch von 4.208 auf 4.250. Die Anzahl wurde im Vergleich direkt
nach der Laderückgabe ohne Toleranz geprüft. Belege liegen unter
`.local-build/astra-gewitter-98c906de/BERICHT.md`.

## Lichtknoten in A9

Auf Baum `1e37d681` erreichte A9 in Lauf `20261216T194424.923939Z`
449 von 593 Rust-Funktionen. `ja2_palette_tile_light` lieferte 867.127
geprüfte Ergebnisse und beim Kaltladen C++ nach Rust weitere 433.571.
Das Postfach `20261216T194547.905515Z` erreichte 343 Funktionen ohne
diesen Aufruf. Beide Szenen bestanden das Kaltladen in beide Richtungen.

Die separate Probe verwendet den [A9-Spielstand der Gewitterprobe](#gewitter-in-a9).
Direkt nach erfolgreicher Laderückgabe erfasst sie die sichtbare
Helligkeit jedes Knotens. Dann folgen fünf gezielte Aufrufe im Spiel.
Nach jedem erfasst sie auch natürliches Licht, Summe, Maximum und
Scheinlicht. Es gelten jeweils dieselben 54.297 Knoten und dieselbe
Reihenfolge der Felder und Ebenen.

| Schritt | Grundwert | Knotenaufrufe in Rust |
| --- | ---: | ---: |
| `LightSetBaseLevel(11)` | 11 | 108.594 |
| `LightAddBaseLevel(0, 5)` | 6 | 53.923 |
| `LightSubtractBaseLevel(0, 3)` | 9 | 53.923 |
| `LightSpriteRenderAll()` | 9 | 54.297 |
| `LightSetBaseLevel(3)` | 3 | 108.594 |

Die 374 Knoten der obersten Liste ändern sich beim Hinzufügen und
Abziehen nicht. Alle 449.563 Aufrufe von `SetRenderFlags` und die
Knotenwerte ergeben mit dem Original und beiden Vergleichsprogrammen
9.304.344 gleiche Bytes. Die Probe löst keine Scheinlichter und keinen
Editor aus. Sie prüft anschließend Ladeblende und Truppzustand.
Ein vollständiges Zurücksetzen aller Weltzustände ist damit offen.
Rohdaten und Auswertung unter `.local-build/astra-lichtknoten-2ac1dfd2/`.

## Grundlicht in A9

Auf Baum `1c609aaa` erreichte A9 in Lauf `20261216T200110.554183Z`
451 von 597 Rust-Funktionen. Das Postfach `20261216T200234.840260Z` erreichte
343 ohne die vier neuen Aufrufe. Beide Szenen bestanden das Kaltladen
in beide Richtungen. Die Regulärprobe lieferte folgende gültige
Rust-Rückgaben.

| Funktion | A9 | Kaltladen C++ nach Rust |
| --- | ---: | ---: |
| `ja2_palette_base_light` | 6 | 3 |
| `ja2_palette_shadows` | 6 | 3 |
| `ja2_palette_light_bounds` | 409.600 | 204.800 |
| `ja2_palette_true_light` | 112 | 89 |

Die private [Lichtknotenprobe](#lichtknoten-in-a9) vergleicht zusätzlich
in fünf Schritten Boden und Dach jedes Feldes. Von 25.600 Feldern haben
893 einen Dachkopf. Für die ersten vier Schritte schaltet die Probe die
verbesserte Beleuchtung abwechselnd ein und aus und aktiviert die
Berücksichtigung statischer Schatten. Beim letzten Setzen gelten wieder
die vorgefundenen Optionen. Die beiden direkten Grundlichtänderungen
erreichen je einen erfolgreichen Aufruf von `ReCreateSoldierLight`.
Bei Grundwerten 6 und 3 sind Schatten aktiv. In diesen beiden Zuständen erreichen
je 2.524 Höhenabfragen den Strukturcode. Je 917 Helligkeitsabfragen erhalten
einen Zuschlag.

Die 10.901.136 gleichen Bytes von Original, C++ und Rust enthalten auch
die früheren 9.304.344 Prüfbytes unverändert. Die vier neuen Funktionen
liefern 311.673 geprüfte Rückgaben. Ohne Kopf bleibt es bei der direkten
Rückgabe in C++. Rohdaten und Auswertung unter
`.local-build/astra-grundlicht-1e37d681/`.

## Trupplicht in A9

Auf Baum `f241cee5` erreichte A9 in Lauf `20261216T201450.221390Z`
454 von 598 Rust-Funktionen. Die neue Funktion wurde zweimal regulär
und zweimal beim Kaltladen von C++ nach Rust aufgerufen. Das Postfach
`20261216T201612.556421Z` erreichte 343 Funktionen ohne die neue Lichtfunktion.
Beide Szenen bestanden das Kaltladen in beide Richtungen.

Im [geladenen A9-Spiel](#grundlicht-in-a9) aktiviert die gesonderte
Probe das Trupplicht und setzt Grundwert 11. Der echte Aufruf
`PositionSoldierLight` führt zum Einschalten, Kennzeichnen als
Scheinlicht und Versetzen der Quelle. Bei gleicher Position bleibt
der Zustand unverändert. Ein Schritt nach rechts verändert die Zahl
der Bodenknoten mit Scheinlicht von 339 auf 327. Nach dem Wechsel
aufs Dach sind es null. Der zweite Aufruf mit demselben Dachstatus
meldet unverändert. Nach der Rückkehr sind es wieder 327. Die Probe
schaltet das Licht aus und wieder ein, versetzt es zurück, entfernt
es und belegt denselben Platz erneut. Dann stellt sie die ursprüngliche
Option und den Grundwert 3 wieder her.

Die fünf Operationen erreichen 26 echte Rust-Schritte. Die Vergleichsfolge
mit 14 Zuständen zu je 54.297 Knoten und 215.967 Renderaufrufen liefert
11.714.772 gleiche Bytes in Original, C++ und Rust. Das ist eine
gezielt ausgelöste Folge mit einem Truppmitglied. Der Dachwechsel
belegt das Umschalten des Lichts, keinen Aufstieg des Truppmitglieds.
Rohdaten und Auswertung unter `.local-build/astra-lichtquelle-1c609aaa/`.

## Türwechsel in A9

Auf Baum `96333438` erreichte A9 in Lauf `20261216T203136.143323Z`
453 von 599 Rust-Funktionen. `ja2_palette_light_pass` wurde 40.960-mal
im Spiel und 20.480-mal beim Kaltladen von C++ nach Rust aufgerufen.
Im Postfach `20261216T203257.871142Z` wurden 343 Funktionen erreicht. Darunter
war kein Aufruf dieses Exports.

Die zusätzliche Probe unter `.local-build/astra-lichtlauf-f241cee5/`
öffnet und schließt die Tür auf Feld 6.296 im geladenen englischen
A9-Spielstand. `SwapStructureForPartnerWithoutTriggeringSwitches`
tauscht die Struktur in der Engine aus. Die Gegenprobe mit ausgeschaltetem
Trupplicht erreicht die Vorprüfung, hat keine Vormerkung und ändert
keine Lichtwerte. Bei eingeschaltetem Licht sind beide Durchläufe
beim Öffnen und Schließen aktiv. Von den 54.297 Knoten ändern sich
beim Öffnen 63 Bodenknoten auf 15 Feldern. Beim Schließen sind wieder
alle Werte wie zuvor. Vorgänger und beide Kandidaten liefern über
zwölf Zustände 11.018.700 gleiche Bytes. In der Rust-Variante werden
alle 16.390 Rückgaben auf dem gemessenen Weg geprüft. Das ist ein
gezielter Strukturwechsel ohne Mausklick, Wegfindung oder Türanimation.

## Lichtstrahlen in A9

Auf Baum `d7b0c8d9` erreichte der reguläre A9-Lauf `20261216T205518.690238Z`
453 von 600 Rust-Funktionen, das Postfach `20261216T205641.455889Z` erreichte
343. In beiden Szenen und beim Kaltladen blieb
`ja2_palette_light_ray` ohne Aufruf.

Der gezielte Versuch in `.local-build/astra-lichtstrahl-96333438/`
wiederholt den [Türwechsel](#türwechsel-in-a9) mit dem gleichen
privaten Spielstand. Er vergleicht zusätzlich alle 312 Knoten und
8.488 Wörter der beiden Lichtvorlagen je Zustand. Insgesamt stimmen
12.286.620 Bytes zwischen dem ursprünglichen C++ und beiden neuen
Varianten überein. Zwölf echte Rust-Durchläufe im gemessenen
Abschnitt führen zu 66.269 Blockabfragen und 1.123 Kachelaufrufen.
Der Beobachter prüft jede Zeichnung und Löschung gegen die tatsächlich
erhaltenen Antworten der Welt. Bei verschlossener Tür werden 83 Knoten
der Vorlage gezeichnet, bei offener 64 und nach dem Schließen wieder 83.
Das sind die Knoten der Vorlage. Auf der Karte ändern sich dabei wie
zuvor 63 Bodenknoten auf 15 Feldern.

## Lichtvorlagen in A9

Auf Baum `5526e2c5` erreichte A9 in Lauf `20261216T211356.432714Z`
454 von 601 Rust-Funktionen, das Postfach `20261216T211520.399396Z` erreichte 344.
`ja2_palette_light_template` wurde im A9-Lauf sechsmal und beim
Kaltladen von C++ nach Rust viermal aufgerufen. Im Postfach gab
es jeweils einen Aufruf. Alle Rückgaben entsprachen dem ersten
freien Platz.

Die zusätzliche Probe unter `.local-build/astra-lichtvorlage-d7b0c8d9/`
erfasst im englischen Spiel bis zum [Türwechsel](#türwechsel-in-a9)
dreimal `TRANSLUC.LHT` auf Platz 0 und einmal `Light2` auf Platz 1.
Der Spielerpfad verwendet den Namen ohne Dateiendung. Die Dateiverwaltung
liefert in 16 Lesevorgängen 25.064 Bytes. Die Prüfung umfasst Längen,
Status und Inhaltsprüfsummen, 16 Projektionen und die jeweils sichtbaren
Rechteckfelder. Die vollständigen Tabellen der beiden aktiven Vorlagen
werden in zwölf Zuständen verglichen. Über die Spielspur sind
12.288.684 Bytes zwischen dem ursprünglichen C++ und beiden Varianten
gleich. Der Vergleich verwendet denselben privaten A9-Spielstand wie
die [Strahlprobe](#lichtstrahlen-in-a9).

## Anlage von Lichtquellen in A9

Auf Baum `452919b6` erreichte A9 in Lauf `20261216T213440.634495Z`
457 von 602 Rust-Funktionen, das Postfach `20261216T213558.398344Z` erreichte 344.
`ja2_palette_light_create` war in A9 zweimal im regulären Spiel
und zweimal beim Kaltladen aus C++ aktiv. Im Postfach blieb der
Aufruf aus. Der erste A9-Lauf `20261216T213250.196141Z` scheiterte
an 6.261 Bildschirmzyklen bei 6.262 Eintritten in die Spielschleife.
Der genaue Abbruchpunkt war in diesem Lauf noch nicht aufgezeichnet.

Die Zusatzprobe unter `.local-build/astra-lichtstart-5526e2c5/` verwendet
dieselbe private A9-Sicherung wie die [Vorlagenprobe](#lichtvorlagen-in-a9).
Drei Aufrufe bis zum Ladeabschluss und die gezielte Wiederanlage am
Spieler nutzen `Light2`. Anschließend prüft das Spiel auf Veranlassung
des Beobachters die gemischte Schreibweise, eine fehlende Datei und
die Wiederverwendung des freigewordenen Platzes. Nur der erste
`Light2`-Aufruf liest die Vorlage. Die sieben Rust-Antworten sind
getrennt protokolliert. Die 12.289.224 gemeinsamen Bytes bis zum
Türvergleich stimmen zwischen Referenz und beiden neuen Varianten überein.

## Spielschleife beim Beenden

Bei `--rust-calls` zählt der Beobachter die Eintritte in `GameLoop`,
die abgeschlossene Mausverarbeitung und die direkt anschließende
Abfrage `NativeInputTerminated`. Die Prüfung des Spiellinks verlangt
die beiden tatsächlichen Aufrufe in dieser Reihenfolge. Aufrufe innerhalb
der Mausverarbeitung und vor dem Eintritt in die Schleife zählen separat
vom geprüften Abbruchpunkt.

Endet der letzte Durchlauf genau dort, muss `gfProgramIsRunning` nach
der Rückkehr falsch sein. Die Hauptschleife muss den Abschluss melden.
Nur dann gibt es einen Bildschirmzyklus weniger als Schleifeneintritte.
Endet das Spiel vor dem nächsten Eintritt, bleibt die Zahl der vorherigen
Zyklen vollständig. Eine fehlende Messung oder ein Widerspruch lässt
den Lauf scheitern. Die [Auswertung](calls.py) prüft weiterhin jedes
Paar aus Entscheidung und Nachbereitung sowie alle Wechselaktionen.
Die Zähler stehen unter `bildschirmzyklen` in `bericht.json` und in
der Tabelle zum Beenden in `BERICHT.md`.

Auf Baum `452919b6` bestanden A9 in `20261216T214830.282391Z` und
das Postfach in `20261216T214948.929452Z` mit wechselseitigem Kaltladen.
Im gesonderten Durchlauf unter
`.local-build/astra-spielende-452919b6/` löst die private Probe
ein SDL-Schließereignis nach der Mausverarbeitung aus. Bei 6.130
Eintritten blieben 6.129 vollständige Zyklen. Beim Schließen vor dem
nächsten Eintritt nach dem Kaltladen blieben alle 2.049 Zyklen erhalten.
Die Gegenproben und die Grenze für den älteren, noch nicht so erfassten
Lauf sind dort in `BERICHT.md` dokumentiert.

## Lichtwege in A9

Auf Baum `f9dd7393` erreichte A9 in Lauf `20261216T220051.436691Z`
455 von 603 Rust-Funktionen, das Postfach `20261216T220212.714069Z` erreichte 344.
Der neue Export blieb in beiden regulären Szenen einschließlich
Kaltladen unbenutzt. Die [Probe am Spielerlicht](#anlage-von-lichtquellen-in-a9)
unter `.local-build/astra-lichtweg-452919b6/` erfasst im geladenen
A9-Sektor dagegen 19.172 Schritte ohne und 49 Schritte mit
Fensterprüfung sowie sieben Sichtlinien. Alle sieben Sichtlinien
waren blockiert. Freie Sichtlinien sind durch die nativen Tests belegt.

Das private Prüfprogramm spielt die tatsächlich erhaltenen Feld-
und Kantenantworten in den unveränderten C++-Funktionen nach.
Bei allen 19.228 Aufrufen stimmen Koordinaten, Reihenfolge, Abbruch
und Ergebnis. Auf die 19.228 Zielfeldabfragen folgen insgesamt
11.339 Süd- und 11.881 Ostkantenabfragen. Der Spielvergleich mit
der ursprünglichen Engine und beiden Varianten liefert 12.289.224
gleiche gemeinsame Bytes. Die zusätzliche Aufrufspur von 1.201.584
Bytes ist nur im Rust-Lauf vorhanden.
