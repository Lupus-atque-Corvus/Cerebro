"""Gemeinsame Daten fuer die Blaetter: Gehaeuse-Bezugssystem, Bohrungstabellen."""
import math, os, pickle
import hlr

OX, OY, OZ = -2.7, -2.7, 1.8          # Bezug: linke / untere Aussenflaeche, Frontflaeche (Modell)


def G(x, y, t):
    """Gehaeusekoordinaten (x ab links, y ab unten, t ab Frontflaeche nach hinten) -> Modell."""
    return (x + OX, y + OY, OZ - t)


def g_of(p):
    return (p[0] - OX, p[1] - OY, OZ - p[2])


_shapes = {}


def shape(name):
    if name not in _shapes:
        _shapes[name] = hlr.load(name)
    return _shapes[name]


def proj(name, view, shp=None, **kw):
    key = f"cache/{name}_{view}.pkl"
    if os.path.exists(key):
        return pickle.load(open(key, "rb"))
    r = hlr.project(shp if shp is not None else shape(name), view, **kw)
    os.makedirs("cache", exist_ok=True)
    pickle.dump(r, open(key, "wb"))
    return r


def section(name, axis, val, keep, view):
    key = f"cache/{name}_S{axis}{val}{keep}_{view}.pkl"
    if os.path.exists(key):
        return pickle.load(open(key, "rb"))
    s = shape(name)
    c = hlr.halfspace(s, axis, val, keep)
    r = hlr.project(c, view)
    r["sec"] = hlr.section_polys(s, axis, val, view)
    pickle.dump(r, open(key, "wb"))
    return r


def hole_rows(name, naming, skip=()):
    """Gruppierte Bohrungstabelle. naming: {(d, achse): (Kennbuchstabe, Benennung)}"""
    rows = {}
    for h in hlr.holes(shape(name), rmax=3.0):
        k = (h["d"], h["axis"])
        if k in skip:
            continue
        lab, ben = naming.get(k, ("?", "Bohrung"))
        x, y, t = g_of(h["c"])
        rows.setdefault(lab, {"d": h["d"], "ben": ben, "axis": h["axis"], "len": h["len"], "pos": []})["pos"].append((x, y, t))
    out = []
    for lab in sorted(rows):
        r = rows[lab]
        r["pos"].sort(key=lambda p: (round(p[1], 2), round(p[0], 2), round(p[2], 2)))
        out.append((lab, r))
    return out
