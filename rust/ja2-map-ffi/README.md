# Strategische Karte

## Kartenfilter

Mit `P710_RUST_MAP` wählt `Strategic/Map Screen Interface Border.cpp` die
Regeln aus [ja2-core](../ja2-core/src/map.rs). Ohne den Schalter läuft der
ursprüngliche C++-Pfad. Der [Adapter](src/lib.rs) übergibt fünf Bytes
für Orte, Minen, Teams, Miliz und Gegenstände. `ja2_map_filters` liefert
den Zustand, die Reihenfolge der zu ändernden Schaltflächen und den
Folgeschritt. C++ prüft die Indizes vor der ersten Änderung. Erst danach
fragt es nach Miliz oder Reiseziel und führt die Meldung oder den von
`ja2_map_items` bestimmten Abbruch aus. Alle Zeiger bleiben in C++.

Der Unterschied zwischen dem Wert 1 und einem beliebigen Wert ungleich 0
ist hier relevant. Teams und Gegenstände lassen sich nur aus dem Zustand
0 aktivieren. Die drei anderen Umschalter schalten bei 1 aus und sonst
ein. Bei Konflikten schaltet der Filter nur Felder mit dem Wert 1 aus.

`python3 -B rust/parity.py map --milestone --save-tests` prüft die fünf
Umschalter und zwei direkte Aktivierungen mit allen Kombinationen aus
0, 1, 2 und 255. Die 255.201 Prüfungen erfassen unter anderem unveränderte
Schaltflächenbits, verdeckte und fehlende Knöpfe, vier Zeichenanforderungen,
Sektorabfragen, Meldungswahl und Abbrüche. C++ und Rust liefern 602.112
gleiche Bytes mit SHA-256
`0d509a46b383e0eab37a7c8129e8f82e37543e1ae3638b5b948d39a0c8f5bfe9`.
Die 45 zusätzlichen Prüfungen verändern unter anderem die Feldreihenfolge,
die Anzahl, einen späteren Index und die Entscheidung für den Abbruch.

Der vollständige Vergleich dauerte 128,7 s mit 220 C++- und 221 Rust-CTests,
8 Formatprüfungen, 4 Prüfungen mit C++-Sanitizern, 666 Cargo-Tests,
zwei separaten Fixture-Tests und 123 Python-Tests.
Der Spielstandvergleich dauerte 80,0 s und der Release-Menütest 14,1 s.

## Farbansichten

[Die Anzeigeregeln](../ja2-core/src/map/display.rs) bestimmen für die
vier Umschalter, die vier direkten Aktivierungen und die Initialisierung
der Knöpfe den Modus, die betroffenen Filter und Schaltflächen sowie
die nötigen Neuzeichnungen. `ja2_map_display` übergibt die Änderungen per
Wert. `ja2_map_air_action` unterscheidet beim Abbruch einer Planung
zwischen dem Aufruf und dem Verlassen der Luftraumansicht. Die übrigen
Ansichten nutzen `ja2_map_items`. Krankheit und Wetter löschen nur den
Filterwert 1. Die Informationsansicht löscht jeden gesetzten Wert.

C++ führt die Aktionen in der ursprünglichen Reihenfolge aus. Der
Krankheitshinweis hängt von einer Kampagnenvariable ab. Die Hinweise für
Wetter und Information erscheinen je einmal pro Prozess. Der Test
`strategic.map_display` kontrolliert mit abgefangenen Aufrufen auch den
Wechsel zur Oberfläche und die Servermeldung. Er variiert alle 256
Modusbytes mit neun Befehlen und acht Ausgangsmustern. 147.847 Prüfungen
und 1.622.016 Prüfbytes stimmen überein. SHA-256 ist
`0b86bd87e1d69ef175360a99e7d5292d3f21e8b8642b198b601558b3e29a3187`.
37 zusätzliche Prüfungen verfolgen die Änderungen aus der Rust-Schnittstelle
bis zur Schaltfläche, zum Kartenmodus und zum Abbruch.

Der vollständige Vergleich dauerte 136,5 s mit 221 C++- und 223 Rust-CTests,
8 Formatprüfungen, 6 Prüfungen mit C++-Sanitizern, 669 Cargo-Tests,
zwei separaten Fixture-Tests und 123 Python-Tests.
Der Spielstandvergleich dauerte 76,8 s und der Release-Menütest 22,7 s.

## Kartengeometrie

[Die Geometrie](../ja2-core/src/map/geometry.rs) berechnet die vier
Layoutvarianten, Rahmen, Raster, Zeilen, Beschriftungen, Positionsfelder,
Knöpfe, Sektorabfragen und Bildschirmpositionen. Die Werte gehen über
`ja2_map_view`, `ja2_map_border`, `ja2_map_hit` und `ja2_map_screen`
an drei C++-Dateien. Dort bleiben die Schriftmessungen, die Ausgabe
über Zeiger und die Wiederherstellung des Hintergrunds. Die beiden
Schriftmessungen liefern im Test bewusst unterschiedliche Höhen.

Bei einer Mausabfrage wird der Abstand zum Ursprung vor dem Vergleich
auf 16 Bit verengt. Die rechte Grenze hängt von der Zellbreite ab, die
untere liegt bei Ansichtshöhe plus sieben. Negative Schrittweiten bleiben
prüfbar. Bei einem Divisor von null lässt Rust die beiden Ausgaben
unangetastet. Dieser Fall hat keinen definierten C++-Vergleich.

`strategic.map_geometry` prüft die Auflösungskennungen −1 bis 7 mit
je drei Bildschirmmaßen und Versätzen, einschließlich der 16-Bit-Überläufe
bei den breiten Schaltflächen. Für jede Kombination werden alle 256
Sektoren hin und zurück umgerechnet. 45.684 Prüfungen ergeben 278.532
gleiche Bytes mit SHA-256
`ff92136d88ef39210e58b8541d1b2b4331813b34cea5e15998e14990ec697a6b`.
Die 13 zusätzlichen Prüfungen erfassen geänderte Rückgaben bis zur
Position des wiederhergestellten Hintergrunds und das Nullraster.

Der vollständige Vergleich dauerte 122,8 s mit 222 C++- und 225 Rust-CTests,
8 Formatprüfungen, 8 Prüfungen mit C++-Sanitizern, 675 Cargo-Tests,
zwei separaten Fixture-Tests und 123 Python-Tests.
Der Spielstandvergleich dauerte 81,5 s und der Release-Menütest 14,2 s.

## Teamliste

[Die Sortierregeln](../ja2-core/src/map/roster.rs) behandeln Namen,
Aufgabe, Schlafstatus, Ort, Ziel, Vertragsende und ID. Die Tastenwahl
und die Umkehr der Richtung laufen über `ja2_map_sort_mode`.
`ja2_map_sort_pair` entscheidet, ob die beiden IDs die Plätze tauschen.
Bei gleicher Fahrzeugzuweisung bleibt die Fahrzeugnummer auch bei
umgekehrter Hauptrichtung aufsteigend. Die Sortierung nach Schlafstatus
unterscheidet exakt 0 und 1. `ja2_map_sort_location` und
`ja2_map_sort_expiry` bestimmen den Ortswert und den Vertragswert.

C++ behält die Liste, die Auswahl, die Zeiger, den Namensvergleich und
die Abfragen der Reiserouten. Für die ersten drei Kriterien wird ein
veränderter Eintrag erneut gelesen. Für die übrigen vier bleibt der
anfängliche Wert der äußeren Schleife erhalten. Diese beginnt an Platz
eins, die innere an Platz null. Selbst bei leerem erstem Platz können
daher noch Zielabfragen stattfinden.

`strategic.map_roster` kombiniert sechs Belegungsmuster mit sieben
Kriterien und vier Richtungsbytes. 6.063 Prüfungen erfassen auch Lücken,
gleiche Schlüssel, wiederholte IDs, negative Werte und die Reihenfolge
sämtlicher abgefangener Zielabfragen. Die 30.728 Prüfbytes haben SHA-256
`0af23ac6737b651011e9ffc812ec3f3d4d43231195a6455a2097a0995790e4ca`.
Acht zusätzliche Prüfungen verändern die Wahl des Kriteriums, die
Tauschentscheidung, den Ortswert und das Vertragsende. Die Matrix ruft
die Sortierung ohne Beibehaltung der Auswahl auf.

Der vollständige Vergleich dauerte 162,0 s mit 223 C++- und 227 Rust-CTests,
8 Formatprüfungen, 10 Prüfungen mit C++-Sanitizern, 683 Cargo-Tests,
zwei separaten Fixture-Tests und 123 Python-Tests.
Der Spielstandvergleich dauerte 69,9 s und der Release-Menütest 14,0 s.

## Auswahl und Navigation

[Der Auswahlkern](../ja2-core/src/map/selection.rs) verwaltet die 260
Markierungen als Werte. `ja2_map_select` setzt, löscht, invertiert oder
markiert ein geschlossenes Intervall. Beim Zurücksetzen kann eine gültige
Zeile erhalten bleiben. `ja2_map_counts` zählt nur den Wert 1. Für den
Mehrfachtest läuft der separate 8-Bit-Zähler bei 256 über.

`ja2_map_walk` erzeugt die Kandidatenfolge für Vorwärts, Anfang, Ende
und Rückwärts. Bei der Suche nach dem letzten Eintrag entfällt Platz null.
Der virtuelle Platz hinter der Liste kostet beim Umlauf einen Versuch.
Die Gültigkeit jeder Zeile und die Eignung prüft die Engine erst bei
Bedarf. Der erste Treffer beendet die Suche. Der gemeinsam mit den
Ereignissen genutzte Adapter wurde zusätzlich mit allein aktiviertem
Ereignisschalter geprüft.

Die native Matrix vergleicht 130.636 Bytes mit SHA-256
`170eb2d0b7777fd019d6510a53d75126806adce09cc89e4318ff3c00c68bb596`.
32.919 gemeinsame Prüfungen und 30 zusätzliche Aufrufprüfungen decken
auch vertauschte Endpunkte, Lücken und abgewiesene Kandidaten ab.

Der vollständige Vergleich dauerte 143,8 s mit 224 C++- und 229 Rust-CTests,
8 Formatprüfungen, 12 Prüfungen mit C++-Sanitizern, 687 Cargo-Tests,
zwei separaten Fixture-Tests und 126 Python-Tests.
Der Spielstandvergleich dauerte 81,4 s und der Release-Menütest 14,0 s.

## Teamgruppen

[Die Regeln für die Teamliste](../ja2-core/src/map/panel.rs) bestimmen
die sichtbaren Zeilen und den ersten Eintrag nach einem Wechsel. Kleinere
Auflösungen zeigen 22 oder 34 Zeilen. Bei 1280×720 sind es höchstens 57,
ab der Auflösungs-ID 5 höchstens 51. Der Vertrag für die bislang leere
Anzeige berücksichtigt die vorzeichenbehaftete Differenz zur Zeilenzahl.

Bei normalem Klick hat Strg Vorrang vor Umschalt. Ein Rechtsklick
mit einer der beiden Tasten in der Aufgabenspalte setzt oder entfernt
die passende Gruppe. Maßgeblich sind Aufgabe, Sektor und Ebene, beim
gemeinsamen Training auch das Merkmal. Für Fahrzeuginsassen gelten eigene
Regeln. Beim Entfernen genügt die gleiche Fahrzeugnummer auch dann, wenn
die angeklickte Person selbst keine Insassenzuweisung hat.

Die native Matrix umfasst 270 Kombinationen aus Auflösung und Platzlimit,
180 Scrollfälle und 128 Klickfälle mit vollständigem Auswahlpuffer.
34.654 gemeinsame Prüfungen liefern 138.616 Bytes mit SHA-256
`7c57d9619ade9cdc6ad89f5ef7fb1ca888ebcfa8e8f053bcdb3da87f8ee8b03d`.
1.070 zusätzliche Prüfungen ändern gezielt die vier Rust-Rückgaben.
Die Scrollmatrix setzt die aktive Zeile vor dem echten Wechselaufruf auf
das Ziel. Den Profilwechsel prüft der Spieltest.

Der vollständige Vergleich dauerte 131,6 s mit 225 C++- und 231 Rust-CTests,
8 Formatprüfungen, 14 Prüfungen mit C++-Sanitizern, 693 Cargo-Tests,
zwei separaten Fixture-Tests und 127 Python-Tests.
Der Spielstandvergleich dauerte 79,8 s und der Release-Menütest 14,9 s.

## Zeilenhervorhebung

[Der Kern](../ja2-core/src/map/highlight.rs) steuert die Hervorhebung für
Aufgaben, Schlaf und Ziel. Bei der Gruppenmarkierung wird vor Addition
des Listenanfangs auf ein vorzeichenbehaftetes Byte gekürzt. Die Zielzeile
ist dagegen absolut. Außerhalb der 260 Plätze gilt eine Markierung in
Rust als nicht gesetzt. Unzulässige Pufferzugriffe dienen nie als Referenz.

Die Höhe zum Neuzeichnen wird erst nach Kürzung auf 16 Bit begrenzt.
Die native Matrix prüft 2.646 Fälle einschließlich beider Werte des
Netzwerkflags. Die Pfeile haben eine eigene Scrollregel und zeichnen
die aktive Zeile zuerst, gegebenenfalls ein zweites Mal in der Auswahl.
Die Engine fragt die Schrifthöhe weiterhin einmal pro Zeichenvorgang ab.
Eine Probe mit wechselnder Höhe kontrolliert die Reihenfolge.

35.234 gemeinsame Prüfungen liefern 130.208 Bytes mit SHA-256
`51591e88cf31cd09c2893f7a64e9027fa7c773eb3e5bcca923d850b5ce9b0e6c`.
88 weitere Prüfungen verändern gezielt die Rückgaben der fünf Exporte.

Der vollständige Vergleich dauerte 104,5 s mit 226 C++- und 233 Rust-CTests,
8 Formatprüfungen, 16 Prüfungen mit C++-Sanitizern, 698 Cargo-Tests,
zwei separaten Fixture-Tests und 127 Python-Tests.
Der Spielstandvergleich dauerte 72,6 s und der Release-Menütest 13,9 s.

## Meldungsleiste

[Der Kern](../ja2-core/src/map/messages.rs) bestimmt die Freigabe der
Schaltflächen und die Schieberposition. Die Mausposition relativ zum
oberen Rand wird auf ein Byte gekürzt. Die Rückrichtung rundet zur
nächsten Meldung, die Darstellung schneidet auf ganze Pixel ab.
Linksklick bewegt eine Zeile, Rechtsklick eine Seite. Gedrückthalten
wiederholt die Aktion ab 100 ms mit getrennten Zeiten je Richtung.
Beim Drücken der linken Maustaste nach oben zählt das Hintergrundflag
des Mausbereichs. Sonst zählt das Flag der Schaltfläche.

151.294 gemeinsame Prüfungen liefern 592.944 Bytes mit SHA-256
`f6eca1c722c351133e6a81024a02a804d4e02df3dbc476b723ac68d44a470dc2`.
Die Matrix prüft die Seitenlängen 6 und 9, sämtliche relativen
Mauspositionen eines Bytes, 64 Kombinationen von Tastenereignissen,
Hilfe, 99 und 100 ms sowie den Überlauf der Uhr. 77 zusätzliche
Prüfungen ändern die drei Rust-Rückgaben. Die vorhandenen Ringfunktionen
unter `P710_RUST_SAVE` bleiben separat schaltbar. Der Vergleich mit
allein aktiviertem Spielstandschalter bestand ebenfalls.

Der vollständige Vergleich dauerte 95,9 s mit 227 C++- und 235 Rust-CTests,
8 Formatprüfungen, 18 Prüfungen mit C++-Sanitizern, 703 Cargo-Tests,
zwei separaten Fixture-Tests und 129 Python-Tests.
Der Spielstandvergleich dauerte 78,1 s und der Release-Menütest 14,6 s.

## Zeitsteuerung

[Der Zeitkern der Karte](../ja2-core/src/map/time.rs) behandelt die
Zeitstufenpfeile und den Zeittext. Die Hilfe hat Vorrang vor dem Abbruch
einer Routenplanung. Rechtsklick auf den schnelleren Pfeil setzt den
Halt zur nächsten Stunde. Die Freigabe der Tasten und die Mausbereiche
beim Sperren des Zeitraffers werden getrennt entschieden. Die bestehende
Engine prüft weiterhin, ob Zeitraffer im jeweiligen Spielzustand erlaubt
ist, und führt die Anfragen aus.

3.072 Klickkombinationen prüfen die Priorität der Ereignisse, die Zahl
der Hilfe- und Zielabfragen und die ausgelöste Aktion. Dazu kommen
28 Tastenzustände, zwölf Schritte für die Mausbereiche und 224 Farbfälle
einschließlich der 500-ms-Grenze beim Überlauf der Uhr.
21.297 gemeinsame Prüfungen liefern 76.000 Bytes mit SHA-256
`caae74c34e6ceb605b122d5f8f7eaf1e8f290a51605b8b26cacb42c2bbf5a390`.
31 weitere Prüfungen verändern die Rückgaben der fünf Exporte.

Der vollständige Vergleich dauerte 123,0 s mit 228 C++- und 237 Rust-CTests,
8 Formatprüfungen, 20 Prüfungen mit C++-Sanitizern, 708 Cargo-Tests,
zwei separaten Fixture-Tests und 129 Python-Tests.
Der Spielstandvergleich dauerte 70,1 s und der Release-Menütest 13,3 s.
