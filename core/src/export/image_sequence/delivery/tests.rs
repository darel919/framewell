use super::{Command, Delivery, Storage, discard};
use crate::compositor::Frame;
use crate::export::{
    digest,
    image_plan::Plan,
    image_png::{Depth, Signal, encode},
};
use crate::model::Rate;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const SPACE: u64 = 1024 * 1024;

#[derive(Default)]
struct Destination {
    rows: RefCell<BTreeMap<String, Document>>,
    interrupted: Cell<bool>,
    space: Cell<u64>,
}

struct Document {
    name: String,
    pending: bool,
    bytes: Vec<u8>,
}

impl Storage for Destination {
    fn call(&self, command: Command<'_>) -> Result<Value, String> {
        let mut rows = self.rows.borrow_mut();
        match command {
            Command::Space => {
                Ok(json!({ "local": self.space.get(), "destination": self.space.get() }))
            }
            Command::Find { name } => Ok(json!(
                rows.iter()
                    .find(|(_, row)| row.pending && row.name == name)
                    .map(|(id, _)| id)
            )),
            Command::Row { uri } => Ok(json!(
                rows.get(uri)
                    .map(|row| json!({ "pending": row.pending, "name": row.name }))
            )),
            Command::Create { name } => {
                let id = format!("row-{}", rows.len());
                rows.insert(
                    id.clone(),
                    Document {
                        name: name.into(),
                        pending: true,
                        bytes: Vec::new(),
                    },
                );
                Ok(json!(id))
            }
            Command::Copy { uri, path } => {
                rows.get_mut(uri).ok_or("row")?.bytes =
                    fs::read(path).map_err(|error| error.to_string())?;
                Ok(Value::Null)
            }
            Command::Rename { uri, name } => {
                rows.get_mut(uri).ok_or("row")?.name = name.into();
                Ok(Value::Null)
            }
            Command::Publish { uri } => {
                rows.get_mut(uri).ok_or("row")?.pending = false;
                if self.interrupted.replace(false) {
                    return Err("provider interrupted after publication".into());
                }
                Ok(Value::Null)
            }
            Command::Discard { uri } => {
                rows.remove(uri);
                Ok(Value::Null)
            }
            Command::Frames { completed, total } => {
                assert!((0..=total).contains(&completed));
                Ok(Value::Null)
            }
        }
    }

    fn digest(&self, uri: &str) -> Result<String, String> {
        let rows = self.rows.borrow();
        Ok(digest::of_bytes(&rows.get(uri).ok_or("missing row")?.bytes))
    }
}

struct Workspace(PathBuf);

impl Workspace {
    fn temp(suffix: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("framewell-png-{}-{suffix}", std::process::id()));
        fs::create_dir(&path).expect("isolated temporary directory");
        Self(path)
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove test workspace");
    }
}

fn plan() -> Plan {
    Plan::new(
        "Sequence",
        0,
        80_000,
        Rate::new(25, 1).expect("rate"),
        (1, 1),
        Depth::Eight,
    )
    .expect("plan")
}

fn render(time: i64) -> Result<Vec<u8>, String> {
    let frame = Frame::from_fn(1, 1, |_, _| [time as f32 / 80_000.0, 0.0, 0.0, 1.0]);
    encode(&frame, Depth::Eight, Signal::Rec709)
}

#[test]
fn resumes_after_publication_before_checkpoint_and_verifies_existing_frames() {
    let work = Workspace::temp("resume");
    let destination = Destination::default();
    destination.space.set(SPACE);
    destination.interrupted.set(true);
    let plan = plan();
    let delivery = Delivery {
        directory: &work.0,
        identity: "version-1",
        job: "job",
        plan: &plan,
        storage: &destination,
    };
    assert!(
        delivery
            .run(render)
            .expect_err("interrupted")
            .contains("interrupted")
    );
    let rendered = Cell::new(0);
    delivery
        .run(|time| {
            assert_eq!(time, 40_000);
            rendered.set(rendered.get() + 1);
            render(time)
        })
        .expect("resumed");
    assert_eq!(rendered.get(), 1);
    let rows = destination.rows.borrow();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows.get("row-1").expect("second frame").name,
        "Sequence_000002.png"
    );
    assert!(rows.values().all(|row| !row.pending));
}

#[test]
fn holds_low_space_and_changed_delivery_without_overwriting_published_bytes() {
    let work = Workspace::temp("held");
    let destination = Destination::default();
    let plan = plan();
    let delivery = Delivery {
        directory: &work.0,
        identity: "version-1",
        job: "job",
        plan: &plan,
        storage: &destination,
    };
    assert!(
        delivery
            .run(|_| panic!("low space must not render"))
            .expect_err("low space")
            .contains("Insufficient storage")
    );
    destination.space.set(SPACE);
    delivery.run(render).expect("complete");
    let changed = Delivery {
        identity: "version-2",
        ..delivery
    };
    assert!(
        changed
            .run(|_| panic!("changed identity must not render"))
            .expect_err("changed")
            .contains("changed")
    );
    let mut rows = destination.rows.borrow_mut();
    rows.get_mut("row-0").expect("first frame").bytes.push(0);
    drop(rows);
    assert!(
        delivery
            .run(|_| panic!("corrupted publication must not rerender"))
            .expect_err("corrupt")
            .contains("readback")
    );
    discard(&work.0, "job", &destination).expect("discard checkpoint after completion");
    assert_eq!(destination.rows.borrow().len(), 2);
}
