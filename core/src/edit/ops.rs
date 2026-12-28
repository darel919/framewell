use super::EditError;
use super::command::{ClipMove, Command, ProjectEdit, TimelineEdit};
use super::library::{add_bin, add_media, remove_bin, remove_media, update_bin, update_media};
use super::sequence::{self, SequenceFormat};
use super::{
    clip, colour, conform, insert, lut_kind, marker, overwrite, rate, renderer, slide,
    source_profile, speed_keys, track, trim,
};
use crate::model::{Project, Sequence};

pub fn apply(project: &mut Project, command: Command) -> Result<(), EditError> {
    let mut next = project.clone();
    dispatch(&mut next, command)?;
    next.prune_held();
    *project = next;
    Ok(())
}

fn dispatch(project: &mut Project, command: Command) -> Result<(), EditError> {
    match command {
        Command::Project(edit) => project_edit(project, edit),
        Command::Timeline { sequence_id, edit } => timeline(project, &sequence_id, *edit),
    }
}

fn project_edit(project: &mut Project, edit: ProjectEdit) -> Result<(), EditError> {
    match edit {
        ProjectEdit::SetProjectName { name } => {
            project.name = name;
            Ok(())
        }
        ProjectEdit::SetRenderer { renderer: chosen } => renderer::set(project, chosen),
        ProjectEdit::SetNewVisualClipSize { size } => {
            project.new_visual_clip_size = size;
            Ok(())
        }
        ProjectEdit::AddMedia { media } => add_media(project, *media),
        ProjectEdit::UpdateMedia { media } => update_media(project, *media),
        ProjectEdit::SetAssetInput {
            media_id,
            assumption,
            input,
        } => colour::set_asset_input(project, &media_id, input, assumption),
        ProjectEdit::DuplicateSequenceWithMaster {
            sequence_id,
            name,
            intent,
            graphics_white_nits,
        } => {
            colour::duplicate_with_master(project, &sequence_id, name, intent, graphics_white_nits)
        }
        ProjectEdit::RemoveMedia { media_id } => remove_media(project, &media_id),
        ProjectEdit::AddBin { bin } => add_bin(project, bin),
        ProjectEdit::UpdateBin { bin } => update_bin(project, bin),
        ProjectEdit::RemoveBin { bin_id } => remove_bin(project, &bin_id),
        ProjectEdit::AddSequence {
            name,
            fps_num,
            fps_den,
            width,
            height,
        } => sequence::add(
            project,
            name,
            SequenceFormat {
                fps_num,
                fps_den,
                width,
                height,
            },
        ),
        ProjectEdit::DuplicateSequence { sequence_id, name } => {
            sequence::duplicate(project, &sequence_id, name)
        }
        ProjectEdit::RenameSequence { sequence_id, name } => {
            sequence::rename(project, &sequence_id, name)
        }
        ProjectEdit::RemoveSequence { sequence_id } => sequence::remove(project, &sequence_id),
        ProjectEdit::SwitchSequence { sequence_id } => sequence::switch(project, &sequence_id),
    }
}

fn timeline(project: &mut Project, sequence_id: &str, edit: TimelineEdit) -> Result<(), EditError> {
    let slot = sequence::slot(project, sequence_id)?;
    let mut sequence = project.sequences.remove(slot);
    let result = timeline_edit(project, &mut sequence, edit);
    if result.is_ok() {
        crate::interpretation::refresh_timeline_policy(project, &mut sequence);
        sequence.revision += 1;
    }
    project.sequences.insert(slot, sequence);
    result
}

fn timeline_edit(
    project: &mut Project,
    sequence: &mut Sequence,
    edit: TimelineEdit,
) -> Result<(), EditError> {
    match edit {
        TimelineEdit::SetSequenceMaster { intent } => colour::set_master(project, sequence, intent),
        TimelineEdit::SetGraphicsWhite { nits } => colour::set_graphics_white(sequence, nits),
        TimelineEdit::ConfirmAutomaticMaster { clip_id } => {
            colour::confirm_automatic(project, sequence, &clip_id)
        }
        TimelineEdit::SetClipInput { clip_id, input } => {
            colour::set_clip_input(project, sequence, &clip_id, input)
        }
        TimelineEdit::SetPreMapping { clip_id, mapping } => {
            colour::set_pre_mapping(project, sequence, &clip_id, mapping)
        }
        TimelineEdit::SetSequenceRate { fps_num, fps_den } => {
            rate::set_sequence_rate(project, sequence, fps_num, fps_den)
        }
        TimelineEdit::SetSequenceRaster { width, height } => {
            rate::set_raster(sequence, width, height)
        }
        TimelineEdit::AddTrack { id, kind, name } => track::add(project, sequence, id, kind, name),
        TimelineEdit::UpdateTrack { track: edited } => track::update(project, sequence, edited),
        TimelineEdit::RemoveTrack { track_id } => track::remove(sequence, &track_id),
        TimelineEdit::AddClip { track_id, clip } => clip::add(project, sequence, &track_id, clip),
        TimelineEdit::Batch { commands } => commands
            .into_iter()
            .try_for_each(|command| timeline_edit(project, sequence, command)),
        TimelineEdit::RecordVoiceover {
            clip_id,
            anchor_us,
            measured_us,
            estimated_us,
            track_name,
            media,
        } => super::voiceover::record(
            project,
            sequence,
            super::voiceover::Recording {
                clip_id,
                anchor_us,
                offset_us: measured_us.unwrap_or(estimated_us.max(0)),
                track_name,
                media: *media,
            },
        ),
        TimelineEdit::SelectVoiceoverTake { clip_id, media_id } => {
            super::voiceover::select(project, sequence, &clip_id, &media_id)
        }
        TimelineEdit::DeleteVoiceoverTake { clip_id, media_id } => {
            super::voiceover::delete(project, sequence, &clip_id, &media_id)
        }
        TimelineEdit::UpdateClip { clip } => clip::update(project, sequence, clip),
        TimelineEdit::RemoveClip { clip_id, ripple } => clip::remove(sequence, &clip_id, ripple),
        TimelineEdit::MoveClip {
            clip_id,
            track_id,
            start_us,
        } => clip::move_all(
            project,
            sequence,
            vec![ClipMove {
                clip_id,
                track_id,
                start_us,
            }],
        ),
        TimelineEdit::MoveClips { moves } => clip::move_all(project, sequence, moves),
        TimelineEdit::Split { clip_id, at_us } => clip::split(project, sequence, &clip_id, at_us),
        TimelineEdit::InsertClips { at_us, placements } => {
            insert::insert_clips(project, sequence, at_us, placements)
        }
        TimelineEdit::OverwriteClips { at_us, placements } => {
            overwrite::overwrite_clips(project, sequence, at_us, placements)
        }
        TimelineEdit::Slide { clip_id, delta_us } => {
            slide::slide(project, sequence, &clip_id, delta_us)
        }
        TimelineEdit::Trim {
            clip_id,
            edge,
            delta_us,
            mode,
        } => trim::trim(project, sequence, &clip_id, edge, delta_us, mode),
        TimelineEdit::Slip { clip_id, delta_us } => {
            clip::slip(project, sequence, &clip_id, delta_us)
        }
        TimelineEdit::SetSpeed { clip_id, speed } => {
            clip::set_speed(project, sequence, &clip_id, speed)
        }
        TimelineEdit::SetClipReverse { clip_id, reversed } => {
            super::reverse::set(project, sequence, &clip_id, reversed)
        }
        TimelineEdit::SetBackgroundMatte { clip_id, matte } => {
            super::matting::set(project, sequence, &clip_id, matte)
        }
        TimelineEdit::SetSpeedKey {
            clip_id,
            timeline_us,
            speed,
            preset,
        } => speed_keys::set_key(project, sequence, &clip_id, timeline_us, speed, preset),
        TimelineEdit::RemoveSpeedKey {
            clip_id,
            timeline_us,
        } => speed_keys::remove_key(project, sequence, &clip_id, timeline_us),
        TimelineEdit::ClearSpeedKeys { clip_id } => speed_keys::clear(project, sequence, &clip_id),
        TimelineEdit::SetClipConform { clip_id, mode } => {
            conform::set_clip_conform(project, sequence, &clip_id, mode)
        }
        TimelineEdit::SetSourceProfile { clip_id, profile } => {
            project.release_held(&clip_id, crate::model::SOURCE_PROFILE);
            source_profile::set(project, sequence, &clip_id, profile)
        }
        TimelineEdit::SetLutKind { clip_id, kind } => {
            project.release_held(&clip_id, crate::model::LUT_KIND);
            lut_kind::set(project, sequence, &clip_id, kind)
        }
        TimelineEdit::SetLutColourSpace { clip_id, space } => {
            project.release_held(&clip_id, crate::model::LUT_COLOUR_SPACE);
            lut_kind::set_colour_space(project, sequence, &clip_id, space)
        }
        TimelineEdit::SetClipEnabled { clip_id, enabled } => {
            clip::set_enabled(project, sequence, &clip_id, enabled)
        }
        TimelineEdit::AddMarker { marker: added } => marker::add(project, sequence, added),
        TimelineEdit::AddMarkers { markers } => markers
            .into_iter()
            .try_for_each(|added| marker::add(project, sequence, added)),
        TimelineEdit::UpdateMarker { marker: edited } => marker::update(sequence, edited),
        TimelineEdit::RemoveMarker { marker_id } => marker::remove(sequence, &marker_id),
    }
}
