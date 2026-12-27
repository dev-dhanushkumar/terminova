use glam::{Mat4, Vec3};
use std::path::Path;
use terminova_render::Vertex;

pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

type CubeFace = ([f32; 3], [f32; 3], [[f32; 3]; 4]);

// Load a `.glb` file into a singlr centered, unit-scaled mesh
pub fn load_glb(path: impl AsRef<Path>) -> Result<MeshData, String> {
    let (doc, buffers, _images) =
        gltf::import(path).map_err(|err| format!("Failed to load glTF: {err}"))?;

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    if let Some(scene) = doc.default_scene().or_else(|| doc.scenes().next()) {
        for node in scene.nodes() {
            visit_node(&node, Mat4::IDENTITY, &buffers, &mut vertices, &mut indices);
        }
    }

    if vertices.is_empty() {
        return Err("glTF file contained no renderable mesh primitives".into());
    }

    normalize_mesh(&mut vertices);
    Ok(MeshData { vertices, indices })
}

fn visit_node(
    node: &gltf::Node,
    parent_tranform: Mat4,
    buffers: &[gltf::buffer::Data],
    out_vertices: &mut Vec<Vertex>,
    out_indices: &mut Vec<u32>,
) {
    let local = Mat4::from_cols_array_2d(&node.transform().matrix());
    let world = parent_tranform * local;

    if let Some(mesh) = node.mesh() {
        for primitive in mesh.primitives() {
            if primitive.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }

            let reader = primitive.reader(|buf| Some(&buffers[buf.index()]));
            let Some(position) = reader.read_positions() else {
                continue;
            };

            let normals: Vec<[f32; 3]> = reader
                .read_normals()
                .map(|iter| iter.collect())
                .unwrap_or_default();

            let base_color = primitive
                .material()
                .pbr_metallic_roughness()
                .base_color_factor();

            let color = [base_color[0], base_color[1], base_color[2]];

            let vertex_offset = out_vertices.len() as u32;

            for (i, pos) in position.enumerate() {
                let p = world.transform_point3(Vec3::from(pos));
                let raw_n = normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
                let n = world
                    .transform_point3(Vec3::from(raw_n))
                    .normalize_or_zero();
                let n = if n.length_squared() > 0.0 { n } else { Vec3::Y };

                out_vertices.push(Vertex {
                    position: p.to_array(),
                    normal: n.to_array(),
                    color,
                });
            }

            if let Some(read_indices) = reader.read_indices() {
                for idx in read_indices.into_u32() {
                    out_indices.push(vertex_offset + idx);
                }
            } else {
                let count = out_vertices.len() as u32 - vertex_offset;
                for i in 0..count {
                    out_indices.push(vertex_offset + i);
                }
            }
        }
    }

    for child in node.children() {
        visit_node(&child, world, buffers, out_vertices, out_indices);
    }
}

// Centers the mesh at (0,0,0) and scales it so its largest dimensions fits neatly in view
fn normalize_mesh(verices: &mut [Vertex]) {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);

    for v in verices.iter() {
        let p = Vec3::from(v.position);
        min = min.min(p);
        max = max.max(p);
    }

    let center = (min + max) * 0.5;
    let extent = (max - min).max_element().max(1e-5);
    let scale = 1.6 / extent;

    for v in verices.iter_mut() {
        let p = (Vec3::from(v.position) - center) * scale;
        v.position = p.to_array();
    }
}

// Build-in colored 3D cube so you can test the toon renderer before adding a `.glb` file
pub fn test_cube() -> MeshData {
    let faces: [CubeFace; 6] = [
        // Front (+Z)
        (
            [0.0, 0.0, 1.0],
            [0.45, 0.82, 1.0],
            [
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, -0.5],
            ],
        ),
        // Back (-Z)
        (
            [0.0, 0.0, -1.0],
            [1.0, 0.55, 0.72],
            [
                [0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [0.5, 0.5, -0.5],
            ],
        ),
        // Right (+X)
        (
            [1.0, 0.0, 0.0],
            [1.0, 0.80, 0.45],
            [
                [0.5, -0.5, 0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [0.5, 0.5, 0.5],
            ],
        ),
        // Left (-X)
        (
            [-1.0, 0.0, 0.0],
            [1.0, 0.80, 0.45],
            [
                [-0.5, -0.5, 0.5],
                [-0.5, -0.5, 0.5],
                [-0.5, 0.5, 0.5],
                [-0.5, 0.5, -0.5],
            ],
        ),
        // Top (+Y)
        (
            [0.0, 1.0, 0.0],
            [0.75, 0.65, 1.0],
            [
                [-0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
            ],
        ),
        // Bottom (-Y)
        (
            [0.0, -1.0, 0.0],
            [0.35, 0.45, 0.65],
            [
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, -0.5, 0.5],
                [-0.5, -0.5, 0.5],
            ],
        ),
    ];

    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    for (normal, color, corners) in faces {
        let base = vertices.len() as u32;
        for position in corners {
            vertices.push(Vertex {
                position,
                normal,
                color,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    MeshData { vertices, indices }
}
