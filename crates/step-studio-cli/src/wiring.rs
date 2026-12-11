//! Every adapter each applet uses, wired into its pipeline.

use step_studio_3mf::{BambuDialect, PrusaDialect, ThreeMfExporter};
use step_studio_domain::Result;
use step_studio_flatten_linesweeper::LinesweeperFlattener;
use step_studio_gaps::ClosingGapFinder;
use step_studio_mapping::MergeMapper;
use step_studio_mesh::Extruder;
use step_studio_pipelines::{AcrylicPipeline, FlatArtPipeline};
use step_studio_raster::PixelStages;
use step_studio_read_usvg::UsvgReader;
use step_studio_step_truck::StepExporter;
use step_studio_svg::SvgExporter;
use step_studio_tri_itriangle::ITriangulator;
use step_studio_vector::InHouseVectorStages;

/// A pipeline with every stage and exporter: `svg`, `step`, `3mf-prusa`
/// and `3mf-bambu`.
pub fn pipeline() -> Result<FlatArtPipeline> {
    FlatArtPipeline::builder()
        .shape_reader(Box::new(UsvgReader))
        .shape_flattener(Box::new(LinesweeperFlattener))
        .vector_stages(Box::new(InHouseVectorStages))
        .colour_mapper(Box::new(MergeMapper))
        .raster_stages(Box::new(PixelStages))
        .mesh_builder(Box::new(Extruder))
        .triangulator(Box::new(ITriangulator))
        .vector_exporter(Box::new(SvgExporter))
        .vector_exporter(Box::new(StepExporter))
        .mesh_exporter(Box::new(ThreeMfExporter::new(Box::new(PrusaDialect))))
        .mesh_exporter(Box::new(ThreeMfExporter::new(Box::new(BambuDialect))))
        .build()
}

/// The acrylic applet's pipeline with every stage and exporter: `step`,
/// `3mf-prusa` and `3mf-bambu`. An SVG project has no SVG download.
pub fn acrylic_pipeline() -> Result<AcrylicPipeline> {
    AcrylicPipeline::builder()
        .shape_reader(Box::new(UsvgReader))
        .shape_flattener(Box::new(LinesweeperFlattener))
        .vector_stages(Box::new(InHouseVectorStages))
        .gap_finder(Box::new(ClosingGapFinder))
        .mesh_builder(Box::new(Extruder))
        .triangulator(Box::new(ITriangulator))
        .vector_exporter(Box::new(StepExporter))
        .mesh_exporter(Box::new(ThreeMfExporter::new(Box::new(PrusaDialect))))
        .mesh_exporter(Box::new(ThreeMfExporter::new(Box::new(BambuDialect))))
        .build()
}
