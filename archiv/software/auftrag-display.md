# AUFTRAG: Display-Messung, grafische Oberfläche und Waveform-Labor

Stand 11.12.2026 · von Traum

> **Nachträge** (Claude, nach Angaben von Traum):
> - 12.12.2026: Auf dem Panel steht „F61H“. Verbaut ist damit das GDEM0154F61H mit Controller **SSD2681**, nicht der JD79660. Wie unter KONTEXT vorgesehen, gilt der SSD2681.
> - 12.12.2026: Traum hat freigegeben, dass PRs nach grünen Prüfungen ohne Rückfrage gemergt werden (CLAUDE.md). „Nicht selbst mergen“ unter REIHENFOLGE entfällt. Die Freigabe vor dem ersten Refresh mit eigener LUT bleibt.
> - 17.12.2026, Entscheidungen von Traum: Die undokumentierten Herstellerbefehle E9, EF, F6 und A5 dürfen in der Folge des Herstellers gesendet werden. Der Treiber entsteht als eigene Umsetzung ohne neues Crate. Das MTP darf mit 0x92, 0xA3 und 0xA4 rein lesend gesichert werden. BUSY-Zeitgrenze 60 s.
> - 17.12.2026: Teil 1 ist gemessen (`docs/software/display-messung.md`). GPIO13 ist lesbar und das MTP gesichert (`docs/software/waveform/werk-mtp.bin`). Teil 3 ruht weiter, bis ein dokumentierter, flüchtiger LUT-Weg vorliegt.
- 17.12.2026: KONTEXT, Teil 1 und Teil 3 (Schritt 1) auf den SSD2681 umgestellt. Grundlage ist die Auswertung in `docs/software/display-ssd2681.md`. Die absoluten Regeln aus Teil 3 gelten unverändert. Die frühere Regel „SSD2681-Code nie auf das verbaute Panel“ setzte einen JD79660 voraus und ist ersetzt durch: JD79660-Code nie auf das verbaute Panel.

Lies vorher CLAUDE.md und docs/software/spezifikation.md. Dieser Auftrag ergänzt beide. Wo er abweicht, gilt dieser Auftrag, und CLAUDE.md und Spezifikation werden im selben PR angepasst.

## KONTEXT

- Verbautes Panel: Good Display GDEM0154F61H, 200 x 200, Schwarz/Weiß/Gelb/Rot, Controller SSD2681. Aufdruck „F61H“ auf dem Panel, bestätigt von Traum am 12.12.2026. Das Waveshare-Datenblatt des Boards nennt dagegen den Controller JD79660AA; zu ihm passt das mechanisch gleiche Panel GDEM0154F51H. Diese Angabe des Waveshare-Datenblatts gilt für das verbaute Panel nicht.
- Waveshare nennt 20 s Voll-Refresh und 15 s im schnellen Modus, Good Display 12 s im schnellen Modus. Ein Teil-Refresh ist nicht angegeben.
- Good Display führt das mechanisch gleiche Panel inzwischen als GDEM0154F61H mit Controller SSD2681 (gleiche Maße, gleiche 24-polige FPC mit 0,5 mm Raster, 20 s / 12 s). Die Downloads auf https://www.good-display.com/product/555.html gehören zum F61H.
- JD79660-Code und -Register NIEMALS auf das verbaute Panel anwenden. Dazu gehören die Init der Waveshare-Komponente `epaper_1in54g` und des Waveshare-Beispiels V1 sowie die ESPHome-Sequenzen (insbesondere 0x4D, PSR 0F/29, BTST mit 7 Byte, PLL 08, A5 mit Datenbyte, E6 5D). Die vollständige Liste steht in `docs/software/display-ssd2681.md`.
- Unterlagen für das verbaute Panel (Auswertung und Quellen in `docs/software/display-ssd2681.md`):
  - SSD2681 Advance Information Rev 1.0 (Okt. 2025) und Spezifikation GDEM0154F61H Rev 1.0 (15.05.2026), Download auf https://www.good-display.com/product/555.html
  - Beispielcode von Good Display (A32-GDEM0154F61H) ohne Lizenzangabe: nur als Referenz für die Befehlsfolge. Lizenzklarer Beleg derselben Bytefolge: Waveshare `epd1in54g_V2.py` (MIT-Text im Dateikopf). `EPD_1in54g_V2.cpp` enthält dieselbe Folge, aber keinen Lizenztext.
  - Waveshare-Komponente `epaper_1in54g` (MIT): nur für Struktur (SPI, BUSY-Warten, GPIO6), nicht für die Init.
- BUSY (GPIO8) ist laut SSD2681-Datenblatt LOW, solange der Controller arbeitet. Die Panel-Versorgung (GPIO6) ist laut Waveshare bei LOW eingeschaltet. Beides am Board bestätigen und die Pintabelle in CLAUDE.md ergänzen.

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

Jeder Teil ist ein eigener Branch und ein eigener PR.

## TEIL 1: Display-Messreihe (Branch fw/display-messung)

Ziel: herausfinden, wie schnell das G-Panel ein neues Bild zeigen kann.

Regeln für alle Varianten:

- Nur Befehle senden, die im SSD2681-Datenblatt dokumentiert sind. Ausnahmen sind die undokumentierten Herstellerbefehle 0xE9 01 (Spezifikation F61H, Abschnitt 10.2) und für Variante 3 `EF 01`, `F6 24`, `EF 00` und 0xA5 ohne Daten, genau in der Folge des Herstellers. Traum hat sie am 17.12.2026 freigegeben.
- Nie senden: OTP/MTP-Befehle (0x90, 0x91, 0xA2), VCOM-Programmierung (0x80, 0x82 mit MTP_VCM), PSR mit Soft-Reset oder LUT_EN=1, nicht dokumentierte Opcodes, JD79660-Befehle (siehe KONTEXT).
- Ablauf: GPIO6 LOW, mindestens 20 ms warten, Reset, BUSY HIGH abwarten (eigene Vorsicht, keine Herstellervorgabe). Wartezeit auf BUSY auf 60 s begrenzen (Entscheidung Traum 17.12.2026); bei Zeitüberschreitung abbrechen und das Panel stromlos schalten, statt weitere Befehle zu senden. Nach jedem Refresh `02 00` (POF mit Pflicht-Datenbyte), BUSY abwarten, `07 A5` (DSLP).
- Mindestens 180 s zwischen zwei Messungen. Nur zwischen 15 und 35 °C laut SHTC3.

Je Variante dreimal die Zeit von 0x12 DRF bis BUSY HIGH messen und die SHTC3-Temperatur dazuschreiben:

1. Voll-Refresh, Bild mit allen vier Farben (Herstellersequenz aus Spezifikation F61H 10.2: E9 01, PON, DTM mit 10 000 Byte, DRF)
2. Voll-Refresh, Bild nur Schwarz/Weiß
3. Schneller Modus nach der F61H-Sequenz des Herstellers (E9 01, EF 01, F6 24, EF 00, E0 02, E6 5C, A5 ohne Daten, PON). Lizenzklarer Beleg: Waveshare `epd1in54g_V2.py` (MIT). Er gibt eine feste Temperatur vor, deshalb nur im Bereich von 15 bis 35 °C. Nach höchstens 5 schnellen Refreshs ein Voll-Refresh nach Variante 1.
4. Teilfenster über 0x83 PTLW, 200 x 24 px. Erst nach den Varianten 1 bis 3 und erst, wenn geklärt ist, ob PTLW 5 oder 9 Byte erwartet (das Datenblatt widerspricht sich). Danach PTLW mit PMODE=0 und ein Voll-Refresh. Höchstens 5 Teil-Refreshs in Folge. Zeigt das Panel kein sinnvolles Teil-Update, ist das ein Ergebnis.
5. Die Fast-Init aus ESPHome für den JD79660 entfällt am verbauten Panel. In display-messung.md nur die Gegenüberstellung zur F61H-Sequenz dokumentieren (`jd79660.py` MIT, der C++-Teil steht unter GPLv3 und ist nur gelesen).
6. Eigene Waveform: Die Prüfung im Datenblatt ist erledigt (siehe Teil 3, Schritt 1). Am Board ist nichts zu tun.

Zusätzlich am Board: die Pegel von BUSY und GPIO6, die Reset-Pulsbreite (Hersteller und Waveshare V2 50 ms LOW; die JD79660-Varianten von Waveshare und ESPHome 2 ms; das IDF-Beispiel des Boards 20 ms) und die Farbzuordnung 00 Schwarz, 01 Weiß, 10 Gelb, 11 Rot mit Vollflächen bestätigen.

Je Variante Geisterbilder und Farbstich festhalten (Traum beschreibt oder fotografiert).

Ergebnis: Tabelle in docs/software/display-messung.md. Die schnellste Variante ohne sichtbare Schäden wird Standard für die Oberfläche. Ist keine schneller als etwa 10 s, wird die Oberfläche trotzdem gebaut.

## TEIL 2: Oberfläche (Branch core/oberflaeche)

### Architektur

- Bildschirme und Menüs als reine Zustandslogik in cerebro-core: Zustand plus Tastenereignis ergibt neuen Zustand. Zeichnen über embedded-graphics auf ein generisches DrawTarget mit BinaryColor. Kein Hardwarezugriff im Core.
- Framebuffer 1 Bit je Pixel (200 x 200 = 5000 Byte). cerebro-epd wandelt beim Senden in 2 Bit je Pixel für das G-Panel um.
- Anzeige-Trait mit Fähigkeiten: erwartete Refresh-Dauer, Teil-Refresh ja oder nein. Ein späteres Schwarz/Weiß-Panel mit 0,3 s Teil-Refresh muss ohne Änderung der Oberfläche schneller laufen. Mit Teil-Refresh zeichnet die Oberfläche nur geänderte Bereiche.
- cerebro-epd so aufbauen, dass ein zweiter Controller (JD79660 für ein F51H-Panel) als eigene Implementierung des Anzeige-Traits ergänzt werden kann. Auswahl per Einstellung, nicht per Autoerkennung.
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

Erledigt am 17.12.2026 (`docs/software/display-ssd2681.md`):

- Der SSD2681 hat keinen dokumentierten Befehl, eine LUT zu schreiben oder zu lesen. Die Werks-Waveform liegt als komprimierte LUT im MTP; ihr Format ist nicht dokumentiert. Mit LUT_EN=1 würde der Chip nur das Laden abschalten, einen Weg zum Beschreiben gibt es nicht. Vorhanden ist 0x83 PTLW für ein Teilfenster.
- Nach der Regel „fehlt die Dokumentation: stoppen“ ruht Teil 3 deshalb. Die Anfrage an Good Display steht in `docs/software/display/anfrage-good-display.md`; Traum schickt sie ab.
- Die Schritte 2 bis 5 beginnen erst, wenn ein dokumentierter, flüchtiger LUT-Weg vorliegt und Traum zugestimmt hat. Dann finden sie am verbauten Panel statt, weil das F61H das Originalpanel ist.
- Das MTP darf rein lesend gesichert werden, ausschließlich mit 0x92 RMTP, 0xA3 und 0xA4 (Freigabe Traum 17.12.2026). Voraussetzung ist, dass GPIO13 am Board lesbar ist. Ablage als `docs/software/waveform/werk-mtp.bin`, nur zur Sicherung.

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
