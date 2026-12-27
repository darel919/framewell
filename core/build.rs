#[path = "src/render/gles/shaders/constants.rs"]
mod constants;
#[path = "src/color/gamut.rs"]
pub mod gamut;
#[path = "src/render/gles/shaders/stages.rs"]
mod stages;
#[path = "src/color/transfer_constants.rs"]
pub mod transfer_constants;

use stages::{ALL, Shader};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=src/render/gles/shaders");
    println!("cargo:rerun-if-changed=src/render/vulkan/kernel.comp");
    println!("cargo:rerun-if-changed=src/render/vulkan/surface_sample.glsl");
    println!("cargo:rerun-if-env-changed=GLSLC");
    println!("cargo:rerun-if-changed=src/color/gamut.rs");
    println!("cargo:rerun-if-changed=src/color/transfer_constants.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let constants = constants::source();
    fs::write(out.join("colour.glsl"), &constants).unwrap();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("android") {
        return;
    }
    let compiler = compiler();
    let mut entries = String::new();
    let kernels = ALL
        .into_iter()
        .map(|shader| (shader, false))
        .chain([(Shader::Fit, true), (Shader::Geometry, true)]);
    for (shader, surface) in kernels {
        let (source, names) = kernel(shader, &constants, surface);
        let name = if surface {
            format!("{shader:?}Surface")
        } else {
            format!("{shader:?}")
        };
        let path = out.join(format!("{name}.comp"));
        let binary = path.with_extension("spv");
        fs::write(&path, source).unwrap();
        let result = Command::new(&compiler)
            .args(["--target-env=vulkan1.1", "-O", "-o"])
            .arg(&binary)
            .arg(path)
            .status()
            .expect("Android NDK glslc is required to compile Vulkan shaders");
        assert!(result.success(), "Vulkan shader {name} failed");
        entries.push_str(&format!(
            "(Shader::{shader:?}, {surface}) => (include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{name}.spv\")), &{names:?}),\n"
        ));
    }
    fs::write(
        out.join("kernels.rs"),
        format!("match (shader, surface) {{ {entries} _ => (&[], &[]) }}"),
    )
    .unwrap();
}

fn compiler() -> PathBuf {
    if let Some(path) = env::var_os("GLSLC") {
        return path.into();
    }
    let linker = PathBuf::from(env::var_os("RUSTC_LINKER").unwrap_or_default());
    if let Some(bin) = linker.parent()
        && let (Some(host), Some(ndk)) = (
            bin.parent().and_then(|p| p.file_name()),
            bin.ancestors().nth(5),
        )
    {
        return ndk.join("shader-tools").join(host).join("glslc");
    }
    "glslc".into()
}

fn kernel(shader: Shader, constants: &str, surface: bool) -> (String, Vec<String>) {
    let mut names = vec!["resolution".to_owned()];
    let mut uniforms = String::from("layout(offset=0) vec2 resolution;\n");
    let mut body = String::new();
    let mut stage = stages::source(shader, constants);
    if surface {
        stage = stage
            .replace(
                "uniform vec4 crop;",
                concat!(
                    include_str!("src/render/vulkan/surface_sample.glsl"),
                    "\nuniform vec4 crop;"
                ),
            )
            .replace(
                "texelFetch(asset, p, 0)",
                "sampleSurface(p, ivec2(sourceSize))",
            );
    }
    for line in stage.lines() {
        if let Some(declaration) = line.strip_prefix("uniform ") {
            let (ty, fields) = declaration.trim_end_matches(';').split_once(' ').unwrap();
            for field in fields.split(", ") {
                let offset = names.len() * 16;
                uniforms.push_str(&format!("layout(offset={offset}) {ty} {field};\n"));
                names.push(field.split('[').next().unwrap().to_owned());
                if field.ends_with("[3]") {
                    names.extend(["".to_owned(), "".to_owned()]);
                }
            }
        } else {
            body.push_str(line);
            body.push('\n');
        }
    }
    assert!(names.len() <= 16);
    let asset = format!(
        "layout(binding=4) uniform {} asset;",
        stages::asset_sampler(shader)
    );
    let source = include_str!("src/render/vulkan/kernel.comp")
        .replace("ASSET_BINDING", &asset)
        .replace("UNIFORMS", &uniforms)
        .replace("BODY", &body)
        .replace(
            "OUTPUT",
            match shader {
                Shader::Present => "PRESENT",
                Shader::PresentHdr => "PRESENT_HDR",
                _ => "PASS",
            },
        );
    (source, names)
}
