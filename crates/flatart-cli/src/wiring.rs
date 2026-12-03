//! Every adapter flat art uses, wired into a pipeline.

use flatart_3mf::{BambuDialect, PrusaDialect, ThreeMfExporter};
use flatart_domain::Result;
use flatart_flatten_linesweeper::LinesweeperFlattener;
use flatart_mapping::MergeMapper;
use flatart_mesh::Extruder;
use flatart_pipeline::Pipeline;
use flatart_raster::PixelStages;
use flatart_read_usvg::UsvgReader;
use flatart_step_truck::StepExporter;
use flatart_svg::SvgExporter;
use flatart_tri_itriangle::ITriangulator;
use flatart_vector::InHouseVectorStages;

/// A pipeline with every stage and exporter: `svg`, `step`, `3mf-prusa`
/// and `3mf-bambu`.
pub fn pipeline() -> Result<Pipeline> {
    Pipeline::builder()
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
