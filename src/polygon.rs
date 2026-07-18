use crate::{framebuffer::Framebuffer, line::line};
use raylib::prelude::*;

/// Rellena un polígono con scanlines y regla par-impar.
/// La regla par-impar también deja los huecos sin pintar cuando se dibujan
/// varios anillos sobre el mismo framebuffer.
pub fn fill_polygon(framebuffer: &mut Framebuffer, points: &[Vector2]) {
    if points.len() < 3 {
        return;
    }

    let min_y = points.iter().map(|p| p.y as i32).min().unwrap();
    let max_y = points.iter().map(|p| p.y as i32).max().unwrap();

    for y in min_y..=max_y {
        let scan_y = y as f32 + 0.5;
        let mut intersections = Vec::new();

        for i in 0..points.len() {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            if (a.y <= scan_y && b.y > scan_y) || (b.y <= scan_y && a.y > scan_y) {
                let x = a.x + (scan_y - a.y) * (b.x - a.x) / (b.y - a.y);
                intersections.push(x);
            }
        }

        intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for pair in intersections.chunks_exact(2) {
            let left = pair[0].ceil() as i32;
            let right = pair[1].floor() as i32;
            for x in left..=right {
                if x >= 0 && y >= 0 {
                    framebuffer.set_pixel(x as u32, y as u32);
                }
            }
        }
    }
}

pub fn draw_polygon(framebuffer: &mut Framebuffer, points: &[Vector2], fill: Color, edge: Color) {
    framebuffer.set_current_color(fill);
    fill_polygon(framebuffer, points);
    framebuffer.set_current_color(edge);
    for i in 0..points.len() {
        line(framebuffer, points[i], points[(i + 1) % points.len()]);
    }
}
