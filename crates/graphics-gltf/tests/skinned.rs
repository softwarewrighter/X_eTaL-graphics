//! Skins from a GLB (tests/fixtures/skinned, written by
//! graphics-gltf-write): JOINTS_0 and WEIGHTS_0 a vertex, a skin's
//! joints counted as the tree counts its nodes, its inverse bind
//! matrices; and what skins cannot do yet refused by name.

use std::path::{Path, PathBuf};

use glam::{Mat4, Vec3};
use graphics_gltf::{Model, load, parse};
use graphics_tree::Tree;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
}

fn rigid() -> Vec<u8> {
    std::fs::read(fixtures().join("sculta/goblin_rig.glb")).unwrap()
}

/// `bytes` are what `name` holds (written there when asked).
fn holds(name: &str, bytes: &[u8]) {
    let path = fixtures().join("skinned").join(name);
    if std::env::var("XETAL_GFX_FIXTURES").is_ok_and(|v| v == "1") {
        std::fs::write(&path, bytes).unwrap();
    }
    let on_disk = std::fs::read(&path).unwrap_or_default();
    assert!(
        on_disk == bytes,
        "tests/fixtures/skinned/{name} is not what graphics-gltf-write makes: \
         XETAL_GFX_FIXTURES=1 cargo test -p graphics-gltf --test skinned writes it"
    );
}

#[test]
fn the_fixtures_are_what_their_writer_writes() {
    holds("tube.glb", &graphics_gltf_write::tube());
    holds(
        "goblin.glb",
        &graphics_gltf_write::goblin(&rigid()).unwrap(),
    );
}

fn tube() -> Model {
    parse(&graphics_gltf_write::tube()).unwrap()
}

#[test]
fn the_tubes_skin_is_its_three_joints() {
    let m = tube();
    let names: Vec<&str> = m.nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["tube", "base", "bend", "tip"]);
    assert_eq!((m.nodes[0].skin, m.nodes[1].skin), (Some(0), None));
    assert_eq!(m.skins.len(), 1);
    assert_eq!(m.skins[0].joints, [1, 2, 3]);
    let down = |y: f32| Mat4::from_translation(Vec3::new(0.0, -y, 0.0));
    assert_eq!(m.skins[0].inverse_binds, [down(0.0), down(0.4), down(0.8)]);
}

#[test]
fn each_vertex_is_weighted_by_its_height() {
    let m = tube();
    let mesh = &m.meshes[0];
    let influences = mesh.influences.as_ref().unwrap();
    assert_eq!(influences.len(), mesh.vertices.len());
    for (v, i) in mesh.vertices.iter().zip(influences) {
        // the weight a vertex gives joint j, however it is listed
        let on = |j: u32| -> f32 {
            (0..4)
                .filter(|&k| i.joints[k] == j)
                .map(|k| i.weights[k])
                .sum()
        };
        let y = v.position[1];
        assert!((i.weights.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        let expected = match y {
            y if y < 0.3 => [1.0, 0.0, 0.0],
            y if (y - 0.4).abs() < 1e-6 => [0.5, 0.5, 0.0],
            y if (0.5..0.7).contains(&y) => [0.0, 1.0, 0.0],
            y if y > 0.9 => [0.0, 0.0, 1.0],
            _ => continue,
        };
        assert!(
            (0..3).all(|j| (on(j) - expected[j as usize]).abs() < 1e-5),
            "at {y}: {i:?}"
        );
    }
}

#[test]
fn the_skinned_goblin_stands_where_the_rigid_one_does() {
    let rigid = parse(&rigid()).unwrap();
    let skinned = load(&fixtures().join("skinned/goblin.glb")).unwrap();
    let names = |m: &Model| -> Vec<(String, i64)> {
        m.nodes.iter().map(|n| (n.name.clone(), n.parent)).collect()
    };
    assert_eq!(names(&skinned), names(&rigid));
    assert_eq!(skinned.skins[0].joints, (0..30).collect::<Vec<_>>());
    // each part, moved by its node's place at rest, is the skinned one
    let parents: Vec<i64> = rigid.nodes.iter().map(|n| n.parent).collect();
    let rest: Vec<f64> = rigid
        .nodes
        .iter()
        .flat_map(|n| n.rest.map(f64::from))
        .collect();
    let tree = Tree::new(&parents, &rest, &[]).unwrap();
    let world = tree.posed(&rest).unwrap().world;
    for (k, (r, s)) in rigid.nodes.iter().zip(&skinned.nodes).enumerate() {
        let (Some(rm), Some(sm)) = (r.mesh, s.mesh) else {
            assert_eq!((r.mesh, s.mesh, s.skin), (None, None, None));
            continue;
        };
        assert_eq!(s.skin, Some(0));
        let (rm, sm) = (&rigid.meshes[rm], &skinned.meshes[sm]);
        assert_eq!(rm.surface, sm.surface, "{}", r.name);
        assert!(
            sm.influences
                .as_ref()
                .unwrap()
                .iter()
                .all(|i| i.joints[0] as usize == k)
        );
        let bind = skinned.skins[0].inverse_binds[k].inverse();
        for (a, b) in rm.vertices.iter().zip(&sm.vertices) {
            let placed = world[k].transform_point3(a.position.into());
            assert!(placed.distance(b.position.into()) < 1e-4, "{}", r.name);
            let bound = bind.transform_point3(a.position.into());
            assert!(bound.distance(b.position.into()) < 1e-4, "{}", r.name);
        }
    }
}

/// The tube's attributes, as JSON.
fn attributes(j: &serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    j["meshes"][0]["primitives"][0]["attributes"]
        .as_object()
        .unwrap()
        .clone()
}

/// The tube with its JSON changed by `edit`.
fn edited(edit: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    graphics_gltf_write::edited(&graphics_gltf_write::tube(), edit)
}

#[test]
fn a_skins_joints_follow_the_nodes_when_they_are_reordered() {
    // the nodes written children first: the tree puts parents first
    let m = parse(&edited(|j| {
        j["nodes"] = serde_json::json!([
            {"name": "tip", "translation": [0.0, 0.4, 0.0]},
            {"name": "bend", "translation": [0.0, 0.4, 0.0], "children": [0]},
            {"name": "base", "children": [1]},
            {"name": "tube", "mesh": 0, "skin": 0},
        ]);
        j["scenes"][0]["nodes"] = serde_json::json!([3, 2]);
        j["skins"][0]["joints"] = serde_json::json!([2, 1, 0]);
    }))
    .unwrap();
    let names: Vec<&str> = m.nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["tube", "base", "bend", "tip"]);
    assert_eq!(m.skins[0].joints, [1, 2, 3]);
    assert_eq!(m.nodes[0].skin, Some(0));
}

#[test]
fn without_inverse_binds_a_skin_is_bound_where_it_stands() {
    let m = parse(&edited(|j| {
        j["skins"][0]
            .as_object_mut()
            .unwrap()
            .remove("inverseBindMatrices");
    }))
    .unwrap();
    assert_eq!(m.skins[0].inverse_binds, [Mat4::IDENTITY; 3]);
}

#[test]
fn what_skins_cannot_do_is_refused_by_name() {
    let err = |edit: fn(&mut serde_json::Value)| parse(&edited(edit)).unwrap_err();
    let unweighted = err(|j| {
        j["meshes"][0]["primitives"][0]["attributes"]
            .as_object_mut()
            .unwrap()
            .remove("WEIGHTS_0");
    });
    assert!(
        unweighted.contains("JOINTS_0 without WEIGHTS_0"),
        "{unweighted}"
    );
    let more = err(|j| {
        let mut a = attributes(j);
        a.insert("JOINTS_1".into(), a["JOINTS_0"].clone());
        a.insert("WEIGHTS_1".into(), a["WEIGHTS_0"].clone());
        j["meshes"][0]["primitives"][0]["attributes"] = serde_json::json!(a);
    });
    assert!(more.contains("JOINTS_1") && more.contains("four"), "{more}");
    let outside = err(|j| {
        j["nodes"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"name": "loose"}));
        j["skins"][0]["joints"] = serde_json::json!([1, 2, 4]);
    });
    assert!(
        outside.contains("skin 0") && outside.contains("not in the scene"),
        "{outside}"
    );
    let bare = err(|j| {
        let mut a = attributes(j);
        a.remove("JOINTS_0");
        a.remove("WEIGHTS_0");
        j["meshes"][0]["primitives"][0]["attributes"] = serde_json::json!(a);
    });
    assert!(
        bare.contains("node 1 (tube)") && bare.contains("JOINTS_0"),
        "{bare}"
    );
    let short = err(|j| j["skins"][0]["joints"] = serde_json::json!([1, 2]));
    assert!(
        short.contains("skin 0 (tube)") && short.contains("2 joints but 3"),
        "{short}"
    );
    let past = err(|j| {
        j["skins"][0] = serde_json::json!({"joints": [1, 2]});
    });
    assert!(
        past.contains("node 1 (tube)") && past.contains("joint 3 of a skin of 2"),
        "{past}"
    );
}
