//! Collects the adapters a wiring crate hands in for the acrylic applet.

use super::AcrylicPipeline;
use std::collections::HashSet;
use step_studio_domain::{Error, MeshModel, Result, VectorModel};
use step_studio_ports::{
    Exporter, GapFinder, MeshBuilder, ShapeFlattener, ShapeReader, Triangulator, VectorStages,
};

/// The adapters, one per port. A missing one makes its stage return
/// `Error::NotImplemented`.
#[derive(Default)]
pub(crate) struct Ports {
    pub reader: Option<Box<dyn ShapeReader>>,
    pub flattener: Option<Box<dyn ShapeFlattener>>,
    pub vector: Option<Box<dyn VectorStages>>,
    pub gaps: Option<Box<dyn GapFinder>>,
    pub mesher: Option<Box<dyn MeshBuilder>>,
    pub triangulator: Option<Box<dyn Triangulator>>,
    pub vector_exporters: Vec<Box<dyn Exporter<VectorModel>>>,
    pub mesh_exporters: Vec<Box<dyn Exporter<MeshModel>>>,
}

/// Builds an [`AcrylicPipeline`]. Created by [`AcrylicPipeline::builder`].
#[derive(Default)]
pub struct AcrylicPipelineBuilder {
    ports: Ports,
}

impl AcrylicPipelineBuilder {
    /// Reading the SVG.
    pub fn shape_reader(mut self, adapter: Box<dyn ShapeReader>) -> Self {
        self.ports.reader = Some(adapter);
        self
    }

    /// Keeping the visible parts.
    pub fn shape_flattener(mut self, adapter: Box<dyn ShapeFlattener>) -> Self {
        self.ports.flattener = Some(adapter);
        self
    }

    /// Detecting the colours, and recolouring the faces into the two roles.
    pub fn vector_stages(mut self, adapter: Box<dyn VectorStages>) -> Self {
        self.ports.vector = Some(adapter);
        self
    }

    /// Finding gaps in the lines' outline.
    pub fn gap_finder(mut self, adapter: Box<dyn GapFinder>) -> Self {
        self.ports.gaps = Some(adapter);
        self
    }

    /// The mesh, with [`AcrylicPipelineBuilder::triangulator`].
    pub fn mesh_builder(mut self, adapter: Box<dyn MeshBuilder>) -> Self {
        self.ports.mesher = Some(adapter);
        self
    }

    pub fn triangulator(mut self, adapter: Box<dyn Triangulator>) -> Self {
        self.ports.triangulator = Some(adapter);
        self
    }

    /// STEP. Can be called more than once.
    pub fn vector_exporter(mut self, adapter: Box<dyn Exporter<VectorModel>>) -> Self {
        self.ports.vector_exporters.push(adapter);
        self
    }

    /// 3MF. Can be called more than once, e.g. once per slicer dialect.
    pub fn mesh_exporter(mut self, adapter: Box<dyn Exporter<MeshModel>>) -> Self {
        self.ports.mesh_exporters.push(adapter);
        self
    }

    /// Fails when two exporters share an id.
    pub fn build(self) -> Result<AcrylicPipeline> {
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
        Ok(AcrylicPipeline::new(self.ports))
    }
}
