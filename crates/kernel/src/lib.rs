//! cadaster-kernel: prism bodies, through holes, boss and pocket, revolve, taper, screw shapes
#![forbid(unsafe_code)]

mod arcs;
mod bent;
mod chamfer;
mod drill;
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
mod validate;

pub use mesh::Mesh;
pub use model::{Body, Edge, EdgeId, Face, FaceId, Generator, Loop, Surface, Vec3, VertexId};
pub use outline::{Outline, Side};
pub use prism::prism;
pub use refusal::Refusal;
pub use revolve::revolve;
pub use taper::tapered;
pub use twist::{helix, twisted};
