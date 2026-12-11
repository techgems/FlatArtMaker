//! A mesh model's parts as the browser takes them: a description per part,
//! and each part's vertices and triangles as flat buffers. Shared by every
//! applet's engine.

use crate::types::MeshPartInfo;
use step_studio_domain::{Error, Mesh, MeshModel, Result, Rgb};

pub fn part_infos(model: &MeshModel) -> Vec<MeshPartInfo> {
    model
        .parts
        .iter()
        .map(|part| MeshPartInfo {
            kind: part.kind,
            colour: part.colour,
            name: model.part_name(part).unwrap_or_default().to_owned(),
            display: model
                .palette
                .get(part.colour)
                .map_or(Rgb { r: 0, g: 0, b: 0 }, |c| c.display),
            slot: model.slot(part).map(|s| s.get()),
        })
        .collect()
}

fn part_mesh(model: &MeshModel, part: usize) -> Result<&Mesh> {
    let count = model.parts.len();
    model
        .parts
        .get(part)
        .map(|p| &p.mesh)
        .ok_or_else(|| Error::InvalidInput(format!("no part {part}: there are {count}")))
}

/// The part's vertices as x, y, z triples in mm, z up.
pub fn positions(model: &MeshModel, part: usize) -> Result<Vec<f32>> {
    let mesh = part_mesh(model, part)?;
    Ok(mesh
        .vertices
        .iter()
        .flat_map(|v| [v.x.0 as f32, v.y.0 as f32, v.z.0 as f32])
        .collect())
}

/// The part's triangles as vertex-index triples, anticlockwise seen from
/// outside.
pub fn indices(model: &MeshModel, part: usize) -> Result<Vec<u32>> {
    let mesh = part_mesh(model, part)?;
    Ok(mesh.triangles.iter().flatten().copied().collect())
}
