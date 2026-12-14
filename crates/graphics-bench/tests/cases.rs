//! The cases the bench runs and the JSON it writes.

use graphics_bench::{
    BENCH_SCHEMA, BenchFile, COUNTS, CaseResult, Environment, ROOM_LIGHTS, Rows, cases,
};
use graphics_wgpu::Scene;

#[test]
fn the_cases_are_the_scenes_the_field_at_each_count_and_rows_then_the_rooms() {
    let names: Vec<String> = cases().iter().map(|c| c.name()).collect();
    assert_eq!(names.len(), 3 + 2 * COUNTS.len() + ROOM_LIGHTS.len() + 2);
    assert_eq!(
        &names[..4],
        ["triangle", "cube", "maze", "instancing-100-every"]
    );
    assert_eq!(names[2 + 2 * COUNTS.len()], "instancing-100000-tenth");
    assert_eq!(
        &names[3 + 2 * COUNTS.len()..],
        [
            "rooms-16",
            "rooms-256",
            "rooms-1024",
            "rooms-256-unshadowed",
            "rooms-256-unfinished"
        ]
    );
    let counted = |s: Scene| matches!(s, Scene::Instancing | Scene::Rooms);
    assert!(cases().iter().all(|c| counted(c.scene) == (c.count > 0)));
}

#[test]
fn a_rooms_case_moves_its_lights_with_the_frames() {
    let all = cases();
    let rooms = all[all.len() - 3];
    let unshadowed = all[all.len() - 2].params(0).rooms;
    let unfinished = all[all.len() - 1].params(0).rooms;
    assert!(rooms.params(0).rooms.shadows && !unshadowed.shadows && unfinished.shadows);
    assert!(rooms.params(0).rooms.finished && unshadowed.finished && !unfinished.finished);
    assert_eq!(rooms.params(0).rooms.lights, 1024);
    assert_eq!(rooms.params(90).rooms.time, 1.5);
    assert_eq!(rooms.params(0).camera, Scene::Rooms.start().unwrap());
}

#[test]
fn a_tenth_case_sends_the_frames_tenth_and_every_sends_all() {
    let all = cases();
    let tenth = all.iter().find(|c| c.rows == Rows::Tenth).unwrap();
    assert_eq!(tenth.params(23).field.tenth, Some(3));
    assert_eq!(tenth.params(23).field.count, tenth.count);
    let every = all.iter().find(|c| c.scene == Scene::Instancing).unwrap();
    assert_eq!(every.params(23).field.tenth, None);
    assert_eq!("tenth".parse::<Rows>(), Ok(Rows::Tenth));
    assert!(
        "some"
            .parse::<Rows>()
            .unwrap_err()
            .contains("every or tenth")
    );
}

#[test]
fn a_bench_file_is_the_environment_then_a_flat_entry_a_case() {
    let environment = Environment {
        host: "h".into(),
        os: "macos".into(),
        arch: "aarch64".into(),
        gpu: "g".into(),
        driver: "".into(),
        driver_info: "".into(),
        backend: "metal".into(),
        mode: "offscreen".into(),
        width: 960,
        height: 720,
        vsync: false,
        samples: 4,
        screen_shared: "no".into(),
        runner: "rust".into(),
        commit: "abc".into(),
    };
    let result = CaseResult {
        case: "instancing-100-every".into(),
        scene: "instancing".into(),
        count: 100,
        rows: "every".into(),
        frames: 120,
        fps: 1000.0,
        mean_ms: 1.0,
        p50_ms: 1.0,
        p99_ms: 2.0,
        low_1pct_fps: 500.0,
        draw_calls_per_frame: 1.0,
        bytes_uploaded_per_frame: 3392.0,
    };
    let file = BenchFile {
        schema: BENCH_SCHEMA,
        environment,
        results: vec![result],
    };
    let json = serde_json::to_value(&file).unwrap();
    assert_eq!(json["schema"], 1);
    assert_eq!(json["environment"]["screen_shared"], "no");
    assert_eq!(json["results"][0]["mean_ms"], 1.0);
    let back: BenchFile = serde_json::from_value(json).unwrap();
    assert_eq!(back, file);
    assert!(file.results[0].line().starts_with("instancing-100-every"));
}
