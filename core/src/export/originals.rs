use crate::model::Project;

pub fn original_only(project: &mut Project) {
    for media in &mut project.media {
        media.proxy_path = None;
        media.offline = false;
    }
}
