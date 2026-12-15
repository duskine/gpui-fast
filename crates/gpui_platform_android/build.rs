#![allow(clippy::disallowed_methods, reason = "build scripts are exempt")]

fn main() {
    // Android uses wgpu/Vulkan. Shaders are WGSL and are handled by
    // gpui_renderer_wgpu / wgpu's naga pipeline, so there is no native
    // shader compiler step here (unlike Apple's Metal build).
}
