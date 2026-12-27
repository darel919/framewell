use crate::export::light::ContentLight;
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::num::TryFromIntError;
use std::ops::Range;
use std::path::{Path, PathBuf};

const CLLI_BOX_BYTES: u32 = 12;
const VISUAL_ENTRY_HEADER: usize = 78;
const MAX_MOVIE_BYTES: u64 = 64 * 1024 * 1024;
const UNSUPPORTED: &str = "Cannot write the content light level: the movie layout is not supported";
const LIGHT_KINDS: [&[u8; 4]; 2] = [b"clli", b"mdcv"];

#[derive(Clone, Copy)]
struct Span {
    kind: [u8; 4],
    start: usize,
    end: usize,
    body: usize,
}

struct VideoChain {
    trak: usize,
    mdia: usize,
    minf: usize,
    stbl: Span,
    stsd: Span,
}

pub fn write(path: &Path, light: ContentLight) -> Result<(), String> {
    let temp = temp_sibling(path);
    let result = rewrite(path, &temp, light);
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn temp_sibling(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".clli.tmp");
    PathBuf::from(name)
}

fn rewrite(path: &Path, temp: &Path, light: ContentLight) -> Result<(), String> {
    let mut source = File::open(path).map_err(io_text)?;
    let length = source.metadata().map_err(io_text)?.len();
    let movie = movie_range(&mut source, length).ok_or(UNSUPPORTED)?;
    let mut bytes = read_range(&mut source, &movie)?;
    patch_movie(&mut bytes, movie.start, light).ok_or(UNSUPPORTED)?;
    let mut out = BufWriter::new(File::create(temp).map_err(io_text)?);
    source.seek(SeekFrom::Start(0)).map_err(io_text)?;
    io::copy(&mut Read::by_ref(&mut source).take(movie.start), &mut out).map_err(io_text)?;
    out.write_all(&bytes).map_err(io_text)?;
    source.seek(SeekFrom::Start(movie.end)).map_err(io_text)?;
    io::copy(&mut source, &mut out).map_err(io_text)?;
    let file = out.into_inner().map_err(|failure| failure.to_string())?;
    file.sync_all().map_err(io_text)?;
    drop(source);
    fs::rename(temp, path).map_err(io_text)
}

fn io_text(failure: io::Error) -> String {
    failure.to_string()
}

fn size_text(failure: TryFromIntError) -> String {
    failure.to_string()
}

fn movie_range(file: &mut File, length: u64) -> Option<Range<u64>> {
    let mut movie = None;
    let mut at = 0;
    while at < length {
        let available = usize::try_from((length - at).min(16)).ok()?;
        let mut window = [0u8; 16];
        let head = window.get_mut(..available)?;
        file.seek(SeekFrom::Start(at)).ok()?;
        file.read_exact(head).ok()?;
        let head: &[u8] = head;
        let (size, header) = match be32(head)? {
            0 => (length - at, 8),
            1 => (be64(head.get(8..16)?)?, 16),
            size => (u64::from(size), 8),
        };
        if size < header || at.checked_add(size)? > length {
            return None;
        }
        let end = at + size;
        if head.get(4..8)? == b"moov" {
            if movie.is_some() || size > MAX_MOVIE_BYTES {
                return None;
            }
            movie = Some(at..end);
        }
        at = end;
    }
    movie
}

fn read_range(file: &mut File, range: &Range<u64>) -> Result<Vec<u8>, String> {
    let mut bytes = vec![0; usize::try_from(range.end - range.start).map_err(size_text)?];
    file.seek(SeekFrom::Start(range.start)).map_err(io_text)?;
    file.read_exact(&mut bytes).map_err(io_text)?;
    Ok(bytes)
}

fn patch_movie(movie: &mut Vec<u8>, base: u64, light: ContentLight) -> Option<()> {
    let original_end = base.checked_add(u64::try_from(movie.len()).ok()?)?;
    let root = *spans(movie, 0..movie.len())?.first()?;
    if &root.kind != b"moov" {
        return None;
    }
    let video = video_chain(movie, &root)?;
    let entry = sample_entry(movie, video.stsd)?;
    let has_light = entry_children(movie, &entry)?
        .iter()
        .any(|inner| LIGHT_KINDS.contains(&&inner.kind));
    if has_light {
        return None;
    }
    shift_chunk_offsets(movie, &root, original_end)?;
    for start in [
        root.start,
        video.trak,
        video.mdia,
        video.minf,
        video.stbl.start,
        video.stsd.start,
        entry.start,
    ] {
        grow(movie, start, CLLI_BOX_BYTES)?;
    }
    let tail = movie.split_off(entry.end);
    movie.extend_from_slice(&clli_box(light));
    movie.extend(tail);
    Some(())
}

fn video_chain(data: &[u8], moov: &Span) -> Option<VideoChain> {
    for trak in children(data, moov)?
        .into_iter()
        .filter(|span| &span.kind == b"trak")
    {
        let mdia = child(data, &trak, b"mdia")?;
        let hdlr = child(data, &mdia, b"hdlr")?;
        if data.get(hdlr.body + 8..hdlr.body + 12)? != b"vide" {
            continue;
        }
        let minf = child(data, &mdia, b"minf")?;
        let stbl = child(data, &minf, b"stbl")?;
        let stsd = child(data, &stbl, b"stsd")?;
        return Some(VideoChain {
            trak: trak.start,
            mdia: mdia.start,
            minf: minf.start,
            stbl,
            stsd,
        });
    }
    None
}

fn sample_entry(data: &[u8], stsd: Span) -> Option<Span> {
    let entries = spans(data, stsd.body.checked_add(8)?..stsd.end)?;
    match entries.as_slice() {
        [entry] => Some(*entry),
        _ => None,
    }
}

fn track_tables(data: &[u8], moov: &Span) -> Option<Vec<Span>> {
    let mut tables = Vec::new();
    for trak in children(data, moov)?
        .into_iter()
        .filter(|span| &span.kind == b"trak")
    {
        let mdia = child(data, &trak, b"mdia")?;
        let minf = child(data, &mdia, b"minf")?;
        tables.push(child(data, &minf, b"stbl")?);
    }
    Some(tables)
}

fn shift_chunk_offsets(data: &mut [u8], moov: &Span, original_end: u64) -> Option<()> {
    for stbl in track_tables(data, moov)? {
        for table in children(data, &stbl)? {
            match &table.kind {
                b"stco" => shift_entries(data, &table, 4, original_end)?,
                b"co64" => shift_entries(data, &table, 8, original_end)?,
                _ => {}
            }
        }
    }
    Some(())
}

fn shift_entries(data: &mut [u8], table: &Span, width: usize, original_end: u64) -> Option<()> {
    let count = usize::try_from(be32(data.get(table.body + 4..table.body + 8)?)?).ok()?;
    let first = table.body.checked_add(8)?;
    if first.checked_add(count.checked_mul(width)?)? > table.end {
        return None;
    }
    let by = u64::from(CLLI_BOX_BYTES);
    for index in 0..count {
        let at = first.checked_add(index.checked_mul(width)?)?;
        let value = match width {
            4 => u64::from(be32(data.get(at..at + 4)?)?),
            _ => be64(data.get(at..at + 8)?)?,
        };
        if value < original_end {
            continue;
        }
        let shifted = value.checked_add(by)?;
        match width {
            4 => {
                let narrow = u32::try_from(shifted).ok()?;
                data.get_mut(at..at + 4)?
                    .copy_from_slice(&narrow.to_be_bytes());
            }
            _ => data
                .get_mut(at..at + 8)?
                .copy_from_slice(&shifted.to_be_bytes()),
        }
    }
    Some(())
}

fn grow(data: &mut [u8], start: usize, by: u32) -> Option<()> {
    let size = be32(data.get(start..start.checked_add(4)?)?)?;
    let by = u64::from(by);
    match size {
        0 => None,
        1 => {
            let at = start.checked_add(8)?;
            let grown = be64(data.get(at..at.checked_add(8)?)?)?.checked_add(by)?;
            data.get_mut(at..at + 8)?
                .copy_from_slice(&grown.to_be_bytes());
            Some(())
        }
        size => {
            let grown = u32::try_from(u64::from(size).checked_add(by)?).ok()?;
            data.get_mut(start..start + 4)?
                .copy_from_slice(&grown.to_be_bytes());
            Some(())
        }
    }
}

fn clli_box(light: ContentLight) -> Vec<u8> {
    let mut bytes = CLLI_BOX_BYTES.to_be_bytes().to_vec();
    bytes.extend_from_slice(b"clli");
    bytes.extend_from_slice(&light.max_cll.to_be_bytes());
    bytes.extend_from_slice(&light.max_fall.to_be_bytes());
    bytes
}

fn child(data: &[u8], parent: &Span, kind: &[u8; 4]) -> Option<Span> {
    children(data, parent)?
        .into_iter()
        .find(|span| &span.kind == kind)
}

fn children(data: &[u8], parent: &Span) -> Option<Vec<Span>> {
    spans(data, parent.body..parent.end)
}

fn entry_children(data: &[u8], entry: &Span) -> Option<Vec<Span>> {
    spans(
        data,
        entry.body.checked_add(VISUAL_ENTRY_HEADER)?..entry.end,
    )
}

fn spans(data: &[u8], range: Range<usize>) -> Option<Vec<Span>> {
    let mut found = Vec::new();
    let mut at = range.start;
    while at < range.end {
        let head = data.get(at..at.checked_add(8)?)?;
        let kind: [u8; 4] = head.get(4..8)?.try_into().ok()?;
        let (size, body) = match be32(head)? {
            0 => (range.end - at, 8),
            1 => (usize::try_from(be64(data.get(at + 8..at + 16)?)?).ok()?, 16),
            size => (usize::try_from(size).ok()?, 8),
        };
        let end = at.checked_add(size)?;
        if size < body || end > range.end {
            return None;
        }
        found.push(Span {
            kind,
            start: at,
            end,
            body: at + body,
        });
        at = end;
    }
    Some(found)
}

fn be32(data: &[u8]) -> Option<u32> {
    Some(u32::from_be_bytes(data.get(..4)?.try_into().ok()?))
}

fn be64(data: &[u8]) -> Option<u64> {
    Some(u64::from_be_bytes(data.get(..8)?.try_into().ok()?))
}
