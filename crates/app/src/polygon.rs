// THE REGULAR POLYGON BY THE MOUSE. The centre is clicked, then a second point is dragged or clicked; the size is given in one of three ways
// (the tabs at the right, the way stays for the next one):
//
//   Flats     the circle that touches the sides: the mouse is a middle of one    command  ngon ... across <mm>   (the way at first)
//   Corners   the circle through the corners: the mouse is a corner              command  ngon ... corners <diameter>
//   Side      the length of one side: the mouse is a corner, the side is round   command  ngon ... side <mm>
//
// With the mouse on no caught point the number goes in steps of sketch.circle_step_mm and the turn in the steps of a turn; a typed number is taken
// as it is. The command says the way; the body is the same polygon.
use crate::pairs::{need, num_text, only_one, value, Form, Out, Pairs};
use crate::app::{dist, App};
use crate::catching::Caught;
use crate::doc::short;
use crate::drawing::{clean, Value};
use std::f64::consts::PI;

type P = [f64; 2];

pub(crate) const WAYS: [&str; 3] = ["Flats", "Corners", "Side"];

/// the polygon that hangs on the mouse
pub(crate) struct Polygon {
    pub n: f64,
    /// the number of the way: the diameter or radius through the corners, the size across the flats, the side
    pub size: f64,
    pub turn: f64,
    /// radius of the circle through the corners
    pub r: f64,
}

impl App {
    /// the field the size is typed into, by the way (and, for the corners, as a circle is typed: sketch.circle_typed)
    pub(crate) fn polygon_field(&self) -> Value {
        match self.way.hex {
            0 => Value::Across,
            1 if self.set.s("sketch.circle_typed") == "radius" => Value::Radius,
            1 => Value::Diameter,
            _ => Value::Side,
        }
    }

    // the radius through the corners that a number of the way stands for, and back
    fn polygon_radius(&self, size: f64, n: f64) -> f64 {
        match self.polygon_field() {
            Value::Radius => size,
            Value::Diameter => size / 2.0,
            Value::Across => size / 2.0 / (PI / n).cos(),
            _ => size / 2.0 / (PI / n).sin(),
        }
    }

    fn polygon_size(&self, r: f64, n: f64) -> f64 {
        r / self.polygon_radius(1.0, n)
    }

    /// the polygon about `first` with the mouse at `m` (a point of the sketch)
    pub(crate) fn polygon(&self, first: P, m: P) -> Polygon {
        let n = self.draw_sides();
        // (a point that was caught is taken exactly)
        let stepped = self.catch(self.mouse.0, self.mouse.1).is_none_or(|c| c.1 == Caught::Grid || (c.1 == Caught::Free && !self.hold));
        let flats = self.way.hex == 0;
        let far = dist(first, m);
        let size = self.draw_value(self.polygon_field()).unwrap_or_else(|| {
            // (of the flats the mouse is the middle of a side)
            let r = if flats { far / (PI / n).cos() } else { far };
            let size = self.polygon_size(r, n);
            let step = self.set.n("sketch.circle_step_mm");
            if stepped { (size / step).round() * step } else { clean(size) }
        });
        let turn = self.draw_value(Value::Angle).unwrap_or_else(|| {
            // (a typed size alone: a flat side to the side, as always)
            if self.draw_value(self.polygon_field()).is_some() {
                return 180.0 / n;
            }
            let mut way = (m[1] - first[1]).atan2(m[0] - first[0]).to_degrees();
            if stepped {
                let step = crate::move_tool::turn_step(far * self.view.scale(self.size.0, self.size.1), self.set.n("move.turn_step_px").max(1.0));
                way = crate::move_tool::snap(way, step);
            }
            clean(if flats { way - 180.0 / n } else { way })
        });
        Polygon { n, size, turn, r: self.polygon_radius(size, n) }
    }

    /// the command of the polygon; None: it has no size
    pub(crate) fn polygon_command(&self, first: P, m: P) -> Option<String> {
        let q = self.polygon(first, m);
        let (word, size) = match self.polygon_field() {
            Value::Radius => ("corners", 2.0 * q.size),
            Value::Diameter => ("corners", q.size),
            Value::Across => ("across", q.size),
            _ => ("side", q.size),
        };
        (size > 0.0).then(|| format!("ngon at {} {} sides {} {word} {size} turn {}", first[0], first[1], q.n, q.turn))
    }

    /// what stands at the mouse: "5 vertices, side 12, turned 18"
    pub(crate) fn polygon_words(&self, q: &Polygon) -> String {
        let way = match self.polygon_field() {
            Value::Radius => "corner radius",
            Value::Diameter => "across corners",
            Value::Across => "across flats",
            _ => "side",
        };
        let two = |v: f64| short((v * 100.0).round() / 100.0);
        format!("{} vertices, {way} {}, turned {}", q.n, two(q.size), two(q.turn))
    }

    /// the corners, closed: the first one once more at the end
    pub(crate) fn polygon_outline(&self, first: P, q: &Polygon) -> Vec<P> {
        let n = q.n as usize;
        (0..=n).map(|i| q.turn.to_radians() + i as f64 / q.n * std::f64::consts::TAU).map(|a| [first[0] + q.r * a.cos(), first[1] + q.r * a.sin()]).collect()
    }
}

/// the reader of the command `ngon` (pairs.rs): one of across, corners, side says the size; the sketch is told the size across the flats
pub(crate) fn ngon_across(f: &Form, p: &Pairs, o: &mut Out) -> Result<String, String> {
    only_one(f, p, "across", "corners")?;
    only_one(f, p, "across", "side")?;
    only_one(f, p, "corners", "side")?;
    let half = std::f64::consts::PI / value(&o.get("sides")[0]);
    Ok(match (p.one("corners"), p.one("side")) {
        (Some(d), _) => {
            need(f, p, "corners", o)?;
            num_text(value(d) * half.cos())
        }
        (_, Some(s)) => {
            need(f, p, "side", o)?;
            num_text(value(s) / half.tan())
        }
        _ => {
            need(f, p, "across", o)?;
            o.get("across")[0].clone()
        }
    })
}

#[cfg(test)]
#[path = "polygon_tests.rs"]
mod tests;
