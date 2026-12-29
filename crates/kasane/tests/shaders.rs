//! The shaders pass naga's validation (syntax, names and types; not the values they compute): each function alone as plain
//! WGSL, and imported from the WESL package.

use naga::valid::{Capabilities, ValidationFlags, Validator};
use wesl::resolver::{PackageResolver, Router, VirtualResolver};
use wesl::{CompileOptions, Compiler};

fn validate(name: &str, wgsl: &str) {
    let module = naga::front::wgsl::parse_str(wgsl).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(wgsl)));
    Validator::new(ValidationFlags::all(), Capabilities::default())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(wgsl)));
}

#[test]
fn every_function_validates_alone_and_from_the_package() {
    use kasane::wgsl::{FROM_OKLAB, LINEAR_TO_SRGB, LUMA, OKLAB, SRGB_TO_LINEAR};
    for text in [OKLAB, FROM_OKLAB, LUMA, SRGB_TO_LINEAR, LINEAR_TO_SRGB] {
        validate(text, text);
    }
    let mut local = VirtualResolver::new();
    let main = "import kasane::color::{oklab, from_oklab, luma, srgb_to_linear, linear_to_srgb};
@fragment fn fs(@location(0) c: vec3<f32>) -> @location(0) vec4<f32> {
    let v = srgb_to_linear(c);
    return vec4(linear_to_srgb(from_oklab(oklab(v))), luma(v));
}";
    local.add_module("package::main".parse().unwrap(), main.into());
    let mut packages = PackageResolver::new();
    packages.add_package(&kasane::kasane::PACKAGE);
    let mut resolver = Router::new();
    resolver.mount_fallback_resolver(packages);
    resolver.mount_resolver("package".parse().unwrap(), local);
    let linked = Compiler::new(CompileOptions::default())
        .with_resolver(resolver)
        .compile_module(&"package::main".parse().unwrap())
        .unwrap_or_else(|e| panic!("{e}"));
    validate("main", &linked.syntax.to_string());
}
