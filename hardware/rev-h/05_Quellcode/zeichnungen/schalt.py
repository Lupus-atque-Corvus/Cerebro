"""Stromlaufplan Cerebro Rev H (DIN EN 60617, Kennzeichnung DIN EN IEC 81346-2)."""
import math
from zeich import Sheet, W_WIDE, W_NARROW

WW = 0.35   # Leitungen
WS = 0.5    # Symbole


class SP:
    def __init__(self, sh):
        self.sh = sh

    def w(self, *pts):
        self.sh.pline(list(pts), w=WW)

    def dot(self, x, y):
        self.sh.circle(x, y, 0.7, fill="#000", w=0)

    def lab(self, x, y, name, typ=None, anchor="start", h=3.0):
        self.sh.text(x, y, name, h=h, anchor=anchor, bold=True)
        if typ:
            for i, t in enumerate(typ if isinstance(typ, list) else [typ]):
                self.sh.text(x, y + 3.6 + i * 3.2, t, h=2.2, anchor=anchor)

    def net(self, x, y, s, anchor="start"):
        self.sh.text(x, y - 1.0, s, h=2.2, anchor=anchor, italic=True)

    # --- Symbole, Anschluesse jeweils +-5 entlang der Achse ---
    def _ax(self, x, y, o):
        return (lambda a, b: (x + a, y + b)) if o == "h" else (lambda a, b: (x + b, y + a))

    def resistor(self, x, y, o, name, val, lside=1):
        P = self._ax(x, y, o)
        S = self.sh
        S.pline([P(-5, 0), P(-3.5, 0)], w=WW); S.pline([P(3.5, 0), P(5, 0)], w=WW)
        S.pline([P(-3.5, -1.25), P(3.5, -1.25), P(3.5, 1.25), P(-3.5, 1.25)], w=WS, close=True)
        self._label(x, y, o, name, val, lside)

    def ptc(self, x, y, o, name, val, lside=1):
        self.resistor(x, y, o, name, val, lside)
        P = self._ax(x, y, o)
        self.sh.pline([P(-4.5, 2.5), P(-3.5, 2.5), P(3.5, -2.5)], w=W_NARROW)
        self.sh.text(*P(1.5, 4.8), "+t°", h=2.0)

    def cap(self, x, y, o, name, val, lside=1):
        P = self._ax(x, y, o)
        S = self.sh
        S.pline([P(-5, 0), P(-0.75, 0)], w=WW); S.pline([P(0.75, 0), P(5, 0)], w=WW)
        S.pline([P(-0.75, -3), P(-0.75, 3)], w=WS); S.pline([P(0.75, -3), P(0.75, 3)], w=WS)
        self._label(x, y, o, name, val, lside, d=4.5)

    def diode(self, x, y, o, name, val, rev=False, led=False, lside=1):
        """Stromrichtung Anode->Kathode in +Achse (rev: -Achse)."""
        P = self._ax(x, y, o)
        S = self.sh
        s = -1 if rev else 1
        S.pline([P(-5, 0), P(5, 0)], w=WW)
        S.pline([P(-2 * s, -2.2), P(2 * s, 0), P(-2 * s, 2.2)], w=WS, close=True, fill="#fff")
        S.pline([P(2 * s, -2.2), P(2 * s, 2.2)], w=WS)
        if led:
            for k in (-1.0, 1.2):
                a = P(k, 2.6); b = P(k + 1.8, 5.0)
                S.line(a[0], a[1], b[0], b[1], w=W_NARROW)
                S.arrow(b[0], b[1], math.atan2(b[1] - a[1], b[0] - a[0]))
        self._label(x, y, o, name, val, lside, d=4.5)

    def motor(self, x, y, o, name, val, lside=1):
        P = self._ax(x, y, o)
        S = self.sh
        S.pline([P(-5, 0), P(-4, 0)], w=WW); S.pline([P(4, 0), P(5, 0)], w=WW)
        S.circle(x, y, 4.0, w=WS)
        S.text(x, y + 1.0, "M", h=3.0, anchor="middle")
        S.line(x - 1.2, y + 2.2, x + 1.2, y + 2.2, w=W_NARROW)
        self._label(x, y, o, name, val, lside, d=6)

    def battery(self, x, y, o, name, val, lside=1):
        P = self._ax(x, y, o)
        S = self.sh
        S.pline([P(-5, 0), P(-0.75, 0)], w=WW); S.pline([P(0.75, 0), P(5, 0)], w=WW)
        S.pline([P(-0.75, -3.5), P(-0.75, 3.5)], w=WS); S.pline([P(0.75, -1.8), P(0.75, 1.8)], w=1.0)
        S.text(*P(-3.0, -4.5), "+", h=2.5, anchor="middle")
        self._label(x, y, o, name, val, lside, d=5)

    def button(self, x, y, name, val):
        """Schliesser mit Drucktaster, waagerecht, Anschluesse x-7,5 / x+7,5."""
        S = self.sh
        S.pline([(x - 7.5, y), (x - 3, y)], w=WW); S.pline([(x + 3, y), (x + 7.5, y)], w=WW)
        S.pline([(x - 3, y), (x + 3.4, y - 2.6)], w=WS)
        S.line(x + 3, y, x + 3, y - 1.2, w=WS)
        S.line(x + 0.2, y - 1.3, x + 0.2, y - 6.5, w=W_NARROW, dash="1,0.8")
        S.pline([(x - 1.2, y - 5.5), (x - 1.2, y - 6.5), (x + 1.6, y - 6.5), (x + 1.6, y - 5.5)], w=WS)
        self.lab(x - 4, y + 5, name, val)

    def mosfet(self, x, y, name, val):
        """N-Kanal Anreicherung. Drain (x, y-10), Source (x, y+10), Gate (x-12, y)."""
        S = self.sh
        S.pline([(x - 12, y), (x - 5, y)], w=WW)
        S.line(x - 5, y - 5, x - 5, y + 5, w=WS)
        for (a, b) in ((-5, -2.5), (-1.25, 1.25), (2.5, 5)):
            S.line(x - 3, y + a, x - 3, y + b, w=WS)
        S.pline([(x - 3, y - 3.75), (x, y - 3.75), (x, y - 10)], w=WW)
        S.pline([(x - 3, y + 3.75), (x, y + 3.75), (x, y + 10)], w=WW)
        S.pline([(x, y), (x, y + 3.75)], w=WW)
        S.line(x, y, x - 1.6, y, w=WW)
        S.arrow(x - 3, y, math.pi)
        self.lab(x + 3, y - 2, name, val)

    def contact(self, x, y, name, val, anchor="start", dx=3):
        S = self.sh
        S.circle(x, y, 1.2, w=WS, fill="#fff")
        self.lab(x + dx, y + 1, name, val, anchor=anchor)

    def _label(self, x, y, o, name, val, lside, d=3.5):
        if o == "v":
            self.lab(x + lside * d, y - 0.5, name, val, anchor="start" if lside > 0 else "end")
        else:
            self.lab(x, y - d - 3.8 if lside > 0 else y + d + 3.0, name, val, anchor="middle")


def stromlaufplan(save, title_meta):
    sh = Sheet("A3"); sh.frame()
    sh.title_block(title_meta)
    S = SP(sh)
    # Rahmen Geraet / Dock (Strich-Punkt, ISO 128)
    sh.pline([(28, 18), (330, 18), (330, 230), (28, 230)], w=W_NARROW, dash="6,1.2,0.6,1.2", close=True)
    sh.text(31, 23, "+G  Gerät CRB-H-0000", h=3.0, bold=True)
    sh.pline([(28, 236), (226, 236), (226, 284), (28, 284)], w=W_NARROW, dash="6,1.2,0.6,1.2", close=True)
    sh.text(31, 241, "+D  Ladestation CRB-H-0200", h=3.0, bold=True)
    # -A1 Board
    sh.rect(50, 34, 55, 166, sw=WS)
    S.lab(52, 31, "-A1", None)
    sh.text(52, 40, "Waveshare ESP32-S3-ePaper-1.54G", h=2.2)
    sh.text(52, 43.5, "(ESP32-S3, Display, Laderegler)", h=2.0)
    pins = [("GPIO1", "J1:1", 50), ("GPIO2", "J1:3", 66), ("GPIO3", "J1:5", 82), ("GPIO44", "J1:12", 110),
            ("GPIO43", "J1:11", 140), ("3V3", "J1:4", 160), ("GND", "J1:6", 176)]
    for (sig, pn, y) in pins:
        sh.text(103, y + 1.0, sig, h=2.5, anchor="end")
        sh.text(107, y - 1.0, pn, h=2.0)
    sh.text(53, 60, "intern belegt:", h=2.2, italic=True)
    sh.text(53, 64, "GPIO17 Power-Hold", h=2.2)
    sh.text(53, 68, "GPIO18 PWR/Schieber", h=2.2)
    sh.text(53, 72, "GPIO0 BOOT (kein Zugang)", h=2.2)
    # Akku an BAT (MX1.25)
    sh.text(52, 128, "BAT+", h=2.2); sh.text(52, 148, "BAT−", h=2.2)
    S.w((50, 126), (40, 126), (40, 132)); S.w((40, 142), (40, 146), (50, 146))
    S.battery(40, 137, "v", "-G1", None, lside=-1)
    sh.text(31, 155, "LiPo 3,7 V", h=2.2)
    # Untere Anschluesse VBUS / USB-Schirm
    sh.text(66, 198, "VBUS*", h=2.2, anchor="middle"); sh.text(90, 198, "GND", h=2.2, anchor="middle")
    sh.text(90, 194.5, "Schirm", h=2.0, anchor="middle")
    # Schienen
    S.w((112, 28), (300, 28)); sh.text(302, 29, "3V3", h=2.5, italic=True)
    S.w((116, 212), (230, 212)); sh.text(234, 213, "GND", h=2.5, italic=True)
    S.w((105, 160), (112, 160), (112, 28))
    S.w((105, 176), (116, 176), (116, 212))
    # Taster -S1..-S3
    for (y, n, v) in ((50, "-S1", "HOCH"), (66, "-S2", "RUNTER"), (82, "-S3", "REC")):
        S.w((105, y), (140, y))
        S.button(147.5, y, n, [v])
        S.w((155, y), (175, y))
    S.w((175, 50), (175, 212))
    S.dot(175, 66); S.dot(175, 82); S.dot(175, 212)
    # Motortreiber
    x = 232
    S.dot(x, 28); S.w((x, 28), (x, 40))
    S.w((214, 40), (250, 40)); S.dot(x, 40)
    S.w((214, 40), (214, 49)); S.diode(214, 54, "v", "-R4", ["1N4148W"], rev=True, lside=-1); S.w((214, 59), (214, 68))
    S.w((x, 40), (x, 49)); S.motor(x, 54, "v", "", None); S.w((x, 59), (x, 68))
    sh.text(x + 4.6, 47.5, "-M1", h=3.0, bold=True)
    S.w((250, 40), (250, 49)); S.cap(250, 54, "v", "-C1", ["100 nF"], lside=1); S.w((250, 59), (250, 68))
    S.w((214, 68), (250, 68)); S.dot(x, 68)
    S.w((x, 68), (x, 78))
    S.mosfet(x, 88, "-Q1", ["AO3400A"])
    S.w((x, 98), (x, 212)); S.dot(x, 212)
    # Gate
    S.w((105, 110), (186, 110), (186, 88), (190, 88))
    S.resistor(195, 88, "h", "-R1", ["100 Ω"], lside=1)
    S.w((200, 88), (220, 88)); S.dot(208, 88)
    S.w((208, 88), (208, 98)); S.resistor(208, 103, "v", "-R2", ["100 kΩ"], lside=-1); S.w((208, 108), (208, 118), (x, 118))
    S.dot(x, 118)
    # LED
    xl = 290
    S.dot(xl, 28); S.w((xl, 28), (xl, 36)); S.resistor(xl, 41, "v", "-R3", ["100 Ω"], lside=1)
    S.w((xl, 46), (xl, 54)); S.diode(xl, 59, "v", "-P1", ["LED weiß"], led=True, lside=1); S.w((xl, 64), (xl, 140))
    S.w((105, 140), (xl, 140))
    # Motor-Beschriftung (rechts neben dem Motor kollidiert mit C1)
    # Ladepfad Geraet
    S.w((66, 200), (66, 224), (148, 224))
    S.diode(153, 224, "h", "", None, rev=True)
    S.lab(160, 221, "-R5", None); sh.text(168, 221, "B5819W", h=2.2)
    S.w((158, 224), (196, 224), (196, 228))
    S.w((90, 200), (90, 218), (130, 218), (130, 228))
    S.contact(130, 230, "-X2", None, dx=-3, anchor="end"); S.contact(196, 230, "-X1", None, dx=3)
    # Dock
    S.contact(130, 240, "-X13", None, dx=3); S.contact(196, 240, "-X12", None, dx=3)
    sh.line(130, 231.2, 130, 238.8, w=W_NARROW, dash="1,0.8"); sh.line(196, 231.2, 196, 238.8, w=W_NARROW, dash="1,0.8")
    sh.text(198, 234.6, "Kontakt bei aufgesetztem Gerät", h=1.8, italic=True)
    S.w((196, 241.2), (196, 255), (176, 255)); S.ptc(171, 255, "h", "", None)
    S.lab(171, 264, "-F11", ["MF-MSMF050-2"], anchor="middle"); S.w((166, 255), (95, 255))
    S.w((130, 241.2), (130, 270), (95, 270))
    sh.rect(48, 248, 47, 30, sw=WS)
    S.lab(50, 246, "-A11", None)
    sh.text(93, 256, "VBUS", h=2.2, anchor="end"); sh.text(93, 271, "GND", h=2.2, anchor="end")
    sh.text(50, 252.5, "USB-C-Breakout Adafruit 4090", h=2.0)
    # CC-Widerstaende auf dem Breakout
    for (xx, cc) in ((60, "CC1"), (76, "CC2")):
        S.resistor(xx, 266, "v", "", None)
        sh.text(xx, 259.5, cc, h=1.8, anchor="middle")
        S.w((xx, 271), (xx, 274), (68, 274))
    sh.text(62, 266.5, "5,1 kΩ", h=1.8); sh.text(78, 266.5, "5,1 kΩ", h=1.8)
    S.w((68, 274), (68, 276)); sh.line(66, 276, 70, 276, w=WS)
    # Motor-Bezeichnung an freier Stelle
    # -M1 Schild unten rechts neben dem Motor
    # Hinweise
    sh.notes(238, 150, [
        "Referenzkennzeichen nach DIN EN IEC 81346-2:",
        "A Baugruppe, C Kondensator, F Schutz,",
        "G Energiequelle, M Motor, P Anzeige,",
        "Q Schalten von Energie, R Begrenzen",
        "(Widerstand, Diode), S Taster, X Anschluss.",
        "Taster aktiv LOW, interne Pull-ups.",
        "-P1 leuchtet bei GPIO43 = LOW.",
        "-R1, -R2, -R4, -Q1, -C1 als Treiberpaket",
        "in Schrumpfschlauch (CRB-H-0110, G).",
        "* VBUS-Lötpunkt hinter USB-C am Board",
        "  vor dem Löten mit Messgerät bestätigen.",
        "Leitungen: Kynar AWG30, Liste Blatt 2.",
    ], h=2.3, title="Hinweise")
    return save(sh, "CRB-H-0001_Stromlaufplan_Blatt1")
