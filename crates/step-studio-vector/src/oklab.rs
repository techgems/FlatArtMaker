//! sRGB to OKLab, with Björn Ottosson's matrices, as colour detection uses.

use step_studio_domain::{Oklab, Result, Rgb};

fn linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn oklab(rgb: Rgb) -> Result<Oklab> {
    let (r, g, b) = (linear(rgb.r), linear(rgb.g), linear(rgb.b));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    Oklab::new(
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_is_lightness_one_and_neutral() {
        let w = oklab(Rgb {
            r: 255,
            g: 255,
            b: 255,
        })
        .unwrap();
        assert!((w.l() - 1.0).abs() < 1e-6 && w.a().abs() < 1e-6 && w.b().abs() < 1e-6);
        let k = oklab(Rgb { r: 0, g: 0, b: 0 }).unwrap();
        assert!(k.l().abs() < 1e-9);
    }
}
