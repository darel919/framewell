use framewell_core::edit::{Command, ProjectEdit, apply};
use framewell_core::model::{Media, Project};
use serde_json::json;

fn project() -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{
            "id": "m1", "uri": "file:///m1.mp4", "kind": "video", "width": 1920, "height": 1080,
            "durationUs": 5_000_000, "sourceRevision": 3,
        }],
        "sequences": [{
            "id": "seq", "name": "Main", "width": 1920, "height": 1080, "revision": 5,
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "c1", "mediaId": "m1", "startUs": 0, "durationUs": 1_000_000, "sourceInUs": 0,
            }]}],
        }],
    }))
    .expect("media revision fixture")
}

fn update(project: &Project, change: impl FnOnce(&mut Media)) -> Command {
    let mut media = project.media[0].clone();
    change(&mut media);
    Command::Project(ProjectEdit::UpdateMedia {
        media: Box::new(media),
    })
}

#[test]
fn a_relinked_original_revises_the_source_but_a_new_proxy_does_not() {
    let mut project = project();

    let relink = update(&project, |media| {
        media.uri = "file:///moved/m1.mp4".to_string();
    });
    apply(&mut project, relink).expect("relink applies");
    assert_eq!(project.media[0].source_revision, Some(4));
    assert_eq!(project.sequences[0].revision, 6);

    let proxy = update(&project, |media| {
        media.proxy_path = Some("/cache/m1/proxy.mp4".to_string());
    });
    apply(&mut project, proxy).expect("proxy applies");
    assert_eq!(project.media[0].source_revision, Some(4));
    assert_eq!(project.sequences[0].revision, 7);
}
