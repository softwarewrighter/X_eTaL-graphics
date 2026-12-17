//! Textures from a GLB (tests/fixtures/textured, written by tests/write):
//! its images decoded (PNG, JPEG) into each mesh's maps, TEXCOORD_0 and
//! TANGENT read, tangents computed where a normal map has none, and
//! what is still not supported refused by name.

mod write;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use graphics_gltf::{Model, load, parse};

fn path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/textured/textured.glb")
}

fn textured() -> Model {
    load(&path()).unwrap()
}

#[test]
fn the_fixture_is_what_its_writer_writes() {
    let bytes = write::textured();
    if std::env::var("XETAL_GFX_FIXTURES").is_ok_and(|v| v == "1") {
        std::fs::write(path(), &bytes).unwrap();
    }
    let on_disk = std::fs::read(path()).unwrap_or_default();
    assert!(
        on_disk == bytes,
        "tests/fixtures/textured/textured.glb is not what tests/write makes: \
         XETAL_GFX_FIXTURES=1 cargo test -p graphics-gltf --test textured writes it"
    );
}

#[test]
fn the_cubes_maps_are_decoded() {
    let m = textured();
    assert_eq!(m.meshes.len(), 2);
    let maps = &m.meshes[0].maps;
    let base = maps.base.as_ref().unwrap();
    assert_eq!((base.size.width, base.size.height), (64, 64));
    // the first tile is cream, the next orange (PNG decoded exactly)
    assert_eq!(&base.data[..4], &[236, 222, 188, 255]);
    assert_eq!(&base.data[8 * 4..8 * 4 + 4], &[224, 112, 48, 255]);
    // occlusion and metal-roughness share one image, decoded once
    let (mr, occlusion) = (
        maps.metal_rough.as_ref().unwrap(),
        maps.occlusion.as_ref().unwrap(),
    );
    assert!(Arc::ptr_eq(mr, occlusion));
    // the JPEG ring: cyan-ish where it glows, dark in the middle
    let glow = maps.emissive.as_ref().unwrap();
    let at = |x: usize, y: usize| &glow.data[(y * 64 + x) * 4..(y * 64 + x) * 4 + 3];
    assert!(
        at(32, 11)[2] > 200 && at(32, 11)[0] < 100,
        "{:?}",
        at(32, 11)
    );
    assert!(at(32, 32).iter().all(|&c| c < 30), "{:?}", at(32, 32));
    assert!(maps.normal.is_some());
    let s = m.meshes[0].surface;
    assert!(s.shaded && !s.translucent());
    assert_eq!((s.metallic, s.roughness), (1.0, 1.0));
}

#[test]
fn texture_coordinates_are_read_and_tangents_computed() {
    let m = textured();
    let cube = &m.meshes[0];
    assert_eq!(cube.vertices.len(), 24);
    // the front face's corners: u right, the image's rows downward
    let uvs: Vec<[f32; 2]> = cube.vertices[..4].iter().map(|v| v.uv).collect();
    assert_eq!(uvs, [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    // no TANGENT in the file: each face's runs along its u, the
    // bitangent (normal x tangent) toward the image's up
    for (k, v) in cube.vertices.iter().enumerate() {
        let face = k / 4;
        let u = [
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        ][face];
        let t = v.tangent;
        let off = (0..3).map(|c| (t[c] - u[c]).abs()).fold(0.0, f32::max);
        assert!(off < 1e-5 && t[3] == 1.0, "vertex {k}: {t:?}");
    }
    // the panel's own TANGENT, as written
    assert!(
        m.meshes[1]
            .vertices
            .iter()
            .all(|v| v.tangent == [1.0, 0.0, 0.0, 1.0])
    );
}

#[test]
fn a_normal_maps_scale_is_applied_to_its_texels() {
    let m = textured();
    let (cube, panel) = (&m.meshes[0].maps, &m.meshes[1].maps);
    assert!(panel.base.is_none() && panel.emissive.is_none() && panel.occlusion.is_none());
    let (full, scaled) = (
        cube.normal.as_ref().unwrap(),
        panel.normal.as_ref().unwrap(),
    );
    // a dome's right side leans right; at 0.6 it leans less
    let at = |img: &graphics_image::Rgba8| {
        let k = (8 * 64 + 13) * 4;
        img.data[k..k + 3]
            .iter()
            .map(|&c| f32::from(c) / 255.0 * 2.0 - 1.0)
            .collect::<Vec<_>>()
    };
    let (a, b) = (at(full), at(scaled));
    assert!(a[0] > 0.3, "{a:?}");
    assert!(
        (b[0] / b[2] - 0.6 * a[0] / a[2]).abs() < 0.03,
        "{a:?} {b:?}"
    );
    // where it is flat it stays flat
    assert_eq!(&scaled.data[..3], &full.data[..3]);
}

/// The fixture with its JSON changed by `edit`.
fn edited(edit: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let bytes = write::textured();
    let length = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let mut json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + length]).unwrap();
    edit(&mut json);
    let mut text = serde_json::to_vec(&json).unwrap();
    while !text.len().is_multiple_of(4) {
        text.push(b' ');
    }
    let rest = &bytes[20 + length..];
    let mut out = Vec::new();
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend(((20 + text.len() + rest.len()) as u32).to_le_bytes());
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(text);
    out.extend(rest);
    out
}

#[test]
fn what_textures_still_cannot_do_is_refused_by_name() {
    let err = |edit: fn(&mut serde_json::Value)| parse(&edited(edit)).unwrap_err();
    let second = err(|j| j["materials"][0]["emissiveTexture"]["texCoord"] = serde_json::json!(1));
    assert!(
        second.contains("TEXCOORD_1") && second.contains("emissive"),
        "{second}"
    );
    let alpha = err(|j| j["materials"][0]["alphaMode"] = serde_json::json!("BLEND"));
    assert!(
        alpha.contains("alpha") && alpha.contains("base color"),
        "{alpha}"
    );
    let outside = err(|j| j["images"][1] = serde_json::json!({"uri": "orm.png"}));
    assert!(
        outside.contains("image 1") && outside.contains("outside the GLB"),
        "{outside}"
    );
    let gif = err(|j| j["images"][0]["mimeType"] = serde_json::json!("image/gif"));
    assert!(
        gif.contains("image 0") && gif.contains("PNG and JPEG"),
        "{gif}"
    );
    let broken = err(|j| j["images"][2]["mimeType"] = serde_json::json!("image/png"));
    assert!(broken.contains("image 2"), "{broken}");
    // without TEXCOORD_0, a mesh with a map cannot be textured
    let bare = err(|j| {
        j["meshes"][0]["primitives"][0]["attributes"]
            .as_object_mut()
            .unwrap()
            .remove("TEXCOORD_0");
    });
    assert!(bare.contains("TEXCOORD_0"), "{bare}");
}

#[test]
fn a_mesh_without_maps_has_none() {
    let arm = load(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/sculta/robot_arm_rig.glb"),
    )
    .unwrap();
    assert!(arm.meshes.iter().all(|m| m.maps.is_empty()));
    assert!(
        arm.meshes
            .iter()
            .all(|m| m.vertices.iter().all(|v| v.tangent == [0.0; 4]))
    );
}
