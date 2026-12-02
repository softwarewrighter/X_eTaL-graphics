//! The cube mesh: 6 faces, 4 vertices each, outward normals, CCW.

use glam::Vec3;
use graphics_math::cube_mesh;

#[test]
fn the_cube_has_24_vertices_and_36_indices() {
    let (vertices, indices) = cube_mesh();
    assert_eq!(vertices.len(), 24);
    assert_eq!(indices.len(), 36);
    assert!(indices.iter().all(|&i| (i as usize) < vertices.len()));
}

#[test]
fn every_vertex_lies_on_the_unit_cube_with_a_unit_outward_normal() {
    let (vertices, _) = cube_mesh();
    for v in &vertices {
        let p = Vec3::from(v.position);
        let n = Vec3::from(v.normal);
        assert!((n.length() - 1.0).abs() < 1e-6);
        assert!(
            (p.dot(n) - 0.5).abs() < 1e-6,
            "on the face the normal points out of"
        );
        assert!(p.abs().max_element() <= 0.5 + 1e-6);
    }
}

#[test]
fn triangles_wind_counterclockwise_seen_from_outside() {
    let (vertices, indices) = cube_mesh();
    for t in indices.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(vertices[t[k] as usize].position));
        let n = Vec3::from(vertices[t[0] as usize].normal);
        assert!((b - a).cross(c - a).dot(n) > 0.0);
    }
}

#[test]
fn each_face_has_its_own_color() {
    let (vertices, _) = cube_mesh();
    let mut colors: Vec<[u32; 3]> = vertices
        .chunks(4)
        .map(|f| f[0].color.map(|c| (c * 255.0) as u32))
        .collect();
    colors.sort();
    colors.dedup();
    assert_eq!(colors.len(), 6);
}

#[test]
fn the_cube_maps_each_face_to_the_whole_plain_texture() {
    let (vertices, _) = cube_mesh();
    for face in vertices.chunks(4) {
        let mut uvs: Vec<[f32; 2]> = face.iter().map(|v| v.uv).collect();
        uvs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(uvs, [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]]);
        assert!(face.iter().all(|v| v.layer == 0), "plain: the color alone");
    }
}
