//! Backend names: parsing, printing, rejection (plan P5).

use graphics_core::{Backend, Error};

#[test]
fn every_name_parses_and_prints_back() {
    for b in Backend::ALL {
        let name = b.to_string();
        assert_eq!(name.parse::<Backend>(), Ok(b), "{name}");
    }
}

#[test]
fn names_are_the_documented_ones() {
    let names: Vec<String> = Backend::ALL.iter().map(|b| b.to_string()).collect();
    assert_eq!(names, ["auto", "metal", "vulkan", "dx12", "gl", "webgpu"]);
}

#[test]
fn parsing_ignores_case() {
    assert_eq!("Metal".parse::<Backend>(), Ok(Backend::Metal));
    assert_eq!("DX12".parse::<Backend>(), Ok(Backend::Dx12));
}

#[test]
fn unknown_name_is_rejected_with_the_valid_names() {
    let err = "directx".parse::<Backend>().unwrap_err();
    assert_eq!(err, Error::UnknownBackend("directx".to_string()));
    assert_eq!(
        err.to_string(),
        "unknown backend 'directx' (valid: auto, metal, vulkan, dx12, gl, webgpu)"
    );
}

#[test]
fn empty_name_is_rejected() {
    assert!("".parse::<Backend>().is_err());
}

#[test]
fn no_adapter_names_the_backend_and_what_to_check() {
    let err = Error::NoAdapter(Backend::Vulkan);
    assert_eq!(
        err.to_string(),
        "no vulkan adapter found (is a vulkan driver installed and the GPU supported?)"
    );
}
