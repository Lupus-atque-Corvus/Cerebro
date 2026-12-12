# AUFTRAG: Display-Messung, grafische Oberfläche und Waveform-Labor

Stand 11.12.2026 · von Traum

> **Nachtrag 12.12.2026** (Claude, nach Angaben von Traum):
> - Auf dem Panel steht „F61H“. Verbaut ist damit das GDEM0154F61H mit Controller **SSD2681**, nicht der JD79660. Wie unten unter KONTEXT vorgesehen, gilt der SSD2681; Teil 1 und Teil 3 werden vor Beginn von Teil 1 angepasst. Bis dahin gilt:
>   - Überholt, weil sie einen JD79660 voraussetzten: „SSD2681-Code und -Register NIEMALS auf das verbaute Panel anwenden“ (KONTEXT) und „Versuche damit nur auf einem F61H-Ersatzpanel, nie auf dem Originalpanel“ (Teil 3, Schritt 1).
>   - Stattdessen: JD79660-spezifischen Code und JD79660-Register (auch die Fast-Init-Sequenz aus ESPHome, Teil 1 Variante 5) nicht ungeprüft auf das verbaute Panel anwenden. Die Waveshare-Komponente `epaper_1in54g` ist laut Waveshare für den JD79660 geschrieben; jeder Befehl daraus wird vor dem Senden gegen das SSD2681-Datenblatt (Download auf https://www.good-display.com/product/555.html) geprüft.
>   - Unterlagen für das verbaute Panel sind das SSD2681-Datenblatt und die Spezifikation des GDEM0154F61H. Die JD79660-Angaben (KONTEXT, Teil 1 Variante 6, Teil 3 Schritt 1) gelten nur noch als Hinweis.
>   - LUT-Versuche (Teil 3) am verbauten Panel finden erst statt, wenn der Auftrag angepasst ist und Traum ausdrücklich zugestimmt hat. Die absoluten Regeln aus Teil 3 (kein OTP/MTP, nur flüchtige Register, keine geratenen Werte) gelten unverändert.
> - Merge: Traum hat am 12.12.2026 freigegeben, dass PRs nach grünen Prüfungen ohne Rückfrage gemergt werden (CLAUDE.md). „Nicht selbst mergen“ unter REIHENFOLGE entfällt damit. Die Freigabe vor dem ersten Refresh mit eigener LUT (Teil 3) bleibt.

Lies vorher CLAUDE.md und docs/software/spezifikation.md. Dieser Auftrag ergänzt beide. Wo er abweicht, gilt dieser Auftrag, und CLAUDE.md und Spezifikation werden im selben PR angepasst.

## KONTEXT

- Verbautes Panel: Waveshare 1.54inch e-Paper (G), 200 x 200, Schwarz/Weiß/Gelb/Rot, Controller JD79660AA laut Waveshare-Datenblatt. Vermutlich baugleich mit Good Display GDEM0154F51H (gleicher Controller, gleiche Auflösung, Außenmaß 37,32 x 31,8 x 1,0 mm). Bestätigung über den Aufdruck auf der FPC-Lasche; Traum fotografiert ihn. Steht dort „F61H“, gilt der SSD2681 statt des JD79660 und dieser Auftrag wird vor Teil 1 angepasst.
- Waveshare nennt 20 s Voll-Refresh und 15 s im schnellen Modus, Good Display 12 s im schnellen Modus. Ein Teil-Refresh ist nicht angegeben.
- Good Display führt das mechanisch gleiche Panel inzwischen als GDEM0154F61H mit Controller SSD2681 (gleiche Maße, gleiche 24-polige FPC mit 0,5 mm Raster, 20 s / 12 s). Die Downloads auf https://www.good-display.com/product/555.html gehören zum F61H.
- SSD2681-Code und -Register NIEMALS auf das verbaute Panel anwenden.
- Unterlagen für das verbaute Panel:
  - Panel-Datenblatt: https://files.waveshare.com/wiki/ESP32-S3-ePaper-1.54G/1.54inch_e-Paper_G.pdf
  - Waveshare-ESP-IDF-Komponente für dieses Panel: https://components.espressif.com/components/waveshare/epaper_1in54g (Referenz für Init-Sequenz und Ablauf; Lizenz prüfen, bevor etwas übernommen wird)
- Laut Waveshare-Komponente ist BUSY (GPIO8) LOW, solange der Controller arbeitet, und die Panel-Versorgung (GPIO6) ist bei LOW eingeschaltet. Am Board bestätigen und die Pintabelle in CLAUDE.md ergänzen.

## ENTSCHEIDUNGEN VON TRAUM (11.12.2026)

- Menüs und Bildschirme laufen grafisch über das Display. Lange Wartezeiten bis zum nächsten Bild sind akzeptiert.
- Die Oberfläche nutzt vorerst nur Schwarz und Weiß. Rot und Gelb bleiben ungenutzt.
- Ausnahme von der 180-s-Regel: Während Traum das Gerät aktiv bedient (Menü offen, Bildschirmwechsel per Taste), dürfen Refreshs direkt aufeinander folgen, jeweils erst nach BUSY frei und Panel-Sleep. Im Ruhezustand gilt weiter: höchstens ein Refresh alle 180 s, mindestens einer in 24 h. Alle Refreshs in NVS mitzählen.
- CLAUDE.md (Hardware-Regel E-Paper) und docs/software/spezifikation.md (Abschnitte 2.3 und 3) im selben PR an diese Entscheidungen anpassen.

## REIHENFOLGE

1. F0 aus der Spezifikation abschließen, falls noch nicht geschehen.
2. Teil 2 (Core und Vorschau) kann ohne Board parallel entstehen.
3. Teil 1 zieht den Display-Treiber aus F4 vor.
4. Teil 3 erst nach Teil 1.

Jeder Teil ist ein eigener Branch und ein eigener PR. Nicht selbst mergen.

## TEIL 1: Display-Messreihe (Branch fw/display-messung)

Ziel: herausfinden, wie schnell das G-Panel ein neues Bild zeigen kann.

Je Variante dreimal die Zeit vom Refresh-Befehl bis BUSY frei messen und die SHTC3-Temperatur dazuschreiben:

1. Voll-Refresh, Bild mit allen vier Farben
2. Voll-Refresh, Bild nur Schwarz/Weiß
3. Schneller Modus aus der Waveshare-Demo
4. Teilfenster über das Partial-Window-Register aus dem Datenblatt, kleiner Bereich (z. B. 200 x 24 px)
5. Die undokumentierte Fast-Init-Sequenz aus dem ESPHome-Treiber für den JD79660. Nur als Referenz lesen. Lizenz prüfen (der C++-Teil von ESPHome steht unter GPLv3), Herkunft dokumentieren, nichts ungeprüft übernehmen.
6. Eigene Waveform: hier nur im Datenblatt prüfen, ob der JD79660 ladbare LUT-Register und einen LUT-Lesebefehl hat. Umsetzung in Teil 3.

Je Variante Geisterbilder und Farbstich festhalten (Traum beschreibt oder fotografiert).

Ergebnis: Tabelle in docs/software/display-messung.md. Die schnellste Variante ohne sichtbare Schäden wird Standard für die Oberfläche. Ist keine schneller als etwa 10 s, wird die Oberfläche trotzdem gebaut.

## TEIL 2: Oberfläche (Branch core/oberflaeche)

### Architektur

- Bildschirme und Menüs als reine Zustandslogik in cerebro-core: Zustand plus Tastenereignis ergibt neuen Zustand. Zeichnen über embedded-graphics auf ein generisches DrawTarget mit BinaryColor. Kein Hardwarezugriff im Core.
- Framebuffer 1 Bit je Pixel (200 x 200 = 5000 Byte). cerebro-epd wandelt beim Senden in 2 Bit je Pixel für das G-Panel um.
- Anzeige-Trait mit Fähigkeiten: erwartete Refresh-Dauer, Teil-Refresh ja oder nein. Ein späteres Schwarz/Weiß-Panel mit 0,3 s Teil-Refresh muss ohne Änderung der Oberfläche schneller laufen. Mit Teil-Refresh zeichnet die Oberfläche nur geänderte Bereiche.
- cerebro-epd so aufbauen, dass ein zweiter Controller (SSD2681 für ein F61H-Ersatzpanel) als eigene Implementierung des Anzeige-Traits ergänzt werden kann. Auswahl per Einstellung, nicht per Autoerkennung.
- Eigener Anzeige-Task. Tasten werden sofort verarbeitet, auch während ein Refresh läuft. Nach jedem Refresh zeichnet der Task nur den neuesten Zustand. Zwischenstände werden verworfen, keine Warteschlange von Bildern.
- Jeder Tastendruck bekommt sofort einen kurzen Klick-Ton oder 20 ms Vibration (keine Vibration während einer Aufnahme), weil das Bild nachläuft.
- Drehung um 180 Grad als Einstellung.
- Schrift mit deutschen Umlauten, z. B. die ISO-8859-1-Schriften von embedded-graphics. Vor neuen Abhängigkeiten Traum fragen, wie in CLAUDE.md.

### Gestaltung für ein langsames Display

- Möglichst wenige Bildwechsel: Jeder Bildschirm zeigt so viel wie sinnvoll auf einmal.
- Listen mit 6 bis 7 nummerierten Einträgen pro Seite. Auswahl als invertierte Zeile. Blättern über das Seitenende wechselt die Seite.
- Nur Schwarz und Weiß, kein Dithering, keine Grauflächen. Hervorhebung nur über Invertierung und Rahmen.
- Kopfzeile: Akku, WLAN, Anzahl wartender Aufnahmen, „Stand HH:MM“ statt laufender Uhr.

### Bildschirme (Vorschlag)

1. Start: Datum, nächste Aufgabe oder nächster Termin, Kurzfassung des Tagesbriefings, Kopfzeile
2. Menü: Plugins aus dem Manifest, danach Synchronisieren, WLAN, Einstellungen, Info
3. Aufnahme: einmal beim Start zeichnen: REC, Plugin-Name, Startzeit; kein laufender Zähler. Prüfen, ob der Refresh während der Aufnahme im Mikrofon hörbar ist.
4. Gespeichert oder Fehler: kurze Meldung, danach zurück zu Start
5. Aufgaben: Liste vom Host
6. Einstellungen: Anzeige drehen, Einschalter Taster/Schieber, Ansagen an/aus, Display-Controller
7. Info: Firmware-Version, freier Speicher, IP, Host-Adresse

Bedienung wie in Spezifikation 3.2: HOCH/RUNTER blättern, REC kurz auswählen, REC lang als Standard setzen. Menü schließt nach 30 s ohne Eingabe. Gesprochene Ansagen bleiben als Einstellung, Standard aus.

### Vorschau ohne Board

- Kleines Programm im Workspace (z. B. software/tools/ui-vorschau), das jeden Bildschirm mit Beispieldaten als PNG nach docs/software/ui/ rendert. Die PNGs kommen in den PR, damit Traum die Gestaltung vor dem Flashen sieht.
- Unit-Tests für Menülogik und Zustandswechsel, Snapshot-Vergleich der gerenderten Puffer.

## TEIL 3: Waveform-Labor (Branch fw/waveform-labor)

Ziel: prüfen, ob eine eigene Schwarz/Weiß-Waveform (LUT) das G-Panel schneller macht, ohne es zu beschädigen.

### Absolute Regeln

- NIEMALS OTP- oder MTP-Programmierbefehle senden. Das ist irreversibel und zerstört die Werks-Waveform.
- Eigene LUTs nur in flüchtige Register schreiben. Vorher am Board belegen, dass nach Reset oder Stromtrennung wieder die Werks-Waveform aktiv ist.
- Vor dem ersten Refresh mit einer eigenen LUT: Waveform, Risiko und Testplan Traum zeigen und auf sein ausdrückliches OK im Chat warten.
- Keine Werte raten. Nur Spannungspegel, Frame-Raten und Phasenlängen verwenden, die in der ausgelesenen Werks-LUT vorkommen.

### Schritt 1: Unterlagen

- Panel-Datenblatt nach LUT-Registern, LUT-Lesebefehlen und dem Partial-Window-Register durchsuchen.
- Datenblätter verwandter Chips (JD79661, JD79667, JD79686AB) nur als Hinweis auf die Registerstruktur lesen, nicht als Vorlage.
- Fehlt die Dokumentation für LUT-Register des JD79660: stoppen, Ergebnis an Traum melden und eine Anfrage an den Support von Waveshare oder Good Display formulieren (Traum schickt sie ab).
- Zusätzlich das SSD2681-Datenblatt (Download auf der Good-Display-Seite) auf ladbare LUT-Register prüfen und Traum berichten. Versuche damit nur auf einem F61H-Ersatzpanel, nie auf dem Originalpanel.

### Schritt 2: Werks-LUT auslesen

- Falls ein Lesebefehl existiert: Werks-LUT auslesen, ins Log schreiben und als docs/software/waveform/werk.txt ablegen.
- Struktur dokumentieren: Phasen, Spannungspegel je Übergang, Frames, Dauer.

### Schritt 3: Waveform als Daten in cerebro-epd

- Waveform als Rust-Struktur (Phasen x Übergänge x Spannungspegel x Frames) mit Serialisierung in das Registerformat.
- Pflichtprüfungen als Unit-Tests und als Laufzeitprüfung vor jedem Senden:
  1. DC-Balance: Die Summe aus Spannung mal Zeit ist für jeden Übergang null. Sonst wird die LUT verworfen.
  2. Nur Pegel und Frame-Raten aus der Werks-LUT.
  3. Gesamtdauer und Frame-Zahl innerhalb der Werks-Grenzen.
- Varianten: zuerst die unveränderte Werks-LUT neu geladen (Kontrolle), dann schrittweise verkürzte Schwarz/Weiß-Varianten.

### Schritt 4: Testablauf am Board (erst nach Traums OK)

- Zuerst die Kontrolle: Die neu geladene Werks-LUT muss genauso aussehen wie ohne Laden.
- Je Variante höchstens 5 Bildwechsel, danach ein Voll-Refresh mit der Werks-Waveform.
- Nur zwischen 15 und 35 °C laut SHTC3 testen.
- Abbruch: Bleiben Geisterbilder oder Farbstich nach 3 Voll-Refreshs mit der Werks-Waveform stehen, alle Versuche stoppen und an Traum melden.
- Ergebnisse (Dauer, Temperatur, Bildqualität) in docs/software/display-messung.md.

### Schritt 5: Einsatz

- Eine eigene Waveform wird nur Standard, wenn sie sichtbar schneller ist und nach 50 Bildwechseln mit einem Voll-Refresh alle 5 Wechsel keine bleibenden Spuren zeigt.
- Die Oberfläche aus Teil 2 nutzt sie über den Anzeige-Trait ohne eigene Änderung.

## VOR „FERTIG“ (für jeden Teil)

Prüfungen aus CLAUDE.md (fmt, clippy, test, Firmware-Build), dazu Log-Auszug vom Board mit der gemessenen Dauer je Bildwechsel. Ergebnisse im PR und in der Antwort an Traum nennen.
