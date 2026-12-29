use super::cielab::Lab;

const POW_25_7: f64 = 6_103_515_625.0;

pub fn delta_e(reference: Lab, sample: Lab) -> f64 {
    let [l1, a1, b1] = reference;
    let [l2, a2, b2] = sample;
    let c_bar = (a1.hypot(b1) + a2.hypot(b2)) / 2.0;
    let scale = 1.5 - 0.5 * chroma_ratio(c_bar);
    let (c1, h1) = primed(a1 * scale, b1);
    let (c2, h2) = primed(a2 * scale, b2);
    let d_l = l2 - l1;
    let d_c = c2 - c1;
    let d_h = hue_difference(c1, c2, h1, h2);
    let l_bar = (l1 + l2) / 2.0;
    let c_bar_p = (c1 + c2) / 2.0;
    let h_bar = mean_hue(c1, c2, h1, h2);
    let s_l = lightness_weight(l_bar);
    let s_c = 1.0 + 0.045 * c_bar_p;
    let s_h = 1.0 + 0.015 * c_bar_p * hue_weight(h_bar);
    let rotation = -(2.0 * rotation_angle(h_bar)).to_radians().sin() * 2.0 * chroma_ratio(c_bar_p);
    let (t_l, t_c, t_h) = (d_l / s_l, d_c / s_c, d_h / s_h);
    (t_l * t_l + t_c * t_c + t_h * t_h + rotation * t_c * t_h)
        .max(0.0)
        .sqrt()
}

fn chroma_ratio(chroma: f64) -> f64 {
    let seventh = chroma.powi(7);
    (seventh / (seventh + POW_25_7)).sqrt()
}

fn primed(a: f64, b: f64) -> (f64, f64) {
    (a.hypot(b), b.atan2(a).to_degrees().rem_euclid(360.0))
}

fn hue_difference(c1: f64, c2: f64, h1: f64, h2: f64) -> f64 {
    let delta = match h2 - h1 {
        d if d > 180.0 => d - 360.0,
        d if d < -180.0 => d + 360.0,
        d => d,
    };
    2.0 * (c1 * c2).sqrt() * (delta / 2.0).to_radians().sin()
}

fn mean_hue(c1: f64, c2: f64, h1: f64, h2: f64) -> f64 {
    if c1 * c2 == 0.0 {
        h1 + h2
    } else if (h1 - h2).abs() <= 180.0 {
        (h1 + h2) / 2.0
    } else if h1 + h2 < 360.0 {
        (h1 + h2 + 360.0) / 2.0
    } else {
        (h1 + h2 - 360.0) / 2.0
    }
}

fn lightness_weight(l_bar: f64) -> f64 {
    let offset = (l_bar - 50.0).powi(2);
    1.0 + 0.015 * offset / (20.0 + offset).sqrt()
}

fn hue_weight(h: f64) -> f64 {
    1.0 - 0.17 * (h - 30.0).to_radians().cos()
        + 0.24 * (2.0 * h).to_radians().cos()
        + 0.32 * (3.0 * h + 6.0).to_radians().cos()
        - 0.20 * (4.0 * h - 63.0).to_radians().cos()
}

fn rotation_angle(h: f64) -> f64 {
    30.0 * (-((h - 275.0) / 25.0).powi(2)).exp()
}
