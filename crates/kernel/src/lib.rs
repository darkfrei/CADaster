//! cadaster-kernel: prism bodies, through holes, boss and pocket, revolve, taper, screw shapes
#![forbid(unsafe_code)]

mod arcs;
mod bent;
mod boolean;
mod boolean_arr;
mod boolean_asm;
mod boolean_clip;
mod boolean_place;
mod boolean_pool;
mod bore;
mod chamfer;
mod drill;
mod fastener;
mod feature;
mod geom;
mod hole;
mod locate;
mod measure;
mod mesh;
mod model;
mod outline;
mod prism;
mod region;
mod refusal;
mod revolve;
mod screw;
mod twist;
mod taper;
mod step;
mod triangulate;
mod tray;
mod tray_edge;
mod validate;

pub use boolean::{combine, Combine};
pub use fastener::{screw_mesh, nut_mesh, Head, NutSpec, ScrewSpec, ThreadForm};
pub use mesh::Mesh;
pub use model::{Body, Edge, EdgeId, Face, FaceId, Generator, Loop, Surface, Vec3, VertexId};
pub use outline::{Outline, Side};
pub use prism::prism;
pub use refusal::Refusal;
pub use revolve::revolve;
pub use taper::tapered;
pub use tray::tray;
pub use twist::{helix, twisted};
