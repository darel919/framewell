use super::route::Route;
use serde::Deserialize;

const NO_OPERATORS: &str = "none";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperatorCoverage {
    model_id: String,
    npu_ops: Vec<String>,
    gpu_ops: Vec<String>,
    cpu_ops: Vec<String>,
}

impl OperatorCoverage {
    pub fn format(&self) -> String {
        let routes = [
            (Route::Npu, &self.npu_ops),
            (Route::Gpu, &self.gpu_ops),
            (Route::Cpu, &self.cpu_ops),
        ];
        let mut lines = vec![format!("Model: {}", self.model_id)];
        lines.extend(routes.iter().map(|&(route, ops)| route_line(route, ops)));
        lines.join("\n")
    }
}

fn route_line(route: Route, ops: &[String]) -> String {
    let names = if ops.is_empty() {
        NO_OPERATORS.to_owned()
    } else {
        ops.join(", ")
    };
    format!("{} ({}): {names}", route.tag(), ops.len())
}
