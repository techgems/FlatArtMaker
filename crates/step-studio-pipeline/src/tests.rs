//! Pipeline tests with fake ports that count their calls.

use super::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use step_studio_domain::settings::{
    CleanUpSettings, FlattenSettings, LayerHeight, LoadSettings, MappingSettings, MeshSettings,
    OutputColourTarget, PrintScale, PrintabilitySettings, ReadSettings,
};
use step_studio_domain::{
    BorderMap, ColourMapping, ColourName, Detection, EditLog, EditOp, Error, ExportOptions,
    FilledShapes, LabelMap, LoadedImage, MappedColours, MeshModel, Mm, MmPerPx, OutputColourId,
    Paint, PolygonWithHoles, Printable, Px, PxPoint, Result, RgbaImage, Settings, Stage, VectorArt,
    VectorModel,
};
use step_studio_ports::testkit::fixtures;
use step_studio_ports::{
    ColourMapper, Exporter, MeshBuilder, RasterStages, ShapeFlattener, ShapeReader, Triangulator,
    VectorStages,
};

/// Call counts per fake method, shared by every fake, and the colour count
/// the mapper last saw.
#[derive(Clone, Default)]
struct Calls {
    counts: Rc<RefCell<HashMap<&'static str, usize>>>,
    target: Rc<Cell<u16>>,
}

impl Calls {
    fn hit(&self, name: &'static str) {
        *self.counts.borrow_mut().entry(name).or_default() += 1;
    }

    fn get(&self, name: &str) -> usize {
        self.counts.borrow().get(name).copied().unwrap_or(0)
    }

    fn snapshot(&self) -> HashMap<&'static str, usize> {
        self.counts.borrow().clone()
    }
}

struct FakeReader(Calls);

impl ShapeReader for FakeReader {
    fn read(&self, _: &[u8], _: &ReadSettings) -> Result<FilledShapes> {
        self.0.hit("read");
        Ok(FilledShapes {
            width: Px(4.0),
            height: Px(4.0),
            shapes: vec![],
        })
    }
}

struct FakeFlattener(Calls);

impl ShapeFlattener for FakeFlattener {
    fn flatten(&self, _: &FilledShapes, _: &FlattenSettings) -> Result<VectorArt> {
        self.0.hit("flatten");
        Ok(VectorArt {
            fills: vec![],
            borders: fixtures::nested_border_map(),
        })
    }
}

struct FakeVector(Calls);

/// Detects the four colours of `fixtures::detection`.
impl VectorStages for FakeVector {
    fn rasterize(&self, _: &VectorArt) -> Result<Detection> {
        self.0.hit("rasterize");
        Ok(fixtures::detection())
    }
    fn recolour(&self, _: &VectorArt, _: &ColourMapping, _: &[Paint]) -> Result<BorderMap> {
        self.0.hit("recolour");
        Ok(fixtures::nested_border_map())
    }
}

/// Only `paint` is part of the SVG flow.
struct FakeRaster(Calls);

impl RasterStages for FakeRaster {
    fn load(&self, _: &RgbaImage, _: &LoadSettings) -> Result<LoadedImage> {
        Err(Error::NotImplemented(Stage::Load))
    }
    fn clean_up(&self, _: &LabelMap, _: &CleanUpSettings) -> Result<LabelMap> {
        Err(Error::NotImplemented(Stage::CleanUp))
    }
    fn paint(&self, labels: &LabelMap, _: &[Paint]) -> Result<LabelMap> {
        self.0.hit("paint");
        Ok(labels.clone())
    }
    fn printability(&self, _: &LabelMap, _: &PrintabilitySettings) -> Result<Printable> {
        Err(Error::NotImplemented(Stage::Printability))
    }
}

struct FakeMapper(Calls);

/// Passes the labels and the active paints through, with a fixed palette.
impl ColourMapper for FakeMapper {
    fn map(
        &self,
        detection: &Detection,
        edits: &EditLog,
        settings: &MappingSettings,
    ) -> Result<MappedColours> {
        self.0.hit("map");
        self.0.target.set(settings.target.get());
        let paints = edits
            .active()
            .iter()
            .filter_map(|op| match op {
                EditOp::PaintRegion(paint) => Some(*paint),
                _ => None,
            })
            .collect();
        Ok(MappedColours {
            palette: fixtures::palette(),
            mapping: ColourMapping::default(),
            labels: detection.labels.clone(),
            paints,
            dropped_edits: vec![],
            similarity: Default::default(),
        })
    }
}

struct FakeMesher(Calls);

impl MeshBuilder for FakeMesher {
    fn build(&self, _: &VectorModel, _: &MeshSettings, _: &dyn Triangulator) -> Result<MeshModel> {
        self.0.hit("mesh");
        Ok(fixtures::mesh_model())
    }
}

struct FakeTriangulator;

impl Triangulator for FakeTriangulator {
    fn triangulate(&self, _: &PolygonWithHoles) -> Result<Vec<[u32; 3]>> {
        Ok(vec![])
    }
}

/// Writes the colour height it saw (vector) or the part count (mesh).
struct FakeExporter(&'static str);

impl Exporter<VectorModel> for FakeExporter {
    fn id(&self) -> &str {
        self.0
    }
    fn file_extension(&self) -> &str {
        "txt"
    }
    fn mime_type(&self) -> &str {
        "text/plain"
    }
    fn export(&self, model: &VectorModel, _: &ExportOptions) -> Result<Vec<u8>> {
        Ok(model.extrusion.colour.get().0.to_string().into_bytes())
    }
}

impl Exporter<MeshModel> for FakeExporter {
    fn id(&self) -> &str {
        self.0
    }
    fn file_extension(&self) -> &str {
        "txt"
    }
    fn mime_type(&self) -> &str {
        "text/plain"
    }
    fn export(&self, model: &MeshModel, _: &ExportOptions) -> Result<Vec<u8>> {
        Ok(model.parts.len().to_string().into_bytes())
    }
}

fn settings() -> Settings {
    Settings::with_defaults(PrintScale::new(MmPerPx(0.5)).unwrap())
}

const SVG: &[u8] = b"<svg/>";

/// Every port wired and an SVG set; no settings yet.
fn wired(calls: &Calls) -> Pipeline {
    let mut pipeline = Pipeline::builder()
        .shape_reader(Box::new(FakeReader(calls.clone())))
        .shape_flattener(Box::new(FakeFlattener(calls.clone())))
        .vector_stages(Box::new(FakeVector(calls.clone())))
        .raster_stages(Box::new(FakeRaster(calls.clone())))
        .colour_mapper(Box::new(FakeMapper(calls.clone())))
        .mesh_builder(Box::new(FakeMesher(calls.clone())))
        .triangulator(Box::new(FakeTriangulator))
        .vector_exporter(Box::new(FakeExporter("vector")))
        .mesh_exporter(Box::new(FakeExporter("mesh")))
        .build()
        .unwrap();
    pipeline.set_svg(SVG.to_vec());
    pipeline
}

fn full_pipeline(calls: &Calls) -> Pipeline {
    let mut pipeline = wired(calls);
    pipeline.set_settings(settings());
    pipeline
}

#[test]
fn reports_crate_version() {
    assert_eq!(engine_info().version, env!("CARGO_PKG_VERSION"));
}

#[test]
fn missing_inputs_are_reported() {
    let mut pipeline = Pipeline::builder().build().unwrap();
    assert_eq!(pipeline.mesh().unwrap_err(), Error::MissingInput("SVG"));
    let mut pipeline = wired(&Calls::default());
    assert!(pipeline.detection().is_ok(), "detection needs no settings");
    assert_eq!(
        pipeline.mapped().unwrap_err(),
        Error::MissingInput("settings")
    );
}

#[test]
fn stages_without_an_adapter_are_not_implemented() {
    let mut pipeline = Pipeline::builder().build().unwrap();
    pipeline.set_svg(SVG.to_vec());
    pipeline.set_settings(settings());
    assert_eq!(
        pipeline.mesh().unwrap_err(),
        Error::NotImplemented(Stage::ReadShapes)
    );
    assert_eq!(
        pipeline
            .export("svg", &ExportOptions::default())
            .unwrap_err(),
        Error::NotImplemented(Stage::Export)
    );

    let calls = Calls::default();
    let mut pipeline = Pipeline::builder()
        .shape_reader(Box::new(FakeReader(calls.clone())))
        .shape_flattener(Box::new(FakeFlattener(calls.clone())))
        .build()
        .unwrap();
    pipeline.set_svg(SVG.to_vec());
    pipeline.set_settings(settings());
    assert!(pipeline.vector_art().is_ok());
    assert_eq!(
        pipeline.mesh().unwrap_err(),
        Error::NotImplemented(Stage::DetectColours)
    );
}

#[test]
fn each_stage_runs_once_until_its_inputs_change() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    pipeline.mesh().unwrap();
    pipeline.painted().unwrap();
    let first = calls.snapshot();
    for stage in [
        "read",
        "flatten",
        "rasterize",
        "map",
        "paint",
        "recolour",
        "mesh",
    ] {
        assert_eq!(first.get(stage), Some(&1), "{stage} should run once");
    }
    pipeline.mesh().unwrap();
    pipeline.painted().unwrap();
    pipeline.border_map().unwrap();
    assert_eq!(
        calls.snapshot(),
        first,
        "nothing changed, so nothing re-runs"
    );
}

#[test]
fn a_height_change_only_rebuilds_the_mesh() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    pipeline.mesh().unwrap();
    let mut changed = settings();
    changed.colour_height = LayerHeight::new(Mm(2.0)).unwrap();
    pipeline.set_settings(changed);
    pipeline.mesh().unwrap();
    assert_eq!(calls.get("recolour"), 1);
    assert_eq!(calls.get("mesh"), 2);
    let bytes = pipeline
        .export("vector", &ExportOptions::default())
        .unwrap();
    assert_eq!(bytes, b"2");
}

#[test]
fn with_no_colour_count_every_detected_colour_is_kept() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    pipeline.mapped().unwrap();
    assert_eq!(calls.target.get(), 4, "the fixture detects 4 colours");
}

#[test]
fn a_colour_count_change_reruns_mapping_only() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    pipeline.mesh().unwrap();
    let mut changed = settings();
    changed.advanced.output_colours = Some(OutputColourTarget::new(2).unwrap());
    pipeline.set_settings(changed);
    pipeline.mesh().unwrap();
    assert_eq!((calls.get("map"), calls.target.get()), (2, 2));
    assert_eq!(calls.get("rasterize"), 1);
    // The fake mapping gives the same result for any count, so nothing
    // after mapping re-runs.
    for stage in ["recolour", "mesh"] {
        assert_eq!(calls.get(stage), 1, "{stage} should not re-run");
    }
}

#[test]
fn edits_that_keep_the_labels_skip_painting() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    pipeline.painted().unwrap();
    let mut edits = EditLog::new();
    edits.push(EditOp::Rename {
        id: OutputColourId(1),
        name: ColourName::new("Snow").unwrap(),
    });
    pipeline.set_edits(edits.clone());
    pipeline.painted().unwrap();
    assert_eq!(
        (calls.get("map"), calls.get("paint")),
        (2, 1),
        "a rename re-runs mapping only"
    );

    edits.push(EditOp::PaintRegion(Paint {
        at: PxPoint::new(1.0, 1.0),
        colour: OutputColourId(1),
    }));
    pipeline.set_edits(edits);
    pipeline.painted().unwrap();
    assert_eq!(calls.get("paint"), 2, "a paint re-runs painting");
}

#[test]
fn bounds_come_from_the_rasterised_shapes() {
    let mut pipeline = full_pipeline(&Calls::default());
    let bounds = pipeline.bounds().unwrap();
    assert_eq!((bounds.width, bounds.height), (4, 4));
}

#[test]
fn exports_go_to_the_exporter_with_that_id() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    assert_eq!(pipeline.exporter_ids(), ["vector", "mesh"]);
    let options = ExportOptions::default();
    assert_eq!(pipeline.export("mesh", &options).unwrap(), b"3");
    assert_eq!(pipeline.export("vector", &options).unwrap(), b"1");
    assert_eq!(
        pipeline.export("step", &options).unwrap_err(),
        Error::UnknownExporter("step".into())
    );
}

#[test]
fn duplicate_exporter_ids_are_rejected() {
    let result = Pipeline::builder()
        .vector_exporter(Box::new(FakeExporter("same")))
        .mesh_exporter(Box::new(FakeExporter("same")))
        .build();
    assert!(result.is_err());
}
