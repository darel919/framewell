mod layout;
mod resources;
mod spine;
mod time;

use crate::model::{Project, Sequence};

use super::timeline::Timeline;
use super::xml::escape;
use layout::Slot;
use time::seconds;

const HEADER: &str =
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE fcpxml>\n<fcpxml version=\"1.9\">\n";
const FORMAT_ID: &str = "r1";

pub fn to_fcpxml(project: &Project, sequence: &Sequence) -> String {
    let timeline = Timeline::new(project, sequence);
    let slots = layout::build(&timeline);
    let mut out = String::from(HEADER);
    resources::push(&mut out, project, sequence);
    push_library(&mut out, project, sequence, &slots);
    out.push_str("</fcpxml>\n");
    out
}

fn push_library(out: &mut String, project: &Project, sequence: &Sequence, slots: &[Slot<'_>]) {
    let name = escape(&project.name);
    push_line(out, 2, "<library>");
    push_line(out, 4, &format!("<event name=\"{name}\">"));
    push_line(out, 6, &format!("<project name=\"{name}\">"));
    push_line(
        out,
        8,
        &format!(
            "<sequence format=\"{FORMAT_ID}\" duration=\"{}\" tcStart=\"0s\" tcFormat=\"NDF\">",
            seconds(sequence.duration_us())
        ),
    );
    spine::push(out, slots);
    push_line(out, 8, "</sequence>");
    push_line(out, 6, "</project>");
    push_line(out, 4, "</event>");
    push_line(out, 2, "</library>");
}

fn asset_id(index: usize) -> String {
    format!("r{}", index + 2)
}

fn push_line(out: &mut String, indent: usize, text: &str) {
    out.push_str(&" ".repeat(indent));
    out.push_str(text);
    out.push('\n');
}
