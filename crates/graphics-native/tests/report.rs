//! The text `xetal-gfx backends` prints.

use graphics_core::{Backend, Platform};
use graphics_native::report::{backends_all, backends_on};

#[test]
fn one_platform_lists_its_backends_marking_the_primary_and_the_choice() {
    let text = backends_on(Platform::Linux, Backend::Gl);
    assert_eq!(text, "linux: vulkan (primary), gl (selected)\n");
}

#[test]
fn the_primary_is_marked_selected_when_auto() {
    let text = backends_on(Platform::MacOs, Backend::Auto);
    assert_eq!(text, "macos: metal (primary, selected), vulkan\n");
}

#[test]
fn all_platforms_are_listed_in_order() {
    let text = backends_all();
    assert_eq!(
        text,
        "macos: metal (primary), vulkan\n\
         linux: vulkan (primary), gl\n\
         windows: dx12 (primary), vulkan, gl\n\
         android: vulkan (primary), gl\n\
         web: webgpu (primary)\n"
    );
}
