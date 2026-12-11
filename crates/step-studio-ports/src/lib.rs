//! Interfaces between the pipeline (consumer) and adapters (providers).
//!
//! Rules (SPEC.md, "Interface rules"):
//! - Each trait is named for its capability, never for a library.
//! - Signatures use only `step-studio-domain` types.
//! - Each trait documents its contract.
//! - Each trait has a conformance suite in `testkit` (feature `testkit`) that every adapter runs.
//!
//! Every method must be deterministic: no I/O, no clocks, seeded randomness.
//! Errors are `step_studio_domain::Error`; adapters map their own errors into it.
//!
//! `BorderTracer`, `CurveFitter` and `RasterStages` (apart from `paint`)
//! serve pixel stages that flat art no longer uses. They're kept, with
//! their suites, for the acrylic applet's brightness tracing (SPEC "Crates").

mod border_tracer;
mod colour_mapper;
mod curve_fitter;
mod exporter;
mod gap_finder;
mod mesh_builder;
mod raster_stages;
mod shape_flattener;
mod shape_reader;
mod slicer_dialect;
mod triangulator;
mod vector_stages;

#[cfg(any(test, feature = "testkit"))]
pub mod testkit;

pub use border_tracer::BorderTracer;
pub use colour_mapper::ColourMapper;
pub use curve_fitter::CurveFitter;
pub use exporter::Exporter;
pub use gap_finder::GapFinder;
pub use mesh_builder::MeshBuilder;
pub use raster_stages::RasterStages;
pub use shape_flattener::ShapeFlattener;
pub use shape_reader::ShapeReader;
pub use slicer_dialect::{MODEL_PATH, SlicerDialect};
pub use triangulator::Triangulator;
pub use vector_stages::{NEAR_BLACK_MAX, SAME_COLOUR_MAX, VectorStages};
