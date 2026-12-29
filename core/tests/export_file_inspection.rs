use framewell_core::export::call;
use serde_json::json;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        if self.0.exists() {
            std::fs::remove_file(&self.0).expect("remove generated export fixture");
        }
    }
}

fn ffmpeg(arguments: &[&str]) -> Output {
    let output = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-threads", "1"])
        .args(arguments)
        .output()
        .expect("FFmpeg must be available for independent qualification");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
#[ignore = "independent qualification requires FFmpeg with libx264, libx265 and libaom"]
fn coded_tags_agree_with_an_independent_decode() {
    for (encoder, pixel, signal, transfer, code, depth) in [
        ("libx264", "yuv420p", "bt709", "bt709", 1, 8),
        ("libx265", "yuv420p10le", "bt2020", "smpte2084", 16, 10),
        (
            "libaom-av1",
            "yuv420p10le",
            "bt2020",
            "arib-std-b67",
            18,
            10,
        ),
    ] {
        let fixture = Fixture(std::env::temp_dir().join(format!(
            "framewell-delivery-{}-{encoder}.mp4",
            std::process::id()
        )));
        let path = fixture.0.to_str().expect("temporary path is UTF-8");
        let matrix = if depth == 10 { "bt2020nc" } else { "bt709" };
        ffmpeg(&[
            "-f",
            "lavfi",
            "-i",
            "color=s=64x64:r=2",
            "-frames:v",
            "2",
            "-c:v",
            encoder,
            "-threads",
            "1",
            "-pix_fmt",
            pixel,
            "-color_range",
            "tv",
            "-color_primaries",
            signal,
            "-color_trc",
            transfer,
            "-colorspace",
            matrix,
            "-movflags",
            "write_colr",
            path,
        ]);
        let evidence = call(json!({"op":"inspectDeliveryFile", "path":path}))
            .expect("parse inspection response");
        assert_eq!(evidence["samples"], 2, "{encoder} {evidence}");
        let track = &evidence["tracks"][0];
        assert_eq!(
            track["containerColour"][0]["transfer"], code,
            "{encoder} {evidence}"
        );
        assert_eq!(track["headers"][0]["depth"], depth, "{encoder} {evidence}");
        assert_eq!(
            track["headers"][0]["signal"]["transfer"], code,
            "{encoder} {evidence}"
        );
        let decoded = ffmpeg(&[
            "-xerror", "-i", path, "-map", "0:v:0", "-f", "framecrc", "-",
        ]);
        let frames = String::from_utf8_lossy(&decoded.stdout);
        assert_eq!(
            frames.lines().filter(|line| line.starts_with("0,")).count(),
            2,
            "{encoder}"
        );
    }
}
