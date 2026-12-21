// the supervisor's own check of trim.rs: after a cut the kernel must build the sheet and
// its own list of near pairs (folded_clashes, written by someone else) must give the gap
#[cfg(test)]
mod tests {
    use super::super::trim::{trim, Cut};
    use cadaster_kernel as kernel;

    fn walls(a: f64, b: f64, over: f64) -> (Vec<[f64; 2]>, Vec<kernel::Flange>) {
        let base = vec![[0.0, 0.0], [200.0, 0.0], [200.0, 100.0], [0.0, 100.0]];
        // side 0 (length 200) and side 1 (length 100): square ends that reach past the corner
        let w0 = kernel::Flange { side: 0, from: 3.0, to: 197.0, angle: a, radius: 2.0, outline: vec![[3.0, 0.0], [197.0, 0.0], [200.0 + over, 5.0], [200.0 + over, 40.0], [3.0, 40.0]], flanges: vec![] };
        let w1 = kernel::Flange { side: 1, from: 3.0, to: 97.0, angle: b, radius: 2.0, outline: vec![[3.0, 0.0], [97.0, 0.0], [97.0, 40.0], [-over, 40.0], [-over, 5.0]], flanges: vec![] };
        (base, vec![w0, w1])
    }

    #[test]
    fn trimmed_walls_stand_the_gap_apart_by_the_kernel_list() {
        let mut done_count = 0;
        for (a, b, over) in [(90.0, 90.0, 4.5), (60.0, 90.0, 6.0), (60.0, 70.0, 8.0), (75.0, 100.0, 5.0)] {
            for gap in [0.2, 1.0] {
                for (cut, name) in [(Cut::Both, "both"), (Cut::First, "first"), (Cut::Second, "second")] {
                    let (base, flanges) = walls(a, b, over);
                    if kernel::folded(&base, 2.0, &flanges).is_ok() {
                        println!("{a}/{b}: these walls do not collide, nothing to check");
                        continue;
                    }
                    // a refusal in plain words is a fair answer (a window would be needed ...)
                    let done = match trim(&base, 2.0, &flanges, &[0], &[1], gap, cut) {
                        Ok(d) => d,
                        Err(e) => {
                            println!("{a}/{b} {name} gap {gap}: refused: {e}");
                            continue;
                        }
                    };
                    done_count += 1;
                    kernel::folded(&done.base, 2.0, &done.flanges).unwrap_or_else(|e| panic!("{a}/{b} {name} gap {gap}: the kernel refuses {e:?}"));
                    let near = kernel::folded_clashes(&done.base, 2.0, &done.flanges, gap + 5.0).unwrap();
                    let pair = near.iter().find(|c| !c.first.bend && !c.second.bend && c.first.path.len() == 1 && c.second.path.len() == 1).expect("the two walls are near each other");
                    println!("{a}/{b} {name} gap {gap}: kernel distance {:.9}", pair.distance);
                    assert!((pair.distance - gap).abs() < 3e-4, "{a}/{b} {name} gap {gap}: {}", pair.distance);
                }
            }
        }
        assert!(done_count >= 6);
    }
}
