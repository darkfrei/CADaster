//! cadaster-kernel block 1: prism bodies and through holes
#![forbid(unsafe_code)]

mod geom;
mod hole;
mod measure;
mod mesh;
mod model;
mod outline;
mod prism;
mod refusal;
mod step;
mod triangulate;
mod validate;

pub use mesh::Mesh;
pub use model::{Body, Edge, EdgeId, Face, FaceId, Loop, Surface, Vec3, VertexId};
pub use outline::Outline;
pub use prism::prism;
pub use refusal::Refusal;
