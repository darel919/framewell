use super::cadence::FrameRate;
use super::identity::FrameId;
use super::{Event, Master, Monitor, Picture, Signal, Snapshot};
use crate::color::hdr::Hdr;
use crate::model::{Project, Renderer};
use crate::render::hdr_display::{
    PreviewRange, SequenceMaster, preview_range, sequence_master, timeline_hdr,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Program {
    pub directory: Option<String>,
    pub project: Option<Box<Project>>,
    pub software: bool,
    pub gpu: bool,
}

impl Program {
    fn hdr_capable(&self, project: &Project) -> bool {
        self.software
            || (self.gpu
                && matches!(
                    crate::render::renderer::effective(project.renderer).renderer,
                    Renderer::OpenGlEs | Renderer::Vulkan
                ))
    }

    pub fn into_event(self, identity: Option<FrameId>) -> Event {
        let Some((directory, project)) = self.directory.as_ref().zip(self.project.as_deref())
        else {
            return Event::Program {
                key: None,
                picture: None,
                master: Master::Sdr,
                signal: Signal::Unavailable,
                hdr_route: false,
                rate: None,
                gpu_draw: false,
                identity: None,
            };
        };
        let key = format!(
            "{directory}\0{}\0{}",
            project.id, project.active_sequence_id
        );
        let picture = project
            .sequence(&project.active_sequence_id)
            .map(|sequence| Picture {
                width: sequence.width,
                height: sequence.height,
                pixel_width: 1,
                pixel_height: 1,
                quarter_turns: 0,
            });
        let (master, signal) = program_colour(project, self.software, self.gpu);
        let hdr_route = crate::render::mastering::managed(project) && self.hdr_capable(project);
        let rate = project
            .sequence(&project.active_sequence_id)
            .map(|sequence| FrameRate {
                num: sequence.fps_num,
                den: sequence.fps_den,
            });
        Event::Program {
            key: Some(key),
            picture,
            master,
            signal,
            hdr_route,
            rate,
            gpu_draw: self.gpu && !self.software,
            identity,
        }
    }
}

impl Monitor {
    pub fn apply_program(&mut self, program: Program) -> Snapshot<'_> {
        let identity = program
            .project
            .as_deref()
            .and_then(|project| self.identity_cache.of(project).ok());
        self.apply(program.into_event(identity))
    }
}

fn program_colour(project: &Project, software: bool, gpu: bool) -> (Master, Signal) {
    let captures = software || gpu;
    if crate::render::mastering::managed(project) {
        let master = match sequence_master(project) {
            SequenceMaster::Sdr => Master::Sdr,
            SequenceMaster::Pq => Master::Pq,
            SequenceMaster::Hlg => Master::Hlg,
            SequenceMaster::Unresolved => Master::Mixed,
        };
        let signal = match (captures, master) {
            (true, Master::Sdr) => Signal::Sdr8,
            (true, _) => Signal::SdrSimulation8,
            _ => Signal::Unavailable,
        };
        return (master, signal);
    }
    let range = preview_range(project, software);
    let master = match timeline_hdr(project) {
        Some(Hdr::Pq) => Master::Pq,
        Some(Hdr::Hlg) => Master::Hlg,
        None if range == PreviewRange::Sdr => Master::Sdr,
        None => Master::Mixed,
    };
    let signal = match (captures, range) {
        (true, PreviewRange::Sdr) => Signal::Sdr8,
        (true, PreviewRange::ToneMappedMixed | PreviewRange::ToneMappedSoftware) => {
            Signal::SdrSimulation8
        }
        _ => Signal::Unavailable,
    };
    (master, signal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(software: bool, gpu: bool) -> Program {
        Program {
            directory: None,
            project: None,
            software,
            gpu,
        }
    }

    #[test]
    fn only_an_active_software_or_gpu_route_can_request_hdr() {
        let project = Project::default();
        assert!(route(true, false).hdr_capable(&project));
        assert!(!route(false, false).hdr_capable(&project));
    }
}
