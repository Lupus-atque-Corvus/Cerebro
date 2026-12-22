"""Bilder von Gehäuse und Dock aus gehaeuse.py (VTK, kommt mit CadQuery). Aufruf: python bilder.py"""

import sys

import cadquery as cq
import vtk

import gehaeuse as g

ZIEL = g.HERE.parent / "bilder"
SCHALE, DECKEL, TASTE, REC = "#33373b", "#3d4247", "#c9ccc8", "#d8472b"
FARBE = {"frontschale": SCHALE, "rueckdeckel": DECKEL, "traeger": "#8d9a86", "taste_hoch": TASTE, "taste_runter": TASTE,
         "taste_rec": REC, "schieberkappe": TASTE, "lichtleiter": "#ff8a70", "scheibe": "#101214", "display": "#e9e8e1",
         "zusatzplatine": "#2f6b45", "fussplatine": "#2f6b45", "dockplatine": "#2f6b45", "platine": "#24476e",
         "akku": "#c7a24a", "motor": "#a9adb1", "lautsprecher": "#54585c", "flexleitung": "#c98a2b",
         "dockschale": "#4a4f54", "dockboden": "#33373b", "fuss": "#17181a", "stahl": "#8c9196",
         "membran": "#7fa7b5", "schaum": "#6d6f72"}


def farbe(name):
    return next((c for k, c in FARBE.items() if name.startswith(k)), "#b5b9bc")


def rgb(h):
    return tuple(int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))


def teile(geraet_nur=None):
    """Gerät komplett: Druckteile, Zuschnitte, Innenteile."""
    t = {**g.druckteile(), **g.zuschnitte(), **g.innenteile()}
    return {k: v for k, v in t.items() if geraet_nur is None or k in geraet_nur}


def anzeige():
    """Nur fürs Bild: die aktive Fläche des E-Papers liegt sichtbar hinter der Scheibe."""
    return g.fenster(0, g.Z0 - 0.02, g.Z0 + 0.1, 0.2)


def bild(pfad, szene, richtung, oben, groesse=(1400, 1400), zoom=1.0, texte=()):
    """szene: Liste (Name, Körper, Deckkraft). richtung: vom Motiv zur Kamera."""
    ren = vtk.vtkRenderer()
    ren.SetBackground(1, 1, 1)
    for name, s, alpha in szene:
        m = vtk.vtkPolyDataMapper()
        m.SetInputData(s.val().toVtkPolyData(0.03, 0.15, True))
        m.ScalarVisibilityOff()
        a = vtk.vtkActor()
        a.SetMapper(m)
        p = a.GetProperty()
        p.SetColor(*rgb(farbe(name)))
        p.SetOpacity(alpha)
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
        pr.SetFontSize(26)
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
    cam.Zoom(zoom)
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
