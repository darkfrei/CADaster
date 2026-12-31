// the ground of the 3D view: the gradient of the theme through three colors
use crate::app::App;
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1200 800; {cmds}")).unwrap();
    a
}

/// the colour near the right border just below the ribbon, in the middle of the view and at its bottom (8 pixels of the dither
/// averaged), each brought back by the little the gradient has run at its row
fn three(a: &App) -> [[f64; 3]; 3] {
    let c = a.frame();
    let mut px = vec![0; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    let (top, bottom) = (a.bar_h() as usize, c.h - gn!(window.hints) as usize);
    let g = a.ground();
    // (the first rows lie in the shade of the ribbon's lower edge)
    [(top + 8, 0.0), ((top + bottom) / 2, f64::from(g.middle as f32)), (bottom - 1, 1.0)].map(|(y, stop)| {
        let run = if g.single().is_some() || g.rows.is_none() { [0.0; 3] } else {
            let (here, there) = (g.at(g.place(0.0, y as f64 + 0.5, 1.0, 1.0)), g.at(stop));
            [0, 1, 2].map(|i| f64::from(here[i] - there[i]) * 255.0)
        };
        [0, 1, 2].map(|k| (0..8).map(|i| (px[y * c.w + c.w - 1 - i] >> (16 - 8 * k) & 255) as f64).sum::<f64>() / 8.0 - run[k])
    })
}

fn close(seen: [[f64; 3]; 3], want: [u32; 3]) {
    for (s, w) in seen.iter().zip(want) {
        let w = [16, 8, 0].map(|k| (w >> k & 255) as f64);
        assert!((0..3).all(|i| (s[i] - w[i]).abs() < 1.5), "{seen:?}: {s:?} is not {w:?}");
    }
}

#[test]
fn the_view_runs_from_the_top_colour_through_the_middle_one_to_the_bottom_one() {
    close(three(&app("")), [0x1e293b, 0x13222c, 0x0b1117]);
    close(three(&app("set view.theme light")), [0xe1e8f2, 0xf4f6f9, 0xe3e7ed]);
    // off: one colour, and the setting of before says which
    close(three(&app("set look.ground_gradient off")), [0x0e1118; 3]);
    close(three(&app("set look.ground_gradient off; set colors.background #304050")), [0x304050; 3]);
    // a background set by hand wins as it did
    close(three(&app("set view.background #202020")), [0x202020; 3]);
    // the place of the middle colour
    let a = app("set look.ground_middle_at 1");
    assert_eq!(a.ground().middle, 1.0);
    assert!(a.ground().at(0.5) != app("").ground().at(0.5));
    // the three colours are settings of their own
    close(three(&app("set colors.ground_top #400000; set colors.ground_middle #004000; set colors.ground_bottom #000040")), [0x400000, 0x004000, 0x000040]);
}

#[test]
fn a_picture_does_not_get_the_ground_of_the_view() {
    let dir = std::env::temp_dir().join(format!("cadaster-ground-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let made = |name: &str, first: &str| {
        let file = dir.join(name);
        let mut a = app(&format!("{first}; rect from 0 0 to 40 30; extrude height 10"));
        assert!(a.run(&format!("picture file \"{}\" size 120", file.display())), "{}", a.note);
        std::fs::read(file).unwrap()
    };
    let on = made("on.png", "set look.ground_gradient on");
    assert_eq!(on, made("off.png", "set look.ground_gradient off"));
    assert_eq!(on, made("other.png", "set colors.ground_top #ff0000"));
    std::fs::remove_dir_all(&dir).unwrap();
}
