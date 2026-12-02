//! Nader Alzghoul's animated signature in the About tab (the native port of nj-signature-kit).
//! The still signature sits at rest; a mouse enter plays the write clip, a click plays the
//! flourish clip, then the still returns. The clips are GIFs drawn on the card's own colours
//! (`assets/signature/`), so they carry no transparency, and their frames are decoded only while
//! one plays. With Windows' "Show animations" off the still stays still.

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions, Vec2};
use image::{codecs::gif::GifDecoder, AnimationDecoder};
use std::io::Cursor;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Width of the signature in the About card, in points.
const WIDTH: f32 = 280.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Clip {
    Write,
    Flourish,
}

/// The clip's GIF for the card colours (`dark` = the Polar Night card).
fn clip_bytes(clip: Clip, dark: bool) -> &'static [u8] {
    match (clip, dark) {
        (Clip::Write, true) => include_bytes!("../../assets/signature/sig-write-dark.gif"),
        (Clip::Write, false) => include_bytes!("../../assets/signature/sig-write-light.gif"),
        (Clip::Flourish, true) => include_bytes!("../../assets/signature/sig-flourish-dark.gif"),
        (Clip::Flourish, false) => include_bytes!("../../assets/signature/sig-flourish-light.gif"),
    }
}

fn still_bytes(dark: bool) -> &'static [u8] {
    if dark {
        include_bytes!("../../assets/signature/sig-still-dark.png")
    } else {
        include_bytes!("../../assets/signature/sig-still-light.png")
    }
}

/// A clip's frames, each with how long it stays.
fn decode(clip: Clip, dark: bool) -> Vec<(Arc<ColorImage>, Duration)> {
    let Ok(dec) = GifDecoder::new(Cursor::new(clip_bytes(clip, dark))) else { return Vec::new() };
    dec.into_frames()
        .filter_map(Result::ok)
        .map(|f| {
            let (n, d) = f.delay().numer_denom_ms();
            let wait = Duration::from_millis((n / d.max(1)).max(20) as u64);
            let img = f.into_buffer();
            let size = [img.width() as usize, img.height() as usize];
            (Arc::new(ColorImage::from_rgba_unmultiplied(size, img.as_raw())), wait)
        })
        .collect()
}

/// Which frame is showing `at` into a clip whose frames stay `waits` long (the last one holds).
fn frame_at(waits: &[Duration], at: Duration) -> usize {
    let mut end = Duration::ZERO;
    for (i, w) in waits.iter().enumerate() {
        end += *w;
        if at < end {
            return i;
        }
    }
    waits.len().saturating_sub(1)
}

fn animations_on() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS};
    let mut on = windows::Win32::Foundation::BOOL(1);
    // SAFETY: `on` outlives the call and is the BOOL this action writes.
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    read.is_err() || on.as_bool()
}

struct Play {
    frames: Vec<(Arc<ColorImage>, Duration)>,
    start: Instant,
    shown: usize,
    dark: bool,
}

pub(super) struct Signature {
    still: [TextureHandle; 2],
    /// The one texture the playing clip's frames are swapped into.
    stage: TextureHandle,
    play: Option<Play>,
    was_hovered: bool,
}

impl Signature {
    pub(super) fn new(ctx: &egui::Context) -> Self {
        let still = |dark: bool| {
            let img = image::load_from_memory(still_bytes(dark)).expect("signature still").into_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            ctx.load_texture(if dark { "signature-dark" } else { "signature-light" }, ColorImage::from_rgba_unmultiplied(size, img.as_raw()), TextureOptions::LINEAR)
        };
        let light = still(false);
        let dark = still(true);
        Signature { stage: ctx.load_texture("signature-stage", ColorImage::example(), TextureOptions::LINEAR), still: [light, dark], play: None, was_hovered: false }
    }

    /// Draws the signature and plays a clip on a mouse enter or a click.
    pub(super) fn show(&mut self, ui: &mut egui::Ui, dark: bool) {
        if self.play.as_ref().is_some_and(|p| p.dark != dark) {
            self.play = None; // the theme changed under a playing clip
        }
        let still = &self.still[dark as usize];
        let src = still.size_vec2();
        let size = Vec2::new(WIDTH, WIDTH * src.y / src.x);
        let tex = if self.play.is_some() { &self.stage } else { still };
        let resp = ui
            .add(egui::Image::new(tex).fit_to_exact_size(size).alt_text("Nader Alzghoul's signature").sense(egui::Sense::click()))
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let entered = resp.hovered() && !self.was_hovered;
        self.was_hovered = resp.hovered();
        let want = if resp.clicked() { Some(Clip::Flourish) } else if entered && self.play.is_none() { Some(Clip::Write) } else { None };
        if let Some(clip) = want.filter(|_| animations_on()) {
            let frames = decode(clip, dark);
            if let Some((first, _)) = frames.first() {
                self.stage.set(first.clone(), TextureOptions::LINEAR);
                self.play = Some(Play { frames, start: Instant::now(), shown: 0, dark });
            }
        }
        if let Some(p) = &mut self.play {
            let waits: Vec<Duration> = p.frames.iter().map(|f| f.1).collect();
            let total: Duration = waits.iter().sum();
            let at = p.start.elapsed();
            if at >= total {
                self.play = None; // back to the still
                ui.ctx().request_repaint();
            } else {
                let i = frame_at(&waits, at);
                if i != p.shown {
                    p.shown = i;
                    self.stage.set(p.frames[i].0.clone(), TextureOptions::LINEAR);
                }
                ui.ctx().request_repaint_after(Duration::from_millis(16));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_at_follows_the_waits_and_holds_the_last() {
        let w = [Duration::from_millis(40); 3];
        assert_eq!(frame_at(&w, Duration::ZERO), 0);
        assert_eq!(frame_at(&w, Duration::from_millis(45)), 1);
        assert_eq!(frame_at(&w, Duration::from_millis(119)), 2);
        assert_eq!(frame_at(&w, Duration::from_secs(9)), 2);
    }

    #[test]
    fn every_clip_decodes_at_the_stills_size_in_both_themes() {
        for dark in [false, true] {
            let still = image::load_from_memory(still_bytes(dark)).expect("still").into_rgba8();
            for (clip, secs) in [(Clip::Write, 1.8..2.8), (Clip::Flourish, 1.0..2.0)] {
                let frames = decode(clip, dark);
                assert!(frames.len() > 20, "{clip:?} dark={dark}");
                assert!(frames.iter().all(|(f, _)| f.size == [still.width() as usize, still.height() as usize]));
                let total: f32 = frames.iter().map(|f| f.1.as_secs_f32()).sum();
                assert!(secs.contains(&total), "{clip:?} dark={dark} lasts {total}s");
            }
        }
    }

    #[test]
    fn a_clip_sits_on_its_card_colour() {
        // The card is the palette's panel; a clip frame's corner must be that colour, or a box shows.
        for (dark, rgb) in [(true, crate::brand::POLAR_NIGHT.panel), (false, crate::brand::GLACIER.panel)] {
            let want = [(rgb >> 16) as i32, (rgb >> 8 & 0xFF) as i32, (rgb & 0xFF) as i32];
            for clip in [Clip::Write, Clip::Flourish] {
                for (f, _) in decode(clip, dark) {
                    let got = f.pixels[0];
                    let off = [got.r() as i32 - want[0], got.g() as i32 - want[1], got.b() as i32 - want[2]];
                    assert!(off.iter().all(|d| d.abs() <= 3), "{clip:?} dark={dark}: corner {got:?}, card {want:?}");
                }
            }
        }
    }
}
