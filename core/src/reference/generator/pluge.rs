use super::raster::SIDE_PANEL;
use super::signal::gray_percent;
use super::strip::Strip;

pub fn strip() -> Strip {
    Strip::new(&[
        (SIDE_PANEL, gray_percent(15)),
        (309, gray_percent(0)),
        (411, gray_percent(100)),
        (171, gray_percent(0)),
        (69, gray_percent(0)),
        (68, gray_percent(0)),
        (69, gray_percent(2)),
        (68, gray_percent(0)),
        (69, gray_percent(4)),
        (206, gray_percent(0)),
        (SIDE_PANEL, gray_percent(15)),
    ])
}
