use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Pass,
    Fail,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub name: String,
    pub status: Status,
    pub detail: Option<String>,
}

#[cfg(any(target_os = "android", test))]
#[derive(Debug)]
pub struct Failed {
    pub step: &'static str,
    pub message: String,
}

#[cfg(any(target_os = "android", test))]
#[derive(Debug, Default)]
pub struct Checks {
    entries: Vec<Check>,
}

#[cfg(any(target_os = "android", test))]
impl Checks {
    pub fn run<T>(&mut self, name: &'static str, result: Result<T, String>) -> Result<T, Failed> {
        match result {
            Ok(value) => {
                self.record(name, Status::Pass, None);
                Ok(value)
            }
            Err(message) => {
                self.record(name, Status::Fail, Some(message.clone()));
                Err(Failed {
                    step: name,
                    message,
                })
            }
        }
    }

    pub fn record(&mut self, name: &str, status: Status, detail: Option<String>) {
        self.entries.push(Check {
            name: name.into(),
            status,
            detail,
        });
    }

    pub fn into_entries(self) -> Vec<Check> {
        self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_step_is_recorded_and_names_the_step_that_stopped_the_run() {
        let mut checks = Checks::default();
        assert_eq!(checks.run("device", Ok(1)).unwrap(), 1);
        checks.record("zeroCopy", Status::Unsupported, Some("absent".into()));
        let failed = checks
            .run::<()>("decode", Err("no picture".into()))
            .unwrap_err();
        assert_eq!(failed.step, "decode");
        assert_eq!(failed.message, "no picture");
        let entries = checks.into_entries();
        assert_eq!(
            entries.iter().map(|check| check.status).collect::<Vec<_>>(),
            [Status::Pass, Status::Unsupported, Status::Fail]
        );
        assert_eq!(entries[2].detail.as_deref(), Some("no picture"));
    }
}
