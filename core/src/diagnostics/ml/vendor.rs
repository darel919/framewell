use serde::Serialize;

pub const LIBRARY: &str = "framewell_npu";

pub struct Soc {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
}

#[derive(Serialize)]
pub struct Gate {
    allowed: bool,
    reason: String,
}

impl Soc {
    fn label(&self) -> String {
        let parts: Vec<&str> = [self.manufacturer.as_deref(), self.model.as_deref()]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|part| !part.is_empty() && !part.eq_ignore_ascii_case("unknown"))
            .collect();
        if parts.is_empty() {
            "unidentified".to_owned()
        } else {
            parts.join(" ")
        }
    }

    fn is_kirin(&self) -> bool {
        let maker = self.manufacturer.as_deref().map(str::trim);
        let model = self
            .model
            .as_deref()
            .map(|model| model.trim().to_ascii_lowercase());
        maker.is_some_and(|maker| maker.eq_ignore_ascii_case("hisilicon"))
            || model.is_some_and(|model| model.starts_with("kirin"))
    }

    fn may_be_kirin(&self) -> bool {
        self.is_kirin() || self.label() == "unidentified"
    }
}

pub fn soc_gate(soc: &Soc) -> Gate {
    let label = soc.label();
    if soc.may_be_kirin() {
        Gate {
            allowed: true,
            reason: format!("Device SoC: {label}. The Huawei NPU route may be tried"),
        }
    } else {
        Gate {
            allowed: false,
            reason: format!(
                "Device SoC: {label}. It is not a Kirin SoC, so the Huawei NPU route is not used"
            ),
        }
    }
}

pub fn bridge_gate(error: Option<&str>, version: Option<&str>) -> Gate {
    let version = version.map(str::trim).filter(|version| !version.is_empty());
    match (error, version) {
        (Some(reason), _) => Gate {
            allowed: false,
            reason: format!("The NPU bridge {LIBRARY} did not load: {reason}"),
        },
        (None, Some(version)) => Gate {
            allowed: true,
            reason: format!("The NPU bridge {LIBRARY} loaded. Huawei runtime version: {version}"),
        },
        (None, None) => Gate {
            allowed: false,
            reason: "The Huawei runtime did not report a version".to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soc(manufacturer: &str, model: &str) -> Soc {
        Soc {
            manufacturer: Some(manufacturer.to_owned()),
            model: Some(model.to_owned()),
        }
    }

    #[test]
    fn only_kirin_socs_may_try_the_huawei_npu() {
        assert!(soc_gate(&soc("HiSilicon", "Kirin 9010")).allowed);
        assert!(soc_gate(&soc("unknown", "KIRIN9000")).allowed);
        assert!(soc_gate(&soc("unknown", "unknown")).allowed);
        assert!(!soc_gate(&soc("Qualcomm", "SM8550")).allowed);
    }

    #[test]
    fn a_bridge_that_did_not_load_reports_its_error() {
        let gate = bridge_gate(Some("library not found"), None);
        assert!(!gate.allowed);
        assert!(gate.reason.contains("library not found"));
    }
}
