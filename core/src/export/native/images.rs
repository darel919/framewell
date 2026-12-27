use super::Host;
use super::pictures::Pictures;
use crate::color::hdr::Hdr;
use crate::export::digest;
use crate::export::image_png::{Depth, Signal, encode};
use crate::export::image_sequence::{
    Contributors, Options, SequencePlan, contributors, delivery, plan, release_held,
};
use crate::media::ndk::video::Decoder;
use crate::model::{ColourTransfer, Project};
use crate::render::fault::{Intent, Session, Span, checkpoint};
use crate::render::software::render_delivery_observed;
use serde::Deserialize;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::os::fd::BorrowedFd;
use std::path::PathBuf;

const RENDERER_REVISION: u32 = 1;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request {
    workspace: PathBuf,
    job_id: String,
    destination: String,
    relative_path: String,
    #[serde(flatten)]
    operation: Operation,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Operation {
    Render {
        snapshot: PathBuf,
        snapshot_sha256: String,
        sequence_id: String,
        options: Options,
        app_version: String,
        test_build: bool,
    },
    Discard,
}

pub(crate) fn run(
    request: Request,
    host: &dyn Host,
    storage: &dyn delivery::Storage,
) -> Result<Value, String> {
    let directory = request.workspace.join("png-sequence");
    let Operation::Render {
        snapshot,
        snapshot_sha256,
        sequence_id,
        options,
        test_build,
        app_version,
    } = &request.operation
    else {
        delivery::discard(&directory, &request.job_id, storage)?;
        return Ok(Value::Null);
    };
    if release_held(*test_build) {
        return Err("PNG image-sequence export is held pending device verification.".into());
    }
    if digest::of_file_path(snapshot)? != *snapshot_sha256 {
        return Err("The project snapshot failed verification.".into());
    }
    let mut project = crate::store::load_snapshot(snapshot).map_err(|error| error.to_string())?;
    project.active_sequence_id.clone_from(sequence_id);
    super::super::originals::original_only(&mut project);
    let plan = plan(&project, options)?;
    if let Some(reason) =
        crate::matting::export_problem(&project, Some((plan.range.start_us, plan.range.end_us)))
    {
        return Err(reason);
    }
    let originals = contributors(&project, &plan, options.depth)?;
    let sources = source_fingerprints(host, originals, plan.signal, options.depth)?;
    let identity = identity(
        &request,
        &plan,
        options.depth,
        [snapshot_sha256, sequence_id, app_version],
        &sources,
    );
    let size = (plan.size.0 as usize, plan.size.1 as usize);
    let pictures = Pictures::for_images(host, size, options.depth, plan.signal);
    let mut renderer = FrameRenderer {
        inputs: &pictures,
        project: &project,
        size,
        session: Session::new(Intent::Export),
        depth: options.depth,
        signal: plan.signal,
    };
    delivery::Delivery {
        directory: &directory,
        identity: &identity,
        job: &request.job_id,
        plan: &plan.frames,
        storage,
    }
    .run(|time| renderer.render(time))?;
    Ok(json!(plan.frames.count()))
}

fn identity(
    request: &Request,
    plan: &SequencePlan,
    depth: Depth,
    [snapshot_sha256, sequence_id, app_version]: [&str; 3],
    sources: &[String],
) -> String {
    digest::of_text(
        &json!({
            "version": RENDERER_REVISION,
            "app": app_version,
            "job": request.job_id,
            "snapshot": snapshot_sha256,
            "sequence": sequence_id,
            "destination": request.destination,
            "relativePath": request.relative_path,
            "range": plan.range,
            "depth": depth,
            "signal": plan.signal,
            "size": plan.size,
            "rate": plan.rate,
            "sources": sources,
        })
        .to_string(),
    )
}

struct FrameRenderer<'a> {
    inputs: &'a Pictures<'a>,
    project: &'a Project,
    size: (usize, usize),
    session: Session,
    depth: Depth,
    signal: Signal,
}

impl FrameRenderer<'_> {
    fn render(&mut self, time: i64) -> Result<Vec<u8>, String> {
        let transfer = match self.signal {
            Signal::Rec709 => ColourTransfer::Sdr,
            Signal::Rec2100Pq => ColourTransfer::Pq,
            Signal::Rec2100Hlg => ColourTransfer::Hlg,
        };
        let frame = render_delivery_observed(
            self.project,
            time,
            self.size,
            self.inputs,
            &mut self.session,
            transfer,
        )?;
        self.inputs.finish_frame();
        let span = Span {
            start_us: time,
            end_us: time.saturating_add(1),
        };
        checkpoint(&self.session, span, || ()).map_err(|hold| hold.retry_reason())?;
        encode(&frame, self.depth, self.signal)
    }
}

fn source_fingerprints(
    host: &dyn Host,
    (media, luts): Contributors<'_>,
    signal: Signal,
    depth: Depth,
) -> Result<Vec<String>, String> {
    let mut fingerprints = Vec::new();
    for media in media {
        host.progress(0.0)?;
        let file = host
            .open(&media.uri)
            .map_err(|error| format!("{}: {error}", media.name))?;
        Decoder::verify_image_source(file, Hdr::of(media.colour), depth, signal)
            .map_err(|error| format!("{}: {error}", media.name))?;
        fingerprints
            .push(descriptor_digest(file).map_err(|error| format!("{}: {error}", media.name))?);
    }
    for path in luts {
        host.progress(0.0)?;
        fingerprints.push(digest::of_file(path)?);
    }
    Ok(fingerprints)
}

pub(crate) fn descriptor_digest((fd, offset, length): (i32, i64, i64)) -> Result<String, String> {
    let offset = u64::try_from(offset).map_err(|error| error.to_string())?;
    let length = u64::try_from(length).map_err(|error| error.to_string())?;
    let descriptor = unsafe { BorrowedFd::borrow_raw(fd) };
    let mut file = File::from(
        descriptor
            .try_clone_to_owned()
            .map_err(|error| error.to_string())?,
    );
    file.seek(SeekFrom::Start(offset))
        .map_err(|error| error.to_string())?;
    digest::of_reader(file.take(length))
}
