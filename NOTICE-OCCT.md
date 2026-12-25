# Open CASCADE Technology derivatives

These files follow the structure and algorithms of Open CASCADE Technology, written anew in laika_rs's own types; no Open CASCADE source, header or library is copied, included or linked.

Copyright (c) 1999-2026 OPEN CASCADE SAS. Licensed under the GNU Lesser General Public License version 2.1 with the Open CASCADE exception.

- src/brep.rs: TopoDS_Shape, TopoDS_TWire, TopoDS_TShell, TopoDS_TSolid, BRep_TVertex, BRep_TEdge, BRep_TFace, BRep_CurveOnSurface (the shape tables and their links), BRep_Tool (IsClosed, CurveOnSurface), BRepBuilderAPI_Sewing and MakeSolid (free faces joined into shells and solids)
- src/nurbscurve.rs, src/nurbsknot.rs: BuildTangents (end tangents of an interpolated cubic, `CurveInterpStyle::Occt`); curves from distinct knots and multiplicities
- src/nurbssurface.rs: surfaces from distinct knots and multiplicities
- src/proto/laika_proto.rs (generated from laika_proto's brep.proto): the same shape tables, and the kinds of Geom_Curve and Geom_Surface with their parametrisation
