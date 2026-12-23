// COLOURS in an exported STEP file. The kernel writes the shapes; this adds the presentation
// entities of ISO 10303-46 to its text: a STYLED_ITEM with a COLOUR_RGB for the solid and one
// for every face that has a colour of its own, the chain the kernel's reader reads back.
use crate::library::Library;
use crate::project::Project;
use crate::settings::Settings;
use std::fmt::Write;

/// the colours the program shows for a part: the body's (the person's own, else its material's,
/// else the file's; a part of a library: the colour of such parts; None: a colour of the palette,
/// which is not written) and those of single
/// faces, which count only while the person gave the part neither a colour nor a material
fn colours<'a>(p: &'a Project, row: usize, lib: &Library, set: &Settings) -> (Option<u32>, &'a [Option<u32>]) {
    let Some(d) = p.doc_at(row) else { return (None, &[]) };
    let words = p.words_of(row);
    let body = body_colour(p, row, lib, set);
    let faces = match (words.color, &words.material, d.part.as_ref().and_then(|p| p.read.as_ref())) {
        (None, None, Some(r)) => r.paint.as_slice(),
        _ => &[],
    };
    (body, faces)
}

/// the colour of the part of a row: its own, else that of its library, its material or its file; None: one of the palette.
/// Parts on one body that would look alike (a bolt 8.8 and one of A2-70) are lighter or darker by turns (setting
/// parts.shades)
pub(crate) fn body_colour(p: &Project, row: usize, lib: &Library, set: &Settings) -> Option<u32> {
    let (d, words) = (p.doc_at(row)?, p.words_of(row));
    let of_material = || words.material.as_ref().and_then(|m| lib.material(m)).map(|m| m.color);
    let plain = words.color.or_else(|| crate::addons::library::colour_of(d, set)).or_else(of_material).or_else(|| d.read.as_ref().and_then(|r| r.colour()))?;
    Some(shaded(plain, if set.s("parts.shades").trim() == "off" { 0 } else { p.shade_of(row) }))
}

/// the n-th shade of a colour: 0 itself, then darker, lighter, darker still ...
pub(crate) fn shaded(c: u32, n: usize) -> u32 {
    if n == 0 {
        return c;
    }
    let k = (0.22 * n.div_ceil(2) as f64).min(0.66);
    let goal = if n % 2 == 1 { 0.0 } else { 255.0 };
    [16, 8, 0].iter().fold(0, |out, s| out | ((((c >> s) & 255) as f64 * (1.0 - k) + goal * k).round() as u32) << s)
}

/// the STEP text of the body of the part of a row under this name, with its colours; None: no body
pub(crate) fn step_text(p: &Project, row: usize, lib: &Library, set: &Settings, name: &str) -> Option<String> {
    let text = p.doc_at(row)?.part.as_ref()?.step_text(name);
    let (body, faces) = colours(p, row, lib, set);
    Some(painted(&text, body, faces))
}

/// the text of a file with one part, as the kernel writes it, with these colours added. The
/// ADVANCED_FACE lines of such a file stand in the order of the faces of the body.
pub(crate) fn painted(text: &str, body: Option<u32>, faces: &[Option<u32>]) -> String {
    if body.is_none() && faces.iter().all(Option::is_none) {
        return text.to_string();
    }
    let (mut last, mut solids, mut context) = (0, vec![], None);
    let mut face_ids = vec![];
    for line in text.lines() {
        let Some((n, what)) = line.strip_prefix('#').and_then(|l| l.split_once('=')) else { continue };
        let Ok(n) = n.parse::<usize>() else { continue };
        last = last.max(n);
        if what.starts_with("MANIFOLD_SOLID_BREP(") || what.starts_with("BREP_WITH_VOIDS(") {
            solids.push(n);
        } else if what.starts_with("ADVANCED_FACE(") {
            face_ids.push(n);
        } else if what.contains("GEOMETRIC_REPRESENTATION_CONTEXT(") {
            context = Some(n);
        }
    }
    let (Some(&solid), Some(context), Some(end)) = (solids.first(), context, text.rfind("ENDSEC;")) else { return text.to_string() };
    let mut out = Added { next: last, lines: String::new(), styles: vec![] };
    let mut items = vec![];
    let whole = body.map(|c| {
        let style = out.style(c);
        let item = out.add(&format!("STYLED_ITEM('color',(#{style}),#{solid})"));
        items.push(item);
        // a part of several bodies: all of them (only the first can have faces of other colours)
        for s in &solids[1..] {
            let more = out.add(&format!("STYLED_ITEM('color',(#{style}),#{s})"));
            items.push(more);
        }
        item
    });
    for (id, colour) in face_ids.iter().zip(faces) {
        let Some(c) = colour.filter(|c| Some(*c) != body) else { continue };
        let style = out.style(c);
        items.push(match whole {
            Some(under) => out.add(&format!("OVER_RIDING_STYLED_ITEM('overriding color',(#{style}),#{id},#{under})")),
            None => out.add(&format!("STYLED_ITEM('color',(#{style}),#{id})")),
        });
    }
    if !items.is_empty() {
        let list: Vec<String> = items.iter().map(|i| format!("#{i}")).collect();
        out.add(&format!("MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION('',({}),#{context})", list.join(",")));
    }
    format!("{}{}{}", &text[..end], out.lines, &text[end..])
}

struct Added {
    next: usize,
    lines: String,
    /// the style of a colour that is written already
    styles: Vec<(u32, usize)>,
}

impl Added {
    fn add(&mut self, what: &str) -> usize {
        self.next += 1;
        let _ = writeln!(self.lines, "#{}={what};", self.next);
        self.next
    }

    // the style assignment of a colour #rrggbb
    fn style(&mut self, colour: u32) -> usize {
        if let Some(s) = self.styles.iter().find(|s| s.0 == colour) {
            return s.1;
        }
        let part = |shift: u32| format!("{:?}", ((colour >> shift) & 255) as f64 / 255.0);
        let rgb = self.add(&format!("COLOUR_RGB('',{},{},{})", part(16), part(8), part(0)));
        let fill_colour = self.add(&format!("FILL_AREA_STYLE_COLOUR('',#{rgb})"));
        let fill = self.add(&format!("FILL_AREA_STYLE('',(#{fill_colour}))"));
        let area = self.add(&format!("SURFACE_STYLE_FILL_AREA(#{fill})"));
        let side = self.add(&format!("SURFACE_SIDE_STYLE('',(#{area}))"));
        let usage = self.add(&format!("SURFACE_STYLE_USAGE(.BOTH.,#{side})"));
        let style = self.add(&format!("PRESENTATION_STYLE_ASSIGNMENT((#{usage}))"));
        self.styles.push((colour, style));
        style
    }
}

#[cfg(test)]
mod tests;
