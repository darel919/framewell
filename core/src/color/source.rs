use crate::model::{ColourStandard, ColourTags, ColourTransfer, SourceProfile};

pub fn resolve(profile: SourceProfile, tags: Option<ColourTags>) -> SourceProfile {
    match profile {
        SourceProfile::Auto => tags.map_or(SourceProfile::Unknown, from_tags),
        explicit => explicit,
    }
}

fn from_tags(tags: ColourTags) -> SourceProfile {
    match (tags.standard, tags.transfer) {
        (ColourStandard::Bt709, ColourTransfer::Sdr) => SourceProfile::Rec709,
        (ColourStandard::Bt2020, ColourTransfer::Hlg) => SourceProfile::Hlg,
        (ColourStandard::Bt2020, ColourTransfer::Pq) => SourceProfile::Pq,
        _ => SourceProfile::Unknown,
    }
}
