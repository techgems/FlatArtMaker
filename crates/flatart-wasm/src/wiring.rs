//! Every adapter the browser ships, wired into a pipeline. The same set as
//! the CLI, so the same project gives the same files.

use flatart_3mf::{BambuDialect, PrusaDialect, ThreeMfExporter};
use flatart_domain::Result;
use flatart_fit_kurbo::KurboFitter;
use flatart_flatten_linesweeper::LinesweeperFlattener;
use flatart_mapping::MergeMapper;
use flatart_mesh::Extruder;
use flatart_pipeline::Pipeline;
use flatart_quant_kmeans::KmeansQuantizer;
use flatart_raster::PixelStages;
use flatart_read_usvg::UsvgReader;
use flatart_svg::SvgExporter;
use flatart_trace_graph::GraphTracer;
use flatart_tri_itriangle::ITriangulator;
use flatart_vector::InHouseVectorStages;

/// A pipeline with every stage and exporter: `svg`, `3mf-prusa` and
/// `3mf-bambu`.
pub fn pipeline() -> Result<Pipeline> {
    Pipeline::builder()
        .raster_stages(Box::new(PixelStages))
        .color_quantizer(Box::new(KmeansQuantizer))
        .colour_mapper(Box::new(MergeMapper))
        .border_tracer(Box::new(GraphTracer))
        .curve_fitter(Box::new(KurboFitter))
        .mesh_builder(Box::new(Extruder))
        .triangulator(Box::new(ITriangulator))
        .shape_reader(Box::new(UsvgReader))
        .shape_flattener(Box::new(LinesweeperFlattener))
        .vector_stages(Box::new(InHouseVectorStages))
        .vector_exporter(Box::new(SvgExporter))
        .mesh_exporter(Box::new(ThreeMfExporter::new(Box::new(PrusaDialect))))
        .mesh_exporter(Box::new(ThreeMfExporter::new(Box::new(BambuDialect))))
        .build()
}
