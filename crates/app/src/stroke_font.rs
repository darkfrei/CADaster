// THE STROKE FONT OF THE PROGRAM, drawn for it from nothing: every letter is its MIDDLE LINES, straight pieces and arcs of circles, as a pen
// of any width would go. The outline of a text is their offset to both sides (`offset_lines` of the kernel), so one drawing serves every
// width of stroke. No numbers of another font are in here.
//
// A letter is a line of text: the letters it draws (Latin and Cyrillic ones that look alike are one drawing), its width, its strokes.
// 10 units are the height of a capital, 7 that of a small letter, the line it stands on is 0, -3 the depth of p. Strokes are divided by `;`.
// A stroke begins at `x y` and goes on:
//    x y          straight to this point
//    H x y        half a circle to this point, turning left;   h x y  turning right
//    Q x y        a quarter, turning left;                     q x y  turning right
//    A x y r a b  an arc about x y with this radius, from one angle to the other (degrees); a straight piece leads to its beginning
// One point alone is a dot (as wide as the stroke).
use cadaster_kernel::{Drawn2, Side};
use std::collections::HashMap;
use std::sync::OnceLock;

type P2 = [f64; 2];

pub(crate) const CAPITAL: f64 = 10.0;
/// from line to line, in heights of a capital
const LINE: f64 = 1.7;

const LETTERS: &str = "\
AА 8 0 0 4 10 8 0;1.4 3.5 6.6 3.5
BВ 6.9 0 5.2 4.3 5.2 h 4.3 0 0 0 0 10 4.3 10 h 4.3 5.2
CС 7.5 A 4 6 4 30 180 A 4 4 4 180 330
D 7.5 0 0 0 10 3.5 10 q 7.5 6 7.5 4 q 3.5 0 0 0
EЕ 6 6 10 0 10 0 0 6 0;0 5.2 5 5.2
F 6 6 10 0 10 0 0;0 5.2 5 5.2
G 8 A 4 6 4 30 180 0 4 Q 4 0 Q 8 4 8 4.8 4.8 4.8
HН 7.5 0 0 0 10;7.5 0 7.5 10;0 5.2 7.5 5.2
I 0 0 0 0 10
J 5 5 10 5 2.5 h 0 2.5
KК 7 0 0 0 10;7 10 0 3.8;2.1 5.66 7 0
L 5.5 0 10 0 0 5.5 0
MМ 9 0 0 0 10 4.5 3 9 10 9 0
N 7.5 0 0 0 10 7.5 0 7.5 10
OО 8 8 4 8 6 H 0 6 0 4 H 8 4
PР 6.9 0 0 0 10 4.2 10 h 4.2 4.6 0 4.6
Q 8.2 8 4 8 6 H 0 6 0 4 H 8 4;5 2.8 8.2 -0.6
R 7 0 0 0 10 4.2 10 h 4.2 4.6 0 4.6;3.4 4.6 7 0
S 6.3 A 3.8 7.5 2.5 25 90 2.5 10 H 2.5 5 3.8 5 h 3.8 0 A 2.5 2.5 2.5 -90 -155
TТ 8 0 10 8 10;4 0 4 10
U 7.5 0 10 0 3.75 H 7.5 3.75 7.5 10
V 8 0 10 4 0 8 10
W 11 0 10 2.75 0 5.5 8 8.25 0 11 10
XХ 8 0 0 8 10;0 10 8 0
Y 8 0 10 4 4.8 8 10;4 4.8 4 0
Z 7 0 10 7 10 0 0 7 0
aа 6 6 3 6 4 H 0 4 0 3 H 6 3;6 7 6 0
b 6 6 3 6 4 H 0 4 0 3 H 6 3;0 0 0 10
cс 5.3 A 3 4 3 40 180 A 3 3 3 180 320
d 6 6 3 6 4 H 0 4 0 3 H 6 3;6 0 6 10
eе 6 0 3.5 6 3.5 6 4 H 0 4 A 3 3 3 180 320
f 4.2 4.2 10 3.7 10 Q 1.2 7.5 1.2 0;0 7 3.6 7
g 6 6 3 6 4 H 0 4 0 3 H 6 3;6 7 6 -0.5 q 3.5 -3 1 -3
h 6 0 0 0 10;0 4 h 6 4 6 0
i 0 0 0 0 7;0 9.6
j 3 3 7 3 -1 q 1 -3 0 -3;3 9.6
k 5.4 0 0 0 10;5.2 7 0 2.6;1.3 3.7 5.4 0
l 2.2 0 10 0 1.8 Q 1.8 0 2.2 0
m 9 0 0 0 7;0 4.75 h 4.5 4.75 4.5 0;4.5 4.75 h 9 4.75 9 0
n 6 0 0 0 7;0 4 h 6 4 6 0
oо 6 6 3 6 4 H 0 4 0 3 H 6 3
pр 6 6 3 6 4 H 0 4 0 3 H 6 3;0 7 0 -3
q 6 6 3 6 4 H 0 4 0 3 H 6 3;6 7 6 -3
r 4.75 0 0 0 7;A 3 4 3 180 55
s 4.95 A 3.2 5.25 1.75 25 90 1.75 7 H 1.75 3.5 3.2 3.5 h 3.2 0 A 1.75 1.75 1.75 -90 -155
t 4 1.4 9.4 1.4 2 Q 3.4 0 4 0;0 7 3.8 7
u 6 0 7 0 3 H 6 3;6 7 6 0
v 6 0 7 3 0 6 7
w 8.4 0 7 2.1 0 4.2 5.8 6.3 0 8.4 7
xх 6 0 0 6 7;0 7 6 0
yу 6 0 7 3 0;6 7 1.8 -2.8
z 5.4 0 7 5.4 7 0 0 5.4 0
Б 6.7 6 10 0 10 0 0 3.9 0 H 3.9 5.6 0 5.6
Г 6 0 0 0 10 6 10
Д 8 0 -2 0 0 8 0 8 -2;1.2 0 2.2 10 6.8 10 6.8 0
Ж 9 0 0 9 10;0 10 9 0;4.5 0 4.5 10
З 5.4 A 2.8 7.6 2.4 155 -90 A 2.8 2.6 2.6 90 -155
И 7.5 0 10 0 0 7.5 10 7.5 0
Л 7 0 0 2.4 10 7 10 7 0
П 7.5 0 0 0 10 7.5 10 7.5 0
У 7.5 0 10 3.724 3.6;7.5 10 1.6 0
Ф 9 2.8 8 H 2.8 2.4 6.2 2.4 H 6.2 8 2.8 8;4.5 0 4.5 10
Ц 8 0 10 0 0 8 0 8 -2;6.8 0 6.8 10
Ч 7 0 10 0 6.8 Q 2.5 4.3 7 4.3;7 0 7 10
Ш 9 0 10 0 0 9 0 9 10;4.5 0 4.5 10
Щ 10.2 0 10 0 0 10.2 0 10.2 -2;4.5 0 4.5 10;9 0 9 10
Ъ 8 0 10 1.8 10 1.8 0 5.2 0 H 5.2 5.6 1.8 5.6
Ы 8 0 10 0 0 3 0 H 3 5.6 0 5.6;8 0 8 10
Ь 6.7 0 10 0 0 3.9 0 H 3.9 5.6 0 5.6
Э 8 A 4 6 4 150 0 A 4 4 4 0 -150;8 5 3 5
Ю 11 0 0 0 10;0 5 2.4 5;7.7 0 5.7 0 q 2.4 3.3 2.4 6.7 q 5.7 10 7.7 10 q 11 6.7 11 3.3 q 7.7 0
Я 7 7 0 7 10 2.7 10 H 2.7 4.6 7 4.6;3.5 4.6 0 0
б 6 6 3 H 0 3 H 6 3;0 3 0 5 q 4.5 9.5 5.6 9.5
в 5 0 0 0 7 3 7 h 3 3.8;0 3.8 3.1 3.8 h 3.1 0 0 0
г 4.6 0 0 0 7 4.6 7
д 6.6 0 -1.8 0 0 6.6 0 6.6 -1.8;1 0 1.8 7 5.6 7 5.6 0
ж 7.4 0 0 7.4 7;0 7 7.4 0;3.7 0 3.7 7
з 3.9 A 2.1 5.3 1.7 155 -90 A 2.1 1.8 1.8 90 -155
и 5.6 0 7 0 0 5.6 7 5.6 0
к 5 0 0 0 7;4.8 7 0 3;1.5 4.25 5 0
л 5.2 0 0 1.6 7 5.2 7 5.2 0
м 6.8 0 0 0 7 3.4 1.8 6.8 7 6.8 0
н 5.6 0 0 0 7;5.6 0 5.6 7;0 3.6 5.6 3.6
п 5.6 0 0 0 7 5.6 7 5.6 0
т 5.6 0 7 5.6 7;2.8 0 2.8 7
ф 7.8 2.9 6.4 H 2.9 0.6 4.9 0.6 H 4.9 6.4 2.9 6.4;3.9 -3 3.9 10
ц 6.6 0 7 0 0 6.6 0 6.6 -1.8;5.6 0 5.6 7
ч 5.4 0 7 0 5 Q 2 3 5.4 3;5.4 0 5.4 7
ш 7.6 0 7 0 0 7.6 0 7.6 7;3.8 0 3.8 7
щ 8.6 0 7 0 0 8.6 0 8.6 -1.8;3.8 0 3.8 7;7.6 0 7.6 7
ъ 5.95 0 7 1.5 7 1.5 0 4 0 H 4 3.9 1.5 3.9
ы 6.2 0 7 0 0 2.5 0 H 2.5 3.9 0 3.9;6.2 0 6.2 7
ь 5 0 7 0 0 3.05 0 H 3.05 3.9 0 3.9
э 6 A 3 4 3 140 0 A 3 3 3 0 -140;6 3.5 2.2 3.5
ю 7.2 0 0 0 7;0 3.5 1.8 3.5;7.2 2.7 7.2 4.3 H 1.8 4.3 1.8 2.7 H 7.2 2.7
я 5 5 0 5 7 2 7 H 2 3.2 5 3.2;2.6 3.2 0 0
ß 5.6 0 0 0 7.7 h 4.6 7.7 q 2.3 5.4 2.9 5.4 h 2.9 0 1.6 0
0 6.4 6.4 3.2 6.4 6.8 H 0 6.8 0 3.2 H 6.4 3.2
1 2.6 0 7.6 2.6 10 2.6 0
2 6 A 3 7 3 160 -40 0 0 6 0
3 5.4 A 2.8 7.6 2.4 155 -90 A 2.8 2.6 2.6 90 -155
4 6.4 4.6 0 4.6 10 0 3 6.4 3
5 5.9 5.6 10 1 10 A 2.8 3.1 3.1 135 -155
6 6 6 3 H 0 3 H 6 3;0 3 0 5.5 q 4.5 10 5 10
7 6 0 10 6 10 1.8 0
8 5.6 2.8 5.2 H 2.8 10 H 2.8 5.2 H 2.8 0 H 2.8 5.2
9 6 6 7 H 0 7 H 6 7;6 7 6 4.5 q 1.5 0 1 0
. 0 0 0
, 0.6 0.6 0.2 0 -1.8
: 0 0 0;0 5.4
; 0.6 0.6 0.2 0 -1.8;0.6 5.4
! 0 0 10 0 3;0 0
? 5.4 0 7.3 h 5.4 7.3 q 2.7 4.6 2.7 3;2.7 0
-­ 3.4 0 4 3.4 4
–− 5.5 0 4 5.5 4
— 9 0 4 9 4
_ 7 0 -1.5 7 -1.5
+ 6 0 4 6 4;3 1 3 7
= 6 0 5.4 6 5.4;0 2.6 6 2.6
* 5 2.5 5 2.5 10;0.335 6.25 4.665 8.75;0.335 8.75 4.665 6.25
× 5 0 1.5 5 6.5;0 6.5 5 1.5
/ 5 0 -1 5 11
\\ 5 0 11 5 -1
| 0 0 -2 0 11
( 2.2 A 10.7 4.5 10.7 217.4 142.6
) 2.2 A -8.5 4.5 10.7 -37.4 37.4
[ 2.2 2.2 -2 0 -2 0 11 2.2 11
] 2.2 0 -2 2.2 -2 2.2 11 0 11
{ 3.2 3.2 -2 2.7 -2 q 1.4 -0.7 1.4 3.2 Q 0.1 4.5 Q 1.4 5.8 1.4 9.7 q 2.7 11 3.2 11
} 3.2 0 -2 0.5 -2 Q 1.8 -0.7 1.8 3.2 q 3.1 4.5 q 1.8 5.8 1.8 9.7 Q 0.5 11 0 11
< 5 5 7 0 4 5 1
> 5 0 7 5 4 0 1
\"“”„″ 2 0 10 0 7.6;2 10 2 7.6
'’‘′ 0 0 10 0 7.6
« 5 2.4 6.4 0 4 2.4 1.6;5 6.4 2.6 4 5 1.6
» 5 0 6.4 2.4 4 0 1.6;2.6 6.4 5 4 2.6 1.6
@ 10 7 4.5 H 3 4.5 H 7 4.5;7 6.5 7 4 H 10 4 10 4.5 A 5 4.5 5 0 300
# 7 0 3 7 3;0 7 7 7;1.6 0 2.8 10;4.2 0 5.4 10
% 8 1 0 7 10;3 8.4 H 0 8.4 H 3 8.4;8 1.6 H 5 1.6 H 8 1.6
& 6.7 6.375 0 A 2.8 8.1 2 -143.1301023542 -418.7829675980 A 2.6 2.6 2.6 121.2170324020 270 3 0 Q 6.6 3.6
° 3 3 8.5 H 0 8.5 H 3 8.5
№ 13.5 0 0 0 10 7 0 7 10;13.5 6 H 9.9 6 H 13.5 6;9.9 2.6 13.5 2.6
€ 7.4 A 4.5 6 3.5 36 180 A 4.5 4 3.5 180 324;0 5.8 5.4 5.8;0 4.2 5.4 4.2
· 0 0 4
";

/// letters with marks over them: the letter, the mark
const MARKED: &str = "ЁЕ: ёе: ЙИ~ йи~ ÄA: ÖO: ÜU: äa: öo: üu: ЇI:";

/// a drawn letter: how wide it is, its middle lines
#[derive(Clone, Debug)]
pub(crate) struct Letter {
    pub wide: f64,
    pub strokes: Vec<Drawn2>,
}

/// the centre of the arc from a to b that turns by t (radians, left above 0)
fn centre(a: P2, b: P2, t: f64) -> P2 {
    let (d, m) = ([b[0] - a[0], b[1] - a[1]], [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
    let k = 0.5 / (t / 2.0).tan();
    [m[0] - d[1] * k, m[1] + d[0] * k]
}

fn stroke(text: &str) -> Option<Drawn2> {
    let w: Vec<&str> = text.split_whitespace().collect();
    let n = |i: usize| w.get(i).and_then(|x| x.parse::<f64>().ok());
    // centre, turn, where it begins and ends
    let about = |i: usize| {
        let (c, r, a, b) = ([n(i)?, n(i + 1)?], n(i + 2)?, n(i + 3)?, n(i + 4)?);
        let p = |t: f64| { let t = t.to_radians(); [c[0] + r * t.cos(), c[1] + r * t.sin()] };
        Some((c, b - a, p(a), p(b)))
    };
    let begins = w.first() == Some(&"A");
    let start = if begins { about(1)?.2 } else { [n(0)?, n(1)?] };
    let (mut sides, mut at, mut i) = (vec![], start, if begins { 0 } else { 2 });
    while i < w.len() {
        if w[i] == "A" {
            let (center, turn, from, to) = about(i + 1)?;
            // (the arc begins where the stroke is: rounding of the angles is no piece)
            if (from[0] - at[0]).hypot(from[1] - at[1]) > 1e-6 * CAPITAL {
                sides.push(Side::Line(from));
            }
            sides.push(Side::Arc { to, center, ccw: turn > 0.0 });
            at = to;
            i += 6;
            continue;
        }
        let turn = match w[i] { "H" => 180.0, "h" => -180.0, "Q" => 90.0, "q" => -90.0, _ => 0.0 };
        if turn == 0.0 {
            let to = [n(i)?, n(i + 1)?];
            if (to[0] - at[0]).hypot(to[1] - at[1]) > 1e-6 * CAPITAL {
                sides.push(Side::Line(to));
                at = to;
            }
            i += 2;
            continue;
        }
        let to = [n(i + 1)?, n(i + 2)?];
        sides.push(Side::Arc { to, center: centre(at, to, f64::to_radians(turn)), ccw: turn > 0.0 });
        at = to;
        i += 3;
    }
    let closed = !sides.is_empty() && at == start;
    Some(Drawn2 { start, sides, closed })
}

fn marks(kind: char, wide: f64, high: f64) -> Vec<Drawn2> {
    let m = wide / 2.0;
    let list = match kind {
        ':' => format!("{} {high};{} {high}", m - 1.4, m + 1.4),
        _ => format!("{} {} H {} {}", m - 1.5, high + 0.6, m + 1.5, high + 0.6),
    };
    list.split(';').filter_map(stroke).collect()
}

fn table() -> &'static HashMap<char, Letter> {
    static TABLE: OnceLock<HashMap<char, Letter>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut all = HashMap::new();
        for l in LETTERS.lines() {
            let mut w = l.splitn(3, ' ');
            let (Some(names), Some(wide), Some(rest)) = (w.next(), w.next().and_then(|x| x.parse::<f64>().ok()), w.next()) else { continue };
            let strokes: Vec<Drawn2> = rest.split(';').filter_map(stroke).collect();
            names.chars().for_each(|c| { all.insert(c, Letter { wide, strokes: strokes.clone() }); });
        }
        for m in MARKED.split(' ') {
            let c: Vec<char> = m.chars().collect();
            if let [new, of, kind] = c[..] {
                if let Some(mut l) = all.get(&of).cloned() {
                    let high = if of.is_uppercase() { CAPITAL + 2.0 } else { 9.4 };
                    l.strokes.extend(marks(kind, l.wide, high));
                    all.insert(new, l);
                }
            }
        }
        all
    })
}

/// every letter that is there
pub(crate) fn letters() -> Vec<char> {
    let mut v: Vec<char> = table().keys().copied().collect();
    v.sort_unstable();
    v
}

/// how a text is laid out, in mm
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pen {
    /// of a capital, from middle line to middle line of its strokes
    pub height: f64,
    pub stroke: f64,
    /// between the outlines of two letters
    pub gap: f64,
}

fn moved(d: &Drawn2, k: f64, by: P2) -> Drawn2 {
    let p = |q: P2| [q[0] * k + by[0], q[1] * k + by[1]];
    Drawn2 { start: p(d.start), closed: d.closed, sides: d.sides.iter().map(|s| match s {
        Side::Line(q) => Side::Line(p(*q)),
        Side::Arc { to, center, ccw } => Side::Arc { to: p(*to), center: p(*center), ccw: *ccw },
        s => s.clone(),
    }).collect() }
}

/// the middle lines of a text whose first line stands on y = 0 and whose outline begins at x = 0, line by line; and how wide every line
/// is with its strokes. Err: the letters that are not there
pub(crate) fn laid(text: &str, pen: &Pen) -> Result<Vec<(Vec<Drawn2>, f64)>, Vec<char>> {
    let k = pen.height / CAPITAL;
    let missing: Vec<char> = { let mut v: Vec<char> = text.chars().filter(|c| !matches!(c, ' ' | '\u{a0}' | '\n') && !table().contains_key(c)).collect(); v.sort_unstable(); v.dedup(); v };
    if !missing.is_empty() {
        return Err(missing);
    }
    Ok(text.split('\n').enumerate().map(|(n, line)| {
        let (mut x, mut out, mut end) = (0.0, vec![], 0.0f64);
        for c in line.chars() {
            match table().get(&c) {
                Some(l) => {
                    out.extend(l.strokes.iter().map(|s| moved(s, k, [x + pen.stroke / 2.0, -(n as f64) * LINE * pen.height])));
                    x += l.wide * k + pen.stroke;
                    end = x;
                    x += pen.gap;
                }
                None => x += 0.4 * pen.height,
            }
        }
        (out, end)
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_is_drawn_well() {
        assert_eq!(table().len(), LETTERS.lines().map(|l| l.split(' ').next().unwrap().chars().count()).sum::<usize>() + MARKED.split(' ').count());
        for l in LETTERS.lines() {
            for s in l.splitn(3, ' ').nth(2).unwrap().split(';') {
                let d = stroke(s).unwrap_or_else(|| panic!("{l}: {s}"));
                let mut p = d.start;
                for x in &d.sides {
                    if let Side::Arc { to, center: c, .. } = x {
                        let (r, q) = ((p[0] - c[0]).hypot(p[1] - c[1]), (to[0] - c[0]).hypot(to[1] - c[1]));
                        assert!((r - q).abs() < 1e-9 && r > 0.9, "{l}: {r} {q}");
                    }
                    p = match x { Side::Line(q) | Side::Arc { to: q, .. } => *q, _ => unreachable!() };
                }
                // within its width, between the deepest and the highest line
                let mut q = vec![d.start];
                q.extend(d.sides.iter().map(|x| match x { Side::Line(q) | Side::Arc { to: q, .. } => *q, _ => unreachable!() }));
                let wide: f64 = l.split(' ').nth(1).unwrap().parse().unwrap();
                assert!(q.iter().all(|q| q[0] > -0.02 && q[0] < wide + 0.02 && q[1] > -3.01 && q[1] < 11.01), "{l}: {q:?}");
            }
        }
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,:;!?-+=()/\"'АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюяÄÖÜäöüß".chars() {
            assert!(table().contains_key(&c), "{c}");
        }
    }

    #[test]
    fn a_text_is_laid_out() {
        let pen = Pen { height: 10.0, stroke: 1.0, gap: 2.0 };
        let t = laid("II\nI I", &pen).unwrap();
        assert_eq!((t.len(), t[0].1, t[1].1), (2, 4.0, 8.0));
        assert_eq!((t[0].0[1].start, t[1].0[1].start), ([3.5, 0.0], [7.5, -17.0]));
        assert_eq!(laid("A\u{4e2d}B", &pen).unwrap_err(), ['\u{4e2d}']);
    }
}
