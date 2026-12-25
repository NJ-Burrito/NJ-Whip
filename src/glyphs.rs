//! Text for the combo label: NJ Serif Display outlines turned into tiny-skia paths.
//! The face is part of the exe (SIL OFL, `assets/fonts/OFL-NJ-Font.txt`).

use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::prelude::*;
use std::collections::HashMap;
use tiny_skia::{Path, PathBuilder, Transform};

/// Glyphs are stored at this size (px per em); callers scale.
pub const EM: f32 = 100.0;

/// The combo label's face.
const FACE: &[u8] = include_bytes!("../assets/fonts/NJSerifDisplay-Bold.ttf");

struct Pen(PathBuilder);

impl OutlinePen for Pen {
    // Font y points up, screen y points down.
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, -y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, -y);
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to(cx, -cy, x, -y);
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.0.cubic_to(ax, -ay, bx, -by, x, -y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

pub struct Glyphs {
    map: HashMap<char, (Option<Path>, f32)>,
}

impl Glyphs {
    pub fn load() -> Option<Glyphs> {
        Glyphs::from_bytes(FACE)
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Glyphs> {
        let font = FontRef::new(bytes).ok()?;
        let (outlines, cmap) = (font.outline_glyphs(), font.charmap());
        let metrics = font.glyph_metrics(Size::new(EM), LocationRef::default());
        let mut map = HashMap::new();
        for ch in (' '..='Z').chain(['×']) {
            let Some(gid) = cmap.map(ch) else { continue };
            let mut pen = Pen(PathBuilder::new());
            if let Some(g) = outlines.get(gid) {
                let _ = g.draw(DrawSettings::unhinted(Size::new(EM), LocationRef::default()), &mut pen);
            }
            map.insert(ch, (pen.0.finish(), metrics.advance_width(gid).unwrap_or(EM * 0.5)));
        }
        map.contains_key(&'0').then_some(Glyphs { map })
    }

    /// One line of text as a path (baseline at y = 0, starting at x = 0) and its width, at `EM`.
    pub fn line(&self, text: &str) -> Option<(Path, f32)> {
        let mut pb = PathBuilder::new();
        let mut x = 0.0;
        for ch in text.chars() {
            let Some((path, adv)) = self.map.get(&ch) else { continue };
            if let Some(p) = path.clone().and_then(|p| p.transform(Transform::from_translate(x, 0.0))) {
                pb.push_path(&p);
            }
            x += adv;
        }
        Some((pb.finish()?, x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_text_becomes_a_path() {
        let g = Glyphs::load().expect("the embedded face");
        let (path, width) = g.line("CRACK ×3").expect("label path");
        assert!(width > EM * 2.0 && path.bounds().height() > EM * 0.4, "width {width}");
        assert!(path.bounds().bottom() < EM * 0.3, "sits on the baseline, y down");
        let (_, without) = g.line("CRACK 3").expect("label path");
        assert!(width > without, "the × adds width: {width} vs {without}");
    }
}
