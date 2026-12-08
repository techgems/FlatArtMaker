//! Collects the adapters a wiring crate hands in.

use crate::FlatArtPipeline;
use std::collections::HashSet;
use step_studio_domain::{Error, MeshModel, Result, VectorModel};
use step_studio_ports::{
    ColourMapper, Exporter, MeshBuilder, RasterStages, ShapeFlattener, ShapeReader, Triangulator,
    VectorStages,
};

/// The adapters, one per port. A missing one makes its stage return
/// `Error::NotImplemented`.
#[derive(Default)]
pub(crate) struct Ports {
    pub raster: Option<Box<dyn RasterStages>>,
    pub mapper: Option<Box<dyn ColourMapper>>,
    pub mesher: Option<Box<dyn MeshBuilder>>,
    pub triangulator: Option<Box<dyn Triangulator>>,
    pub reader: Option<Box<dyn ShapeReader>>,
    pub flattener: Option<Box<dyn ShapeFlattener>>,
    pub vector: Option<Box<dyn VectorStages>>,
    pub vector_exporters: Vec<Box<dyn Exporter<VectorModel>>>,
    pub mesh_exporters: Vec<Box<dyn Exporter<MeshModel>>>,
}

/// Builds a [`FlatArtPipeline`]. Created by [`FlatArtPipeline::builder`].
#[derive(Default)]
pub struct FlatArtPipelineBuilder {
    ports: Ports,
}

impl FlatArtPipelineBuilder {
    /// Step 5, region painting (the only pixel stage flat art uses).
    pub fn raster_stages(mut self, adapter: Box<dyn RasterStages>) -> Self {
        self.ports.raster = Some(adapter);
        self
    }

    /// Step 4.
    pub fn colour_mapper(mut self, adapter: Box<dyn ColourMapper>) -> Self {
        self.ports.mapper = Some(adapter);
        self
    }

    /// Step 6, with [`PipelineBuilder::triangulator`].
    pub fn mesh_builder(mut self, adapter: Box<dyn MeshBuilder>) -> Self {
        self.ports.mesher = Some(adapter);
        self
    }

    pub fn triangulator(mut self, adapter: Box<dyn Triangulator>) -> Self {
        self.ports.triangulator = Some(adapter);
        self
    }

    /// Step 1.
    pub fn shape_reader(mut self, adapter: Box<dyn ShapeReader>) -> Self {
        self.ports.reader = Some(adapter);
        self
    }

    /// Step 2.
    pub fn shape_flattener(mut self, adapter: Box<dyn ShapeFlattener>) -> Self {
        self.ports.flattener = Some(adapter);
        self
    }

    /// Steps 3 and 5 (detection and recolouring).
    pub fn vector_stages(mut self, adapter: Box<dyn VectorStages>) -> Self {
        self.ports.vector = Some(adapter);
        self
    }

    /// Step 7, for SVG and STEP. Can be called more than once.
    pub fn vector_exporter(mut self, adapter: Box<dyn Exporter<VectorModel>>) -> Self {
        self.ports.vector_exporters.push(adapter);
        self
    }

    /// Step 7, for 3MF. Can be called more than once, e.g. once per slicer dialect.
    pub fn mesh_exporter(mut self, adapter: Box<dyn Exporter<MeshModel>>) -> Self {
        self.ports.mesh_exporters.push(adapter);
        self
    }

    /// Fails when two exporters share an id.
    pub fn build(self) -> Result<FlatArtPipeline> {
        let mut ids = HashSet::new();
        let vector = self.ports.vector_exporters.iter().map(|e| e.id());
        let mesh = self.ports.mesh_exporters.iter().map(|e| e.id());
        for id in vector.chain(mesh) {
            if !ids.insert(id) {
                return Err(Error::InvalidInput(format!(
                    "two exporters have the id `{id}`"
                )));
            }
        }
        Ok(FlatArtPipeline::new(self.ports))
    }
}
