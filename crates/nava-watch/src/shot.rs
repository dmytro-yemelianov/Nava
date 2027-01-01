//! One moment drawn into a PNG, with no window.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use nava_mcp::Packs;

use crate::feed::{self, Told, Which};
use crate::paint::Paint;
use crate::show::Show;

const SIZE: (usize, usize) = (2560, 1520);

fn write(file: &Path, paint: &Paint, (width, height): (usize, usize)) -> Result<(), String> {
    let cannot = |e: &dyn std::fmt::Display| format!("cannot write {}: {e}", file.display());
    let out = File::create(file).map_err(|e| cannot(&e))?;
    let mut encoder = png::Encoder::new(BufWriter::new(out), width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().map_err(|e| cannot(&e))?;
    let bytes = paint.pixels.iter().flat_map(|p| {
        let [_, r, g, b] = p.to_be_bytes();
        [r, g, b]
    });
    let bytes: Vec<u8> = bytes.collect();
    writer.write_image_data(&bytes).map_err(|e| cannot(&e))
}

/// Draws the moment `at`, or the last one, of what is written of the game by now.
pub fn take(
    mut show: Show,
    which: Which,
    packs: Packs,
    at: Option<usize>,
    size: Option<(usize, usize)>,
    file: &Path,
) -> Result<(), String> {
    for told in feed::start(which, packs, || {}) {
        match told {
            Told::Caught => break,
            Told::Failed(why) => {
                let come = show.playback.frames.len();
                if at.map_or(come == 0, |at| at >= come) {
                    return Err(why);
                }
                if at.is_none() {
                    eprintln!("nava-watch: {why}; this is the last moment before it");
                }
                break;
            }
            told => show.hear(told),
        }
    }
    show.playback.seek(at.unwrap_or(usize::MAX));
    show.tick(0);
    let size = size.unwrap_or(SIZE);
    let mut paint = Paint::new(size.0, size.1);
    show.draw(&mut paint);
    write(file, &paint, size)
}
