//! Fotos das telas sem janela nem placa de vídeo.

use crate::soft::SoftRenderer;
use egui::{ColorImage, Context, RawInput, Rect, pos2, vec2};

/// Desenha `frames` quadros numa tela de `size` pontos com `scale` pixels por ponto e devolve o último.
pub fn capture(ctx: &Context, size: (f32, f32), scale: f32, frames: usize, mut run: impl FnMut(&mut egui::Ui)) -> ColorImage {
    let mut renderer = SoftRenderer::default();
    let pixels = [(size.0 * scale).round() as usize, (size.1 * scale).round() as usize];
    let frames = frames.max(1);
    let mut last = ColorImage::filled(pixels, egui::Color32::TRANSPARENT);
    for frame in 1..=frames {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(size.0, size.1))),
            time: Some(frame as f64 * 0.5),
            ..Default::default()
        };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(scale);
        let mut output = ctx.run_ui(input, &mut run);
        renderer.update(&output.textures_delta);
        if frame == frames {
            let primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
            last = renderer.render(&primitives, output.pixels_per_point, pixels);
        }
        renderer.free(&output.textures_delta);
        output.textures_delta.clear();
    }
    last
}
