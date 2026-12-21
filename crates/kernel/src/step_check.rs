// STEP reader: the geometric check of a body read from a file, beside the topological
// `Body::check`. Every vertex must lie on the surfaces of its faces (within the length
// uncertainty the file states), the loops of a flat face must run the right way about its
// normal, and a flat shell must enclose a positive volume (a hollow: a negative one).

use crate::geom::{dot3, sub3};
use crate::model::*;

/// the largest distance of a vertex from a face surface, or why the body is not sound
pub(crate) fn check_read(b: &Body, tol: f64) -> Result<f64, String> {
    let mut gap: f64 = 0.0;
    for (i, f) in b.faces.iter().enumerate() {
        let loops = std::iter::once(&f.outer).chain(f.inner.iter());
        match &f.surface {
            Surface::Plane { origin, normal } => {
                for l in loops {
                    for &(e, r) in l {
                        let v = b.edge_ends(e, r).0;
                        let d = dot3(sub3(b.vertices[v.0 as usize], *origin), *normal).abs();
                        gap = gap.max(d);
                        if d > tol {
                            return Err(format!("face {} (kernel index): a vertex is {:.3e} mm off its plane, the file allows {:.1e}", i, d, tol));
                        }
                    }
                }
                let a = dot3(b.loop_vector_area(&f.outer), *normal);
                if a <= 0.0 {
                    return Err(format!("face {} (kernel index): its outer loop does not run counter-clockwise about the face normal", i));
                }
                for l in &f.inner {
                    if dot3(b.loop_vector_area(l), *normal) >= 0.0 {
                        return Err(format!("face {} (kernel index): an inner loop does not run clockwise about the face normal", i));
                    }
                }
            }
            _ => return Err(format!("face {} (kernel index): a surface kind the check does not know", i)),
        }
    }
    // the shell of face 0 is the outer one, every other shell a hollow
    for g in b.shell_groups() {
        if let Some(v) = b.flat_shell_volume(&g) {
            let outer = g.contains(&0);
            if outer && v <= 0.0 {
                return Err("the outer shell encloses no positive volume (faces turned inside out)".to_string());
            }
            if !outer && v >= 0.0 {
                return Err("a second shell is not a hollow (it is a separate solid, or turned inside out)".to_string());
            }
        }
    }
    Ok(gap)
}
