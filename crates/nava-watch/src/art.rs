//! The pictures of the view, which the program carries in itself.

use std::collections::HashMap;

use nava_view::Assets;

include!(concat!(env!("OUT_DIR"), "/art.rs"));

type Picture = (u32, u32, Vec<u8>);

fn decode(bytes: &[u8]) -> Result<Picture, String> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => { buf.chunks_exact(3) }
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => { buf.chunks_exact(2) }
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Indexed => return Err("an indexed picture after its expansion".into()),
    };
    Ok((info.width, info.height, rgba))
}

/// The view's assets with every picture: it takes a while.
pub fn load() -> Result<Assets, String> {
    let mut assets = Assets::builtin();
    assets.load_looks_toml(LOOKS)?;
    let manifest = assets.load_manifest_meta(MANIFEST)?;
    let files: HashMap<&str, &[u8]> = FILES.iter().copied().collect();
    let mut decoded: HashMap<&str, Picture> = HashMap::new();
    for entry in &manifest.entries {
        let Some(file) = entry.file.as_deref() else {
            continue;
        };
        if !decoded.contains_key(file) {
            let bytes = files
                .get(file)
                .ok_or_else(|| format!("no picture {file}"))?;
            let picture = decode(bytes).map_err(|e| format!("{file}: {e}"))?;
            decoded.insert(file, picture);
        }
        let (width, height, rgba) = &decoded[file];
        assets.add_art(&entry.key, *width, *height, rgba)?;
    }
    Ok(assets)
}
