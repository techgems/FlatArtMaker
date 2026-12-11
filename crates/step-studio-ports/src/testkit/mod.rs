//! Conformance suites: one per interface, generic over any implementation.
//!
//! Each adapter crate runs its interface's suite from its own tests, e.g.
//!
//! ```ignore
//! #[test]
//! fn conforms() {
//!     step_studio_ports::testkit::curve_fitter::run(&KurboFitter::default());
//! }
//! ```
//!
//! A suite panics with a message naming the broken contract clause. A
//! replacement adapter is accepted when it passes the same suite.

pub mod border_map;
pub mod border_tracer;
pub mod colour_mapper;
pub mod curve_fitter;
pub mod exporter;
pub mod fixtures;
pub mod gap_finder;
mod geometry;
pub mod mesh;
pub mod mesh_builder;
pub mod raster_stages;
pub mod shape_flattener;
pub mod shape_reader;
pub mod slicer_dialect;
pub mod triangulator;
pub mod vector_stages;

/// Unwraps an adapter result, naming the case that failed.
fn ok<T>(result: step_studio_domain::Result<T>, case: &str) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{case}: adapter returned an error: {error}"),
    }
}

#[cfg(test)]
mod dummy_tests;
