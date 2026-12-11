use crate::StepExporter;
use step_studio_ports::testkit::exporter;

#[test]
fn conforms() {
    exporter::run_vector(&StepExporter);
}

#[test]
fn the_fixture_reads_back_as_closed_named_solids() {
    use step_studio_domain::ExportOptions;
    use step_studio_ports::Exporter;
    use step_studio_ports::testkit::fixtures;
    let options = ExportOptions {
        name: "FlatArt".into(),
        thumbnail: None,
    };
    let bytes = StepExporter
        .export(&fixtures::vector_model(), &options)
        .unwrap();
    let step = String::from_utf8(bytes).unwrap();
    let summary = crate::check::check(&step).unwrap();
    eprintln!("{summary:#?}");
    assert_eq!(
        summary.schema,
        "AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }"
    );
    assert_eq!(summary.products[0], "FlatArt");
    assert!(!summary.bodies.is_empty());
}

#[test]
fn with_no_base_colour_layer_the_base_colour_has_no_component() {
    use step_studio_domain::ExportOptions;
    use step_studio_ports::Exporter;
    use step_studio_ports::testkit::fixtures;
    let mut model = fixtures::vector_model();
    model.extrusion.base_colour_layer = false;
    let name = |id| model.palette.get(id).unwrap().name.as_str().to_owned();
    let base_colour = name(model.palette.base().unwrap());
    let others: Vec<String> = model
        .palette
        .colours()
        .iter()
        .filter(|c| Some(c.id) != model.palette.base())
        .map(|c| c.name.as_str().to_owned())
        .collect();
    let options = ExportOptions {
        name: "Acrylic".into(),
        thumbnail: None,
    };
    let bytes = StepExporter.export(&model, &options).unwrap();
    let summary = crate::check::check(&String::from_utf8(bytes).unwrap()).unwrap();
    let mut expected = vec!["Acrylic".to_owned(), "Base".to_owned()];
    expected.extend(others);
    assert_eq!(summary.products, expected, "no {base_colour} component");
    // The base from 0 to 2 mm, and the other colour from 2 to 3 mm.
    assert_eq!((summary.bounds.0[2], summary.bounds.1[2]), (0.0, 3.0));
}
