// one STEP file for an assembly: every part once, every use of it with its place.
// The kernel writes the file of one part; here those files are put together as text:
// the numbers of each part file are shifted, and the assembly entities of STEP (a product
// per assembly, NEXT_ASSEMBLY_USAGE_OCCURRENCE per use, a placement per use) are added.
// An instance is a second use of the same part, so it stays an instance in the file.
use crate::library::Library;
use crate::settings::Settings;
use crate::project::{apply, Kind, Pose, Project, Turn};

/// what an assembly or a part is in the file: product definition, representation, and the
/// placement in that representation that a use of it is moved from (STEP wants the first
/// item of a transformation to lie in the representation of the component)
type Made = (usize, usize, usize);

struct Out {
    lines: Vec<String>,
    next: usize,
    /// shared by all: application context, product context, definition context, units context
    ctx: [usize; 4],
    /// for every part row that is in the file: its product definition, its representation
    /// and the placement inside that representation the part is measured from
    parts: Vec<((usize, usize), Made)>,
    /// rows that are not written: the tools (setting export.tools)
    without: Vec<usize>,
    /// the row whose name was given; None: the whole project
    asked: Option<usize>,
}

// where a use of a part stands in its assembly: the place of the row, and for a body
// also the plane it was built on (the part file is written as seen from that plane)
fn pose(p: &Project, c: usize) -> (Turn, [f64; 3]) {
    let (t, s) = (p.nodes[c].turn, p.nodes[c].shift);
    let Kind::Part(d) = &p.nodes[p.owner(c)].kind else { return (t, s) };
    let Some(f) = d.part.as_ref().map(|b| b.base) else { return (t, s) };
    let plane: Turn = [0, 1, 2].map(|i| [f.u[i], f.v[i], f.n[i]]);
    let o = apply(&t, f.o);
    (crate::project::mul(&t, &plane), [o[0] + s[0], o[1] + s[1], o[2] + s[2]])
}

impl Out {
    fn add(&mut self, text: String) -> usize {
        self.next += 1;
        self.lines.push(format!("#{}={text};", self.next));
        self.next
    }
}

// the number of the first line of a part file that starts with this entity name
fn find(lines: &[(usize, &str)], name: &str) -> Option<usize> {
    lines.iter().find(|(_, body)| body.trim_start().trim_start_matches('(').trim_start().starts_with(name)).map(|l| l.0)
}

fn quote(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii() && *c != '\'' && *c != '\\').collect()
}

// the lines of a part file with all numbers moved up; gives product definition and representation
fn part(out: &mut Out, text: &str, name: &str) -> Result<Made, String> {
    let data = text.split("DATA;").nth(1).and_then(|d| d.split("ENDSEC;").next()).ok_or("a part file has no DATA section")?;
    let mut lines = vec![];
    for l in data.lines().map(str::trim).filter(|l| l.starts_with('#')) {
        let (n, body) = l[1..].split_once('=').ok_or("a line of a part file has no =")?;
        lines.push((n.trim().parse::<usize>().map_err(|_| "a line of a part file has no number")?, body.trim_end_matches(';')));
    }
    let off = out.next;
    let moved = |body: &str| {
        let mut s = String::new();
        let mut chars = body.chars().peekable();
        let mut quoted = false;
        while let Some(c) = chars.next() {
            if c == '\'' {
                quoted = !quoted;
            }
            s.push(c);
            if c == '#' && !quoted {
                let mut n = 0usize;
                while let Some(d) = chars.peek().and_then(|d| d.to_digit(10)) {
                    n = n * 10 + d as usize;
                    chars.next();
                }
                s.push_str(&(n + off).to_string());
            }
        }
        s
    };
    let need = |what: &str| find(&lines, what).ok_or(format!("a part file has no {what}"));
    let (pd, rep, product) = (need("PRODUCT_DEFINITION(")?, need("ADVANCED_BREP_SHAPE_REPRESENTATION")?, need("PRODUCT(")?);
    // the placement among the items of the representation
    let rep_body = lines.iter().find(|l| l.0 == rep).map_or("", |l| l.1);
    let listed: Vec<usize> = rep_body.split('#').skip(1).filter_map(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()).collect();
    let origin = listed
        .iter()
        .copied()
        .find(|n| lines.iter().any(|l| l.0 == *n && l.1.trim_start().starts_with("AXIS2_PLACEMENT_3D")))
        .ok_or("the representation of a part file has no placement")?;
    if out.ctx == [0; 4] {
        out.ctx = [need("APPLICATION_CONTEXT")? + off, need("PRODUCT_CONTEXT")? + off, need("PRODUCT_DEFINITION_CONTEXT")? + off, need("GEOMETRIC_REPRESENTATION_CONTEXT")? + off];
    }
    let mut top = off;
    for (n, body) in &lines {
        let mut body = moved(body);
        if *n == product {
            // the part has the name it has in the tree now
            let rest = body.splitn(5, '\'').nth(4).unwrap_or("").to_string();
            body = format!("PRODUCT('{0}','{0}'{rest}", quote(name));
        }
        out.lines.push(format!("#{}={body};", n + off));
        top = top.max(n + off);
    }
    out.next = top;
    Ok((pd + off, rep + off, origin + off))
}

fn num(v: f64) -> String {
    let s = format!("{v:?}");
    if s.contains('.') || s.contains('e') || s.contains('E') { s.replace('e', "E") } else { format!("{s}.") }
}

fn placement(out: &mut Out, turn: &Turn, shift: [f64; 3]) -> usize {
    let (x, z) = (apply(turn, [1.0, 0.0, 0.0]), apply(turn, [0.0, 0.0, 1.0]));
    let o = out.add(format!("CARTESIAN_POINT('',({},{},{}))", num(shift[0]), num(shift[1]), num(shift[2])));
    let dz = out.add(format!("DIRECTION('',({},{},{}))", num(z[0]), num(z[1]), num(z[2])));
    let dx = out.add(format!("DIRECTION('',({},{},{}))", num(x[0]), num(x[1]), num(x[2])));
    out.add(format!("AXIS2_PLACEMENT_3D('',#{o},#{dz},#{dx})"))
}

// an assembly (None: the whole project) with all that lies in it; gives its product
// definition and representation, or None when nothing in it has a body
fn assembly(out: &mut Out, p: &Project, lib: &Library, set: &Settings, node: Option<usize>, name: &str, world: &Pose) -> Result<Option<Made>, String> {
    let mut uses = vec![];
    // only what is shown goes into the file: the finished thing, not the tools it was made
    // with (a hidden block, a hidden blank)
    let rows: Vec<usize> = (0..p.nodes.len()).filter(|c| p.nodes[*c].parent == node && (p.nodes[*c].shown || out.asked.is_some_and(|a| p.first_of(a, *c))) && !out.without.contains(c)).collect();
    for c in rows {
        let made = match &p.nodes[c].kind {
            Kind::Assembly | Kind::Array(_) => assembly(out, p, lib, set, Some(c), &p.nodes[c].name, &(crate::project::ID, [0.0; 3]))?,
            // (a reference is no part)
            Kind::Mesh(_) => None,
            // one product per PART: instances use it again, another part on the same body is a product of its own
            // (the execution written into its name: docs/spec-standard-parts-executions.md, to come)
            Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_) => {
                let src = p.leader(c);
                let key = p.item_of(c).map_or((1, src), |x| (0, x.number));
                match out.parts.iter().find(|x| x.0 == key) {
                    Some(x) => Some(x.1),
                    None => match crate::step_paint::step_text(p, src, lib, set, &p.nodes[src].name) {
                        Some(text) => {
                            let made = part(out, &text, &p.nodes[src].name)?;
                            out.parts.push((key, made));
                            Some(made)
                        }
                        None => None,
                    },
                }
            }
        };
        if let Some(m) = made {
            uses.push((c, m));
        }
    }
    if uses.is_empty() {
        return Ok(None);
    }
    let [_, pc, pdc, units] = out.ctx;
    let name = quote(name);
    let product = out.add(format!("PRODUCT('{name}','{name}','',(#{pc}))"));
    out.add(format!("PRODUCT_RELATED_PRODUCT_CATEGORY('part','',(#{product}))"));
    let formation = out.add(format!("PRODUCT_DEFINITION_FORMATION('','',#{product})"));
    let pd = out.add(format!("PRODUCT_DEFINITION('design','',#{formation},#{pdc})"));
    let shape = out.add(format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
    let home = placement(out, &crate::project::ID, [0.0; 3]);
    let places: Vec<usize> = uses
        .iter()
        .map(|(c, _)| {
            // the outermost assembly turns everything to the up axis of the file
            let (t, s) = pose(p, *c);
            let at = apply(&world.0, s);
            let at = if world.1 == [0.0; 3] { at } else { cadaster_kernel::space::add(at, world.1) };
            placement(out, &crate::project::mul(&world.0, &t), at)
        })
        .collect();
    let items: Vec<String> = std::iter::once(home).chain(places.iter().copied()).map(|n| format!("#{n}")).collect();
    let rep = out.add(format!("SHAPE_REPRESENTATION('{name}',({}),#{units})", items.join(",")));
    out.add(format!("SHAPE_DEFINITION_REPRESENTATION(#{shape},#{rep})"));
    for (n, ((c, (child_pd, child_rep, child_origin)), place)) in uses.iter().zip(&places).enumerate() {
        let used = quote(&p.nodes[*c].name);
        // from the placement of the component (item 1) to its place in this assembly (item 2)
        let moved = out.add(format!("ITEM_DEFINED_TRANSFORMATION('','',#{child_origin},#{place})"));
        let tie = out.add(format!("( REPRESENTATION_RELATIONSHIP('','',#{child_rep},#{rep}) REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{moved}) SHAPE_REPRESENTATION_RELATIONSHIP() )"));
        let usage = out.add(format!("NEXT_ASSEMBLY_USAGE_OCCURRENCE('{}','{used}','',#{pd},#{child_pd},$)", n + 1));
        let its = out.add(format!("PRODUCT_DEFINITION_SHAPE('','',#{usage})"));
        out.add(format!("CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{tie},#{its})"));
    }
    Ok(Some((pd, rep, home)))
}

/// the STEP text of the row of an assembly or an array, every body where it stands in the project, or of the whole project (None)
pub fn write(p: &Project, lib: &Library, set: &Settings, node: Option<usize>, name: &str, world: &Turn) -> Result<String, String> {
    let mut out = Out { lines: vec![], next: 0, ctx: [0; 4], parts: vec![], without: p.left_beside(node, if set.s("export.tools") == "on" { vec![] } else { p.tool_rows() }), asked: node };
    let stands = node.map_or((crate::project::ID, [0.0; 3]), |n| p.pose_of(n));
    assembly(&mut out, p, lib, set, node, name, &(crate::project::mul(world, &stands.0), if stands.1 == [0.0; 3] { stands.1 } else { apply(world, stands.1) }))?.ok_or("nothing to save: no body here yet (Extrude first)")?;
    let head = format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('cadaster assembly'),'2;1');\nFILE_NAME('{}.step','2000-01-01T00:00:00',('cadaster'),(''),'cadaster','cadaster','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n",
        quote(name)
    );
    Ok(format!("{head}{}\nENDSEC;\nEND-ISO-10303-21;\n", out.lines.join("\n")))
}

/// the STEP text of any row: a part or an instance alone, an assembly or an array with everything in it
pub(crate) fn of_row(app: &crate::app::App, node: usize) -> Result<String, String> {
    let (p, name) = (&app.project, &app.project.nodes[node].name);
    match p.doc_at(node) {
        Some(_) => crate::step_paint::step_text(p, node, &app.lib, &app.set, name).ok_or_else(|| format!("{name} has no body yet (Extrude first)")),
        None => write(p, &app.lib, &app.set, Some(node), name, &app.export_turn()),
    }
}
