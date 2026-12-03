//! `ShapeReader` with usvg: parses an SVG, resolving styles, transforms,
//! `<use>` and basic shapes, and turns each visible fill and stroke into a
//! filled shape in image space.

mod convert;
mod reader;

pub use reader::UsvgReader;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conforms() {
        step_studio_ports::testkit::shape_reader::run(&UsvgReader);
    }
}
