// the contact sheets of the icons: every picture with its name, the variants of one thing side
// by side, at 32 and 64 pixels, in their colours (the roles of icons_roles.txt), as .ppm pages
// (dark theme, light theme, and black on white for a printout: every role black).
// Script word:  icons sheet <folder>   (the pages are <folder>/icons-<theme>-<n>.ppm)
use crate::app::App;
use crate::icons;
use crate::view::{Canvas, CHAR_W};

const PAGE_W: usize = 1600;
const PAGE_H: usize = 1200;
const LABEL_W: f64 = 190.0;
const COL_W: f64 = 74.0;
const ROW_H: f64 = 124.0;
const HEAD_H: f64 = 22.0;
/// things in a row of the page (two of them side by side)
const ACROSS: usize = 2;

struct Colors {
    back: u32,
    text: u32,
    pal: crate::icons_paint::Palette,
    frame: u32,
}

/// the variants of a thing: the id, then id.a, id.b ... as far as they exist
pub(crate) fn variants(id: &str) -> Vec<String> {
    let mut v = vec![id.to_string()];
    for l in 'a'..='z' {
        let n = format!("{id}.{l}");
        if icons::known(&n) {
            v.push(n);
        } else {
            break;
        }
    }
    v
}

enum Item {
    Head(String),
    Thing(String),
}

fn items() -> Vec<Item> {
    let mut v = vec![];
    for (group, ids) in &crate::icons_set::set().groups {
        v.push(Item::Head(group.to_string()));
        for id in ids {
            v.push(Item::Thing(id.to_string()));
        }
    }
    v
}

fn page(app: &App, c: &Colors, list: &[&Item]) -> Canvas {
    let mut cv = Canvas::new(PAGE_W, PAGE_H, app.look_for_sheet());
    cv.rect(0.0, 0.0, PAGE_W as f64, PAGE_H as f64, c.back);
    let (mut x, mut y, mut k) = (8.0, 6.0, 0);
    for item in list {
        match item {
            Item::Head(g) => {
                if k != 0 {
                    k = 0;
                    x = 8.0;
                    y += ROW_H;
                }
                cv.rect(x, y + 2.0, PAGE_W as f64 - 16.0, 1.0, c.text);
                cv.letters(x as isize, y as isize + 5, &format!("== {g}"), c.text);
                y += HEAD_H;
            }
            Item::Thing(id) => {
                let vs = variants(id);
                cv.letters(x as isize, y as isize + 2, &id.chars().take(((LABEL_W - 6.0) as usize) / CHAR_W).collect::<String>(), c.text);
                cv.letters(x as isize, y as isize + 20, &format!("{} variants", vs.len()), c.frame);
                for (n, v) in vs.iter().enumerate() {
                    let cx = x + LABEL_W + n as f64 * COL_W;
                    let suffix = v.strip_prefix(id.as_str()).unwrap_or("");
                    cv.letters(cx as isize + 2, y as isize + 2, if suffix.is_empty() { "use" } else { &suffix[1..] }, c.text);
                    for (ox, oy, s) in [(0.0, 20.0, 32.0), (0.0, 56.0, 64.0)] {
                        // the frame of the box of 24 units, then the picture
                        let (bx, by) = (cx + ox, y + oy);
                        for (fx, fy, fw, fh) in [(bx, by, s, 1.0), (bx, by + s - 1.0, s, 1.0), (bx, by, 1.0, s), (bx + s - 1.0, by, 1.0, s)] {
                            cv.rect(fx, fy, fw, fh, c.frame);
                        }
                        icons::draw_in(&mut cv, v, bx, by, s, &c.pal);
                    }
                }
                k += 1;
                if k == ACROSS {
                    k = 0;
                    x = 8.0;
                    y += ROW_H;
                } else {
                    x = PAGE_W as f64 / 2.0 + 4.0;
                }
            }
        }
    }
    cv
}

/// the things of each page: pages are cut by the height
fn pages() -> Vec<Vec<Item>> {
    let mut out: Vec<Vec<Item>> = vec![vec![]];
    let (mut y, mut k) = (6.0, 0);
    for it in items() {
        let need = match &it {
            Item::Head(_) => (if k != 0 { ROW_H } else { 0.0 }) + HEAD_H + ROW_H,
            Item::Thing(_) => if k == 0 { ROW_H } else { 0.0 },
        };
        if y + need > PAGE_H as f64 - 4.0 {
            out.push(vec![]);
            y = 6.0;
            k = 0;
            // a thing that opens a page without its group gets the group name again
        }
        match &it {
            Item::Head(_) => {
                if k != 0 {
                    y += ROW_H;
                    k = 0;
                }
                y += HEAD_H;
            }
            Item::Thing(_) => {
                k += 1;
                if k == ACROSS {
                    k = 0;
                    y += ROW_H;
                }
            }
        }
        out.last_mut().unwrap().push(it);
    }
    out.retain(|p| !p.is_empty());
    out
}

fn ppm(cv: &Canvas) -> Vec<u8> {
    let mut px = vec![0u32; cv.w * cv.h];
    crate::soft::paint(cv, &mut px);
    let mut out = format!("P6 {} {} 255\n", cv.w, cv.h).into_bytes();
    px.iter().for_each(|p| out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
    out
}

/// writes all pages into the folder; returns the file names
pub(crate) fn write_all(app: &mut App, dir: &str) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let was = app.set.s("view.theme").to_string();
    let list = pages();
    let mut names = vec![];
    for theme in ["dark", "light", "bw"] {
        let c = if theme == "bw" {
            Colors { back: 0xffffff, text: 0x000000, pal: crate::icons_paint::Palette::print(), frame: 0xcccccc }
        } else {
            app.set.put_quiet("view.theme", theme);
            Colors { back: app.col("panel"), text: app.col("text"), pal: app.palette(app.col("panel")), frame: app.col("button") }
        };
        for (n, p) in list.iter().enumerate() {
            let refs: Vec<&Item> = p.iter().collect();
            let cv = page(app, &c, &refs);
            let file = format!("{dir}/icons-{theme}-{:02}.ppm", n + 1);
            std::fs::write(&file, ppm(&cv)).map_err(|e| e.to_string())?;
            names.push(file);
        }
    }
    app.set.put_quiet("view.theme", &was);
    Ok(names)
}
