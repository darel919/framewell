use super::measurement::{Measurement, measure};
use super::plan::prepare;
use super::replay::{Titles, composite, frame_rgb, source_frame};
use super::route::{Analysis, Route};
use super::signal::Signal;
use super::tap::Tap;
use crate::model::{Project, Us};
use crate::render::sources::{Origin, Sources};

pub fn capture(
    project: &Project,
    tap: Tap,
    clip_id: Option<&str>,
    time_us: Us,
    sources: &mut Sources,
    origin: &dyn Origin,
    titles: &dyn Titles,
) -> Result<Measurement, String> {
    let prepared = prepare(project, tap, clip_id, time_us)?;
    let analysis = replayable(tap, prepared.route)?;
    let frame = match tap {
        Tap::Source => {
            let need = prepared
                .needs
                .first()
                .ok_or_else(|| "the source has no picture".to_owned())?;
            source_frame(need, sources, origin)?
        }
        _ => composite(
            &prepared.project,
            time_us,
            &prepared.needs,
            sources,
            origin,
            titles,
        )?,
    };
    measure(
        frame.width(),
        frame.height(),
        analysis.signal,
        analysis.depth,
        &frame_rgb(&frame),
    )
    .ok_or_else(|| "the scope frame has no pixels".to_owned())
}

fn replayable(tap: Tap, route: Route) -> Result<Analysis, String> {
    match route {
        Route::Unavailable(reason) => Err(format!("scope unavailable: {}", reason.name())),
        Route::Analyze(analysis) if tap == Tap::Source && analysis.signal != Signal::Sdr => {
            Err("HDR source scopes are measured by the native 10-bit decoder".to_owned())
        }
        Route::Analyze(analysis) => Ok(analysis),
    }
}
