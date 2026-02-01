use opencascade::{
    primitives::Shape,
    mesh::Mesh,
};
use three_d::*;


pub fn import_step() -> opencascade::primitives::Shape {
    let file = "/home/alex/Code/YouCanNotUnfold/test_cases/complex_objects/025_array_of_holes.step";
    let sf = Shape::read_step(file);

    let readstep = match sf {
        Ok(s) => s,
        Err(e) => {
            println!("{}", e.to_string());
            panic!()
        },
    };
    readstep
}


pub fn shape_to_mesh(shp: &opencascade::primitives::Shape) -> CpuMesh {
    occt_mesh_to_cpumesh(shp.mesh().unwrap())
}

pub fn shape_to_face_meshes(shp: &opencascade::primitives::Shape) -> Vec<CpuMesh> {
    shp.faces().map(|f| shape_to_mesh(&f.into())).collect::<Vec<_>>()
}


fn edge_transform(p1: Vec3, p2: Vec3) -> Mat4 {
    Mat4::from_translation(p1)
        * Into::<Mat4>::into(Quat::from_arc(
            vec3(1.0, 0.0, 0.0),
            (p2 - p1).normalize(),
            None,
        ))
        * Mat4::from_nonuniform_scale((p1 - p2).magnitude(), 1.0, 1.0)
}

pub fn get_edges(shp: &opencascade::primitives::Shape) -> Instances {
    let mut edge_transforms = vec![];
    for e in shp.edges() {
        let mut prev = None;
        for seg in e.approximation_segments(0.1, 0.1) {
            let this_vertex = Vector3::new(seg.x as f32, seg.y as f32, seg.z as f32);
            if let Some(last_vertex) = prev {
                edge_transforms.push(edge_transform(last_vertex, this_vertex));
            }
            prev = Some(this_vertex);
        }
    }
    Instances { transformations: edge_transforms, ..Default::default() }
}

fn occt_mesh_to_cpumesh(m: Mesh) -> CpuMesh {
    CpuMesh{
        positions: Positions::F64(m.vertices.iter().map(|v| Vector3::new(v.x, v.y, v.z)).collect()),
        indices: Indices::U32(m.indices.iter().map(|i| *i as u32).collect()),
        normals: Some(m.normals.iter().map(|v| Vector3::new(v.x as f32, v.y as f32, v.z as f32)).collect()),
        ..Default::default()
    }
}
