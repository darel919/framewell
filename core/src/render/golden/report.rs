use super::export::{self, Verdict};
use super::{compare, pixels, reference_text, scenes};
use crate::export::{digest, route};
use crate::render::{gles, vulkan};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

const UNAVAILABLE: &str = "unavailable";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportRequest {
    temp_dir: String,
    encoders: Vec<route::Encoder>,
    #[serde(default)]
    pub manifest: bool,
    #[serde(default)]
    revision: Option<String>,
    #[serde(default)]
    decoder: Option<String>,
}

struct ResultRow {
    scene: &'static str,
    backend: &'static str,
    status: &'static str,
    detail: Option<String>,
}

fn row(
    scene: &'static str,
    backend: &'static str,
    status: &'static str,
    detail: Option<String>,
) -> ResultRow {
    ResultRow {
        scene,
        backend,
        status,
        detail,
    }
}

fn capture(
    scene: &scenes::Case,
    backend: &'static str,
    render: &mut impl FnMut(&scenes::Case, &gles::FramePlan<'_>) -> Result<Vec<i32>, String>,
) -> ResultRow {
    let plan = match scene.frame.gpu_plan() {
        Ok(plan) => plan,
        Err(reason) => return row(scene.name, backend, "missing", Some(reason.into())),
    };
    let result = render(scene, &plan).and_then(|argb| {
        let rgba = pixels::rgba_bytes(&argb);
        compare(scene.name, &rgba)
    });
    match result {
        Ok(()) => row(scene.name, backend, "pass", None),
        Err(error) => row(scene.name, backend, "fail", Some(error)),
    }
}

fn backend(
    scenes: &[scenes::Case],
    name: &'static str,
    renderer: Result<
        impl FnMut(&scenes::Case, &gles::FramePlan<'_>) -> Result<Vec<i32>, String>,
        String,
    >,
) -> Vec<ResultRow> {
    match renderer {
        Ok(mut render) => scenes
            .iter()
            .map(|scene| capture(scene, name, &mut render))
            .collect(),
        Err(error) => scenes
            .iter()
            .map(|scene| row(scene.name, name, "missing", Some(error.clone())))
            .collect(),
    }
}

fn export_rows(scenes: &[scenes::Case], request: &ReportRequest) -> Vec<ResultRow> {
    let temp_dir = Path::new(&request.temp_dir);
    scenes
        .iter()
        .map(
            |scene| match export::verify(scene, temp_dir, &request.encoders) {
                Verdict::Pass => row(scene.name, "Export", "pass", None),
                Verdict::Missing(reason) => row(scene.name, "Export", "missing", Some(reason)),
                Verdict::Fail(reason) => row(scene.name, "Export", "fail", Some(reason)),
            },
        )
        .collect()
}

fn collect(request: &ReportRequest) -> Vec<ResultRow> {
    let scenes = scenes::all();
    let mut rows = {
        let renderer = gles::android::Renderer::offscreen((4, 4)).map(|mut renderer| {
            move |scene: &scenes::Case, plan: &gles::FramePlan<'_>| {
                if let Some(lut) = scene.frame.lut() {
                    renderer.preload(lut)?;
                }
                renderer.argb(plan, &[])
            }
        });
        backend(&scenes, "GLES", renderer)
    };
    let renderer = vulkan::Renderer::open((4, 4), true).map(|mut renderer| {
        move |scene: &scenes::Case, plan: &gles::FramePlan<'_>| {
            if let Some(lut) = scene.frame.lut() {
                renderer.preload(lut)?;
            }
            renderer.argb(plan, &[])
        }
    });
    rows.extend(backend(&scenes, "Vulkan", renderer));
    rows.extend(export_rows(&scenes, request));
    rows
}

pub fn run(request: &ReportRequest) -> String {
    collect(request)
        .iter()
        .map(|row| match &row.detail {
            Some(detail) => format!(
                "{} · {} · {}: {}",
                row.scene, row.backend, row.status, detail
            ),
            None => format!("{} · {} · {}", row.scene, row.backend, row.status),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn manifest(request: &ReportRequest) -> Value {
    let rows: Vec<Value> = collect(request).iter().map(manifest_row).collect();
    json!({
        "version": 1,
        "revision": request.revision.as_deref().unwrap_or(UNAVAILABLE),
        "decoder": request.decoder.as_deref().unwrap_or(UNAVAILABLE),
        "policy": {
            "hdrGraphicsMappingRevision": crate::render::mastering::HDR_GRAPHICS_MAPPING_REVISION,
        },
        "rows": rows,
    })
}

fn manifest_row(row: &ResultRow) -> Value {
    json!({
        "fixture": row.scene,
        "digest": reference_text(row.scene).map_or_else(|| UNAVAILABLE.to_owned(), digest::of_text),
        "backend": row.backend,
        "status": row.status,
        "error": row.detail,
        "transformOrder": UNAVAILABLE,
        "surfaceFormats": UNAVAILABLE,
        "numericSummary": UNAVAILABLE,
        "measurement": "golden reference comparison",
    })
}
