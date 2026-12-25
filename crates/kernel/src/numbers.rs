//! The table of the magic numbers of the kernel (and of the program): every threshold that decides "equal", "zero" or
//! "parallel", stops an iteration or guards a division has an entry here, grouped as
//! class . meaning . place, with what it is for. The code reads an entry with
//! `num!(class.meaning.place)`; the values of this file are the starting values, a settings file
//! or the command `set` may put others in while the program runs ([set]).
//!
//! A read is one relaxed load of an atomic 64 bit word: on x86-64 the same instruction as a read
//! of a plain variable; no lock, nothing to wait for.
// (names of the table are written as they are typed in the settings file)
#![allow(non_camel_case_types, dead_code)]

use std::sync::atomic::{AtomicU64, Ordering};

/// the value of an entry that counts now: `num!(class.meaning.place)`
macro_rules! num {
    ($class:ident . $meaning:ident . $place:ident) => {
        $crate::numbers::NOW.$class.$meaning.$place.get()
    };
}

/// one number of the table
pub struct Num(AtomicU64);

impl Num {
    const fn new(v: f64) -> Num {
        Num(AtomicU64::new(v.to_bits()))
    }

    #[inline(always)]
    pub fn get(&self) -> f64 {
        f64::from_bits(self.0.load(Ordering::Relaxed))
    }

    fn put(&self, v: f64) {
        self.0.store(v.to_bits(), Ordering::Relaxed);
    }
}

/// what is known of one number of the table
pub struct Entry {
    /// class.meaning.place
    pub name: &'static str,
    pub unit: &'static str,
    /// what the numbers of this meaning are for (the same text for all of one meaning)
    pub about: &'static str,
    /// where this one is read
    pub place: &'static str,
    /// the starting value
    pub value: f64,
    number: &'static Num,
}

impl Entry {
    /// the value that counts now
    pub fn now(&self) -> f64 {
        self.number.get()
    }
}

macro_rules! table {
    ($($class:ident $cabout:literal { $($meaning:ident $unit:literal $about:literal { $($place:ident = $value:expr, $at:literal;)* })* })*) => {
        /// the groups of the table; T is f64 (the starting values) or Num (the values that count)
        pub mod groups {
            $(pub mod $class {
                $(pub struct $meaning<T> {
                    $(pub $place: T,)*
                })*
                #[doc = $cabout]
                pub struct Class<T> {
                    $(pub $meaning: $meaning<T>,)*
                }
            })*
        }

        pub struct Numbers<T> {
            $(pub $class: groups::$class::Class<T>,)*
        }

        /// the starting values (for constants)
        pub const DEFAULT: Numbers<f64> = Numbers {
            $($class: groups::$class::Class { $($meaning: groups::$class::$meaning { $($place: $value,)* },)* },)*
        };

        /// the values that count now
        pub static NOW: Numbers<Num> = Numbers {
            $($class: groups::$class::Class { $($meaning: groups::$class::$meaning { $($place: Num::new($value),)* },)* },)*
        };

        /// all numbers, in the order of the table
        pub static ENTRIES: &[Entry] = &[
            $($($(Entry {
                name: concat!(stringify!($class), ".", stringify!($meaning), ".", stringify!($place)),
                unit: $unit,
                about: $about,
                place: $at,
                value: $value,
                number: &NOW.$class.$meaning.$place,
            },)*)*)*
        ];

        /// what the numbers of a class are about
        pub fn class_about(class: &str) -> &'static str {
            match class {
                $(stringify!($class) => $cabout,)*
                _ => "",
            }
        }
    };
}

/// the entry of this name (class.meaning.place)
pub fn find(name: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|e| e.name == name)
}

/// puts another value in; false when there is no such name. A value is a finite number.
pub fn set(name: &str, value: f64) -> bool {
    match find(name) {
        Some(e) if value.is_finite() => {
            e.number.put(value);
            true
        }
        _ => false,
    }
}

table! {
    angle "directions and angles" {
        full_turn "rad" "A sweep is a full circle / an angle is zero. Larger: arcs with a small gap close. Smaller: full circles are read as arcs." {
            addons = 0.0001, "addons/vase/mod:lean_words";
            boolean = 1e-06, "boolean_touch:joined, curved:goes_on, curve_words:ellipse_side, pairs:poly_arcs";
            model = 1e-07, "model:bent_profile";
            solids = 1e-09, "round_measure:rims_aligned, regions:simplify, bent:adjacent_clash, boxes:edge_box, +13 more";
            solids_edge_box = 2e-09, "boxes:edge_box";
            solids_on = 1e-12, "arcs:on, arcs:crossed_by_ray, round_geo:range, applying:towards";
        }
        parallel "sine" "Two directions are parallel (cross product, component or determinant of unit vectors). Larger: slightly tilted faces count as parallel. Smaller: computed parallels are seen as crossing." {
            boolean = 1e-06, "boolean_touch:joined, step_read:frame, boolean_arr:cross_points, chamfer_edges:across, +6 more";
            defeature = 0.02, "defeature_move:corner, defeature_words:band";
            defeature_rings = 0.0001, "defeature:rings";
            fillet = 1e-07, "fillet_ring:side_of, round_arr:arrange, repeats:core_of";
            fillet_over = 0.0035, "OVER in fillet_general";
            model = 1e-09, "round_measure:h_dphi, round_pair:relation, doc_face:same, fillet:lies, +39 more";
            model_side_of_face = 1e-05, "doc_lean:side_of_face";
            model_square_axes = 0.9999, "model:square_axes";
            round = 1e-10, "fastener:profile, lean:conic, local:plane_cone, round_pair:relation, +3 more";
            round_intern = 1e-08, "round_geo:intern";
            solids = 1e-12, "mirror:mirrored, region:flat_of, boolean_any_trim:known, chamfer:plan_shaft, +23 more";
            solids_parallel = 1e-09, "PARALLEL in bore, const PARALLEL";
            solids_tooth_walls = 1e-11, "teeth:tooth_walls, turned_conic:quadric";
            solids_turned = 0.001, "curved:turned, addons/sheet/trim:subtract_loops";
            step = 1e-14, "step_swept:is_revolved, turned_conic:plane_cut, addons/sheet/trim:both_lines";
            window = 0.999, "hole_panel:hole_at";
        }
        same_direction "1-cosine" "Two unit directions point the same (or opposite) way: |dot| near 1. Larger: faces of different direction merge. Smaller: rounding splits one direction into two." {
            addons = 0.999999, "addons/vase/mod:stands";
            boolean = 0.9, "boolean_touch:sections, boolean_any_trim:follow, boolean_touch:follow_until, defeature_way:free, +3 more";
            boolean_stacked = 1e-12, "boolean_any:stacked, round:same_surf";
            boolean_stacked_2 = 1e-09, "boolean_any:stacked, addons/vase/mod:of";
            defeature = 0.3, "defeature_way:free";
            defeature_free = 0.997, "defeature_way:free";
            fillet = 1e-08, "fillet_general_lay:shape";
            fillet_kink = 0.00087, "const KINK, KINK in fillet_general_lay";
            fillet_narrow = 0.99996, "const NARROW, NARROW in fillet_general_path";
            fillet_on = 0.0035, "ON in fillet_chain";
            fillet_smooth = std::f64::consts::PI / 1800.0, "SMOOTH in fillet_clear, const SMOOTH, SMOOTH in fillet, SMOOTH in fillet_ring";
            fillet_wide = 0.9962, "const WIDE, WIDE in fillet_general_path";
            local = 0.8, "local_trace:follow";
            model = 0.9999, "moving:arrows";
            model_varies = 1e-09, "VARIES in measure";
            sheet_app = 0.999, "addons/sheet/boxwrap:face_at";
        }
        square "cosine" "Two directions are at right angles (dot product near 0). Larger: tilted counts as square. Smaller: square ones are not recognised." {
            model_square = 0.0001, "const SQUARE, SQUARE in model";
            round = 1e-09, "boolean_touch:known_more, chamfer:plan_polygon, round_pair:relation, round_pair:plane_cyl, +1 more";
            round_edge_seg = 1e-06, "round:edge_seg, addons/sheet/trim:remap_children";
            round_plane_cyl = 0.001, "round_pair:plane_cyl";
            solids_square = 1e-10, "const SQUARE, SQUARE in bore";
        }
    }
    area "areas" {
        zero "mm2" "An area (of a face, loop, triangle) is nothing. Larger: thin real faces are dropped. Smaller: slivers survive. Sign tests use it too." {
            boolean = 1e-12, "round_arr:faces_of_cycles_tip, round_arr:arrange, boolean_any:together, boolean_arr:arrange, +7 more";
            geom_tol = 1e-07, "TOL in bent, TOL in curved, TOL in validate";
            mesh = 1e-18, "mesh_any:fill_once";
            mesh_mesh_face_curved = 1e-16, "mesh_curved:mesh_face_curved";
            sheet_app = 1e-09, "regular_mesh:bend, round_measure:mesh_cyl_general, spline_face:choose, app:pick_front, +4 more";
            sheet_app_centroid = 1e-300, "addons/sheet/trim:centroid";
            sheet_app_rebuild = 1e-10, "addons/sheet/trim:rebuild, addons/sheet/trim:apply";
            sheet_app_subtract_loops = 1e-14, "addons/sheet/trim:subtract_loops, addons/sheet/trim:triangulate";
            solids = 0.001, "normals:surface_normals";
        }
    }
    guard "floors that keep NaN away" {
        direction "mm|1" "A vector shorter than this has no direction. Larger: short real directions are refused or replaced. Smaller: a noise direction is normalised." {
            boolean = 1e-09, "clear:bends_in_plan, boolean_any_trim:place, boolean_clip:relation, folded_clash_cv:penetrates, +4 more";
            mesh = 1e-24, "mesh_curved:mesh_face_curved";
            model = 1e-14, "model:square_axes, model:unit_kept";
            sheet_app = 1e-300, "measure:unit, addons/sheet/flange:unit, addons/sheet/trim:unit";
            solids = 1e-12, "boxes:turns, eq:unit, drill:square_to, folded_flat:separated, +10 more";
            window = 0.001, "handle:way, handle:along";
        }
        division "other" "Floor under a divisor or length before normalising, so that no NaN appears. It should never decide anything." {
            boolean = 1e-06, "boolean:inside";
            boolean_size_of_turn = 0.25, "boolean_any_trim:size_of_turn";
            drawing = 0.001, "regions:points, boolean_touch:follow_until";
            fillet = 0.05, "fillet_general_room:ray_to";
            mesh = 1e-300, "drill:seg_seg_dist3, regular_mesh:foot, boolean_any_trim:locate, fillet_general_path:bend, +72 more";
            mesh_aspect = 0.75, "even_fill:aspect";
            mesh_bend = 1e-09, "regular_mesh:bend, app:pick_sketch, boolean_any_trim:nearest, boolean_any_trim:edge_for, +25 more";
            mesh_even_flats = 1.0, "even_fill:even_flats, deleting:off";
            model = 1e-15, "boolean_any_trim:pierces, pulling:crosses, pulling:over";
            solids = 4e-09, "teeth:arc_from";
            spline = 1e-18, "spline_surface:foot, addons/vase/asked:section";
            window = 1e-12, "tray_edge:mitred_terms, view:new, boolean_any_trim:place, boolean_any_trim:known, +10 more";
        }
    }
    iterate "when an iteration stops" {
        param_still "1" "Newton / bisection / golden section stops when the parameter no longer moves. Larger: coarse answers. Smaller: runs to the step limit." {
            boolean = 1e-15, "boolean_touch:foot, boolean_touch:edge_on_edge, boolean_touch:edge_through, defeature_way:foot, +4 more";
            boolean_locate = 1e-14, "boolean_any_trim:locate, fillet_general_room:root";
            boolean_through = 1e-13, "boolean_many:through, regular_mesh:foot";
            solids = 1e-16, "span:nearest, span:roots, spline:gauss, tray_edge:gauss_legendre";
            spline = 1e-09, "spline_surface:foot";
        }
        residual "mm" "An iteration is converged (distance left), or a result this far off is rejected. Larger: rough points accepted. Smaller: good points rejected, loops run full." {
            boolean = 1e-09, "boolean_any_trim:nearest, boolean_touch:edge_on_edge, boolean_any_trim:pierces, boolean_any_trim:follow, +5 more";
            boolean_edge_through = 1e-12, "boolean_touch:edge_through, boolean_touch:dip, boolean_touch:depth, spline:near, +1 more";
            boolean_edge_through_2 = 1e-08, "boolean_touch:edge_through";
            boolean_fit = 2e-07, "FIT in boolean_any_trim";
            boolean_meet = 1e-10, "boolean_any_trim:meet, boolean_any_trim:fall, defeature_move:meet, fillet_general_room:ray_to";
            boolean_nearest = 1e-06, "boolean_any_trim:nearest, boolean_many:through";
            boolean_pierces = 1e-14, "boolean_any_trim:pierces, boolean_any_trim:meet, fillet_general_path:meet, spline:near";
            chamfer = 1e-11, "chamfer_edges:along, fillet_general_path:meet, boolean_any_trim:meet";
            chamfer_along = 1e-15, "chamfer_edges:along, defeature_move:meet";
            defeature = 0.001, "defeature_move:meet, fillet_general_room:ray_to";
            fillet = 1e-13, "fillet_general_room:root, boolean_any_trim:level, boolean_many:through, boolean_touch:edge_through, +5 more";
            fillet_general_tolerance = 1e-06, "GENERAL_TOLERANCE in addons/vase/mod, GENERAL_TOLERANCE in doc_fillet, const GENERAL_TOLERANCE, GENERAL_TOLERANCE in combining, +5 more";
            fillet_ray_to = 0.5, "fillet_general_room:ray_to";
            local_fit = 3e-08, "const FIT, FIT in local_trace";
            solids_spline_target = 1e-08, "const SPLINE_TARGET, SPLINE_TARGET in screw";
            solver_tol = 1e-10, "const TOL, TOL in newton";
            spline = 1e-07, "chamfer_edges:cut_chain_once, spline_face:follow, spline_face:trace";
        }
    }
    length "distances and sizes" {
        contact "mm" "Two things touch or a gap is zero (clearance, grazing, tangent contact). Larger: close bodies are refused or taken as touching. Smaller: touching ones are taken as apart and the result is broken." {
            boolean = 0.01, "boolean_any:cut_many";
            boolean_apart = 0.0001, "const APART, APART in boolean_any";
            boolean_band = 4e-07, "BAND in round_pair, BAND in boolean_clip, BAND in boolean_arr, const BAND, +4 more";
            boolean_close = 1e-05, "CLOSE in boolean_touch, const CLOSE";
            boolean_near = 1e-05, "NEAR in boolean_touch, NEAR in boolean_any_trim, NEAR in boolean_any, const NEAR, +1 more";
            boolean_side = 0.95, "boolean_touch:side";
            boolean_touch_same = 1e-06, "SAME in boolean_touch";
            fillet = 0.0001, "fillet:left";
            fillet_gap = 0.001, "GAP in fillet_clear, GAP in fillet, GAP in fillet_general_room, const GAP, +3 more";
            fillet_over = 0.0035, "const OVER";
            folded_clear = 1e-06, "CLEAR in folded_clash, const CLEAR, CLEAR in folded_clear, CLEAR in folded_flat";
            folded_pen = 1e-09, "PEN in folded_clash_cv, const PEN";
            folded_snap = 1e-09, "SNAP in folded";
            geom_tol = 1e-07, "TOL in validate, TOL in region, TOL in curved, TOL in bent, +4 more";
            lean_near = 1e-07, "const NEAR";
            local_flat = 0.0001, "const FLAT, FLAT in local_trace";
            mesh = 1e-05, "vase_mesh:new, defeature_way:cut_back, vase_mesh:patch";
            model_meets = 1e-06, "const MEETS, MEETS in model";
            model_varies = 1e-09, "const VARIES";
            round_amb = 5e-05, "AMB in round_geo, const AMB";
            round_clear = 0.0002, "CLEAR in round_arr, const CLEAR";
            round_sag = 1e-05, "SAG in round_geo, const SAG";
            sheet_app = 1e-06, "spline_face:ways, addons/sheet/trim:bends_clear, addons/vase/mod:of, lean:track, +5 more";
            sheet_app_both_lines = 1e-12, "addons/sheet/trim:both_lines";
            sheet_app_eps = 1e-07, "EPS in addons/sheet/unfold, const EPS";
            sheet_app_zones_of = 1e-08, "addons/sheet/unfold:zones_of";
            sheet_app_zones_of_2 = 0.001, "addons/sheet/unfold:zones_of";
            solids = 1e-09, "lean:clash, teeth:toothed, arcs:arc_arc_gap, bent:adjacent_clash, +8 more";
            solids_margin = 0.05, "MARGIN in fastener, const MARGIN";
            solids_nut_mesh = 0.1, "fastener:nut_mesh, mesh_curved:mesh_face_curved";
            solids_screw_mesh = 2.0, "fastener:screw_mesh";
            spline = 1e-07, "spline_face:trace, addons/sheet/trim:trim, boolean_touch:bundled, twist:moved_in, +1 more";
            spline_far = 0.05, "FAR in boolean_behind, FAR in boolean_proof, FAR in chamfer_edges, FAR in boolean_any, +11 more";
        }
        lies_on "mm" "A point lies on a line, plane, surface or axis. Larger: near misses count as contact. Smaller: points computed to lie there are reported off it." {
            boolean = 1e-11, "boolean_any_trim:known, lean:track, step_swept:conic_of, turned_conic:quadric";
            boolean_edge_for = 1e-08, "boolean_any_trim:edge_for, folded_build:coplanar";
            boolean_fit = 2e-07, "FIT in boolean_any, FIT in boolean_proof, const FIT, FIT in boolean_behind, +2 more";
            boolean_near = 1e-05, "NEAR in boolean_many, NEAR in boolean_any_trim";
            boolean_snap = 1e-07, "SNAP in round_pair, SNAP in boolean";
            boolean_touch_same = 1e-06, "SAME in boolean_touch";
            chamfer = 0.001, "chamfer_edges:through, defeature_move:edge, fillet_general:follow, mesh_any:along, +1 more";
            defeature_spot = 1e-06, "SPOT in defeature_way, SPOT in defeature";
            fillet_on = 0.0035, "const ON";
            folded = 1e-12, "folded_clash_cv:distance, regular_soup:foot";
            folded_eps = 1e-09, "EPS in tray";
            folded_joint_tol = 1e-07, "JOINT_TOL in folded_tabs, JOINT_TOL in folded";
            folded_snap = 1e-09, "SNAP in folded";
            geom_tol = 1e-07, "TOL in chamfer, TOL in revolve, TOL in bore, TOL in curved, +5 more";
            lean_near = 1e-07, "NEAR in lean";
            model = 1e-06, "hole_panel:straight_sides, fillet:lies, model:drill_along_z, boolean:inside, +19 more";
            model_draw_curves = 1e-10, "doc_curves:draw_curves, addons/sheet/trim:drop_straight";
            model_near = 1e-06, "NEAR in doc_face";
            model_on = 1e-06, "const ON, ON in model";
            model_own_faces = 0.05, "deleting:own_faces";
            model_side_along = 1e-05, "stepin:changed, round:inside, boolean:inside, local:load_face, +8 more";
            model_turn_round = 1e-07, "model:turn_round, model:crossings, addons/sheet/trim:remap_children, boolean_any_trim:edge_for, +6 more";
            model_turn_round_2 = 0.0001, "chamfer_edges:along, model:turn_round, model:threaded, addons/sheet/boxwrap:face_at";
            model_under = 2e-06, "doc_lean:under";
            sheet_app = 1e-09, "addons/vase/mod:profile, addons/sheet/trim:rebuild, defeature:through, model:base_body, +12 more";
            sheet_app_fill = 0.02, "addons/sheet/unfold:fill";
            sheet_app_on = 5e-07, "ON in addons/sheet/trim, const ON";
            sheet_app_tol = 1e-07, "const TOL, TOL in addons/sheet/trim";
            solids = 1e-13, "twist:rail";
            solids_curve = 2e-09, "curved:curve";
        }
        margin "mm" "Margin added round a box, sheet or interval before asking \"inside / near\". Larger: more candidates, slower. Smaller: a candidate on the rim is missed." {
            boolean_band = 4e-07, "BAND in boolean_arr, BAND in boolean_clip, BAND in round_arr, BAND in round_pair, +1 more";
            boolean_close = 1e-05, "CLOSE in boolean_touch";
            boolean_near = 1e-05, "NEAR in boolean_any_trim";
            fillet_gap = 0.001, "GAP in fillet_clear, GAP in fillet_general_room, GAP in chamfer_edges";
            geom_tol = 1e-07, "TOL in bore, TOL in region, TOL in validate, TOL in clear, +2 more";
            round_sag = 1e-05, "SAG in round_pair, SAG in round_geo";
        }
        same_geometry "mm" "Two radii, offsets, centres or boxes are the same: faces and edges are treated as one geometry. Larger: distinct surfaces are merged. Smaller: equal surfaces stay two, the boolean refuses." {
            boolean_any_same = 1e-06, "SAME in boolean_any, const SAME";
            boolean_snap = 1e-07, "SNAP in round, SNAP in round_pair, SNAP in boolean_asm";
            boolean_touch_same = 1e-06, "SAME in boolean_touch, const SAME";
            defeature_spot = 1e-06, "SPOT in defeature_way";
            drawing = 0.001, "regions:arrange_arcs";
            folded_eps = 1e-09, "EPS in tray";
            geom_tol = 1e-07, "TOL in curved, TOL in revolve, TOL in chamfer, TOL in twist";
            lean_near = 1e-07, "NEAR in lean";
            model = 1e-06, "round:edge_seg, doc_regions:circle_taken, fillet:lies, repeats:mouths_rounded, +8 more";
            model_arc_fit = 2e-06, "ARC_FIT in pairs, const ARC_FIT";
            model_axis_of = 0.002, "moving:axis_of";
            model_ellipse_side = 0.0001, "curve_words:ellipse_side";
            model_near = 1e-06, "NEAR in doc_face, const NEAR";
            model_same = 1e-05, "doc_face:same, doc_face:step_words";
            round = 1e-07, "round_geo:intern, bent:check, curved:goes_on";
            sheet_app_sides = 1e-05, "SIDES in addons/sheet/unfold, const SIDES";
            solids = 1e-09, "teeth:round_wall, model:kernel_bore, repeats:core_of, fillet_general_lay:end_edge, +15 more";
            solids_rsnap = 1e-09, "RSNAP in bore, const RSNAP";
            solids_screw_mesh = 1e-12, "fastener:screw_mesh, normals:plain, fastener:nut_mesh, twist:vase, +12 more";
            solids_tol_z = 1e-07, "const TOL_Z, TOL_Z in fastener";
            solids_vase = 1e-13, "twist:vase";
            step = 1e-11, "step_swept:alike";
        }
        same_point "mm" "Two points (or ends) nearer than this are one point. Larger: separate vertices are glued, small features vanish. Smaller: one corner computed twice stays two, loops do not close." {
            boolean = 1e-12, "boolean_any:without_screws, twist:lay_walls";
            boolean_near = 1e-05, "NEAR in boolean_many, NEAR in boolean_any, NEAR in boolean_any_trim";
            boolean_snap = 1e-07, "SNAP in boolean_clip, SNAP in round_pair, SNAP in boolean_arr, const SNAP, +5 more";
            boolean_touch_same = 1e-06, "SAME in boolean_touch";
            defeature_spot = 1e-06, "SPOT in defeature, SPOT in defeature_move, SPOT in defeature_way, const SPOT";
            fillet = 1e-05, "fillet_general:joint_of";
            folded_build_pool_tol = 1e-08, "const POOL_TOL, POOL_TOL in folded_build";
            folded_eps = 1e-09, "const EPS";
            folded_flat_pool_tol = 1e-08, "const POOL_TOL, POOL_TOL in folded_flat";
            folded_joint_tol = 1e-07, "JOINT_TOL in folded, const JOINT_TOL";
            folded_snap = 1e-09, "SNAP in folded, const SNAP";
            geom_tol = 1e-07, "TOL in twist, TOL in bent, TOL in bore, TOL in revolve, +3 more";
            local = 1e-07, "local_curve:same, teeth:joined, doc:take_step, model:build_with";
            model = 1e-09, "bent:check, defeature_move:edge, defeature:proved, local_curve:same, +31 more";
            model_find = 1e-06, "lean:grow, curved:turned, teeth:tooth_walls, deleting:like, +12 more";
            model_same = 1e-07, "SAME in cap, const SAME";
            sheet_app_tol = 1e-07, "TOL in addons/sheet/trim";
            solids_joint = 1e-09, "JOINT in curved, const JOINT";
        }
        smallest_size "mm" "A size (radius, height, width, thickness) below this is refused or not made. Larger: legal small parts are refused. Smaller: degenerate parts reach the builders." {
            boolean = 0.01, "boolean_touch:between_surfaces, app:pull_tried";
            boolean_edge_for = 1e-08, "boolean_any_trim:edge_for";
            defeature = 1e-15, "defeature_move:slides";
            fillet_gap = 0.001, "GAP in chamfer_edges, GAP in fillet_ring, GAP in fillet, GAP in fillet_general_lay, +2 more";
            folded_min_arc = 0.0001, "const MIN_ARC, MIN_ARC in folded";
            folded_min_cut = 1e-06, "MIN_CUT in folded, MIN_CUT in folded_tabs, const MIN_CUT";
            folded_min_thick = 1e-05, "const MIN_THICK, MIN_THICK in folded";
            geom_tol = 1e-07, "TOL in twist, TOL in revolve, TOL in taper, TOL in vase_mesh";
            lean_near = 1e-07, "NEAR in lean";
            mesh = 1e-05, "regular_mesh:edges, vase_mesh:heights_free";
            round = 1e-06, "round_pair:relation, curves:check, addons/sheet/flange:plan, boolean_many:size_of, +13 more";
            round_min_bend = 0.001, "const MIN_BEND, MIN_BEND in round_arr";
            sheet_app = 0.001, "addons/sheet/flange:plan, addons/sheet/boxwrap:propose, teeth:with_teeth, defeature:new, +7 more";
            solids = 1e-09, "drawing:draw_take, validate:new, round_pair:relation, turned_conic:plane_cut, +13 more";
            solids_margin = 0.05, "MARGIN in fastener";
            solids_point_dist = 1e-12, "arcs:point_dist, twist:helix";
            solids_with_teeth = 0.0001, "teeth:with_teeth";
        }
        zero_edge "mm" "An edge, segment or distance shorter than this counts as nothing. Larger: real short edges are dropped. Smaller: slivers with no direction get through." {
            boolean = 1e-06, "boolean_any_trim:new, boolean_any_trim:place, boolean_clip:relation, fillet_general_path:new, +4 more";
            defeature = 0.0001, "defeature:sprout, moving:axis_of";
            defeature_spot = 1e-06, "SPOT in defeature, SPOT in defeature_move";
            defeature_through = 1e-14, "defeature:through";
            folded_eps = 1e-09, "EPS in tray";
            geom_tol = 1e-07, "TOL in twist, TOL in chamfer, TOL in bore, TOL in revolve, +3 more";
            solids = 1e-09, "curved:goes_on, addons/sheet/trim:joint_stretches, boolean_any:without_screws, boolean_any_trim:new, +15 more";
            solids_crossings = 2e-05, "span:crossings";
            solids_toothed = 1e-07, "teeth:toothed";
            solids_way = 1e-12, "round_arr:arrange, span:way, arcs:point_dist, arcs:seg_arc_gap, +9 more";
        }
    }
    param "parameters of curves" {
        range_end "1" "A parameter or angle lies on the end of its range [t0,t1]. Larger: cuts near an end are taken as the end. Smaller: an end computed with rounding falls outside." {
            boolean = 1e-12, "addons/sheet/trim:fill_notches, boolean_many:outside, arcs:seg_arc_hits, boolean_any_trim:look_up, +7 more";
            fillet = 0.0001, "fillet_general_path:arc_over_chord";
            folded = 2e-09, "folded_build:node";
            mesh = 0.001, "vase_mesh:columns";
            sheet_app = 1e-06, "boolean:inside, defeature_words:gone, round:inside, round:inside_by, +6 more";
            solids = 1e-09, "round_pair:finish_on_seg, fastener:profile, patch_mesh:sow, mesh_any:along, +15 more";
            spline = 1e-10, "spline:steps";
        }
    }
    relative "numbers relative to the sizes" {
        conic_coefficient "1" "A coefficient of the plane-cone conic is zero: chooses circle / ellipse / parabola / hyperbola / lines." {
            lean = 1e-07, "lean:conic, local:plane_cone";
            lean_conic = 1e-11, "lean:conic, local:plane_cone";
            local = 1e-09, "local:plane_cone, lean:conic";
            local_plane_cone = 1e-06, "local:plane_cone";
        }
        degenerate "1" "A determinant, pivot or sine relative to the sizes is zero: the system has no clean solution. Larger: skewed but solvable cases are given up. Smaller: noise is solved." {
            boolean = 1e-14, "boolean_any:segs_near, boolean_touch:edge_on_edge, cdt:incircle, spline_surface:foot, +2 more";
            boolean_edge_on_edge = 0.0001, "boolean_touch:edge_on_edge, newton:go";
            boolean_fall = 1e-07, "boolean_any_trim:fall, boolean_touch:edge_on_edge";
            boolean_level = 1e-10, "boolean_any_trim:level, spline_face:check";
            boolean_through = 0.1, "boolean_touch:through";
            chamfer = 1e-09, "chamfer_edges:volume, fillet_general_path:solve3, spline_face:check, newton:line, +3 more";
            fillet = 1e-20, "fillet_general_path:bend";
            mesh = 0.001, "regular_mesh:pocket, newton:go";
            mesh_orient = 4.5e-16, "cdt:orient";
            round = 1e-12, "round_geo:ray, drill:plan_ellipse_contains, fillet_general_fit:interpolate, fillet_general_lay:shape, +4 more";
            solver_dead = 1e-11, "const DEAD, DEAD in newton";
            spline = 1e-06, "spline_surface:beside, span:crossings";
            spline_foot = 1e-24, "spline_surface:foot";
            spline_near = 1e-08, "spline:near";
        }
        grazing_ray "1" "A ray grazes a curved face (discriminant near 0): another ray direction is taken." {
            round = 1e-09, "round:inside, round:inside_by, round_pair:relation";
        }
    }
    square "squared lengths" {
        zero "mm2" "A squared length that is zero (the segment is a point). Larger: short segments are treated as points. Smaller: division by almost nothing." {
            folded = 1e-30, "folded_clash_cv:seg_seg, spline_surface:foot, model:face_round";
            model = 1e-18, "applying:read_places, measure:meet";
            sheet_app = 1e-12, "addons/sheet/trim:near_region, addons/sheet/trim:subtract_loops, step:perpendicular, project:apply_line, +3 more";
            sheet_app_clean = 1e-07, "addons/sheet/trim:clean";
            sheet_app_seg_seg = 1e-300, "addons/sheet/trim:seg_seg";
            spline = 1e-20, "spline_surface:drift";
            step = 1e-24, "step_many:band_seam";
            window = 1e-06, "move_tool:move_drag";
        }
    }
    volume "volumes" {
        zero "rel" "A volume relative to the operands is nothing (no outer body, empty result)." {
            round = 1e-300, "round:combine_known";
            round_combine_known = 1e-12, "round:combine_known";
            round_combine_known_2 = 1e-09, "round:combine_known";
        }
    }
}
