//! cadaster-kernel blocks 1 and 2: prism bodies, through holes, boss and pocket
#![forbid(unsafe_code)]

mod arcs;
mod bent;
mod chamfer;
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
mod taper;
mod step;
mod triangulate;
mod validate;

pub use mesh::Mesh;
pub use model::{Body, Edge, EdgeId, Face, FaceId, Loop, Surface, Vec3, VertexId};
pub use outline::{Outline, Side};
pub use prism::prism;
pub use refusal::Refusal;
pub use revolve::revolve;
pub use taper::tapered;
