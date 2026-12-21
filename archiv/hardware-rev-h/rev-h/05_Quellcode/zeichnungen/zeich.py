"""Zeichnungs-Engine fuer den Cerebro-Zeichnungssatz.
Blattformate ISO 5457, Schriftfeld ISO 7200, Linien ISO 128, Bemaszung ISO 129-1, Projektionsmethode 1 (ISO 5456-2).
Einheiten: mm auf dem Papier. Modellkoordinaten werden ueber hlr.to2d in die Ansichtsebene abgebildet.
"""
import math
import hlr

FONT = "osifont"
CAP = 0.72                      # Versalhoehe / Schriftgrad osifont
W_WIDE, W_NARROW = 0.5, 0.25    # Liniengruppe 0,5 (ISO 128-20)
ARROW_L, ARROW_W = 2.5, 0.9     # Pfeil 15 Grad, geschwaerzt
TXT = 3.5                       # Bemaszungsschrift
FORMATS = {"A4": (297.0, 210.0), "A3": (420.0, 297.0)}


def num(v, nd=2):
    """Deutsche Schreibweise, ueberfluessige Nullen weg."""
    s = f"{v:.{nd}f}".rstrip("0").rstrip(".")
    if s == "-0":
        s = "0"
    return s.replace(".", ",")


def esc(s):
    return str(s).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


class Sheet:
    def __init__(self, fmt="A3"):
        self.fmt = fmt
        self.W, self.H = FORMATS[fmt]
        self.el = []
        self.defs = []
        self.nclip = 0

    # ---------- Grundelemente ----------
    def add(self, s):
        self.el.append(s)

    def line(self, x1, y1, x2, y2, w=W_NARROW, dash=None, col="#000"):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        self.add(f'<line x1="{x1:.3f}" y1="{y1:.3f}" x2="{x2:.3f}" y2="{y2:.3f}" stroke="{col}" stroke-width="{w}"{d} stroke-linecap="round"/>')

    def pline(self, pts, w=W_WIDE, dash=None, close=False, fill="none", col="#000"):
        if len(pts) < 2:
            return
        d = "M" + " L".join(f"{x:.3f},{y:.3f}" for x, y in pts) + (" Z" if close else "")
        da = f' stroke-dasharray="{dash}"' if dash else ""
        self.add(f'<path d="{d}" fill="{fill}" stroke="{col}" stroke-width="{w}"{da} stroke-linejoin="round" stroke-linecap="round"/>')

    def rect(self, x, y, w, h, sw=W_NARROW, fill="none"):
        self.add(f'<rect x="{x:.3f}" y="{y:.3f}" width="{w:.3f}" height="{h:.3f}" fill="{fill}" stroke="#000" stroke-width="{sw}"/>')

    def text(self, x, y, s, h=TXT, anchor="start", rot=0, bold=False, col="#000", italic=False):
        fs = h / CAP
        tr = f' transform="rotate({rot:.2f} {x:.3f} {y:.3f})"' if rot else ""
        wt = ' font-weight="bold"' if bold else ""
        it = ' font-style="italic"' if italic else ""
        self.add(f'<text x="{x:.3f}" y="{y:.3f}" font-family="{FONT}" font-size="{fs:.3f}" text-anchor="{anchor}" fill="{col}"{wt}{it}{tr}>{esc(s)}</text>')

    def twidth(self, s, h=TXT):
        return len(str(s)) * h * 0.78

    def arrow(self, x, y, ang):
        """Pfeilspitze an (x,y), zeigt in Richtung ang (rad)."""
        ca, sa = math.cos(ang), math.sin(ang)
        bx, by = x - ARROW_L * ca, y - ARROW_L * sa
        nx, ny = -sa * ARROW_W / 2, ca * ARROW_W / 2
        self.add(f'<path d="M{x:.3f},{y:.3f} L{bx + nx:.3f},{by + ny:.3f} L{bx - nx:.3f},{by - ny:.3f} Z" fill="#000"/>')

    def circle(self, x, y, r, w=W_NARROW, fill="none"):
        self.add(f'<circle cx="{x:.3f}" cy="{y:.3f}" r="{r:.3f}" fill="{fill}" stroke="#000" stroke-width="{w}"/>')

    # ---------- Rahmen ISO 5457 ----------
    def frame(self):
        W, H = self.W, self.H
        x0, y0, x1, y1 = 20.0, 10.0, W - 10.0, H - 10.0
        self.rect(0.2, 0.2, W - 0.4, H - 0.4, sw=0.18)            # Beschnitt
        self.rect(x0, y0, x1 - x0, y1 - y0, sw=0.7)
        # Felder 50 mm ab Mittenmarke
        nx = {"A4": 6, "A3": 8}[self.fmt]
        ny = {"A4": 4, "A3": 6}[self.fmt]
        cx = (x0 + x1) / 2
        cy = (y0 + y1) / 2
        xs = [cx + (i - nx / 2) * 50 for i in range(nx + 1)]
        xs[0], xs[-1] = x0, x1
        ys = [cy + (j - ny / 2) * 50 for j in range(ny + 1)]
        ys[0], ys[-1] = y0, y1
        for xx in xs[1:-1]:
            for (ya, yb) in ((y0 - 5, y0), (y1, y1 + 5)):
                self.line(xx, ya, xx, yb, w=0.35)
        for yy in ys[1:-1]:
            for (xa, xb) in ((x0 - 5, x0), (x1, x1 + 5)):
                self.line(xa, yy, xb, yy, w=0.35)
        for i in range(nx):
            m = (xs[i] + xs[i + 1]) / 2
            for yy in (y0 - 1.6, y1 + 4.0):
                self.text(m, yy, str(i + 1), h=2.5, anchor="middle")
        for j in range(ny):
            m = (ys[j] + ys[j + 1]) / 2 + 1.25
            for xx in (x0 - 2.5, x1 + 2.5):
                self.text(xx, m, "ABCDEF"[j], h=2.5, anchor="middle")
        # Mittenmarken
        for (xa, ya, xb, yb) in ((cx, 0.2, cx, y0 + 5), (cx, H - 0.2, cx, y1 - 5), (0.2, cy, x0 + 5, cy), (W - 0.2, cy, x1 - 5, cy)):
            self.line(xa, ya, xb, yb, w=0.7)
        self.area = (x0, y0, x1, y1)

    # ---------- Projektionssymbol Methode 1 ----------
    def proj_symbol(self, x, y, h=6.0):
        """x,y = linke obere Ecke. Kegelstumpf: kleines Ende links, Kreise rechts."""
        d1, d2, L = h * 0.5, h, h * 1.2
        cyy = y + h / 2
        self.pline([(x, cyy - d1 / 2), (x + L, cyy - d2 / 2), (x + L, cyy + d2 / 2), (x, cyy + d1 / 2)], w=0.35, close=True)
        cx = x + L + 3.0 + d2 / 2
        self.circle(cx, cyy, d2 / 2, w=0.35)
        self.circle(cx, cyy, d1 / 2, w=0.35)
        self.line(x - 1.5, cyy, cx + d2 / 2 + 1.5, cyy, w=0.18, dash="3,0.6,0.4,0.6")
        self.line(cx, cyy - d2 / 2 - 1.5, cx, cyy + d2 / 2 + 1.5, w=0.18, dash="3,0.6,0.4,0.6")

    # ---------- Schriftfeld ISO 7200 ----------
    def title_block(self, m):
        """m: dict mit titel, untertitel, sachnr, blatt, werkstoff, massstab, toleranz, oberflaeche, masse, doku_art, index"""
        x1, y1 = self.W - 10.0, self.H - 10.0
        Wt = 180.0
        x0 = x1 - Wt
        rows = [7.0, 7.0, 9.0, 9.0]          # oben: Zusatzzeilen, unten ISO 7200
        H = sum(rows)
        y0 = y1 - H
        self.add(f'<rect x="{x0}" y="{y0}" width="{Wt}" height="{H}" fill="#fff" stroke="none"/>')
        self.rect(x0, y0, Wt, H, sw=0.7)

        def cell(xa, ya, w, h, label, val, vh=2.5, bold=False, anchor="start"):
            self.rect(xa, ya, w, h, sw=0.35)
            self.text(xa + 1.0, ya + 2.3, label, h=1.6, col="#333")
            if val is not None:
                if anchor == "middle":
                    self.text(xa + w / 2, ya + h - 1.4, val, h=vh, anchor="middle", bold=bold)
                else:
                    self.text(xa + 1.2, ya + h - 1.4, val, h=vh, bold=bold)
        # Zeile 1: Werkstoff, Masse, Massstab, Projektion
        y = y0
        cell(x0, y, 70, rows[0], "Werkstoff / Halbzeug", m.get("werkstoff", "–"))
        cell(x0 + 70, y, 32, rows[0], "Masse", m.get("masse", "–"))
        cell(x0 + 102, y, 26, rows[0], "Maßstab", m.get("massstab", "1:1"))
        cell(x0 + 128, y, 26, rows[0], "Format", self.fmt)
        self.rect(x0 + 154, y, 26, rows[0] + rows[1], sw=0.35)
        self.text(x0 + 155, y + 2.3, "Projektion", h=1.6, col="#333")
        self.proj_symbol(x0 + 157.2, y + 4.6, h=6.2)
        # Zeile 2: Toleranzen, Oberflaeche, Kanten
        y += rows[0]
        cell(x0, y, 70, rows[1], "Allgemeintoleranzen / Tolerierung", m.get("toleranz", "ISO 2768-c · ISO 8015"), vh=2.2)
        cell(x0 + 70, y, 84, rows[1], "Oberfläche / Kanten", m.get("oberflaeche", "–"), vh=2.2)
        # ISO 7200 Kernfelder
        y += rows[1]
        hh = rows[2] + rows[3]
        cell(x0, y, 35, rows[2], "Techn. Referenz", m.get("referenz", "Rev H"))
        cell(x0 + 35, y, 35, rows[2], "Erstellt durch", m.get("ersteller", "Lupus-atque-Corvus"), vh=2.0)
        cell(x0, y + rows[2], 35, rows[3], "Dokumentenart", m.get("doku_art", "Fertigungszeichnung"), vh=2.0)
        cell(x0 + 35, y + rows[3], 35, rows[3], "Genehmigt von", m.get("genehmigt", "–"), vh=2.0)
        # Titel
        self.rect(x0 + 70, y, 70, hh, sw=0.35)
        self.text(x0 + 71, y + 2.3, "Titel, zusätzlicher Titel", h=1.6, col="#333")
        self.text(x0 + 72, y + 9.2, m["titel"], h=5.0, bold=True)
        if m.get("untertitel"):
            self.text(x0 + 72, y + 14.6, m["untertitel"], h=2.5)
        self.text(x0 + 72, y + hh - 1.3, m.get("eigentuemer", "Projekt Cerebro · CC BY-NC 4.0"), h=1.8, col="#333")
        # Sachnummer usw.
        cell(x0 + 140, y, 40, rows[2], "Sachnummer", m["sachnr"], vh=3.5, bold=True)
        self.rect(x0 + 140, y + rows[2], 13, rows[3], sw=0.35)
        self.text(x0 + 141, y + rows[2] + 2.3, "Index", h=1.6, col="#333")
        self.text(x0 + 146.5, y + hh - 1.4, m.get("index", "A"), h=3.0, anchor="middle")
        self.rect(x0 + 153, y + rows[2], 17, rows[3], sw=0.35)
        self.text(x0 + 154, y + rows[2] + 2.3, "Ausgabe", h=1.6, col="#333")
        self.text(x0 + 161.5, y + hh - 1.4, m.get("datum", "10.12.2026"), h=2.0, anchor="middle")
        self.rect(x0 + 170, y + rows[2], 10, rows[3], sw=0.35)
        self.text(x0 + 171, y + rows[2] + 2.3, "Blatt", h=1.6, col="#333")
        self.text(x0 + 175, y + hh - 1.4, m.get("blatt", "1/1"), h=2.2, anchor="middle")
        self.tb = (x0, y0, x1, y1)
        # Aenderungsblock ueber dem Schriftfeld
        ya = y0 - 9.0
        self.add(f'<rect x="{x0}" y="{ya}" width="{Wt}" height="9" fill="#fff" stroke="none"/>')
        self.rect(x0, ya, Wt, 9.0, sw=0.35)
        for (xx, lab) in ((0, "Index"), (13, "Änderung"), (130, "Datum"), (155, "Name")):
            self.text(x0 + xx + 1, ya + 2.3, lab, h=1.6, col="#333")
            if xx:
                self.line(x0 + xx, ya, x0 + xx, ya + 9.0, w=0.35)
        self.text(x0 + 6.5, ya + 7.5, m.get("index", "A"), h=2.5, anchor="middle")
        self.text(x0 + 14, ya + 7.5, m.get("aenderung", "Erstausgabe, Stand CAD Rev H"), h=2.2)
        self.text(x0 + 131, ya + 7.5, m.get("datum", "10.12.2026"), h=2.2)
        self.text(x0 + 156, ya + 7.5, "LaC", h=2.2)
        self.tb_top = ya

    def notes(self, x, y, lines, h=2.5, title="Hinweise"):
        if title:
            self.text(x, y, title, h=3.5, bold=True)
            y += 5.5
        for i, ln in enumerate(lines):
            if isinstance(ln, tuple):
                ln, hh = ln
            else:
                hh = h
            self.text(x, y, ln, h=hh)
            y += hh * 1.75
        return y

    def svg(self):
        W, H = self.W, self.H
        defs = "".join(self.defs)
        body = "\n".join(self.el)
        return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}mm" height="{H}mm" viewBox="0 0 {W} {H}">'
                f'<defs>{defs}</defs><rect x="0" y="0" width="{W}" height="{H}" fill="#fff"/>\n{body}</svg>')

    def hatch_id(self, ang=45, sp=1.4, key="h"):
        hid = f"hatch_{key}_{ang}_{str(sp).replace('.', '_')}"
        if hid not in "".join(self.defs):
            self.defs.append(f'<pattern id="{hid}" patternUnits="userSpaceOnUse" width="{sp}" height="{sp}" patternTransform="rotate({ang})">'
                             f'<line x1="0" y1="0" x2="0" y2="{sp}" stroke="#000" stroke-width="0.18"/></pattern>')
        return hid


class View:
    """Ansicht eines Teils: Projektion + Platzierung auf dem Blatt."""

    def __init__(self, sheet, proj, view, scale, cx, cy, center_uv=None):
        self.sh, self.p, self.v, self.s = sheet, proj, view, scale
        u0, u1, v0, v1 = proj["bb"]
        self.cu, self.cv = center_uv if center_uv else ((u0 + u1) / 2, (v0 + v1) / 2)
        self.cx, self.cy = cx, cy

    def uv(self, u, v):
        return (self.cx + self.s * (u - self.cu), self.cy - self.s * (v - self.cv))

    def P(self, p3):
        return self.uv(*hlr.to2d(self.v, p3))

    def box(self):
        u0, u1, v0, v1 = self.p["bb"]
        a = self.uv(u0, v0)
        b = self.uv(u1, v1)
        return (min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1]))

    def draw(self, hidden=False, w=W_WIDE):
        for pl in self.p["vis"]:
            self.sh.pline([self.uv(*q) for q in pl], w=w)
        if hidden:
            for pl in self.p["hid"]:
                self.sh.pline([self.uv(*q) for q in pl], w=W_NARROW, dash="1.6,0.8")
        return self

    def label(self, s, dy=None, h=5.0):
        x0, y0, x1, y1 = self.box()
        self.sh.text((x0 + x1) / 2, y0 - (dy if dy is not None else 6.0), s, h=h, anchor="middle")

    # ---------- Mittellinien ----------
    def center_cross(self, p3, d, ext=1.5):
        x, y = self.P(p3)
        r = d * self.s / 2 + ext
        dash = "6,1,0.5,1" if r > 4 else "3,0.8,0.4,0.8"
        self.sh.line(x - r, y, x + r, y, dash=dash, w=0.18)
        self.sh.line(x, y - r, x, y + r, dash=dash, w=0.18)

    def axis(self, p3a, p3b, ext=1.5):
        a, b = self.P(p3a), self.P(p3b)
        L = math.hypot(b[0] - a[0], b[1] - a[1]) or 1
        ux, uy = (b[0] - a[0]) / L, (b[1] - a[1]) / L
        self.sh.line(a[0] - ux * ext, a[1] - uy * ext, b[0] + ux * ext, b[1] + uy * ext, dash="6,1,0.5,1", w=0.18)

    # ---------- Bemaszung ISO 129-1 ----------
    def dim(self, p1, p2, orient="h", off=8.0, text=None, tol=None, nd=2, prefix="", frame=False, side=0, lvl=None, gap=8.0, step=7.0, shift=0.0):
        self._shift = shift
        """Linearmass zwischen zwei Modellpunkten. off: Abstand (Papier-mm) der Masslinie zu den Punkten, Vorzeichen = Seite.
        lvl: Masslinie relativ zur Ansichtsbox (h: +unten / -oben, v: +rechts / -links), Ebene 1, 2, ...
        orient h: waagerecht (misst du), v: senkrecht (misst dv)."""
        S = self.sh
        a, b = self.P(p1), self.P(p2)
        if lvl is not None:
            bx0, by0, bx1, by1 = self.box()
            k = gap + step * (abs(lvl) - 1)
            if orient == "h":
                off = (by1 + k - max(a[1], b[1])) if lvl > 0 else (by0 - k - min(a[1], b[1]))
            else:
                off = (bx1 + k - max(a[0], b[0])) if lvl > 0 else (bx0 - k - min(a[0], b[0]))
        if orient == "h":
            val = abs(b[0] - a[0]) / self.s
            yb = (min(a[1], b[1]) if off < 0 else max(a[1], b[1])) + off
            xa, xb = sorted((a[0], b[0]))
            for q in (a, b):
                sgn = 1 if yb > q[1] else -1
                S.line(q[0], q[1] + sgn * 0.0, q[0], yb + sgn * 2.0)
            S.line(xa, yb, xb, yb)
            txt = text if text is not None else prefix + num(val, nd)
            self._dimtext(xa, yb, xb, yb, txt, tol, frame, side)
        else:
            val = abs(b[1] - a[1]) / self.s
            xb_ = (min(a[0], b[0]) if off < 0 else max(a[0], b[0])) + off
            ya, yb = sorted((a[1], b[1]))
            for q in (a, b):
                sgn = 1 if xb_ > q[0] else -1
                S.line(q[0], q[1], xb_ + sgn * 2.0, q[1])
            S.line(xb_, ya, xb_, yb)
            txt = text if text is not None else prefix + num(val, nd)
            self._dimtext(xb_, ya, xb_, yb, txt, tol, frame, side)
        return val

    def _dimtext(self, xa, ya, xb, yb, txt, tol, frame, side):
        S = self.sh
        horiz = abs(yb - ya) < 1e-6
        L = abs(xb - xa) if horiz else abs(yb - ya)
        full = txt + ((" " + tol) if tol and not tol.startswith("±") else (tol or ""))
        tw = S.twidth(full)
        inside = L >= 2 * ARROW_L + 1.0
        if horiz:
            if inside:
                S.arrow(xa, ya, math.pi); S.arrow(xb, yb, 0)
            else:
                S.arrow(xa, ya, 0); S.arrow(xb, yb, math.pi)
                S.line(xa - 4, ya, xa, ya); S.line(xb, yb, xb + 4, yb)
            if side == 0 and tw + 2 > L:
                side = 1 if not inside else 0
            if side == 0:
                tx, anchor = (xa + xb) / 2 + self._shift, "middle"
            elif side > 0:
                tx, anchor = xb + (5 if not inside else 1.5), "start"
                S.line(xb, yb, tx + tw, yb) if not inside else None
            else:
                tx, anchor = xa - (5 if not inside else 1.5), "end"
                S.line(tx - tw, ya, xa, ya) if not inside else None
            self._t(tx, ya - 1.0, txt, tol, anchor, 0, frame)
        else:
            if inside:
                S.arrow(xa, ya, -math.pi / 2); S.arrow(xb, yb, math.pi / 2)
            else:
                S.arrow(xa, ya, math.pi / 2); S.arrow(xb, yb, -math.pi / 2)
                S.line(xa, ya - 4, xa, ya); S.line(xb, yb, xb, yb + 4)
            if side == 0 and tw + 2 > L:
                side = 1 if not inside else 0
            if side == 0:
                ty, anchor = (ya + yb) / 2 - self._shift, "middle"
            elif side > 0:
                ty, anchor = ya - (5 if not inside else 1.5), "start"
                S.line(xa, ty - tw, xa, ya) if not inside else None
            else:
                ty, anchor = yb + (5 if not inside else 1.5), "end"
                S.line(xa, yb, xa, ty + tw) if not inside else None
            self._t(xa - 1.0, ty, txt, tol, anchor, -90, frame)

    def _t(self, x, y, txt, tol, anchor, rot, frame):
        S = self.sh
        S.text(x, y, txt, anchor=anchor, rot=rot)
        if tol:
            tw = S.twidth(txt)
            if rot == 0:
                xt = x + (tw / 2 if anchor == "middle" else (tw if anchor == "start" else 0)) + 0.6
                if anchor == "end":
                    # Text rechtsbuendig: Toleranz nachstellen
                    xt = x + 0.6
                    S.el[-1] = S.el[-1].replace(f'x="{x:.3f}"', f'x="{x - S.twidth(tol, 2.5) - 0.6:.3f}"', 1)
                if tol.startswith("±"):
                    S.text(xt, y, tol, h=TXT)
                elif "/" in tol:
                    up, lo = tol.split("/")
                    S.text(xt, y - 1.9, up, h=2.2); S.text(xt, y + 0.5, lo, h=2.2)
                else:
                    S.text(xt, y, tol, h=TXT)
            else:
                yt = y - (tw / 2 if anchor == "middle" else (tw if anchor == "start" else 0)) - 0.6
                if tol.startswith("±"):
                    S.text(x, yt, tol, rot=-90)
                elif "/" in tol:
                    up, lo = tol.split("/")
                    S.text(x - 1.9, yt, up, h=2.2, rot=-90); S.text(x + 0.5, yt, lo, h=2.2, rot=-90)
                else:
                    S.text(x, yt, tol, rot=-90)
        if frame:
            tw = S.twidth(txt)
            if rot == 0:
                xa = x - tw / 2 if anchor == "middle" else (x if anchor == "start" else x - tw)
                S.rect(xa - 0.8, y - TXT - 0.8, tw + 1.6, TXT + 1.8, sw=W_NARROW)

    def leader(self, p3, dx, dy, txt, lines=None, h=TXT, dot=False, at_sheet=None):
        """Hinweislinie mit Pfeil (auf Kante) oder Punkt (in Flaeche)."""
        S = self.sh
        x, y = at_sheet if at_sheet else self.P(p3)
        ex, ey = x + dx, y + dy
        if dot:
            S.circle(x, y, 0.45, fill="#000", w=0)
        else:
            S.arrow(x, y, math.atan2(y - ey, x - ex))
        S.line(x, y, ex, ey)
        lines = [txt] + (lines or [])
        tw = max(S.twidth(t, h) for t in lines)
        right = dx >= 0
        sx = ex + (tw + 1.5 if right else -(tw + 1.5))
        S.line(ex, ey, sx, ey)
        tx = ex + 0.8 if right else sx + 0.8
        for i, t in enumerate(lines):
            S.text(tx, ey - 1.0 + i * (h + 2.0), t, h=h)

    def dia_dim(self, p3, d, ang=45, L=10, txt=None, tol=None):
        """Durchmessermass an Kreis in der Ansicht (Achse senkrecht zur Ansicht)."""
        S = self.sh
        x, y = self.P(p3)
        r = d * self.s / 2
        a = math.radians(ang)
        ux, uy = math.cos(a), -math.sin(a)
        px, py = x + ux * r, y + uy * r
        S.line(x - ux * r, y - uy * r, px + ux * L, py + uy * L)
        S.arrow(px, py, math.atan2(uy, ux))
        S.arrow(x - ux * r, y - uy * r, math.atan2(-uy, -ux))
        ex, ey = px + ux * L, py + uy * L
        t = txt or "Ø" + num(d)
        tw = S.twidth(t + (tol or ""))
        sx = ex + (tw + 1 if ux >= 0 else -(tw + 1))
        S.line(ex, ey, sx, ey)
        S.text(min(ex, sx) + 0.5, ey - 1.0, t + (" " + tol if tol else ""))

    def cut_line(self, p3a, p3b, letter, look):
        """Schnittverlauf (ISO 128-40): schmale Strich-Punkt-Linie, breite Enden, Pfeile Blickrichtung (Papier-Vektor)."""
        S = self.sh
        a, b = self.P(p3a), self.P(p3b)
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        ux, uy = (b[0] - a[0]) / L, (b[1] - a[1]) / L
        a = (a[0] - ux * 2, a[1] - uy * 2)
        b = (b[0] + ux * 2, b[1] + uy * 2)
        S.line(a[0], a[1], b[0], b[1], w=0.18, dash="6,1,0.5,1")
        for (q, sg) in ((a, 1), (b, -1)):
            S.line(q[0], q[1], q[0] + sg * ux * 4, q[1] + sg * uy * 4, w=0.7)
            lx, ly = look
            tip = (q[0] + lx * 6.0, q[1] + ly * 6.0)
            S.line(q[0] + lx * 0.6, q[1] + ly * 0.6, tip[0] - lx * 0.1, tip[1] - ly * 0.1, w=0.35)
            S.arrow(tip[0] + lx * 1.5, tip[1] + ly * 1.5, math.atan2(ly, lx))
            S.text(tip[0] + lx * 3.0 - ux * sg * 2.5, tip[1] + ly * 3.0 + 2.5 - uy * sg * 2.5, letter, h=5.0, anchor="middle")

    def clip_begin(self, cx, cy, r):
        S = self.sh
        S.nclip += 1
        cid = f"clip{S.nclip}"
        S.defs.append(f'<clipPath id="{cid}"><circle cx="{cx:.3f}" cy="{cy:.3f}" r="{r:.3f}"/></clipPath>')
        S.add(f'<g clip-path="url(#{cid})">')

    def clip_end(self):
        self.sh.add('</g>')

    def hatch(self, polys_uv, ang=45, sp=1.4, key="h"):
        S = self.sh
        hid = S.hatch_id(ang, sp, key)
        d = ""
        for pl in polys_uv:
            pts = [self.uv(*q) for q in pl]
            d += "M" + " L".join(f"{x:.3f},{y:.3f}" for x, y in pts) + " Z "
        S.add(f'<path d="{d}" fill="url(#{hid})" fill-rule="evenodd" stroke="none"/>')
