//! Loading try-sculta's GLBs (tests/fixtures/sculta): their nodes as a
//! tree, parents first, meshes once, colors and glow from materials;
//! and what is not supported yet refused by name.

use std::path::{Path, PathBuf};

use graphics_gltf::{Model, load, parse};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/sculta")
        .join(name)
}

fn names(m: &Model) -> Vec<&str> {
    m.nodes.iter().map(|n| n.name.as_str()).collect()
}

#[test]
fn the_robot_arm_keeps_its_nodes_names_and_shared_meshes() {
    let arm = load(&fixture("robot_arm_rig.glb")).unwrap();
    assert_eq!((arm.nodes.len(), arm.meshes.len()), (15, 7));
    assert_eq!(
        &names(&arm)[..4],
        ["robot_arm_rig", "base", "waist", "shoulder"]
    );
    // every parent comes before its children, counted from 1
    for (k, n) in arm.nodes.iter().enumerate() {
        assert!(
            n.parent >= 0 && (n.parent as usize) <= k,
            "{k}: {}",
            n.parent
        );
    }
    let at = |name: &str| arm.nodes.iter().position(|n| n.name == name).unwrap();
    assert_eq!(arm.nodes[at("waist")].parent, 1);
    assert_eq!(arm.nodes[at("shoulder")].parent as usize, at("waist") + 1);
    // the pins share one mesh, placed and scaled by their nodes
    let pins = ["elbow_pin", "shoulder_pin", "wrist_pin"].map(|p| arm.nodes[at(p)].mesh);
    assert!(pins[0].is_some() && pins.iter().all(|m| *m == pins[0]));
    assert_eq!(arm.nodes[at("wrist_pin")].rest[0], 0.17);
    assert_eq!(
        &arm.nodes[at("shoulder_pin")].rest[7..10],
        &[1.1818181, 1.1818181, 1.12]
    );
    // the joint grey of its material, linear as glTF gives it
    let grey = &arm.meshes[pins[0].unwrap()];
    assert_eq!(grey.vertices[0].color, [0.07323897, 0.08353512, 0.10048152]);
    assert_eq!(grey.surface.glow, [0.0; 3]);
    // its metal-roughness material, opaque
    let s = grey.surface;
    assert!(s.shaded && !s.translucent());
    assert_eq!((s.metallic, s.roughness), (0.7, 0.35));
    assert_eq!(arm.nodes[at("robot_arm_rig")].mesh, None);
}

#[test]
fn the_goblins_eyes_glow_by_their_emissive_strength() {
    let goblin = load(&fixture("goblin_rig.glb")).unwrap();
    assert_eq!((goblin.nodes.len(), goblin.meshes.len()), (30, 14));
    let eyes = goblin.nodes.iter().find(|n| n.name == "eyes").unwrap();
    let glow = goblin.meshes[eyes.mesh.unwrap()].surface.glow;
    let want = [0.7874123 * 1.5, 0.4479884 * 1.5, 0.010022826 * 1.5];
    for (g, w) in glow.iter().zip(want) {
        assert!((g - w).abs() < 1e-5, "{glow:?}");
    }
}

#[test]
fn the_castles_sea_is_translucent_and_its_stone_opaque() {
    let castle = load(&fixture("castle_coast.glb")).unwrap();
    let translucent: Vec<f32> = castle
        .meshes
        .iter()
        .filter(|m| m.surface.translucent())
        .map(|m| m.surface.alpha)
        .collect();
    assert_eq!(
        translucent,
        [0.55],
        "only the sea (alphaMode BLEND, alpha 0.55)"
    );
}

#[test]
fn alpha_follows_the_alpha_mode() {
    // OPAQUE ignores alpha; MASK keeps what reaches the cutoff
    let alpha = |mode: &str, cutoff: f64| {
        let m = parse(&edited(|j| {
            j["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] =
                serde_json::json!([0.5, 0.5, 0.5, 0.4]);
            j["materials"][0]["alphaMode"] = serde_json::json!(mode);
            j["materials"][0]["alphaCutoff"] = serde_json::json!(cutoff);
        }))
        .unwrap();
        m.meshes[0].surface.alpha
    };
    assert_eq!(alpha("OPAQUE", 0.5), 1.0);
    assert_eq!(alpha("BLEND", 0.5), 0.4);
    assert_eq!(alpha("MASK", 0.5), 0.0);
    assert_eq!(alpha("MASK", 0.3), 1.0);
}

#[test]
fn the_castle_loads_whole() {
    let castle = load(&fixture("castle_coast.glb")).unwrap();
    assert_eq!((castle.nodes.len(), castle.meshes.len()), (23, 22));
    let vertices: usize = castle.meshes.iter().map(|m| m.vertices.len()).sum();
    assert!(vertices > 10_000, "{vertices}");
    for m in &castle.meshes {
        assert_eq!(m.indices.len() % 3, 0);
        assert!(
            m.vertices
                .iter()
                .all(|v| v.normal.iter().any(|&c| c != 0.0))
        );
    }
}

/// The arm's GLB with its JSON chunk changed by `edit`.
fn edited(edit: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let bytes = std::fs::read(fixture("robot_arm_rig.glb")).unwrap();
    let length = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let mut json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + length]).unwrap();
    edit(&mut json);
    let mut text = serde_json::to_vec(&json).unwrap();
    while !text.len().is_multiple_of(4) {
        text.push(b' ');
    }
    let rest = &bytes[20 + length..];
    let total = 12 + 8 + text.len() + rest.len();
    let mut out = Vec::new();
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend((total as u32).to_le_bytes());
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(text);
    out.extend(rest);
    out
}

#[test]
fn an_unchanged_copy_still_loads() {
    assert_eq!(parse(&edited(|_| ())).unwrap().nodes.len(), 15);
}

#[test]
fn what_is_not_supported_yet_is_refused_by_name() {
    let err = |edit: fn(&mut serde_json::Value)| parse(&edited(edit)).unwrap_err();
    assert!(err(|j| j["skins"] = serde_json::json!([{"joints": [1]}])).contains("skins"));
    let textures = err(|j| {
        j["images"] = serde_json::json!([{"uri": "wall.png"}]);
        j["textures"] = serde_json::json!([{"source": 0}]);
    });
    assert!(textures.contains("outside the GLB"), "{textures}");
    let required = err(|j| {
        j["extensionsUsed"] = serde_json::json!(["KHR_draco_mesh_compression"]);
        j["extensionsRequired"] = serde_json::json!(["KHR_draco_mesh_compression"]);
    });
    assert!(
        required.contains("KHR_draco_mesh_compression"),
        "{required}"
    );
    let version = err(|j| j["asset"]["version"] = serde_json::json!("1.0"));
    assert!(version.contains("glTF 2.0"), "{version}");
    let lines = err(|j| j["meshes"][0]["primitives"][0]["mode"] = serde_json::json!(1));
    assert!(lines.contains("triangles"), "{lines}");
}

#[test]
fn files_that_are_not_glb_are_errors_with_their_path() {
    assert!(
        parse(b"not a model")
            .unwrap_err()
            .contains("not a glTF 2.0")
    );
    let missing = load(Path::new("no/such.glb")).unwrap_err();
    assert!(missing.contains("no/such.glb"), "{missing}");
    let readme = load(&fixture("README.md")).unwrap_err();
    assert!(
        readme.contains("README.md") && readme.contains("not a glTF 2.0"),
        "{readme}"
    );
}
