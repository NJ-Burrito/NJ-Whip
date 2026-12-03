//! The NJ-Whip logo and the two themes' colours.

use tiny_skia::Pixmap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub bg: u32,
    pub panel: u32,
    pub selected: u32,
    pub ink: u32,
    pub muted: u32,
    pub accent: u32,
    pub accent2: u32,
    pub line: u32,
}

pub const GLACIER: Palette = Palette {
    bg: 0xEEF6FB, panel: 0xFFFFFF, selected: 0xDDEEF9, ink: 0x0B2540, muted: 0x4A6178,
    accent: 0x1E7FD8, accent2: 0x57D3F2, line: 0xD3E3EF,
};
pub const POLAR_NIGHT: Palette = Palette {
    bg: 0x0A1024, panel: 0x121B38, selected: 0x1A2750, ink: 0xF2F7FF, muted: 0xA9B8D6,
    accent: 0x8FDCFF, accent2: 0xFFFFFF, line: 0x24305A,
};

/// The logo (`assets/brand/make_brand.py` draws it), `size` px square, straight RGBA.
pub fn logo(size: u32) -> image::RgbaImage {
    let img = image::load_from_memory(include_bytes!("../assets/brand/png/mark-512.png")).expect("logo");
    img.resize_exact(size, size, image::imageops::FilterType::Lanczos3).into_rgba8()
}

/// Straight (not premultiplied) RGBA bytes, as egui images want.
pub fn straight_rgba(pm: &Pixmap) -> Vec<u8> {
    pm.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}
