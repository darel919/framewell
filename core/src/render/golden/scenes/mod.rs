mod blend;
mod case;
mod compose;
mod grade;
mod key;
mod layers;
mod lut;
mod mask;
mod oracle;
mod pattern;
mod transition;

pub use case::{Case, Probe};

pub fn all() -> Vec<Case> {
    let groups: [fn() -> Vec<Case>; 7] = [
        layers::cases,
        blend::cases,
        transition::cases,
        grade::cases,
        lut::cases,
        key::cases,
        mask::cases,
    ];
    groups.into_iter().flat_map(|group| group()).collect()
}
