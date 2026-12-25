// the parts of the library of bearings: the form of the command, how a row gives the numbers, and
// the bodies.
//
// From the standard are d, D, B and the corner radius. The INSIDE is a likeness by rules of thumb:
//   ball diameter   Dw = 0.3 (D - d)
//   pitch circle    P = (D + d) / 2
//   balls           the whole number below pi P / (1.55 Dw): a gap of about half a ball
//   groove          an arc of radius 0.52 Dw that touches the ball at its deepest point
//   shoulders       0.3 Dw from the pitch circle on both sides (the groove is 0.2 Dw deep)
// No cage. The numbers are written into the project line, so a later change of a rule changes no
// old project.
use crate::addons::library::{Item, Made};
use crate::library::Library;
use crate::pairs::{self, Form, EXACT, NO, REST};
use cadaster_kernel::{revolve, revolve_outline, Body, Outline, Side};
use std::f64::consts::PI;

pub(crate) const NAME: &str = "Ball bearing ";
pub(crate) const SUFFIX: &[&str] = &["open", "2Z", "2RS"];
pub(crate) const DETAIL: &[&str] = &["full", "simple"];

/// the radius of a groove, the height of the shoulders over the pitch circle: in ball diameters
const GROOVE: f64 = 0.52;
const SHOULDER: f64 = 0.3;
/// from ball to ball along the pitch circle, in ball diameters
const STEP: f64 = 1.55;
/// a shield or seal: how far behind the face of the rings, and how thick, in widths
const BEHIND: f64 = 0.03;
const THICK: f64 = 0.05;
/// the open ring between a shield (2Z) and the inner ring, in ball diameters; a seal touches it
const SLIT: f64 = 0.06;

pub(crate) const ITEMS: &[Item] = &[BALL];

const BALL: Item = Item {
    form: Form {
        cmd: "bearings.ball",
        example: "bearings.ball designation 6204 suffix 2Z   or   bearings.ball d 20 series 62   (the other numbers come from the tables bearings60, bearings62, bearings63; or give all of them)",
        names: &[
            ("designation", 1), ("d", 1), ("series", 1), ("outside", 1), ("width", 1), ("corner_radius", 1), ("ball_diameter", 1), ("balls", 1), ("suffix", 1), ("detail", 1),
            ("norm", REST), ("strength", REST), ("material", REST), ("coating", REST), ("density", 1), ("from", 1), ("name", REST), (EXACT, 0),
        ],
        repeat: NO,
        text: &["designation", "series", "suffix", "detail", "norm", "strength", "material", "coating", "from", "name"],
    },
    numbers: &["designation", "d", "outside", "width", "corner_radius", "ball_diameter", "balls", "suffix", "detail"],
    flags: &[],
    from_row: &|_, r, _, words| -> Made {
        let (d, outside) = (r.n("d"), r.n("outside"));
        let (dw, balls) = inside(d, outside);
        let place = |all: &[&str]| all.iter().position(|w| words.contains(w)).unwrap_or(0) as f64 + 1.0;
        let v = vec![r.n("designation"), d, outside, r.n("width"), r.n("corner_radius"), dw, balls, place(SUFFIX), place(DETAIL)];
        let name = label(&v);
        Ok((v, name))
    },
    label: &label,
    lines: &|v| Bearing::read(v)?.lines(),
    upright: true,
    finish: |_, _| {},
    bodies: Some(|v| Bearing::read(v)?.bodies()),
    says: "it lies on z = 0, its axis is +Z through the origin; it cuts no hole",
    norms: &[crate::addons::library::Norma { name: "DIN 625-1", flag: "", offers: super::tables::OFFERS }],
};

/// ball diameter (to 0.01 mm) and number of balls: rules of thumb
fn inside(d: f64, outside: f64) -> (f64, f64) {
    let dw = (30.0 * (outside - d)).round() / 100.0;
    (dw, (PI * (outside + d) / 2.0 / (STEP * dw)).floor())
}

fn label(v: &[f64]) -> String {
    let end = match v[7] as usize {
        k @ 2..=3 => format!("-{}", SUFFIX[k - 1]),
        _ => String::new(),
    };
    format!("{NAME}{}{end}", v[0])
}

/// the second forms: `d 20 series 62`, and `designation 6204-2Z` with the suffix in it
pub(crate) fn second(lib: &Library, cmd: &str) -> Option<Result<String, String>> {
    let f = &BALL.form;
    let t = pairs::tokens(cmd);
    // (what cannot be read is refused by the reader of the command)
    let p = pairs::parse(f, &t[1..]).ok()?;
    let rest = |out: String, without: &[&str]| p.items.iter().filter(|i| !without.contains(&i.0)).fold(out, |s, i| format!("{s} {} {}", i.0, i.1.join(" ")).trim_end().to_string());
    if let Some(name) = p.one("series") {
        return Some((|| {
            if let Some(n) = p.items.iter().find(|i| BALL.numbers.contains(&i.0) && !["d", "suffix", "detail"].contains(&i.0)) {
                return Err(pairs::refuse(f, &format!("with series the numbers come from the library: give only d and series, not {}", n.0)));
            }
            let all = super::LIBRARY.series;
            let s = all.iter().find(|s| s.name == name.trim_matches('"')).ok_or_else(|| pairs::refuse(f, &format!("series is {}, not {name}", all.iter().map(|s| s.name).collect::<Vec<_>>().join(", "))))?;
            let d = p.one("d").filter(|d| pairs::is_number(d)).map(pairs::value).ok_or_else(|| pairs::refuse(f, "series needs the bore with it: d 20 series 62"))?;
            let rows = lib.sizes_on(s.sizes);
            let row = rows.iter().find(|r| (r.n("d") - d).abs() < num!(length.same_point.model)).ok_or_else(|| format!("series {} has no bore of {d} mm (it has {})", s.name, rows.iter().map(|r| r.n("d").to_string()).collect::<Vec<_>>().join(", ")))?;
            Ok(rest(format!("{} designation {}", f.cmd, row.n("designation")), &["d", "series"]))
        })());
    }
    if p.has("d") && !p.items.iter().any(|i| BALL.numbers.contains(&i.0) && !["d", "suffix", "detail"].contains(&i.0)) {
        return Some(Err(pairs::refuse(f, "d needs the series with it: d 20 series 62")));
    }
    let (size, suffix) = p.one("designation")?.trim_matches('"').split_once('-')?;
    if p.has("suffix") {
        return Some(Err(pairs::refuse(f, &format!("the suffix is there twice: in {size}-{suffix} and after suffix"))));
    }
    Some(Ok(rest(format!("{} designation {size} suffix {suffix}", f.cmd), &["designation"])))
}

/// the numbers of a bearing, checked
struct Bearing {
    d: f64,
    outside: f64,
    width: f64,
    corner: f64,
    ball: f64,
    balls: usize,
    /// 1 open, 2 shields, 3 seals
    suffix: usize,
    simple: bool,
}

impl Bearing {
    fn read(v: &[f64]) -> Result<Bearing, String> {
        let b = Bearing { d: v[1], outside: v[2], width: v[3], corner: v[4], ball: v[5], balls: v[6] as usize, suffix: v[7] as usize, simple: v[8] == 2.0 };
        let wall = (b.outside - b.d) / 2.0;
        let no = |bad: bool, why: String| if bad { Err(why) } else { Ok(()) };
        no(wall <= 0.0, format!("the outside diameter {} is not larger than the bore {}", b.outside, b.d))?;
        no(2.0 * b.corner >= b.width.min(wall), format!("a corner radius of {} is too large for this width and these diameters", b.corner))?;
        no(!(1..=3).contains(&b.suffix) || !(1.0..=2.0).contains(&v[8]), String::from("suffix is open, 2Z or 2RS, detail is full or simple"))?;
        if b.simple {
            return Ok(b);
        }
        no(v[6].fract() != 0.0 || !(3..=200).contains(&b.balls), format!("{} balls: a whole number from 3 to 200 is needed", v[6]))?;
        no(b.ball >= wall, format!("balls of {} mm do not fit between the rings", b.ball))?;
        no(SHOULDER * b.ball + b.corner >= wall / 2.0, format!("balls of {} mm leave no face on the rings", b.ball))?;
        no((PI / b.balls as f64).sin() * 2.0 * b.pitch() <= b.ball, format!("{} balls of {} mm do not fit on the pitch circle", b.balls, b.ball))?;
        let room = if b.suffix == 1 { b.width } else { b.width * (1.0 - 2.0 * (BEHIND + THICK)) };
        no(b.ball >= room, format!("balls of {} mm are too large for the width {}", b.ball, b.width))?;
        Ok(b)
    }

    /// the radius of the pitch circle
    fn pitch(&self) -> f64 {
        (self.outside + self.d) / 4.0
    }

    /// half the opening of a groove at the shoulder
    fn opening(&self) -> f64 {
        let (r, h) = (GROOVE * self.ball, (GROOVE - 0.5 + SHOULDER) * self.ball);
        (r * r - h * h).sqrt()
    }

    /// the body the sketch of the part makes: the one ring of `simple`, else the outer ring. The
    /// sketch is [radius, height], turned around the axis
    fn lines(&self) -> Result<Vec<String>, String> {
        let (o, w, r) = (self.outside / 2.0, self.width, self.corner);
        let outer = format!("{} 0 arc {o} {r} around {} {r} points {o} {} arc {} {w} around {} {}", o - r, o - r, w - r, o - r, o - r, w - r);
        let poly = if self.simple {
            let a = self.d / 2.0;
            format!("poly points {} 0 {outer} points {} {w} arc {a} {} around {} {} points {a} {r} arc {} 0 around {} {r}", a + r, a + r, w - r, a + r, w - r, a + r, a + r)
        } else {
            let (s, m, h) = (self.pitch() + SHOULDER * self.ball, w / 2.0, self.opening());
            format!("poly points {s} 0 {outer} points {s} {w} {s} {} arc {s} {} around {} {m}", m + h, m - h, self.pitch() - (GROOVE - 0.5) * self.ball)
        };
        Ok(vec![poly, String::from("revolve")])
    }

    /// the other bodies: inner ring, balls, shields or seals
    fn bodies(&self) -> Result<Vec<Body>, String> {
        if self.simple {
            return Ok(vec![]);
        }
        let no = |what: &'static str| move |e| format!("the kernel makes no {what} of these numbers ({e:?})");
        let (a, w, r, m, h) = (self.d / 2.0, self.width, self.corner, self.width / 2.0, self.opening());
        let s = self.pitch() - SHOULDER * self.ball;
        let inner = Outline::Bent {
            start: [a + r, 0.0],
            sides: vec![
                Side::Line([s, 0.0]),
                Side::Line([s, m - h]),
                Side::Arc { to: [s, m + h], center: [self.pitch() + (GROOVE - 0.5) * self.ball, m], ccw: false },
                Side::Line([s, w]),
                Side::Line([a + r, w]),
                Side::Arc { to: [a, w - r], center: [a + r, w - r], ccw: true },
                Side::Line([a, r]),
                Side::Arc { to: [a + r, 0.0], center: [a + r, r], ccw: true },
            ],
        };
        let mut out = vec![revolve_outline(&inner).map_err(no("inner ring"))?];
        let k = self.ball / 2.0;
        let ball = revolve_outline(&Outline::Bent { start: [0.0, -k], sides: vec![Side::Arc { to: [0.0, k], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, -k])] }).map_err(no("ball"))?;
        for i in 0..self.balls {
            let (y, x) = (2.0 * PI * i as f64 / self.balls as f64).sin_cos();
            let at = [x * self.pitch(), y * self.pitch(), m];
            out.push(ball.placed(at, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).map_err(no("ball at its place"))?);
        }
        if self.suffix > 1 {
            // from the outer ring to the inner one: a seal touches it, a shield leaves a slit
            let from = s + if self.suffix == 2 { SLIT * self.ball } else { 0.0 };
            let to = self.pitch() + SHOULDER * self.ball;
            for z in [BEHIND * w, w * (1.0 - BEHIND - THICK)] {
                out.push(revolve(&[[from, z], [to, z], [to, z + THICK * w], [from, z + THICK * w]]).map_err(no("shield"))?);
            }
        }
        Ok(out)
    }
}
