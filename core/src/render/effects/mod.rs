mod catalogue;
mod contract;
mod usage;

pub use catalogue::{Effect, Parameter, Slot, builtin_effects};
pub use contract::contract_violations;

pub fn keyframeable_ids() -> Vec<&'static str> {
    builtin_effects()
        .iter()
        .flat_map(|effect| effect.parameters.iter())
        .filter(|parameter| parameter.keyframeable)
        .map(|parameter| parameter.id)
        .collect()
}
