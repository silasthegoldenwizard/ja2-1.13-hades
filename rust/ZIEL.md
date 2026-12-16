# Ziel des JA2-1.13-Rust-Ports

Wir migrieren die JA2-eigene Engine und Spiellogik schrittweise vollständig
in sicheres, idiomatisches Rust. Spieler sollen dieselben Spieldaten,
Spielstände und Mods nutzen können und die vertraute Spielmechanik von
JA2 1.13 behalten.
Jeder integrierte Zwischenstand bleibt baubar und lauffähig.

## Umfang

- Die erste nachweisbare Zielplattform ist Linux x86-64 im Einzelspieler.
  Linux RISC-V64 bleibt ein eigenes Plattformziel mit eigenen Prüfnachweisen.
- Dazu gehören auch die heute noch in C++ liegenden JA2-eigenen Aufrufer,
  Zustände und die Ressourcenverwaltung. Eine Rust-Funktion hinter einem
  optionalen Schalter ist ein Zwischenschritt.
- Fremdbibliotheken und Betriebssystemschnittstellen dürfen über schmale,
  geprüfte Grenzen angebunden bleiben. Unvermeidbares `unsafe` gehört an
  diese Grenzen. Besitz, Lebensdauer und Puffergrößen müssen dort belegt sein.
- Bewusste Verhaltensänderungen erfordern die ausdrückliche vorherige
  Zustimmung des Nutzers. Halte die betroffene Regel, die bisherigen und die
  gewünschten Ergebnisse sowie die Entscheidung fest.

## Modding und Erweiterbarkeit

Bestehende Mods sollen unverändert funktionieren. Die Rust-Engine soll
XML- und INI-Dateien wie bisher auswerten und die vorhandenen
Lua-Schnittstellen erhalten. Bieten mehrere Quellen dieselbe Datei an,
sollen die bisherigen Prioritätsregeln des virtuellen Dateisystems (VFS)
weiterhin bestimmen, welche Fassung das Spiel lädt.

Spieldaten und Spiellogik sollen getrennt sein, soweit der jeweilige
Migrationsschritt dies ohne Verhaltensänderung erlaubt. Neue
Funktionsgruppen sollen klar abgegrenzte, dokumentierte und unabhängig
testbare Schnittstellen haben. Die Verarbeitung der Dateiformate soll
in Rust-Bibliotheken gekapselt sein, die später auch Editoren und externe
Werkzeuge ohne die laufende Engine nutzen können. Ein Modding-SDK, neue
öffentliche APIs und Editoren bleiben spätere Vorhaben.

Grundspiel, Originaldaten und Nutzerprofile bleiben getrennt. Das Grundspiel
soll offline ohne Administratorrechte, Telemetrie oder ungefragte Übertragungen
laufen. Spieler sollen die Herkunft und aktive Reihenfolge ihrer Mods sehen,
einen früheren Stand wiederherstellen und ohne Mods starten können. Auch
Total Conversions und native Erweiterungen bleiben möglich. Für Mods gibt
es keine Pflicht zu Signaturen, zentraler Freigabe, einer Sandbox, einer
bestimmten Bezugsquelle oder einer Onlineverbindung. Native Module können
die Rechte des Spielprozesses nutzen.

## Architekturentscheidungen F01 bis F09

Beschlossen am 16.12.2026 für die jeweils nächste betroffene Schnittstelle.
F01 und F02 haben Priorität P0, F03 bis F09 Priorität P1. Es gilt Variante C,
bei F02 mit B als Zwischenstufe. Die Entscheidungen beschreiben das Ziel.
Die [Übergabe](WEITERARBEIT.md) nennt den erreichten Stand. Die
[Prüfanleitung](PARITAET.md#vergleich-mit-dem-original) beschreibt den
Vergleich mit dem Original.

Interne Modelle sollen mit den Daten wachsen können. Begründe technische
Grenzen und schütze die verfügbaren Ressourcen. Prüfe historische Feldbreiten
beim Import und Export. Spieleinstellungen und spielerische Grenzen bleiben
bis zu einer ausdrücklichen Entscheidung erhalten. Bevorzuge bestehende
Module und die Standardbibliothek. Neue Crates brauchen einen konkreten Zweck.

### F01 Sicheres Ersetzen eines Spielstands

`SaveGame` und `SaveInventoryPoolQ` ersetzen heute Dateien getrennt.
Vor Übernahme der Schreibsteuerung alle Dateien eines Platzes, Fehlerstellen,
Leser und den verbindlichen Wechsel erfassen. Hauptdatei und optionale
`.IPQ` bilden eine Generation. Auch das Fehlen der Begleitdatei gehört dazu.

Die neue Generation getrennt vorbereiten. Erst nach geprüfter Vollständigkeit,
korrektem Inhalt, erfolgreichem Abschluss und nachgewiesener Beständigkeit
Erfolg melden. Beim ersten Speichern gibt es keinen Vorgänger. Nach jedem
erfolgreichen Ersatz genau eine vorherige gültige Generation als Rückfall
erhalten. Bei Ablehnung bleiben beide bisherigen Stände erhalten. Ein defekter
Stand darf den intakten Rückfall nie verdrängen.

Das Wiederanlaufverfahren erst nach Prüfung von VFS, Profildateisystem
und allen Lesern wählen. Das native Speicherformat bleibt offen. Maßstab
ist der [Neustart vor und nach jedem Übergabepunkt](PARITAET.md#unterbrochenes-speichern).

### F02 Geschützte Übernahme beim Laden

`LoadSavedGame` verändert die laufende Partie schon vor dem Öffnen. Vor
Übernahme der Ladesteuerung deshalb alle Wirkungen auf Welt, temporäre
Karten, Dialoge, Uhr, Flags, Rückrufe und Ressourcen erfassen.

In Stufe B zuerst öffnen, vollständig lesen und Größen, Versionen, Verweise,
Mods und Begleitdateien prüfen. Diese Vorprüfung schützt noch nicht vor
späten Fehlern. Für Stufe C die neue Welt getrennt aufbauen oder sämtliche
verbleibenden Wirkungen nachweislich rücknehmbar machen.
Erst die gültig verknüpfte Welt darf die alte ersetzen. Auch bei einem späten
Fehler müssen temporäre Dateien und die [Spielbarkeit der laufenden Partie](PARITAET.md#abgelehntes-laden)
erhalten bleiben. Definierte Fehlerregeln einzelner XML-Importe gelten weiter.

### F03 Unabhängige Originalreferenz

Ein gemeinsam geänderter Helfer kann denselben Fehler in beiden Varianten
verdecken. Vor gemeinsamer Änderung oder Entfernung eines Originalpfads die
letzte fachlich gültige C/C++-Fassung je betroffenem Teil außerhalb des
ausgelieferten Spiels sichern. Dafür vorhandene Git-Objekte und Berichte
nutzen. Ein dauerhafter zweiter Engine-Fork ist entbehrlich.

Das Originalobjekt muss sich unabhängig und für die geprüfte Berechnung
ohne Rust-Import wiederherstellen lassen. Vor und nach der Ablösung am
Verbraucher Übernahme, Folgeaktion, Fehlerwege und eine erkannte
[Kontrollabweichung](PARITAET.md#vergleich-mit-dem-original) nachweisen.

### F04 Identität und Lebensdauer

`SoldierRuntimeReference::Resolve` prüft Platz und Instanzkennung, weil
ein Platz neu belegt werden kann. Vor neuen dauerhaften Verweisen
typisierte Definition, persistente Instanz, Laufzeitreferenz und Platz
trennen. Mod-Herkunft und Namensraum mitführen.
Historische IDs, Leerwerte und Breiten an der Formatgrenze abbilden, ohne
alte Spielstände neu zu nummerieren. Umordnung, Löschen, Wiederbelegung,
fehlende und doppelte Ziele prüfen. Nicht darstellbare Exporte kontrolliert
abweisen.

### F05 Karten und Koordinaten

`SetWorldSize` kann die Kartenbreite ändern. Ein Feldindex ist deshalb
nur mit den Maßen der zugehörigen Karte eindeutig.
Vor neuen Welt- oder Wegschnittstellen mit lokalen Kartenmaßen und geprüfter
Flächenberechnung arbeiten. Index, Position, Versatz, Sektor, Ebene und
Bildkoordinaten als eigene Typen führen. An Rändern, bei negativen Versätzen,
Breitenwechsel, Sektorwechsel und Rückkehr die klassische Nachbarreihenfolge,
Rundung, Kosten und Sichtregeln prüfen. Größere Welten und ein neues
Höhenmodell bleiben eigenständige Erweiterungen.

### F06 Zeit, Zufall und Ereignisse

Gleiche Endbilder können eine andere Reihenfolge bei
`ProcessPendingGameEvents` verbergen. Vor größeren Änderungen an
Ereignissen, KI oder Zufall eine kurze Szene mit synchronisierten
externen Eingaben reproduzieren. Jede Variante berechnet
ihre Folgezustände selbst. Eingabe, Tick, Pause, Zufallsquelle, Abrufgrenze,
Rückgabe, Zustand und Rückrufe in logischer Reihenfolge vergleichen. Eine
zusätzliche Zufallsabfrage oder vertauschte Aktion muss beim ersten
Unterschied auffallen. Generator und Spielregeln bleiben erhalten.

### F07 Daten, Versionen und Mods

Welche Quelle Vorrang hat und welche Teilübernahmen zulässig sind, hängt
vom Lader ab. Die [XML-Fälle im VFS](ja2-text-ffi/README.md#vfs-priorität)
bilden einen ersten Vergleich. Vor dem nächsten neuen Datenmodell
Auflösung, Formatleser, fachliche Validierung und Übernahme trennen.
Logische ID, Schema und Version, Quelle, Profil, Mod-Reihenfolge und
Konfliktregel mitführen. Bestandsleser, Prioritäten und definierte
Teilübernahmen mit losen und archivierten Quellen, umgekehrten Prioritäten,
Duplikaten, Lücken und späten Fehlern prüfen.

Beim ersten konkreten Bedarf für ein neues menschenlesbares Autorenformat
verwenden wir RON. Das Modell bleibt für weitere Leser offen. Vorhandenes
JSON, XML, INI und andere erforderliche Formate bleiben kompatibel. Kein
zusätzlicher paralleler JSON-Import. Serde und weitere Abhängigkeiten
gesondert bewerten und vorab freigeben lassen.

### F08 Grafikpakete und Weltbezug

`LoadTileSurface` verknüpft Grafik und Struktur. Ein Bildaustausch kann
die Lage oder Struktur eines Objekts verändern.
Vor neuer Ersetzungslogik logische Grafik-ID, Frames, Anker, Palette,
Transparenz, Hilfsdaten und JSD-Strukturbezug von der Bildkodierung trennen.
STI, PCX, TGA und erforderliche Altformate erhalten. Zuerst eine Kachel,
eine Animation und ein UI-Symbol jeweils mit unverändertem STI und gezieltem
PNG-Ersatz prüfen. Bei Bestandsbildern müssen die vereinbarten Pixel und
Parameter stimmen, bei neuer Gestaltung Anker, Klickbereiche, Kollision,
Sicht und Spielverhalten. SVG erst bei Bedarf mit begrenzter Rasterisierung
einführen. WebP und weitere Formate bleiben zurückgestellt.

### F09 Ressourcen und FFI

Bei Kacheln kann `pAuxData` aus der Struktur geliehen oder eine eigene
Kopie sein. Vor jedem Besitzerwechsel genau eine für die Freigabe
zuständige Stelle benennen. Erwerb, Leihe, Gültigkeit, Kapazität,
letzte Nutzung, Rückrufe, Wiedereintritt, Abbruch, Rückfall und Freigabe
klären. Der bisherige Besitzer bleibt bis zum belegten Wechsel verantwortlich.
Wiederverwendung einer Kennung, späte Rückrufe, Ablehnung ohne unerlaubte
Änderung und genau eine Freigabe prüfen. Die sicheren Kern-Crates bleiben
frei von `unsafe`.
Unvermeidbare Ausnahmen in schmalen Adaptern begründen.

## Überlappende KI-Bewegungen als langfristiges Architekturziel

Bei KI-Zügen mit vielen Einheiten sollen Spieler früher wieder handeln
können. Ein späterer optionaler Modus soll unabhängige Bewegungen zeitlich
überlappend und in natürlichem Tempo zeigen. Kürzere Wartezeiten und
natürliche Bewegungen haben Vorrang vor einer aufwendigen grafischen
Modernisierung.

Bei ohnehin anstehenden Arbeiten trennen wir Spiellogik, Zeitsteuerung,
Ereignisverarbeitung und Darstellung so weit, wie es ohne erheblichen
Mehraufwand und ohne Verhaltensänderung möglich ist. Die Spielregeln,
die Reihenfolge der Simulationsschritte und Zufallsaufrufe sowie die
Unterbrechungslogik bleiben erhalten.

Diese Leitlinie begründet für die laufende Migration weder einen eigenen
Entwicklungsauftrag noch zusätzliche Abnahmekriterien. Bereits abgenommene
Module müssen dafür nicht erneut bearbeitet werden. Der optionale Modus
und dafür nötige größere Umbauten bleiben einem späteren Schritt
vorbehalten. Dann vergleichen wir den Modus mit dem klassischen Ablauf.
Bei jeder Unterbrechung soll die Darstellung genau den Spielzustand
zeigen, in dem der Spieler eingreifen kann.

## Woran wir Fortschritt erkennen

Für jede Funktionsgruppe unterscheiden wir vier Nachweise.

1. **Implementiert** bedeutet, dass der Rust-Kern und seine Tests vorliegen.
2. **Verglichen** bedeutet, dass die festgelegten Fälle mit der unabhängigen
   C++-Referenz übereinstimmen. Deterministische Ausgaben vergleichen wir
   bytegenau. Eingabebereich und offene Abweichungen bleiben sichtbar.
3. **Im Spielpfad belegt** verlangt einen nachgewiesenen Aufruf über den
   tatsächlichen Verbraucher und eine Beobachtung des relevanten Ergebnisses.
   Ein erfolgreicher Link oder Programmstart reicht dafür nicht.
4. **Abgelöst** bedeutet, dass die geprüfte Rust-Implementierung regulär
   genutzt wird und die JA2-eigene C++-Implementierung im Produkt entfallen
   kann. Die Referenz bleibt für Regressionstests reproduzierbar.

Für den Gesamtabschluss müssen die JA2-eigenen Funktionsgruppen abgelöst
sein. Reproduzierbare Spielabläufe einschließlich Laden, Speichern und
erneutem Laden prüfen das Zusammenspiel. Dabei einen beobachtbaren Zustand
speichern, anschließend verändern und nach dem Laden den wiederhergestellten
Zustand mit der Referenz vergleichen.

Eigene reproduzierbare Vergleichsfälle mit der C++-Referenz sollen die
Kompatibilität von Spieldaten und Mods auch bei abweichenden Einstellungen
belegen. Dazu gehört etwa die Auswahl derselben Datei bei konkurrierenden
VFS-Quellen. Ungeprüfte Mod-Varianten, offene Abweichungen und ungetestete
Plattformen werden ausdrücklich ausgewiesen. Weder Zeilenzahlen noch die
Anzahl der Schalter ergeben einen belastbaren Fertigstellungsgrad.

Die Nachweise sollen unabhängig vom Ausführungsweg reproduzierbar sein.
Für längere Läufe kann Scientific Computing die Aufträge verwalten.
Maßgeblich bleiben bei gleichen Eingaben die verglichenen Ausgaben und
Spielzustände. Die vier Nachweisstufen gelten auch bei direkter Ausführung.

Der [Arbeitsstand](WEITERARBEIT.md) nennt die nächsten Schritte. Die
[Prüfanleitung](PARITAET.md) erklärt, wie wir die Nachweise erzeugen.
