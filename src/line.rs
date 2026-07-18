use crate::framebuffer::Framebuffer;
use raylib::prelude::*;

pub fn line(framebuffer: &mut Framebuffer, start: Vector2, end: Vector2) {
    let (mut x0, mut y0) = (start.x as i32, start.y as i32);
    let (x1, y1) = (end.x as i32, end.y as i32);
    let (dx, dy) = ((x1 - x0).abs(), (y1 - y0).abs());
    let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
    let mut error = dx - dy;

    loop {
        framebuffer.set_pixel(x0, y0);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let twice_error = 2 * error;
        if twice_error > -dy {
            error -= dy;
            x0 += sx;
        }
        if twice_error < dx {
            error += dx;
            y0 += sy;
        }
    }
}
