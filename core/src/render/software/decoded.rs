use super::source::{FrameSource, SourceFrame};
use crate::compositor::Frame;
use crate::model::{Clip, ColourSignal, ColourStandard, ColourTags, ColourTransfer, Media, Us};
use crate::render::{Lut3d, parse_cube};
use std::cell::RefCell;

struct CachedLut {
    path: String,
    contents: String,
    lut: Lut3d,
}

thread_local! {
    static LAST_LUT: RefCell<Option<CachedLut>> = const { RefCell::new(None) };
}

fn load_lut(path: &str) -> Result<Lut3d, String> {
    let contents = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read the LUT {path}: {error}"))?;
    LAST_LUT.with_borrow_mut(|slot| {
        if let Some(cached) = slot
            && cached.path == path
            && cached.contents == contents
        {
            return Ok(cached.lut.clone());
        }
        let lut = parse_cube(&contents).map_err(|error| error.to_string())?;
        *slot = Some(CachedLut {
            path: path.to_owned(),
            contents,
            lut: lut.clone(),
        });
        Ok(lut)
    })
}

pub(super) type TextRaster<'a> =
    dyn Fn(&crate::model::TextStyle, (usize, usize), f32) -> Result<Vec<i32>, String> + 'a;

pub(super) struct Decoded<'a> {
    pub(super) frames: Vec<SourceFrame>,
    pub(super) text: Option<&'a TextRaster<'a>>,
    pub(super) use_proxies: bool,
}

impl Decoded<'_> {
    #[cfg(test)]
    pub fn new(frames: Vec<SourceFrame>) -> Self {
        Self::with_proxies(frames, false)
    }

    pub fn with_proxies(frames: Vec<SourceFrame>, use_proxies: bool) -> Self {
        Self {
            frames,
            text: None,
            use_proxies,
        }
    }

    fn picture(
        &self,
        media: &Media,
        source_us: Us,
        reversed: bool,
        signal: ColourSignal,
    ) -> Result<Frame, String> {
        self.frames
            .iter()
            .find(|(id, time, reverse, input, _)| {
                *id == media.id && *time == source_us && *reverse == reversed && *input == signal
            })
            .map(|(_, _, _, _, frame)| frame.clone())
            .ok_or_else(|| format!("no decoded frame for {} at {source_us} us", media.id))
    }
}

impl FrameSource for Decoded<'_> {
    fn frame(&self, media: &Media, source_us: Us) -> Result<Frame, String> {
        self.picture(media, source_us, false, ColourSignal::default())
    }

    fn interpreted_frame(
        &self,
        media: &Media,
        clip: &Clip,
        source_us: Us,
    ) -> Result<Frame, String> {
        use crate::reference::timeline::source::{clip_source_choice, decoder_signal};
        let choice = clip_source_choice(media, clip, self.use_proxies);
        let signal = if choice.is_proxy() {
            ColourSignal::default()
        } else {
            decoder_signal(media, clip)
        };
        let frame = self.picture(media, source_us, clip.reversed, signal)?;
        if choice.is_proxy() {
            Ok(frame.with_colour(Some(ColourTags {
                standard: ColourStandard::Bt709,
                transfer: ColourTransfer::Sdr,
            })))
        } else {
            Ok(frame)
        }
    }

    fn reversed_frame(&self, media: &Media, source_us: Us) -> Result<Frame, String> {
        self.picture(media, source_us, true, ColourSignal::default())
    }

    fn text(
        &self,
        style: &crate::model::TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Option<Frame>, String> {
        let Some(raster) = self.text else {
            return Ok(None);
        };
        let pixels = raster(style, size, scale)?;
        super::frame_from_argb(size.0, size.1, &pixels)
            .map(Some)
            .ok_or_else(|| "Invalid preview text pixels".into())
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        load_lut(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const IDENTITY: &str =
        "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    const BLUE: &str = "LUT_3D_SIZE 2\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n";

    fn path() -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        std::env::temp_dir().join(format!(
            "framewell-lut-cache-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn replacing_lut_contents_at_the_same_path_refreshes_the_cache() {
        let path = path();
        std::fs::write(&path, IDENTITY).expect("write initial LUT");
        let initial = load_lut(path.to_str().expect("UTF-8 test path")).expect("initial LUT");
        assert_eq!(initial.apply([0.5; 3]), [0.5; 3]);

        std::fs::write(&path, BLUE).expect("replace LUT contents");
        let replaced = load_lut(path.to_str().expect("UTF-8 test path")).expect("replaced LUT");
        let _ = std::fs::remove_file(path);

        assert_eq!(replaced.apply([0.5; 3]), [0.0, 0.0, 1.0]);
    }
}
