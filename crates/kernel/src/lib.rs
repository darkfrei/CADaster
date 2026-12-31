//! cadaster-kernel: prism bodies, through holes, boss and pocket, revolve, taper, screw shapes
#![forbid(unsafe_code)]

// the table of the magic numbers; first, for its macro num!
#[macro_use]
pub mod numbers;
// what was nearer together than the precision of zero and became one place
pub mod zero;
// the shared library of small geometry functions: in a plane, in space (look here before writing a helper)
pub mod plane;
pub mod space;

mod arcs;
mod bent;
mod boolean;
mod boolean_arr;
mod boolean_asm;
mod boolean_clip;
mod boolean_place;
mod boolean_pool;
mod bore;
mod boxes;
mod chamfer;
mod drill;
mod fastener;
mod feature;
mod fillet;
mod fillet_clear;
mod fillet_ring;
mod folded;
mod folded_build;
mod folded_clash;
mod folded_clash_cv;
mod folded_clear;
mod folded_flat;
mod folded_tabs;
mod geom;
mod hole;
mod local;
mod local_curve;
mod local_feature;
mod local_out;
mod local_trace;
mod locate;
mod measure;
mod measure_checked;
mod measure_closed;
mod mesh_any;
mod mesh_curved;
mod mesh_spline;
mod chart;
mod clear;
mod cdt;
mod mirror;
mod mesh;
mod model;
mod names;
mod outline;
mod prism;
mod region;
mod refusal;
mod revolve;
mod round;
mod round_arr;
mod round_geo;
mod round_measure;
mod round_pair;
mod screw;
mod sphere_torus;
mod spline_face;
mod face_kept;
mod spline_surface;
mod spline;
mod twist;
mod two_spirals;
mod even_fill;
mod vase_mesh;
mod patch_mesh;
mod regular_mesh;
mod regular_soup;
pub use regular_soup::mesh_evened;
pub use regular_mesh::{mesh_tidied, RegularAsk, RegularMade};
mod normals;
pub use normals::{bends_both_ways, surface_normals};
mod taper;
mod step;
mod step_build;
mod step_check;
mod step_colour;
mod step_conic;
mod step_many;
mod step_place;
mod step_read;
mod step_spline;
mod step_swept;
mod step_units;
mod p21;
mod triangulate;
mod tray;
mod tray_edge;
mod validate;

pub use boolean::{combine, Combine};
pub use geom::{cross3, dot3, sub3};
pub use fillet::{edge_faces, fillet_edges, EdgeFaces, FilletWarning, Filleted};
pub use folded::{develop, folded, Blank, Flange};
pub use folded_clash::{folded_clashes, Clash, SheetPart};
pub use local::{became, change, Became, Change, Source, Stop};
pub use fastener::{screw_mesh, nut_mesh, Head, NutSpec, ScrewSpec, ThreadForm};
pub use measure_checked::Measured;
pub use measure_closed::ClosedVolume;
pub use mesh::Mesh;
pub use mesh_any::{MESH_BULGE_COARSE, MESH_REL};
pub use model::{Body, Edge, EdgeId, Face, FaceId, Generator, Loop, Surface, Vec3, VertexId};
pub use names::{Name, Names, Roles, ToolNames};
pub use outline::{Outline, Side};
pub use prism::prism;
pub use refusal::Refusal;
pub use step_many::write_step;
pub use step_read::{parse_step, read_step, StepModel, StepRefusal, StepSolid};
pub use step_read::{read_step_tree, StepNode, StepPart, StepTree};
pub use revolve::{revolve, revolve_outline};
pub use spline::{Meet, SplineCurve};
pub use spline_surface::SplineSurface;
pub use face_kept::{face_work, forget_faces};
pub use taper::tapered;
pub use tray::tray;
pub use twist::{helix, twisted};
pub use even_fill::{even_flats, shape_of, Shape};
pub use vase_mesh::{vase_edge, vase_mesh, vase_mesh_cut, vase_skin, vase_surface_distance, VaseNet, VaseSkin};
pub use twist::{inset, lobes, normal_lean, reach, rounded, scaled, star, vase, wall_lean, Between, Law, Vase, VaseLean, VaseMade, VaseRefusal, VaseWall};

mod fillet_general;
mod fillet_all;
mod fillet_chain;
mod fillet_general_fit;
mod fillet_general_lay;
mod fillet_general_path;
mod fillet_general_room;
pub use fillet_all::{fillet, fillet_with, FilletMade, FilletRefusal};
pub use fillet_chain::{tangent_chain, tangent_chains, Chains};
pub use fillet_general::{edge_faces_all, edge_faces_any, edge_normals, fillet_edges_general, fillet_edges_general_fit, FilletFit, GENERAL_TOLERANCE};
#[cfg(test)]
mod fillet_general_bodies;
#[cfg(test)]
mod fillet_general_tests;
#[cfg(test)]
mod near_tests;
mod chamfer_edges;
pub use chamfer_edges::{chamfer, chamfer_sized, chamfer_with, ChamferMade, ChamferSize};
mod boolean_any;
mod boolean_any_trim;
pub use boolean_any::{combine_any, combine_any_after, cut_many, placed_any, separate, stacked};
mod boolean_touch;
mod boolean_many;
mod boolean_proof;
pub use boolean_many::{cut_all, CutAll};
mod boolean_both;
mod boolean_behind;
pub use boolean_behind::{proved_whole_unless, Unsound};
pub use boolean_both::{common_all, fuse_all, FuseAll};
pub use boolean_proof::{proved_whole, Proof};
pub use boolean_touch::{combine_touching, stacked_apart, CLOSE, SAME};
pub use boolean_touch::{combine_crossing, combine_crossing_unless};
pub use two_spirals::{equal_parts, hollowed, two_spirals_lean, two_spirals_rings, vase_hollow, without_splits, Rings};

/// The first versions of what looks only at the neighbourhood now (docs/research-speed.md, `Look`): they look at the whole body at every step. Kept
/// as the reference that the tests compare the fast ones with; not for use
#[doc(hidden)]
pub mod whole {
    use crate::{boolean, chamfer_edges, fillet, fillet_all, local, Body, Change, ChamferMade, ChamferSize, Combine, EdgeId, FaceId, FilletMade, FilletRefusal, Filleted, Outline, Refusal, Stop, Vec3};
    pub fn bore(body: &mut Body, origin: Vec3, dir: Vec3, profile: &[[f64; 2]]) -> Result<usize, Refusal> {
        body.bore_by(fillet::Look::Whole, origin, dir, profile)
    }
    /// boss (`add`) or pocket, with a draft
    pub fn feature(body: &mut Body, face: FaceId, outline: &Outline, len: f64, draft_deg: f64, add: bool) -> Result<FaceId, Refusal> {
        body.feature(fillet::Look::Whole, face, outline, len, draft_deg, add)
    }
    pub fn combine(a: &Body, b: &Body, how: Combine) -> Result<Body, Refusal> {
        boolean::combine_by(fillet::Look::Whole, a, b, how)
    }
    pub fn change(a: &Body, b: &Body, how: Combine) -> Result<Change, Stop> {
        local::change_by(fillet::Look::Whole, a, b, how)
    }
    pub fn fillet_edges(body: &Body, edges: &[EdgeId], radius: f64) -> Result<Filleted, Refusal> {
        fillet::fillet_edges_by(fillet::Look::Whole, body, edges, radius)
    }
    pub fn fillet_with(body: &Body, edges: &[EdgeId], radius: f64, tolerance: f64, chain: bool) -> Result<FilletMade, FilletRefusal> {
        fillet_all::fillet_with_by(fillet::Look::Whole, body, edges, radius, tolerance, chain)
    }
    pub fn chamfer_sized(body: &Body, edges: &[EdgeId], size: ChamferSize, chain: bool, tolerance: f64) -> Result<ChamferMade, FilletRefusal> {
        chamfer_edges::chamfer_sized_by(fillet::Look::Whole, body, edges, size, chain, tolerance)
    }
}
mod teeth;
pub use teeth::{axes_apart, largest_shift, mesh_with_screws, round_wall, running, toothed, with_teeth, EndCut, Flank, Running, Teeth, TeethFault, Toothed};
mod lean;
pub use lean::{leaning, leaning_on, Lean, LeanFault, LeanRefusal, Leaned, LeanedOn};
mod defeature;
mod defeature_way;
mod defeature_words;
pub use defeature::{delete_faces, face_of_edge, ledge_band, Deleted, DeletedGroup};
mod defeature_move;
pub use defeature_move::{move_faces, Moved};
mod span;
pub use span::{meets, Span};
mod curved;
mod loft_match;
mod section_curve;
mod sweep_path;
mod sweep;
pub use sweep::{profile_at, sweep, Swept};
pub use sweep_path::{in_order, path_crossing, path_of_lines, path_of_sides, round_corners, Keep, PathCrossing, PathPiece, SweepStop};
mod loft;
pub use loft::{loft, Joining, Loft, LoftAsk, LoftStop, Section};
mod turned_conic;
mod union_find;
mod net;
pub use net::{read_stl, Net, NetLine};
mod net_tree;
pub use net_tree::{NetOff, NetPair, NetPlace, NetTree};
mod apart;
pub use apart::{apart, extent, Apart, Thing};
mod outline_offset;
pub use outline_offset::{offset_lines, Beside, Drawn2, Loop2, Offset2, Offset2Stop, OuterCorner};
mod offset_body;
pub use offset_body::{shell_skin, thickened, Thickened};
mod fillet_over;
mod vase_blend;
mod vase_rings;
pub use vase_rings::vase_ringed;
pub use vase_blend::{vase_blended, VaseBlended};
pub use fillet_over::{along_small_corners, roll_over, Over, RolledOver};
mod ridge;
mod stroke_net;
mod stroke_roof;
pub use stroke_roof::to_roof;
pub use ridge::{to_ridge, Ridged};
mod recognise;
pub use recognise::{flat_bytes, flat_from_bytes, net_trouble, recognise_net, NetAsk, NetBody, NetFaults, NetHole, NetKind, NetShell, NetStop, Recognised};
/// the single stages of `recognise_net` (recognise.rs), for tests and for finders of other kinds
pub mod recognise_stages {
    pub use crate::recognise::{claim_flat, find_twins, flat_body, flat_triangles, group_solids, keep_corners, net_crossings, net_ready, open_lines, part_shells, piece_of, settle_points, shortest_numbers, touching_point, trace_outlines, turn_caps, weld_near, FlatPlane, NetRegions, NetTwins, RegionKind};
}
mod mesh_surfaces;
pub use mesh_surfaces::{find_surfaces, find_surfaces_unless, NetNoise, NetPatch, NetSurfaces, SurfaceAsk};
