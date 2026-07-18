mod framebuffer;
mod line;
mod polygon;

use framebuffer::Framebuffer;
use polygon::draw_polygon;
use raylib::prelude::*;

const WHITE: Color = Color {
    r: 255,
    g: 255,
    b: 255,
    a: 255,
};

fn v(points: &[(f32, f32)]) -> Vec<Vector2> {
    points.iter().map(|&(x, y)| Vector2::new(x, y)).collect()
}

fn polygons() -> (
    Vec<Vector2>,
    Vec<Vector2>,
    Vec<Vector2>,
    Vec<Vector2>,
    Vec<Vector2>,
) {
    (
        v(&[
            (165., 380.),
            (185., 360.),
            (180., 330.),
            (207., 345.),
            (233., 330.),
            (230., 360.),
            (250., 380.),
            (220., 385.),
            (205., 410.),
            (193., 383.),
        ]),
        v(&[(321., 335.), (288., 286.), (339., 251.), (374., 302.)]),
        v(&[(377., 249.), (411., 197.), (436., 249.)]),
        v(&[
            (413., 177.),
            (448., 159.),
            (502., 88.),
            (553., 53.),
            (535., 36.),
            (676., 37.),
            (660., 52.),
            (750., 145.),
            (761., 179.),
            (672., 192.),
            (659., 214.),
            (615., 214.),
            (632., 230.),
            (580., 230.),
            (597., 215.),
            (552., 214.),
            (517., 144.),
            (466., 180.),
        ]),
        v(&[(682., 175.), (708., 120.), (735., 148.), (739., 170.)]),
    )
}

fn main() {
    let mut framebuffer = Framebuffer::new(800, 600, Color::BLACK);
    framebuffer.clear();
    let (p1, p2, p3, p4, p5) = polygons();

    draw_polygon(&mut framebuffer, &p1, Color::YELLOW, WHITE);
    draw_polygon(&mut framebuffer, &p2, Color::BLUE, WHITE);
    draw_polygon(&mut framebuffer, &p3, Color::RED, WHITE);
    draw_polygon(&mut framebuffer, &p4, Color::GREEN, WHITE);
    // El polígono 5 se pinta de negro para funcionar como agujero del 4.
    draw_polygon(&mut framebuffer, &p5, Color::BLACK, WHITE);

    framebuffer.render_to_file("out.bmp");
    framebuffer.render_to_file("out.png");
}
