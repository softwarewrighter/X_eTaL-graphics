//! The graphics package as X_eTaL's host sees it: its manifest read
//! and its library loaded by xetal-ext-loader, both as a shared library
//! and linked statically, every function declared with its signature,
//! and every misuse an ABI error, never a panic.

use std::path::{Path, PathBuf};

use graphics_image::{Golden, Tolerance, load_png};
use xetal_ext_loader::{Array, ArrayData, CallError, Package, Registry, Value};

fn package() -> Package {
    Package::open(concat!(env!("CARGO_MANIFEST_DIR"), "/..")).unwrap()
}

/// Where cargo put this package's shared library: newer cargo builds
/// each unit in target/debug/build/PACKAGE/HASH/out, the library in
/// another HASH than the test binary, so the newest of those comes
/// first, then the test binary's directory and those above it (older
/// cargo, and `cargo build`'s copy in target/debug).
fn build_dirs() -> Vec<PathBuf> {
    let exe = std::env::current_exe().unwrap();
    let units = exe
        .ancestors()
        .find(|d| d.ends_with("build"))
        .map(|b| b.join(env!("CARGO_PKG_NAME")));
    let mut built: Vec<(std::time::SystemTime, PathBuf)> = units
        .and_then(|u| std::fs::read_dir(u).ok())
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let out = e.ok()?.path().join("out");
            let lib = std::fs::read_dir(&out).ok()?.find_map(|f| {
                let f = f.ok()?;
                let name = f.file_name().to_string_lossy().into_owned();
                name.starts_with("libxetal_ext_graphics.").then_some(f)
            })?;
            Some((lib.metadata().ok()?.modified().ok()?, out))
        })
        .collect();
    built.sort_by_key(|b| std::cmp::Reverse(b.0));
    let built = built.into_iter().map(|(_, dir)| dir);
    built
        .chain(exe.ancestors().skip(1).map(PathBuf::from))
        .collect()
}

fn both() -> [Registry; 2] {
    let mut dynamic = Registry::new();
    assert_eq!(
        dynamic.load_package(&package(), &build_dirs()).unwrap(),
        "graphics"
    );
    let mut statik = Registry::new();
    statik
        .load_static(xetal_ext_graphics::__xetal_extension::descriptor)
        .unwrap();
    [dynamic, statik]
}

fn floats(shape: &[usize], data: &[f64]) -> Value {
    Value::Array(Array::new(shape.to_vec(), ArrayData::Float(data.to_vec())).unwrap())
}

fn ints(data: &[i64]) -> Value {
    Value::Array(Array::vector(ArrayData::Int(data.to_vec())).unwrap())
}

fn int(v: Result<Value, CallError>) -> i64 {
    match v {
        Ok(Value::Int(i)) => i,
        other => panic!("expected an Int, got {other:?}"),
    }
}

#[test]
fn the_package_declares_every_function_with_its_signature() {
    let m = package();
    let m = m.manifest();
    assert_eq!(
        (m.name.as_str(), m.version.as_str(), m.abi),
        ("graphics", "0.1.0", 1)
    );
    for r in both() {
        let names: Vec<String> = r
            .functions("graphics")
            .iter()
            .map(|f| f.name.clone())
            .collect();
        assert_eq!(
            names,
            [
                "open",
                "capabilities",
                "metrics",
                "release",
                "target",
                "flat",
                "mesh",
                "grid",
                "sprites",
                "sprites_set",
                "instances",
                "transforms",
                "instances_set",
                "tree",
                "pose",
                "gltf",
                "node",
                "rest",
                "material",
                "glow",
                "lights",
                "relight",
                "sun",
                "shadows",
                "ambient",
                "skylight",
                "sky",
                "spray",
                "at",
                "post",
                "camera",
                "orbit",
                "eye",
                "fog",
                "render",
                "save",
                "window",
                "next",
                "controls"
            ]
        );
        assert_eq!(
            r.help("graphics", "render").unwrap(),
            "graphics/render : (Num a, Num b) => a -> b -> Int\n(target camera) render items: clear the target and draw the items (meshes, grids, sprites, instances, trees, skies, sprays; a set of lights lights them) in order; the draw calls made."
        );
    }
}

#[test]
fn a_program_draws_the_triangle_and_misuse_is_an_error() {
    let out = std::env::temp_dir().join(format!("xetal-ext-graphics-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    for (n, r) in both().iter().enumerate() {
        let call = |f: &str, args: &[Value]| r.call("graphics", f, args);
        if n == 0 {
            assert_eq!(
                call("camera", &[]),
                Err(CallError::Failed(
                    "graphics is not open: call open first".into()
                ))
            );
        }
        let backend = std::env::var("XETAL_GFX_BACKEND").unwrap_or_else(|_| "auto".into());
        let backend = match call("open", &[Value::Text(backend)]) {
            Ok(Value::Text(name)) => name,
            Err(CallError::Failed(e)) if e.starts_with("no ") && e.contains("adapter") => {
                eprintln!("SKIP: {e}");
                return;
            }
            other => panic!("open: {other:?}"),
        };
        let target = int(call("target", &[ints(&[256, 256])]));
        #[rustfmt::skip]
        let flat = int(call("flat", &[floats(&[3, 5], &[
            0.0, 0.7, 1.0, 0.0, 0.0,
            -0.7, -0.6, 0.0, 1.0, 0.0,
            0.7, -0.6, 0.0, 0.0, 1.0,
        ])]));
        let draws = call("render", &[ints(&[target, 0]), Value::Int(flat)]);
        assert_eq!(draws, Ok(Value::Int(1)));
        let png = out.join(format!("triangle-{n}.png"));
        let path = Value::Text(png.to_string_lossy().into());
        assert_eq!(call("save", &[Value::Int(target), path]), Ok(Value::Int(1)));
        let golden = Golden::new(
            root().join("tests/golden"),
            root().join("work/golden"),
            false,
        );
        let img = load_png(&png).unwrap();
        let tolerance = Tolerance {
            channel: 8,
            pixels: img.size.pixels() / 200,
        };
        match call("metrics", &[]) {
            Ok(Value::Array(a)) => assert_eq!(a.data(), &ArrayData::Int(vec![1, 1, 0, 2])),
            other => panic!("metrics: {other:?}"),
        }
        golden
            .check("triangle", &backend, &img, tolerance)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            call("release", &[Value::Int(5)]),
            Err(CallError::InvalidArgument("5 is not a graphics id".into()))
        );
        assert_eq!(
            call("release", &[Value::Float(1.5)]),
            Err(CallError::InvalidArgument(
                "1.5 is not a graphics id".into()
            ))
        );
        assert_eq!(
            call("flat", &[floats(&[7], &[0.0; 7])]),
            Err(CallError::InvalidArgument(
                "flat vertices: 7 Floats is not a whole number of triangles (5 a vertex, 15 a triangle)".into()
            ))
        );
        assert_eq!(
            call("grid", &[Value::Float(1.0), ints(&[0, 1])]),
            Err(CallError::InvalidArgument(
                "grid codes: a depth by width matrix, not a rank 1 array".into()
            ))
        );
        assert_eq!(
            call("open", &[Value::Text("glide".into())]),
            Err(CallError::Failed(
                "unknown backend 'glide' (valid: auto, metal, vulkan, dx12, gl, webgpu)".into()
            ))
        );
    }
}

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

#[test]
fn the_facade_binds_every_native_function_once() {
    let facade = std::fs::read_to_string(package().facade()).unwrap();
    let mut bound: Vec<&str> = facade
        .lines()
        .filter_map(|l| l.split("ffi:b_ind< \"graphics/").nth(1))
        .map(|rest| rest.trim_end_matches('"'))
        .collect();
    bound.sort_unstable();
    let [r, _] = both();
    let mut native: Vec<String> = r
        .functions("graphics")
        .iter()
        .map(|f| f.name.clone())
        .collect();
    native.sort_unstable();
    assert_eq!(bound, native);
    assert!(facade.contains("l:package := \"graphics\""));
}
