//! The table of the magic numbers of the 2D solver: every threshold that decides "equal", "zero" or
//! "parallel", stops an iteration or guards a division, and every count, step, chord and factor of a method has an entry here, grouped as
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

/// a whole number of the table (a count): `int!(class.meaning.place)`, the type is the one the place needs
macro_rules! int {
    ($class:ident . $meaning:ident . $place:ident) => {
        crate::numbers::Whole::of(crate::numbers::NOW.$class.$meaning.$place.get())
    };
    ($class:ident . $meaning:ident . $place:ident, $type:ty) => {
        crate::numbers::NOW.$class.$meaning.$place.get() as $type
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
    guard "floors that keep NaN away" {
        direction "mm|1" "A vector shorter than this has no direction. Larger: short real directions are refused or replaced. Smaller: a noise direction is normalised." {
            solids = 1e-12, "boxes:turns, drill:square_to, folded_flat:separated, normals:unit, +10 more";
        }
        division "other" "Floor under a divisor or length before normalising, so that no NaN appears. It should never decide anything." {
            mesh = 1e-300, "boolean:combine_by, boolean_any_trim:locate, boolean_any_trim:meet, boolean_any_trim:fall, +72 more";
        }
    }
    iterate "when an iteration stops" {
        residual "mm" "An iteration is converged (distance left), or a result this far off is rejected. Larger: rough points accepted. Smaller: good points rejected, loops run full." {
            solver_tol = 1e-10, "const TOL, TOL in newton";
        }
    }
    relative "numbers relative to the sizes" {
        degenerate "1" "A determinant, pivot or sine relative to the sizes is zero: the system has no clean solution. Larger: skewed but solvable cases are given up. Smaller: noise is solved." {
            boolean_edge_on_edge = 0.0001, "boolean_touch:edge_on_edge, newton:go";
            chamfer = 1e-09, "chamfer_edges:volume, fillet_general_path:solve3, spline_face:check, newton:line, +3 more";
            mesh = 0.001, "regular_mesh:pocket, newton:go";
            solver_dead = 1e-11, "const DEAD, DEAD in newton";
        }
        factor_on_tolerance "factor" "A multiple (or part) of another tolerance. It must keep its ratio to that tolerance." {
            solver_solve = 10.0, "newton:solve, newton:run, newton:go";
            solver_solve_2 = 1.0, "newton:solve";
            solver_solve_3 = 1000.0, "newton:solve";
        }
    }
    steps "how many steps at most" {
        newton "count" "Most Newton (or secant, fixed point) steps." {
            solver_steps = 40.0, "const STEPS";
        }
        retries "count" "Most rounds, passes or retries of a repair or search." {
            solver_parts = 10.0, "const PARTS";
            solver_run = 8.0, "chain:run";
        }
    }
}
