//! Windows without a screen: XETAL_HEADLESS=1 gives a window's target
//! and the scripted events of XETAL_EVENTS, as a host would deliver a
//! real window's; without a host and without it, a window is refused
//! with a message. Keys and the mouse as a program polls them
//! (graphics-ops' Controls, tested there).

use std::process::Command;

use xetal_ext_loader::{Array, ArrayData, CallError, Registry, Value};

fn registry() -> Registry {
    let mut r = Registry::new();
    r.load_static(xetal_ext_graphics::__xetal_extension::descriptor)
        .unwrap();
    r
}

fn call(r: &Registry, f: &str, args: &[Value]) -> Result<Value, CallError> {
    r.call("graphics", f, args)
}

fn size(w: f64, h: f64) -> Value {
    Value::Array(Array::vector(ArrayData::Float(vec![w, h])).unwrap())
}

fn text(v: Value) -> String {
    match v {
        Value::Text(t) => t,
        other => panic!("expected text, got {other:?}"),
    }
}

/// Opens the GPU, or says why this host cannot (no adapter: skip).
fn opened(r: &Registry) -> bool {
    match call(r, "open", &[Value::Text("auto".into())]) {
        Ok(_) => true,
        Err(e) => {
            eprintln!("SKIP: {e}");
            false
        }
    }
}

/// Runs the test `name` again in a child process with `env` set (the
/// window reads its environment; setting it here would need unsafe).
fn in_child(name: &str, env: &[(&str, &str)]) {
    let exe = std::env::current_exe().unwrap();
    let mut child = Command::new(exe);
    child
        .args([name, "--exact", "--nocapture"])
        .env("XETAL_WINDOW_CHILD", "1");
    for (k, v) in env {
        child.env(k, v);
    }
    let out = child.output().unwrap();
    let said =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    assert!(said.contains("1 passed"), "{said}");
}

fn is_child() -> bool {
    std::env::var_os("XETAL_WINDOW_CHILD").is_some()
}

#[test]
fn a_headless_window_reads_scripted_events_and_controls() {
    if !is_child() {
        let events = "key q,keydown w,drag 10 -4,click left 5 6,keyup w";
        return in_child(
            "a_headless_window_reads_scripted_events_and_controls",
            &[("XETAL_HEADLESS", "1"), ("XETAL_EVENTS", events)],
        );
    }
    let r = registry();
    if !opened(&r) {
        return;
    }
    let w = call(
        &r,
        "window",
        &[Value::Text("test".into()), size(64.0, 48.0)],
    )
    .unwrap();
    let next = || text(call(&r, "next", std::slice::from_ref(&w)).unwrap());
    let controls = || match call(&r, "controls", std::slice::from_ref(&w)).unwrap() {
        Value::Array(a) => match a.data().clone() {
            ArrayData::Float(v) => v,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    };
    assert_eq!(next(), "key q");
    assert_eq!(next(), "keydown w");
    assert_eq!(next(), "drag 10 -4");
    let mut held = vec![10.0, -4.0, 1.0];
    held.extend([0.0; 9]);
    assert_eq!(controls(), held);
    assert_eq!(next(), "click left 5 6");
    assert_eq!(next(), "keyup w");
    assert_eq!(controls(), vec![0.0; 12]);
    assert_eq!(next(), "close");
    assert_eq!(next(), "frame");
    // the window's target draws like any other, and releasing closes it
    let pair = match &w {
        Value::Int(id) => Value::Array(Array::vector(ArrayData::Int(vec![*id, 0])).unwrap()),
        other => panic!("{other:?}"),
    };
    let none = Value::Array(Array::vector(ArrayData::Int(vec![])).unwrap());
    assert_eq!(call(&r, "render", &[pair, none]).unwrap(), Value::Int(0));
    call(&r, "release", std::slice::from_ref(&w)).unwrap();
    let e = call(&r, "next", &[w]).unwrap_err();
    assert!(e.to_string().contains("is not an open window"), "{e}");
}

#[test]
fn without_a_host_a_window_is_refused_and_nothing_is_left() {
    if !is_child() {
        return in_child(
            "without_a_host_a_window_is_refused_and_nothing_is_left",
            &[],
        );
    }
    let r = registry();
    if !opened(&r) {
        return;
    }
    let e = call(
        &r,
        "window",
        &[Value::Text("test".into()), size(64.0, 48.0)],
    )
    .unwrap_err();
    assert!(e.to_string().contains("xetal-xg"), "{e}");
    let live = match call(&r, "metrics", &[]).unwrap() {
        Value::Array(a) => a.data().clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(live, ArrayData::Int(vec![0, 0, 0, 0]));
}
