pub const LIBRARY: &str = "hiai";

pub fn status(error: Option<&str>) -> String {
    let file = format!("lib{LIBRARY}.so");
    match error {
        None => format!(
            "Huawei runtime {file} is detected, but Framewell has no NPU binding for it, so the NPU route is not used"
        ),
        Some(reason) => format!("Huawei runtime {file} is not available: {reason}"),
    }
}
