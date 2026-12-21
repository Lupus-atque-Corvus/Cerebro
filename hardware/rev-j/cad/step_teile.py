"""Listet alle Körper eines STEP-Modells mit Hüllquader (x, y, z in mm), sortiert nach z.

Grundlage der Maße in bauraum.py. Aufruf: python step_teile.py <modell.step>
(STEP des S/W-Boards aus dem Dimensions-ZIP, siehe hardware/basis-board/README.md).
"""

import sys

import cadquery as cq

sys.stdout.reconfigure(encoding="utf-8")
from OCP.STEPCAFControl import STEPCAFControl_Reader
from OCP.TDocStd import TDocStd_Document
from OCP.XCAFDoc import XCAFDoc_DocumentTool
from OCP.TDF import TDF_LabelSequence
from OCP.TCollection import TCollection_ExtendedString
from OCP.TDataStd import TDataStd_Name
from OCP.IFSelect import IFSelect_RetDone
doc = TDocStd_Document(TCollection_ExtendedString("XmlOcaf"))
r = STEPCAFControl_Reader(); r.SetNameMode(True)
assert r.ReadFile(sys.argv[1]) == IFSelect_RetDone
r.Transfer(doc)
st = XCAFDoc_DocumentTool.ShapeTool_s(doc.Main())
labels = TDF_LabelSequence(); st.GetFreeShapes(labels)
out=[]
def name(l):
    a = TDataStd_Name()
    return a.Get().ToExtString() if l.FindAttribute(TDataStd_Name.GetID_s(), a) else "?"
from OCP.TopLoc import TopLoc_Location
from OCP.TDF import TDF_Label
def walk(l, loc=TopLoc_Location(), path=""):
    ref = l
    if st.IsReference_s(l):
        ref = TDF_Label(); st.GetReferredShape_s(l, ref)
        loc = loc.Multiplied(st.GetLocation_s(l))
    nm = path + "/" + name(l)
    if st.IsAssembly_s(ref):
        ch = TDF_LabelSequence(); st.GetComponents_s(ref, ch)
        for i in range(1, ch.Length()+1):
            walk(ch.Value(i), loc, nm)
    else:
        s = st.GetShape_s(ref).Moved(loc)
        bb = cq.Shape.cast(s).BoundingBox()
        out.append((nm[-48:], bb))
for i in range(1, labels.Length()+1): walk(labels.Value(i))
for n,bb in sorted(out, key=lambda t:(t[1].zmin)):
    print(f"{n:48s} x {bb.xmin:7.2f}..{bb.xmax:7.2f}  y {bb.ymin:7.2f}..{bb.ymax:7.2f}  z {bb.zmin:6.2f}..{bb.zmax:6.2f}  ({bb.xlen:.2f} x {bb.ylen:.2f} x {bb.zlen:.2f})")
