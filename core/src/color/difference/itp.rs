use crate::color::reference::{MatrixRows, Rgb, apply_rows, pq_eotf, pq_oetf};

pub type Ictcp = [f64; 3];

const LMS: MatrixRows = [
    [1688.0 / 4096.0, 2146.0 / 4096.0, 262.0 / 4096.0],
    [683.0 / 4096.0, 2951.0 / 4096.0, 462.0 / 4096.0],
    [99.0 / 4096.0, 309.0 / 4096.0, 3688.0 / 4096.0],
];
const ICTCP: MatrixRows = [
    [0.5, 0.5, 0.0],
    [6610.0 / 4096.0, -13613.0 / 4096.0, 7003.0 / 4096.0],
    [17933.0 / 4096.0, -17390.0 / 4096.0, -543.0 / 4096.0],
];
const DELTA_SCALE: f64 = 720.0;

pub fn nits_from_pq(code: Rgb) -> Rgb {
    code.map(pq_eotf)
}

pub fn ictcp_from_nits(nits: Rgb) -> Ictcp {
    apply_rows(&ICTCP, apply_rows(&LMS, nits).map(pq_oetf))
}

pub fn delta_e_itp(reference: Ictcp, sample: Ictcp) -> f64 {
    let [i1, ct1, cp1] = reference;
    let [i2, ct2, cp2] = sample;
    let (d_i, d_ct, d_cp) = (i2 - i1, ct2 - ct1, cp2 - cp1);
    DELTA_SCALE
        * (d_i * d_i + 0.25 * d_ct * d_ct + d_cp * d_cp)
            .max(0.0)
            .sqrt()
}
