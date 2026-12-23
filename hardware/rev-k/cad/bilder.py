"""Bilder von Gehäuse und Dock aus gehaeuse.py (VTK, kommt mit CadQuery). Aufruf: python bilder.py"""

import sys
from pathlib import Path

import cadquery as cq
import vtk
from PIL import Image, ImageOps

import gehaeuse as g

ZIEL = g.HERE.parent / "bilder"
SCHALE, DECKEL, TASTE, REC = "#454b51", "#535a61", "#d3d6d1", "#d8472b"
FARBE = {"frontschale": SCHALE, "rueckdeckel": DECKEL, "traeger": "#8d9a86", "taste_hoch": TASTE, "taste_runter": TASTE,
         "taste_rec": REC, "schieberkappe": TASTE, "lichtleiter": "#ff8a70", "scheibe": "#101214", "display": "#e9e8e1",
         "zusatzplatine": "#2f6b45", "fussplatine": "#2f6b45", "dockplatine": "#2f6b45", "platinenschraube": "#b5b9bc", "platine": "#24476e",
         "akku": "#c7a24a", "motor": "#a9adb1", "lautsprecher": "#54585c", "flexleitung": "#c98a2b",
         "dockschale": "#6a7178", "dockboden": "#454b51", "fuss": "#17181a", "stahl": "#8c9196",
         "membran": "#7fa7b5", "schaum": "#8a8c8f", "schallmembran": "#e4e2da", "dichtung": "#2f8f9d", "usb_stopfen": "#2f3337", "kontakt": "#d9b04c", "bauteil": "#9aa0a5", "anzeige": "#e9e8e1"}


def farbe(name):
    return next((c for k, c in FARBE.items() if name.startswith(k)), "#b5b9bc")


def rgb(h):
    return tuple(int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))


def platine(name, s, klein):
    """Platine und Bauteile trennen, damit sie verschiedene Farben bekommen."""
    k = sorted(s.solids().vals(), key=lambda q: -q.Volume())
    return {name: cq.Workplane(obj=k[0]), klein + "_" + name: cq.Workplane(obj=cq.Compound.makeCompound(k[1:]))}


def geraet():
    t = {**g.druckteile(), **g.zuschnitte(), **g.innenteile()}
    t.update(platine("zusatzplatine", t["zusatzplatine"], "bauteil"))
    t.update(platine("fussplatine", t["fussplatine"], "kontakt"))
    return t


AUSSEN = ("frontschale", "rueckdeckel", "taste_", "schieberkappe", "scheibe", "lichtleiter", "kontakt_", "deckelschraube", "bauteil_",
          "usb_c", "usb_stopfen")


def aussen(t):
    """Nur, was man von außen sieht. Die aktive Fläche liegt fürs Bild auf der Scheibe."""
    return {**{k: s for k, s in t.items() if k.startswith(AUSSEN)}, "anzeige": g.fenster(0, g.Z0 + g.SCHEIBE_EIN - 0.02, g.Z0 + g.SCHEIBE_EIN + 0.1, 0.2)}


def bild(pfad, szene, richtung, oben, groesse, texte=()):
    """szene: Name -> Körper. richtung: vom Motiv zur Kamera. texte: (Text, Ort)."""
    ren = vtk.vtkRenderer()
    ren.SetBackground(1, 1, 1)
    for name, s in szene.items():
        m = vtk.vtkPolyDataMapper()
        m.SetInputData(s.val().toVtkPolyData(0.01, 0.08, True))
        m.ScalarVisibilityOff()
        a = vtk.vtkActor()
        a.SetMapper(m)
        p = a.GetProperty()
        p.SetColor(*rgb(farbe(name)))
        p.SetAmbient(0.25)
        p.SetDiffuse(0.75)
        p.SetSpecular(0.18)
        p.SetSpecularPower(18)
        ren.AddActor(a)
    for x, y, z, stufe in ((-0.6, 0.9, 1.0, 0.75), (0.9, 0.3, 0.6, 0.45), (0.1, -0.8, 0.5, 0.25)):
        li = vtk.vtkLight()
        li.SetLightTypeToCameraLight()
        li.SetPosition(x, y, z)
        li.SetIntensity(stufe)
        ren.AddLight(li)
    for text, pos in texte:
        t = vtk.vtkBillboardTextActor3D()
        t.SetInput(text)
        t.SetPosition(*pos)
        pr = t.GetTextProperty()
        pr.SetFontSize(30)
        pr.SetJustificationToCentered()
        pr.SetFontFamilyToArial()
        pr.SetColor(0.1, 0.1, 0.1)
        pr.SetVerticalJustificationToCentered()
        ren.AddActor(t)
    cam = ren.GetActiveCamera()
    cam.ParallelProjectionOn()
    cam.SetFocalPoint(0, 0, 0)
    cam.SetPosition(*richtung)
    cam.SetViewUp(*oben)
    ren.ResetCamera()
    b = ren.ComputeVisiblePropBounds()                    # Motiv mit schmalem Rand ins Bild setzen
    ecken = [cam.GetViewTransformMatrix().MultiplyPoint((x, y, z, 1)) for x in b[:2] for y in b[2:4] for z in b[4:]]
    halb = [(max(e[i] for e in ecken) - min(e[i] for e in ecken)) / 2 for i in (0, 1)]
    cam.SetParallelScale(1.05 * max(halb[1], halb[0] * groesse[1] / groesse[0]))
    ren.ResetCameraClippingRange()
    win = vtk.vtkRenderWindow()
    win.SetOffScreenRendering(1)
    win.SetMultiSamples(8)
    win.SetSize(*groesse)
    win.AddRenderer(ren)
    win.Render()
    w = vtk.vtkWindowToImageFilter()
    w.SetInput(win)
    w.ReadFrontBufferOff()
    png = vtk.vtkPNGWriter()
    png.SetFileName(str(pfad))
    png.SetInputConnection(w.GetOutputPort())
    png.Write()
    win.Finalize()
    print(pfad)


def nebeneinander(ziel, *quellen):
    ims = [Image.open(q).convert("RGB") for q in quellen]
    o = Image.new("RGB", (sum(i.width for i in ims), max(i.height for i in ims)), "white")
    x = 0
    for i, q in zip(ims, quellen):
        o.paste(i, (x, (o.height - i.height) // 2))
        x += i.width
        i.close()
        Path(q).unlink()
    o.save(ziel, optimize=True)
    print(ziel)


def schnitt(t, ebene, wert):
    """Körper an einer Ebene aufschneiden, es bleibt die Seite mit kleineren Werten."""
    gr = 300
    halb = {"x": g.box(-gr, wert, -gr, gr, -gr, gr), "y": g.box(-gr, gr, -gr, wert, -gr, gr),
            "z": g.box(-gr, gr, -gr, gr, -gr, wert)}[ebene]
    out = {}
    for k, s in t.items():
        r = [q for q in s.val().intersect(halb.val()).Solids()]
        if r:
            out[k] = cq.Workplane(obj=cq.Compound.makeCompound(r))
    return out


# Explosion: Name -> (Verschiebung, Beschriftung). Reihenfolge von vorn nach hinten wie bei der Montage
EXPLOSION = {
    "scheibe": ((0, 0, -58), "Scheibe"), "frontschale": ((0, 0, -30), "Frontschale"),
    "taste_": ((22, 0, -30), None), "lichtleiter": ((32, 0, -30), None), "membran": ((10, 0, -30), None),
    "schieberkappe": ((0, -16, -30), None), "magnet": ((0, 24, -30), None), "fussplatine": ((0, -2, 6), None),
    "kontakt_": ((0, -2, 6), None), "schaum_display": ((0, 0, 0), None), "display": ((0, 0, 8), "Display"),
    "flexleitung": ((0, 0, 8), None), "traeger": ((0, 0, 36), "Träger"), "schaum_mikrofon": ((0, 0, 66), None),
    "zusatzplatine": ((0, 0, 92), "Zusatzplatine"), "bauteil_": ((0, 0, 92), None), "platinenschraube": ((0, 0, 76), None),
    "motor": ((0, 0, 92), None), "akku": ((0, 0, 118), "Akku"), "lautsprecher": ((0, 0, 118), None),
    "schaum_lautsprecher": ((0, 0, 124), None), "schallmembran_lautsprecher": ((0, 0, 130), None),
    "schallmembran_mikrofon": ((0, -8, -30), None), "dichtung_usb": ((0, -8, -30), None), "usb_stopfen": ((0, -24, -30), None),
    "dichtung_gehaeuse": ((0, 0, 138), "Dichtung"), "rueckdeckel": ((0, 0, 152), "Rückdeckel"),
    "deckelschraube": ((0, 0, 172), None)}


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    t, oben = geraet(), (0, -1, 0)
    a = aussen(t)
    tmp = [ZIEL / f"_{i}.png" for i in range(3)]
    bild(tmp[0], a, (0.55, -0.3, -1), oben, (900, 1500))
    bild(tmp[1], a, (0.55, -0.3, 1), oben, (900, 1500))
    bild(tmp[2], a, (1, 0, 0), oben, (500, 1500))
    nebeneinander(ZIEL / "gehaeuse.png", *tmp)

    ex, texte = {}, []
    for k, s in t.items():
        v, text = next((w for n, w in EXPLOSION.items() if k.startswith(n)), ((0, 0, 62), "Hauptplatine" if k == "platine" else None))
        ex[k] = s.translate(v)
        if text:
            texte.append((text, (17.5, g.Y1 + 9, s.val().BoundingBox().center.z + v[2])))
    bild(ZIEL / "gehaeuse_explosion.png", ex, (-1.0, -0.55, -0.62), oben, (2600, 1420), texte)
    with Image.open(ZIEL / "gehaeuse_explosion.png") as im:
        im = im.convert("RGB")
    b = ImageOps.invert(im.convert("L")).getbbox()        # die Kiste um schräge Motive ist zu groß
    im.crop((b[0] - 40, b[1] - 40, b[2] + 40, b[3] + 40)).save(ZIEL / "gehaeuse_explosion.png", optimize=True)

    bild(tmp[0], schnitt(t, "x", 17.5), (1, 0, 0), (0, 0, -1), (2000, 360))
    bild(tmp[1], schnitt(t, "y", g.TASTEN["hoch"][0]), (0, 1, 0), (0, 0, -1), (1000, 460))
    bild(tmp[2], schnitt(t, "y", 65), (0, 1, 0), (0, 0, -1), (1000, 460))
    nebeneinander(tmp[1].with_name("_u.png"), tmp[1], tmp[2])
    o = Image.new("RGB", (2000, 820), "white")
    for q, y in ((tmp[0], 0), (tmp[0].with_name("_u.png"), 360)):
        with Image.open(q) as im:
            o.paste(im, (0, y))
        q.unlink()
    o.save(ZIEL / "gehaeuse_schnitt.png", optimize=True)

    d = {"dockschale": g.dockschale(), "dockboden": g.dockboden(), **g.dockeinbau()}
    d.update(platine("dockplatine", d["dockplatine"], "kontakt"))
    im_dock = {**d, **{"geraet_" + k: g.ins_dock(s) for k, s in a.items()}}
    im_dock = {k.removeprefix("geraet_"): s for k, s in im_dock.items()}
    hoch = (0, 0, 1)
    bild(tmp[0], im_dock, (0.55, -1, 0.35), hoch, (1000, 1200))
    bild(tmp[1], im_dock, (0.6, 1, 0.45), hoch, (1000, 1200))
    nebeneinander(ZIEL / "dock_geraet.png", *tmp[:2])
    alles = {**d, **{k: g.ins_dock(s) for k, s in t.items()}}
    bild(ZIEL / "dock_schnitt.png", schnitt(schnitt(alles, "x", 17.5), "z", 62), (1, 0, 0), hoch, (1400, 1250))


if __name__ == "__main__":
    main()
