//! The table of the magic numbers of the kernel (and of the program): every threshold that decides "equal", "zero" or
//! "parallel", stops an iteration or guards a division, and every count, step, chord and factor of a method has an entry here, grouped as
//! class . meaning . place, with what it is for. The code reads an entry with
//! `num!(class.meaning.place)`; the values of this file are the starting values, a settings file
//! or the command `set` may put others in while the program runs ([set]).
//!
//! Two layers. [NOW] is the table of the PROGRAM. A model that was built with other numbers is worked on with a table of
//! its own ([Numbers::made]), which counts for this thread while a [Scope] lives and for nobody else: another model, another
//! thread and the program's own table never see it. The code asks [now] and does not know which of the two it reads.
//!
//! A read is a look at one word of the thread and one relaxed load of an atomic 64 bit word; no lock, nothing to wait for.
// (names of the table are written as they are typed in the settings file)
#![allow(non_camel_case_types, dead_code)]

use std::sync::atomic::{AtomicU64, Ordering};

/// the value of an entry that counts now: `num!(class.meaning.place)`
macro_rules! num {
    ($class:ident . $meaning:ident . $place:ident) => {
        $crate::numbers::now().$class.$meaning.$place.get()
    };
}

/// a whole number of the table (a count): `int!(class.meaning.place)`, the type is the one the place needs
macro_rules! int {
    ($class:ident . $meaning:ident . $place:ident) => {
        crate::numbers::Whole::of(crate::numbers::now().$class.$meaning.$place.get())
    };
    ($class:ident . $meaning:ident . $place:ident, $type:ty) => {
        crate::numbers::now().$class.$meaning.$place.get() as $type
    };
}

/// the whole number types a count can be read as
pub trait Whole {
    fn of(v: f64) -> Self;
}

macro_rules! whole {
    ($($t:ty)*) => {
        $(impl Whole for $t {
            #[inline(always)]
            fn of(v: f64) -> $t {
                v as $t
            }
        })*
    };
}
whole!(usize isize u8 u16 u32 u64 i8 i16 i32 i64);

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
    /// the same entry in any table
    of: fn(&Numbers<Num>) -> &Num,
}

impl Entry {
    /// the value that counts now
    pub fn now(&self) -> f64 {
        self.number.get()
    }

    /// the value in this table
    pub fn in_table(&self, t: &Numbers<Num>) -> f64 {
        (self.of)(t).get()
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

        /// a table with the starting values
        fn starting() -> Numbers<Num> {
            Numbers {
                $($class: groups::$class::Class { $($meaning: groups::$class::$meaning { $($place: Num::new($value),)* },)* },)*
            }
        }

        /// all numbers, in the order of the table
        pub static ENTRIES: &[Entry] = &[
            $($($(Entry {
                name: concat!(stringify!($class), ".", stringify!($meaning), ".", stringify!($place)),
                unit: $unit,
                about: $about,
                place: $at,
                value: $value,
                number: &NOW.$class.$meaning.$place,
                of: |t| &t.$class.$meaning.$place,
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

thread_local! {
    // the table of the model this thread works on; None: that of the program
    static MODEL: std::cell::Cell<Option<&'static Numbers<Num>>> = const { std::cell::Cell::new(None) };
}

/// the table that counts for this thread
#[inline(always)]
pub fn now() -> &'static Numbers<Num> {
    MODEL.get().unwrap_or(&NOW)
}

/// while it lives this thread works with the table it was made for; then with the one before
#[must_use]
pub struct Scope(Option<&'static Numbers<Num>>);

/// this thread works with this table from here on (None: with that of the program)
pub fn scope(t: Option<&'static Numbers<Num>>) -> Scope {
    Scope(MODEL.replace(t))
}

impl Drop for Scope {
    fn drop(&mut self) {
        MODEL.set(self.0);
    }
}

/// the table a scope of this thread gives, to hand it to another thread
pub fn scoped() -> Option<&'static Numbers<Num>> {
    MODEL.get()
}

/// the numbers of a model: its precision of zero (mm) and the entries that differ from what follows from it
pub type Own = (f64, Vec<(&'static str, f64)>);

impl Numbers<Num> {
    /// The table of a model: the starting values, those that follow from its precision of zero ([DERIVED]), and its own
    /// entries. One table is made for every different set of numbers and kept to the end of the program (about 10 KB each).
    pub fn made(zero: f64, own: &[(&str, f64)]) -> &'static Numbers<Num> {
        type Kept = Vec<(Own, &'static Numbers<Num>)>;
        static MADE: std::sync::Mutex<Kept> = std::sync::Mutex::new(Vec::new());
        let own: Vec<(&'static str, f64)> = own.iter().filter_map(|(n, v)| find(n).map(|e| (e.name, *v))).collect();
        let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = made.iter().find(|m| m.0 .0.to_bits() == zero.to_bits() && m.0 .1 == own) {
            return t.1;
        }
        let t = starting();
        for d in DERIVED {
            if let Some(e) = find(d.name) {
                (e.of)(&t).put(d.at(zero));
            }
        }
        for (n, v) in &own {
            if let Some(e) = find(n) {
                (e.of)(&t).put(*v);
            }
        }
        let t: &'static Numbers<Num> = Box::leak(Box::new(t));
        made.push(((zero, own), t));
        t
    }
}

/// the entries of the program's table that are not at their starting values
pub fn changed() -> Vec<(&'static str, f64)> {
    ENTRIES.iter().filter(|e| e.now().to_bits() != e.value.to_bits()).map(|e| (e.name, e.now())).collect()
}

/// THE PRECISION OF ZERO (mm) that a model has when nothing is said: two places nearer together than it are one place
pub const ZERO: f64 = 1e-5;
/// the smallest and the largest a model can be given. Below: the edges the kernel fits itself lie up to 1e-6 mm off their
/// faces. Above: the marches along curves and the smallest steps of the older boolean are no longer small against it
pub const ZERO_LEAST: f64 = 1e-6;
pub const ZERO_MOST: f64 = 1e-3;

/// an entry that follows from the precision of zero z of the model: z times `factor`, never below `floor`
pub struct OfZero {
    pub name: &'static str,
    pub factor: f64,
    pub floor: f64,
}

impl OfZero {
    /// its value at this precision; at the usual one it is the starting value to the last bit
    pub fn at(&self, zero: f64) -> f64 {
        match find(self.name) {
            Some(e) if zero == ZERO => e.value,
            _ => (zero * self.factor).max(self.floor),
        }
    }
}

/// does this entry follow from the precision of zero
pub fn of_zero(name: &str) -> Option<&'static OfZero> {
    DERIVED.iter().find(|d| d.name == name)
}

const fn follows(name: &'static str, factor: f64, floor: f64) -> OfZero {
    OfZero { name, factor, floor }
}

/// the entries that follow from the precision of zero. A starting value in the table below is what the factor gives at [ZERO]
pub static DERIVED: &[OfZero] = &[
    follows("length.same_point.boolean_snap", 1.0, 1e-7),
    follows("length.lies_on.boolean_snap", 1.0, 1e-7),
    follows("length.same_geometry.boolean_snap", 1.0, 1e-7),
    follows("length.contact.boolean_band", 1.0, 1e-7),
    follows("length.margin.boolean_band", 1.0, 1e-7),
    follows("length.same_point.boolean_touch_same", 1.0, 1e-6),
    follows("length.lies_on.boolean_touch_same", 1.0, 1e-6),
    follows("length.same_geometry.boolean_touch_same", 1.0, 1e-6),
    follows("length.contact.boolean_touch_same", 1.0, 1e-6),
    follows("length.contact.boolean_close", 1.0, 1e-6),
    follows("length.margin.boolean_close", 1.0, 1e-6),
    follows("length.contact.boolean_near", 1.0, 2e-6),
    follows("length.lies_on.boolean_near", 1.0, 2e-6),
    follows("length.same_point.boolean_near", 1.0, 2e-6),
    follows("length.margin.boolean_near", 1.0, 2e-6),
    follows("length.margin.boolean_attempt", 1.0, 1e-5),
    follows("length.contact.boolean_apart", 10.0, 1e-4),
    follows("samples.grid.boolean_cell", 2.0, 4e-6),
    follows("output.rounding.step_zero", 1.0, 1e-7),
];

table! {
    angle "directions and angles" {
        full_turn "rad" "A sweep is a full circle / an angle is zero. Larger: arcs with a small gap close. Smaller: full circles are read as arcs." {
            vase_blend = 1e-6, "vase_blend:Polar::new";
            addons = 0.0001, "addons/vase/mod:lean_words";
            boolean = 1e-06, "boolean_touch:joined, curved:goes_on, curve_words:ellipse_side, pairs:poly_arcs";
            defeature = 1e-06, "defeature_ledge:onward";
            model = 1e-07, "model:bent_profile";
            solids = 1e-09, "bent:adjacent_clash, boxes:edge_box, curved:goes_on, round_measure:rims_aligned, +13 more";
            solids_edge_box = 2e-09, "boxes:edge_box";
            solids_on = 1e-12, "arcs:on, arcs:crossed_by_ray, round_geo:range, applying:towards";
            solids_sweep_angle = 1e-12, "sweep_path:sweep_angle";
        }
        limit "other" "A limit of angle, lean, turn or triangle shape that picks a branch or refuses. Its effect differs by place; see the functions." {
            fillet_over_follow = 0.175, "fillet:over_once (corners up to 10 degrees are gone round with chain on)";
            // degrees: two leans nearer together than this are one
            two_spirals_same = 0.01, "two_spirals:two_spirals_lean";
            addons_inner_lean = 0.99, "addons/vase/asked:inner_lean, addons/vase/asked:section";
            addons_leans = 89.999, "addons/vase/mod:leans";
            addons_leans_2 = 1e-06, "addons/vase/mod:leans";
            addons_with = 45.0, "addons/gears/mod:with";
            addons_with_2 = 60.0, "addons/gears/mod:with";
            addons_with_3 = 89.0, "addons/gears/mod:with";
            boolean_around = 0.02, "boolean_touch:around";
            boolean_nearest = 0.3, "boolean_any_trim:nearest";
            boolean_turn = 0.12, "const TURN";
            chamfer_along = 0.8, "chamfer_edges:along";
            chamfer_min_end = 0.0523, "const MIN_END";
            chamfer_min_lean = 360.0, "const MIN_LEAN";
            chamfer_ruled = 0.6, "chamfer_edges:ruled";
            chamfer_skin = 0.02, "chamfer_edges:skin";
            chamfer_turn = 0.06, "const TURN";
            fillet_area_over = 1e-09, "fillet_general_room:area_over";
            fillet_canal = 0.17, "fillet_general_fit:canal";
            fillet_canal_2 = 0.6, "fillet_general_fit:canal";
            fillet_follow = 2.0, "fillet_general_path:follow";
            fillet_min_angle = 0.01745, "const MIN_ANGLE";
            fillet_min_angle_2 = 180.0, "const MIN_ANGLE";
            fillet_min_end = 0.0523, "const MIN_END";
            fillet_nearly = 0.0523, "const NEARLY";
            fillet_skin = 0.02, "fillet_general_room:skin";
            fillet_turn = 0.06, "const TURN";
            fillet_turn_2 = 1.55, "fillet_general_room:turn, fillet_general_room:area_over";
            folded_prism = 0.5, "folded_clash_cv:prism, folded_clear:prism";
            lean_leaning = 89.0, "lean:leaning";
            local_follow = 0.5, "local_trace:follow";
            mesh_better = 0.5, "patch_mesh:better, regular_mesh:drawn_together";
            mesh_caps_turned = 8.0, "regular_mesh:caps_turned, regular_mesh:spread_out, regular_mesh:mesh_tidied";
            mesh_caps_turned_2 = 0.866, "regular_mesh:caps_turned";
            mesh_caps_turned_3 = 0.92, "regular_mesh:caps_turned";
            mesh_clear = 0.05, "patch_mesh:clear";
            mesh_columns_free = 0.8, "vase_mesh:columns_free, regular_mesh:threes_out, regular_mesh:caps_turned";
            mesh_columns_free_2 = 0.2, "vase_mesh:columns_free";
            mesh_draw_to = 1e-06, "patch_mesh:draw_to";
            mesh_drawn_together = 0.02, "regular_mesh:drawn_together";
            mesh_drawn_together_2 = 9.0, "regular_mesh:drawn_together";
            mesh_drawn_together_3 = 20.0, "regular_mesh:drawn_together";
            mesh_edges = 1.6, "regular_mesh:edges";
            mesh_even_flats = 4.0, "even_fill:even_flats, regular_soup:mesh_evened";
            mesh_faces_at = 0.35, "patch_mesh:faces_at";
            mesh_flip = 0.9, "patch_mesh:flip, patch_mesh:mend, regular_mesh:spread_out";
            mesh_flip_2 = 0.001, "patch_mesh:flip, patch_mesh:clear";
            mesh_flip_3 = 1e-05, "patch_mesh:flip";
            mesh_flip_4 = 0.08, "patch_mesh:flip";
            mesh_mend = 0.6, "patch_mesh:mend, regular_mesh:caps_turned";
            mesh_mend_2 = 0.62, "patch_mesh:mend, patch_mesh:run";
            mesh_mend_3 = 1.2, "patch_mesh:mend, regular_soup:mesh_evened";
            mesh_mend_4 = 0.45, "patch_mesh:mend";
            mesh_mend_5 = 1.3, "patch_mesh:mend";
            mesh_mesh_evened = 60.0, "regular_soup:mesh_evened";
            mesh_mesh_face_curved = 25.0, "mesh_curved:mesh_face_curved, vase_mesh:heights_free";
            mesh_run = 1.42, "patch_mesh:run";
            mesh_settle = 0.7, "patch_mesh:settle, patch_mesh:mend, regular_mesh:caps_turned";
            mesh_sow = 0.4, "patch_mesh:sow";
            mesh_spread_out = 5.0, "regular_mesh:spread_out";
            mesh_thin = 0.25, "patch_mesh:thin";
            mesh_thin_2 = 1.45, "patch_mesh:thin";
            mesh_threes_out = 6.0, "regular_mesh:threes_out, regular_mesh:caps_turned";
            mesh_unrolled = 1.0, "regular_mesh:unrolled";
            model_bent_profile = 179.0, "model:bent_profile";
            model_conic = 0.999, "curves:conic";
            model_lies = 1e-06, "fillet:lies";
            model_like = 0.9, "fillet:like";
            solids_check_draft = 89.0, "taper:check_draft";
            solids_fits = 0.999, "sweep:fits";
            solids_helix = 10000.0, "twist:helix";
            solids_one_crossing = 0.8, "span:one_crossing, sweep:meet";
            solids_one_crossing_2 = 0.001, "span:one_crossing";
            solids_ordered = 1.5, "loft_match:ordered, sphere_torus:torus_run";
            solids_path = 0.9, "sweep_path:path";
            solids_path_2 = 2.6, "sweep_path:path";
            solids_toothed = 45.0, "teeth:toothed";
            solids_turns = 1.6, "boxes:turns";
            solids_with_teeth = 3600.0, "teeth:with_teeth, twist:twisted, twist:vase";
            solids_with_teeth_2 = 0.5, "teeth:with_teeth, twist:vase";
            solids_with_teeth_3 = 89.5, "teeth:with_teeth";
            spline_check = 0.5, "spline_face:check";
            step_conic_of = 0.51, "step_swept:conic_of";
            window_move_angle = 0.2, "move_tool:move_angle";
        }
        mesh_step "rad" "Angle of one slice of an approximation." {
            folded_slice = 10.0, "const SLICE";
            folded_slice_2 = 180.0, "const SLICE";
            mesh_step = 1e-06, "mesh_curved:step";
            model_arc_step = 0.13, "const ARC_STEP";
            model_step = 0.08, "const STEP";
        }
        parallel "sine" "Two directions are parallel (cross product, component or determinant of unit vectors). Larger: slightly tilted faces count as parallel. Smaller: computed parallels are seen as crossing." {
            roof = 1e-05, "stroke_roof:smooth (two walls run on into each other)";
            boolean = 1e-06, "boolean_arr:cross_points, boolean_touch:joined, chamfer_edges:across, mesh_any:snipped, +6 more";
            defeature = 0.02, "defeature_move:corner, defeature_words:band";
            defeature_ahead = 0.0001, "defeature_ledge:ahead, defeature_ledge:onward";
            defeature_rings = 0.0001, "defeature:rings";
            fillet = 1e-07, "fillet_ring:side_of, round_arr:arrange, repeats:core_of";
            fillet_over = 0.0035, "OVER in fillet_general";
            model = 1e-09, "bent:check, boolean_arr:arrange, boolean_asm:same_plane, curved:checked, +39 more";
            model_side_of_face = 1e-05, "doc_lean:side_of_face";
            model_square_axes = 0.9999, "model:square_axes";
            round = 1e-10, "fastener:profile, lean:conic, local:plane_cone, round_pair:relation, +3 more";
            round_intern = 1e-08, "round_geo:intern";
            solids = 1e-12, "boolean_any_trim:known, boolean_touch:known_more, chamfer:plan_shaft, clear:upright, +23 more";
            solids_parallel = 1e-09, "const PARALLEL, PARALLEL in bore";
            solids_path = 1e-09, "sweep_path:path, defeature_ledge:band, defeature_ledge:gap_between, sweep:meet";
            solids_path_crossing = 0.009, "sweep_path:path_crossing";
            solids_tooth_walls = 1e-11, "teeth:tooth_walls, turned_conic:quadric";
            solids_turned = 0.001, "curved:turned, addons/sheet/trim:subtract_loops";
            step = 1e-14, "step_swept:is_revolved, turned_conic:plane_cut, addons/sheet/trim:both_lines";
            window = 0.999, "hole_panel:hole_at";
        }
        same_direction "1-cosine" "Two unit directions point the same (or opposite) way: |dot| near 1. Larger: faces of different direction merge. Smaller: rounding splits one direction into two." {
            addons = 0.999999, "addons/vase/mod:stands";
            boolean = 0.9, "boolean_any_trim:follow, boolean_touch:follow_until, boolean_touch:sections, defeature_way:free, +3 more";
            boolean_stacked = 1e-12, "boolean_any:stacked, round:same_surf";
            boolean_stacked_2 = 1e-09, "boolean_any:stacked, addons/vase/mod:of";
            defeature = 0.3, "defeature_way:free";
            defeature_free = 0.997, "defeature_way:free";
            fillet = 1e-08, "fillet_general_lay:shape";
            fillet_kink = 0.00087, "const KINK, KINK in fillet_general_lay";
            fillet_narrow = 0.99996, "const NARROW, NARROW in fillet_general_path";
            fillet_on = 0.0035, "ON in fillet_chain";
            fillet_smooth = std::f64::consts::PI / 1800.0, "const SMOOTH, SMOOTH in fillet, SMOOTH in fillet_clear, SMOOTH in fillet_ring";
            fillet_wide = 0.9962, "const WIDE, WIDE in fillet_general_path";
            local = 0.8, "local_trace:follow";
            model = 0.9999, "moving:arrows";
            model_varies = 1e-09, "VARIES in measure";
            sheet_app = 0.999, "addons/sheet/boxwrap:face_at";
            solids_smooth = 2e-07, "const SMOOTH";
            solids_smooth_2 = 1e-05, "const SMOOTH";
        }
        sharp_edge "sine/cos" "From this angle an edge counts as sharp, convex or leaning rather than smooth." {
            defeature_band = 0.17, "defeature_words:band";
            defeature_band_2 = 0.985, "defeature_words:band";
            defeature_band_3 = 0.995, "defeature_words:band";
            defeature_band_4 = 0.996, "defeature_words:band";
            defeature_edge_convex = 0.02, "defeature:edge_convex";
            defeature_new = 0.0001, "defeature:new";
            defeature_search = 1e-06, "defeature:search";
            mesh_mesh_evened = 0.94, "regular_soup:mesh_evened";
            model_angle_edge = 1e-06, "measure:angle_edge";
            model_flat_of = 1e-09, "picture:flat_of";
            sheet_app_edge_faces = 0.0001, "addons/sheet/unfold:edge_faces";
            sheet_app_near_region = 0.5, "addons/sheet/trim:near_region";
            window_folds = 1e-10, "selection:folds";
            window_folds_2 = 1.0, "selection:folds";
        }
        square "cosine" "Two directions are at right angles (dot product near 0). Larger: tilted counts as square. Smaller: square ones are not recognised." {
            model_square = 0.0001, "const SQUARE, SQUARE in model";
            round = 1e-09, "boolean_touch:known_more, chamfer:plan_polygon, round_pair:relation, round_pair:plane_cyl, +1 more";
            round_edge_seg = 1e-06, "round:edge_seg, addons/sheet/trim:remap_children";
            round_plane_cyl = 0.001, "round_pair:plane_cyl";
            solids_square = 1e-10, "const SQUARE, SQUARE in bore";
        }
        tangent "sine" "Faces or ways are tangent (no clean crossing). Larger: flat crossings are handled as tangent. Smaller: the tracer meets ill-conditioned crossings." {
            boolean_curves = 0.5, "boolean_any:curves, boolean_any_trim:pierces, boolean_many:through";
            boolean_flat = 0.01, "const FLAT";
            defeature_smooth = 0.001, "defeature_ledge:smooth";
            defeature_strip = 0.01, "defeature_ledge:strip";
            lean_corner = 1e-09, "lean:corner";
            lean_corner_2 = 1e-08, "lean:corner";
            lean_smooth = 0.001, "const SMOOTH";
        }
    }
    area "areas" {
        zero "mm2" "An area (of a face, loop, triangle) is nothing. Larger: thin real faces are dropped. Smaller: slivers survive. Sign tests use it too." {
            boolean = 1e-12, "boolean_any:together, boolean_arr:arrange, boolean_asm:merge_coplanar, boolean_touch:bundled, +7 more";
            geom_tol = 1e-07, "TOL in bent, TOL in curved, TOL in validate";
            mesh = 1e-18, "mesh_any:fill_once";
            mesh_mesh_face_curved = 1e-16, "mesh_curved:mesh_face_curved";
            sheet_app = 1e-09, "regular_mesh:bend, round_measure:mesh_cyl_general, spline_face:choose, app:pick_front, +4 more";
            sheet_app_centroid = 1e-300, "addons/sheet/trim:centroid";
            sheet_app_rebuild = 1e-10, "addons/sheet/trim:rebuild, addons/sheet/trim:apply";
            sheet_app_subtract_loops = 1e-14, "addons/sheet/trim:triangulate, addons/sheet/trim:subtract_loops";
            solids = 0.001, "normals:surface_normals";
        }
    }
    guard "floors that keep NaN away" {
        clamp "other" "Floor under an argument of a square root or an arc function." {
            mesh_patch = 1e-06, "vase_mesh:patch";
            solids_crossing = 1.0, "twist:crossing";
        }
        direction "mm|1" "A vector shorter than this has no direction. Larger: short real directions are refused or replaced. Smaller: a noise direction is normalised." {
            boolean = 1e-09, "boolean_any_trim:place, boolean_clip:relation, clear:bends_in_plan, folded_clash_cv:penetrates, +4 more";
            defeature = 0.0001, "defeature_ledge:along";
            mesh = 1e-24, "mesh_curved:mesh_face_curved";
            model = 1e-14, "model:square_axes, model:unit_kept";
            model_ask = 1e-18, "sweeping:ask";
            sheet_app = 1e-300, "measure:unit, addons/sheet/flange:unit, addons/sheet/trim:unit";
            solids = 1e-12, "boxes:turns, drill:square_to, folded_flat:separated, normals:unit, +10 more";
            solids_boxes = 0.001, "loft_match:boxes, sweep_path:path";
            solids_path = 0.1, "sweep_path:path";
            solids_plane_of = 1e-09, "loft:plane_of, sweep:flat_or";
            solids_walls = 1e-10, "loft:walls";
            window = 0.001, "handle:way, handle:along";
        }
        division "other" "Floor under a divisor or length before normalising, so that no NaN appears. It should never decide anything." {
            boolean = 1e-06, "boolean:inside";
            boolean_size_of_turn = 0.25, "boolean_any_trim:size_of_turn";
            defeature = 1e-09, "picture:fitting, defeature_ledge:onward, defeature_ledge:one_step, loft_match:boxes";
            drawing = 0.001, "boolean_touch:follow_until, regions:points";
            fillet = 0.05, "fillet_general_room:ray_to";
            mesh = 1e-300, "boolean:combine_by, boolean_any_trim:locate, boolean_any_trim:meet, boolean_any_trim:fall, +72 more";
            mesh_aspect = 0.75, "even_fill:aspect";
            mesh_bend = 1e-09, "boolean_any_trim:nearest, boolean_any_trim:edge_for, cdt:new, chamfer_edges:through, +25 more";
            mesh_columns_free = 1e-12, "vase_mesh:columns_free, picture:render";
            mesh_even_flats = 1.0, "even_fill:even_flats, deleting:off";
            model = 1e-15, "boolean_any_trim:pierces, pulling:crosses, pulling:over";
            model_chord_for = 1.0, "picture_export:chord_for";
            model_size_of_row = 0.001, "picture_export:size_of_row";
            solids = 4e-09, "teeth:arc_from";
            solids_at = 1e-300, "sweep_path:at, loft_match:find, loft_match:unit2, section_curve:here, +1 more";
            spline = 1e-18, "spline_surface:foot, addons/vase/asked:section";
            window = 1e-12, "boolean_any_trim:place, boolean_any_trim:known, boolean_touch:bundled, lean:corner, +10 more";
        }
    }
    iterate "when an iteration stops" {
        integral "rel|mm3" "Accuracy asked of a numeric integral or a search by halves; values this small are zeroed in it." {
            addons_made = 1e-06, "addons/gears/mod:made, addons/vase/mod:build";
            exchange_changed = 1e-13, "stepin:changed";
            exchange_changed_2 = 1e-14, "stepin:changed";
            model_fillet_coarsest = 0.01, "const FILLET_COARSEST";
            model_hand_tools = 1e-10, "project:hand_tools";
            model_hold_ties = 1e-09, "project:hold_ties";
            model_refusal = 0.005, "fillet:refusal, fillet:largest";
            model_refusal_2 = 0.1, "fillet:refusal, fillet:largest";
            model_turned_step = 1e-13, "model:turned_step, model:tilted_step, pulling:free_step";
            solids_cone_cut = 2e-08, "teeth:cone_cut";
            solids_solid_angle = 1e-14, "sphere_torus:solid_angle";
            solids_torus_run = 1e-13, "sphere_torus:torus_run";
            spline_integrate_to = 1e-13, "spline:integrate_to";
            spline_spline_turn = 1e-15, "spline:spline_turn, spline:spline_cross";
            spline_strips = 1e-12, "spline_face:strips";
            spline_terms = 1e-11, "spline_face:terms";
        }
        param_still "1" "Newton / bisection / golden section stops when the parameter no longer moves. Larger: coarse answers. Smaller: runs to the step limit." {
            surfaces_damp = 1e-6, "mesh_surfaces:settled (the first damping of the least squares, a part of the diagonal)";
            surfaces_nearly = 1e-3, "mesh_surfaces:nearly (the same for a fit on the way)";
            surfaces_still = 1e-9, "mesh_surfaces:settled (the sum of the squares falls by a smaller part than this)";
            vase_blend = 1e-14, "vase_blend:Polar::at";
            boolean = 1e-15, "boolean_touch:foot, boolean_touch:edge_on_edge, boolean_touch:edge_through, defeature_way:foot, +4 more";
            boolean_locate = 1e-14, "boolean_any_trim:locate, fillet_general_room:root";
            boolean_through = 1e-13, "boolean_many:through, regular_mesh:foot";
            solids = 1e-16, "span:roots, span:nearest, spline:gauss, tray_edge:gauss_legendre";
            solids_at = 1e-15, "sweep_path:at, loft_match:find";
            solids_least = 1e-12, "loft_match:least, loft_match:paired";
            solids_nearest = 1e-13, "section_curve:nearest";
            spline = 1e-09, "spline_surface:foot";
        }
        residual "mm" "An iteration is converged (distance left), or a result this far off is rejected. Larger: rough points accepted. Smaller: good points rejected, loops run full." {
            addons_rings = 0.005, "addons/vase/two:rounded (mm a wall with rounded rings may lie from its formula)";
            addons_blend = 0.01, "addons/vase/two:rounded (mm a rounded wall may lie from its formula)";
            roof = 1e-11, "stroke_roof:settled";
            recognise_flatten = 1e-5, "recognise:flatten_walks (a part of what there was)";
            boolean = 1e-09, "boolean_any_trim:pierces, boolean_any_trim:nearest, boolean_any_trim:follow, boolean_many:through, +5 more";
            boolean_edge_through = 1e-12, "boolean_touch:edge_through, boolean_touch:dip, boolean_touch:depth, spline:near, +1 more";
            boolean_edge_through_2 = 1e-08, "boolean_touch:edge_through";
            boolean_fit = 2e-07, "FIT in boolean_any_trim";
            boolean_meet = 1e-10, "boolean_any_trim:meet, boolean_any_trim:fall, defeature_move:meet, fillet_general_room:ray_to";
            boolean_nearest = 1e-06, "boolean_any_trim:nearest, boolean_many:through";
            boolean_pierces = 1e-14, "boolean_any_trim:pierces, boolean_any_trim:meet, fillet_general_path:meet, spline:near";
            // the last step (mm) to the place where the gap between two walls is level
            boolean_saddle = 1e-10, "boolean_saddle:level_place";
            chamfer = 1e-11, "boolean_any_trim:meet, chamfer_edges:along, fillet_general_path:meet";
            chamfer_along = 1e-15, "chamfer_edges:along, defeature_move:meet";
            defeature = 0.001, "defeature_move:meet, fillet_general_room:ray_to";
            defeature_meets = 1e-12, "defeature_way:meets, twist:crossing_curves";
            fillet = 1e-13, "boolean_any_trim:level, boolean_many:through, boolean_touch:edge_through, chamfer_edges:section, +5 more";
            fillet_general_tolerance = 1e-06, "const GENERAL_TOLERANCE, GENERAL_TOLERANCE in addons/vase/mod, GENERAL_TOLERANCE in combining, GENERAL_TOLERANCE in doc_fillet, +5 more";
            fillet_ray_to = 0.5, "fillet_general_room:ray_to";
            local_fit = 3e-08, "const FIT, FIT in local_trace";
            model = 1e-06, "lofting:made_goes";
            solids = 1e-07, "sweep_path:path_crossing, loft:prove, sweep:prove";
            solids_fit = 1e-08, "const FIT";
            solids_fit_2 = 2e-08, "const FIT";
            solids_fitted = 1e-10, "loft:fitted";
            solids_spline_target = 1e-08, "const SPLINE_TARGET, SPLINE_TARGET in screw";
            solver_tol = 1e-10, "const TOL, TOL in newton";
            spline = 1e-07, "chamfer_edges:cut_chain_once, spline_face:follow, spline_face:trace";
        }
    }
    length "distances and sizes" {
        contact "mm" "Two things touch or a gap is zero (clearance, grazing, tangent contact). Larger: close bodies are refused or taken as touching. Smaller: touching ones are taken as apart and the result is broken." {
            fillet_over = 0.0001, "fillet_over:free (the least reach that is looked past an end)";
            boolean = 0.01, "boolean_any:cut_many";
            offset = 1e-07, "outline_offset:offset_lines (a piece at the distance itself stays)";
            offset_touch = 1e-09, "outline_offset:meets (lines and circles so deep in each other only touch)";
            boolean_apart = 0.0001, "const APART, APART in boolean_any";
            boolean_band = 1e-05, "const BAND, BAND in boolean, BAND in boolean_arr, BAND in boolean_clip, +4 more";
            boolean_close = 1e-05, "const CLOSE, CLOSE in boolean_touch";
            boolean_near = 1e-05, "const NEAR, NEAR in boolean_any, NEAR in boolean_any_trim, NEAR in boolean_many, +1 more";
            boolean_side = 0.95, "boolean_touch:side";
            boolean_touch_same = 1e-05, "SAME in boolean_touch";
            boolean_sample = 4e-07, "boolean_arr:interior_point, boolean:classify, round:classify (a place in the middle of a piece, against the edges round it: a strip is at least the precision of zero wide, its middle half of that away from them)";
            zero_fitted = 1e-06, "zero:join_fitted (what the edges that the kernel fits lie off their walls is no gap)";
            zero_told = 5e-08, "zero:join (a rounding error is no gap)";
            fillet = 0.0001, "fillet:left";
            fillet_gap = 0.001, "const GAP, GAP in chamfer_edges, GAP in fillet, GAP in fillet_clear, +3 more";
            folded_clear = 1e-06, "const CLEAR, CLEAR in folded_clash, CLEAR in folded_clear, CLEAR in folded_flat";
            folded_pen = 1e-09, "const PEN, PEN in folded_clash_cv";
            folded_snap = 1e-09, "SNAP in folded";
            geom_tol = 1e-07, "TOL in bent, TOL in bore, TOL in chamfer, TOL in curved, +4 more";
            local_flat = 0.0001, "const FLAT, FLAT in local_trace";
            mesh = 1e-05, "defeature_way:cut_back, vase_mesh:new, vase_mesh:patch";
            model_meets = 1e-06, "const MEETS, MEETS in model";
            round_amb = 5e-05, "const AMB, AMB in round_geo";
            round_clear = 0.0002, "const CLEAR, CLEAR in round_arr";
            round_sag = 1e-05, "const SAG, SAG in round_geo";
            sheet_app = 1e-06, "lean:track, lean:grow, spline_face:ways, move_tool:move_angle, +5 more";
            sheet_app_both_lines = 1e-12, "addons/sheet/trim:both_lines";
            sheet_app_eps = 1e-07, "const EPS, EPS in addons/sheet/unfold";
            sheet_app_zones_of = 1e-08, "addons/sheet/unfold:zones_of";
            sheet_app_zones_of_2 = 0.001, "addons/sheet/unfold:zones_of";
            solids = 1e-09, "arcs:arc_arc_gap, bent:adjacent_clash, folded_clash:clashes, lean:clash, +8 more";
            solids_apart = 1e-07, "sweep:apart";
            solids_margin = 0.05, "const MARGIN, MARGIN in fastener";
            solids_nut_mesh = 0.1, "fastener:nut_mesh, mesh_curved:mesh_face_curved";
            solids_ordered = 1e-06, "loft_match:ordered";
            solids_screw_mesh = 2.0, "fastener:screw_mesh";
            spline = 1e-07, "boolean_touch:bundled, spline_face:trace, twist:moved_in, twist:prove, +1 more";
            spline_far = 0.05, "const FAR, FAR in boolean_any, FAR in boolean_any_trim, FAR in boolean_behind, +11 more";
        }
        lies_on "mm" "A point lies on a line, plane, surface or axis. Larger: near misses count as contact. Smaller: points computed to lie there are reported off it." {
            roof = 1e-06, "stroke_net (a point on a middle line, a stroke within an outline)";
            boolean = 1e-11, "boolean_any_trim:known, lean:track, step_swept:conic_of, turned_conic:quadric";
            boolean_edge_for = 1e-08, "boolean_any_trim:edge_for, folded_build:coplanar";
            boolean_fit = 2e-07, "const FIT, FIT in boolean_any, FIT in boolean_behind, FIT in boolean_proof, +2 more";
            boolean_near = 1e-05, "NEAR in boolean_any_trim, NEAR in boolean_many";
            boolean_snap = 1e-05, "SNAP in boolean, SNAP in round_pair";
            boolean_touch_same = 1e-05, "SAME in boolean_touch";
            chamfer = 0.001, "chamfer_edges:through, defeature_move:edge, fillet_general:follow, mesh_any:along, +1 more";
            defeature = 0.0001, "defeature_ledge:ahead";
            defeature_spot = 1e-06, "SPOT in defeature, SPOT in defeature_way";
            folded = 1e-12, "folded_clash_cv:distance, regular_soup:foot";
            folded_eps = 1e-09, "EPS in tray";
            folded_joint_tol = 1e-07, "JOINT_TOL in folded, JOINT_TOL in folded_tabs";
            folded_snap = 1e-09, "SNAP in folded";
            geom_tol = 1e-07, "TOL in bore, TOL in chamfer, TOL in curved, TOL in feature, +5 more";
            lean_near = 1e-07, "NEAR in lean";
            model = 1e-06, "boolean:inside, boolean_any_trim:pierces, boolean_any_trim:arrive, defeature_words:gone, +19 more";
            model_draw_curves = 1e-10, "doc_curves:draw_curves, addons/sheet/trim:drop_straight";
            model_near = 1e-06, "NEAR in doc_face";
            model_on = 1e-06, "const ON, ON in model";
            model_own_faces = 0.05, "deleting:own_faces";
            model_side_along = 1e-05, "boolean:inside, local:load_face, local:place_piece, round:inside, +8 more";
            model_turn_round = 1e-07, "boolean_any_trim:edge_for, curved:proved, defeature_move:corner, even_fill:even_flats, +6 more";
            model_turn_round_2 = 0.0001, "chamfer_edges:along, model:turn_round, model:threaded, addons/sheet/boxwrap:face_at";
            model_under = 2e-06, "doc_lean:under";
            sheet_app = 1e-09, "defeature:through, defeature_way:hits, even_fill:even_flats, measure_checked:cyl_turn_integral, +12 more";
            sheet_app_fill = 0.02, "addons/sheet/unfold:fill";
            sheet_app_on = 5e-07, "const ON, ON in addons/sheet/trim";
            sheet_app_tol = 1e-07, "const TOL, TOL in addons/sheet/trim";
            solids = 1e-13, "twist:rail";
            solids_curve = 2e-09, "curved:curve";
            solids_path = 1e-07, "sweep_path:path";
            solids_plane_of = 1e-10, "loft:plane_of";
            solids_rail = 1e-09, "sweep:rail, sweep:flat_or";
        }
        margin "mm" "Margin added round a box, sheet or interval before asking \"inside / near\". Larger: more candidates, slower. Smaller: a candidate on the rim is missed." {
            addons_section = 0.001, "addons/vase/asked:section";
            boolean_attempt = 1e-05, "boolean_any:attempt, boolean_many:pass, boolean_proof:prove";
            boolean_band = 1e-05, "BAND in boolean_arr, BAND in boolean_clip, BAND in round_arr, BAND in round_geo, +1 more";
            boolean_close = 1e-05, "CLOSE in boolean_touch";
            boolean_inside = 1e-06, "boolean:inside";
            boolean_level = 1e-09, "boolean_any_trim:level";
            boolean_lines_agree = 0.015, "boolean_any:lines_agree, boolean_proof:through";
            boolean_load = 1e-12, "boolean:load";
            boolean_near = 1e-05, "NEAR in boolean_any_trim";
            boolean_pierces = 0.1, "boolean_any_trim:pierces, boolean_many:through, boolean_touch:edge_through";
            boolean_reach = 0.05, "boolean_any:reach, boolean_any:lines_agree, boolean_proof:through";
            boolean_shallow = 0.0004, "const SHALLOW";
            defeature_along = 1e-09, "defeature_way:along, defeature_words:stays";
            fillet_follow = 0.001, "fillet_general:follow";
            fillet_gap = 0.001, "GAP in chamfer_edges, GAP in fillet_clear, GAP in fillet_general_room";
            fillet_lean = 1e-09, "fillet_general:lean";
            geom_tol = 1e-07, "TOL in bore, TOL in chamfer, TOL in clear, TOL in region, +2 more";
            local_attempt = 1e-05, "local:attempt, local_out:sound_near";
            local_beams = 0.014, "local:beams";
            local_beams_2 = 2.0, "local:beams";
            local_change_by = 0.001, "local:change_by, local_trace:crossing";
            mesh_fill_once = 1e-06, "mesh_any:fill_once";
            model_face_made_by = 1e-09, "doc:face_made_by, doc:tray_flat";
            model_kernel_bore = 1e-06, "model:kernel_bore";
            model_reaches_free_form = 0.2, "combining:reaches_free_form";
            round_combine_known = 0.01, "round:combine_known";
            round_inside = 0.0001, "round:inside, round:inside_by";
            round_inside_2 = 1e-06, "round:inside, round:inside_by";
            round_sag = 1e-05, "SAG in round_geo, SAG in round_pair";
            round_tree_of = 0.001, "round:tree_of";
            sheet_app_subtract_loops = 1e-09, "addons/sheet/trim:subtract_loops";
            solids_loose = 0.1, "const LOOSE";
            spline_drift = 1e-09, "spline_surface:drift";
            spline_drift_2 = 0.001, "spline_surface:drift";
            spline_ways = 0.02, "spline_face:ways";
        }
        same_geometry "mm" "Two radii, offsets, centers or boxes are the same: faces and edges are treated as one geometry. Larger: distinct surfaces are merged. Smaller: equal surfaces stay two, the boolean refuses." {
            boolean_any_same = 1e-06, "const SAME, SAME in boolean_any";
            boolean_snap = 1e-05, "SNAP in boolean_asm, SNAP in round, SNAP in round_pair";
            boolean_touch_same = 1e-05, "const SAME, SAME in boolean_touch";
            defeature_spot = 1e-06, "SPOT in defeature_way";
            drawing = 0.001, "regions:arrange_arcs";
            folded_eps = 1e-09, "EPS in tray";
            geom_tol = 1e-07, "TOL in chamfer, TOL in curved, TOL in revolve, TOL in twist";
            lean_near = 1e-07, "NEAR in lean";
            model = 1e-06, "curved:turned, defeature_words:gone, lean:grow, round:edge_seg, +8 more";
            model_arc_fit = 2e-06, "const ARC_FIT, ARC_FIT in pairs";
            model_axis_of = 0.002, "moving:axis_of";
            model_ellipse_side = 0.0001, "curve_words:ellipse_side";
            model_near = 1e-06, "const NEAR, NEAR in doc_face";
            model_same = 1e-05, "doc_face:same, doc_face:step_words";
            round = 1e-07, "bent:check, curved:goes_on, round_geo:intern";
            sheet_app_sides = 1e-05, "const SIDES, SIDES in addons/sheet/unfold";
            solids = 1e-09, "loft_match:new, fillet_general_lay:end_edge, curved:goes_on, defeature_words:stays, +17 more";
            solids_exact = 1e-12, "sweep:exact, loft:exact";
            solids_round_of = 1e-10, "loft:round_of";
            solids_round_of_2 = 1e-05, "loft:round_of";
            solids_rsnap = 1e-09, "const RSNAP, RSNAP in bore";
            solids_screw_mesh = 1e-12, "defeature_way:foot, fastener:screw_mesh, fastener:nut_mesh, normals:plain, +12 more";
            solids_strips = 0.0001, "loft:strips";
            solids_tol_z = 1e-07, "const TOL_Z, TOL_Z in fastener";
            solids_vase = 1e-13, "twist:vase";
            step = 1e-11, "step_swept:alike";
        }
        same_point "mm" "Two points (or ends) nearer than this are one point. Larger: separate vertices are glued, small features vanish. Smaller: one corner computed twice stays two, loops do not close." {
            roof = 1e-06, "stroke_net, stroke_roof (ends of middle lines, corners that begin or end in one place)";
            boolean = 1e-12, "boolean_any:without_screws, twist:lay_walls";
            boolean_near = 1e-05, "NEAR in boolean_any, NEAR in boolean_any_trim, NEAR in boolean_many";
            boolean_sample = 1e-07, "boolean_arr:arrange, boolean:classify, round:classify (see length.contact.boolean_sample)";
            boolean_snap = 1e-05, "const SNAP, SNAP in boolean, SNAP in boolean_arr, SNAP in boolean_asm, +5 more";
            boolean_touch_same = 1e-05, "SAME in boolean_touch";
            boolean_triple = 0.1, "boolean_many:triple";
            defeature_spot = 1e-06, "const SPOT, SPOT in defeature, SPOT in defeature_move, SPOT in defeature_way";
            fillet = 1e-05, "fillet_general:joint_of";
            folded_build_pool_tol = 1e-08, "const POOL_TOL, POOL_TOL in folded_build";
            folded_flat_pool_tol = 1e-08, "const POOL_TOL, POOL_TOL in folded_flat";
            folded_joint_tol = 1e-07, "const JOINT_TOL, JOINT_TOL in folded";
            folded_snap = 1e-09, "const SNAP, SNAP in folded";
            geom_tol = 1e-07, "const TOL, TOL in bent, TOL in bore, TOL in chamfer, +3 more";
            local = 1e-07, "local_curve:same, teeth:joined, doc:take_step, model:build_with";
            model = 1e-09, "bent:check, boolean_any_trim:pierces, boolean_any_trim:nearest, boolean_many:through, +31 more";
            model_find = 1e-06, "curved:turned, lean:grow, round:merge_through, round_geo:new, +12 more";
            model_same = 1e-07, "const SAME, SAME in cap";
            sheet_app_tol = 1e-07, "TOL in addons/sheet/trim";
            solids = 1e-09, "loft:rim, loft_match:tracks, local_curve:same";
            solids_fitted = 2e-07, "loft:fitted";
            solids_joint = 1e-09, "const JOINT, JOINT in curved";
            solids_joint_2 = 1e-06, "const JOINT";
            solids_ready = 1e-05, "loft:ready";
            solids_rim = 0.0001, "loft:rim";
            solids_square = 1e-12, "sweep_path:square";
        }
        smallest_size "mm" "A size (radius, height, width, thickness) below this is refused or not made. Larger: legal small parts are refused. Smaller: degenerate parts reach the builders." {
            boolean = 0.01, "boolean_touch:between_surfaces, app:pull_tried";
            boolean_edge_for = 1e-08, "boolean_any_trim:edge_for";
            defeature = 1e-15, "defeature_move:slides";
            fillet_gap = 0.001, "GAP in chamfer_edges, GAP in fillet, GAP in fillet_all, GAP in fillet_general, +2 more";
            folded_min_arc = 0.0001, "const MIN_ARC, MIN_ARC in folded";
            folded_min_cut = 1e-06, "const MIN_CUT, MIN_CUT in folded, MIN_CUT in folded_tabs";
            folded_min_thick = 1e-05, "const MIN_THICK, MIN_THICK in folded";
            geom_tol = 1e-07, "TOL in revolve, TOL in taper, TOL in twist, TOL in vase_mesh";
            lean_near = 1e-07, "NEAR in lean";
            mesh = 1e-05, "regular_mesh:edges, vase_mesh:heights_free";
            mesh_columns = 1e-09, "vase_mesh:columns";
            round = 1e-06, "boolean_many:size_of, fillet_general_lay:shape, local_trace:follow, normals:surface_normals, +13 more";
            round_min_bend = 0.001, "const MIN_BEND, MIN_BEND in round_arr";
            sheet_app = 0.001, "defeature:new, defeature_move:new, fastener:new, fastener:screw_mesh, +7 more";
            solids = 1e-09, "bent:check, even_fill:even_flats, lean:leaning, local:surf_of, +13 more";
            solids_at_tip = 1e-06, "chart:at_tip, loft:ready, sweeping:sweep_edges";
            solids_at_tip_2 = 1e-12, "chart:at_tip";
            solids_margin = 0.05, "MARGIN in fastener";
            solids_point_dist = 1e-12, "arcs:point_dist, twist:helix";
            solids_wall = 0.001, "sweep:wall";
            solids_with_teeth = 0.0001, "teeth:with_teeth";
        }
        zero_edge "mm" "An edge, segment or distance shorter than this counts as nothing. Larger: real short edges are dropped. Smaller: slivers with no direction get through." {
            boolean = 1e-06, "boolean_any_trim:new, boolean_any_trim:place, boolean_clip:relation, fillet_general_path:new, +4 more";
            defeature = 0.0001, "defeature:sprout, moving:axis_of";
            defeature_spot = 1e-06, "SPOT in defeature, SPOT in defeature_move";
            defeature_through = 1e-14, "defeature:through";
            folded_eps = 1e-09, "EPS in tray";
            geom_tol = 1e-07, "TOL in bore, TOL in chamfer, TOL in revolve, TOL in taper, +3 more";
            model = 1e-09, "picture:normals";
            model_normals = 1e-06, "picture:normals";
            solids = 1e-09, "boolean_any:without_screws, boolean_any_trim:new, chamfer_edges:across, curved:goes_on, +15 more";
            solids_crossings = 2e-05, "span:crossings";
            solids_meet = 1e-12, "sweep:meet";
            solids_path_breaks = 1e-07, "sweep:path_breaks, sweep_path:path";
            solids_toothed = 1e-07, "teeth:toothed";
            solids_way = 1e-12, "arcs:point_dist, arcs:seg_arc_gap, mesh_any:fill_once, mirror:mirrored, +9 more";
        }
    }
    limit "where work stops or is refused" {
        largest_size "mm" "A coordinate or size beyond this is refused or means \"far\"." {
            boolean_combined = 1000000.0, "boolean_any:combined, boolean_many:pass, boolean_touch:combine_touching";
            boolean_follow_until = 40.0, "boolean_touch:follow_until";
            fillet_ray_to = 4.0, "fillet_general_room:ray_to";
            folded_max_coord = 1000000000.0, "const MAX_COORD";
            local_change_by = 1000000.0, "local:change_by";
            model_check = 2048.0, "picture_export:check";
            model_pull_all_through = 1000000.0, "pulling:pull_all_through";
            model_read_places = 10000000.0, "applying:read_places";
            sheet_app_both_lines = 1000000.0, "addons/sheet/trim:both_lines";
            sheet_app_finite = 1000000000.0, "addons/sheet/trim:finite";
            solids_big = 1000000000.0, "const BIG";
            solids_limit = 1000000000.0, "const LIMIT";
        }
        most "count" "Cap of depth, nodes, triangles or list length; beyond it the work stops or is refused." {
            vase_rings = 200000.0, "vase_rings:fitted (control points of the wall)";
            vase_blend = 90000.0, "vase_blend:fitted (control points of the wall)";
            ridge = 24.0, "ridge:guesses (distances that are tried)";
            recognise_places = 1000.0, "recognise:solid_body, recognise:net_trouble (so many crossings are looked for)";
            offset_gone = 40.0, "offset_body:thickened (faces that may vanish one after the other)";
            boolean_fitted = 300.0, "boolean_any_trim:fitted";
            boolean_follow = 20000.0, "boolean_any_trim:follow, boolean_touch:follow_until";
            // so many places of a pair of walls where the gap does not bend: they lie in each other, the search ends
            boolean_saddle = 200.0, "boolean_saddle:saddles";
            chamfer_volume = 18.0, "chamfer_edges:volume";
            chamfer_walk = 40.0, "chamfer_edges:walk";
            chamfer_walk_2 = 20000.0, "chamfer_edges:walk";
            defeature_any_tips = 16.0, "defeature_ledge:any_tips";
            defeature_close = 4.0, "defeature_ledge:close";
            defeature_fine = 3.0, "defeature_ledge:fine";
            defeature_free = 4000.0, "defeature_way:free";
            defeature_hits = 50.0, "defeature_way:hits";
            fillet_fitted_end = 64.0, "fillet_general_lay:fitted_end";
            fillet_follow = 20000.0, "fillet_general_path:follow";
            folded_max_entries = 200.0, "const MAX_ENTRIES";
            folded_max_nodes = 128.0, "const MAX_NODES";
            local_follow = 20000.0, "local_trace:follow";
            local_steps = 14.0, "local_curve:steps";
            measure_face_terms = 12.0, "measure_checked:face_terms";
            mesh_deep = 6.0, "const DEEP";
            mesh_divide = 6000000.0, "patch_mesh:divide";
            mesh_edges = 200000.0, "regular_mesh:edges";
            mesh_fill = 2000000.0, "even_fill:fill, mesh_any:fill_once, vase_mesh:vase_skin";
            mesh_leaf = 8.0, "const LEAF";
            mesh_least_area = 800.0, "mesh_any:least_area";
            mesh_net = 100000.0, "vase_mesh:net, vase_mesh:vase_skin";
            mesh_net_2 = 20000000.0, "vase_mesh:net";
            mesh_pocket = 24.0, "regular_mesh:pocket";
            mesh_spread_out = 10.0, "regular_mesh:spread_out";
            mesh_value = 64.0, "p21:value";
            model_most = 400.0, "const MOST";
            model_most_atlas = 48000000.0, "const MOST_ATLAS";
            model_most_points = 8192.0, "const MOST_POINTS";
            model_most_side = 4096.0, "const MOST_SIDE";
            round_combine_known = 200.0, "round:combine_known";
            round_interior_sample_full = 64.0, "round_arr:interior_sample_full, round_arr:has_sample";
            sheet_app_near_region = 6000.0, "addons/sheet/trim:near_region";
            solids_cone_cut = 64.0, "teeth:cone_cut";
            solids_crossings = 60000.0, "span:crossings";
            solids_deep = 26.0, "const DEEP";
            solids_fine = 1500.0, "sweep:fine";
            solids_fitted = 3000.0, "loft:fitted";
            solids_followed = 2000.0, "section_curve:followed, teeth:fit, teeth:toothed";
            solids_go = 9.0, "span:go";
            solids_go_2 = 24.0, "span:go";
            solids_go_3 = 60.0, "span:go";
            solids_leaf = 6.0, "const LEAF";
            solids_most = 200.0, "const MOST";
            solids_most_2 = 20000.0, "const MOST";
            solids_paired = 12.0, "loft_match:paired";
            solids_paired_2 = 16.0, "loft_match:paired";
            solids_pairs = 8.0, "loft:pairs";
            solids_plan_line = 14.0, "clear:plan_line";
            solids_stand = 200000.0, "sweep_path:stand";
            solids_torus_run = 20.0, "sphere_torus:torus_run";
            spline_fault = 25.0, "spline:fault";
            spline_feet_soon = 400.0, "spline_surface:feet_soon";
            spline_polyline = 16.0, "spline:polyline";
            spline_terms = 8.0, "spline_face:terms";
            step_colour_below = 8.0, "step_colour:colour_below, step_units:unit_size";
            step_colour_below_2 = 12.0, "step_colour:colour_below";
            step_walk = 64.0, "step_read:walk";
            step_walk_up = 32.0, "step_place:walk_up, step_read:tree_node";
            step_walk_up_2 = 100000.0, "step_place:walk_up, step_read:tree_node";
        }
    }
    march "steps of the marchers and probes" {
        derivative_step "mm" "Finite difference step on a surface patch." {
            mesh_patch = 0.0001, "vase_mesh:patch";
            mesh_patch_2 = 0.001, "vase_mesh:patch";
            mesh_patch_3 = 1.0, "vase_mesh:patch";
            solids_surface_normals = 0.001, "normals:surface_normals";
        }
        nudge "mm" "A small shift off a degenerate place (point moved to test a side, shear to retry a triangulation)." {
            addons_laws = 1e-09, "addons/vase/mod:laws";
            // a share of the height: beside a height where two spirals coincide
            two_spirals = 0.002, "two_spirals:outside";
            boolean_around = 10.0, "boolean_touch:around";
            boolean_depth = 1e-07, "boolean_touch:depth";
            boolean_one_sided = 0.5, "boolean_touch:one_sided";
            boolean_sections = 0.25, "boolean_touch:sections";
            // a share of the first step along a curve: is there a wall at all on that side of the place
            boolean_saddle = 0.01, "boolean_saddle:sections_from";
            boolean_tips = 0.01, "boolean_touch:tips";
            fillet_bulge = 0.0001, "fillet_clear:bulge";
            fillet_off = 1e-05, "const OFF";
            mesh_mesh_face_spline = 1e-07, "mesh_spline:mesh_face_spline, regular_mesh:first, vase_mesh:normal";
            round_aside = 0.0001, "const ASIDE";
            round_robust_triangulate = 1e-07, "round_measure:robust_triangulate";
            round_robust_triangulate_2 = 3.1e-06, "round_measure:robust_triangulate";
            round_robust_triangulate_3 = 0.0001, "round_measure:robust_triangulate";
            round_winding = 1e-09, "round_geo:winding";
            sheet_app_subtract_loops = 0.3, "addons/sheet/trim:subtract_loops";
        }
        reach "mm|factor" "How far a found point may be from the asked one and still be taken (loose match / search radius)." {
            vase_rings = 16.0, "vase_rings:seams_at (steps round about in which a seam is looked for beside its place)";
            roof = 0.01, "stroke_roof (corners that begin and end at one change: how far apart)";
            boolean_curves = 0.05, "boolean_any:curves, boolean_any_trim:level, boolean_any_trim:off, boolean_touch:sections";
            boolean_fall = 40.0, "boolean_any_trim:fall, boolean_any_trim:nearest, boolean_any_trim:follow";
            boolean_follow = 0.02, "boolean_any_trim:follow, boolean_any:curves";
            boolean_meet = 4.0, "boolean_any_trim:meet";
            boolean_sections = 3.0, "boolean_touch:sections";
            boolean_through = 0.001, "boolean_many:through, boolean_any_trim:pierces";
            chamfer_across = 0.02, "chamfer_edges:across";
            chamfer_through = 4.0, "chamfer_edges:through";
            chamfer_walk = 0.01, "chamfer_edges:walk";
            defeature_free = 0.5, "defeature_way:free";
            defeature_meet = 4.0, "defeature_move:meet";
            fillet_follows = 0.001, "fillet_general:follows";
            fillet_follows_2 = 1.5, "fillet_general:follows";
            fillet_level = 0.03, "fillet_general_path:level";
            local_load_face = 1e-06, "local:load_face, local_trace:crossing";
            local_load_face_2 = 0.02, "local:load_face, local_trace:crossing";
            local_load_face_3 = 0.001, "local:load_face";
            mesh_wall = 0.001, "vase_mesh:wall";
            model_round_made_by = 1e-06, "doc:round_made_by";
            model_round_made_by_2 = 0.01, "doc:round_made_by, fillet:find";
            model_round_made_by_3 = 0.02, "doc:round_made_by";
            round_near = 0.01, "const NEAR";
            solids_meet = 1000.0, "sweep:meet";
            solids_surface_normals = 1e-06, "normals:surface_normals";
            solids_surface_normals_2 = 0.1, "normals:surface_normals";
            spline_choose = 0.001, "spline_face:choose";
            spline_trace = 2.0, "spline_face:trace";
            window_edge_id_under = 0.01, "fillet_panel:edge_id_under";
        }
        step "mm|factor" "Step length of a marcher or probe: the start, growth, shrink, smallest step, or a small offset tried." {
            vase_rings_turn = 1e-6, "vase_rings:terms (radians the two have turned from a ring: nearer than that the slope of the section counts)";
            vase_rings_beside = 0.001, "vase_rings:terms (mm of height)";
            vase_rings_window = 9.0, "vase_rings:terms (the fill at a ring is the mean slope over one of so many shares of an equal part)";
            vase_rings_soft = 0.35, "vase_rings:Ringed::new (width of the soft amount at a seam, a part of the steepest slope)";
            vase_blend = 2.5, "vase_blend:fitted (mm round about, to start with)";
            vase_blend_up = 3.0, "vase_blend:fitted (mm of height, to start with)";
            roof_end = 0.001, "stroke_roof (the last section below a ridge, part of the half width)";
            roof_event = 1e-08, "stroke_roof:events (a change of the section is known so near)";
            fillet_over = 0.2, "fillet_over:free (a part of the reach)";
            addons_beside = 0.002, "addons/gears/body:beside";
            addons_made = 0.05, "addons/gears/mod:made";
            addons_made_2 = 0.25, "addons/gears/mod:made";
            addons_others_clear = 0.001, "addons/gears/body:others_clear, addons/gears/mod:core_of, addons/gears/mod:made";
            boolean_at = 1e-06, "boolean_any_trim:at";
            boolean_follow = 1e-07, "boolean_any_trim:follow, boolean_touch:follow_until";
            boolean_follow_2 = 0.05, "boolean_any_trim:follow, boolean_touch:follow_until";
            boolean_hollowed = 0.1, "boolean_both:hollowed, boolean_touch:inner";
            boolean_inner = 0.3, "boolean_touch:inner";
            boolean_nearest = 0.02, "boolean_any_trim:nearest, boolean_any_trim:follow, boolean_touch:follow_until";
            chamfer_beyond = 1e-06, "chamfer_edges:beyond";
            chamfer_joint = 0.1, "chamfer_edges:joint";
            chamfer_skin = 0.2, "chamfer_edges:skin";
            chamfer_through = 0.25, "chamfer_edges:through, chamfer_edges:joint";
            defeature_free = 0.01, "defeature_way:free, defeature_way:followed";
            defeature_free_2 = 1e-06, "defeature_way:free";
            defeature_free_3 = 1.4, "defeature_way:free";
            defeature_meet = 0.02, "defeature_move:meet, defeature_way:free";
            defeature_of_edge = 0.05, "defeature_way:of_edge";
            exchange_drilled = 0.001, "stepin:drilled";
            fillet_ball = 0.01, "fillet_ring:ball";
            fillet_follow = 1.5, "fillet_general_path:follow, fillet_general_lay:on_edge";
            fillet_follow_10 = 1.6, "fillet_general:follow";
            fillet_follow_11 = 2.0, "fillet_general_path:follow";
            fillet_follow_12 = 2000.0, "fillet_general:follow";
            fillet_follow_2 = 0.2, "fillet_general_path:follow, fillet_general_room:skin";
            fillet_follow_3 = 1e-06, "fillet_general_path:follow";
            fillet_follow_4 = 0.002, "fillet_general:follow";
            fillet_follow_5 = 0.1, "fillet_general_path:follow";
            fillet_follow_6 = 0.25, "fillet_general:follow";
            fillet_follow_7 = 0.3, "fillet_general_path:follow";
            fillet_follow_8 = 0.7, "fillet_general_path:follow";
            fillet_follow_9 = 1.2, "fillet_general:follow";
            fillet_lean = 0.05, "fillet_general:lean";
            fillet_ray_to = 0.5, "fillet_general_room:ray_to";
            lean_grow = 0.0001, "lean:grow";
            local_crossing = 0.001, "local_trace:crossing";
            local_crossing_2 = 0.05, "local_trace:crossing";
            local_follow = 0.2, "local_trace:follow";
            local_follow_2 = 0.6, "local_trace:follow";
            local_follow_3 = 1.25, "local_trace:follow";
            local_follow_4 = 1.3, "local_trace:follow";
            local_follow_5 = 3.0, "local_trace:follow";
            mesh_better = 0.3, "patch_mesh:better";
            mesh_cut = 0.5, "patch_mesh:cut";
            mesh_opened = 0.2, "mesh_any:opened";
            mesh_vase_edge = 0.001, "vase_mesh:vase_edge";
            mesh_vase_edge_2 = 0.01, "vase_mesh:vase_edge";
            mesh_vase_edge_3 = 2.0, "vase_mesh:vase_edge";
            mesh_vase_edge_4 = 3.0, "vase_mesh:vase_edge";
            model_hair = 0.001, "const HAIR";
            model_kernel_bore = 2.0, "model:kernel_bore";
            model_kernel_drill = 4.0, "model:kernel_drill";
            model_tilted_step = 0.001, "model:tilted_step, model:kernel_drill, model:kernel_bore, model:cut_through, +2 more";
            model_tilted_step_2 = 0.002, "model:tilted_step, model:cut_through, pulling:free_step";
            sheet_app_edge_faces = 0.001, "addons/sheet/unfold:edge_faces";
            sheet_app_fill = 0.0001, "const FILL";
            sheet_app_near_region = 1e-09, "addons/sheet/trim:near_region";
            solids_crossing = 1e-07, "loft:crossing";
            solids_fit = 0.2, "teeth:fit, twist:crossing_curves";
            solids_near = 0.02, "const NEAR";
            solids_nearest = 0.05, "section_curve:nearest";
            solids_ring_side = 1e-09, "teeth:ring_side";
            solids_toothed = 0.5001, "teeth:toothed";
            solids_wheel_side = 0.001, "teeth:wheel_side, teeth:ring_side";
            solids_wheel_side_2 = 0.002, "teeth:wheel_side";
            solids_wheel_side_3 = 0.01, "teeth:wheel_side";
            spline_beside = 0.01, "spline_surface:beside";
            window_chamfer_on_face = 0.5, "app:chamfer_on_face";
            window_step_mm = 0.02, "const STEP_MM";
            window_step_pixels = 0.05, "const STEP_PIXELS";
        }
    }
    mesh "how fine a mesh is made" {
        chord "mm" "How far (mm, or a part of the size) a mesh may lie from the true surface where the kernel meshes for itself (checks, pictures, default when none is asked)." {
            vase_blend = 0.05, "vase_blend:vase_blended";
            fillet_over = 0.02, "fillet_over:new (a part of the radius)";
            apart = 0.0002, "apart:apart, apart:extent (a part of the size)";
            offset_wall = 0.02, "offset_body:shell_skin (a part of the thickness)";
            addons_others_clear = 0.001, "addons/gears/body:others_clear";
            addons_others_clear_2 = 1.0, "addons/gears/body:others_clear";
            addons_walls = 0.02, "addons/vase/asked:walls";
            boolean_combined = 0.0005, "boolean_any:combined, boolean_many:pass, boolean_touch:combine_touching";
            boolean_combined_2 = 0.0015, "boolean_any:combined, boolean_many:pass, boolean_touch:combine_touching";
            boolean_combined_3 = 0.002, "boolean_any:combined, boolean_touch:combine_touching";
            boolean_stacked = 0.05, "boolean_any:stacked, boolean_any:reach, boolean_any:combined, boolean_any:joined, +4 more";
            boolean_stacked_2 = 0.02, "boolean_any:stacked, boolean_any:combined, boolean_behind:proved_whole_unless, boolean_many:pass, +2 more";
            chamfer_prove = 0.05, "chamfer_edges:prove";
            chamfer_prove_2 = 0.0001, "chamfer_edges:prove";
            chamfer_prove_3 = 0.001, "chamfer_edges:prove";
            chamfer_prove_4 = 0.002, "chamfer_edges:prove";
            chamfer_prove_5 = 0.004, "chamfer_edges:prove";
            chamfer_prove_6 = 0.005, "chamfer_edges:prove";
            chamfer_prove_7 = 0.02, "chamfer_edges:prove";
            defeature_crossing = 1e-06, "defeature:crossing";
            defeature_proved = 0.0002, "defeature:proved, defeature_move:proved";
            defeature_proved_2 = 0.002, "defeature:proved, defeature_move:proved";
            defeature_proved_3 = 0.004, "defeature:proved, defeature_move:proved";
            defeature_proved_4 = 0.05, "defeature:proved, defeature_move:proved";
            drawing_left_of = 0.01, "regions:left_of";
            drawing_line_under = 0.05, "app_regions:line_under, app_regions:run_paint, app_regions:regions_paint";
            exchange_polygon = 0.05, "stepin:polygon";
            fillet_lay_all = 0.05, "fillet:lay_all, fillet:proven, fillet:proven_near, fillet_general_lay:prove";
            fillet_lay_all_2 = 0.0001, "fillet:lay_all, fillet_general_lay:prove";
            fillet_lay_all_3 = 0.0005, "fillet:lay_all, fillet_general_lay:prove";
            fillet_lay_all_4 = 0.005, "fillet:lay_all, fillet_general_lay:prove";
            fillet_lay_all_5 = 0.02, "fillet:lay_all";
            fillet_prove = 0.001, "fillet_general_lay:prove";
            fillet_proven = 0.004, "fillet:proven, fillet:proven_near, fillet_general_lay:prove";
            folded_bend_err = 0.004, "const BEND_ERR";
            local_change_by = 0.0004, "local:change_by";
            local_change_by_2 = 0.0005, "local:change_by";
            local_change_by_3 = 0.002, "local:change_by";
            local_change_by_4 = 0.05, "local:change_by";
            local_new = 0.001, "local_curve:new";
            mesh_mesh_regular = 0.01, "regular_mesh:mesh_regular, regular_mesh:mesh_regular_but";
            mesh_sample_edge = 0.05, "mesh:sample_edge, mesh:circle_segments, mesh_any:mesh_checked_rel, mesh_any:mesh_and_measures, +2 more";
            model_chord = 0.05, "const CHORD";
            model_chord_for = 0.4, "picture_export:chord_for";
            model_drilled_any = 0.02, "combining:drilled_any, deleting:nearest";
            model_fine = 0.0001, "doc:fine, picture_export:chord_for";
            model_new = 0.0004, "project:new";
            model_new_2 = 0.005, "project:new";
            model_next_body = 0.01, "model:next_body, model:raw_noted, model:tilted_step, model:cut_through, +1 more";
            model_openings = 0.1, "wall_open:openings";
            model_reaches_free_form = 0.05, "combining:reaches_free_form, combining:meet, model:drill_along_z";
            round_combine_known = 0.004, "round:combine_known";
            round_combine_known_2 = 0.05, "round:combine_known";
            sheet_app_round = 0.0002, "const ROUND";
            solids_chord = 0.01, "const CHORD";
            solids_helix_steps = 0.05, "screw:helix_steps, screw:rim_cuts, sweep:prove, teeth:mesh_with_screws";
            solids_plan_line = 0.5, "clear:plan_line";
            solids_prove = 0.002, "curved:proved, loft:prove, sweep:prove, twist:prove";
            solids_prove_2 = 0.0005, "curved:proved, loft:prove, twist:prove";
            solids_sag = 0.0001, "const SAG";
        }
        heuristic "factor" "Factor of a meshing or fitting rule (part of the chord, of the edge, shape quality)." {
            boolean_attempt = 4.0, "boolean_any:attempt, boolean_any:prove, boolean_many:pass, boolean_proof:prove, +1 more";
            boolean_attempt_2 = 0.5, "boolean_any:attempt, boolean_touch:attempt";
            boolean_lines_agree = 3.0, "boolean_any:lines_agree, boolean_any:attempt, boolean_proof:through";
            boolean_lines_agree_2 = 1.5, "boolean_any:lines_agree, boolean_proof:through";
            boolean_lines_agree_3 = 6.0, "boolean_any:lines_agree, boolean_proof:through";
            boolean_through = 8.0, "boolean_proof:through";
            defeature_crossing = 2.0, "defeature:crossing";
            defeature_crossing_2 = 6.0, "defeature:crossing";
            defeature_narrow = 0.05, "defeature_hint:narrow";
            exchange_finish = 2.0, "stepin:finish";
            exchange_regular = 0.95, "stl:regular";
            exchange_soup_regular = 0.7, "stl:soup_regular";
            exchange_soup_regular_2 = 0.8, "stl:soup_regular";
            fillet_free = 3.0, "fillet_general_room:free, fillet_general_room:free_near";
            fillet_free_near = 2.0, "fillet_general_room:free_near, fillet_clear:rooms_free, fillet_clear:rooms_free_near, fillet_ring:round";
            local_attempt = 4.0, "local:attempt, local_out:sound_near, local_out:lines_agree";
            local_attempt_2 = 2.0, "local:attempt";
            local_lines_agree = 3.0, "local_out:lines_agree";
            local_lines_agree_2 = 8.0, "local_out:lines_agree";
            mesh_columns_joined = 0.4, "vase_mesh:columns_joined, vase_mesh:heights, vase_mesh:wall, vase_mesh:patch";
            mesh_drawn_together = 1.8, "regular_mesh:drawn_together";
            mesh_edges = 1e-06, "regular_mesh:edges";
            mesh_edges_2 = 0.94, "regular_mesh:edges";
            mesh_edges_3 = 1.3, "regular_mesh:edges, regular_mesh:tidy";
            mesh_end = 1.6, "vase_mesh:end";
            mesh_field = 0.04, "regular_mesh:field";
            mesh_fill_flat = 0.3, "mesh_any:fill_flat, vase_mesh:columns, vase_mesh:end";
            mesh_fill_flat_2 = 0.02, "mesh_any:fill_flat, vase_mesh:first_diagonal";
            mesh_fill_flat_3 = 0.1, "mesh_any:fill_flat, regular_mesh:field";
            mesh_heights = 0.25, "vase_mesh:heights, regular_mesh:field";
            mesh_heights_2 = 0.48, "vase_mesh:heights";
            mesh_heights_3 = 0.57, "vase_mesh:heights";
            mesh_heights_4 = 0.67, "vase_mesh:heights";
            mesh_heights_5 = 0.78, "vase_mesh:heights";
            mesh_heights_6 = 1.05, "vase_mesh:heights";
            mesh_heights_7 = 1.25, "vase_mesh:heights";
            mesh_heights_free = 0.9, "vase_mesh:heights_free, vase_mesh:heights, vase_mesh:vase_skin, vase_mesh:net";
            mesh_line = 0.7, "regular_mesh:line, regular_mesh:of, vase_mesh:columns";
            mesh_line_2 = 0.88, "regular_mesh:line, regular_mesh:of";
            mesh_long = 1.75, "const LONG";
            mesh_mesh_face_spline = 2.0, "mesh_spline:mesh_face_spline";
            mesh_mesh_rel = 0.0015, "const MESH_REL";
            mesh_narrow = 2.5, "regular_mesh:narrow, regular_soup:mesh_evened";
            mesh_narrow_2 = 6.0, "regular_mesh:narrow";
            mesh_net = 0.8, "vase_mesh:net, regular_mesh:tiny, regular_soup:mesh_evened, vase_mesh:heights_free, +1 more";
            mesh_net_2 = 0.95, "vase_mesh:net, vase_mesh:vase_skin";
            mesh_net_3 = 0.97, "vase_mesh:net, vase_mesh:vase_skin";
            mesh_of = 0.05, "regular_mesh:of, regular_mesh:regular_once, regular_soup:mesh_evened";
            mesh_of_2 = 1.0, "regular_mesh:of";
            mesh_regular_once = 0.35, "regular_mesh:regular_once, regular_soup:mesh_evened, vase_mesh:patch";
            mesh_regular_once_2 = 0.002, "regular_mesh:regular_once";
            mesh_regular_once_3 = 1.5, "regular_mesh:regular_once";
            mesh_regular_once_4 = 100.0, "regular_mesh:regular_once";
            mesh_regular_once_5 = 200.0, "regular_mesh:regular_once";
            mesh_shaped = 0.5, "regular_mesh:shaped";
            mesh_shaped_2 = 0.72, "regular_mesh:shaped";
            mesh_shaped_3 = 1.2, "regular_mesh:shaped";
            mesh_shaped_4 = 5.0, "regular_mesh:shaped";
            mesh_unrolled = 0.001, "regular_mesh:unrolled";
            mesh_wall = 0.6, "vase_mesh:wall, vase_mesh:net, vase_mesh:vase_skin";
            // the side of the triangles of the coarse nets, in chords
            addons_sketched = 12.0, "addons/vase/two:sketched";
            model_new = 0.0004, "doc:new";
            model_new_2 = 0.005, "doc:new";
            solids_alone = 0.02, "loft_match:alone";
            solids_alone_2 = 0.12, "loft_match:alone";
            solids_cost = 0.3, "loft_match:cost, sweep:wall";
            solids_cost_2 = 0.05, "loft_match:cost";
            solids_cost_3 = 1000.0, "loft_match:cost";
            solids_followed = 0.8, "section_curve:followed";
            solids_matched = 0.0001, "loft_match:matched";
            solids_rim_cuts = 4.0, "screw:rim_cuts, teeth:mesh_with_screws";
            solids_screw_mesh = 0.25, "fastener:screw_mesh, fastener:nut_mesh, sweep:prove";
            solids_screw_mesh_2 = 1.5, "fastener:screw_mesh, fastener:nut_mesh";
            solids_wall = 0.5, "sweep:wall";
            solids_wall_2 = 1.0, "sweep:wall";
            step_winds = 0.01, "step_many:winds";
        }
        segments "count" "Fewest / most straight pieces for a curve." {
            fillet_pieces = 0.5, "fillet_ring:pieces";
            mesh_circle_segments = 8.0, "mesh:circle_segments, mesh_curved:two_halves, regular_mesh:edges, vase_mesh:heights";
            mesh_columns = 64.0, "vase_mesh:columns";
            mesh_field = 0.7, "regular_mesh:field";
            mesh_heavy = 200000.0, "const HEAVY";
            mesh_mesh_face_spline = 1.0, "mesh_spline:mesh_face_spline";
            mesh_mesh_face_spline_2 = 100000.0, "mesh_spline:mesh_face_spline";
            mesh_new = 4.0, "regular_mesh:new, regular_mesh:edges";
            mesh_of = 3.0, "regular_mesh:of, regular_mesh:regular_once";
            mesh_sample_edge = 1e-09, "mesh:sample_edge";
            round_poly = 4.0, "round_geo:poly";
            sheet_app_bend_prisms = 1.0, "addons/sheet/trim:bend_prisms";
            solids_columns = 2.0, "fastener:columns";
            solids_columns_2 = 24.0, "fastener:columns";
            solids_columns_3 = 1200.0, "fastener:columns";
            solids_columns_4 = 3000.0, "fastener:columns";
            solids_columns_5 = 6000000.0, "fastener:columns";
            solids_panels = 8.0, "screw:panels";
        }
    }
    output "rounding of what is written out" {
        rounding "factor|mm" "Rounding of a number for a text, a key or a file; changes no geometry by itself (keys do affect matching)." {
            addons_build_line = 1000000.0, "addons/gears/mod:build_line";
            addons_inner_lean = 0.01, "addons/vase/asked:inner_lean";
            addons_measure_lean = 1e-06, "addons/vase/mod:measure_lean";
            addons_moved = 1000000000.0, "addons/profiles/section:moved";
            addons_span = 0.05, "addons/vase/asked:span";
            addons_tidy = 1000.0, "addons/vase/mod:tidy, addons/gears/mod:tidy";
            boolean_bundled = 10000.0, "boolean_touch:bundled";
            drawing_clean = 1000000000.0, "drawing:clean";
            drawing_draw_target = 1e-15, "drawing:draw_target";
            exchange_measures = 0.001, "stepin:measures";
            model_angle_lines = 1e-06, "measure:angle_lines, measure:angle_edge";
            model_clean = 1000000000.0, "moving:clean";
            model_closed_words = 1000000.0, "doc_lean:closed_words, pulling:pull_all_through, model:face_round, parts:shape_mark";
            model_edge_line = 1000.0, "face_info:edge_line, fillet:chamfer_refusal, measure:distance_answer, measure:measure_paint, +4 more";
            model_handles = 100000.0, "wall_open:handles";
            model_mm = 0.0005, "face_info:mm, face_info:surface_words, fillet:text, measure:distance_answer, +1 more";
            solids_vase = 1000.0, "twist:vase";
            step_zero = 1e-05, "step:step_text (the uncertainty a STEP file states: the precision of zero of the model)";
            step_load = 1e-07, "step_read:load, step_many:write_step";
            window_clean = 1000000.0, "move_tool:clean";
            window_form_click = 1000.0, "forms:form_click, hole_panel:hole_preview";
            window_hole_at = 0.01, "hole_panel:hole_at";
            window_plain = 1000000000.0, "hole_panel:plain";
            window_spot = 100000.0, "selection:spot";
        }
    }
    param "parameters of curves" {
        difference_step "1|mm" "Step of a finite difference or of a probe along a curve. Too large: wrong slope. Too small: rounding noise." {
            vase_blend = 1e-6, "vase_blend:Polar::at";
            vase_blend_bend = 0.05, "vase_blend:vase_blended (a part of a step round about)";
            boolean_dip = 1e-09, "boolean_touch:dip, boolean_touch:through";
            // a share of the size of the walls: 0.007 mm on a vase; the bend of the gap between two walls is taken over it
            boolean_saddle = 0.0001, "boolean_saddle:level_place";
            chamfer_curl = 0.001, "chamfer_edges:curl, chamfer_edges:stop";
            chamfer_curl_2 = 0.002, "chamfer_edges:curl";
            chamfer_stop = 0.01, "chamfer_edges:stop";
            defeature_forks = 0.02, "defeature:forks (how far beside a corner the crossing of two touching faces is looked for, of the size of the gap)";
            defeature_slope = 0.0001, "defeature_way:slope";
            fillet_curl = 0.002, "fillet_general_path:curl";
            fillet_curl_2 = 2.0, "fillet_general_path:curl";
            fillet_stop = 0.001, "fillet_general:stop, fillet_general_path:curl";
            fillet_stop_2 = 0.01, "fillet_general:stop";
            measure_closed_part = 1e-05, "measure_closed:closed_part";
            mesh_screw = 0.0001, "regular_mesh:screw";
            model_normal_at = 1e-05, "measure:normal_at";
            model_screw_normal = 0.005, "repeats:screw_normal";
            solids_cuts = 1e-09, "section_curve:cuts";
            solids_followed = 0.0001, "section_curve:followed";
            solids_meet = 1e-06, "sweep:meet";
            spline_normal = 1e-06, "spline_surface:normal";
            spline_normal_2 = 0.0001, "spline_surface:normal";
            spline_normal_3 = 0.01, "spline_surface:normal";
        }
        inside "1" "A parameter or barycentric weight is distinct from another / inside the range with this room. Larger: close cuts merge. Smaller: duplicates stay." {
            boolean_arc_over_chord = 0.0001, "boolean_any_trim:arc_over_chord";
            boolean_edge_on_edge = 0.02, "boolean_touch:edge_on_edge";
            boolean_edge_on_edge_2 = 1e-07, "boolean_touch:edge_on_edge";
            boolean_pieces_of = 1e-06, "boolean_many:pieces_of";
            boolean_pieces_of_2 = 0.001, "boolean_many:pieces_of";
            boolean_same_side = 0.3, "boolean_any:same_side";
            // a wall ends before a point that lies this share of a probe beside it
            boolean_saddle = 0.001, "boolean_saddle:past";
            boolean_within = 1e-09, "boolean_touch:within";
            chamfer_piece = 1e-06, "chamfer_edges:piece";
            drawing_arrange_arcs = 1e-12, "regions:arrange_arcs";
            mesh_edges = 1.01, "regular_mesh:edges";
            mesh_of = 0.9, "regular_mesh:of";
            mesh_of_2 = 0.03, "regular_mesh:of";
            mesh_places = 1e-06, "regular_mesh:places, mesh_any:mesh_face_any, mesh_curved:mesh_face_curved";
            mesh_same_place = 0.001, "mesh_spline:same_place, regular_mesh:first";
            mesh_sow = 1e-05, "patch_mesh:sow";
            mesh_sow_2 = 0.0001, "patch_mesh:sow";
            mesh_sow_3 = 1.0, "patch_mesh:sow";
            model_places = 1e-12, "repeats:places";
            model_places_2 = 1.0, "repeats:places";
            model_render = 1e-09, "picture:render";
            round_mesh_cyl_general = 1e-06, "round_measure:mesh_cyl_general, round_geo:span_of";
            solids_crossings = 0.1, "span:crossings";
            solids_crossings_2 = 1.1, "span:crossings";
            solids_exact = 0.002, "loft:exact";
            solids_meets = 1e-12, "span:meets";
            solids_path = 0.2, "sweep_path:path";
            solids_press = 1e-06, "chart:press, fastener:column";
            solids_torus_loop = 0.02, "sphere_torus:torus_loop";
            spline_feet = 0.001, "spline_surface:feet, spline_surface:feet_soon";
            spline_feet_2 = 0.15, "spline_surface:feet, spline_surface:feet_soon";
        }
        range_end "1" "A parameter or angle lies on the end of its range [t0,t1]. Larger: cuts near an end are taken as the end. Smaller: an end computed with rounding falls outside." {
            boolean = 1e-12, "arcs:seg_arc_hits, boolean_any_trim:look_up, boolean_many:pieces_of, boolean_many:outside, +7 more";
            fillet = 0.0001, "fillet_general_path:arc_over_chord";
            folded = 2e-09, "folded_build:node";
            mesh = 0.001, "vase_mesh:columns";
            sheet_app = 1e-06, "boolean:inside, defeature:build, defeature_words:gone, round:inside, +6 more";
            solids = 1e-09, "loft:walls, loft_match:piece, loft_match:cut, sweep:sides_of, +19 more";
            solids_exact = 1e-12, "loft:exact, loft_match:here_by, sweep_path:new";
            solids_fitted = 1e-07, "loft:fitted";
            solids_strips = 1e-06, "loft:strips, loft:fitted, sweep:over";
            solids_strips_2 = 0.001, "loft:strips";
            spline = 1e-10, "spline:steps";
        }
    }
    relative "numbers relative to the sizes" {
        conic_coefficient "1" "A coefficient of the plane-cone conic is zero: chooses circle / ellipse / parabola / hyperbola / lines." {
            lean = 1e-07, "lean:conic, local:plane_cone";
            lean_conic = 1e-11, "lean:conic, local:plane_cone";
            local = 1e-09, "lean:conic, local:plane_cone";
            local_plane_cone = 1e-06, "local:plane_cone";
        }
        degenerate "1" "A determinant, pivot or sine relative to the sizes is zero: the system has no clean solution. Larger: skewed but solvable cases are given up. Smaller: noise is solved." {
            boolean = 1e-14, "boolean_any:segs_near, boolean_touch:edge_on_edge, cdt:incircle, spline_surface:foot, +2 more";
            boolean_edge_on_edge = 0.0001, "boolean_touch:edge_on_edge, newton:go";
            boolean_fall = 1e-07, "boolean_any_trim:fall, boolean_touch:edge_on_edge";
            boolean_level = 1e-10, "boolean_any_trim:level, spline_face:check";
            // the smaller bend of the gap to the larger one: below, two walls touch along a line and not in a place
            boolean_saddle = 0.0001, "boolean_saddle:level_place, boolean_saddle:level_ways";
            boolean_through = 0.1, "boolean_touch:through";
            chamfer = 1e-09, "chamfer_edges:volume, fillet_general_path:solve3, spline_face:check, newton:line, +3 more";
            fillet = 1e-20, "fillet_general_path:bend";
            surfaces_pivot = 1e-13, "mesh_surfaces:solved_even";
            mesh = 0.001, "regular_mesh:pocket, newton:go";
            stl_digits = 3e-7, "underlay:mesh_form (an STL file writes 7 digits)";
            // recognise.rs: a part of the largest coordinate of a mesh
            recognise_weld = 5e-7, "recognise:net_noise (corners nearer than half of this are one point, a triangle lower than this has no height; an STL file writes 7 digits)";
            recognise_settled = 1e-11, "recognise:solid_body (so far a corner may be left off its planes; else the planes are fitted again)";
            recognise_touch = 1e-10, "recognise:net_crossings (triangles nearer than this meet)";
            recognise_told = 0.01, "recognise:told_once (crossing places nearer to each other are told as one)";
            recognise_rank = 1e-7, "recognise:way_onto (planes at a smaller angle, squared, are one plane)";
            recognise_fold = 1e-7, "recognise:net_crossings (neighbours at a smaller angle lie on each other)";
            net_plane = 1e-12, "net:section (a corner lies in the plane)";
            mesh_orient = 4.5e-16, "cdt:orient";
            round = 1e-12, "drill:plan_ellipse_contains, fillet_general_fit:interpolate, fillet_general_lay:shape, folded_clash_cv:seg_seg, +4 more";
            solids = 1e-300, "twist:crossing_curves";
            solids_new = 1e-09, "loft:new";
            solver_dead = 1e-11, "const DEAD, DEAD in newton";
            spline = 1e-06, "span:crossings, spline_surface:beside";
            spline_foot = 1e-24, "spline_surface:foot";
            spline_near = 1e-08, "spline:near";
        }
        factor_on_tolerance "factor" "A multiple (or part) of another tolerance. It must keep its ratio to that tolerance." {
            recognise_give = 0.003, "recognise:flatten_walks (how much a corner may rather stay off its plane than go far; made up for by the next round)";
            recognise_go = 8.0, "recognise:solid_body (a corner goes at most so many times as far as the corners lie off their planes)";
            recognise_guess = 4.0, "recognise:claim_flat (the plane of the first triangle of a region is asked so much more loosely)";
            apart_leap = 10000.0, "apart:walked (a walk is carried on by so many of its last steps at most)";
            fillet_over_off = 0.06, "fillet_over:touches (so far, in reaches, the touching line may lie beside a next facet)";
            fillet_over_hair = 0.08, "fillet_over:free, fillet_over:touches (a part of the reach of the round)";
            fillet_over_wall = 0.5, "fillet_over:free (material straight ahead for so many reaches is a wall)";
            fillet_over_margin = 0.25, "fillet_over:bars (how far the bars stand out of the body, in reaches)";
            boolean_assembled = 2.0, "boolean_touch:assembled, boolean_touch:joined, boolean_touch:stacked_apart, boolean:load, +8 more";
            boolean_curves = 4.0, "boolean_any:curves, boolean_touch:sections, boolean_any_trim:locate, boolean_arr:interior_point, +4 more";
            offset_ends = 4.0, "outline_offset:offset_lines, outline_offset:chained (ends of pieces so near are one)";
            offset_mitre = 4.0, "outline_offset:laid (a sharp outer corner reaches so many times the distance at most, else it is round)";
            boolean_edge_near = 3.0, "boolean_touch:edge_near, boolean_touch:follow_until, boolean_touch:around";
            boolean_edge_near_2 = 1e-12, "boolean_touch:edge_near";
            boolean_edge_on_edge = 1.5, "boolean_touch:edge_on_edge, boolean_touch:edge_through, boolean_touch:lying, boolean_touch:one_sided";
            boolean_fitted = 5000.0, "boolean_any_trim:fitted";
            boolean_follow = 1.000001, "boolean_any_trim:follow, boolean_touch:follow_until";
            boolean_meet = 0.5, "boolean_any_trim:meet";
            boolean_pieces_of = 10.0, "boolean_many:pieces_of, boolean_any:cut, boolean_many:beside_a_face, boolean_many:short_cut";
            boolean_prove = 1.1, "boolean_any:prove, boolean_proof:prove";
            chamfer_across = 0.001, "chamfer_edges:across, chamfer_edges:cut_chain_once";
            chamfer_along = 1e-09, "chamfer_edges:along";
            chamfer_along_2 = 1.0, "chamfer_edges:along";
            chamfer_along_3 = 4.0, "chamfer_edges:along";
            chamfer_cut_chain_once = 10.0, "chamfer_edges:cut_chain_once, chamfer_edges:lay";
            chamfer_lay = 1e-07, "chamfer_edges:lay, chamfer_edges:prove";
            chamfer_lay_2 = 20.0, "chamfer_edges:lay, chamfer_edges:prove";
            chamfer_prove = 0.002, "chamfer_edges:prove";
            chamfer_prove_2 = 1.01, "chamfer_edges:prove";
            chamfer_ruled = 5000.0, "chamfer_edges:ruled";
            chamfer_shape = 0.1, "chamfer_edges:shape";
            defeature_arrive = 3.0, "defeature_ledge:arrive, defeature:joins";
            defeature_band = 1.5, "defeature_words:band, defeature_move:corner";
            defeature_free = 2.0, "defeature_way:free";
            defeature_hits = 1e-09, "defeature:hits, defeature_move:outlines";
            defeature_hits_2 = 10.0, "defeature:hits, defeature:search";
            defeature_one = 3.0, "const ONE";
            defeature_sort = 6.0, "defeature_ledge:sort";
            defeature_too_far = 0.5, "defeature_ledge:too_far, defeature_way:hits";
            drawing_arrange_arcs = 1000.0, "regions:arrange_arcs, regions:new";
            drawing_face_pieces = 10.0, "doc_regions:face_pieces, regions:arrange_arcs";
            exchange_new = 2.0, "stepin:new";
            fillet_area = 0.99, "fillet_general_room:area, fillet_general_room:area_over";
            fillet_canal = 5000.0, "fillet_general_fit:canal";
            fillet_fold = 0.01, "const FOLD";
            fillet_free = 1e-06, "fillet_general_room:free, fillet_general_room:free_near";
            fillet_free_on_plane_near = 1.01, "fillet_clear:free_on_plane_near, fillet_general_lay:prove, fillet_general_room:free_near";
            fillet_lay = 1e-07, "fillet_general_lay:lay, fillet_general_lay:prove";
            fillet_lay_2 = 20.0, "fillet_general_lay:lay, fillet_general_lay:prove";
            fillet_lay_3 = 10.0, "fillet_general_lay:lay";
            fillet_lay_of = 1e-09, "fillet:lay_of, fillet_general_lay:shape, fillet_general_room:ray_to";
            fillet_lay_of_2 = 1e-12, "fillet:lay_of";
            fillet_prove = 0.002, "fillet_general_lay:prove";
            fillet_round_chain_once = 0.001, "fillet_general:round_chain_once";
            fillet_shape = 1e-10, "fillet_general_lay:shape";
            folded_clashes = 1.0000001, "folded_clash:clashes";
            local_load_face = 4.0, "local:load_face";
            mesh_divide = 1.0001, "patch_mesh:divide, regular_mesh:regular_once";
            mesh_edges = 0.05, "regular_mesh:edges";
            mesh_fill = 0.75, "even_fill:fill";
            mesh_fill_2 = 0.35, "even_fill:fill";
            mesh_fill_3 = 0.7, "even_fill:fill";
            mesh_insert_inside = 0.5, "cdt:insert_inside";
            mesh_new = 1.001, "regular_mesh:new";
            model_drilled_any = 2.0, "combining:drilled_any";
            model_negative_body = 0.999, "doc:negative_body";
            round_dist = 100.0, "round_geo:dist";
            round_mesh_cyl_general = 1e-09, "round_measure:mesh_cyl_general, round:combine_known";
            round_roots_near = 0.2, "round_pair:roots_near";
            round_same_surf = 2.0, "round:same_surf, round_arr:interior_sample_full, round_arr:has_sample, round_geo:locate";
            solids_along = 1e-12, "boxes:along";
            solids_checked = 10.0, "curved:checked, span:go";
            solids_fitted = 0.5, "loft:fitted";
            solids_margin_factor = 4.0, "const MARGIN_FACTOR";
            solids_meets = 2.0, "span:meets";
            solids_rail = 0.9, "twist:rail";
            solids_torus_run = 1e-09, "sphere_torus:torus_run, boxes:along, loft_match:ordered";
            solids_wall = 4.0, "sweep:wall";
            solids_whole = 1e-10, "sphere_torus:whole";
            solver_solve = 10.0, "newton:solve, newton:run, newton:go";
            solver_solve_2 = 1.0, "newton:solve";
            solver_solve_3 = 1000.0, "newton:solve";
            spline_trace = 2.0, "spline_face:trace, spline_face:choose";
            spline_ways = 0.01, "spline_face:ways";
            spline_ways_2 = 3.0, "spline_face:ways";
        }
        grazing_ray "1" "A ray grazes a curved face (discriminant near 0): another ray direction is taken." {
            round = 1e-09, "round:inside, round:inside_by, round_pair:relation";
        }
        result_check "rel" "A result (volume, area, length, uniformity) agrees with what was expected within this. Larger: wrong bodies pass. Smaller: sound bodies are refused." {
            recognise_area = 1e-9, "recognise:flat_triangles (the triangles of a face fill its outline)";
            fillet_over = 1.02, "fillet_over:roll_over (how much more than the bars may go)";
            addons_fill = 0.01, "addons/profiles/bar:fill";
            addons_fill_2 = 0.05, "addons/profiles/bar:fill";
            addons_made = 1e-09, "addons/gears/mod:made";
            addons_made_2 = 0.02, "addons/gears/mod:made";
            addons_outline = 1e-12, "addons/vase/mod:outline";
            boolean_combine_by = 1e-12, "boolean:combine_by";
            boolean_edge_for = 0.001, "boolean_any_trim:edge_for";
            boolean_follow = 0.2, "boolean_any_trim:follow, boolean_touch:follow_until, boolean_any:joined";
            boolean_follow_until = 0.1, "boolean_touch:follow_until";
            boolean_lines_agree = 0.01, "boolean_any:lines_agree, boolean_proof:through, boolean_touch:edge_near";
            boolean_prove = 1e-09, "boolean:combine_by, boolean_any:prove, boolean_touch:within, boolean_touch:bundled, +1 more";
            boolean_prove_2 = 1e-06, "boolean_touch:one_face, boolean_any:joined, boolean_any:prove, boolean_behind:proved_whole_unless, +3 more";
            boolean_prove_3 = 0.03, "boolean_any:prove, boolean_proof:prove";
            boolean_stacked = 1e-08, "boolean_any:stacked";
            chamfer_piece = 0.001, "chamfer_edges:piece";
            chamfer_prove = 1e-06, "chamfer_edges:prove";
            chamfer_prove_2 = 1e-05, "chamfer_edges:prove";
            chamfer_prove_3 = 0.01, "chamfer_edges:prove";
            chamfer_prove_4 = 0.02, "chamfer_edges:prove";
            chamfer_surface = 1e-09, "chamfer_edges:surface, chamfer_edges:volume, chamfer_edges:lay";
            chamfer_volume = 1e-12, "chamfer_edges:volume, chamfer_edges:prove";
            chamfer_walk = 1.01, "chamfer_edges:walk";
            defeature_band = 0.001, "defeature_words:band";
            defeature_gone = 0.6, "defeature_words:gone";
            defeature_gone_2 = 4.5, "defeature_words:gone";
            defeature_heavier = 1.3, "defeature_guard:runs_away (a cut that makes the body so many times as heavy, and longer too, is refused)";
            defeature_longer = 1.5, "defeature_guard:runs_away (a cut that makes a side of its box so many times as long, and heavier too, is refused)";
            defeature_proved = 1e-06, "defeature:proved, defeature_move:closed";
            defeature_proved_2 = 2.0, "defeature:proved, defeature_move:closed";
            exchange_combined_near = 1e-09, "stepin:combined_near, stepin:combined_well, stepin:sound";
            exchange_combined_well = 1e-06, "stepin:combined_well, stepin:measures, stepin:sound";
            fillet_cut_off = 0.2, "fillet_general_path:cut_off";
            fillet_cut_off_2 = 3.0, "fillet_general_path:cut_off";
            fillet_follows = 0.98, "fillet_general:follows";
            fillet_follows_2 = 1.02, "fillet_general:follows";
            fillet_prove = 1e-06, "fillet_general_lay:prove";
            fillet_prove_2 = 1e-05, "fillet_general_lay:prove";
            fillet_prove_3 = 0.02, "fillet_general_lay:prove";
            fillet_proven = 0.01, "fillet:proven, fillet:proven_near, fillet_general_lay:prove";
            fillet_proven_2 = 1e-09, "fillet:proven, fillet_general_room:volume";
            fillet_proven_3 = 1e-07, "fillet:proven, fillet:proven_near";
            fillet_proven_near = 1e-12, "fillet:proven_near, fillet_general_lay:prove";
            fillet_volume = 1e-08, "fillet_general_room:volume";
            folded_build = 1e-08, "folded_build:build";
            folded_triangles_of = 1e-09, "folded_clear:triangles_of, tray:tray";
            lean_corner = 1e-09, "lean:corner";
            lean_grow = 1e-06, "lean:grow";
            local_sound = 0.01, "local_out:sound";
            local_sound_near = 1e-09, "local_out:sound_near";
            local_sound_near_2 = 1e-06, "local_out:sound_near";
            measure_closed_part = 1e-15, "measure_closed:closed_part, measure_checked:cyl_turn_integral";
            measure_face_terms = 1e-12, "measure_checked:face_terms";
            measure_sharp = 1e-09, "measure_checked:sharp";
            mesh_better = 1.01, "patch_mesh:better";
            mesh_draw_to = 1.05, "patch_mesh:draw_to";
            mesh_fill = 0.001, "even_fill:fill, regular_soup:foot";
            mesh_flip = 1.02, "patch_mesh:flip";
            mesh_mesh_noted = 0.0001, "mesh_any:mesh_noted, regular_mesh:mesh_regular";
            mesh_mesh_noted_2 = 0.1, "mesh_any:mesh_noted, regular_mesh:mesh_regular";
            mesh_mesh_noted_3 = 0.75, "mesh_any:mesh_noted";
            mesh_mesh_regular = 0.05, "regular_mesh:mesh_regular, regular_soup:foot";
            mesh_mesh_regular_2 = 0.00075, "regular_mesh:mesh_regular";
            mesh_mesh_regular_3 = 0.00095, "regular_mesh:mesh_regular";
            mesh_mesh_volume = 0.002, "const MESH_VOLUME";
            mesh_new = 1e-13, "vase_mesh:new";
            mesh_of = 1e-06, "regular_mesh:of";
            mesh_of_2 = 0.02, "regular_mesh:of";
            mesh_unrolled = 1.001, "regular_mesh:unrolled";
            mesh_vase_mesh_cut = 2.0, "vase_mesh:vase_mesh_cut";
            model_kind = 1e-12, "curves:kind";
            model_mouths_rounded = 1.0, "repeats:mouths_rounded, fillet:find";
            model_proved = 1e-06, "combining:proved, fillet:find";
            model_proved_2 = 1e-07, "combining:proved";
            model_tilted_step = 1e-09, "model:tilted_step, repeats:mouths_rounded, applying:apply_tools, combining:same_size, +4 more";
            round_h_dphi = 1e-07, "round_measure:h_dphi";
            round_h_dphi_2 = 1.0, "round_measure:h_dphi";
            round_robust_triangulate = 1e-09, "round_measure:robust_triangulate";
            solids_bore_direct = 1e-09, "bore:bore_direct, loft:ready, curved:goes_on, curved:proved, +2 more";
            solids_bore_direct_2 = 1e-10, "bore:bore_direct, twist:prove";
            solids_bore_direct_3 = 1.0, "bore:bore_direct";
            solids_curve = 1e-12, "curved:curve";
            solids_exact = 1.001, "sweep:exact";
            solids_fits = 0.001, "sweep:fits, loft:ready";
            solids_holds = 0.0001, "section_curve:holds";
            solids_plain = 1e-14, "span:plain";
            solids_prove = 1.1, "twist:prove";
            solids_prove_2 = 1.5, "sweep:prove";
            solids_ready = 0.02, "loft:ready";
            solids_surface = 0.2, "loft:surface";
            solids_tip_near = 1e-06, "chart:tip_near, normals:surface_normals, sphere_torus:torus_integrals";
            solids_torus_integrals = 2.0, "sphere_torus:torus_integrals";
            solids_vase = 1e-13, "twist:vase";
            spline_foot = 1e-14, "spline_surface:foot";
            spline_settled = 0.5, "spline_face:settled";
            step_conic_kept = 1e-12, "step_swept:conic_kept, step_conic:conic_of_piece";
            window_own_one = 1e-09, "through:own_one";
        }
    }
    samples "how many places are looked at" {
        along "count" "Places sampled along a curve, face or list. More: finds smaller features, slower." {
            surfaces_fit = 500.0, "mesh_surfaces:some (corners a surface is fitted to at most, evenly out of all)";
            surfaces_few_fit = 100.0, "mesh_surfaces:few (the same for a fit on the way)";
            surfaces_many = 100.0, "mesh_surfaces:at_noise (from so many corners their mean distance is asked more strictly)";
            surfaces_rows = 4.0, "mesh_surfaces:shows (rows of corners round an axis; three lie on some circle always)";
            surfaces_spare = 2.0, "mesh_surfaces:shows (corners more than the surface has numbers)";
            surfaces_round = 3.0, "mesh_surfaces:shows (corners for every number of a ball or a torus: with few, any small smooth piece is one)";
            surfaces_at_once = 16.0, "mesh_surfaces:find_surfaces (seeds that are asked at the same time, at most)";
            surfaces_seed = 8.0, "mesh_surfaces:one_from (triangles of the smallest seed)";
            surfaces_seed_more = 3.0, "mesh_surfaces:one_from (the next one has so many times more)";
            surfaces_grid = 10.0, "mesh_surfaces:measure_grid (so many different numbers along an axis can prove a grid)";
            surfaces_flat = 8.0, "mesh_surfaces:flat_noise (corners of a flat patch that says something of the noise)";
            surfaces_flats = 400.0, "mesh_surfaces:flat_noise (triangles from which flat patches are looked for, the largest)";
            surfaces_few = 3.0, "mesh_surfaces:flats (so few flat patches that bend into each other show no free wall)";
            vase_rings_round = 1440.0, "vase_rings:zeros (angles at which the seams are looked for)";
            vase_rings_rows = 300.0, "vase_rings:Ringed::new (heights between which the seams are followed)";
            vase_blend_side = 16.0, "vase_blend:Polar::new";
            vase_blend_filter = 30.0, "vase_blend:periodic (terms of the filter, each a quarter of the one before)";
            vase_blend_rows = 200.0, "vase_blend:vase_blended (heights at which the sharpest seam is looked for)";
            vase_blend_round = 720.0, "vase_blend:vase_blended";
            rings = 2000.0, "two_spirals:two_spirals_rings (heights)";
            roof = 40.0, "stroke_roof (sections that are compared for a change)";
            roof_path = 6.0, "stroke_roof, stroke_net (places on the way of a corner, of a stroke)";
            ridge = 16.0, "ridge:corner (steps in which a corner is followed)";
            fillet_over = 12.0, "fillet_over:touches";
            boolean_curves = 8.0, "boolean_any:curves, boolean_arr:interior_point, boolean_touch:edge_on_edge, boolean_touch:edge_through";
            boolean_dip = 120.0, "boolean_touch:dip";
            boolean_edge_for = 2.0, "boolean_any_trim:edge_for";
            boolean_edge_for_2 = 256.0, "boolean_any_trim:edge_for";
            boolean_edge_through = 200.0, "boolean_touch:edge_through";
            boolean_level = 24.0, "boolean_any_trim:level";
            boolean_new = 9.0, "boolean_any_trim:new";
            boolean_new_2 = 60.0, "boolean_any_trim:new";
            boolean_outside = 16.0, "boolean_many:outside, boolean_touch:one_sided";
            boolean_way = 32.0, "boolean_any:way, boolean_any_trim:samples_of, boolean_many:way";
            boolean_within = 300.0, "boolean_touch:within";
            chamfer_most = 400.0, "const MOST";
            chamfer_shape = 16.0, "chamfer_edges:shape";
            chamfer_skin = 24.0, "chamfer_edges:skin";
            chamfer_straight = 8.0, "chamfer_edges:straight";
            chamfer_strides = 8.0, "const STRIDES";
            defeature_between = 9.0, "defeature_way:between";
            defeature_forks = 72.0, "defeature:forks (directions round a corner)";
            defeature_length = 24.0, "defeature_way:length";
            defeature_steps = 24.0, "const STEPS";
            drawing_draw_walk = 32.0, "drawing:draw_walk";
            drawing_inner_point = 16.0, "regions:inner_point";
            fillet_along = 5.0, "const ALONG";
            fillet_crosses_face = 32.0, "fillet:crosses_face, fillet_general:joint_of, fillet_general:follows, fillet_general_lay:on_edge, +1 more";
            fillet_end_free = 24.0, "fillet_general_lay:end_free, fillet_general_room:skin";
            fillet_fitted_end = 5.0, "fillet_general_lay:fitted_end";
            fillet_most = 400.0, "const MOST";
            fillet_n = 4.0, "const N";
            fillet_n_2 = 8.0, "const N";
            fillet_n_3 = 12.0, "const N";
            fillet_new = 9.0, "fillet_general_path:new";
            fillet_on_edge = 64.0, "fillet_general_lay:on_edge";
            fillet_outer_edge = 12.0, "fillet_general:outer_edge";
            fillet_parts = 5.0, "const PARTS";
            fillet_shape = 16.0, "fillet_general_lay:shape";
            folded_max_slices = 600.0, "const MAX_SLICES";
            folded_plan_poly = 32.0, "tray_edge:plan_poly";
            lean_clash = 128.0, "lean:clash";
            lean_section_sum = 12.0, "lean:section_sum";
            lean_steps = 256.0, "const STEPS";
            lean_track = 8.0, "lean:track";
            lean_track_2 = 16.0, "lean:track";
            local_n_2 = 180.0, "const N";
            local_right_way_round = 6.0, "local_out:right_way_round";
            mesh_about = 5.0, "regular_mesh:about";
            mesh_bends = 9.0, "mesh_spline:bends";
            mesh_better = 8.0, "patch_mesh:better";
            mesh_heights = 32.0, "vase_mesh:heights";
            mesh_locate = 200.0, "cdt:locate, regular_mesh:middles_off";
            mesh_mesh_evened = 400.0, "regular_soup:mesh_evened";
            mesh_mesh_face_curved = 25.0, "mesh_curved:mesh_face_curved, regular_mesh:about";
            mesh_middles_off = 0.1, "regular_mesh:middles_off";
            mesh_middles_off_2 = 0.9, "regular_mesh:middles_off";
            mesh_sample_edge = 64.0, "mesh:sample_edge";
            mesh_sow = 4000000.0, "patch_mesh:sow";
            model_angle_paint = 0.1, "measure:angle_paint";
            model_around = 0.05, "fillet:around";
            model_pieces = 256.0, "const PIECES";
            model_screw_normal = 200.0, "repeats:screw_normal";
            model_surface_words = 64.0, "face_info:surface_words";
            round_combine_known = 400.0, "round:combine_known, round_arr:interior_sample_over, round_arr:has_sample";
            round_dist = 8.0, "round_geo:dist";
            round_interior_sample_full = 24.0, "round_arr:interior_sample_full, round_arr:has_sample";
            round_interior_sample_full_2 = 32.0, "round_arr:interior_sample_full, round_arr:has_sample";
            round_load = 7.0, "round:load";
            round_mesh_cyl_general = 12.0, "round_measure:mesh_cyl_general";
            round_mesh_cyl_general_2 = 40.0, "round_measure:mesh_cyl_general";
            round_mesh_cyl_general_3 = 80.0, "round_measure:mesh_cyl_general";
            round_roots_near = 64.0, "round_pair:roots_near";
            round_roots_near_2 = 48.0, "round_pair:roots_near";
            sheet_app_near_region = 24.0, "addons/sheet/trim:near_region";
            sheet_app_plan = 12.0, "addons/sheet/flange:plan";
            solids_fine = 0.17, "sweep:fine";
            solids_fine_2 = 0.83, "sweep:fine";
            solids_fits = 16.0, "sweep:fits, twist:rail";
            solids_fitted = 6.0, "loft:fitted, section_curve:followed, teeth:points";
            solids_fitted_2 = 0.25, "loft:fitted";
            solids_fitted_3 = 0.75, "loft:fitted";
            solids_followed = 12.0, "section_curve:followed";
            solids_new = 8.0, "loft_match:new, sweep:fits, sweep:wide, sweep:wall, +2 more";
            solids_path = 32.0, "sweep_path:path, loft:walls";
            solids_pieces = 400.0, "const PIECES";
            solids_ready = 96.0, "loft:ready";
            solids_ring_side = 200.0, "teeth:ring_side";
            two_spirals_rows = 96.0, "two_spirals:two_spirals_lean";
            two_spirals_side = 12.0, "two_spirals:two_spirals_lean";
            two_spirals_section = 24.0, "two_spirals:Section";
            solids_rotation_error = 64.0, "screw:rotation_error, twist:straight, twist:rail, twist:wall_lean";
            solids_samples = 24.0, "const SAMPLES";
            solids_steps = 24.0, "const STEPS";
            solids_wall = 0.21, "sweep:wall";
            solids_wall_2 = 0.29, "sweep:wall";
            solids_wall_3 = 0.71, "sweep:wall";
            solids_wall_4 = 0.77, "sweep:wall";
            spline_check = 24.0, "spline_face:check";
            spline_check_2 = 64.0, "spline_face:check";
            spline_dense = 32.0, "spline:dense, spline_face:ways";
            spline_feet = 12.0, "spline_surface:feet";
            spline_feet_2 = 400.0, "spline_surface:feet";
            spline_seed = 40.0, "spline_surface:seed, spline_surface:feet, spline_surface:feet_soon";
            spline_terms = 7.0, "spline_face:terms";
            step_check_read = 8.0, "step_check:check_read, step_check:check_face, step_swept:conic_of";
            step_n = 12.0, "const N";
            step_spline_conic = 16.0, "step_conic:spline_conic";
            window_hole_preview = 32.0, "hole_panel:hole_preview";
            window_sketch_lines = 48.0, "app:sketch_lines, through:outlines_through";
        }
        grid "count" "Size of a search or ray grid, or a cell." {
            offset_wall = 4000.0, "offset_body:shell_skin (places at which the wall is measured)";
            boolean_across = 32.0, "const ACROSS";
            boolean_cell = 2e-05, "const CELL";
            boolean_most = 320.0, "const MOST";
            exchange_new = 512.0, "stepin:new";
            folded_cell = 1e-06, "const CELL";
            mesh_field = 24.0, "regular_mesh:field";
            mesh_lattice = 1000000.0, "even_fill:lattice";
            mesh_looks = 256.0, "const LOOKS";
            mesh_of = 10.0, "regular_mesh:of";
            mesh_places = 4000000.0, "regular_mesh:places";
            sheet_app_id = 1000000.0, "addons/sheet/trim:id";
            solids_least = 8.0, "loft_match:least, loft_match:boxes, names:relative";
            solids_most = 12000000.0, "const MOST";
            solids_new = 12.0, "validate:new";
            solids_path_crossing = 256.0, "sweep_path:path_crossing";
            solids_relative = 400.0, "names:relative";
        }
    }
    square "squared lengths" {
        zero "mm2" "A squared length that is zero (the segment is a point). Larger: short segments are treated as points. Smaller: division by almost nothing." {
            folded = 1e-30, "folded_clash_cv:seg_seg, spline_surface:foot, model:face_round";
            model = 1e-18, "applying:read_places, measure:meet";
            sheet_app = 1e-12, "step:perpendicular, project:apply_line, addons/sheet/trim:drop_straight, addons/sheet/trim:convex_parts, +3 more";
            sheet_app_clean = 1e-07, "addons/sheet/trim:clean";
            sheet_app_seg_seg = 1e-300, "addons/sheet/trim:seg_seg";
            solids = 1e-24, "sweep_path:carried";
            spline = 1e-20, "spline_surface:drift";
            step = 1e-24, "step_many:band_seam";
            window = 1e-06, "move_tool:move_drag";
        }
    }
    steps "how many steps at most" {
        bisection "count" "Most bisection, golden-section or walking steps." {
            roof = 60.0, "stroke_roof:events";
            boolean_edge_through = 70.0, "boolean_touch:edge_through";
            boolean_edge_through_2 = 100.0, "boolean_touch:edge_through";
            boolean_pierces = 60.0, "boolean_any_trim:pierces, boolean_many:through, boolean_touch:edge_on_edge";
            boolean_pierces_2 = 80.0, "boolean_any_trim:pierces, boolean_touch:edge_on_edge";
            boolean_through = 40.0, "boolean_many:through";
            defeature_hits = 80.0, "defeature_way:hits";
            fillet_root = 100.0, "fillet_general_room:root";
            lean_clash = 60.0, "lean:clash";
            lean_end_of = 80.0, "lean:end_of";
            local_param = 70.0, "local_curve:param";
            model_screw_normal = 80.0, "repeats:screw_normal";
            round_roots_near = 80.0, "round_pair:roots_near";
            round_roots_near_2 = 100.0, "round_pair:roots_near";
            sheet_app_both_lines = 100.0, "addons/sheet/trim:both_lines";
            sheet_app_near_region = 64.0, "addons/sheet/trim:near_region";
            sheet_app_plan = 80.0, "addons/sheet/flange:plan";
            solids_back = 60.0, "loft:back, sweep:over, sweep_path:path_crossing, twist:crossing_curves, +1 more";
            solids_fine = 14.0, "sweep:fine";
            solids_largest_shift = 30.0, "teeth:largest_shift, twist:wall_lean";
            solids_plan_ellipse_dist = 80.0, "drill:plan_ellipse_dist, loft_match:least";
            solids_ring_side = 40.0, "teeth:ring_side";
            solids_roots = 200.0, "span:roots";
            spline_joints = 45.0, "spline_face:joints";
            spline_nearest = 80.0, "spline:nearest";
        }
        newton "count" "Most Newton (or secant, fixed point) steps." {
            surfaces_fit = 40.0, "mesh_surfaces:settled (steps of the least squares)";
            surfaces_nearly = 12.0, "mesh_surfaces:nearly (the same for a fit on the way)";
            surfaces_damp = 8.0, "mesh_surfaces:settled (tries with more damping in one step)";
            vase_blend = 60.0, "vase_blend:Polar::at";
            roof = 30.0, "stroke_roof:settled";
            recognise_axes = 12.0, "recognise:own_axes (sweeps over a matrix of 3 x 3; five are enough)";
            boolean_fall = 40.0, "boolean_any_trim:fall, boolean_touch:edge_on_edge";
            boolean_locate = 20.0, "boolean_any_trim:locate, boolean_touch:within";
            boolean_meet = 30.0, "boolean_any_trim:meet, boolean_touch:foot";
            boolean_nearest = 12.0, "boolean_any_trim:nearest, boolean_any_trim:off, boolean_many:through";
            boolean_saddle = 20.0, "boolean_saddle:level_place";
            boolean_off_end = 50.0, "boolean_touch:off_end";
            chamfer_along = 60.0, "chamfer_edges:along";
            chamfer_section = 30.0, "chamfer_edges:section, chamfer_edges:stop";
            defeature_foot = 30.0, "defeature_way:foot, defeature_way:settle, defeature_way:cut_back";
            defeature_meet = 40.0, "defeature_move:meet";
            fillet_beside = 12.0, "fillet_general_path:beside";
            fillet_meet = 40.0, "fillet_general_path:meet, fillet_general_room:ray_to";
            fillet_stop = 30.0, "fillet_general:stop, fillet_general_lay:on_edge";
            folded_gauss_legendre = 100.0, "tray_edge:gauss_legendre";
            mesh_fill = 80.0, "even_fill:fill";
            mesh_foot = 30.0, "regular_mesh:foot";
            model_walk = 30.0, "repeats:walk";
            round_dist = 60.0, "round_geo:dist";
            solids_at = 20.0, "sweep_path:at";
            solids_crossings = 40.0, "span:crossings, sweep:meet";
            solids_find = 30.0, "loft_match:find, twist:vase";
            solids_fit = 24.0, "teeth:fit";
            solids_nearest = 60.0, "span:nearest, twist:wall_lean";
            solids_root_of = 200.0, "teeth:root_of";
            solver_steps = 40.0, "const STEPS";
            spline_foot = 40.0, "spline_surface:foot";
            spline_gauss = 50.0, "spline:gauss";
            spline_near = 30.0, "spline:near";
        }
        retries "count" "Most rounds, passes or retries of a repair or search." {
            surfaces_rounds = 4.0, "mesh_surfaces:find_surfaces (rounds over the net)";
            surfaces_borders = 10.0, "mesh_surfaces:borders (rounds in which triangles change over)";
            surfaces_trim = 8.0, "mesh_surfaces:of_most (rounds of leaving out what lies far off)";
            surfaces_strict = 4.0, "mesh_surfaces:strict (rounds of taking what lies on the surface and fitting it)";
            surfaces_grow = 14.0, "mesh_surfaces:grown (rounds of growing and fitting)";
            recognise_caps = 12.0, "recognise:turn_caps (triangles without a height that lie beside each other)";
            recognise_settle = 80.0, "recognise:flatten_walks (steps of the conjugate gradients; stopping early keeps points near where they were)";
            recognise_take_back = 5.0, "recognise:solid_body (rounds in which regions of a finely curved wall are taken again more strictly)";
            recognise_flatten = 6.0, "recognise:flatten_walks (rounds; two are enough)";
            fillet_over = 150.0, "fillet_over:free (steps past an end)";
            boolean_depth = 3.0, "boolean_touch:depth";
            boolean_drop_straight = 10000.0, "boolean_asm:drop_straight";
            boolean_edge_on_edge = 23.0, "boolean_touch:edge_on_edge";
            boolean_nearest = 6.0, "boolean_any_trim:nearest";
            boolean_one_sided = 4.0, "boolean_touch:one_sided";
            boolean_saddle = 12.0, "boolean_saddle:step_off";
            boolean_through = 60.0, "boolean_touch:through";
            chamfer_beyond = 4000.0, "chamfer_edges:beyond";
            chamfer_volume = 48.0, "chamfer_edges:volume";
            defeature_any_tips = 12.0, "defeature_ledge:any_tips";
            defeature_budget = 1500.0, "defeature:close (so many steps of the search for the new edges)";
            defeature_guard = 8.0, "defeature_guard:way (so many deleted faces are looked at, the largest ones)";
            defeature_most = 40.0, "const MOST";
            defeature_places = 3.0, "defeature_guard:way (places looked at on each of them)";
            defeature_new = 1000.0, "defeature:new";
            defeature_of_edge = 40.0, "defeature_way:of_edge";
            fillet_volume = 48.0, "fillet_general_room:volume";
            local_right_way_round = 200.0, "local_out:right_way_round";
            mesh_clear = 3.0, "patch_mesh:clear, patch_mesh:run";
            mesh_clear_2 = 6.0, "patch_mesh:clear, patch_mesh:mend";
            mesh_divide = 24.0, "patch_mesh:divide";
            mesh_foot = 10000.0, "regular_soup:foot";
            mesh_legalize = 1000000.0, "cdt:legalize";
            mesh_mesh_evened = 40.0, "regular_soup:mesh_evened";
            mesh_run = 4.0, "patch_mesh:run, regular_mesh:caps_turned, regular_mesh:part_doubles";
            mesh_run_2 = 7.0, "patch_mesh:run";
            mesh_snipped = 12.0, "mesh_any:snipped, patch_mesh:better, vase_mesh:net, vase_mesh:vase_skin";
            mesh_tidy = 8.0, "regular_mesh:tidy";
            model_hold_ties = 4.0, "project:hold_ties, repeats:carry";
            round_merge_through = 10000.0, "round:merge_through";
            sheet_app_triangulate = 3.0, "addons/sheet/trim:triangulate, addons/sheet/trim:trim";
            sheet_app_triangulate_2 = 100000.0, "addons/sheet/trim:triangulate";
            solids_mesh_with_screws = 4.0, "teeth:mesh_with_screws";
            solids_nearest = 6.0, "section_curve:nearest";
            solver_parts = 10.0, "const PARTS";
            solver_run = 8.0, "chain:run";
            spline_choose = 6.0, "spline_face:choose";
            spline_feet_soon = 12.0, "spline_surface:feet_soon";
            spline_settled = 24.0, "spline_face:settled";
        }
    }
    surfaces "reading exact surfaces out of a mesh (mesh_surfaces.rs)" {
        noise "factor" "How the noise of the corners of a mesh is measured, and the tolerance that follows from it. Larger: near misses count as a surface. Smaller: true surfaces are not found." {
            digits = 1e-7, "measure_grid (a part of the largest coordinate: the last digits of an STL file)";
            floor = 1.5e-6, "measured (a part of the largest coordinate: no tolerance is finer than this)";
            grid_over_digits = 25.0, "measure_grid (a grid finer than so many times the digits cannot be told from them)";
            grid_of_size = 0.001, "measure_grid (a grid coarser than this part of the size is how the model was drawn, not how it was rounded)";
            grid_off = 0.2, "measure_grid (so far, in steps, a number may lie off the grid)";
            grid_digits = 6.0, "measure_grid (or in digits)";
            inch = 25.4, "measure_grid (mm)";
            grid_reach = 0.9, "measured (a corner rounded to a grid lies at most sqrt(3)/2 = 0.866 steps off)";
            flat_share = 0.75, "measured (the noise of so large a part of the flat patches is covered)";
            flat_room = 1.15, "measured (room over the noise of the flat patches)";
            flat_same = 0.1, "flat_noise (a flat patch grows by no more than this part with a larger tolerance)";
            flat_ladder = 3.0, "measured (from one tolerance that is tried to the next)";
            flat_shows = 0.2, "measured (a larger tolerance counts when this part of the surface more is flat with it)";
            flat_most = 3.0, "measured (with a grid: the noise of flat patches counts up to so many times that of the grid)";
            of_size = 0.002, "measured (no tolerance is larger than this part of the size)";
            spread = 3.0, "Noise: the tolerance is so many times the mean distance";
        }
        accept "factor" "When a patch counts as an exact surface. Looser: free walls fall into piles of small tori. Stricter: true small rounds stay free." {
            mean_many = 1.6, "at_noise (the mean distance of many corners, in mean noises)";
            mean_few = 2.0, "at_noise (of few corners)";
            cliff = 8.0, "holds (with a tolerance so many times larger a true surface hardly grows)";
            cliff_keeps = 0.6, "holds (this part of the larger patch must be there with the measured tolerance)";
            size_known = 0.05, "known (a radius must be known within this part of itself at the measured noise)";
            angle_known = 0.25, "known (and the half angle of a cone within this part of itself)";
            largest = 10.0, "known (no radius is larger than so many times the model)";
            cone_flat = 1.55, "known (a cone wider open than this, rad, is a plane)";
            richer = 1.25, "one_from (a kind with more numbers is taken when its patch is so many times larger)";
            nearer = 2.0, "one_from (of two surfaces through the same corners the one that bulges so many times less over the triangles is meant)";
            simple = 1.5, "simplest, join_equal (the simpler surface may lie so many times farther off)";
            shared = 0.25, "even (neighbours may lie off the same way by this part of the tolerance)";
            island = 0.3, "islands (a patch that runs smoothly into a free wall along more than this part of its border, is a piece of that wall)";
            hole = 0.1, "islands (a free piece smaller than this part of the patch is a hole in it and no wall)";
            one_flat = 0.55, "mostly_flat (no curved patch has one flat patch as more than this part of it)";
            bent = 4.0, "shows (a curved patch leaves its best plane by so many tolerances)";
        }
        facet "factor" "Whether a triangle lies on a surface as a facet of it." {
            bend = 40.0, "SurfaceAsk (deg: neighbours that bend by more are different faces)";
            tilt = 0.6, "lies (its direction differs from the surface by this part of how much the surface turns under it)";
            tilt_more = 0.03, "lies (and by so much more)";
            turn = 1.35, "lies (a facet under which the surface turns by more than this chord is no facet)";
            bulge = 4.0, "lies (the surface may bulge over a facet so many times as far as over the others)";
            weak = 2.0, "Mesh::new (the direction of a triangle is known to so many noises by its height)";
        }
        seed "factor" "Where the search begins." {
            flat_more = 5.0, "ring (a flat patch so many times larger than that of the seed belongs to something else)";
            guess = 2.0, "grown (while a patch grows, the tolerance is so many times larger)";
            more = 0.08, "grown (a patch that grew by less than this part does not grow)";
            hopeless = 8.0, "of_most (half of the corners farther off than so many tolerances: it is another surface)";
            most = 0.6, "of_most (so large a part of the corners of a seed must lie on one surface)";
        }
        flat "factor" "Which flat patches that no curved surface took are flat faces, and which are facets of a free wall." {
            smooth_border = 0.1, "flats (this part of its border may bend smoothly into other flat patches)";
            border = 0.7, "borders (a triangle between two surfaces changes over when the other one is so much nearer)";
            larger = 4.0, "flats (or it is so many times larger than each of these)";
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
