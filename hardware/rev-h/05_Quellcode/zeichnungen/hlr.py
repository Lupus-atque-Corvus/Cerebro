import math, pickle, os, hashlib
import cadquery as cq
from OCP.HLRBRep import HLRBRep_Algo, HLRBRep_HLRToShape
from OCP.HLRAlgo import HLRAlgo_Projector
from OCP.gp import gp_Ax2, gp_Pnt, gp_Dir
from OCP.TopExp import TopExp_Explorer
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopoDS import TopoDS
from OCP.BRepAdaptor import BRepAdaptor_Curve, BRepAdaptor_Surface
from OCP.GCPnts import GCPnts_QuasiUniformDeflection
from OCP.BRepLib import BRepLib
from OCP.GeomAbs import GeomAbs_Cylinder, GeomAbs_Plane, GeomAbs_Line

S3=math.sqrt(3); S2=math.sqrt(2)
VIEWS={'V':((0,0,1),(1,0,0)), 'L':((-1,0,0),(0,0,1)), 'R':((1,0,0),(0,0,-1)), 'O':((0,1,0),(1,0,0)),
       'U':((0,-1,0),(1,0,0)), 'H':((0,0,-1),(-1,0,0)), 'ISO':((1/S3,1/S3,1/S3),(1/S2,0,-1/S2)),
       'ISOB':((-1/S3,1/S3,-1/S3),(-1/S2,0,1/S2)), 'ISOU':((1/S3,-1/S3,1/S3),(1/S2,0,-1/S2))}
def cross(a,b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def to2d(view,p):
    n,x=VIEWS[view]; y=cross(n,x); return (dot(p,x),dot(p,y))
def _edges(comp,defl):
    out=[]
    if comp is None or comp.IsNull(): return out
    ex=TopExp_Explorer(comp,TopAbs_EDGE)
    while ex.More():
        e=TopoDS.Edge_s(ex.Current()); BRepLib.BuildCurves3d_s(e,1e-5)
        c=BRepAdaptor_Curve(e)
        if c.GetType()==GeomAbs_Line:
            a=c.Value(c.FirstParameter()); b=c.Value(c.LastParameter()); out.append([(a.X(),a.Y()),(b.X(),b.Y())])
        else:
            d=GCPnts_QuasiUniformDeflection(c,defl,c.FirstParameter(),c.LastParameter())
            if d.IsDone() and d.NbPoints()>1:
                out.append([(d.Value(i).X(),d.Value(i).Y()) for i in range(1,d.NbPoints()+1)])
        ex.Next()
    return out
def project(shape, view, defl=0.01, smooth=False):
    """shape: cq.Shape; returns dict vis, hid (polylines in view coords, mm)"""
    n,x=VIEWS[view]
    hlr=HLRBRep_Algo(); hlr.Add(shape.wrapped)
    hlr.Projector(HLRAlgo_Projector(gp_Ax2(gp_Pnt(0,0,0),gp_Dir(*n),gp_Dir(*x))))
    hlr.Update(); hlr.Hide()
    h=HLRBRep_HLRToShape(hlr)
    vis=_edges(h.VCompound(),defl)+_edges(h.OutLineVCompound(),defl)
    if smooth: vis+=_edges(h.Rg1LineVCompound(),defl)
    hid=_edges(h.HCompound(),defl)+_edges(h.OutLineHCompound(),defl)
    pts=[p for pl in vis+hid for p in pl]
    bb=(min(p[0] for p in pts),max(p[0] for p in pts),min(p[1] for p in pts),max(p[1] for p in pts)) if pts else (0,0,0,0)
    return {'vis':vis,'hid':hid,'bb':bb}
def holes(shape, rmax=3.0):
    """volle zylindrische Innenflaechen -> Liste dict(d, axis, center(xyz), depth)"""
    res=[]
    for f in shape.Faces():
        s=BRepAdaptor_Surface(f.wrapped)
        if s.GetType()!=GeomAbs_Cylinder: continue
        cyl=s.Cylinder(); r=cyl.Radius()
        if r>rmax: continue
        span=s.LastUParameter()-s.FirstUParameter()
        if span<2*math.pi-0.05: continue
        ax=cyl.Axis(); o=ax.Location(); d=ax.Direction()
        dv=(d.X(),d.Y(),d.Z()); ov=(o.X(),o.Y(),o.Z())
        from OCP.TopAbs import TopAbs_REVERSED
        if f.wrapped.Orientation()!=TopAbs_REVERSED: continue
        v0,v1=s.FirstVParameter(),s.LastVParameter(); vm=(v0+v1)/2
        cen=tuple(round(ov[i]+dv[i]*vm,3) for i in range(3))
        ax_i=max(range(3),key=lambda i:abs(dv[i]))
        res.append({'d':round(2*r,3),'axis':'XYZ'[ax_i] if abs(dv[ax_i])>0.999 else 'schräg','c':cen,'len':round(abs(v1-v0),2),'dv':dv})
    return res
def load(name):
    return cq.importers.importStep(f"brep/{name}.step").val()
def cached_project(name, shape, view, **kw):
    key=f"cache/{name}_{view}.pkl"
    if os.path.exists(key): return pickle.load(open(key,'rb'))
    r=project(shape,view,**kw); os.makedirs('cache',exist_ok=True); pickle.dump(r,open(key,'wb')); return r


# ---------------- Schnitte ----------------
def halfspace(shape, axis, val, keep):
    """keep '+': behaelt Material mit Koordinate > val."""
    B = 500.0
    lo = [-B, -B, -B]; size = [2 * B, 2 * B, 2 * B]
    i = 'XYZ'.index(axis)
    if keep == '+':
        lo[i] = val; size[i] = B
    else:
        lo[i] = val - B; size[i] = B
    box = cq.Solid.makeBox(size[0], size[1], size[2], cq.Vector(*lo))
    return shape.intersect(box)


def section_polys(shape, axis, val, view, defl=0.01):
    from OCP.BRepTools import BRepTools_WireExplorer
    B = 500.0
    n = [0, 0, 0]; n['XYZ'.index(axis)] = 1
    base = [0, 0, 0]; base['XYZ'.index(axis)] = val
    pl = cq.Face.makePlane(2 * B, 2 * B, cq.Vector(*base), cq.Vector(*n))
    com = shape.intersect(pl)
    polys = []
    for f in com.Faces():
        for w in f.Wires():
            pts = []
            ex = BRepTools_WireExplorer(w.wrapped)
            while ex.More():
                e = ex.Current()
                c = BRepAdaptor_Curve(e)
                d = GCPnts_QuasiUniformDeflection(c, defl, c.FirstParameter(), c.LastParameter())
                seg = [(d.Value(i).X(), d.Value(i).Y(), d.Value(i).Z()) for i in range(1, d.NbPoints() + 1)]
                from OCP.TopAbs import TopAbs_REVERSED
                if e.Orientation() == TopAbs_REVERSED:
                    seg = seg[::-1]
                pts += seg
                ex.Next()
            polys.append([to2d(view, p) for p in pts])
    return polys
