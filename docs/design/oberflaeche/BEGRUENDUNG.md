# Begründung (Entwurf 1)

Der erste Teil beschreibt den Entwurf für 200 × 200 vom 20.12.2026. Was sich für 128 × 296 hochkant geändert hat, steht am Ende.

**Idee.** Cerebro hängt am Hals und ist ein Zettel zum Mitnehmen. Jeder Bildschirm ist deshalb ein kleiner Papierstreifen: oben und unten Perforation mit Stanzkerben, dazwischen Blöcke mit einem Etikett auf der Linie, wie beim Beschriften eines Ordners. Die drei Gerätetasten erscheinen als Symbole in der Fußzeile (links zwei kleine, rechts die große REC-Taste), so wie sie am Gehäuse liegen. Wer die Tasten sieht, weiß, was sie jetzt tun, ohne Text zu lesen.

**Gegenüber dem Ist-Stand.**
- Hierarchie: Die Kopfzeile ist keine schwarze Leiste mehr. Schwarz bleibt für das Wichtige: Kalenderblatt, Auswahl, REC-Banner.
- Der Start hat drei klar getrennte Blöcke (Datum, Termin, Briefing) statt einer gleichrangigen Textliste. Das Datum ist ein Kalenderblatt mit Ringlöchern.
- Aufnahme ist auf den ersten Blick eindeutig: gefülltes schwarzes Banner mit Punkt und REC, bei Pause nur Umriss mit zwei Balken.
- Menü und Aufgaben nutzen Tastenkappen und Kästchen statt reiner Nummern. Das Kästchen bereitet das spätere Abhaken vor.
- Meldungen haben je einen Stempel (Haken, Ausrufezeichen, Pfeile, Funkfächer) als schnellen Anker, Leerzustände ein schlafendes Gesicht.
- Einheitliches System: ein Raster, drei Elemente (Perforation, Etikett, Tastensymbol), keine Animation, nur Schwarz und Weiß.

**Grenzen und offene Punkte.**
- Plugin-Namen im Menü zeigen höchstens 20 Zeichen (mit Std-Markierung 16), längere werden mit „…“ gekürzt. Aufgabentexte zeigen 17 Zeichen mit Fälligkeit, 24 ohne. Die Datenfelder selbst bleiben unverändert.
- Das Briefing nutzt 5 Zeilen in 7 × 13 und füllt den Bildschirm bis y 183. Mehr ist nicht möglich.
- Englisch geprüft bei Start, Menü, WLAN-Zugang, Aufnahme, Aufgaben, Meldung. Längere Wörter passen, die Tastenbeschriftung musste auf kurze Wörter („wählen“, „select“) gekürzt werden.
- Die Fußzeile verlangt je Bildschirm eigene Tastenhinweise. Bei sehr langen Übersetzungen (über 12 Zeichen je Hinweis) wird sie knapp.

## Hochkant, 128 × 296 (22.12.2026)

Stil, Elemente und Schriften bleiben, nur die Aufteilung ist neu.

- **Hinweise neben den Tasten.** Die Tasten sitzen jetzt an der rechten Kante. Ihre Symbole sind deshalb Reiter am rechten Bildrand, genau auf Höhe der Taste, davor das Wort. Eine Fußzeile mit Tasten gibt es nicht mehr.
- **Die Tasten geben das Raster vor.** RUNTER und REC teilen das Bild in drei Felder. Etikett links und Tastenhinweis rechts teilen sich eine Zeile und ersetzen die eigenen Etikettzeilen.
- **Kopf und Fuß getauscht.** Oben ist neben HOCH nur Platz für den Akku. WLAN, wartende Aufnahmen und Stand stehen unten.
- **Keine kleinere Schrift.** 128 Pixel fassen 15 Zeichen in F8 und 10 in F12. Statt zu verkleinern, bricht die Oberfläche um: Aufgaben stehen auf zwei bis drei Zeilen, das Passwort auf zwei. Titel, von denen ein Wort nicht in F12 passt, stehen in F8 (zum Beispiel „Einstellungen“).
- **Kürzere Wörter:** „Gesichert“ statt „Gespeichert“, „Sync läuft“ statt „Synchronisiere“, „speichern“, „Marker“. Das Wort „WLAN“ entfällt; ohne Verbindung steht ein Kreuz neben den Balken.
- **Im Menü** entfallen die Nummern, ein Stern markiert das Standard-Plugin.

Grenzen: Wörter über 15 Zeichen (F8) oder 17 Zeichen (F7) werden ohne Trennstrich hart umbrochen. Plugin-Namen im Menü zeigen 15 Zeichen, mit Stern 13. Das Briefing zeigt sieben Zeilen.
