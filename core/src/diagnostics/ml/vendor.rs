pub const LIBRARY: &str = "hiai";

pub struct Soc {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
}

impl Soc {
    fn label(&self) -> Option<String> {
        let parts: Vec<&str> = [self.manufacturer.as_deref(), self.model.as_deref()]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|part| !part.is_empty() && !part.eq_ignore_ascii_case("unknown"))
            .collect();
        (!parts.is_empty()).then(|| parts.join(" "))
    }
}

pub fn status(error: Option<&str>, soc: &Soc) -> String {
    let file = format!("lib{LIBRARY}.so");
    let runtime = match error {
        None => format!(
            "Huawei runtime {file} is detected, but Framewell has no NPU binding for it, so the NPU route is not used"
        ),
        Some(reason) => format!("Huawei runtime {file} is not available: {reason}"),
    };
    match soc.label() {
        Some(label) => format!("Device SoC: {label}. {runtime}"),
        None => runtime,
    }
}
