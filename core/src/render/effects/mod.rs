mod catalogue;
mod chroma_key;
mod contract;
mod curve;
mod declaration;
mod fade;
mod geometry;
mod grade;
mod grain;
mod lut;
mod mask;
mod opacity;
mod transition;

use crate::model::Transform;

pub use catalogue::builtin_effects;
pub use contract::contract_violations;
pub use declaration::{Effect, Parameter};

pub fn keyframeable_ids() -> Vec<&'static str> {
    builtin_effects()
        .iter()
        .flat_map(|effect| effect.parameters.iter())
        .filter(|parameter| parameter.keyframeable)
        .map(|parameter| parameter.id)
        .collect()
}

pub fn transform_field<'a>(transform: &'a mut Transform, id: &str) -> Option<&'a mut f32> {
    match id {
        opacity::ID => Some(&mut transform.opacity),
        _ => geometry::field(transform, id),
    }
}
