# Hades Core im Spiel testen

Mit [playtest.py](../playtest.py) vergleichst du zwei Spielprogramme in
derselben Szene. Du brauchst die [vorbereitete Umgebung](../PARITAET.md#voraussetzungen-und-wiederverwendung)
auf DEB13-JA2, das englische Einzelspielerprofil und eigene Spieldaten.
Jeder Lauf nutzt ein temporäres Profil und einen eigenen Xvfb-Bildschirm.

## Erster Vergleich

Starte im Projektstamm. Der folgende Test wechselt nur den Gameplay-Timer,
prüft drei Speicherzyklen und lädt Spielstände in neuen Prozessen.
Die Leistungsmessung bleibt aus.

```sh
python3 -B rust/playtest.py timer --save --no-performance
```

## Gesamtvergleich

Mit `gesamt` tritt das reine C++-Spiel gegen den Build mit allen
Rust-Gruppen an. Für den Austausch von Spielständen in beide Richtungen
genügt dieser Aufruf.

```sh
python3 -B rust/playtest.py gesamt --save --no-performance
```

Für eine konkrete Szene wähle einen der folgenden Befehle. Der erste
öffnet die Postfachhilfe und prüft die Mausbegrenzung im Laptop.
Der zweite prüft das Scrollen im ersten Sektor A9. Beide prüfen die
Tonausgabe. `--rust-calls` zählt tatsächliche Rust-Aufrufe und schaltet
die Zeitmessung aus.

```sh
python3 -B rust/playtest.py gesamt --mail-help --laptop-clip --rust-calls --sound
python3 -B rust/playtest.py gesamt --sector-scroll --rust-calls --sound
```

## Wo die Ergebnisse liegen

Unter `.local-build/current-dev/reports/<UTC-Zeit>/` findest du
`BERICHT.md` mit Ergebnis und Grenzen, `bericht.json` mit den Befehlen
sowie die Einzelberichte für C++ und Rust. Testprofile und Spielstände
werden nach dem Lauf entfernt.

## Messverfahren

`python3 -B rust/playtest.py timer --release --save` vergleicht drei
Release-Paare. Mit `--overhead` prüfst du den Aufwand der Messung.
Erfolgreiche Messreihen liegen lokal in `.local-build/current-dev/performance/`.
Vergleiche nur dieselbe Szene unter denselben Bedingungen. Bewerte
Abweichungen im Spielverhalten getrennt von der Geschwindigkeit.

## Testkatalog vom 16. Dezember 2026

[Alle Szenen und Prüfergebnisse](TESTKATALOG-20261216.md) · [Rust-Aufrufe](TESTKATALOG-20261216.md#rust-aufrufe-im-spiel) · [Speichern in A9](TESTKATALOG-20261216.md#spielstand-in-a9) · [Messverfahren](TESTKATALOG-20261216.md#messverfahren)

<details>
<summary>Gesamtvergleich, Postfach und Maus</summary>

- [Gesamtvergleich](TESTKATALOG-20261216.md#gesamtvergleich)
- <a name="rust-aufrufe-im-spiel"></a>[Rust-Aufrufe im Spiel](TESTKATALOG-20261216.md#rust-aufrufe-im-spiel)
- <a name="postfach-und-spielstände"></a>[Postfach und Spielstände](TESTKATALOG-20261216.md#postfach-und-spielstände)
- <a name="zeigerposition-in-a9"></a>[Zeigerposition in A9](TESTKATALOG-20261216.md#zeigerposition-in-a9)
- <a name="mausposition-und-fenstergrenzen"></a>[Mausposition und Fenstergrenzen](TESTKATALOG-20261216.md#mausposition-und-fenstergrenzen)
- <a name="mausbegrenzung-am-laptop"></a>[Mausbegrenzung am Laptop](TESTKATALOG-20261216.md#mausbegrenzung-am-laptop)
- <a name="fenster-und-maus"></a>[Fenster und Maus](TESTKATALOG-20261216.md#fenster-und-maus)

</details>

<details>
<summary>Weltuhr, Strategie und Bücher</summary>

- <a name="strategische-ereignisse"></a>[Strategische Ereignisse](TESTKATALOG-20261216.md#strategische-ereignisse)
- <a name="weltuhr"></a>[Weltuhr](TESTKATALOG-20261216.md#weltuhr)
- <a name="laufende-weltuhr"></a>[Laufende Weltuhr](TESTKATALOG-20261216.md#laufende-weltuhr)
- <a name="uhrformat"></a>[Uhrformat](TESTKATALOG-20261216.md#uhrformat)
- <a name="pause-und-zeitstufen"></a>[Pause und Zeitstufen](TESTKATALOG-20261216.md#pause-und-zeitstufen)
- <a name="logbuch-und-finanzbuch"></a>[Logbuch und Finanzbuch](TESTKATALOG-20261216.md#logbuch-und-finanzbuch)
- <a name="dokumentenarchiv"></a>[Dokumentenarchiv](TESTKATALOG-20261216.md#dokumentenarchiv)
- <a name="programmwechsel"></a>[Programmwechsel](TESTKATALOG-20261216.md#programmwechsel)

</details>

<details>
<summary>A.I.M., Dossiers und Verträge</summary>

- <a name="browser"></a>[Browser](TESTKATALOG-20261216.md#browser)
- <a name="titelleiste-und-leuchten"></a>[Titelleiste und Leuchten](TESTKATALOG-20261216.md#titelleiste-und-leuchten)
- <a name="sortierung"></a>[Sortierung](TESTKATALOG-20261216.md#sortierung)
- <a name="porträtseiten"></a>[Porträtseiten](TESTKATALOG-20261216.md#porträtseiten)
- <a name="dossierwechsel"></a>[Dossierwechsel](TESTKATALOG-20261216.md#dossierwechsel)
- <a name="kontaktfenster"></a>[Kontaktfenster](TESTKATALOG-20261216.md#kontaktfenster)
- <a name="bildstörungen"></a>[Bildstörungen](TESTKATALOG-20261216.md#bildstörungen)
- <a name="verfügbarkeit-und-wartezeiten"></a>[Verfügbarkeit und Wartezeiten](TESTKATALOG-20261216.md#verfügbarkeit-und-wartezeiten)
- <a name="vertragsentscheidung"></a>[Vertragsentscheidung](TESTKATALOG-20261216.md#vertragsentscheidung)
- <a name="vertragskosten-und-auswahl"></a>[Vertragskosten und Auswahl](TESTKATALOG-20261216.md#vertragskosten-und-auswahl)
- <a name="einstellung"></a>[Einstellung](TESTKATALOG-20261216.md#einstellung)

</details>

<details>
<summary>Anreise, Kampagnenstart und Spielstand in A9</summary>

- <a name="buchdateien"></a>[Buchdateien](TESTKATALOG-20261216.md#buchdateien)
- <a name="gespeicherter-vertrag"></a>[Gespeicherter Vertrag](TESTKATALOG-20261216.md#gespeicherter-vertrag)
- <a name="ereignisfolge"></a>[Ereignisfolge](TESTKATALOG-20261216.md#ereignisfolge)
- <a name="tageswechsel"></a>[Tageswechsel](TESTKATALOG-20261216.md#tageswechsel)
- <a name="profilwahl-im-spiel"></a>[Profilwahl im Spiel](TESTKATALOG-20261216.md#profilwahl-im-spiel)
- <a name="zahlenlisten-im-spiel"></a>[Zahlenlisten im Spiel](TESTKATALOG-20261216.md#zahlenlisten-im-spiel)
- <a name="alternative-anreise"></a>[Alternative Anreise](TESTKATALOG-20261216.md#alternative-anreise)
- <a name="ereignisse-im-spielstand"></a>[Ereignisse im Spielstand](TESTKATALOG-20261216.md#ereignisse-im-spielstand)
- <a name="pausentaste"></a>[Pausentaste](TESTKATALOG-20261216.md#pausentaste)
- <a name="erster-sektor"></a>[Erster Sektor](TESTKATALOG-20261216.md#erster-sektor)
- <a name="spielstand-in-a9"></a>[Spielstand in A9](TESTKATALOG-20261216.md#spielstand-in-a9)

</details>

<details>
<summary>Kartenansichten, Sortierung und Auswahl</summary>

- <a name="kartenfilter"></a>[Kartenfilter](TESTKATALOG-20261216.md#kartenfilter)
- <a name="farbansichten"></a>[Farbansichten](TESTKATALOG-20261216.md#farbansichten)
- <a name="sektoren"></a>[Sektoren](TESTKATALOG-20261216.md#sektoren)
- <a name="sortierbefehle"></a>[Sortierbefehle](TESTKATALOG-20261216.md#sortierbefehle)
- <a name="zwei-verträge"></a>[Zwei Verträge](TESTKATALOG-20261216.md#zwei-verträge)
- <a name="tastennavigation"></a>[Tastennavigation](TESTKATALOG-20261216.md#tastennavigation)
- <a name="gruppenwahl"></a>[Gruppenwahl](TESTKATALOG-20261216.md#gruppenwahl)
- <a name="auswahlpfeile"></a>[Auswahlpfeile](TESTKATALOG-20261216.md#auswahlpfeile)
- <a name="meldungsring"></a>[Meldungsring](TESTKATALOG-20261216.md#meldungsring)
- <a name="zeittext"></a>[Zeittext](TESTKATALOG-20261216.md#zeittext)

</details>

<details>
<summary>Trupps, Fahrzeuge und Tagespläne</summary>

- <a name="gruppenkennungen"></a>[Gruppenkennungen](TESTKATALOG-20261216.md#gruppenkennungen)
- <a name="gruppenformat"></a>[Gruppenformat](TESTKATALOG-20261216.md#gruppenformat)
- <a name="truppzeilen"></a>[Truppzeilen](TESTKATALOG-20261216.md#truppzeilen)
- <a name="truppabfragen"></a>[Truppabfragen](TESTKATALOG-20261216.md#truppabfragen)
- <a name="fahrzeugsitze"></a>[Fahrzeugsitze](TESTKATALOG-20261216.md#fahrzeugsitze)
- <a name="patrouillenwege"></a>[Patrouillenwege](TESTKATALOG-20261216.md#patrouillenwege)
- <a name="tagespläne"></a>[Tagespläne](TESTKATALOG-20261216.md#tagespläne)
- <a name="sektormarkierungen"></a>[Sektormarkierungen](TESTKATALOG-20261216.md#sektormarkierungen)
- <a name="ansehen-und-aktivität"></a>[Ansehen und Aktivität](TESTKATALOG-20261216.md#ansehen-und-aktivität)
- <a name="fortschrittsmeldungen"></a>[Fortschrittsmeldungen](TESTKATALOG-20261216.md#fortschrittsmeldungen)

</details>

<details>
<summary>Postfach und Dokumente</summary>

- <a name="postfachseiten"></a>[Postfachseiten](TESTKATALOG-20261216.md#postfachseiten)
- <a name="betreffsortierung"></a>[Betreffsortierung](TESTKATALOG-20261216.md#betreffsortierung)
- <a name="nachrichtentext"></a>[Nachrichtentext](TESTKATALOG-20261216.md#nachrichtentext)
- <a name="dokumentennavigation"></a>[Dokumentennavigation](TESTKATALOG-20261216.md#dokumentennavigation)
- <a name="seitenumbruch"></a>[Seitenumbruch](TESTKATALOG-20261216.md#seitenumbruch)
- <a name="dokumentenspeicher"></a>[Dokumentenspeicher](TESTKATALOG-20261216.md#dokumentenspeicher)
- <a name="zusatzdokument"></a>[Zusatzdokument](TESTKATALOG-20261216.md#zusatzdokument)
- <a name="xml-auswahl-zusätzlicher-dokumente"></a>[XML-Auswahl zusätzlicher Dokumente](TESTKATALOG-20261216.md#xml-auswahl-zusätzlicher-dokumente)
- <a name="dokumentenliste"></a>[Dokumentenliste](TESTKATALOG-20261216.md#dokumentenliste)
- <a name="konkurrierende-dokumentquellen"></a>[Konkurrierende Dokumentquellen](TESTKATALOG-20261216.md#konkurrierende-dokumentquellen)
- <a name="nachricht-entfernen"></a>[Nachricht entfernen](TESTKATALOG-20261216.md#nachricht-entfernen)
- <a name="postfachaktionen"></a>[Postfachaktionen](TESTKATALOG-20261216.md#postfachaktionen)
- <a name="sichtbare-postfachzeilen"></a>[Sichtbare Postfachzeilen](TESTKATALOG-20261216.md#sichtbare-postfachzeilen)
- <a name="nachrichtenseiten"></a>[Nachrichtenseiten](TESTKATALOG-20261216.md#nachrichtenseiten)

</details>

<details>
<summary>Text, Meldungen, Spielstände und Ton</summary>

- <a name="textquellen"></a>[Textquellen](TESTKATALOG-20261216.md#textquellen)
- <a name="textumbruch"></a>[Textumbruch](TESTKATALOG-20261216.md#textumbruch)
- <a name="textkürzung"></a>[Textkürzung](TESTKATALOG-20261216.md#textkürzung)
- <a name="zeilenlisten"></a>[Zeilenlisten](TESTKATALOG-20261216.md#zeilenlisten)
- <a name="meldungswege"></a>[Meldungswege](TESTKATALOG-20261216.md#meldungswege)
- <a name="taktische-meldungen"></a>[Taktische Meldungen](TESTKATALOG-20261216.md#taktische-meldungen)
- <a name="meldungston-in-a9"></a>[Meldungston in A9](TESTKATALOG-20261216.md#meldungston-in-a9)
- <a name="anzeige-der-kartenmeldungen"></a>[Anzeige der Kartenmeldungen](TESTKATALOG-20261216.md#anzeige-der-kartenmeldungen)
- <a name="textdarstellung"></a>[Textdarstellung](TESTKATALOG-20261216.md#textdarstellung)
- <a name="spielstandköpfe"></a>[Spielstandköpfe](TESTKATALOG-20261216.md#spielstandköpfe)
- <a name="dateioperationen"></a>[Dateioperationen](TESTKATALOG-20261216.md#dateioperationen)
- <a name="tonausgabe"></a>[Tonausgabe](TESTKATALOG-20261216.md#tonausgabe)

</details>

<details>
<summary>Schaltflächen, Maus und Eingaben</summary>

- <a name="blumengalerie"></a>[Blumengalerie](TESTKATALOG-20261216.md#blumengalerie)
- <a name="anlegen-der-schaltflächen"></a>[Anlegen der Schaltflächen](TESTKATALOG-20261216.md#anlegen-der-schaltflächen)
- <a name="zeichnen-der-schaltflächen"></a>[Zeichnen der Schaltflächen](TESTKATALOG-20261216.md#zeichnen-der-schaltflächen)
- <a name="imp-hauptseite"></a>[I.M.P.-Hauptseite](TESTKATALOG-20261216.md#imp-hauptseite)
- <a name="beschriftungsfarben"></a>[Beschriftungsfarben](TESTKATALOG-20261216.md#beschriftungsfarben)
- <a name="klickfolge"></a>[Klickfolge](TESTKATALOG-20261216.md#klickfolge)
- <a name="freigabe-von-schaltflächen"></a>[Freigabe von Schaltflächen](TESTKATALOG-20261216.md#freigabe-von-schaltflächen)
- <a name="gemeinsame-bilder-im-spiel"></a>[Gemeinsame Bilder im Spiel](TESTKATALOG-20261216.md#gemeinsame-bilder-im-spiel)
- <a name="gesperrte-schaltflächen"></a>[Gesperrte Schaltflächen](TESTKATALOG-20261216.md#gesperrte-schaltflächen)
- <a name="zustand-der-schaltflächen-im-spiel"></a>[Zustand der Schaltflächen im Spiel](TESTKATALOG-20261216.md#zustand-der-schaltflächen-im-spiel)
- <a name="registrierung-im-spiel"></a>[Registrierung im Spiel](TESTKATALOG-20261216.md#registrierung-im-spiel)
- <a name="regionssuche-im-spiel"></a>[Regionssuche im Spiel](TESTKATALOG-20261216.md#regionssuche-im-spiel)
- <a name="maushilfe-im-postfach"></a>[Maushilfe im Postfach](TESTKATALOG-20261216.md#maushilfe-im-postfach)
- <a name="zustellung-an-mausregionen"></a>[Zustellung an Mausregionen](TESTKATALOG-20261216.md#zustellung-an-mausregionen)
- <a name="eingaben-im-spiel"></a>[Eingaben im Spiel](TESTKATALOG-20261216.md#eingaben-im-spiel)
- <a name="hilfe-am-postsymbol"></a>[Hilfe am Postsymbol](TESTKATALOG-20261216.md#hilfe-am-postsymbol)

</details>

<details>
<summary>Berichte und Messungen</summary>

- [Wo die Ergebnisse liegen](TESTKATALOG-20261216.md#wo-die-ergebnisse-liegen)
- <a name="szenen-und-nachweise"></a>[Szenen und Nachweise](TESTKATALOG-20261216.md#szenen-und-nachweise)
- [Messverfahren](TESTKATALOG-20261216.md#messverfahren)
- <a name="einordnung-des-ersten-timer-vergleichs"></a>[Einordnung des ersten Timer-Vergleichs](TESTKATALOG-20261216.md#einordnung-des-ersten-timer-vergleichs)
- <a name="menüvergleich-mit-dem-palettenkern"></a>[Menüvergleich mit dem Palettenkern](TESTKATALOG-20261216.md#menüvergleich-mit-dem-palettenkern)
- <a name="streuung-bei-identischen-programmen"></a>[Streuung bei identischen Programmen](TESTKATALOG-20261216.md#streuung-bei-identischen-programmen)

</details>

<details>
<summary>Bildaufbau, Kamera und Scrollen</summary>

- <a name="bildübertragung"></a>[Bildübertragung](TESTKATALOG-20261216.md#bildübertragung)
- <a name="ablauf-des-bildaufbaus"></a>[Ablauf des Bildaufbaus](TESTKATALOG-20261216.md#ablauf-des-bildaufbaus)
- <a name="scrollen-in-a9"></a>[Scrollen in A9](TESTKATALOG-20261216.md#scrollen-in-a9)
- <a name="scrollrichtungen"></a>[Scrollrichtungen](TESTKATALOG-20261216.md#scrollrichtungen)
- <a name="kamerasteuerung"></a>[Kamerasteuerung](TESTKATALOG-20261216.md#kamerasteuerung)
- <a name="sichtgrenzen"></a>[Sichtgrenzen](TESTKATALOG-20261216.md#sichtgrenzen)
- <a name="kartenposition"></a>[Kartenposition](TESTKATALOG-20261216.md#kartenposition)
- <a name="rastergeometrie"></a>[Rastergeometrie](TESTKATALOG-20261216.md#rastergeometrie)

</details>

<details>
<summary>XML, Sprache und Spielstart</summary>

- <a name="xml-ladeablauf"></a>[XML-Ladeablauf](TESTKATALOG-20261216.md#xml-ladeablauf)
- <a name="porträts-und-aim-archiv"></a>[Porträts und A.I.M.-Archiv](TESTKATALOG-20261216.md#porträts-und-aim-archiv)
- <a name="lückenhaftes-aim-archiv"></a>[Lückenhaftes A.I.M.-Archiv](TESTKATALOG-20261216.md#lückenhaftes-aim-archiv)
- <a name="sprachwahl-beim-spielstart"></a>[Sprachwahl beim Spielstart](TESTKATALOG-20261216.md#sprachwahl-beim-spielstart)
- <a name="auflösung-beim-spielstart"></a>[Auflösung beim Spielstart](TESTKATALOG-20261216.md#auflösung-beim-spielstart)
- <a name="startoptionen-und-anzeige"></a>[Startoptionen und Anzeige](TESTKATALOG-20261216.md#startoptionen-und-anzeige)
- <a name="vfs-profilaufbau"></a>[VFS-Profilaufbau](TESTKATALOG-20261216.md#vfs-profilaufbau)
- <a name="plattformdienste"></a>[Plattformdienste](TESTKATALOG-20261216.md#plattformdienste)
- <a name="hauptprogramm"></a>[Hauptprogramm](TESTKATALOG-20261216.md#hauptprogramm)

</details>

<details>
<summary>Ladebilder, Menüs und Eingaben</summary>

- <a name="bildschirmwechsel"></a>[Bildschirmwechsel](TESTKATALOG-20261216.md#bildschirmwechsel)
- <a name="ein--und-ausblenden"></a>[Ein- und Ausblenden](TESTKATALOG-20261216.md#ein--und-ausblenden)
- <a name="auswahl-der-ladebilder"></a>[Auswahl der Ladebilder](TESTKATALOG-20261216.md#auswahl-der-ladebilder)
- <a name="ausgabe-der-ladebilder"></a>[Ausgabe der Ladebilder](TESTKATALOG-20261216.md#ausgabe-der-ladebilder)
- <a name="fortschrittsbalken"></a>[Fortschrittsbalken](TESTKATALOG-20261216.md#fortschrittsbalken)
- <a name="ladehinweise-aus-einem-privaten-profil"></a>[Ladehinweise aus einem privaten Profil](TESTKATALOG-20261216.md#ladehinweise-aus-einem-privaten-profil)
- <a name="eingaben-im-hauptmenü"></a>[Eingaben im Hauptmenü](TESTKATALOG-20261216.md#eingaben-im-hauptmenü)
- <a name="eingabediagnose-bei-aim"></a>[Eingabediagnose bei A.I.M.](TESTKATALOG-20261216.md#eingabediagnose-bei-aim)
- <a name="verschobene-menüschaltflächen"></a>[Verschobene Menüschaltflächen](TESTKATALOG-20261216.md#verschobene-menüschaltflächen)

</details>

<details>
<summary>Intro und Videowiedergabe</summary>

- <a name="start-mit-und-ohne-intro"></a>[Start mit und ohne Intro](TESTKATALOG-20261216.md#start-mit-und-ohne-intro)
- <a name="startbilder-im-bildspeicher"></a>[Startbilder im Bildspeicher](TESTKATALOG-20261216.md#startbilder-im-bildspeicher)
- <a name="videodienste"></a>[Videodienste](TESTKATALOG-20261216.md#videodienste)
- <a name="tonspuren-im-intro"></a>[Tonspuren im Intro](TESTKATALOG-20261216.md#tonspuren-im-intro)
- <a name="beide-startvideos-bis-zum-ende"></a>[Beide Startvideos bis zum Ende](TESTKATALOG-20261216.md#beide-startvideos-bis-zum-ende)
- <a name="smk-bilder-im-bildspeicher"></a>[SMK-Bilder im Bildspeicher](TESTKATALOG-20261216.md#smk-bilder-im-bildspeicher)
- <a name="bink-dienst-mit-avi-testfilmen"></a>[Bink-Dienst mit AVI-Testfilmen](TESTKATALOG-20261216.md#bink-dienst-mit-avi-testfilmen)
- <a name="rgb565-filme"></a>[RGB565-Filme](TESTKATALOG-20261216.md#rgb565-filme)
- <a name="medienquellen"></a>[Medienquellen](TESTKATALOG-20261216.md#medienquellen)

</details>

<details>
<summary>Decoder, Musik und Ton</summary>

- <a name="videodecoder"></a>[Videodecoder](TESTKATALOG-20261216.md#videodecoder)
- <a name="audiodecoder"></a>[Audiodecoder](TESTKATALOG-20261216.md#audiodecoder)
- <a name="audiocache"></a>[Audiocache](TESTKATALOG-20261216.md#audiocache)
- <a name="stimmensteuerung"></a>[Stimmensteuerung](TESTKATALOG-20261216.md#stimmensteuerung)
- <a name="avi-testfilme-mit-ton"></a>[AVI-Testfilme mit Ton](TESTKATALOG-20261216.md#avi-testfilme-mit-ton)
- <a name="musiksteuerung"></a>[Musiksteuerung](TESTKATALOG-20261216.md#musiksteuerung)
- <a name="titellisten"></a>[Titellisten](TESTKATALOG-20261216.md#titellisten)
- <a name="pegel-und-panorama"></a>[Pegel und Panorama](TESTKATALOG-20261216.md#pegel-und-panorama)
- <a name="räumliche-tonquellen"></a>[Räumliche Tonquellen](TESTKATALOG-20261216.md#räumliche-tonquellen)
- <a name="umgebungsklänge"></a>[Umgebungsklänge](TESTKATALOG-20261216.md#umgebungsklänge)

</details>

<details>
<summary>Tageslicht und Wetter</summary>

- <a name="tageslicht-und-temperatur"></a>[Tageslicht und Temperatur](TESTKATALOG-20261216.md#tageslicht-und-temperatur)
- <a name="lichtgruppen-und-wetterhelligkeit"></a>[Lichtgruppen und Wetterhelligkeit](TESTKATALOG-20261216.md#lichtgruppen-und-wetterhelligkeit)
- <a name="wetter-am-zweiten-spieltag"></a>[Wetter am zweiten Spieltag](TESTKATALOG-20261216.md#wetter-am-zweiten-spieltag)
- <a name="tagesprognose-und-terminfolge"></a>[Tagesprognose und Terminfolge](TESTKATALOG-20261216.md#tagesprognose-und-terminfolge)
- <a name="zugestellte-wettertermine"></a>[Zugestellte Wettertermine](TESTKATALOG-20261216.md#zugestellte-wettertermine)
- <a name="gewitter-in-a9"></a>[Gewitter in A9](TESTKATALOG-20261216.md#gewitter-in-a9)

</details>

<details>
<summary>Beleuchtung in A9 und Spielende</summary>

- <a name="lichtknoten-in-a9"></a>[Lichtknoten in A9](TESTKATALOG-20261216.md#lichtknoten-in-a9)
- <a name="grundlicht-in-a9"></a>[Grundlicht in A9](TESTKATALOG-20261216.md#grundlicht-in-a9)
- <a name="trupplicht-in-a9"></a>[Trupplicht in A9](TESTKATALOG-20261216.md#trupplicht-in-a9)
- <a name="türwechsel-in-a9"></a>[Türwechsel in A9](TESTKATALOG-20261216.md#türwechsel-in-a9)
- <a name="lichtstrahlen-in-a9"></a>[Lichtstrahlen in A9](TESTKATALOG-20261216.md#lichtstrahlen-in-a9)
- <a name="lichtvorlagen-in-a9"></a>[Lichtvorlagen in A9](TESTKATALOG-20261216.md#lichtvorlagen-in-a9)
- <a name="anlage-von-lichtquellen-in-a9"></a>[Anlage von Lichtquellen in A9](TESTKATALOG-20261216.md#anlage-von-lichtquellen-in-a9)
- <a name="spielschleife-beim-beenden"></a>[Spielschleife beim Beenden](TESTKATALOG-20261216.md#spielschleife-beim-beenden)
- <a name="lichtwege-in-a9"></a>[Lichtwege in A9](TESTKATALOG-20261216.md#lichtwege-in-a9)

</details>
