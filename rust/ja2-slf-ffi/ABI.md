# C-Schnittstelle für den SLF-Reader

Beide Funktionen lesen jeweils einen SLF-Header oder einen Verzeichniseintrag.
bfVFS übergibt die tatsächliche Dateigröße beziehungsweise den geprüften
Verzeichnisoffset. bfVFS behält Dateibesitz, Mount-Pfade, Namensauflösung und
das Lesen der Nutzdaten. Rust liest die Ganzzahlen explizit in Little Endian.

Die Statuswerte sind `JA2_SLF_OK`, `JA2_SLF_INVALID` und bei
Verzeichniseinträgen `JA2_SLF_INACTIVE`. Nur bei Erfolg ist die Ausgabe
definiert. Inaktive Einträge führen zu keiner Ausgabe. Der Header liefert
Offset und Anzahl der Verzeichniseinträge. Ein aktiver Eintrag liefert Offset
und Länge der Nutzdaten. Die Längen sind Bytezahlen. Die ABI weist ungültige
Daten als Status aus. Der aufrufende bfVFS-Loader behandelt fehlerhafte Archive
wie im C++-Pfad als fehlgeschlagene Initialisierung.

# Safety

Ein von null verschiedener Eingabepuffer muss während des Aufrufs lesbar
sein und mindestens 532 Bytes beim Header oder 280 Bytes beim Eintrag
enthalten. Die übergebene Pufferlänge muss exakt der jeweiligen Größe
entsprechen. Ein von null verschiedener Ausgabepuffer muss für den
jeweiligen Ausgabetyp korrekt ausgerichtet und beschreibbar sein. Eingabe und
Ausgabe dürfen sich nicht überschneiden. Der Aufrufer behält beide Puffer.
Rust speichert keine Zeiger und gibt keine Referenzen auf Eingabedaten zurück.
