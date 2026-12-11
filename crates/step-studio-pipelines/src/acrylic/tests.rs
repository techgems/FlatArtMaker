//! Acrylic pipeline tests with fake ports that count their calls.

use super::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use step_studio_domain::settings::{
    CurveTolerance, FlattenSettings, LayerHeight, MeshSettings, PrintScale, ReadSettings,
};
use step_studio_domain::{
    AcrylicSettings, BaseHeight, BorderMap, ColourMapping, Detection, Error, ExportOptions,
    FilledShapes, Gap, GapSettings, LabelMap, MeshModel, Mm, MmPerPx, Paint, PolygonWithHoles, Px,
    PxPoint, Result, Rgba, Role, Stage, VectorArt, VectorModel,
};
use step_studio_ports::testkit::fixtures;
use step_studio_ports::{
    Exporter, GapFinder, MeshBuilder, ShapeFlattener, ShapeReader, Triangulator, VectorStages,
};

/// Call counts per fake method, shared by every fake, and whether the gap
/// finder finds a gap.
#[derive(Clone, Default)]
struct Calls {
    counts: Rc<RefCell<HashMap<&'static str, usize>>>,
    gap: Rc<Cell<bool>>,
}

impl Calls {
    fn hit(&self, name: &'static str) {
        *self.counts.borrow_mut().entry(name).or_default() += 1;
    }

    fn snapshot(&self) -> HashMap<&'static str, usize> {
        self.counts.borrow().clone()
    }

    /// How many more times each stage ran than in `before`.
    fn since(&self, before: &HashMap<&'static str, usize>) -> HashMap<&'static str, usize> {
        self.snapshot()
            .into_iter()
            .map(|(k, v)| (k, v - before.get(k).copied().unwrap_or(0)))
            .filter(|&(_, v)| v > 0)
            .collect()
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

/// Detects the four colours of `fixtures::detection`: two dark (lines),
/// one near white and one mid-lightness pink (base).
struct FakeVector(Calls);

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

struct FakeGaps(Calls);

impl GapFinder for FakeGaps {
    fn find(&self, _: &LabelMap, settings: &GapSettings) -> Result<Vec<Gap>> {
        self.0.hit("gaps");
        let gap = Gap {
            at: PxPoint {
                x: Px(1.0),
                y: Px(1.0),
            },
            behind: 100.0,
        };
        let narrow = settings.width == GapSettings::NARROW.width;
        Ok(if self.0.gap.get() && narrow {
            vec![gap]
        } else {
            vec![]
        })
    }
}

struct FakeMesher(Calls);

impl MeshBuilder for FakeMesher {
    fn build(
        &self,
        model: &VectorModel,
        _: &MeshSettings,
        _: &dyn Triangulator,
    ) -> Result<MeshModel> {
        self.0.hit("mesh");
        assert!(!model.extrusion.base_colour_layer, "white is never raised");
        Ok(fixtures::mesh_model())
    }
}

struct FakeTriangulator;

impl Triangulator for FakeTriangulator {
    fn triangulate(&self, _: &PolygonWithHoles) -> Result<Vec<[u32; 3]>> {
        Ok(vec![])
    }
}

/// Writes the line height it saw (vector) or the part count (mesh).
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

fn settings() -> AcrylicSettings {
    AcrylicSettings::with_defaults(PrintScale::new(MmPerPx(0.5)).unwrap())
}

/// Every port wired and an SVG set; no settings yet.
fn wired(calls: &Calls) -> AcrylicPipeline {
    let mut pipeline = AcrylicPipeline::builder()
        .shape_reader(Box::new(FakeReader(calls.clone())))
        .shape_flattener(Box::new(FakeFlattener(calls.clone())))
        .vector_stages(Box::new(FakeVector(calls.clone())))
        .gap_finder(Box::new(FakeGaps(calls.clone())))
        .mesh_builder(Box::new(FakeMesher(calls.clone())))
        .triangulator(Box::new(FakeTriangulator))
        .vector_exporter(Box::new(FakeExporter("vector")))
        .mesh_exporter(Box::new(FakeExporter("mesh")))
        .build()
        .unwrap();
    pipeline.set_svg(b"<svg/>".to_vec());
    pipeline
}

fn full_pipeline(calls: &Calls) -> AcrylicPipeline {
    let mut pipeline = wired(calls);
    pipeline.set_settings(settings());
    pipeline
}

#[test]
fn missing_inputs_are_reported() {
    let calls = Calls::default();
    let mut pipeline = AcrylicPipeline::builder().build().unwrap();
    assert!(matches!(pipeline.bounds(), Err(Error::MissingInput("SVG"))));
    let mut pipeline = wired(&calls);
    assert!(pipeline.bounds().is_ok(), "bounds need no settings");
    assert!(matches!(
        pipeline.inventory(),
        Err(Error::MissingInput("settings"))
    ));
}

#[test]
fn stages_without_an_adapter_are_not_implemented() {
    let mut pipeline = AcrylicPipeline::builder()
        .shape_reader(Box::new(FakeReader(Calls::default())))
        .shape_flattener(Box::new(FakeFlattener(Calls::default())))
        .vector_stages(Box::new(FakeVector(Calls::default())))
        .build()
        .unwrap();
    pipeline.set_svg(b"<svg/>".to_vec());
    pipeline.set_settings(settings());
    assert!(pipeline.inventory().is_ok(), "classifying needs no adapter");
    assert!(matches!(
        pipeline.border_map(),
        Err(Error::NotImplemented(Stage::DetectColours))
    ));
    assert!(matches!(
        pipeline.export("mesh", &options()),
        Err(Error::NotImplemented(Stage::Export))
    ));
}

#[test]
fn each_stage_runs_once_until_its_inputs_change() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    pipeline.mesh().unwrap();
    let first = calls.snapshot();
    for stage in ["read", "flatten", "rasterize", "recolour", "mesh"] {
        assert_eq!(first.get(stage), Some(&1), "{stage} should run once");
    }
    assert_eq!(first.get("gaps"), Some(&2), "once per rule");
    pipeline.mesh().unwrap();
    pipeline.border_map().unwrap();
    pipeline.inventory().unwrap();
    pipeline.check_gaps().unwrap();
    assert_eq!(
        calls.snapshot(),
        first,
        "nothing changed, so nothing re-runs"
    );
}

#[test]
fn changing_the_roles_reruns_from_classifying() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    pipeline.mesh().unwrap();
    let pink = fixtures::detection().palette.colours()[3].colour;
    assert_eq!(pipeline.inventory().unwrap().colours[3].chosen, Role::Base);

    let before = calls.snapshot();
    let mut s = settings();
    s.roles.set(pink, Role::Lines);
    pipeline.set_settings(s.clone());
    pipeline.mesh().unwrap();
    assert_eq!(pipeline.inventory().unwrap().colours[3].chosen, Role::Lines);
    let reran = calls.since(&before);
    assert_eq!(reran, HashMap::from([("recolour", 1), ("mesh", 1)]));

    // Choosing what the engine suggested changes no face: nothing re-runs.
    let before = calls.snapshot();
    let white = fixtures::detection().palette.colours()[2].colour;
    s.roles.set(white, Role::Base);
    pipeline.set_settings(s);
    pipeline.mesh().unwrap();
    assert!(calls.since(&before).is_empty());
}

#[test]
fn heights_size_tolerance_and_holes_only_rebuild_the_mesh() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    pipeline.mesh().unwrap();
    let changes: [fn(&mut AcrylicSettings); 5] = [
        |s| s.line_height = LayerHeight::new(Mm(0.6)).unwrap(),
        |s| s.base_height = BaseHeight::new(Mm(1.0)).unwrap(),
        |s| s.scale = PrintScale::new(MmPerPx(0.25)).unwrap(),
        |s| s.curve_tolerance = CurveTolerance::new(Mm(0.1)).unwrap(),
        |s| s.fill_base_holes = false,
    ];
    for (i, change) in changes.iter().enumerate() {
        let mut s = settings();
        change(&mut s);
        pipeline.set_settings(s);
        let before = calls.snapshot();
        pipeline.mesh().unwrap();
        assert_eq!(
            calls.since(&before),
            HashMap::from([("mesh", 1)]),
            "change {i}"
        );
        pipeline.set_settings(settings());
        pipeline.mesh().unwrap();
    }
}

#[test]
fn a_gap_refuses_the_model_but_not_the_colours() {
    let calls = Calls::default();
    calls.gap.set(true);
    let mut pipeline = full_pipeline(&calls);
    assert_eq!(pipeline.gaps().unwrap().len(), 1);
    assert!(pipeline.inventory().is_ok());
    let refused = pipeline.mesh().unwrap_err().to_string();
    assert!(refused.contains("don't close"), "{refused}");
    assert!(pipeline.export("vector", &options()).is_err());
    pipeline.set_settings({
        let mut s = settings();
        s.line_height = LayerHeight::new(Mm(0.6)).unwrap();
        s
    });
    assert!(pipeline.mesh().is_err());
    assert_eq!(calls.snapshot().get("gaps"), Some(&2), "checked once");
    assert_eq!(calls.snapshot().get("recolour"), None, "never built");
}

fn options() -> ExportOptions {
    ExportOptions {
        name: "art".into(),
        thumbnail: None,
    }
}

#[test]
fn exports_go_to_the_exporter_with_that_id() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    assert_eq!(pipeline.exporter_ids(), ["vector", "mesh"]);
    assert_eq!(pipeline.export("vector", &options()).unwrap(), b"1");
    let parts = fixtures::mesh_model().parts.len().to_string();
    assert_eq!(
        pipeline.export("mesh", &options()).unwrap(),
        parts.as_bytes()
    );
    assert!(matches!(
        pipeline.export("svg", &options()),
        Err(Error::UnknownExporter(id)) if id == "svg"
    ));
}

#[test]
fn duplicate_exporter_ids_are_rejected() {
    let built = AcrylicPipeline::builder()
        .mesh_exporter(Box::new(FakeExporter("same")))
        .vector_exporter(Box::new(FakeExporter("same")))
        .build();
    assert!(built.is_err());
}

#[test]
fn the_thumbnail_is_black_and_white() {
    let calls = Calls::default();
    let mut pipeline = full_pipeline(&calls);
    let image = pipeline.thumbnail(256).unwrap();
    let (black, white, clear) = (Role::Lines.display(), Role::Base.display(), 0);
    for p in image.pixels() {
        let Rgba { r, g, b, a } = *p;
        let rgb = step_studio_domain::Rgb { r, g, b };
        assert!(a == clear || rgb == black || rgb == white, "{p:?}");
    }
    assert!(image.pixels().iter().any(|p| p.a > 0));
}
