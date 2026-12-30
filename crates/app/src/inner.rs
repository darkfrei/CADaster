// the INNER FORM: what the program holds in memory as bytes and back, number for number (a float is
// kept by its bits). It is what the section "state" of a .cdg file holds (fullfile.rs,
// docs/spec-file-formats.md). No text, no rounding, no dependency.
//
// How a type gets it: one line beside the type,
//   inner_fields!(Mark { edges, kind, outer });              a struct: every field by name, in this order
//   inner_fields!(Step { frame, on ; next_aux });            after the ;  not kept, back as its default
//   inner_enum!(Name { 0 Number(n), 1 Line(n), 2 Circle(n) });   an enum: the number of a variant never changes
// The compiler wants EVERY field there: who adds a field to such a type adds its name to the line, or says
// after the ; that it is not kept.
//
// THE FORM HAS A NUMBER OF ITS OWN (since 0.0.87), it is not the version of the program: `FORM`, written into the file. A file of any
// version is read as long as its number is known. So the lines that exist are FROZEN: no name in them is taken out, renamed or moved,
// and no field gets another type under its old name. What may be done, and the number stays:
//   a new field of a struct   goes behind a plus, always as the LAST one, with what it is when a file does not have it:
//                               inner_fields!(Mark { edges, kind, outer } + { long = 0.0, soft = false });
//   a new variant of an enum  gets the next free number
// (`was { .. ; .. }` behind a line: how the files of 0.0.76 to 0.0.82 have it, before the forms had numbers, and what they lack)
// An older program that meets such a file sees that there is more than it knows and builds the project from the formula. Any other change
// of a line raises FORM, and the reading of the old number goes (or gets code of its own). frozen_form.txt holds the lines as they
// are in the files people have; the test `the_form_of_the_files_is_the_frozen_one` compares.
//
// Two things are written once however often they are used: what several rows share (Arc), and bodies and
// meshes that are equal (`blob`: the body of a STEP file is held three times in memory).
use cadaster_kernel as kernel;
use cadaster_sketch::{Rule, Sketch};
use std::any::Any;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// the number of the form that is written. 0 stands for the files of 0.0.72 to 0.0.86, which have no number: the same but for the count
/// of the added fields behind every struct
pub(crate) const FORM: u32 = 1;

pub(crate) trait Inner: Sized {
    fn put(&self, w: &mut Out);
    fn take(r: &mut In) -> Result<Self, String>;
}

/// what is written so far
#[derive(Default)]
pub(crate) struct Out {
    pub bytes: Vec<u8>,
    /// the shared things written already: their address in memory and their number
    shared: HashMap<usize, u32>,
    /// bodies and meshes, each a piece of its own that can be read alone
    pub blobs: Vec<Vec<u8>>,
    known: HashMap<u64, Vec<u32>>,
}

impl Out {
    fn raw(&mut self, b: &[u8]) {
        self.bytes.extend_from_slice(b);
    }

    pub fn mark(&mut self, mark: u16) {
        self.raw(&mark.to_le_bytes());
    }

    /// behind the fields a struct always had: how many were added since
    pub fn added(&mut self, count: usize) {
        self.raw(&[count as u8]);
    }

    /// a piece that stands once in the file: its number is written here
    fn blob(&mut self, make: impl FnOnce(&mut Out)) {
        let mut own = Out::default();
        make(&mut own);
        let sum = checksum(&own.bytes);
        let same = self.known.entry(sum).or_default();
        let n = match same.iter().find(|n| self.blobs[**n as usize] == own.bytes) {
            Some(n) => *n,
            None => {
                self.blobs.push(own.bytes);
                same.push(self.blobs.len() as u32 - 1);
                self.blobs.len() as u32 - 1
            }
        };
        n.put(self);
    }
}

/// what is read
pub(crate) struct In<'a> {
    bytes: &'a [u8],
    at: usize,
    shared: Vec<Arc<dyn Any + Send + Sync>>,
    blobs: Vec<&'a [u8]>,
    form: u32,
}

pub(crate) const SHORT: &str = "it ends too early";

impl<'a> In<'a> {
    pub fn new(bytes: &'a [u8], blobs: Vec<&'a [u8]>) -> In<'a> {
        In::of_form(bytes, blobs, FORM)
    }

    /// bytes that were written in the form of this number
    pub fn of_form(bytes: &'a [u8], blobs: Vec<&'a [u8]>, form: u32) -> In<'a> {
        In { bytes, at: 0, shared: vec![], blobs, form }
    }

    fn raw(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.bytes.len()).ok_or(SHORT)?;
        let b = &self.bytes[self.at..end];
        self.at = end;
        Ok(b)
    }

    pub fn left(&self) -> usize {
        self.bytes.len() - self.at
    }

    pub fn mark(&mut self, mark: u16, name: &str) -> Result<(), String> {
        same_mark(self.any_mark()?, mark, name)
    }

    pub fn any_mark(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes([self.raw(1)?[0], self.raw(1)?[0]]))
    }

    /// how many added fields of a struct stand here; `known`: how many this program knows
    pub fn added(&mut self, known: usize, name: &str) -> Result<usize, String> {
        if self.form == 0 {
            return Ok(0);
        }
        match self.raw(1)?[0] as usize {
            n if n > known => Err(format!("{name} has more in it than this program knows, a newer one wrote it")),
            n => Ok(n),
        }
    }

    fn blob<T>(&mut self, make: impl FnOnce(&mut In) -> Result<T, String>) -> Result<T, String> {
        let n = u32::take(self)? as usize;
        let b = *self.blobs.get(n).ok_or("a body is missing")?;
        make(&mut In::of_form(b, vec![], self.form))
    }
}

pub(crate) fn same_mark(there: u16, mark: u16, name: &str) -> Result<(), String> {
    match there == mark {
        true => Ok(()),
        false => Err(format!("{name} is kept in another way than this program keeps it")),
    }
}

/// a checksum that is quick on many megabytes: FNV-1a over 8 bytes at a time (the last ones filled with zeros),
/// then the length; the high half is folded down after every step, so that every bit counts
pub(crate) fn checksum(b: &[u8]) -> u64 {
    let step = |h: u64, w: u64| {
        let h = (h ^ w).wrapping_mul(0x0000_0100_0000_01b3);
        h ^ h >> 32
    };
    let mut words = b.chunks_exact(8);
    let mut h = words.by_ref().fold(0xcbf2_9ce4_8422_2325, |h, w| step(h, u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]])));
    let mut last = [0u8; 8];
    last[..words.remainder().len()].copy_from_slice(words.remainder());
    h = step(h, u64::from_le_bytes(last));
    step(h, b.len() as u64)
}

/// a number for the names of a struct and its fields: another order or another field gives another number
pub(crate) const fn mark_of(text: &str) -> u16 {
    let b = text.as_bytes();
    let (mut h, mut i) = (0x811c_9dc5u32, 0);
    while i < b.len() {
        if b[i] != b' ' && b[i] != b'\n' {
            h = (h ^ b[i] as u32).wrapping_mul(0x0100_0193);
        }
        i += 1;
    }
    (h ^ h >> 16) as u16
}

macro_rules! inner_fields {
    ($t:ident { $($f:ident),* $(,)? $(; $($d:ident),*)? } $(+ { $($a:ident = $e:expr),* $(,)? })? $(was { $($o:ident),* ; $($l:ident),* })*) => {
        impl $crate::inner::Inner for $t {
            fn put(&self, w: &mut $crate::inner::Out) {
                w.mark(const { $crate::inner::mark_of(stringify!($t $($f)*)) });
                let Self { $($f,)* $($($d: _,)*)? $($($a,)*)? } = self;
                $($crate::inner::Inner::put($f, w);)*
                w.added(const { <[&str]>::len(&[$($(stringify!($a)),*)?]) });
                $($($crate::inner::Inner::put($a, w);)*)?
            }
            fn take(r: &mut $crate::inner::In) -> Result<Self, String> {
                let _mark = r.any_mark()?;
                // files of before 0.0.87 only: a line as it was then, and what it did not have
                $(if _mark == const { $crate::inner::mark_of(stringify!($t $($o)*)) } {
                    $(let $o = $crate::inner::Inner::take(r)?;)*
                    return Ok(Self { $($o,)* $($l: Default::default(),)* });
                })*
                $crate::inner::same_mark(_mark, const { $crate::inner::mark_of(stringify!($t $($f)*)) }, stringify!($t))?;
                $(let $f = $crate::inner::Inner::take(r)?;)*
                let _there = r.added(const { <[&str]>::len(&[$($(stringify!($a)),*)?]) }, stringify!($t))?;
                let mut _n = 0;
                $($(let $a = { _n += 1; if _n <= _there { $crate::inner::Inner::take(r)? } else { $e } };)*)?
                Ok(Self { $($f,)* $($($d: Default::default(),)*)? $($($a,)*)? })
            }
        }
    };
}

macro_rules! inner_enum {
    ($t:ident { $($n:literal $v:ident $(($($a:ident),*))? $({$($b:ident),*})?),* $(,)? }) => {
        impl $crate::inner::Inner for $t {
            fn put(&self, w: &mut $crate::inner::Out) {
                match self {
                    $(Self::$v $(($($a),*))? $({$($b),*})? => {
                        $crate::inner::Inner::put(&($n as u8), w);
                        $($($crate::inner::Inner::put($a, w);)*)?
                        $($($crate::inner::Inner::put($b, w);)*)?
                    })*
                }
            }
            fn take(r: &mut $crate::inner::In) -> Result<Self, String> {
                Ok(match <u8 as $crate::inner::Inner>::take(r)? {
                    $($n => {
                        $($(let $a = $crate::inner::Inner::take(r)?;)*)?
                        $($(let $b = $crate::inner::Inner::take(r)?;)*)?
                        Self::$v $(($($a),*))? $({$($b),*})?
                    })*
                    n => return Err(format!("{} has no kind {n}", stringify!($t))),
                })
            }
        }
    };
}

// ---------------------------------------------------------------- plain values

macro_rules! inner_number {
    ($($t:ty),*) => { $(impl Inner for $t {
        fn put(&self, w: &mut Out) {
            w.raw(&self.to_le_bytes());
        }
        fn take(r: &mut In) -> Result<$t, String> {
            const N: usize = std::mem::size_of::<$t>();
            let mut b = [0; N];
            b.copy_from_slice(r.raw(N)?);
            Ok(<$t>::from_le_bytes(b))
        }
    })* };
}
inner_number!(u8, u16, u32, u64, f32, f64);

impl Inner for usize {
    fn put(&self, w: &mut Out) {
        (*self as u64).put(w);
    }
    fn take(r: &mut In) -> Result<usize, String> {
        usize::try_from(u64::take(r)?).map_err(|_| String::from("a number is too large"))
    }
}

impl Inner for bool {
    fn put(&self, w: &mut Out) {
        w.raw(&[*self as u8]);
    }
    fn take(r: &mut In) -> Result<bool, String> {
        match u8::take(r)? {
            0 => Ok(false),
            1 => Ok(true),
            n => Err(format!("{n} is no yes or no")),
        }
    }
}

impl Inner for char {
    fn put(&self, w: &mut Out) {
        (*self as u32).put(w);
    }
    fn take(r: &mut In) -> Result<char, String> {
        char::from_u32(u32::take(r)?).ok_or_else(|| String::from("a letter that is none"))
    }
}

impl Inner for String {
    fn put(&self, w: &mut Out) {
        self.len().put(w);
        w.raw(self.as_bytes());
    }
    fn take(r: &mut In) -> Result<String, String> {
        let n = usize::take(r)?;
        String::from_utf8(r.raw(n)?.to_vec()).map_err(|_| String::from("a text that is none"))
    }
}

/// a word of the program (the kind of an edge, the name of a library): every word is kept in memory once
impl Inner for &'static str {
    fn put(&self, w: &mut Out) {
        self.to_string().put(w);
    }
    fn take(r: &mut In) -> Result<&'static str, String> {
        static WORDS: std::sync::Mutex<BTreeSet<&'static str>> = std::sync::Mutex::new(BTreeSet::new());
        let word = String::take(r)?;
        let mut all = WORDS.lock().map_err(|e| e.to_string())?;
        if let Some(w) = all.get(word.as_str()) {
            return Ok(w);
        }
        let w: &'static str = Box::leak(word.into_boxed_str());
        all.insert(w);
        Ok(w)
    }
}

// ---------------------------------------------------------------- containers

impl<T: Inner> Inner for Option<T> {
    fn put(&self, w: &mut Out) {
        self.is_some().put(w);
        if let Some(x) = self {
            x.put(w);
        }
    }
    fn take(r: &mut In) -> Result<Option<T>, String> {
        bool::take(r)?.then(|| T::take(r)).transpose()
    }
}

impl<T: Inner, E: Inner> Inner for Result<T, E> {
    fn put(&self, w: &mut Out) {
        self.is_ok().put(w);
        match self {
            Ok(x) => x.put(w),
            Err(e) => e.put(w),
        }
    }
    fn take(r: &mut In) -> Result<Result<T, E>, String> {
        Ok(if bool::take(r)? { Ok(T::take(r)?) } else { Err(E::take(r)?) })
    }
}

// the count of a list. Every entry takes a byte at least: a count that cannot be is refused before any room is
// taken for it
fn count(r: &mut In) -> Result<usize, String> {
    let n = usize::take(r)?;
    if n > r.left() { Err(String::from(SHORT)) } else { Ok(n) }
}

impl<T: Inner> Inner for Vec<T> {
    fn put(&self, w: &mut Out) {
        self.len().put(w);
        self.iter().for_each(|x| x.put(w));
    }
    fn take(r: &mut In) -> Result<Vec<T>, String> {
        let n = count(r)?;
        let mut v = Vec::with_capacity(n.min(r.left() / std::mem::size_of::<T>().max(1) + 16));
        for _ in 0..n {
            v.push(T::take(r)?);
        }
        Ok(v)
    }
}

impl<T: Inner, const N: usize> Inner for [T; N] {
    fn put(&self, w: &mut Out) {
        self.iter().for_each(|x| x.put(w));
    }
    fn take(r: &mut In) -> Result<[T; N], String> {
        // (points are the most frequent thing of a file: no list on the way)
        let mut bad = None;
        let all: [Option<T>; N] = std::array::from_fn(|_| if bad.is_none() { T::take(r).map_err(|e| bad = Some(e)).ok() } else { None });
        match bad {
            Some(e) => Err(e),
            None => Ok(all.map(|x| x.expect("every one was read"))),
        }
    }
}

impl<A: Inner, B: Inner> Inner for (A, B) {
    fn put(&self, w: &mut Out) {
        self.0.put(w);
        self.1.put(w);
    }
    fn take(r: &mut In) -> Result<(A, B), String> {
        Ok((A::take(r)?, B::take(r)?))
    }
}

impl<A: Inner, B: Inner, C: Inner> Inner for (A, B, C) {
    fn put(&self, w: &mut Out) {
        self.0.put(w);
        self.1.put(w);
        self.2.put(w);
    }
    fn take(r: &mut In) -> Result<(A, B, C), String> {
        Ok((A::take(r)?, B::take(r)?, C::take(r)?))
    }
}

impl<A: Inner, B: Inner, C: Inner, D: Inner> Inner for (A, B, C, D) {
    fn put(&self, w: &mut Out) {
        self.0.put(w);
        self.1.put(w);
        self.2.put(w);
        self.3.put(w);
    }
    fn take(r: &mut In) -> Result<(A, B, C, D), String> {
        Ok((A::take(r)?, B::take(r)?, C::take(r)?, D::take(r)?))
    }
}

impl<T: Inner> Inner for Box<T> {
    fn put(&self, w: &mut Out) {
        (**self).put(w);
    }
    fn take(r: &mut In) -> Result<Box<T>, String> {
        T::take(r).map(Box::new)
    }
}

/// what several rows share is written once and shared again after reading
impl<T: Inner + Any + Send + Sync> Inner for Arc<T> {
    fn put(&self, w: &mut Out) {
        let at = Arc::as_ptr(self) as usize;
        match w.shared.get(&at).copied() {
            Some(n) => (n + 1).put(w),
            None => {
                0u32.put(w);
                (**self).put(w);
                let n = w.shared.len() as u32;
                w.shared.insert(at, n);
            }
        }
    }
    fn take(r: &mut In) -> Result<Arc<T>, String> {
        match u32::take(r)? {
            0 => {
                let a = Arc::new(T::take(r)?);
                r.shared.push(a.clone());
                Ok(a)
            }
            n => r.shared.get(n as usize - 1).cloned().and_then(|a| a.downcast::<T>().ok()).ok_or_else(|| String::from("something shared is missing")),
        }
    }
}

impl<K: Inner + Ord, V: Inner> Inner for BTreeMap<K, V> {
    fn put(&self, w: &mut Out) {
        self.len().put(w);
        for (k, v) in self {
            k.put(w);
            v.put(w);
        }
    }
    fn take(r: &mut In) -> Result<BTreeMap<K, V>, String> {
        (0..count(r)?).map(|_| <(K, V)>::take(r)).collect()
    }
}

impl<K: Inner + Ord> Inner for BTreeSet<K> {
    fn put(&self, w: &mut Out) {
        self.len().put(w);
        self.iter().for_each(|k| k.put(w));
    }
    fn take(r: &mut In) -> Result<BTreeSet<K>, String> {
        (0..count(r)?).map(|_| K::take(r)).collect()
    }
}

/// in the order of the names: the same project gives the same bytes
impl<V: Inner> Inner for HashMap<String, V> {
    fn put(&self, w: &mut Out) {
        self.len().put(w);
        let mut all: Vec<(&String, &V)> = self.iter().collect();
        all.sort_by_key(|x| x.0);
        for (k, v) in all {
            k.put(w);
            v.put(w);
        }
    }
    fn take(r: &mut In) -> Result<HashMap<String, V>, String> {
        (0..count(r)?).map(|_| <(String, V)>::take(r)).collect()
    }
}

// ---------------------------------------------------------------- the solver of sketches

inner_enum!(Rule {
    0 Fix(p, x, y), 1 Same(a, b), 2 Level(a, b), 3 Plumb(a, b), 4 StepX(a, b, d), 5 StepY(a, b, d), 6 Dist(a, b, d), 7 Parallel(l), 8 Square(l), 9 Angle(l, d),
    10 EqualLen(l), 11 OnLine(p, l), 12 Offset(p, l, d), 13 Middle(p, l), 14 Mirror(p, l), 15 Radius(c, r), 16 EqualRadius(a, b), 17 OnCircle(p, m, c), 18 Touch(p, c, l)
});

impl Inner for Sketch {
    fn put(&self, w: &mut Out) {
        let (xy, radii, rules) = self.numbers();
        (xy.to_vec(), radii.to_vec(), rules.to_vec()).put(w);
    }
    fn take(r: &mut In) -> Result<Sketch, String> {
        let (xy, radii, rules) = Inner::take(r)?;
        Sketch::from_numbers(xy, radii, rules).ok_or_else(|| String::from("a rule of a sketch names a point that is not there"))
    }
}

// ---------------------------------------------------------------- the kernel

mod of_kernel {
    use cadaster_kernel::{Between, ChamferMade, Edge, EdgeId, Face, FaceId, FilletFit, FilletMade, FilletWarning, Filleted, Generator, Measured, Meet, Outline, Side, SplineCurve, SplineSurface, StepPart, Surface, VertexId};
    macro_rules! ids {
        ($($t:ident),*) => { $(impl crate::inner::Inner for $t {
            fn put(&self, w: &mut crate::inner::Out) {
                self.0.put(w);
            }
            fn take(r: &mut crate::inner::In) -> Result<$t, String> {
                u32::take(r).map($t)
            }
        })* };
    }
    ids!(VertexId, EdgeId, FaceId);
    inner_enum!(Edge {
        0 Line { from, to }, 1 Circle { center, axis, radius, vertex }, 2 Hyperbola { from, to, center, axis, refdir, a, b }, 3 Arc { from, to, center, axis, radius },
        4 Helix { from, to, angle, rise }, 5 Ellipse { center, major, minor, vertex }, 6 EllipseArc { from, to, center, major, minor },
        7 Parabola { from, to, apex, axis, refdir, focal }, 8 Spline { from, to, curve, range, meet }
    });
    inner_enum!(Surface {
        0 Plane { origin, normal }, 1 Cylinder { origin, axis, radius }, 2 Cone { origin, axis, radius, half_angle }, 3 Sphere { origin, axis, radius },
        4 Torus { origin, axis, major, minor }, 5 Spline(s), 6 Screw { gen, angle, rise }
    });
    inner_enum!(Generator { 0 Line { from, to }, 1 Arc { center, z, radius, start, sweep } });
    inner_fields!(Face { surface, outward, outer, inner });
    inner_fields!(SplineCurve { degree, points, weights, knots, mults, closed });
    inner_fields!(SplineSurface { degree, nv, points, weights, knots, mults, closed });
    inner_enum!(Outline { 0 Path(p), 1 Circle { center, radius }, 2 Bent { start, sides } });
    inner_enum!(Side { 0 Line(to), 1 Arc { to, center, ccw }, 2 Curve(s) });
    inner_fields!(Meet { a, b });
    inner_fields!(Measured { value, error, closing });
    inner_enum!(Between { 0 Smooth, 1 Straight });
    // what a fillet and a chamfer gave (once.rs)
    inner_enum!(FilletWarning { 0 FaceUsedUp { edge, face }, 1 FlatEnd { edge, face } });
    inner_fields!(Filleted { body, faces, warnings });
    inner_fields!(FilletFit { error, kink, pieces, grown, volume_gap });
    inner_fields!(FilletMade { filleted, edges, fits });
    inner_fields!(ChamferMade { chamfered, edges, fits });
    inner_fields!(StepPart { body, brep, name, faces, edges, vertices, seams, colour, face_colours, volume, angle_unit, spline_conics });
}

impl Inner for kernel::Body {
    fn put(&self, w: &mut Out) {
        w.blob(|w| {
            self.vertices.put(w);
            self.edges.put(w);
            self.faces.put(w);
            self.cap_pairs().to_vec().put(w);
            w.added(0);
        });
    }
    fn take(r: &mut In) -> Result<kernel::Body, String> {
        r.blob(|r| {
            let (vertices, edges, faces, caps) = (Inner::take(r)?, Inner::take(r)?, Inner::take(r)?, Inner::take(r)?);
            r.added(0, "Body")?;
            kernel::Body::from_parts(vertices, edges, faces, caps).ok_or_else(|| String::from("a body names an edge or a point that is not there"))
        })
    }
}

// ---------------------------------------------------------------- the parts of the program whose fields are open
// (a type with hidden fields has its line beside it: doc.rs, doc_regions.rs, fillet.rs, regions.rs, repeats.rs,
// stepin.rs, project.rs)

mod of_program {
    use crate::addons::{profiles::bar::Bar, sheet::flange::Ask, vase::{two::Counter, Kept}};
    use crate::doc::{Detail, Negative, Op, Print, Role, Sink};
    use crate::fillet::{FaceWord, Legs, Pick, Round};
    use crate::model::{Drill, Flat, Frame, How, Outline, Sheet};
    use crate::project::{Hinge, Kind, Node, Way};
    use crate::regions::{Piece, Src};
    use cadaster_kernel::Span;
    use crate::stepin::Read;
    inner_enum!(Outline { 0 Path(p), 1 Circle(c, r), 2 Bent(w) });
    inner_fields!(Frame { o, u, v, n });
    inner_enum!(How { 0 Pull, 1 Turn, 2 Chamfer, 3 Sheet });
    inner_fields!(Sheet { t, r, k, flip });
    inner_fields!(Flat { sheet, width, length, bends });
    inner_fields!(Drill { o, dir, profile, chamfer });
    inner_enum!(Piece { 0 Seg(a, b), 1 Arc { from, to, c, r, ccw, sweep }, 2 Curve(s) });
    inner_fields!(Span { degree, p, w });
    inner_enum!(Src { 0 Line(n), 1 Circle(n), 2 Face(n) });
    inner_enum!(Op { 0 New, 1 Add, 2 Cut });
    inner_enum!(Role { 0 End, 1 Start });
    inner_fields!(Negative { dia, from, to, sink });
    inner_enum!(Sink { 0 None, 1 Cone { dia, angle }, 2 Step { dia, depth } });
    inner_fields!(Detail { holes, sinks, chamfer });
    inner_enum!(Print { 0 Screw { d, pitch, length, head, a, b, socket }, 1 Nut { d, pitch, across, height } });
    inner_enum!(FaceWord { 0 Top(n), 1 Bottom(n), 2 Side(n, i), 3 Circle(n, i), 4 Id(n) });
    inner_enum!(Pick { 0 Edge(n, m), 1 Near(p), 2 Between(f) });
    inner_enum!(Legs { 0 Equal(a), 1 Two(a, b), 2 Angle(a, b) });
    inner_fields!(Round { step, picks, edges, named, faces, said, care, other, turned, gone } was { step, picks, edges, named, faces, said, care, other, turned ; gone });
    inner_fields!(Ask { side, angle, by_height, size, rim, rim_in, ends, inset, slit, priority });
    inner_fields!(Bar { norm, size, material, article });
    inner_enum!(Counter { 0 Ratio(w), 1 Law(p) });
    inner_fields!(Kept { kind, count, drawn, size, depth, inner, round, height, radius, twist, between, wall, floor, tolerance } + { counter = None, pair = true, apart = None, blend = 0.0, rings = false, band = 0.0, left = vec![] });
    inner_fields!(Read { faces, edges, paint, volume, area, boxed, uncertainty });
    inner_enum!(Way { 0 Line { by, whole, second }, 1 Around { axis, at, angle, step }, 2 Helix { axis, at, step, rise }, 3 Along { part, edge, edges, from, to, normal, face }, 4 Wall { part, piece, from, to, normal }, 5 Chain { sketch, other, adapter, fit, start, reverse, over, near } });
    inner_enum!(Kind { 0 Assembly, 1 Part(d), 2 Instance(n), 3 Array(a), 4 Sharer(n), 5 Mesh(u) });
    inner_fields!(Hinge { a, b, axis });
    inner_fields!(Node { name, parent, kind, shown, shift, turn, fixed, joined, folder, item } + { hinge = None });
}

/// the name a STEP text of ours gives its body
fn step_name(text: &str) -> Option<&str> {
    let rest = &text[text.find("PRODUCT('")? + 9..];
    rest.find('\'').map(|end| &rest[..end])
}

/// a part. Its STEP text is left out when the body and the name give it again (always, but for a part of several
/// bodies); what is only worked out when it is asked for (seams, folds, the sorted faces of a sheet, the meshes of the screen) is not kept
impl Inner for crate::model::Part {
    fn put(&self, w: &mut Out) {
        let Self { points, triangles, normals, face_of, edges, seams: _, folds: _, sorted: _, screen: _, ridges: _, volume, faces, holes, not_cut, middle, reach, step, solid, base, flat, read, rounds, tools_failed, idle, notes, undrilled } = self;
        w.mark(const { mark_of("Part 3") });
        w.blob(|w| {
            points.put(w);
            triangles.put(w);
            // most corners share their direction with others: each direction stands once
            let (mut all, mut place): (Vec<[f32; 3]>, HashMap<[u32; 3], u32>) = Default::default();
            let which: Vec<[u32; 3]> = normals
                .iter()
                .map(|t| {
                    t.map(|n| {
                        *place.entry(n.map(f32::to_bits)).or_insert_with(|| {
                            all.push(n);
                            all.len() as u32 - 1
                        })
                    })
                })
                .collect();
            all.put(w);
            which.put(w);
            // the triangles of a face stand together: the face, and how many
            let mut runs: Vec<(u32, u32)> = vec![];
            for f in face_of {
                match runs.last_mut() {
                    Some(r) if r.0 == *f => r.1 += 1,
                    _ => runs.push((*f, 1)),
                }
            }
            runs.put(w);
            edges.put(w);
            w.added(0);
        });
        volume.put(w);
        faces.put(w);
        holes.put(w);
        not_cut.put(w);
        middle.put(w);
        reach.put(w);
        solid.put(w);
        base.put(w);
        flat.put(w);
        read.put(w);
        rounds.put(w);
        tools_failed.put(w);
        idle.put(w);
        (notes.idle.clone(), (notes.over.clone(), notes.closed.clone())).put(w);
        undrilled.put(w);
        let name = step_name(step).filter(|n| solid.step(n) == *step).map(String::from);
        name.put(w);
        if name.is_none() {
            step.put(w);
        }
        // (a new field of the part: counted here, written behind the count, read in `take` in the same place)
        w.added(0);
    }
    fn take(r: &mut In) -> Result<crate::model::Part, String> {
        let mark = r.any_mark()?;
        // (the files of 0.0.76 and 0.0.77 do not know pulls that close in a ridge)
        let closes = mark != const { mark_of("Part 2") };
        if closes {
            same_mark(mark, const { mark_of("Part 3") }, "Part")?;
        }
        type Mesh = (Vec<[f64; 3]>, Vec<[u32; 3]>, Vec<[[f32; 3]; 3]>, (Vec<u32>, Vec<Vec<u32>>));
        let (points, triangles, normals, (face_of, edges)) = r.blob(|r| -> Result<Mesh, String> {
            let (points, triangles) = Inner::take(r)?;
            let (all, which, runs) = <(Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<(u32, u32)>)>::take(r)?;
            if which.iter().flatten().any(|k| *k as usize >= all.len()) || runs.iter().map(|x| x.1 as usize).sum::<usize>() != which.len() {
                return Err(String::from("the triangles of a body name a direction that is not there"));
            }
            let normals = which.iter().map(|t| t.map(|k| all[k as usize])).collect();
            let face_of = runs.iter().flat_map(|x| std::iter::repeat_n(x.0, x.1 as usize)).collect();
            let edges = Inner::take(r)?;
            r.added(0, "a mesh")?;
            Ok((points, triangles, normals, (face_of, edges)))
        })?;
        let n = points.len() as u32;
        if triangles.len() != normals.len() || triangles.len() != face_of.len() || triangles.iter().flatten().chain(edges.iter().flatten()).any(|k| *k >= n) {
            return Err(String::from("the triangles of a body name a point that is not there"));
        }
        let (volume, faces, holes, not_cut) = Inner::take(r)?;
        let (middle, reach) = Inner::take(r)?;
        let solid = kernel::Body::take(r)?;
        let (base, flat, read, rounds): (_, _, Option<Arc<crate::stepin::Read>>, _) = Inner::take(r)?;
        let (tools_failed, idle): (bool, Vec<usize>) = Inner::take(r)?;
        let (own, over): (Vec<(usize, String)>, Vec<usize>) = Inner::take(r)?;
        let closed: Vec<(usize, f64)> = if closes { Inner::take(r)? } else { vec![] };
        let notes = crate::combining::Notes { idle: own, over, met: false, closed, ..Default::default() };
        let undrilled: Option<Arc<kernel::Body>> = Inner::take(r)?;
        // (a body the kernel made no triangles of is drawn as its box: the six sides of a box are no faces of it)
        let boxed = read.as_ref().is_some_and(|r| r.boxed.is_some());
        if !boxed && face_of.iter().any(|f| *f as usize >= solid.faces.len()) {
            return Err(String::from("the triangles of a body name a face that is not there"));
        }
        let step = match <Option<String> as Inner>::take(r)? {
            Some(name) => solid.step(&name),
            None => String::take(r)?,
        };
        r.added(0, "Part")?;
        Ok(crate::model::Part { points, triangles, normals, face_of, edges, seams: Default::default(), folds: Default::default(), sorted: Default::default(), screen: Default::default(), ridges: vec![], volume, faces, holes, not_cut, middle, reach, step, solid, base, flat, read, rounds, tools_failed, idle, notes, undrilled })
    }
}
