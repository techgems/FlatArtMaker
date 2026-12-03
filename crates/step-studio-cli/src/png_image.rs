//! Reading a PNG into an `RgbaImage`.
//!
//! Flat art takes SVG only and never calls this. It is kept, with its
//! tests, for the acrylic applet's image input (`specs/acrylic-flat-to-paint.md`).

use step_studio_domain::{Error, Result, Rgba, RgbaImage};

fn invalid(error: impl std::fmt::Display) -> Error {
    Error::InvalidInput(format!("can't read the PNG: {error}"))
}

/// Any PNG (grey, RGB, palette, with or without alpha, 8 or 16 bits) as
/// 8-bit RGBA.
pub fn read_png(bytes: &[u8]) -> Result<RgbaImage> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(invalid)?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| invalid("the image is too big"))?;
    let mut buffer = vec![0; size];
    let info = reader.next_frame(&mut buffer).map_err(invalid)?;
    let data = &buffer[..info.buffer_size()];
    let pixel = |c: &[u8]| match *c {
        [g] => Rgba {
            r: g,
            g,
            b: g,
            a: 255,
        },
        [g, a] => Rgba { r: g, g, b: g, a },
        [r, g, b] => Rgba { r, g, b, a: 255 },
        [r, g, b, a, ..] => Rgba { r, g, b, a },
        _ => Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        },
    };
    let channels = info.color_type.samples();
    let pixels = data.chunks_exact(channels).map(pixel).collect();
    RgbaImage::new(info.width, info.height, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Encodes `data` as a 2 × 1 PNG of `colour`.
    fn png(colour: png::ColorType, data: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, 2, 1);
        encoder.set_color(colour);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(data).unwrap();
        writer.finish().unwrap();
        bytes
    }

    fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba {
        Rgba { r, g, b, a }
    }

    #[test]
    fn reads_rgba() {
        let image = read_png(&png(png::ColorType::Rgba, &[1, 2, 3, 4, 5, 6, 7, 0])).unwrap();
        assert_eq!((image.width(), image.height()), (2, 1));
        assert_eq!(image.pixels(), [rgba(1, 2, 3, 4), rgba(5, 6, 7, 0)]);
    }

    #[test]
    fn rgb_and_grey_are_opaque() {
        let rgb = read_png(&png(png::ColorType::Rgb, &[1, 2, 3, 4, 5, 6])).unwrap();
        assert_eq!(rgb.pixels(), [rgba(1, 2, 3, 255), rgba(4, 5, 6, 255)]);
        let grey = read_png(&png(png::ColorType::Grayscale, &[9, 200])).unwrap();
        assert_eq!(
            grey.pixels(),
            [rgba(9, 9, 9, 255), rgba(200, 200, 200, 255)]
        );
        let grey_alpha = read_png(&png(png::ColorType::GrayscaleAlpha, &[9, 0, 200, 128])).unwrap();
        assert_eq!(
            grey_alpha.pixels(),
            [rgba(9, 9, 9, 0), rgba(200, 200, 200, 128)]
        );
    }

    #[test]
    fn rejects_what_is_not_a_png() {
        assert!(read_png(b"<svg/>").is_err());
    }
}
